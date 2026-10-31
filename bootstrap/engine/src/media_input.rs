use std::fs::File;
use std::io;
use std::path::{Component, Path};

pub(crate) const STAGING_PREFIX: &str = ".oox-upload-";

pub(crate) fn reserved_component(name: &std::ffi::OsStr) -> bool {
    name.as_encoded_bytes()
        .get(..STAGING_PREFIX.len())
        .is_some_and(|prefix| prefix.eq_ignore_ascii_case(STAGING_PREFIX.as_bytes()))
}

pub(crate) fn validate_relative(path: &Path) -> io::Result<()> {
    let encoded = path.as_os_str().as_encoded_bytes();
    if path.as_os_str().is_empty()
        || encoded.contains(&0)
        || encoded.ends_with(b"/")
        || encoded.ends_with(b"/.")
        || path.components().any(|component| match component {
            Component::Normal(name) => reserved_component(name),
            _ => true,
        })
    {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "media input requires a relative file path",
        ));
    }
    Ok(())
}

#[cfg(unix)]
pub(crate) fn open_root(root: &Path) -> io::Result<File> {
    use std::fs::OpenOptions;
    use std::os::unix::fs::OpenOptionsExt;
    OpenOptions::new()
        .read(true)
        .custom_flags(libc::O_DIRECTORY | libc::O_NOFOLLOW | libc::O_NONBLOCK | libc::O_CLOEXEC)
        .open(root)
}

#[cfg(unix)]
fn open_relative(directory: &File, relative: &Path) -> io::Result<File> {
    use std::ffi::CString;
    use std::os::fd::{AsRawFd, FromRawFd};
    use std::os::unix::ffi::OsStrExt;

    validate_relative(relative)?;
    let mut parent = None::<File>;
    let mut components = relative.components().peekable();
    while let Some(Component::Normal(name)) = components.next() {
        let name = CString::new(name.as_bytes()).map_err(|_| {
            io::Error::new(io::ErrorKind::InvalidInput, "media component contains NUL")
        })?;
        let mut flags = libc::O_RDONLY | libc::O_CLOEXEC | libc::O_NOFOLLOW | libc::O_NONBLOCK;
        if components.peek().is_some() {
            flags |= libc::O_DIRECTORY;
        }
        let descriptor = parent.as_ref().unwrap_or(directory).as_raw_fd();
        // The parent stays live through openat; name is NUL-terminated and flags never create files.
        let descriptor = unsafe { libc::openat(descriptor, name.as_ptr(), flags) };
        if descriptor < 0 {
            return Err(io::Error::last_os_error());
        }
        // A successful openat returns one newly owned descriptor, closed by File on every exit.
        let child = unsafe { File::from_raw_fd(descriptor) };
        if components.peek().is_none() {
            if !child.metadata()?.is_file() {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidInput,
                    "media input requires a regular file",
                ));
            }
            return Ok(child);
        }
        parent = Some(child);
    }
    Err(io::Error::new(
        io::ErrorKind::InvalidInput,
        "media input requires a file",
    ))
}

