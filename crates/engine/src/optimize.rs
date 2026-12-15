//! One-off maintenance tasks. Every command here is a constant.
use crate::sys;
use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Task {
    pub id: &'static str,
    pub group: &'static str,
    pub name: &'static str,
    pub what: &'static str,
    pub admin: bool,
    pub selected: bool,
    /// Why it can't or needn't run right now.
    pub skip: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct Outcome {
    pub id: String,
    pub ok: bool,
    pub message: String,
}

fn t(id: &'static str, group: &'static str, name: &'static str, what: &'static str, admin: bool, selected: bool) -> Task {
    Task { id, group, name, what, admin, selected, skip: None }
}

pub fn tasks() -> Vec<Task> {
    let mut v = if cfg!(windows) {
        vec![
            t("win-dns", "system", "Clear the DNS cache", "Helps when a site has moved and won't load.", false, true),
            t("win-icons", "system", "Refresh icons", "Fixes blank or wrong icons.", false, true),
            t("win-store", "system", "Reset the Microsoft Store cache", "Helps when Store downloads get stuck. Opens the Store.", false, false),
            t("win-components", "system", "Clean up old Windows components", "Removes replaced versions of Windows files. Can take several minutes.", true, false),
            t("win-trim", "system", "Optimize the system drive", "Runs TRIM on SSDs, or defragments a hard disk.", true, false),
        ]
    } else {
        vec![
            t("quicklook", "system", "Refresh Quick Look", "Fixes missing or wrong file previews.", false, true),
            t("launchservices", "system", "Rebuild the Open With menu", "Removes duplicates and apps that are gone.", false, true),
            t("dock", "system", "Restart the Dock and Finder", "Clears icon glitches. Finder windows close for a moment.", false, false),
            t("fonts", "system", "Clear your font caches", "Fixes garbled text. Takes effect after you log in again.", false, false),
            t("dns", "system", "Clear the DNS cache", "Helps when a site has moved and won't load.", true, true),
            t("icons", "system", "Rebuild the icon cache", "Fixes blank or wrong app icons.", true, false),
            t("spotlight", "system", "Rebuild the Spotlight index", "Fixes missing search results. Search is incomplete and the Mac works harder for an hour or more.", true, false),
        ]
    };
    v.extend([
        t("docker", "developer", "Docker: remove unused build cache and stopped containers", "Keeps volumes, tagged images and running containers.", false, false),
        t("brew", "developer", "Homebrew: remove old versions", "Deletes outdated packages and downloads.", false, false),
        t("simctl", "developer", "Xcode: delete unavailable simulators", "Removes simulators whose iOS version is no longer installed.", false, false),
        t("pnpm", "developer", "pnpm: prune the store", "Removes packages that no project uses.", false, false),
    ]);
    for task in &mut v {
        task.skip = why_skip(task.id);
    }
    v.retain(|t| !(cfg!(windows) && ["brew", "simctl"].contains(&t.id)));
    v
}

fn why_skip(id: &str) -> Option<String> {
    let missing = |tool: &str, name: &str| sys::find_tool(tool).is_none().then(|| format!("{name} isn't installed"));
    match id {
        "docker" => missing("docker", "Docker").or_else(|| {
            let mut c = sys::command(sys::find_tool("docker")?);
            c.args(["version", "--format", "{{.Server.Version}}"]);
            sys::run_for(&mut c, std::time::Duration::from_secs(4)).err().map(|_| "Docker isn't running".into())
        }),
        "brew" => missing("brew", "Homebrew"),
        "pnpm" => missing("pnpm", "pnpm"),
        "simctl" => {
            let dev = sys::run("/usr/bin/xcode-select", &["-p"]).unwrap_or_default();
            (!dev.contains(".app/")).then(|| "The full Xcode app isn't selected".into())
        }
        "spotlight" => sys::run("/usr/bin/pmset", &["-g", "batt"]).is_ok_and(|s| s.contains("Battery Power"))
            .then(|| "Connect to power first. This is heavy work for a battery.".into()),
        _ => None,
    }
}

const LSREGISTER: &str = "/System/Library/Frameworks/CoreServices.framework/Frameworks/LaunchServices.framework/Support/lsregister";

fn admin_script(id: &str) -> Option<&'static str> {
    Some(match id {
        "dns" => "/usr/bin/dscacheutil -flushcache && /usr/bin/killall -HUP mDNSResponder",
        "icons" => "/bin/rm -rf /Library/Caches/com.apple.iconservices.store && /usr/bin/killall Dock",
        "spotlight" => "/usr/bin/mdutil -E /",
        "win-components" => "dism /Online /Cleanup-Image /StartComponentCleanup",
        "win-trim" => "defrag %SystemDrive% /O",
        _ => return None,
    })
}

