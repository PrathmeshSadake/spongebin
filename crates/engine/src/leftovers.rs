//! Files whose app is gone. Deliberately cautious: anything that could belong to an installed
//! app, or to the same developer as one, is left out, and nothing is selected by default.
use crate::Item;

#[cfg(not(target_os = "macos"))]
pub fn orphans() -> Vec<Item> {
    vec![] // Windows has no reliable link between a data folder and the app that made it.
}

#[cfg(target_os = "macos")]
pub fn orphans() -> Vec<Item> {
    use crate::{apps, paths, scan, size, sys, DAY};
    use std::collections::{BTreeMap, HashSet};
    use std::path::PathBuf;

    // Every app Spotlight knows about, wherever it is. Without that list we can't tell what's
    // installed, so we report nothing rather than guess.
    let Ok(out) = sys::run("/usr/bin/mdfind", &["kMDItemContentType == 'com.apple.application-bundle'"]) else { return vec![] };
    let mut vendors: HashSet<String> = HashSet::new();
    let vendor = |id: &str| id.to_lowercase().split('.').take(2).collect::<Vec<_>>().join(".");
    let mut found = 0;
    for app in out.lines().map(PathBuf::from).chain(apps::list().into_iter().map(|a| a.path)) {
        if let Some(id) = apps::info(&app).and_then(|d| d.get("CFBundleIdentifier")?.as_string().map(String::from)) {
            vendors.insert(vendor(&id));
            found += 1;
        }
    }
    if found < 10 {
        return vec![];
    }
    let lib = paths::home().join("Library");
    let mut by_id: BTreeMap<String, Vec<PathBuf>> = BTreeMap::new();
    for (dir, suffix) in [("Application Support", ""), ("Caches", ""), ("Preferences", ".plist"), ("Saved Application State", ".savedState"),
                          ("HTTPStorages", ""), ("WebKit", ""), ("Logs", "")] {
        for p in paths::children(&lib.join(dir)) {
            let name = paths::file_name(&p);
            let Some(id) = name.strip_suffix(suffix) else { continue };
            let id = id.strip_suffix(".binarycookies").unwrap_or(id);
            let first = id.split('.').next().unwrap_or("");
            let dns = id.matches('.').count() >= 2 && ["com", "org", "net", "io", "dev", "app", "co", "ai", "me", "de", "us"].contains(&first);
            let v = vendor(id);
            if dns && v != "com.apple" && sys::plain_token(id) && !vendors.contains(&v) {
                by_id.entry(id.to_string()).or_default().push(p);
            }
        }
    }
    by_id.into_iter().filter_map(|(id, ps)| {
        let modified = ps.iter().filter_map(|p| scan::newest(p, 2)).max();
        if modified.is_none_or(|m| crate::now().saturating_sub(m) < 30 * DAY) {
            return None; // still being written to, so something is using it
        }
        let mut i = Item::new("leftover", &id, ps[0].clone());
        i.what = "Files from an app that no longer seems to be installed.".into();
        i.rebuild = "If you reinstall the app, it starts with fresh settings.".into();
        i.size = ps.iter().map(|p| size::of(p)).sum();
        i.modified = modified;
        i.paths = ps;
        (i.size > 50_000).then_some(i)
    }).collect()
}
