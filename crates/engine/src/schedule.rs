//! A scheduled sweep opens the app and scans. It never removes anything by itself.
use crate::{brand, sys};
use std::path::Path;

fn label() -> String {
    format!("{}.sweep", brand::get().bundle_id)
}

#[cfg(target_os = "macos")]
pub fn set(when: &str, exe: &Path) -> Result<(), String> {
    let file = crate::paths::home().join("Library/LaunchAgents").join(format!("{}.plist", label()));
    let domain = format!("gui/{}", unsafe { libc::getuid() });
    let _ = sys::run("/bin/launchctl", &["bootout", &format!("{domain}/{}", label())]);
    if when == "off" {
        let _ = std::fs::remove_file(&file);
        return Ok(());
    }
    let mut at = plist::Dictionary::new();
    at.insert("Hour".into(), 11.into());
    at.insert("Minute".into(), 0.into());
    at.insert(if when == "monthly" { "Day" } else { "Weekday" }.into(), 1.into());
    let mut d = plist::Dictionary::new();
    d.insert("Label".into(), label().into());
    d.insert("StartCalendarInterval".into(), plist::Value::Dictionary(at));
    d.insert("ProgramArguments".into(), plist::Value::Array(vec![exe.display().to_string().into(), "--scan".into()]));
    std::fs::create_dir_all(file.parent().unwrap()).map_err(|e| e.to_string())?;
    plist::Value::Dictionary(d).to_file_xml(&file).map_err(|e| e.to_string())?;
    sys::run("/bin/launchctl", &["bootstrap", &domain, &file.to_string_lossy()]).map(drop)
}

#[cfg(not(target_os = "macos"))]
pub fn set(when: &str, exe: &Path) -> Result<(), String> {
    if when == "off" {
        let _ = sys::run("schtasks", &["/Delete", "/F", "/TN", &label()]);
        return Ok(());
    }
    let cmd = format!("\"{}\" --scan", exe.display());
    let (every, day) = if when == "monthly" { ("MONTHLY", "1") } else { ("WEEKLY", "MON") };
    sys::run("schtasks", &["/Create", "/F", "/TN", &label(), "/SC", every, "/D", day, "/ST", "11:00", "/TR", &cmd]).map(drop)
}
