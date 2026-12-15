//! Things that start on their own: launch agents and daemons on macOS, Run keys on Windows.
#[cfg(target_os = "macos")]
use crate::sys;
use serde::Serialize;
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Entry {
    pub id: String,
    pub label: String,
    pub program: String,
    /// "user", "all" (every user) or "system" (background service, needs administrator)
    pub scope: &'static str,
    pub enabled: bool,
    /// The program it starts no longer exists.
    pub broken: bool,
    pub removable: bool,
    pub path: PathBuf,
}

#[cfg(target_os = "macos")]
fn uid() -> u32 {
    unsafe { libc::getuid() }
}

#[cfg(target_os = "macos")]
pub fn list() -> Vec<Entry> {
    use crate::paths;
    let disabled = |domain: &str| sys::run("/bin/launchctl", &["print-disabled", domain]).unwrap_or_default();
    let user_off = disabled(&format!("gui/{}", uid()));
    let sys_off = disabled("system");
    let mut v = vec![];
    for (dir, scope) in [(paths::home().join("Library/LaunchAgents"), "user"), ("/Library/LaunchAgents".into(), "all"), ("/Library/LaunchDaemons".into(), "system")] {
        for path in paths::children(&dir) {
            if path.extension().is_none_or(|e| e != "plist") {
                continue;
            }
            let Some(d) = plist::Value::from_file(&path).ok().and_then(|v| v.into_dictionary()) else { continue };
            let Some(label) = d.get("Label").and_then(|l| l.as_string()).map(String::from) else { continue };
            let program = d.get("Program").and_then(|p| p.as_string())
                .or_else(|| d.get("ProgramArguments")?.as_array()?.first()?.as_string()).unwrap_or_default().to_string();
            let off = if scope == "system" { &sys_off } else { &user_off };
            let enabled = !off.lines().any(|l| l.contains(&format!("\"{label}\"")) && (l.contains("=> disabled") || l.contains("=> true")));
            v.push(Entry {
                id: crate::id_for("startup", &path),
                broken: program.starts_with('/') && !std::path::Path::new(&program).exists(),
                removable: scope == "user",
                label, program, scope, enabled, path,
            });
        }
    }
    v.sort_by_key(|e| (e.scope != "user", e.label.to_lowercase()));
    v
}

#[cfg(target_os = "macos")]
pub fn set_enabled(id: &str, on: bool) -> Result<(), String> {
    let e = list().into_iter().find(|e| e.id == id).ok_or("It no longer exists")?;
    if !sys::plain_token(&e.label) {
        return Err("Its name has unusual characters, so it can't be changed here".into());
    }
    let domain = if e.scope == "system" { "system".to_string() } else { format!("gui/{}", uid()) };
    let target = format!("{domain}/{}", e.label);
    let verb = if on { "enable" } else { "disable" };
    if e.scope == "system" {
        // Takes effect at the next restart. Stopping a running service midway can break its app.
        return sys::run_admin(&format!("/bin/launchctl {verb} {target}")).map(drop);
    }
    sys::run("/bin/launchctl", &[verb, &target])?;
    // Best effort: it may already be loaded or unloaded.
    let _ = if on { sys::run("/bin/launchctl", &["bootstrap", &domain, &e.path.to_string_lossy()]) } else { sys::run("/bin/launchctl", &["bootout", &target]) };
    Ok(())
}

#[cfg(target_os = "macos")]
pub fn remove(id: &str) -> Result<(), String> {
    let e = list().into_iter().find(|e| e.id == id).ok_or("It no longer exists")?;
    if !e.removable {
        return Err("Turn it off instead. Its app manages this file.".into());
    }
    crate::guard::check(&e.path, &crate::settings::load()?)?;
    if sys::plain_token(&e.label) {
        let _ = sys::run("/bin/launchctl", &["bootout", &format!("gui/{}/{}", uid(), e.label)]);
    }
    let size = crate::size::of(&e.path);
    let to = crate::files::trash(&e.path)?;
    let run = format!("{}-startup", crate::now());
    crate::history::append(&[crate::history::Entry {
        id: format!("{run}-0"), run, time: crate::now(), name: format!("Startup item: {}", e.label), path: e.path, size,
        action: "trash".into(), trashed_to: to, error: None, restored: false,
    }])
}

#[cfg(windows)]
mod win {
    use super::*;
    use winreg::{enums::*, RegKey, RegValue};
    const RUN: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
    const APPROVED: &str = r"Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run";

    pub fn list() -> Vec<Entry> {
        let mut v = vec![];
        for (hive, scope) in [(HKEY_CURRENT_USER, "user"), (HKEY_LOCAL_MACHINE, "all")] {
            let root = RegKey::predef(hive);
            let Ok(run) = root.open_subkey(RUN) else { continue };
            let approved = root.open_subkey(APPROVED).ok();
            for (name, _) in run.enum_values().flatten() {
                // Task Manager's convention: an odd first byte means turned off.
                let off = approved.as_ref().and_then(|a| a.get_raw_value(&name).ok()).is_some_and(|r| r.bytes.first().is_some_and(|b| b & 1 == 1));
                v.push(Entry {
                    id: crate::id_for(scope, &PathBuf::from(&name)),
                    program: run.get_value::<String, _>(&name).unwrap_or_default(),
                    label: name, scope, enabled: !off, broken: false, removable: false, path: PathBuf::new(),
                });
            }
        }
        v
    }

    pub fn set_enabled(id: &str, on: bool) -> Result<(), String> {
        let e = list().into_iter().find(|e| e.id == id).ok_or("It no longer exists")?;
        let hive = if e.scope == "user" { HKEY_CURRENT_USER } else { HKEY_LOCAL_MACHINE };
        let (k, _) = RegKey::predef(hive).create_subkey(APPROVED).map_err(|_| "Needs administrator rights. Change it in Task Manager instead.")?;
        let mut bytes = vec![0u8; 12];
        bytes[0] = if on { 2 } else { 3 };
        k.set_raw_value(&e.label, &RegValue { vtype: REG_BINARY, bytes: bytes.into() }).map_err(|e| e.to_string())
    }
}
#[cfg(windows)]
pub use win::{list, set_enabled};

#[cfg(not(any(windows, target_os = "macos")))]
pub fn list() -> Vec<Entry> {
    vec![]
}
#[cfg(not(any(windows, target_os = "macos")))]
pub fn set_enabled(_: &str, _: bool) -> Result<(), String> {
    Err("Not supported on this system".into())
}
#[cfg(not(target_os = "macos"))]
pub fn remove(_: &str) -> Result<(), String> {
    Err("Turn it off instead".into())
}
