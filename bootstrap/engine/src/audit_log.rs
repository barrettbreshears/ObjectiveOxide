use std::fs::File;
use std::io;
use std::path::Path;

pub(crate) fn append(root: &Path, record: &[u8]) -> io::Result<()> {
    use std::io::Write;
    let mut file = open(root).map_err(|error| {
        io::Error::new(error.kind(), format!("failed to open audit log: {error}"))
    })?;
    #[cfg(unix)]
    {
        use std::os::fd::AsRawFd;
        // Closing this unique descriptor releases the lock on every exit path.
        if unsafe { libc::flock(file.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) } != 0 {
            return Err(io::Error::last_os_error());
        }
    }
    file.write_all(record)?;
    file.sync_all()
}

pub(crate) fn open(root: &Path) -> io::Result<File> {
    #[cfg(unix)]
    {
        use std::fs::OpenOptions;
        use std::os::unix::fs::OpenOptionsExt;
        let directory = OpenOptions::new()
            .read(true)
            .custom_flags(libc::O_DIRECTORY | libc::O_NOFOLLOW | libc::O_NONBLOCK | libc::O_CLOEXEC)
            .open(root)
            .map_err(|error| io::Error::new(error.kind(), format!("audit root open: {error}")))?;
        open_in(&directory)
    }
    #[cfg(not(unix))]
    {
        require_regular(
            std::fs::OpenOptions::new()
                .create(true)
                .append(true)
                .open(root.join("events.ndjson"))?,
        )
    }
}

#[cfg(unix)]
fn open_in(directory: &File) -> io::Result<File> {
    use std::os::fd::{AsRawFd, FromRawFd};
    let metadata = directory.metadata()?;
    if !metadata.is_dir() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "audit root requires a directory",
        ));
    }
    require_owned_access(&metadata)?;
    let flags = libc::O_WRONLY
        | libc::O_APPEND
        | libc::O_CREAT
        | libc::O_NOFOLLOW
        | libc::O_NONBLOCK
        | libc::O_CLOEXEC;
    let mut attempts = 0;
    let descriptor = loop {
        // Retry transient missing-leaf races only against this same pinned root.
        let descriptor = unsafe {
            libc::openat(
                directory.as_raw_fd(),
                c"events.ndjson".as_ptr(),
                flags,
                0o600,
            )
        };
        if descriptor >= 0 {
            break descriptor;
        }
        let error = io::Error::last_os_error();
        attempts += 1;
        if error.kind() != io::ErrorKind::NotFound || attempts == 3 {
            return Err(io::Error::new(
                error.kind(),
                format!("audit leaf open: {error}"),
            ));
        }
    };
    // openat returned a unique descriptor; File closes it on every exit.
    require_regular(unsafe { File::from_raw_fd(descriptor) })
}

fn require_regular(file: File) -> io::Result<File> {
    let metadata = file.metadata()?;
    if !metadata.is_file() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "audit log requires a regular file",
        ));
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        require_owned_access(&metadata)?;
        if metadata.nlink() != 1 {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "audit log requires exactly one hard link",
            ));
        }
    }
    Ok(file)
}

#[cfg(unix)]
fn require_owned_access(metadata: &std::fs::Metadata) -> io::Result<()> {
    use std::os::unix::fs::MetadataExt;
    // Read the process identity, not a pathname that can change after admission.
    let owner = unsafe { libc::geteuid() };
    if !owned_access_allowed(metadata.uid(), metadata.mode(), owner) {
        return Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            "audit storage requires effective-user ownership without shared write or special mode bits",
        ));
    }
    Ok(())
}

