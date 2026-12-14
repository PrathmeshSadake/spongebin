use std::path::{Path, PathBuf};

pub fn home() -> PathBuf {
    let var = if cfg!(windows) { "USERPROFILE" } else { "HOME" };
    PathBuf::from(std::env::var_os(var).unwrap_or_default())
}

pub fn data_dir() -> PathBuf {
    let base = if cfg!(windows) {
        std::env::var_os("APPDATA").map(PathBuf::from).unwrap_or_else(|| home().join("AppData/Roaming"))
    } else if cfg!(target_os = "macos") {
        home().join("Library/Application Support")
    } else {
        home().join(".config")
    };
    base.join(&crate::brand::get().data_dir)
}

/// Expands `~` and `%VAR%`. Returns None if a variable is not set, so a rule can never
/// collapse to a shorter path than its author wrote.
pub fn expand(raw: &str) -> Option<PathBuf> {
    let mut s = raw.to_string();
    if s == "~" || s.starts_with("~/") || s.starts_with("~\\") {
        let h = home();
        if h.as_os_str().is_empty() {
            return None;
        }
        s = format!("{}{}", glob::Pattern::escape(&h.to_string_lossy()), &s[1..]);
    }
    while let Some(start) = s.find('%') {
        let end = s[start + 1..].find('%')? + start + 1;
        let val = std::env::var(&s[start + 1..end]).ok().filter(|v| !v.is_empty())?;
        s = format!("{}{}{}", &s[..start], glob::Pattern::escape(&val), &s[end + 1..]);
    }
    Some(PathBuf::from(s))
}

/// Expands a rule path, including `*` wildcards, into the paths that exist.
pub fn resolve(raw: &str) -> Vec<PathBuf> {
    let Some(p) = expand(raw) else { return vec![] };
    let opts = glob::MatchOptions { case_sensitive: !cfg!(windows), require_literal_separator: true, require_literal_leading_dot: false };
    glob::glob_with(&p.to_string_lossy(), opts).map(|g| g.flatten().collect()).unwrap_or_default()
}

pub fn children(dir: &Path) -> Vec<PathBuf> {
    std::fs::read_dir(dir).map(|rd| rd.flatten().map(|e| e.path()).collect()).unwrap_or_default()
}

pub fn mtime(p: &Path) -> Option<u64> {
    let m = std::fs::symlink_metadata(p).ok()?.modified().ok()?;
    m.duration_since(std::time::UNIX_EPOCH).ok().map(|d| d.as_secs())
}

pub fn file_name(p: &Path) -> String {
    p.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default()
}

/// macOS asks the user before an app may read these. Without Full Disk Access we leave them
/// alone, so a scan never sets off a run of permission prompts.
pub fn privacy_gated(p: &Path) -> bool {
    if !cfg!(target_os = "macos") || crate::sys::full_disk_access() {
        return false;
    }
    let Ok(rel) = p.strip_prefix(home()) else { return false };
    ["Library/Containers", "Library/Group Containers", "Library/Daemon Containers", "Library/Safari",
     "Library/Mail", "Library/Messages", "Library/Calendars", "Library/Reminders", "Library/HomeKit",
     "Library/Application Support/AddressBook", "Library/Application Support/MobileSync", ".Trash"]
        .iter()
        .any(|g| rel.starts_with(g))
        || is_media_library(p)
}

/// Cloud folders: listing them can force downloads, and deleting there deletes on every device.
pub fn cloud(p: &Path) -> bool {
    p.strip_prefix(home()).is_ok_and(|rel| {
        rel.starts_with("Library/Mobile Documents") || rel.starts_with("Library/CloudStorage")
    })
}

pub fn is_media_library(p: &Path) -> bool {
    p.extension().and_then(|e| e.to_str()).is_some_and(|e| {
        matches!(e, "photoslibrary" | "musiclibrary" | "tvlibrary" | "imovielibrary" | "fcpbundle" | "logicx")
    })
}
