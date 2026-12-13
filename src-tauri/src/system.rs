//! Informações do PC lidas direto do Windows (registro e API), sem WMI nem PowerShell.
use crate::reg::{self, Val};
use crate::util;
use serde::Serialize;

#[derive(Serialize)]
pub struct Gpu {
    name: String,
    driver: String,
}

#[derive(Serialize)]
pub struct Disk {
    letter: String,
    total: u64,
    free: u64,
}

#[derive(Serialize)]
pub struct Info {
    cpu: String,
    threads: usize,
    gpus: Vec<Gpu>,
    board: String,
    os: String,
    build: String,
    ram_total: u64,
    admin: bool,
    disks: Vec<Disk>,
}

#[derive(Serialize)]
pub struct Live {
    ram_total: u64,
    ram_avail: u64,
    ram_load: u32,
    /// Memória em espera (cache), quando o Windows deixa ler.
    standby: Option<u64>,
    uptime_s: u64,
    timer_ms: f64,
}

fn s(v: Val) -> String {
    match v {
        Val::Str(s) => s.trim().to_string(),
        Val::Dword(d) => d.to_string(),
        Val::Missing => String::new(),
    }
}

pub fn info() -> Info {
    let cpu = s(reg::read(r"HKLM\HARDWARE\DESCRIPTION\System\CentralProcessor\0", "ProcessorNameString"));
    let threads = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(0);

    let class = r"HKLM\SYSTEM\CurrentControlSet\Control\Class\{4d36e968-e325-11ce-bfc1-08002be10318}";
    let mut gpus: Vec<Gpu> = reg::subkeys(class)
        .into_iter()
        .filter(|k| k.chars().all(|c| c.is_ascii_digit()))
        .filter_map(|k| {
            let key = format!("{class}\\{k}");
            let name = s(reg::read(&key, "DriverDesc"));
            let virt = ["Basic Display", "Remote", "spacedesk", "Virtual", "Parsec", "IddSample", "Meta Virtual"];
            (!name.is_empty() && !virt.iter().any(|v| name.to_lowercase().contains(&v.to_lowercase())))
                .then(|| Gpu { name, driver: s(reg::read(&key, "DriverVersion")) })
        })
        .collect();
    // Placa dedicada primeiro.
    gpus.sort_by_key(|g| !(g.name.contains("NVIDIA") || g.name.contains("RX ") || g.name.contains("Arc")));

    let bios = r"HKLM\HARDWARE\DESCRIPTION\System\BIOS";
    let board = format!("{} {}", s(reg::read(bios, "BaseBoardManufacturer")), s(reg::read(bios, "BaseBoardProduct")))
        .trim()
        .to_string();

    let nt = r"HKLM\SOFTWARE\Microsoft\Windows NT\CurrentVersion";
    let build_n: u32 = s(reg::read(nt, "CurrentBuild")).parse().unwrap_or(0);
    let mut os = s(reg::read(nt, "ProductName"));
    if build_n >= 22000 {
        os = os.replace("Windows 10", "Windows 11");
    }
    let ver = s(reg::read(nt, "DisplayVersion"));
    let ubr = s(reg::read(nt, "UBR"));
    let build = format!("{ver} · build {build_n}.{ubr}");

    Info { cpu, threads, gpus, board, os, build, ram_total: mem().0, admin: util::is_admin(), disks: disks() }
}

pub fn mem() -> (u64, u64, u32) {
    use windows_sys::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};
    unsafe {
        let mut m: MEMORYSTATUSEX = std::mem::zeroed();
        m.dwLength = std::mem::size_of::<MEMORYSTATUSEX>() as u32;
        GlobalMemoryStatusEx(&mut m);
        (m.ullTotalPhys, m.ullAvailPhys, m.dwMemoryLoad)
    }
}

fn disks() -> Vec<Disk> {
    use windows_sys::Win32::Storage::FileSystem::{GetDiskFreeSpaceExW, GetDriveTypeW, GetLogicalDrives};
    let mask = unsafe { GetLogicalDrives() };
    let mut out = Vec::new();
    for i in 0..26u32 {
        if mask & (1 << i) == 0 {
            continue;
        }
        let letter = format!("{}:", (b'A' + i as u8) as char);
        let root: Vec<u16> = format!("{letter}\\").encode_utf16().chain(Some(0)).collect();
        unsafe {
            if GetDriveTypeW(root.as_ptr()) != 3 {
                continue; // só discos fixos
            }
            let (mut avail, mut total, mut free) = (0u64, 0u64, 0u64);
            if GetDiskFreeSpaceExW(root.as_ptr(), &mut avail, &mut total, &mut free) != 0 {
                out.push(Disk { letter, total, free: avail });
            }
        }
    }
    out
}

pub fn live() -> Live {
    let (ram_total, ram_avail, ram_load) = mem();
    let uptime_s = unsafe { windows_sys::Win32::System::SystemInformation::GetTickCount64() } / 1000;
    Live { ram_total, ram_avail, ram_load, standby: crate::tools::standby_bytes(), uptime_s, timer_ms: crate::tools::timer_now_ms() }
}
