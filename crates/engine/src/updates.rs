//! App updates. This is the only part that uses the network, and only when asked to check.
use crate::sys;
use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Update {
    pub id: String,
    pub name: String,
    pub current: String,
    pub latest: String,
    /// "brew", "cask", "appstore", "sparkle", "electron" or "winget"
    pub source: &'static str,
    /// The app can install this one itself. Otherwise it opens the app or the store.
    pub direct: bool,
}

/// True if `b` is newer than `a`, comparing numbers piece by piece.
pub fn newer(a: &str, b: &str) -> bool {
    let n = |s: &str| s.split(|c: char| !c.is_ascii_digit()).filter(|x| !x.is_empty()).map(|x| x.parse::<u64>().unwrap_or(0)).collect::<Vec<_>>();
    let (mut a, mut b) = (n(a), n(b));
    let len = a.len().max(b.len());
    a.resize(len, 0);
    b.resize(len, 0);
    b > a
}

#[cfg(target_os = "macos")]
fn fetch(url: &str) -> Option<String> {
    sys::run("/usr/bin/curl", &["-fsSL", "--proto", "=https", "--proto-redir", "=https", "--max-time", "12", "--max-filesize", "8000000", "--", url]).ok()
}

#[cfg(target_os = "macos")]
pub fn check() -> Result<Vec<Update>, String> {
    use crate::apps;
    use rayon::prelude::*;
    let (brew, other) = rayon::join(brew, || {
        apps::list().into_par_iter().filter_map(|a| {
            let d = apps::info(&a.path)?;
            let s = |k: &str| d.get(k).and_then(|v| v.as_string()).map(String::from);
            if a.path.join("Contents/_MASReceipt/receipt").exists() {
                if !sys::plain_token(&a.bundle_id) {
                    return None;
                }
                let j: serde_json::Value = serde_json::from_str(&fetch(&format!("https://itunes.apple.com/lookup?bundleId={}", a.bundle_id))?).ok()?;
                let latest = j["results"][0]["version"].as_str()?.to_string();
                return newer(&a.version, &latest).then(|| Update { id: a.path.display().to_string(), name: a.name, current: a.version, latest, source: "appstore", direct: false });
            }
            if let Some(url) = std::fs::read_to_string(a.path.join("Contents/Resources/app-update.yml")).ok().and_then(|y| electron_feed(&y)) {
                let latest = yaml(&fetch(&url)?, "version")?;
                return newer(&a.version, &latest).then(|| Update { id: a.path.display().to_string(), name: a.name, current: a.version, latest, source: "electron", direct: false });
            }
            let feed = s("SUFeedURL").filter(|u| u.starts_with("https://"))?;
            let (build, shown) = appcast(&fetch(&feed)?)?;
            newer(&s("CFBundleVersion")?, &build).then(|| Update { id: a.path.display().to_string(), name: a.name, current: a.version, latest: shown, source: "sparkle", direct: false })
        }).collect::<Vec<_>>()
    });
    let mut v = brew;
    v.extend(other);
    v.sort_by_key(|u| u.name.to_lowercase());
    Ok(v)
}

#[cfg(any(target_os = "macos", test))]
fn yaml(text: &str, key: &str) -> Option<String> {
    text.lines().find_map(|l| l.strip_prefix(key)?.strip_prefix(':')).map(|v| v.trim().trim_matches(['\'', '"']).to_string()).filter(|v| !v.is_empty())
}

/// Where an Electron app looks for updates, from its app-update.yml. Only public https feeds.
#[cfg(any(target_os = "macos", test))]
fn electron_feed(y: &str) -> Option<String> {
    match yaml(y, "provider")?.as_str() {
        "github" => {
            let (o, r) = (yaml(y, "owner")?, yaml(y, "repo")?);
            (sys::plain_token(&o) && sys::plain_token(&r)).then(|| format!("https://github.com/{o}/{r}/releases/latest/download/latest-mac.yml"))
        }
        "generic" => yaml(y, "url").filter(|u| u.starts_with("https://") && !u.contains("${")).map(|u| format!("{}/latest-mac.yml", u.trim_end_matches('/'))),
        _ => None,
    }
}

/// Highest (build, display version) in a Sparkle feed. Skips beta channels.
#[cfg(any(target_os = "macos", test))]
fn appcast(xml: &str) -> Option<(String, String)> {
    let grab = |s: &str, key: &str| -> Option<String> {
        let el = s.split(&format!("<sparkle:{key}>")).nth(1).and_then(|r| r.split('<').next());
        let at = s.split(&format!("sparkle:{key}=\"")).nth(1).and_then(|r| r.split('"').next());
        el.or(at).map(|v| v.trim().to_string())
    };
    xml.split("<item").skip(1).filter(|i| !i.contains("<sparkle:channel>")).filter_map(|i| {
        let build = grab(i, "version")?;
        let shown = grab(i, "shortVersionString").unwrap_or_else(|| build.clone());
        Some((build, shown))
    }).reduce(|a, b| if newer(&a.0, &b.0) { b } else { a })
}

