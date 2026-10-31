use std::fs;
#[cfg(unix)]
use std::fs::File;
use std::io;
#[cfg(unix)]
use std::io::Write;
use std::path::Path;

pub(crate) fn publish(root: &Path, relative: &Path, bytes: &[u8]) -> io::Result<()> {
    crate::media_input::validate_relative(relative)?;
    #[cfg(unix)]
    {
        let (parent, leaf) = parent_directory(root, relative)?;
        let staging = staging_directory(root)?;
        publish_in(&parent, &staging, &leaf, |file| file.write_all(bytes))
    }
    #[cfg(not(unix))]
    {
        let path = root.join(relative);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::write(path, bytes)
    }
}

#[cfg(unix)]
fn parent_directory(root: &Path, relative: &Path) -> io::Result<(File, std::ffi::CString)> {
    use std::os::fd::{AsRawFd, FromRawFd};
    use std::os::unix::ffi::OsStrExt;
    use std::path::Component;
    let leaf = std::ffi::CString::new(
        relative
            .file_name()
            .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "media file name required"))?
            .as_bytes(),
    )
    .map_err(|_| io::Error::new(io::ErrorKind::InvalidInput, "media component contains NUL"))?;
    match fs::create_dir(root) {
        Ok(()) => (),
        Err(error) if error.kind() == io::ErrorKind::AlreadyExists => (),
        Err(error) => return Err(error),
    }
    let mut directory = crate::media_input::open_root(root)?;
    for component in relative.parent().unwrap_or(Path::new("")).components() {
        let Component::Normal(name) = component else {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "invalid media parent",
            ));
        };
        let name = std::ffi::CString::new(name.as_bytes()).map_err(|_| {
            io::Error::new(io::ErrorKind::InvalidInput, "media component contains NUL")
        })?;
        // Names are validated components; the owned directory descriptor remains live.
        if unsafe { libc::mkdirat(directory.as_raw_fd(), name.as_ptr(), 0o777) } != 0 {
            let error = io::Error::last_os_error();
            if error.kind() != io::ErrorKind::AlreadyExists {
                return Err(error);
            }
        }
        let flags = libc::O_RDONLY
            | libc::O_DIRECTORY
            | libc::O_NOFOLLOW
            | libc::O_NONBLOCK
            | libc::O_CLOEXEC;
        let descriptor = unsafe { libc::openat(directory.as_raw_fd(), name.as_ptr(), flags) };
        if descriptor < 0 {
            return Err(io::Error::last_os_error());
        }
        // The newly opened descriptor has one owner and replaces the previous parent.
        directory = unsafe { File::from_raw_fd(descriptor) };
    }
    Ok((directory, leaf))
}

#[cfg(unix)]
fn staging_directory(root: &Path) -> io::Result<File> {
    let build = root.parent().unwrap_or(Path::new(".")).join("build");
    let (directory, _) = parent_directory(&build, Path::new("runtime/media-publication/slot"))?;
    Ok(directory)
}

#[cfg(unix)]
fn check_leaf(parent: &File, leaf: &std::ffi::CStr) -> io::Result<()> {
    use std::os::fd::AsRawFd;
    let mut metadata = std::mem::MaybeUninit::<libc::stat>::uninit();
    // fstatat initializes metadata on success and never follows the leaf link.
    if unsafe {
        libc::fstatat(
            parent.as_raw_fd(),
            leaf.as_ptr(),
            metadata.as_mut_ptr(),
            libc::AT_SYMLINK_NOFOLLOW,
        )
    } != 0
    {
        let error = io::Error::last_os_error();
        return if error.kind() == io::ErrorKind::NotFound {
            Ok(())
        } else {
            Err(error)
        };
    }
    let metadata = unsafe { metadata.assume_init() };
    if metadata.st_mode & libc::S_IFMT != libc::S_IFREG {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "media destination requires a regular file",
        ));
    }
    Ok(())
}

#[cfg(unix)]
struct Pending<'a> {
    parent: &'a File,
    name: std::ffi::CString,
    active: bool,
}
#[cfg(unix)]
impl Drop for Pending<'_> {
    fn drop(&mut self) {
        use std::os::fd::AsRawFd;
        if self.active {
            // Best-effort cleanup is anchored to the admitted parent, not its current pathname.
            unsafe {
                libc::unlinkat(self.parent.as_raw_fd(), self.name.as_ptr(), 0);
            }
        }
    }
}

