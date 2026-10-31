use std::fs::{self, File, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

struct StagedReport {
    file: Option<File>,
    path: Option<PathBuf>,
}

impl Drop for StagedReport {
    fn drop(&mut self) {
        drop(self.file.take());
        if let Some(path) = self.path.take() {
            let _ = fs::remove_file(path);
        }
    }
}

fn validate_destination(path: &Path) -> io::Result<()> {
    match fs::symlink_metadata(path) {
        Ok(metadata) => {
            if !metadata.is_file() || metadata.file_type().is_symlink() {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    "report destination must be a regular file, not a symlink",
                ));
            }
            #[cfg(unix)]
            {
                use std::os::unix::fs::MetadataExt;
                if metadata.nlink() != 1 {
                    return Err(io::Error::new(
                        io::ErrorKind::InvalidData,
                        "report destination must have exactly one link",
                    ));
                }
            }
            Ok(())
        }
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(error),
    }
}

pub(crate) fn write_atomic(path: &Path, body: &[u8]) -> io::Result<()> {
    write_atomic_with(path, body, |temporary, destination| {
        fs::rename(temporary, destination)
    })
}

fn write_atomic_with(
    path: &Path,
    body: &[u8],
    publish: impl FnOnce(&Path, &Path) -> io::Result<()>,
) -> io::Result<()> {
    if path.file_name().is_none() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "report destination must name a file",
        ));
    }
    validate_destination(path)?;
    let parent = path
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    let mut created = None;
    for _ in 0..8 {
        let temporary = parent.join(format!(
            ".oox-report-{}-{:032x}.tmp",
            std::process::id(),
            rand::random::<u128>()
        ));
        let mut options = OpenOptions::new();
        options.write(true).create_new(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            options
                .mode(0o600)
                .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK);
        }
        match options.open(&temporary) {
            Ok(file) => {
                created = Some(StagedReport {
                    file: Some(file),
                    path: Some(temporary),
                });
                break;
            }
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => continue,
            Err(error) => return Err(error),
        }
    }
    let mut staged = created.ok_or_else(|| {
        io::Error::new(
            io::ErrorKind::AlreadyExists,
            "could not allocate a unique report temporary file",
        )
    })?;
    let file = staged.file.as_mut().unwrap();
    file.write_all(body)?;
    file.sync_all()?;
    drop(staged.file.take());
    validate_destination(path)?;
    publish(staged.path.as_ref().unwrap(), path)?;
    staged.path.take();
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Read;

    struct Fixture(PathBuf);
    impl Fixture {
        fn new() -> Self {
            let path = std::env::temp_dir().join(format!(
                "oxide-report-output-{}-{:032x}",
                std::process::id(),
                rand::random::<u128>()
            ));
            fs::create_dir(&path).unwrap();
            Self(path)
        }
        fn no_temporary_files(&self) {
            assert!(fs::read_dir(&self.0).unwrap().all(|entry| !entry
                .unwrap()
                .file_name()
                .to_string_lossy()
                .starts_with(".oox-report-")));
        }
    }
    impl Drop for Fixture {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn publishes_only_complete_staged_bytes_and_keeps_old_reader_snapshots() {
        let fixture = Fixture::new();
        let path = fixture.0.join("evidence.csv");
        let binary = (0..131089).map(|index| index as u8).collect::<Vec<_>>();
        write_atomic(&path, b"old snapshot").unwrap();
        let mut old_reader = File::open(&path).unwrap();
        for body in [binary.as_slice(), b"short", b""] {
            let old = fs::read(&path).unwrap();
            write_atomic_with(&path, body, |temporary, destination| {
                assert_eq!(temporary.parent(), destination.parent());
                assert_eq!(fs::read(destination).unwrap(), old);
                assert_eq!(fs::read(temporary).unwrap(), body);
                fs::rename(temporary, destination)
            })
            .unwrap();
            assert_eq!(fs::read(&path).unwrap(), body);
            #[cfg(unix)]
            {
                use std::os::unix::fs::{MetadataExt, PermissionsExt};
                let metadata = fs::metadata(&path).unwrap();
                assert_eq!(metadata.permissions().mode() & 0o777, 0o600);
                assert_eq!(metadata.nlink(), 1);
            }
            fixture.no_temporary_files();
        }
        let mut snapshot = Vec::new();
        old_reader.read_to_end(&mut snapshot).unwrap();
        assert_eq!(snapshot, b"old snapshot");
    }

    #[test]
    fn failed_publication_preserves_old_bytes_cleans_staging_and_recovers() {
        let fixture = Fixture::new();
        let path = fixture.0.join("evidence.csv");
        fs::write(&path, b"old complete evidence").unwrap();
        let error = write_atomic_with(&path, b"replacement evidence", |temporary, destination| {
            assert_eq!(fs::read(temporary).unwrap(), b"replacement evidence");
            assert_eq!(fs::read(destination).unwrap(), b"old complete evidence");
            Err(io::ErrorKind::PermissionDenied.into())
        })
        .unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::PermissionDenied);
        assert_eq!(fs::read(&path).unwrap(), b"old complete evidence");
        fixture.no_temporary_files();
        write_atomic(&path, b"recovered evidence").unwrap();
        assert_eq!(fs::read(&path).unwrap(), b"recovered evidence");
        fixture.no_temporary_files();
    }

    #[test]
    fn refuses_nonregular_destinations_before_staging() {
        let fixture = Fixture::new();
        let path = fixture.0.join("directory");
        fs::create_dir(&path).unwrap();
        assert!(write_atomic(&path, b"not a report").is_err());
        assert!(path.is_dir());
        fixture.no_temporary_files();
        assert!(write_atomic(&fixture.0.join("missing/report"), b"not a report").is_err());
        fixture.no_temporary_files();
    }
}
