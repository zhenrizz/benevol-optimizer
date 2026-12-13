//! Uso de CPU, ping e histórico das otimizações feitas pelo Benevol.
use crate::util;
use serde::{Deserialize, Serialize};
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

// ---------------------------------------------------------------- CPU

static LAST_CPU: Mutex<Option<(u64, u64)>> = Mutex::new(None);

fn ft(f: windows_sys::Win32::Foundation::FILETIME) -> u64 {
    ((f.dwHighDateTime as u64) << 32) | f.dwLowDateTime as u64
}

/// Porcentagem de CPU em uso desde a última chamada.
pub fn cpu_percent() -> f32 {
    use windows_sys::Win32::Foundation::FILETIME;
    use windows_sys::Win32::System::Threading::GetSystemTimes;
    let z = FILETIME { dwLowDateTime: 0, dwHighDateTime: 0 };
    let (mut idle, mut kernel, mut user) = (z, z, z);
    if unsafe { GetSystemTimes(&mut idle, &mut kernel, &mut user) } == 0 {
        return 0.0;
    }
    let (idle, total) = (ft(idle), ft(kernel) + ft(user)); // kernel já inclui o idle
    let mut g = LAST_CPU.lock().unwrap();
    let pct = match *g {
        Some((pi, pt)) if total > pt => {
            let dt = (total - pt) as f32;
            (100.0 * (1.0 - (idle - pi) as f32 / dt)).clamp(0.0, 100.0)
        }
        _ => 0.0,
    };
    *g = Some((idle, total));
    pct
}

// ---------------------------------------------------------------- ping

/// Tempo de resposta (ms) de um ping ICMP, ou None se não respondeu.
pub fn ping(ip: [u8; 4], timeout_ms: u32) -> Option<u32> {
    use windows_sys::Win32::NetworkManagement::IpHelper::{IcmpCloseHandle, IcmpCreateFile, IcmpSendEcho, ICMP_ECHO_REPLY};
    unsafe {
        let h = IcmpCreateFile();
        if h.is_null() || h as isize == -1 {
            return None;
        }
        let data = *b"benevol-ping";
        let mut buf = vec![0u8; std::mem::size_of::<ICMP_ECHO_REPLY>() + data.len() + 8];
        let n = IcmpSendEcho(
            h,
            u32::from_le_bytes(ip),
            data.as_ptr() as *const _,
            data.len() as u16,
            std::ptr::null(),
            buf.as_mut_ptr() as *mut _,
            buf.len() as u32,
            timeout_ms,
        );
        IcmpCloseHandle(h);
        if n == 0 {
            return None;
        }
        let r = &*(buf.as_ptr() as *const ICMP_ECHO_REPLY);
        (r.Status == 0).then_some(r.RoundTripTime)
    }
}

// ---------------------------------------------------------------- histórico

#[derive(Serialize, Deserialize, Clone)]
pub struct Event {
    /// Segundos desde 1970.
    t: u64,
    /// ajuste, memoria, limpeza, rede, jogo, energia, sistema
    kind: String,
    text: String,
    /// Bytes liberados, quando houver.
    #[serde(default)]
    bytes: u64,
}

static HIST: Mutex<()> = Mutex::new(());

fn path() -> std::path::PathBuf {
    util::data_dir().join("history.json")
}

pub fn history() -> Vec<Event> {
    std::fs::read_to_string(path()).ok().and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default()
}

pub fn log(kind: &str, text: impl Into<String>, bytes: u64) {
    let _g = HIST.lock().unwrap();
    let mut h = history();
    let t = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
    h.insert(0, Event { t, kind: kind.into(), text: text.into(), bytes });
    h.truncate(300);
    let _ = std::fs::write(path(), serde_json::to_string(&h).unwrap_or_default());
}