#[cfg(unix)]
fn owned_access_allowed(uid: u32, mode: u32, effective_uid: u32) -> bool {
    uid == effective_uid && mode & 0o7022 == 0
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use std::fs;
    use std::io::Write;
    use std::os::fd::AsRawFd;
    use std::os::unix::fs::{PermissionsExt, symlink};

    struct Fixture(std::path::PathBuf);
    impl Fixture {
        fn new() -> Self {
            // Keep Unix socket fixture paths below sockaddr_un's platform limit.
            let path = Path::new("/tmp").join(format!(
                "oxide-audit-descriptor-{}-{}",
                std::process::id(),
                rand::random::<u128>()
            ));
            fs::create_dir(&path).unwrap();
            Self(path)
        }
    }
    impl Drop for Fixture {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn audit_append_refuses_contended_lock_without_writing_and_recovers() {
        let fixture = Fixture::new();
        append(&fixture.0, b"first\n").unwrap();
        let held = open(&fixture.0).unwrap();
        assert_eq!(
            unsafe { libc::flock(held.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) },
            0
        );
        assert_eq!(
            append(&fixture.0, b"denied\n").unwrap_err().kind(),
            io::ErrorKind::WouldBlock
        );
        assert_eq!(
            fs::read(fixture.0.join("events.ndjson")).unwrap(),
            b"first\n"
        );
        drop(held);
        append(&fixture.0, b"second\n").unwrap();
        assert_eq!(
            fs::read(fixture.0.join("events.ndjson")).unwrap(),
            b"first\nsecond\n"
        );
    }

    #[test]
    fn audit_append_serializes_cooperating_writers_into_complete_records() {
        let fixture = Fixture::new();
        assert!(fixture.0.is_dir());
        let mut writers = Vec::new();
        for writer in 0..8 {
            let root = fixture.0.clone();
            writers.push(std::thread::spawn(move || {
                for sequence in 0..16 {
                    let record = format!("{}\n", serde_json::json!({"writer": writer, "sequence": sequence, "payload": "x".repeat(4096)}));
                    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
                    loop {
                        match append(&root, record.as_bytes()) {
                            Ok(()) => break,
                            Err(error) if error.kind() == io::ErrorKind::WouldBlock && std::time::Instant::now() < deadline => std::thread::sleep(std::time::Duration::from_millis(1)),
                            Err(error) => panic!("audit writer failed at {} (directory exists={}): {error}", root.display(), root.is_dir()),
                        }
                    }
                }
            }));
        }
        let results: Vec<_> = writers.into_iter().map(|writer| writer.join()).collect();
        assert!(results.iter().all(Result::is_ok), "audit writer failed");
        let text = fs::read_to_string(fixture.0.join("events.ndjson")).unwrap();
        assert!(text.ends_with('\n'));
        let mut seen = std::collections::HashSet::new();
        for line in text.lines() {
            let record: serde_json::Value = serde_json::from_str(line).unwrap();
            assert_eq!(record["payload"].as_str().unwrap(), "x".repeat(4096));
            assert!(seen.insert((
                record["writer"].as_u64().unwrap(),
                record["sequence"].as_u64().unwrap()
            )));
        }
        assert_eq!(seen.len(), 128);
    }

    #[test]
    fn audit_descriptor_missing_pinned_root_refuses_without_path_fallback() {
        let fixture = Fixture::new();
        let root = fixture.0.join("audit");
        fs::create_dir(&root).unwrap();
        let pinned = File::open(&root).unwrap();
        fs::remove_dir(&root).unwrap();
        fs::create_dir(&root).unwrap();
        let error = open_in(&pinned).unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::NotFound);
        assert!(!root.join("events.ndjson").exists());
    }

    #[test]
    fn audit_descriptor_creates_private_files_and_preserves_append_mode() {
        let fixture = Fixture::new();
        let mut file = open(&fixture.0).unwrap();
        assert_eq!(file.metadata().unwrap().permissions().mode() & 0o077, 0);
        // fcntl only reads flags on this owned, live descriptor.
        let flags = unsafe { libc::fcntl(file.as_raw_fd(), libc::F_GETFL) };
        let descriptor_flags = unsafe { libc::fcntl(file.as_raw_fd(), libc::F_GETFD) };
        assert!(flags >= 0 && flags & libc::O_APPEND != 0 && flags & libc::O_NONBLOCK != 0);
        assert!(descriptor_flags >= 0 && descriptor_flags & libc::FD_CLOEXEC != 0);
        file.write_all(b"first\n").unwrap();
        drop(file);
        let path = fixture.0.join("events.ndjson");
        fs::set_permissions(&path, fs::Permissions::from_mode(0o640)).unwrap();
        open(&fixture.0).unwrap().write_all(b"second\n").unwrap();
        assert_eq!(fs::read(&path).unwrap(), b"first\nsecond\n");
        assert_eq!(
            fs::metadata(path).unwrap().permissions().mode() & 0o777,
            0o640
        );
    }

    #[test]
    fn audit_descriptor_keeps_admitted_directory_after_path_replacement() {
        let fixture = Fixture::new();
        let root = fixture.0.join("audit");
        let moved = fixture.0.join("admitted");
        let outside = fixture.0.join("outside");
        fs::create_dir(&root).unwrap();
        fs::create_dir(&outside).unwrap();
        fs::write(outside.join("events.ndjson"), b"outside").unwrap();
        let directory = File::open(&root).unwrap();
        fs::rename(&root, &moved).unwrap();
        symlink(&outside, &root).unwrap();
        open_in(&directory)
            .unwrap()
            .write_all(b"admitted\n")
            .unwrap();
        assert_eq!(
            fs::read(moved.join("events.ndjson")).unwrap(),
            b"admitted\n"
        );
        assert_eq!(fs::read(outside.join("events.ndjson")).unwrap(), b"outside");
        assert!(open(&root).is_err());
    }

    #[test]
    fn audit_descriptor_ownership_and_mode_policy_is_platform_independent() {
        for uid in [0, 501, u32::MAX] {
            for mode in [0o600, 0o640, 0o644, 0o700, 0o750, 0o755] {
                assert!(owned_access_allowed(uid, mode, uid));
                assert!(!owned_access_allowed(uid.wrapping_add(1), mode, uid));
                for unsafe_bit in [0o002, 0o020, 0o1000, 0o2000, 0o4000] {
                    assert!(!owned_access_allowed(uid, mode | unsafe_bit, uid));
                }
            }
        }
    }

    #[test]
    fn audit_descriptor_refuses_hard_links_without_changing_either_name() {
        let fixture = Fixture::new();
        let canary = fixture.0.join("outside");
        let leaf = fixture.0.join("events.ndjson");
        fs::write(&canary, b"outside\n").unwrap();
        fs::set_permissions(&canary, fs::Permissions::from_mode(0o640)).unwrap();
        fs::hard_link(&canary, &leaf).unwrap();
        let error = open(&fixture.0).unwrap_err();
        assert!(error.to_string().contains("exactly one hard link"));
        assert_eq!(fs::read(&canary).unwrap(), b"outside\n");
        assert_eq!(fs::read(&leaf).unwrap(), b"outside\n");
        assert_eq!(
            fs::metadata(&canary).unwrap().permissions().mode() & 0o7777,
            0o640
        );
        fs::remove_file(&leaf).unwrap();
        open(&fixture.0).unwrap().write_all(b"recovered\n").unwrap();
        assert_eq!(fs::read(&canary).unwrap(), b"outside\n");
        assert_eq!(fs::read(&leaf).unwrap(), b"recovered\n");
    }

    #[test]
    fn audit_descriptor_refuses_unsafe_root_and_leaf_modes_without_repair() {
        let fixture = Fixture::new();
        let root = fixture.0.join("audit");
        fs::create_dir(&root).unwrap();
        let leaf = root.join("events.ndjson");
        for mode in [0o770, 0o707, 0o1777, 0o2750, 0o4750] {
            fs::set_permissions(&root, fs::Permissions::from_mode(mode)).unwrap();
            let actual = fs::metadata(&root).unwrap().permissions().mode() & 0o7777;
            assert_eq!(actual & 0o777, mode & 0o777);
            if actual & 0o7022 == 0 {
                eprintln!(
                    "filesystem did not retain root special bits: requested {mode:o}, actual {actual:o}"
                );
                continue;
            }
            assert_eq!(
                open(&root)
                    .expect_err(&format!("root requested {mode:o}, actual {actual:o}"))
                    .kind(),
                io::ErrorKind::PermissionDenied,
                "root mode {actual:o}"
            );
            assert!(!leaf.exists());
            assert_eq!(
                fs::metadata(&root).unwrap().permissions().mode() & 0o7777,
                actual
            );
        }
        fs::set_permissions(&root, fs::Permissions::from_mode(0o750)).unwrap();
        fs::write(&leaf, b"original\n").unwrap();
        for mode in [0o660, 0o606, 0o1640, 0o2640, 0o4640] {
            fs::set_permissions(&leaf, fs::Permissions::from_mode(mode)).unwrap();
            let actual = fs::metadata(&leaf).unwrap().permissions().mode() & 0o7777;
            assert_eq!(actual & 0o777, mode & 0o777);
            if actual & 0o7022 == 0 {
                eprintln!(
                    "filesystem did not retain leaf special bits: requested {mode:o}, actual {actual:o}"
                );
                continue;
            }
            assert_eq!(
                open(&root)
                    .expect_err(&format!("leaf requested {mode:o}, actual {actual:o}"))
                    .kind(),
                io::ErrorKind::PermissionDenied,
                "leaf mode {actual:o}"
            );
            assert_eq!(fs::read(&leaf).unwrap(), b"original\n");
            assert_eq!(
                fs::metadata(&leaf).unwrap().permissions().mode() & 0o7777,
                actual
            );
        }
        fs::set_permissions(&leaf, fs::Permissions::from_mode(0o640)).unwrap();
        open(&root).unwrap().write_all(b"recovered\n").unwrap();
        assert_eq!(fs::read(&leaf).unwrap(), b"original\nrecovered\n");
    }

    #[test]
    fn audit_descriptor_refuses_directory_and_socket_leaves() {
        let fixture = Fixture::new();
        let path = fixture.0.join("events.ndjson");
        fs::create_dir(&path).unwrap();
        assert!(open(&fixture.0).is_err());
        fs::remove_dir(&path).unwrap();
        let _socket = std::os::unix::net::UnixListener::bind(&path).unwrap();
        assert!(open(&fixture.0).is_err());
    }

    #[test]
    fn audit_descriptor_refuses_fifo_with_an_existing_reader() {
        use std::os::unix::fs::OpenOptionsExt;
        let fixture = Fixture::new();
        let path = fixture.0.join("events.ndjson");
        assert!(
            std::process::Command::new("/usr/bin/mkfifo")
                .arg(&path)
                .status()
                .unwrap()
                .success()
        );
        let _reader = fs::OpenOptions::new()
            .read(true)
            .custom_flags(libc::O_NONBLOCK)
            .open(&path)
            .unwrap();
        let error = open(&fixture.0).unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::InvalidInput);
        assert!(error.to_string().contains("regular file"));
    }
}