#[cfg(unix)]
fn staging_file(parent: &File) -> io::Result<(File, Pending<'_>)> {
    use std::os::fd::{AsRawFd, FromRawFd};
    for _ in 0..8 {
        let name = std::ffi::CString::new(format!(
            "{}{:032x}.tmp",
            crate::media_input::STAGING_PREFIX,
            rand::random::<u128>()
        ))
        .unwrap();
        let flags = libc::O_WRONLY
            | libc::O_CREAT
            | libc::O_EXCL
            | libc::O_NOFOLLOW
            | libc::O_NONBLOCK
            | libc::O_CLOEXEC;
        // A fresh mode-0600 inode never truncates an existing payload.
        let descriptor = unsafe {
            libc::openat(
                parent.as_raw_fd(),
                name.as_ptr(),
                flags,
                0o600 as libc::c_uint,
            )
        };
        if descriptor < 0 {
            let error = io::Error::last_os_error();
            if error.kind() == io::ErrorKind::AlreadyExists {
                continue;
            }
            return Err(error);
        }
        let file = unsafe { File::from_raw_fd(descriptor) };
        return Ok((
            file,
            Pending {
                parent,
                name,
                active: true,
            },
        ));
    }
    Err(io::Error::new(
        io::ErrorKind::AlreadyExists,
        "media staging name collision budget exceeded",
    ))
}

