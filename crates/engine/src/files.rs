//! Moving to the Trash, deleting, and putting back.
use std::path::{Path, PathBuf};

/// Moves to the Trash and returns where it ended up, when the system tells us.
#[cfg(target_os = "macos")]
pub fn trash(p: &Path) -> Result<Option<PathBuf>, String> {
    use objc2_foundation::{NSFileManager, NSString, NSURL};
    let s = p.to_str().ok_or("The name can't be read as text")?;
    let moved = objc2::rc::autoreleasepool(|_| {
        let url = NSURL::fileURLWithPath(&NSString::from_str(s));
        let mut out = None;
        NSFileManager::defaultManager()
            .trashItemAtURL_resultingItemURL_error(&url, Some(&mut out))
            .map_err(|e| e.localizedDescription().to_string())?;
        Ok(out.and_then(|u| u.path()).map(|p| PathBuf::from(p.to_string())))
    });
    if moved.is_err() && p.starts_with("/Applications") && p.extension().is_some_and(|e| e == "app") {
        return finder_trash(s).map(|_| None);
    }
    moved
}

/// App Store apps belong to the system, so only Finder can remove them. It asks for the password itself.
#[cfg(target_os = "macos")]
fn finder_trash(path: &str) -> Result<(), String> {
    let script = ["on run argv", "tell application \"Finder\" to delete (POSIX file (item 1 of argv) as alias)", "end run"];
    let mut args: Vec<&str> = script.iter().flat_map(|l| ["-e", *l]).collect();
    args.push(path);
    crate::sys::run("/usr/bin/osascript", &args).map(drop).map_err(|e| {
        if e.contains("-128") { "You cancelled".into() }
        else if e.contains("-1743") { "macOS didn't allow this app to use Finder. Allow it in System Settings > Privacy & Security > Automation.".into() }
        else { e }
    })
}
#[cfg(windows)]
pub fn trash(p: &Path) -> Result<Option<PathBuf>, String> {
    trash::delete(p).map(|_| None).map_err(|e| e.to_string())
}
#[cfg(not(any(target_os = "macos", windows)))]
pub fn trash(_: &Path) -> Result<Option<PathBuf>, String> {
    Err("Trash isn't supported on this system".into())
}

/// Deletes for good. Never follows symlinks: a link is removed, its target is not.
pub fn delete(p: &Path) -> Result<(), String> {
    let m = std::fs::symlink_metadata(p).map_err(|e| e.to_string())?;
    let r = if m.is_dir() { std::fs::remove_dir_all(p) } else { std::fs::remove_file(p) };
    r.map_err(|e| match e.kind() {
        std::io::ErrorKind::PermissionDenied => "Not allowed. The file may be in use or need more access.".into(),
        _ => e.to_string(),
    })
}

pub fn put_back(original: &Path, trashed: Option<&Path>) -> Result<(), String> {
    if std::fs::symlink_metadata(original).is_ok() {
        return Err("Something new is already in its place".into());
    }
    #[cfg(windows)]
    {
        let _ = trashed;
        let mut found: Vec<_> = trash::os_limited::list().map_err(|e| e.to_string())?
            .into_iter().filter(|i| i.original_path() == original).collect();
        found.sort_by_key(|i| i.time_deleted);
        let last = found.pop().ok_or("It's no longer in the Recycle Bin")?;
        return trash::os_limited::restore_all([last]).map_err(|e| e.to_string());
    }
    #[cfg(not(windows))]
    {
        let t = trashed.ok_or("It's not known where this was moved")?;
        if let Some(parent) = original.parent() {
            std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        std::fs::rename(t, original).map_err(|e| match e.kind() {
            std::io::ErrorKind::NotFound => "It's no longer in the Trash".into(),
            std::io::ErrorKind::PermissionDenied => "macOS blocked access to the Trash. Allow Full Disk Access, or drag it back from the Trash.".to_string(),
            _ => e.to_string(),
        })
    }
}
