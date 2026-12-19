//! Traffic per app, a speed test and Wi-Fi Low Latency. All of it uses tools that come with macOS.
use crate::sys;
use serde::Serialize;
use std::collections::HashMap;
use std::time::Duration;

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct Traffic {
    pub name: String,
    /// Bytes per second.
    pub down: u64,
    pub up: u64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Speed {
    /// Bits per second.
    pub down: f64,
    pub up: f64,
    pub latency_ms: Option<f64>,
}

pub fn supported() -> bool {
    cfg!(target_os = "macos")
}

/// Watches for one second.
pub fn by_app() -> Result<Vec<Traffic>, String> {
    if !supported() {
        return Err("Only available on a Mac".into());
    }
    let mut c = sys::command("/usr/bin/nettop");
    c.args(["-P", "-d", "-x", "-L", "2", "-s", "1", "-J", "bytes_in,bytes_out"]);
    Ok(parse(&sys::run_for(&mut c, Duration::from_secs(10))?))
}

/// nettop prints one table per sample. The last one holds the difference over the final second.
fn parse(out: &str) -> Vec<Traffic> {
    let last = out.lines().enumerate().filter(|(_, l)| l.contains("bytes_in")).map(|(n, _)| n).last().unwrap_or(0);
    let mut m: HashMap<String, (u64, u64)> = HashMap::new();
    for l in out.lines().skip(last + 1) {
        let f: Vec<&str> = l.trim_end_matches(',').split(',').collect();
        let [.., who, down, up] = f[..] else { continue };
        let (Ok(d), Ok(u)) = (down.trim().parse::<u64>(), up.trim().parse::<u64>()) else { continue };
        let name = who.rsplit_once('.').map(|(n, _)| n).unwrap_or(who); // "Google Chrome H.1234"
        let e = m.entry(name.to_string()).or_default();
        e.0 += d;
        e.1 += u;
    }
    let mut v: Vec<Traffic> = m.into_iter().filter(|(_, (d, u))| d + u > 0).map(|(name, (down, up))| Traffic { name, down, up }).collect();
    v.sort_by(|a, b| (b.down + b.up).cmp(&(a.down + a.up)).then(a.name.cmp(&b.name)));
    v.truncate(12);
    v
}

/// Apple's own test. It downloads and uploads real data for about 20 seconds.
pub fn speed_test() -> Result<Speed, String> {
    if !supported() {
        return Err("Only available on a Mac".into());
    }
    let mut c = sys::command("/usr/bin/networkQuality");
    c.arg("-c");
    let out = sys::run_for(&mut c, Duration::from_secs(60)).map_err(|_| "The test didn't finish. Check your connection.")?;
    let j: serde_json::Value = serde_json::from_str(&out).map_err(|_| "The test gave no result")?;
    Ok(Speed { down: j["dl_throughput"].as_f64().ok_or("The test gave no result")?, up: j["ul_throughput"].as_f64().unwrap_or(0.0), latency_ms: j["base_rtt"].as_f64() })
}

/// AWDL is the link behind AirDrop. It shares the Wi-Fi radio, which can cause short lag spikes.
pub fn low_latency() -> Option<bool> {
    if !supported() {
        return None;
    }
    let s = sys::run("/sbin/ifconfig", &["awdl0"]).ok()?;
    Some(!s.lines().next()?.contains("<UP,"))
}

pub fn set_low_latency(on: bool) -> Result<(), String> {
    if !supported() {
        return Err("Only available on a Mac".into());
    }
    sys::run_admin(if on { "/sbin/ifconfig awdl0 down" } else { "/sbin/ifconfig awdl0 up" }).map(drop)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn nettop() {
        let t = "time,,bytes_in,bytes_out,\n10:00,curl.12,999,999,\ntime,,bytes_in,bytes_out,\n10:01,Google Chrome H.12,100,20,\n10:01,Google Chrome H.13,50,0,\n10:01,idle.9,0,0,\n";
        assert_eq!(parse(t), vec![Traffic { name: "Google Chrome H".into(), down: 150, up: 20 }]);
    }
}
