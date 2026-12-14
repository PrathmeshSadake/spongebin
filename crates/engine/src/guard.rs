//! The last check before anything is removed. Every delete in the app goes through `check`,
//! whatever the rule, screen or CLI command that asked for it.
use crate::paths::{self, home};
use crate::settings::Settings;
use std::path::{Component, Path, PathBuf};

/// These folders themselves may never be removed. Things inside them may.
const KEEP_FOLDERS: &[&str] = &[
    "", "Desktop", "Documents", "Downloads", "Movies", "Music", "Pictures", "Public", "Videos", "Applications",
    "Library", "Library/Caches", "Library/Logs", "Library/Preferences", "Library/Application Support",
    "Library/Containers", "Library/Group Containers", "Library/LaunchAgents", "Library/Developer",
    "Library/Saved Application State", "Library/HTTPStorages", "Library/WebKit", ".config", ".cache", ".local",
    ".local/share", ".local/bin", ".Trash", "AppData", "AppData/Local", "AppData/Roaming", "AppData/LocalLow",
    "AppData/Local/Temp", "AppData/Local/Programs",
];

/// Nothing inside these is ever removed: credentials, mail, messages, cloud files.
const KEEP_TREES: &[&str] = &[
    ".ssh", ".gnupg", ".aws", ".kube", ".password-store", "Library/Keychains", "Library/Mail", "Library/Messages",
    "Library/Mobile Documents", "Library/CloudStorage", "Library/Accounts", "Library/Calendars",
    "Library/Application Support/AddressBook", "Library/Application Support/com.apple.TCC",
    "Library/Application Support/1Password", "Library/Application Support/Bitwarden",
    "AppData/Roaming/Microsoft/Credentials", "AppData/Roaming/Microsoft/Crypto",
    "AppData/Roaming/Microsoft/Protect", "AppData/Local/Microsoft/Credentials", "OneDrive",
];

/// Places outside the home folder where removal is allowed. Only things inside, never the folder.
fn outside_home() -> Vec<PathBuf> {
    if cfg!(windows) {
        let win = std::env::var("SystemRoot").unwrap_or_else(|_| "C:\\Windows".into());
        vec![PathBuf::from(&win).join("Temp"), PathBuf::from(&win).join("SoftwareDistribution").join("Download")]
    } else {
        ["/Applications", "/Library/Caches", "/Library/Logs", "/private/var/folders", "/private/tmp"]
            .iter().map(PathBuf::from).collect()
    }
}

/// Resolves symlinks in the parent folders but not the final name: removing a link removes the link.
fn canonical(p: &Path) -> Result<PathBuf, String> {
    let name = p.file_name().ok_or("This path has no name")?;
    let parent = p.parent().ok_or("This is the root of a disk")?;
    let parent = parent.canonicalize().map_err(|e| format!("Can't verify the folder: {e}"))?;
    Ok(plain(parent.join(name)))
}

/// Windows canonical paths start with \\?\, which breaks prefix comparisons.
fn plain(p: PathBuf) -> PathBuf {
    match p.to_str().and_then(|s| s.strip_prefix(r"\\?\")) {
        Some(s) => PathBuf::from(s),
        None => p,
    }
}

/// Case-insensitive comparison: the default file systems on both platforms ignore case.
fn lower(p: &Path) -> PathBuf {
    PathBuf::from(p.to_string_lossy().to_lowercase())
}
fn within(p: &Path, base: &Path) -> bool {
    lower(p).starts_with(lower(base))
}
fn same(a: &Path, b: &Path) -> bool {
    lower(a) == lower(b)
}

pub fn check(path: &Path, settings: &Settings) -> Result<(), String> {
    if !path.is_absolute() || path.components().any(|c| matches!(c, Component::ParentDir | Component::CurDir)) {
        return Err("Not a plain absolute path".into());
    }
    let home = plain(home().canonicalize().map_err(|_| "Can't find the home folder")?);
    // Check both spellings: a path can look harmless while a parent link leads somewhere else.
    let real = canonical(path)?;

    if within(&home, &real) {
        return Err("This contains your home folder".into());
    }
    if real.components().any(|c| c.as_os_str().eq_ignore_ascii_case(".git")) {
        return Err("This is Git history".into());
    }
    if paths::is_media_library(&real) || real.ancestors().any(paths::is_media_library) {
        return Err("This is a photo or media library".into());
    }
    if within(&real, &home) {
        for f in KEEP_FOLDERS {
            if same(&real, &home.join(f)) {
                return Err("This is a standard folder".into());
            }
        }
        for t in KEEP_TREES {
            let t = home.join(t);
            if within(&real, &t) || within(&t, &real) {
                return Err("This holds credentials, messages or cloud files".into());
            }
        }
    } else if !outside_home().iter().any(|b| within(&real, b) && !same(&real, b)) {
        return Err("This is outside the folders the app may change".into());
    }
    let data = paths::data_dir();
    if within(&real, &data) || within(&data, &real) {
        return Err("This holds the app's own settings".into());
    }
    for keep in &settings.protected {
        let k = canonical(keep).unwrap_or_else(|_| keep.clone());
        if within(&real, &k) || within(&k, &real) || within(path, keep) || within(keep, path) {
            return Err(format!("Protected by you: {}", keep.display()));
        }
    }
    Ok(())
}
