#[cfg(target_os = "macos")]
use crate::{paths, Safety};
use crate::{size, Item};
#[cfg(target_os = "macos")]
use rayon::prelude::*;
use serde::Serialize;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct App {
    pub id: String,
    pub name: String,
    pub bundle_id: String,
    pub version: String,
    pub path: PathBuf,
    pub size: u64,
    pub last_used: Option<u64>,
    pub publisher: String,
    /// Change in size since it was first measured a day or more ago.
    pub growth: Option<i64>,
    /// Windows only: the command the app registered for removing itself.
    #[serde(skip)]
    pub uninstall: Option<String>,
}

#[cfg(target_os = "macos")]
pub fn info(app: &Path) -> Option<plist::Dictionary> {
    plist::Value::from_file(app.join("Contents/Info.plist")).ok()?.into_dictionary()
}

#[cfg(target_os = "macos")]
fn bundles() -> Vec<PathBuf> {
    let mut v = vec![];
    for root in [PathBuf::from("/Applications"), paths::home().join("Applications")] {
        for p in paths::children(&root) {
            if p.extension().is_some_and(|e| e == "app") {
                v.push(p);
            } else if p.is_dir() {
                v.extend(paths::children(&p).into_iter().filter(|c| c.extension().is_some_and(|e| e == "app")));
            }
        }
    }
    v.retain(|p| !p.symlink_metadata().is_ok_and(|m| m.is_symlink()));
    v
}

#[cfg(target_os = "macos")]
pub fn list() -> Vec<App> {
    let b = bundles();
    let used = last_used(&b);
    let mut v: Vec<App> = b.into_par_iter().zip(used).filter_map(|(p, last_used)| {
        let d = info(&p)?;
        let s = |k: &str| d.get(k).and_then(|v| v.as_string()).unwrap_or_default().to_string();
        let bundle_id = s("CFBundleIdentifier");
        if bundle_id.starts_with("com.apple.") || bundle_id == crate::brand::get().bundle_id {
            return None;
        }
        Some(App {
            id: crate::id_for("app", &p),
            name: p.file_stem()?.to_string_lossy().into_owned(),
            version: s("CFBundleShortVersionString"),
            size: size::of(&p),
            publisher: String::new(),
            growth: None,
            uninstall: None,
            bundle_id, last_used, path: p,
        })
    }).collect();
    v.sort_by(|a, b| b.size.cmp(&a.size));
    v
}

#[cfg(target_os = "macos")]
fn last_used(apps: &[PathBuf]) -> Vec<Option<u64>> {
    if apps.is_empty() {
        return vec![];
    }
    // mdls answers for every app in one go, separated by NUL: "2026-12-01 10:11:12 +0000" or "(null)".
    let mut c = crate::sys::command("/usr/bin/mdls");
    c.args(["-raw", "-name", "kMDItemLastUsedDate"]).args(apps);
    let out = crate::sys::run_for(&mut c, std::time::Duration::from_secs(20)).unwrap_or_default();
    let mut v: Vec<_> = out.split('\0').map(parse_date).collect();
    v.resize(apps.len(), None);
    v
}

#[cfg(any(target_os = "macos", test))]
fn parse_date(s: &str) -> Option<u64> {
    let n: Vec<i64> = s.split(|c: char| !c.is_ascii_digit()).filter(|x| !x.is_empty()).map(|x| x.parse().unwrap_or(0)).collect();
    let [y, m, d, h, mi, se, ..] = n[..] else { return None };
    // Days from civil date (Howard Hinnant's algorithm).
    let y2 = if m <= 2 { y - 1 } else { y };
    let era = y2.div_euclid(400);
    let yoe = y2 - era * 400;
    let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + d - 1;
    let days = era * 146_097 + yoe * 365 + yoe / 4 - yoe / 100 + doy - 719_468;
    u64::try_from(days * 86_400 + h * 3600 + mi * 60 + se).ok()
}