fn run_user(id: &str) -> Result<String, String> {
    let tool = |n: &str| sys::find_tool(n).ok_or(format!("{n} wasn't found"));
    match id {
        "quicklook" => sys::run("/usr/bin/qlmanage", &["-r"]).and_then(|_| sys::run("/usr/bin/qlmanage", &["-r", "cache"])),
        "launchservices" => sys::run(LSREGISTER, &["-gc", "-r", "-domain", "local", "-domain", "user"]),
        "dock" => sys::run("/usr/bin/killall", &["Dock"]).and_then(|_| sys::run("/usr/bin/killall", &["Finder"])),
        "fonts" => sys::run("/usr/bin/atsutil", &["databases", "-removeUser"]),
        "docker" => {
            let d = tool("docker")?;
            sys::run(&d, &["container", "prune", "-f"]).and_then(|_| sys::run(&d, &["builder", "prune", "-f"]))
        }
        "brew" => sys::run(tool("brew")?, &["cleanup", "-s"]),
        "pnpm" => sys::run(tool("pnpm")?, &["store", "prune"]),
        "simctl" => sys::run("/usr/bin/xcrun", &["simctl", "delete", "unavailable"]),
        "win-dns" => sys::run("ipconfig", &["/flushdns"]),
        "win-icons" => sys::run("ie4uinit.exe", &["-show"]),
        "win-store" => sys::run("wsreset.exe", &[]),
        _ => Err("Unknown task".into()),
    }
}

pub fn run(ids: &[String], mut progress: impl FnMut(&Outcome)) -> Vec<Outcome> {
    let all = tasks();
    let mut out = vec![];
    let mut admin = vec![];
    let mut push = |out: &mut Vec<Outcome>, id: &str, r: Result<String, String>| {
        let o = match r {
            Ok(_) => Outcome { id: id.into(), ok: true, message: "Done".into() },
            Err(e) => Outcome { id: id.into(), ok: false, message: e.lines().last().unwrap_or_default().to_string() },
        };
        progress(&o);
        out.push(o);
    };
    for task in all.iter().filter(|t| ids.iter().any(|i| i == t.id)) {
        if let Some(why) = &task.skip {
            push(&mut out, task.id, Err(format!("Skipped. {why}")));
        } else if task.admin {
            admin.push(task.id);
        } else {
            push(&mut out, task.id, run_user(task.id));
        }
    }
    if !admin.is_empty() {
        // All of them in one script, so there is one password prompt. Each reports for itself.
        if cfg!(windows) {
            let script = admin.iter().filter_map(|i| admin_script(i)).collect::<Vec<_>>().join(" & ");
            let r = sys::run_admin(&script);
            admin.iter().for_each(|id| push(&mut out, id, r.clone()));
        } else {
            let script = admin.iter().filter_map(|i| admin_script(i).map(|s| format!("if ( {s} ) >/dev/null 2>&1; then echo ok:{i}; else echo failed:{i}; fi"))).collect::<Vec<_>>().join("; ");
            let r = sys::run_admin(&script);
            for id in admin {
                let one = match &r {
                    Ok(s) if s.contains(&format!("ok:{id}")) => Ok(String::new()),
                    Ok(_) => Err("macOS reported an error".into()),
                    Err(e) => Err(e.clone()),
                };
                push(&mut out, id, one);
            }
        }
    }
    out
}

/// Local Time Machine snapshots, by date stamp.
pub fn snapshots() -> Vec<String> {
    if !cfg!(target_os = "macos") {
        return vec![];
    }
    sys::run("/usr/bin/tmutil", &["listlocalsnapshotdates", "/"]).unwrap_or_default().lines()
        .map(str::trim).filter(|l| l.starts_with(|c: char| c.is_ascii_digit()) && sys::plain_token(l)).map(String::from).collect()
}

pub fn delete_snapshots(dates: &[String]) -> Result<(), String> {
    let known = snapshots();
    if dates.is_empty() || dates.iter().any(|d| !known.contains(d)) {
        return Err("These snapshots no longer exist. Refresh the list.".into());
    }
    let script = dates.iter().map(|d| format!("/usr/bin/tmutil deletelocalsnapshots {d}")).collect::<Vec<_>>().join(" && ");
    sys::run_admin(&script).map(drop)
}