#[cfg(unix)]
fn publish_in(
    parent: &File,
    staging: &File,
    leaf: &std::ffi::CStr,
    write: impl FnOnce(&mut File) -> io::Result<()>,
) -> io::Result<()> {
    use std::os::fd::AsRawFd;
    check_leaf(parent, leaf)?;
    let (mut file, mut pending) = staging_file(staging)?;
    write(&mut file)?;
    drop(file);
    // Rename publishes a complete inode without following the leaf; cross-filesystem moves fail closed.
    if unsafe {
        libc::renameat(
            staging.as_raw_fd(),
            pending.name.as_ptr(),
            parent.as_raw_fd(),
            leaf.as_ptr(),
        )
    } != 0
    {
        return Err(io::Error::last_os_error());
    }
    pending.active = false;
    Ok(())
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use std::os::unix::fs::{symlink, PermissionsExt};
    use std::path::PathBuf;
    struct Fixture(PathBuf);
    impl Fixture {
        fn new() -> Self {
            let path = std::env::temp_dir().join(format!(
                "oxide-media-publish-{}-{:032x}",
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
    fn media_publication_creates_parents_replaces_fresh_inode_and_preserves_hardlinks() {
        let fixture = Fixture::new();
        let root = fixture.0.join("media");
        publish(&root, Path::new("nested/file"), b"first").unwrap();
        let outside = fixture.0.join("outside");
        fs::hard_link(root.join("nested/file"), &outside).unwrap();
        publish(&root, Path::new("nested/file"), b"complete replacement").unwrap();
        assert_eq!(fs::read(&outside).unwrap(), b"first");
        assert_eq!(
            fs::read(root.join("nested/file")).unwrap(),
            b"complete replacement"
        );
        assert_eq!(
            fs::metadata(root.join("nested/file"))
                .unwrap()
                .permissions()
                .mode()
                & 0o077,
            0
        );
        assert_eq!(fs::read_dir(root.join("nested")).unwrap().count(), 1);
    }

    #[test]
    fn media_publication_refuses_root_parent_and_leaf_symlinks() {
        let fixture = Fixture::new();
        let root = fixture.0.join("media");
        let outside = fixture.0.join("outside");
        fs::create_dir(&outside).unwrap();
        fs::write(outside.join("file"), b"private").unwrap();
        symlink(&outside, &root).unwrap();
        assert!(publish(&root, Path::new("file"), b"bad").is_err());
        fs::remove_file(&root).unwrap();
        fs::create_dir(&root).unwrap();
        symlink(&outside, root.join("parent")).unwrap();
        assert!(publish(&root, Path::new("parent/file"), b"bad").is_err());
        symlink(outside.join("file"), root.join("leaf")).unwrap();
        assert!(publish(&root, Path::new("leaf"), b"bad").is_err());
        assert!(fs::symlink_metadata(root.join("leaf"))
            .unwrap()
            .file_type()
            .is_symlink());
        assert_eq!(fs::read(outside.join("file")).unwrap(), b"private");
    }

    #[test]
    fn media_publication_write_failure_preserves_target_and_unrelated_staging() {
        let fixture = Fixture::new();
        let root = fixture.0.join("media");
        publish(&root, Path::new("file"), b"old").unwrap();
        let staging = staging_directory(&root).unwrap();
        let private = fixture.0.join("build/runtime/media-publication");
        let stale = private.join(".oox-upload-unrelated.tmp");
        fs::write(&stale, b"not ours").unwrap();
        let (parent, leaf) = parent_directory(&root, Path::new("file")).unwrap();
        let result = publish_in(&parent, &staging, &leaf, |file| {
            file.write_all(b"partial")?;
            assert_eq!(
                fs::read_dir(&root)?.count(),
                1,
                "staging appeared under the public media root"
            );
            Err(io::Error::other("injected write failure"))
        });
        assert!(result.is_err());
        assert_eq!(fs::read(root.join("file")).unwrap(), b"old");
        assert_eq!(fs::read(&stale).unwrap(), b"not ours");
        assert_eq!(fs::read_dir(&root).unwrap().count(), 1);
        assert_eq!(fs::read_dir(private).unwrap().count(), 1);
    }

    #[test]
    fn media_publication_remains_anchored_after_root_path_replacement() {
        let fixture = Fixture::new();
        let root = fixture.0.join("media");
        let outside = fixture.0.join("outside");
        fs::create_dir(&outside).unwrap();
        fs::write(outside.join("file"), b"private").unwrap();
        let (parent, leaf) = parent_directory(&root, Path::new("file")).unwrap();
        let moved = fixture.0.join("admitted");
        let staging = staging_directory(&root).unwrap();
        fs::rename(&root, &moved).unwrap();
        symlink(&outside, &root).unwrap();
        publish_in(&parent, &staging, &leaf, |file| file.write_all(b"owned")).unwrap();
        assert_eq!(fs::read(moved.join("file")).unwrap(), b"owned");
        assert_eq!(fs::read(outside.join("file")).unwrap(), b"private");
    }

    #[test]
    fn media_publication_contains_raced_leaf_links_and_cleans_failed_rename() {
        let fixture = Fixture::new();
        let root = fixture.0.join("media");
        let outside = fixture.0.join("outside");
        fs::write(&outside, b"private").unwrap();
        for directory in [false, true] {
            publish(&root, Path::new("file"), b"old").unwrap();
            let (parent, leaf) = parent_directory(&root, Path::new("file")).unwrap();
            let staging = staging_directory(&root).unwrap();
            let result = publish_in(&parent, &staging, &leaf, |file| {
                file.write_all(b"new")?;
                assert_eq!(fs::read(root.join("file"))?, b"old");
                fs::remove_file(root.join("file"))?;
                if directory {
                    fs::create_dir(root.join("file"))?;
                } else {
                    symlink(&outside, root.join("file"))?;
                }
                Ok(())
            });
            assert_eq!(fs::read(&outside).unwrap(), b"private");
            if directory {
                assert!(result.is_err());
                assert!(root.join("file").is_dir());
            } else {
                result.unwrap();
                assert_eq!(fs::read(root.join("file")).unwrap(), b"new");
            }
            assert_eq!(fs::read_dir(&root).unwrap().count(), 1);
            assert_eq!(
                fs::read_dir(fixture.0.join("build/runtime/media-publication"))
                    .unwrap()
                    .count(),
                0
            );
        }
    }

    #[test]
    fn media_publication_refuses_private_staging_root_and_parent_links() {
        let fixture = Fixture::new();
        let root = fixture.0.join("media");
        let outside = fixture.0.join("outside");
        let build = fixture.0.join("build");
        fs::create_dir(&outside).unwrap();
        fs::write(outside.join("secret"), b"private").unwrap();
        symlink(&outside, &build).unwrap();
        assert!(publish(&root, Path::new("file"), b"bad").is_err());
        assert!(!root.join("file").exists());
        fs::remove_file(&build).unwrap();
        fs::create_dir_all(build.join("runtime")).unwrap();
        symlink(&outside, build.join("runtime/media-publication")).unwrap();
        assert!(publish(&root, Path::new("file"), b"bad").is_err());
        assert_eq!(fs::read_dir(&outside).unwrap().count(), 1);
        assert_eq!(fs::read(outside.join("secret")).unwrap(), b"private");
        fs::remove_file(build.join("runtime/media-publication")).unwrap();
        publish(&root, Path::new("file"), b"owned").unwrap();
        assert_eq!(fs::read(root.join("file")).unwrap(), b"owned");
    }

    #[test]
    fn media_publication_refuses_invalid_reserved_and_nonregular_destinations() {
        let fixture = Fixture::new();
        let root = fixture.0.join("media");
        for path in [
            "",
            ".",
            "../outside",
            "/outside",
            "nested/../../outside",
            "file/",
            "file/.",
            "bad\0name",
            ".OOX-UPLOAD-private",
            "nested/.oox-upload-private",
        ] {
            assert!(publish(&root, Path::new(path), b"bad").is_err(), "{path:?}");
            assert!(!root.exists());
        }
        fs::create_dir(&root).unwrap();
        fs::create_dir(root.join("directory")).unwrap();
        assert!(publish(&root, Path::new("directory"), b"bad").is_err());
        assert!(std::process::Command::new("/usr/bin/mkfifo")
            .arg(root.join("fifo"))
            .status()
            .unwrap()
            .success());
        assert!(publish(&root, Path::new("fifo"), b"bad").is_err());
        assert_eq!(fs::read_dir(&root).unwrap().count(), 2);
    }
}