/// Unix callers anchor each no-follow lookup to a live directory descriptor.
/// The root's ancestors are trusted; other platforms retain ordinary path opening.
pub(crate) fn open_beneath(root: &Path, relative: &Path) -> io::Result<File> {
    validate_relative(relative)?;
    #[cfg(unix)]
    {
        open_relative(&open_root(root)?, relative)
    }
    #[cfg(not(unix))]
    {
        File::open(root.join(relative))
    }
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use std::fs;
    use std::io::Read;
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::time::{SystemTime, UNIX_EPOCH};

    struct Fixture(PathBuf);
    impl Fixture {
        fn new() -> Self {
            static NEXT: AtomicUsize = AtomicUsize::new(0);
            let time = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos();
            let path = std::env::temp_dir().join(format!(
                "oxide-media-descriptor-{}-{time}-{}",
                std::process::id(),
                NEXT.fetch_add(1, Ordering::Relaxed)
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
    fn media_descriptor_reads_nested_binary_and_platform_names() {
        use std::os::unix::ffi::OsStringExt;
        let fixture = Fixture::new();
        let root = fixture.0.join("media");
        fs::create_dir_all(root.join("nested space")).unwrap();
        let name = if cfg!(target_os = "linux") {
            std::ffi::OsString::from_vec(vec![b'x', 255])
        } else {
            std::ffi::OsString::from("\u{e9}")
        };
        let relative = Path::new("nested space").join(name);
        fs::write(root.join(&relative), [0, 128, 255]).unwrap();
        let mut bytes = Vec::new();
        open_beneath(&root, &relative)
            .unwrap()
            .read_to_end(&mut bytes)
            .unwrap();
        assert_eq!(bytes, [0, 128, 255]);
    }

    #[test]
    fn media_descriptor_refuses_invalid_paths_and_directories() {
        use std::os::unix::ffi::OsStringExt;
        let fixture = Fixture::new();
        fs::create_dir(fixture.0.join("nested")).unwrap();
        fs::write(fixture.0.join("file"), b"inside").unwrap();
        for relative in [
            "",
            ".",
            "..",
            "../outside",
            "nested/../../outside",
            "/outside",
            "nested",
            "file/",
            "file/.",
        ] {
            assert!(
                open_beneath(&fixture.0, Path::new(relative)).is_err(),
                "{relative}"
            );
        }
        assert!(open_beneath(
            &fixture.0,
            Path::new(&std::ffi::OsString::from_vec(b"bad\0name".to_vec()))
        )
        .is_err());
    }

    #[test]
    fn media_descriptor_refuses_leaf_parent_and_root_symlinks() {
        use std::os::unix::fs::symlink;
        let fixture = Fixture::new();
        let root = fixture.0.join("media");
        let outside = fixture.0.join("outside");
        fs::create_dir(&root).unwrap();
        fs::create_dir(&outside).unwrap();
        fs::write(outside.join("secret"), b"outside").unwrap();
        fs::write(root.join("inside"), b"inside").unwrap();
        for target in [
            outside.join("secret"),
            root.join("inside"),
            outside.join("missing"),
        ] {
            symlink(target, root.join("leaf")).unwrap();
            assert!(open_beneath(&root, Path::new("leaf")).is_err());
            fs::remove_file(root.join("leaf")).unwrap();
        }
        symlink(&outside, root.join("parent")).unwrap();
        assert!(open_beneath(&root, Path::new("parent/secret")).is_err());
        symlink(&outside, fixture.0.join("root-link")).unwrap();
        assert!(open_beneath(&fixture.0.join("root-link"), Path::new("secret")).is_err());
        assert_eq!(fs::read(outside.join("secret")).unwrap(), b"outside");
    }

    #[test]
    fn media_descriptor_keeps_admitted_root_after_path_replacement() {
        use std::os::unix::fs::symlink;
        let fixture = Fixture::new();
        let root = fixture.0.join("media");
        let moved = fixture.0.join("admitted");
        let outside = fixture.0.join("outside");
        fs::create_dir_all(root.join("nested")).unwrap();
        fs::create_dir_all(outside.join("nested")).unwrap();
        fs::write(root.join("nested/file"), b"original").unwrap();
        fs::write(outside.join("nested/file"), b"outside").unwrap();
        let admitted = open_root(&root).unwrap();
        fs::rename(&root, &moved).unwrap();
        symlink(&outside, &root).unwrap();
        let mut body = String::new();
        open_relative(&admitted, Path::new("nested/file"))
            .unwrap()
            .read_to_string(&mut body)
            .unwrap();
        assert_eq!(body, "original");
        assert!(open_beneath(&root, Path::new("nested/file")).is_err());
    }

    #[test]
    fn media_descriptor_refuses_fifo_without_waiting_for_writer() {
        let fixture = Fixture::new();
        let path = fixture.0.join("fifo");
        assert!(std::process::Command::new("/usr/bin/mkfifo")
            .arg(&path)
            .status()
            .unwrap()
            .success());
        let (sender, receiver) = std::sync::mpsc::channel();
        let root = fixture.0.clone();
        let worker = std::thread::spawn(move || {
            sender
                .send(open_beneath(&root, Path::new("fifo")).is_err())
                .unwrap()
        });
        let (prompt, refused) = match receiver.recv_timeout(std::time::Duration::from_millis(500)) {
            Ok(refused) => (true, refused),
            Err(std::sync::mpsc::RecvTimeoutError::Timeout) => {
                drop(fs::OpenOptions::new().write(true).open(path).unwrap());
                (
                    false,
                    receiver
                        .recv_timeout(std::time::Duration::from_secs(2))
                        .unwrap(),
                )
            }
            Err(error) => panic!("media descriptor worker failed: {error}"),
        };
        worker.join().unwrap();
        assert!(prompt, "media descriptor waited for a FIFO writer");
        assert!(refused);
    }
}
