use serde::Serialize;
use std::time::{Duration, Instant};
use sysinfo::{Components, Disks, Networks, ProcessesToUpdate, System};

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Process {
    pub name: String,
    pub cpu: f32,
    pub memory: u64,
    pub path: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Battery {
    pub percent: f64,
    pub charging: bool,
    pub cycles: Option<i64>,
    /// Capacity now, as a percentage of when it was new.
    pub health: Option<f64>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Snapshot {
    pub host: String,
    pub os: String,
    pub chip: String,
    pub uptime: u64,
    pub cpu: f32,
    pub cores: Vec<f32>,
    pub memory_used: u64,
    pub memory_total: u64,
    pub swap_used: u64,
    pub disk_free: u64,
    pub disk_total: u64,
    pub read_rate: u64,
    pub write_rate: u64,
    pub down_rate: u64,
    pub up_rate: u64,
    pub temperature: Option<f32>,
    pub gpu: Option<f64>,
    pub battery: Option<Battery>,
    /// Top speed of the processor in MHz.
    pub max_mhz: u64,
    #[serde(flatten)]
    pub sensors: crate::sensors::Sensors,
    pub processes: Vec<Process>,
}

pub struct Monitor {
    sys: System,
    nets: Networks,
    comps: Components,
    last: Instant,
    slow: Option<(Instant, Option<f64>, Option<Battery>)>,
}

impl Default for Monitor {
    fn default() -> Self {
        let mut sys = System::new_all();
        sys.refresh_cpu_usage();
        Monitor { sys, nets: Networks::new_with_refreshed_list(), comps: Components::new_with_refreshed_list(), last: Instant::now(), slow: None }
    }
}

/// Free and total bytes of the disk the home folder is on.
pub fn disk() -> (u64, u64) {
    let disks = Disks::new_with_refreshed_list();
    let home = crate::paths::home();
    let data = std::path::Path::new("/System/Volumes/Data");
    let best = disks.iter().find(|d| d.mount_point() == data)
        .or_else(|| disks.iter().filter(|d| home.starts_with(d.mount_point())).max_by_key(|d| d.mount_point().as_os_str().len()));
    best.map(|d| (d.available_space(), d.total_space())).unwrap_or((0, 0))
}

impl Monitor {
    pub fn sample(&mut self, pinned: &[String]) -> Snapshot {
        let secs = self.last.elapsed().as_secs_f64().max(0.2);
        self.last = Instant::now();
        self.sys.refresh_cpu_usage();
        self.sys.refresh_memory();
        self.sys.refresh_processes(ProcessesToUpdate::All, true);
        self.nets.refresh(true);
        self.comps.refresh(false);
        // ioreg takes a moment and these values move slowly.
        if self.slow.as_ref().is_none_or(|s| s.0.elapsed() > Duration::from_secs(5)) {
            self.slow = Some((Instant::now(), gpu(), battery()));
        }
        let rate = |b: u64| (b as f64 / secs) as u64;
        let (mut down, mut up) = (0, 0);
        for (n, d) in self.nets.iter() {
            // Loopback and tunnels would count the same traffic twice.
            if !["lo", "utun", "bridge", "awdl", "llw", "ap", "anpi", "gif", "stf"].iter().any(|p| n.starts_with(p)) {
                down += d.received();
                up += d.transmitted();
            }
        }
        let (mut rd, mut wr) = (0, 0);
        let mut by_name: std::collections::HashMap<String, Process> = Default::default();
        let cores = self.sys.cpus().len().max(1) as f32;
        for p in self.sys.processes().values() {
            let io = p.disk_usage();
            rd += io.read_bytes;
            wr += io.written_bytes;
            let name = p.name().to_string_lossy().into_owned();
            let e = by_name.entry(name.clone()).or_insert_with(|| Process { name, cpu: 0.0, memory: 0, path: p.exe().map(|e| e.display().to_string()).unwrap_or_default() });
            e.cpu += p.cpu_usage() / cores;
            e.memory += p.memory();
        }
        let mut processes: Vec<_> = by_name.into_values().collect();
        processes.sort_by(|a, b| b.memory.cmp(&a.memory));
        let mut top: Vec<Process> = processes.iter().take(8).cloned().collect();
        processes.sort_by(|a, b| b.cpu.total_cmp(&a.cpu));
        for (n, p) in processes.into_iter().enumerate() {
            if (n < 8 || pinned.contains(&p.name)) && !top.iter().any(|t| t.name == p.name) {
                top.push(p);
            }
        }
        let temps: Vec<f32> = self.comps.iter().filter(|c| {
            let l = c.label().to_lowercase();
            ["cpu", "tdie", "tctl", "pacc", "eacc", "soc"].iter().any(|k| l.contains(k))
        }).filter_map(|c| c.temperature()).filter(|t| (1.0..130.0).contains(t)).collect();
        let (disk_free, disk_total) = disk();
        let (_, gpu, battery) = self.slow.clone().unwrap();
        Snapshot {
            host: System::host_name().unwrap_or_default(),
            os: System::long_os_version().unwrap_or_default(),
            chip: self.sys.cpus().first().map(|c| c.brand().to_string()).unwrap_or_default(),
            uptime: System::uptime(),
            cpu: self.sys.global_cpu_usage(),
            cores: self.sys.cpus().iter().map(|c| c.cpu_usage()).collect(),
            memory_used: self.sys.used_memory(),
            memory_total: self.sys.total_memory(),
            swap_used: self.sys.used_swap(),
            disk_free, disk_total,
            read_rate: rate(rd), write_rate: rate(wr), down_rate: rate(down), up_rate: rate(up),
            temperature: (!temps.is_empty()).then(|| temps.iter().sum::<f32>() / temps.len() as f32),
            gpu, battery, processes: top,
            max_mhz: self.sys.cpus().iter().map(|c| c.frequency()).max().unwrap_or(0),
            sensors: crate::sensors::read(),
        }
    }
}

#[cfg(target_os = "macos")]
fn ioreg(args: &[&str]) -> Option<plist::Dictionary> {
    let out = crate::sys::run("/usr/sbin/ioreg", args).ok()?;
    plist::Value::from_reader_xml(out.as_bytes()).ok()?.into_array()?.into_iter().next()?.into_dictionary()
}
#[cfg(target_os = "macos")]
fn gpu() -> Option<f64> {
    let d = ioreg(&["-a", "-r", "-d", "1", "-c", "IOAccelerator"])?;
    d.get("PerformanceStatistics")?.as_dictionary()?.get("Device Utilization %")?.as_signed_integer().map(|n| n as f64)
}
#[cfg(target_os = "macos")]
fn battery() -> Option<Battery> {
    let d = ioreg(&["-a", "-r", "-n", "AppleSmartBattery"])?;
    let n = |k: &str| d.get(k).and_then(|v| v.as_signed_integer());
    let full = n("AppleRawMaxCapacity").or(n("NominalChargeCapacity"));
    Some(Battery {
        percent: n("CurrentCapacity")? as f64 * 100.0 / n("MaxCapacity")?.max(1) as f64,
        charging: d.get("IsCharging").and_then(|v| v.as_boolean()).unwrap_or(false),
        cycles: n("CycleCount"),
        health: full.zip(n("DesignCapacity")).map(|(f, d)| (f as f64 * 100.0 / d.max(1) as f64).min(100.0)),
    })
}
#[cfg(not(target_os = "macos"))]
fn gpu() -> Option<f64> {
    None
}
#[cfg(not(target_os = "macos"))]
fn battery() -> Option<Battery> {
    None
}
