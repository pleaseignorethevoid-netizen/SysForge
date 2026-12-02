//! Small Win32 FFI surface (kernel32/powrprof) so we don't pull in a large bindings crate.

use std::ffi::c_void;

#[repr(C)]
#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub struct Guid {
    pub data1: u32,
    pub data2: u16,
    pub data3: u16,
    pub data4: [u8; 8],
}

impl Guid {
    pub fn parse(s: &str) -> Option<Self> {
        let h: String = s.chars().filter(|c| c.is_ascii_hexdigit()).collect();
        if h.len() != 32 {
            return None;
        }
        let b = |i: usize, n: usize| u64::from_str_radix(&h[i..i + n], 16).ok();
        let mut data4 = [0u8; 8];
        for (k, d) in data4.iter_mut().enumerate() {
            *d = b(16 + k * 2, 2)? as u8;
        }
        Some(Guid { data1: b(0, 8)? as u32, data2: b(8, 4)? as u16, data3: b(12, 4)? as u16, data4 })
    }

    pub fn to_string(self) -> String {
        let d = self.data4;
        format!(
            "{:08x}-{:04x}-{:04x}-{:02x}{:02x}-{:02x}{:02x}{:02x}{:02x}{:02x}{:02x}",
            self.data1, self.data2, self.data3, d[0], d[1], d[2], d[3], d[4], d[5], d[6], d[7]
        )
    }
}

#[repr(C)]
struct MemoryStatusEx {
    length: u32,
    memory_load: u32,
    total_phys: u64,
    avail_phys: u64,
    total_page_file: u64,
    avail_page_file: u64,
    total_virtual: u64,
    avail_virtual: u64,
    avail_extended_virtual: u64,
}

#[repr(C)]
struct PowerThrottlingState {
    version: u32,
    control_mask: u32,
    state_mask: u32,
}

#[link(name = "kernel32")]
extern "system" {
    fn GlobalMemoryStatusEx(buf: *mut MemoryStatusEx) -> i32;
    fn GetTickCount64() -> u64;
    fn OpenProcess(access: u32, inherit: i32, pid: u32) -> isize;
    fn CloseHandle(h: isize) -> i32;
    fn SetProcessInformation(h: isize, class: i32, info: *const c_void, size: u32) -> i32;
    fn SetPriorityClass(h: isize, class: u32) -> i32;
    fn LoadLibraryW(name: *const u16) -> isize;
    fn GetProcAddress(module: isize, name: *const u8) -> *const c_void;
}

/// (total bytes, available bytes, load %)
pub fn memory() -> (u64, u64, u32) {
    let mut m = MemoryStatusEx {
        length: std::mem::size_of::<MemoryStatusEx>() as u32,
        memory_load: 0,
        total_phys: 0,
        avail_phys: 0,
        total_page_file: 0,
        avail_page_file: 0,
        total_virtual: 0,
        avail_virtual: 0,
        avail_extended_virtual: 0,
    };
    unsafe { GlobalMemoryStatusEx(&mut m) };
    (m.total_phys, m.avail_phys, m.memory_load)
}

pub fn uptime_secs() -> u64 {
    unsafe { GetTickCount64() / 1000 }
}

const PROCESS_SET_INFORMATION: u32 = 0x0200;
const PROCESS_POWER_THROTTLING: i32 = 4;
const THROTTLE_EXECUTION_SPEED: u32 = 0x1;

pub enum Qos {
    /// Never throttle (good for the game).
    High,
    /// EcoQoS: efficiency cores / lower clocks (good for background apps).
    Eco,
    /// Let Windows decide (restore).
    Default,
}

/// Sets the process's power-throttling QoS. Returns false if the process couldn't be opened.
pub fn set_process_qos(pid: u32, qos: Qos) -> bool {
    let (control, state) = match qos {
        Qos::High => (THROTTLE_EXECUTION_SPEED, 0),
        Qos::Eco => (THROTTLE_EXECUTION_SPEED, THROTTLE_EXECUTION_SPEED),
        Qos::Default => (0, 0),
    };
    unsafe {
        let h = OpenProcess(PROCESS_SET_INFORMATION, 0, pid);
        if h == 0 {
            return false;
        }
        let st = PowerThrottlingState { version: 1, control_mask: control, state_mask: state };
        let ok = SetProcessInformation(
            h,
            PROCESS_POWER_THROTTLING,
            &st as *const _ as *const c_void,
            std::mem::size_of::<PowerThrottlingState>() as u32,
        ) != 0;
        CloseHandle(h);
        ok
    }
}

pub const PRIORITY_NORMAL: u32 = 0x20;
pub const PRIORITY_HIGH: u32 = 0x80;

pub fn set_priority(pid: u32, class: u32) -> bool {
    unsafe {
        let h = OpenProcess(PROCESS_SET_INFORMATION, 0, pid);
        if h == 0 {
            return false;
        }
        let ok = SetPriorityClass(h, class) != 0;
        CloseHandle(h);
        ok
    }
}

// ---- Power mode overlay (the Settings > Power > "Power mode" slider). Undocumented powrprof exports.

pub const OVERLAY_BEST_PERFORMANCE: &str = "ded574b5-45a0-4f42-8737-46345c09c238";

type SetOverlay = unsafe extern "system" fn(*const Guid) -> u32;
type GetOverlay = unsafe extern "system" fn(*mut Guid) -> u32;

fn powrprof(name: &str) -> Option<*const c_void> {
    let lib: Vec<u16> = "powrprof.dll".encode_utf16().chain(Some(0)).collect();
    let sym: Vec<u8> = name.bytes().chain(Some(0)).collect();
    unsafe {
        let h = LoadLibraryW(lib.as_ptr());
        if h == 0 {
            return None;
        }
        let p = GetProcAddress(h, sym.as_ptr());
        (!p.is_null()).then_some(p)
    }
}

pub fn get_power_overlay() -> Option<Guid> {
    let f: GetOverlay = unsafe { std::mem::transmute(powrprof("PowerGetEffectiveOverlayScheme")?) };
    let mut g = Guid::default();
    (unsafe { f(&mut g) } == 0).then_some(g)
}

pub fn set_power_overlay(g: Guid) -> bool {
    let Some(p) = powrprof("PowerSetActiveOverlayScheme") else { return false };
    let f: SetOverlay = unsafe { std::mem::transmute(p) };
    unsafe { f(&g) == 0 }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn guid_round_trip() {
        let g = Guid::parse(OVERLAY_BEST_PERFORMANCE).unwrap();
        assert_eq!(g.to_string(), OVERLAY_BEST_PERFORMANCE);
        assert_eq!(Guid::parse("00000000-0000-0000-0000-000000000000").unwrap(), Guid::default());
    }

    #[test]
    fn reads_memory_and_overlay() {
        let (total, avail, _) = memory();
        assert!(total > avail && avail > 0);
        assert!(uptime_secs() > 0);
        // Reading the overlay must not crash; it may be None on desktops without the slider.
        let _ = get_power_overlay();
    }
}
