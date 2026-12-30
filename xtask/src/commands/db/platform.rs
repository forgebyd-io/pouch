//! OS-specific filesystem details for the inherited Compose ownership lease.

use std::{
    fs::File,
    io,
    path::{Path, PathBuf},
};

use super::DbResult;

#[cfg(windows)]
pub(super) use dunce::canonicalize;
#[cfg(unix)]
pub(super) use std::fs::canonicalize;

pub(super) fn same_path(label: &str, expected: &Path) -> bool {
    let path = Path::new(label);
    path == expected || canonicalize(path).is_ok_and(|path: PathBuf| path == expected)
}

pub(super) fn open_marker(path: &Path, create: bool) -> DbResult<Option<File>> {
    let file = match open(path, create, true) {
        Ok(file) => file,
        Err(error) if error.kind() == io::ErrorKind::NotFound && !create => return Ok(None),
        Err(error) if is_contended(&error) => {
            return Err(format!("run is still active: {}", path.display()));
        }
        Err(error) => return Err(format!("open owned run marker {}: {error}", path.display())),
    };
    let meta = file.metadata().map_err(|error| error.to_string())?;
    if !meta.is_file() || !private(&meta, 0o600) {
        return Err(format!(
            "expected private owned run marker: {}",
            path.display()
        ));
    }
    #[cfg(unix)]
    match lock(&file) {
        Ok(true) => {}
        Ok(false) => return Ok(None),
        Err(error) if is_contended(&error) => {
            return Err(format!("run is still active: {}", path.display()));
        }
        Err(error) => return Err(format!("lock {}: {error}", path.display())),
    }
    // Windows acquired its lease when the marker was opened.
    Ok(Some(file))
}

pub(super) fn open_log(path: &Path) -> io::Result<File> {
    let file = open(path, false, false)?;
    let meta = file.metadata()?;
    if !meta.is_file() || !private(&meta, 0o600) {
        return Err(io::Error::other(
            "expected private regular diagnostics file",
        ));
    }
    file.set_len(0)?;
    Ok(file)
}

#[cfg(unix)]
pub(super) use unix::{create_directory, private};
#[cfg(unix)]
use unix::{is_contended, lock, open};

#[cfg(unix)]
mod unix {
    use rustix::{
        fs::{FlockOperation, Mode, OFlags, flock},
        process::getuid,
    };
    use std::{
        fs::{DirBuilder, File, Metadata},
        io,
        os::unix::fs::{DirBuilderExt, MetadataExt},
        path::Path,
    };

    pub(super) fn open(path: &Path, create: bool, marker: bool) -> io::Result<File> {
        let mut flags = OFlags::RDWR | OFlags::NOFOLLOW | OFlags::CLOEXEC | OFlags::NONBLOCK;
        if marker && create {
            flags |= OFlags::CREATE | OFlags::EXCL;
        } else if !marker {
            flags |= OFlags::CREATE;
        }
        Ok(File::from(rustix::fs::open(
            path,
            flags,
            Mode::RUSR | Mode::WUSR,
        )?))
    }

    pub(in crate::commands::db) fn create_directory(path: &Path) -> io::Result<()> {
        DirBuilder::new().mode(0o700).create(path)
    }

    pub(in crate::commands::db) fn private(meta: &Metadata, mode: u32) -> bool {
        meta.uid() == getuid().as_raw() && meta.mode() & 0o777 == mode
    }

    pub(super) fn lock(file: &File) -> io::Result<bool> {
        flock(file, FlockOperation::NonBlockingLockExclusive)?;
        Ok(file.metadata()?.nlink() != 0)
    }

    pub(super) fn is_contended(error: &io::Error) -> bool {
        error.kind() == io::ErrorKind::WouldBlock
    }
}

#[cfg(windows)]
pub(super) use windows::{create_directory, private};
#[cfg(windows)]
pub(super) fn require_active_marker(path: &Path) -> DbResult {
    let meta = path.symlink_metadata().map_err(|error| error.to_string())?;
    if meta.is_file()
        && private(&meta, 0o600)
        && open(path, false, true).is_err_and(|error| is_contended(&error))
    {
        return Ok(());
    }
    Err(format!("expected an active run marker: {}", path.display()))
}
#[cfg(windows)]
use windows::{is_contended, open};

#[cfg(windows)]
mod windows {
    use std::{
        fs::{self, File, Metadata, OpenOptions},
        io,
        os::windows::fs::{MetadataExt, OpenOptionsExt},
        path::Path,
    };

    const FILE_SHARE_DELETE: u32 = 0x0000_0004;
    const FILE_FLAG_OPEN_REPARSE_POINT: u32 = 0x0020_0000;
    const FILE_ATTRIBUTE_REPARSE_POINT: u32 = 0x0000_0400;
    const ERROR_SHARING_VIOLATION: i32 = 32;

    pub(super) fn open(path: &Path, create: bool, marker: bool) -> io::Result<File> {
        let mut options = OpenOptions::new();
        options
            .read(true)
            .write(true)
            .custom_flags(FILE_FLAG_OPEN_REPARSE_POINT);
        if marker {
            // Deny new readers and writers for the lifetime of the open file
            // object, including inherited handles. Allow its owner to unlink it
            // as the last cleanup step while still holding the lease.
            options.create_new(create).share_mode(FILE_SHARE_DELETE);
        } else {
            options.create(true);
        }
        options.open(path)
    }

    pub(in crate::commands::db) fn create_directory(path: &Path) -> io::Result<()> {
        fs::create_dir(path)
    }

    pub(in crate::commands::db) fn private(meta: &Metadata, _mode: u32) -> bool {
        // The per-user temporary directory supplies the Windows ACL. Reject
        // reparse points before using any directory or record as a cleanup target.
        meta.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT == 0
    }

    pub(super) fn is_contended(error: &io::Error) -> bool {
        error.raw_os_error() == Some(ERROR_SHARING_VIOLATION)
    }
}
