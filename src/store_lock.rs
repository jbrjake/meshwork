//! One writer at a time, and whole files for every reader.
//!
//! A verb that writes reads a task file, edits the text and writes it
//! back; two of them on one file, or on two documents of one bundle, each
//! write over what the other read. [`hold`] takes an exclusive advisory
//! lock on the store's `config.toml` — a file every store has, so the lock
//! adds none — and the process keeps it until [`release`] or its exit.
//! [`write`] replaces a file by rename, so a reader that takes no lock
//! still never opens one half written. `config.toml` itself is written in
//! place: a rename would hand the next verb a file nobody holds.

use std::fs::File;
use std::path::Path;
use std::sync::Mutex;
use std::time::{Duration, Instant};

/// How long a verb waits for another to finish before it gives up.
const PATIENCE: Duration = Duration::from_secs(30);
const POLL: Duration = Duration::from_millis(2);

static HELD: Mutex<Option<File>> = Mutex::new(None);

/// Take the store's write lock, waiting for a verb that holds it. Held
/// already, or no store at `root` yet: nothing to do.
///
/// # Errors
/// Another process kept the lock past [`PATIENCE`], or the lock failed.
pub fn hold(root: &Path) -> Result<(), String> {
    let mut held = HELD
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    if held.is_some() {
        return Ok(());
    }
    let config = crate::store::tasks_dir(root).join("config.toml");
    let Ok(file) = File::open(&config) else {
        return Ok(());
    };
    let since = Instant::now();
    loop {
        match file.try_lock() {
            Ok(()) => break,
            Err(std::fs::TryLockError::WouldBlock) if since.elapsed() < PATIENCE => {
                std::thread::sleep(POLL);
            }
            Err(std::fs::TryLockError::WouldBlock) => {
                return Err(format!(
                    "another meshwork process has held this store's write lock for {}s \
                     \u{2014} nothing was written; run the verb again when it has ended",
                    PATIENCE.as_secs()
                ));
            }
            Err(std::fs::TryLockError::Error(e)) => {
                return Err(format!("{}: lock: {e}", config.display()));
            }
        }
    }
    *held = Some(file);
    Ok(())
}

/// Give the lock up — before a verify runs, which may take minutes and
/// may itself call a verb. The caller takes it again and reads again.
pub fn release() {
    HELD.lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .take();
}

/// Replace `path` with `text` by writing a sibling and renaming it over.
///
/// # Errors
/// I/O; the sibling is removed and `path` is as it was.
pub fn write(path: &Path, text: &str) -> std::io::Result<()> {
    let name = path.file_name().unwrap_or_default().to_string_lossy();
    let tmp = path.with_file_name(format!(".{name}.tmp-{}", std::process::id()));
    std::fs::write(&tmp, text)
        .and_then(|()| std::fs::rename(&tmp, path))
        .inspect_err(|_| {
            let _ = std::fs::remove_file(&tmp);
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn write_replaces_whole_and_leaves_no_sibling() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("zz-a1-t.md");
        std::fs::write(&path, "old").unwrap();
        write(&path, "new").unwrap();
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "new");
        assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 1);
    }

    #[test]
    fn write_into_a_missing_directory_fails_clean() {
        let dir = tempfile::tempdir().unwrap();
        assert!(write(&dir.path().join("gone/zz-a1-t.md"), "x").is_err());
        assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 0);
    }
}