#[cfg(target_os = "macos")]
fn brew() -> Vec<Update> {
    let Some(brew) = sys::find_tool("brew") else { return vec![] };
    let Ok(out) = sys::run(brew, &["outdated", "--json=v2"]) else { return vec![] };
    let Ok(j) = serde_json::from_str::<serde_json::Value>(&out) else { return vec![] };
    let mut v = vec![];
    for (key, source) in [("formulae", "brew"), ("casks", "cask")] {
        for f in j[key].as_array().into_iter().flatten() {
            let name = f["name"].as_str().unwrap_or_default().to_string();
            let cur = f["installed_versions"].as_array().and_then(|a| a.last()?.as_str()).or(f["installed_versions"].as_str()).unwrap_or_default();
            v.push(Update { id: name.clone(), name, current: cur.into(), latest: f["current_version"].as_str().unwrap_or_default().into(), source, direct: true });
        }
    }
    v
}

#[cfg(not(target_os = "macos"))]
pub fn check() -> Result<Vec<Update>, String> {
    let out = sys::run("winget", &["upgrade", "--accept-source-agreements", "--disable-interactivity"]).map_err(|_| "winget isn't available. Install App Installer from the Microsoft Store.")?;
    Ok(winget_table(&out))
}

/// winget prints a table with no machine-readable option, so columns are read from the header's positions.
#[cfg(any(not(target_os = "macos"), test))]
fn winget_table(out: &str) -> Vec<Update> {
    let lines: Vec<Vec<char>> = out.lines().map(|l| l.rsplit('\r').next().unwrap_or(l).chars().collect()).collect();
    let Some(rule) = lines.iter().position(|l| l.len() > 20 && l.iter().all(|c| *c == '-')) else { return vec![] };
    let head = &lines[rule.saturating_sub(1)];
    let starts: Vec<usize> = (0..head.len()).filter(|&i| head[i] != ' ' && (i == 0 || head[i - 1] == ' ')).collect();
    if starts.len() < 4 {
        return vec![];
    }
    let cell = |l: &[char], n: usize| -> String {
        let a = starts[n].min(l.len());
        let b = starts.get(n + 1).copied().unwrap_or(l.len()).min(l.len());
        l[a..b].iter().collect::<String>().trim().to_string()
    };
    lines[rule + 1..].iter().take_while(|l| l.len() > starts[3]).map(|l| Update {
        id: cell(l, 1), name: cell(l, 0), current: cell(l, 2), latest: cell(l, 3), source: "winget", direct: true,
    }).filter(|u| sys::plain_token(&u.id.replace('+', ""))).collect()
}

pub fn install(id: &str, source: &str) -> Result<(), String> {
    match source {
        "brew" | "cask" => {
            if !sys::plain_token(&id.replace(['/', '+'], "")) || id.starts_with('-') {
                return Err("Unexpected package name".into());
            }
            let kind = if source == "cask" { "--cask" } else { "--formula" };
            sys::run(sys::find_tool("brew").ok_or("Homebrew wasn't found")?, &["upgrade", kind, id]).map(drop)
        }
        "winget" => sys::run("winget", &["upgrade", "--id", id, "--exact", "--silent", "--accept-package-agreements", "--accept-source-agreements", "--disable-interactivity"]).map(drop),
        "appstore" => sys::run("/usr/bin/open", &["macappstore://showUpdatesPage"]).map(drop),
        "sparkle" | "electron" => {
            let p = std::path::Path::new(id);
            if p.extension().is_none_or(|e| e != "app") || !p.is_dir() {
                return Err("The app wasn't found".into());
            }
            sys::run("/usr/bin/open", &["-a", id]).map(drop)
        }
        _ => Err("Unknown source".into()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn versions() {
        assert!(newer("1.9", "1.10"));
        assert!(!newer("2.0", "2.0.0"));
        assert!(!newer("2.1", "2.0.9"));
    }
    #[test]
    fn feed() {
        let x = r#"<item><enclosure sparkle:version="10" sparkle:shortVersionString="1.0"/></item>
          <item><sparkle:version>12</sparkle:version><sparkle:shortVersionString>1.2</sparkle:shortVersionString></item>
          <item><sparkle:channel>beta</sparkle:channel><sparkle:version>99</sparkle:version></item>"#;
        assert_eq!(appcast(x), Some(("12".into(), "1.2".into())));
    }
    #[test]
    fn electron() {
        assert_eq!(electron_feed("owner: a\nrepo: b\nprovider: github\n").as_deref(), Some("https://github.com/a/b/releases/latest/download/latest-mac.yml"));
        assert_eq!(electron_feed("provider: generic\nurl: 'https://x.y/z/'\n").as_deref(), Some("https://x.y/z/latest-mac.yml"));
        assert_eq!(electron_feed("provider: generic\nurl: http://x.y\n"), None);
    }
    #[test]
    fn winget() {
        let x = "Name          Id              Version  Available Source\n--------------------------------------------------\nGit           Git.Git         2.40.0   2.50.1    winget\nNotepad++     Notepad++.N++   8.5      8.6       winget\n2 upgrades available.\n";
        let v = winget_table(x);
        assert_eq!(v.len(), 2);
        assert_eq!((v[0].id.as_str(), v[0].latest.as_str()), ("Git.Git", "2.50.1"));
    }
}