/// The app and everything it left in the Library, each as its own row to review.
#[cfg(target_os = "macos")]
pub fn parts(app: &App) -> Vec<Item> {
    let mut v = vec![];
    let mut main = Item::new("uninstall", &app.name, app.path.clone());
    main.what = "The app itself.".into();
    main.rebuild = "Install it again to get it back.".into();
    main.size = app.size;
    main.safety = Safety::Safe;
    main.selected = true;
    v.push(main);

    let id = &app.bundle_id;
    // A bundle id that isn't a full reverse-DNS name is too vague to match folders by.
    let id_ok = id.matches('.').count() >= 2 && crate::sys::plain_token(id);
    let another_copy = id_ok && bundles().iter().any(|b| *b != app.path
        && info(b).is_some_and(|d| d.get("CFBundleIdentifier").and_then(|v| v.as_string()) == Some(id)));
    if another_copy {
        v[0].note = Some("Another copy is installed, so its shared data is kept".into());
        return v;
    }
    let lib = paths::home().join("Library");
    let mut add = |p: PathBuf, what: &str, certain: bool| {
        if p.symlink_metadata().is_err() || paths::privacy_gated(&p) || v.iter().any(|i| i.paths[0] == p) {
            return;
        }
        let mut i = Item::new("uninstall", &paths::file_name(&p), p.clone());
        i.what = what.into();
        i.rebuild = if certain { "Only this app uses it." } else { "Matched by name, so check that it belongs to this app." }.into();
        i.size = size::of(&p);
        i.safety = if certain { Safety::Safe } else { Safety::Review };
        i.selected = certain;
        v.push(i);
    };
    if id_ok {
        add(lib.join("Caches").join(id), "Cache", true);
        add(lib.join("Caches").join(format!("{id}.ShipIt")), "Update cache", true);
        add(lib.join("Preferences").join(format!("{id}.plist")), "Preferences", true);
        add(lib.join("Saved Application State").join(format!("{id}.savedState")), "Saved windows", true);
        add(lib.join("HTTPStorages").join(id), "Web storage", true);
        add(lib.join("HTTPStorages").join(format!("{id}.binarycookies")), "Cookies", true);
        add(lib.join("WebKit").join(id), "Web data", true);
        add(lib.join("Logs").join(id), "Logs", true);
        add(lib.join("Application Support").join(id), "App data", true);
        add(lib.join("Containers").join(id), "App data (sandbox)", true);
        add(lib.join("Application Scripts").join(id), "Scripts", true);
        for p in paths::children(&lib.join("LaunchAgents")) {
            let n = paths::file_name(&p);
            if n == format!("{id}.plist") || n.starts_with(&format!("{id}.")) {
                add(p, "Background item", true);
            }
        }
        for p in paths::children(&lib.join("Group Containers")) {
            if paths::file_name(&p).ends_with(&format!(".{id}")) {
                add(p, "Shared app data", false);
            }
        }
    }
    if app.name.len() >= 4 {
        add(lib.join("Application Support").join(&app.name), "App data, which can include your files and settings", false);
        add(lib.join("Caches").join(&app.name), "Cache", false);
        add(lib.join("Logs").join(&app.name), "Logs", false);
    }
    v
}

/// Fills in how much each app grew, and remembers today's sizes for next time.
pub fn compare(apps: &mut [App]) {
    type Seen = std::collections::HashMap<String, (u64, u64)>;
    let file = crate::paths::data_dir().join("maps").join("apps.json");
    let mut seen: Seen = std::fs::read(&file).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default();
    let now = crate::now();
    for a in apps.iter_mut().filter(|a| a.size > 0) {
        match seen.get(&a.id) {
            Some((t, old)) if now.saturating_sub(*t) > crate::DAY => {
                a.growth = Some(a.size as i64 - *old as i64);
                if now - t > 30 * crate::DAY {
                    seen.insert(a.id.clone(), (now, a.size)); // compare against the last month or so
                }
            }
            Some(_) => {}
            None => { seen.insert(a.id.clone(), (now, a.size)); }
        }
    }
    let _ = std::fs::create_dir_all(file.parent().unwrap());
    let _ = std::fs::write(file, serde_json::to_vec(&seen).unwrap());
}

/// App icon as a PNG data URL.
#[cfg(target_os = "macos")]
pub fn icon(app: &Path) -> Option<String> {
    let name = info(app)?.get("CFBundleIconFile")?.as_string()?.to_string();
    let mut icns = app.join("Contents/Resources").join(&name);
    if icns.extension().is_none_or(|e| e != "icns") {
        icns = app.join("Contents/Resources").join(format!("{name}.icns"));
    }
    let dir = paths::data_dir().join("icons");
    std::fs::create_dir_all(&dir).ok()?;
    let out = dir.join(format!("{}.png", crate::id_for(&paths::mtime(&icns)?.to_string(), &icns)));
    if !out.is_file() {
        let mut c = crate::sys::command("/usr/bin/sips");
        c.args(["-s", "format", "png", "-z", "64", "64"]).arg(&icns).arg("--out").arg(&out);
        crate::sys::run_for(&mut c, std::time::Duration::from_secs(10)).ok()?;
    }
    Some(format!("data:image/png;base64,{}", base64(&std::fs::read(out).ok()?)))
}

