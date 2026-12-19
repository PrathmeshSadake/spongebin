//! Fan speed and power draw from the Mac's system controller, and batteries of Bluetooth devices.
use serde::Serialize;

#[derive(Debug, Clone, Serialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct Sensors {
    /// Revolutions per minute, one per fan. Empty on Macs without fans.
    pub fans: Vec<u32>,
    /// Power the whole computer uses, in watts.
    pub watts: Option<f32>,
}

#[derive(Debug, Clone, Serialize)]
pub struct Device {
    pub name: String,
    pub kind: String,
    /// Label and percentage, such as ("Left", 80).
    pub levels: Vec<(String, u8)>,
}

#[cfg(not(target_os = "macos"))]
pub fn read() -> Sensors {
    Sensors::default()
}
#[cfg(target_os = "macos")]
pub use smc::read;

#[cfg(target_os = "macos")]
mod smc {
    use super::Sensors;
    use std::ffi::{c_char, c_void};

    #[repr(C)]
    #[derive(Clone, Copy, Default)]
    struct KeyInfo { size: u32, kind: u32, attributes: u8 }
    #[repr(C)]
    #[derive(Clone, Copy, Default)]
    struct Version { major: u8, minor: u8, build: u8, reserved: u8, release: u16 }
    #[repr(C)]
    #[derive(Clone, Copy, Default)]
    struct Limits { version: u16, length: u16, cpu: u32, gpu: u32, memory: u32 }
    #[repr(C)]
    #[derive(Clone, Copy, Default)]
    struct Data { key: u32, version: Version, limits: Limits, info: KeyInfo, result: u8, status: u8, command: u8, index: u32, bytes: [u8; 32] }
    const _: () = assert!(std::mem::size_of::<Data>() == 80);

    #[link(name = "IOKit", kind = "framework")]
    extern "C" {
        static mach_task_self_: u32;
        fn IOServiceMatching(name: *const c_char) -> *mut c_void;
        fn IOServiceGetMatchingService(port: u32, matching: *mut c_void) -> u32;
        fn IOServiceOpen(service: u32, task: u32, kind: u32, connection: *mut u32) -> i32;
        fn IOServiceClose(connection: u32) -> i32;
        fn IOObjectRelease(object: u32) -> i32;
        fn IOConnectCallStructMethod(connection: u32, selector: u32, input: *const c_void, input_size: usize, output: *mut c_void, output_size: *mut usize) -> i32;
    }

    struct Smc(u32);
    impl Drop for Smc {
        fn drop(&mut self) {
            unsafe { IOServiceClose(self.0) };
        }
    }
    impl Smc {
        fn open() -> Option<Smc> {
            // SAFETY: plain IOKit calls. The matching dictionary is consumed by the lookup.
            unsafe {
                let service = IOServiceGetMatchingService(0, IOServiceMatching(c"AppleSMC".as_ptr()));
                if service == 0 {
                    return None;
                }
                let mut c = 0;
                let r = IOServiceOpen(service, mach_task_self_, 0, &mut c);
                IOObjectRelease(service);
                (r == 0).then_some(Smc(c))
            }
        }
        fn call(&self, input: &Data) -> Option<Data> {
            let mut out = Data::default();
            let mut n = std::mem::size_of::<Data>();
            // SAFETY: both pointers refer to 80-byte structs, the size the driver expects.
            let r = unsafe { IOConnectCallStructMethod(self.0, 2, (input as *const Data).cast(), n, (&mut out as *mut Data).cast(), &mut n) };
            (r == 0 && out.result == 0).then_some(out)
        }
        fn read(&self, key: &str) -> Option<f32> {
            let key = u32::from_be_bytes(key.as_bytes().try_into().ok()?);
            let info = self.call(&Data { key, command: 9, ..Default::default() })?.info;
            let b = self.call(&Data { key, info: KeyInfo { size: info.size, ..Default::default() }, command: 5, ..Default::default() })?.bytes;
            match &info.kind.to_be_bytes() {
                b"flt " => Some(f32::from_le_bytes([b[0], b[1], b[2], b[3]])),
                b"fpe2" => Some(u16::from_be_bytes([b[0], b[1]]) as f32 / 4.0),
                b"sp78" => Some(i16::from_be_bytes([b[0], b[1]]) as f32 / 256.0),
                b"ui8 " => Some(b[0] as f32),
                _ => None,
            }
        }
    }

    pub fn read() -> Sensors {
        let Some(s) = Smc::open() else { return Sensors::default() };
        let n = s.read("FNum").unwrap_or(0.0) as u32;
        Sensors {
            fans: (0..n.min(8)).filter_map(|i| s.read(&format!("F{i}Ac"))).map(|v| v.max(0.0) as u32).collect(),
            watts: s.read("PSTR").filter(|w| (0.1..1000.0).contains(w)),
        }
    }
}

/// Takes about a second, so it's asked for separately from the live readings.
pub fn devices() -> Vec<Device> {
    if !cfg!(target_os = "macos") {
        return vec![];
    }
    let out = crate::sys::run("/usr/sbin/system_profiler", &["SPBluetoothDataType", "-json"]).unwrap_or_default();
    parse_devices(&out)
}

fn parse_devices(json: &str) -> Vec<Device> {
    let j: serde_json::Value = serde_json::from_str(json).unwrap_or_default();
    let mut v = vec![];
    for c in j["SPBluetoothDataType"].as_array().into_iter().flatten() {
        for d in c["device_connected"].as_array().into_iter().flatten().filter_map(|d| d.as_object()) {
            for (name, p) in d {
                let levels: Vec<(String, u8)> = [("Main", "Battery"), ("Left", "Left"), ("Right", "Right"), ("Case", "Case")].iter()
                    .filter_map(|(k, label)| Some((label.to_string(), p[format!("device_batteryLevel{k}")].as_str()?.trim_end_matches('%').trim().parse().ok()?))).collect();
                if !levels.is_empty() {
                    v.push(Device { name: name.clone(), kind: p["device_minorType"].as_str().unwrap_or("Bluetooth device").into(), levels });
                }
            }
        }
    }
    v
}

#[cfg(test)]
mod tests {
    #[test]
    fn bluetooth() {
        let d = super::parse_devices(r#"{"SPBluetoothDataType":[{"device_connected":[{"My Buds":{"device_batteryLevelLeft":"80%","device_batteryLevelCase":"55 %","device_minorType":"Headphones"}},{"No battery":{}}]}]}"#);
        assert_eq!(d.len(), 1);
        assert_eq!(d[0].levels, vec![("Left".to_string(), 80), ("Case".to_string(), 55)]);
    }
}