#[cfg(target_os = "macos")]
fn base64(b: &[u8]) -> String {
    const T: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    b.chunks(3).flat_map(|c| {
        let n = (c[0] as u32) << 16 | (*c.get(1).unwrap_or(&0) as u32) << 8 | *c.get(2).unwrap_or(&0) as u32;
        (0..4).map(move |i| if i <= c.len() { T[(n >> (18 - 6 * i) & 63) as usize] as char } else { '=' })
    }).collect()
}

#[cfg(windows)]
pub fn list() -> Vec<App> {
    use winreg::{enums::*, RegKey};
    const U: &str = r"Software\Microsoft\Windows\CurrentVersion\Uninstall";
    const W: &str = r"Software\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall";
    let mut v: Vec<App> = vec![];
    for (hive, key) in [(HKEY_CURRENT_USER, U), (HKEY_LOCAL_MACHINE, U), (HKEY_LOCAL_MACHINE, W)] {
        let Ok(root) = RegKey::predef(hive).open_subkey(key) else { continue };
        for name in root.enum_keys().flatten() {
            let Ok(k) = root.open_subkey(&name) else { continue };
            let s = |n: &str| k.get_value::<String, _>(n).unwrap_or_default();
            let title = s("DisplayName");
            if title.is_empty() || s("UninstallString").is_empty() || k.get_value::<u32, _>("SystemComponent").unwrap_or(0) == 1
                || v.iter().any(|a| a.name == title) {
                continue;
            }
            let path = PathBuf::from(s("InstallLocation"));
            v.push(App {
                id: crate::id_for("app", &PathBuf::from(format!("{key}\\{name}"))),
                name: title,
                bundle_id: name,
                version: s("DisplayVersion"),
                size: k.get_value::<u32, _>("EstimatedSize").unwrap_or(0) as u64 * 1024,
                last_used: None,
                publisher: s("Publisher"),
                growth: None,
                uninstall: Some(s("UninstallString")),
                path,
            });
        }
    }
    v.sort_by(|a, b| b.size.cmp(&a.size));
    v
}

/// On Windows the app's own uninstaller removes the program. These are the folders it tends to leave.
#[cfg(windows)]
pub fn parts(app: &App) -> Vec<Item> {
    let mut v = vec![];
    if app.name.len() < 4 || app.name.contains(['/', '\\']) {
        return v;
    }
    for var in ["APPDATA", "LOCALAPPDATA"] {
        let Some(base) = std::env::var_os(var).map(PathBuf::from) else { continue };
        let p = base.join(&app.name);
        if p.is_dir() {
            let mut i = Item::new("uninstall", &app.name, p.clone());
            i.what = "App data, which can include your files and settings".into();
            i.rebuild = "Matched by name, so check that it belongs to this app.".into();
            i.size = size::of(&p);
            v.push(i);
        }
    }
    v
}

#[cfg(windows)]
pub fn run_uninstaller(app: &App) -> Result<(), String> {
    use std::os::windows::process::CommandExt;
    let cmd = app.uninstall.as_ref().ok_or("This app has no uninstaller")?;
    let mut c = std::process::Command::new("cmd");
    c.raw_arg(format!("/C \"{cmd}\"")).creation_flags(0x0800_0000);
    c.spawn().map(drop).map_err(|e| e.to_string())
}
#[cfg(not(windows))]
pub fn run_uninstaller(_: &App) -> Result<(), String> {
    Err("Only used on Windows".into())
}
#[cfg(not(target_os = "macos"))]
pub fn icon(_: &Path) -> Option<String> {
    None
}
#[cfg(not(any(windows, target_os = "macos")))]
pub fn list() -> Vec<App> {
    vec![]
}
#[cfg(not(any(windows, target_os = "macos")))]
pub fn parts(_: &App) -> Vec<Item> {
    vec![]
}

#[cfg(test)]
mod tests {
    #[test]
    fn dates() {
        assert_eq!(super::parse_date("2026-12-19 00:00:00 +0000"), Some(1_797_638_400));
        assert_eq!(super::parse_date("(null)"), None);
    }
}
