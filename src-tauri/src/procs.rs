//! Processos (quem usa a memória), programas que abrem com o Windows e apps de fábrica.
use crate::monitor;
use crate::util;
use serde::Serialize;
use std::collections::HashMap;
use winreg::enums::*;
use winreg::{RegKey, RegValue};

// ---------------------------------------------------------------- processos

pub struct Proc {
    pub pid: u32,
    pub name: String,
}

pub fn processes() -> Vec<Proc> {
    use windows_sys::Win32::Foundation::{CloseHandle, INVALID_HANDLE_VALUE};
    use windows_sys::Win32::System::Diagnostics::ToolHelp::{
        CreateToolhelp32Snapshot, Process32FirstW, Process32NextW, PROCESSENTRY32W, TH32CS_SNAPPROCESS,
    };
    let mut v = Vec::new();
    unsafe {
        let snap = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
        if snap == INVALID_HANDLE_VALUE {
            return v;
        }
        let mut e: PROCESSENTRY32W = std::mem::zeroed();
        e.dwSize = std::mem::size_of::<PROCESSENTRY32W>() as u32;
        let mut ok = Process32FirstW(snap, &mut e) != 0;
        while ok {
            let len = e.szExeFile.iter().position(|&c| c == 0).unwrap_or(e.szExeFile.len());
            v.push(Proc { pid: e.th32ProcessID, name: String::from_utf16_lossy(&e.szExeFile[..len]) });
            ok = Process32NextW(snap, &mut e) != 0;
        }
        CloseHandle(snap);
    }
    v
}

fn working_set(pid: u32) -> u64 {
    use windows_sys::Win32::Foundation::CloseHandle;
    use windows_sys::Win32::System::ProcessStatus::{K32GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS};
    use windows_sys::Win32::System::Threading::{OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION};
    unsafe {
        let h = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
        if h.is_null() {
            return 0;
        }
        let mut c: PROCESS_MEMORY_COUNTERS = std::mem::zeroed();
        c.cb = std::mem::size_of::<PROCESS_MEMORY_COUNTERS>() as u32;
        let ok = K32GetProcessMemoryInfo(h, &mut c, c.cb) != 0;
        CloseHandle(h);
        if ok { c.WorkingSetSize as u64 } else { 0 }
    }
}

#[derive(Serialize)]
pub struct Usage {
    name: String,
    count: u32,
    bytes: u64,
}

/// Programas que mais usam RAM, somando as várias instâncias (Chrome, Discord…).
pub fn top_memory(n: usize) -> Vec<Usage> {
    let mut m: HashMap<String, (u32, u64)> = HashMap::new();
    for p in processes() {
        if p.pid <= 4 {
            continue;
        }
        let b = working_set(p.pid);
        if b == 0 {
            continue;
        }
        let name = p.name.trim_end_matches(".exe").trim_end_matches(".EXE").to_string();
        let e = m.entry(name).or_default();
        e.0 += 1;
        e.1 += b;
    }
    let mut v: Vec<Usage> = m.into_iter().map(|(name, (count, bytes))| Usage { name, count, bytes }).collect();
    v.sort_by(|a, b| b.bytes.cmp(&a.bytes));
    v.truncate(n);
    v
}

/// Reduz a memória em uso de todos os processos (as páginas voltam do disco/cache se precisarem).
pub fn trim_all() -> u64 {
    use windows_sys::Win32::Foundation::CloseHandle;
    use windows_sys::Win32::System::ProcessStatus::K32EmptyWorkingSet;
    use windows_sys::Win32::System::Threading::{OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION, PROCESS_SET_QUOTA};
    let before = crate::system::mem().1;
    for p in processes() {
        if p.pid <= 4 {
            continue;
        }
        unsafe {
            let h = OpenProcess(PROCESS_SET_QUOTA | PROCESS_QUERY_LIMITED_INFORMATION, 0, p.pid);
            if !h.is_null() {
                K32EmptyWorkingSet(h);
                CloseHandle(h);
            }
        }
    }
    crate::system::mem().1.saturating_sub(before)
}

// ---------------------------------------------------------------- inicialização

#[derive(Serialize)]
pub struct Startup {
    id: String,
    name: String,
    command: String,
    scope: &'static str,
    enabled: bool,
}

const RUN: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
const RUN32: &str = r"Software\WOW6432Node\Microsoft\Windows\CurrentVersion\Run";
const APPROVED: &str = r"Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved";

struct Src {
    hive: isize,
    key: &'static str,
    approved: &'static str,
    scope: &'static str,
}

fn sources() -> [Src; 3] {
    [
        Src { hive: HKEY_CURRENT_USER as isize, key: RUN, approved: "Run", scope: "Usuário" },
        Src { hive: HKEY_LOCAL_MACHINE as isize, key: RUN, approved: "Run", scope: "Todos os usuários" },
        Src { hive: HKEY_LOCAL_MACHINE as isize, key: RUN32, approved: "Run32", scope: "Todos os usuários" },
    ]
}

fn root(h: isize) -> RegKey {
    RegKey::predef(h as winreg::HKEY)
}

fn approved_on(hive: isize, sub: &str, name: &str) -> bool {
    root(hive)
        .open_subkey_with_flags(format!(r"{APPROVED}\{sub}"), KEY_READ | KEY_WOW64_64KEY)
        .and_then(|k| k.get_raw_value(name))
        .map(|v| v.bytes.first().map_or(true, |b| b % 2 == 0))
        .unwrap_or(true)
}

fn folder_items(dir: std::path::PathBuf, hive: isize, scope: &'static str, out: &mut Vec<Startup>) {
    let Ok(rd) = std::fs::read_dir(&dir) else { return };
    for e in rd.filter_map(Result::ok) {
        let name = e.file_name().to_string_lossy().to_string();
        if name.eq_ignore_ascii_case("desktop.ini") {
            continue;
        }
        out.push(Startup {
            id: format!("folder|{}|{}", hive, name),
            name: name.trim_end_matches(".lnk").to_string(),
            command: e.path().display().to_string(),
            scope,
            enabled: approved_on(hive, "StartupFolder", &name),
        });
    }
}

pub fn startup() -> Vec<Startup> {
    let mut out = Vec::new();
    for (i, s) in sources().iter().enumerate() {
        let Ok(k) = root(s.hive).open_subkey_with_flags(s.key, KEY_READ | KEY_WOW64_64KEY) else { continue };
        for (name, v) in k.enum_values().filter_map(Result::ok) {
            let command = String::from_utf8_lossy(&v.bytes)
                .to_string()
                .replace('\0', "");
            let command = if v.vtype == REG_SZ || v.vtype == REG_EXPAND_SZ {
                k.get_value::<String, _>(&name).unwrap_or(command)
            } else {
                command
            };
            if command.trim().is_empty() {
                continue;
            }
            out.push(Startup { id: format!("run|{i}|{name}"), enabled: approved_on(s.hive, s.approved, &name), name, command, scope: s.scope });
        }
    }
    let roam = util::env_path("APPDATA").join(r"Microsoft\Windows\Start Menu\Programs\Startup");
    let all = util::env_path("ProgramData").join(r"Microsoft\Windows\Start Menu\Programs\Startup");
    folder_items(roam, HKEY_CURRENT_USER as isize, "Usuário", &mut out);
    folder_items(all, HKEY_LOCAL_MACHINE as isize, "Todos os usuários", &mut out);
    out.sort_by_key(|s| (!s.enabled, s.name.to_lowercase()));
    out
}

/// Liga ou desliga como o Gerenciador de Tarefas faz: o item continua lá, só não abre.
pub fn set_startup(id: &str, on: bool) -> Result<Vec<Startup>, String> {
    let mut parts = id.splitn(3, '|');
    let (kind, a, name) = (parts.next().unwrap_or(""), parts.next().unwrap_or(""), parts.next().unwrap_or(""));
    let (hive, sub) = match kind {
        "run" => {
            let i: usize = a.parse().map_err(|_| "item inválido")?;
            let s = &sources()[i.min(2)];
            (s.hive, s.approved)
        }
        "folder" => (a.parse::<isize>().map_err(|_| "item inválido")?, "StartupFolder"),
        _ => return Err("item inválido".into()),
    };
    let (k, _) = root(hive)
        .create_subkey_with_flags(format!(r"{APPROVED}\{sub}"), KEY_ALL_ACCESS | KEY_WOW64_64KEY)
        .map_err(|e| e.to_string())?;
    let mut bytes = vec![if on { 2u8 } else { 3u8 }, 0, 0, 0];
    if on {
        bytes.extend_from_slice(&[0u8; 8]);
    } else {
        let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default();
        let ft = (now.as_secs() + 11_644_473_600) * 10_000_000;
        bytes.extend_from_slice(&ft.to_le_bytes());
    }
    k.set_raw_value(name, &RegValue { vtype: REG_BINARY, bytes }).map_err(|e| e.to_string())?;
    monitor::log("sistema", format!("{} {} na inicialização", name, if on { "ligado" } else { "desligado" }), 0);
    Ok(startup())
}

// ---------------------------------------------------------------- apps de fábrica

pub struct Bloat {
    pub pkg: &'static str,
    pub name: &'static str,
    pub desc: &'static str,
    pub warn: bool,
}

pub const BLOAT: &[Bloat] = &[
    Bloat { pkg: "king.com.*", name: "Candy Crush e jogos da King", desc: "Jogos que vêm instalados sozinhos.", warn: false },
    Bloat { pkg: "Microsoft.MicrosoftSolitaireCollection", name: "Solitaire", desc: "Jogos de cartas com anúncios.", warn: false },
    Bloat { pkg: "Microsoft.BingWeather", name: "Clima", desc: "App de previsão do tempo da Bing.", warn: false },
    Bloat { pkg: "Microsoft.BingNews", name: "Notícias", desc: "Feed de notícias da Microsoft.", warn: false },
    Bloat { pkg: "Microsoft.Getstarted", name: "Dicas", desc: "App de dicas que abre de vez em quando.", warn: false },
    Bloat { pkg: "Microsoft.GetHelp", name: "Obter Ajuda", desc: "Suporte online da Microsoft.", warn: false },
    Bloat { pkg: "Microsoft.MicrosoftOfficeHub", name: "Microsoft 365 (atalho)", desc: "Atalho que oferece assinatura do Office.", warn: false },
    Bloat { pkg: "Microsoft.People", name: "Pessoas", desc: "Agenda de contatos.", warn: false },
    Bloat { pkg: "Microsoft.WindowsMaps", name: "Mapas", desc: "Mapas offline.", warn: false },
    Bloat { pkg: "Microsoft.ZuneVideo", name: "Filmes e TV", desc: "Loja de filmes e séries.", warn: false },
    Bloat { pkg: "Clipchamp.Clipchamp", name: "Clipchamp", desc: "Editor de vídeo online.", warn: false },
    Bloat { pkg: "MicrosoftTeams", name: "Teams (pessoal)", desc: "Chat do Windows 11. Não afeta o Teams de trabalho.", warn: false },
    Bloat { pkg: "MSTeams", name: "Teams (novo)", desc: "Remove só se você não usa Teams.", warn: false },
    Bloat { pkg: "Microsoft.Todos", name: "To Do", desc: "Lista de tarefas.", warn: false },
    Bloat { pkg: "Microsoft.PowerAutomateDesktop", name: "Power Automate", desc: "Automação de tarefas.", warn: false },
    Bloat { pkg: "Microsoft.WindowsFeedbackHub", name: "Hub de Comentários", desc: "Envio de feedback à Microsoft.", warn: false },
    Bloat { pkg: "Microsoft.549981C3F5F10", name: "Cortana", desc: "Assistente antigo.", warn: false },
    Bloat { pkg: "Microsoft.SkypeApp", name: "Skype", desc: "Chamadas e mensagens.", warn: false },
    Bloat { pkg: "Microsoft.OutlookForWindows", name: "Outlook (novo)", desc: "Novo app de e-mail.", warn: false },
    Bloat { pkg: "Microsoft.YourPhone", name: "Vincular ao Celular", desc: "Conexão com o celular.", warn: false },
    Bloat { pkg: "Microsoft.WindowsCommunicationsApps", name: "Email e Calendário", desc: "Apps antigos de e-mail.", warn: false },
    Bloat { pkg: "Microsoft.XboxGamingOverlay", name: "Xbox Game Bar", desc: "Win+G deixa de funcionar e a gravação de clipes do Windows some.", warn: true },
];

#[derive(Serialize)]
pub struct AppxView {
    pkg: String,
    name: String,
    desc: String,
    warn: bool,
    installed: bool,
}

pub fn appx() -> Result<Vec<AppxView>, String> {
    let (code, out) = util::run_hidden(
        "powershell.exe",
        &["-NoProfile", "-NonInteractive", "-Command", "Get-AppxPackage | ForEach-Object { $_.Name }"],
    )?;
    if code != 0 {
        return Err("Não consegui listar os apps da Microsoft Store.".into());
    }
    let names: Vec<String> = out.lines().map(|l| l.trim().to_lowercase()).collect();
    let has = |pkg: &str| {
        let p = pkg.to_lowercase();
        match p.strip_suffix('*') {
            Some(pre) => names.iter().any(|n| n.starts_with(pre)),
            None => names.iter().any(|n| *n == p),
        }
    };
    Ok(BLOAT
        .iter()
        .map(|b| AppxView { pkg: b.pkg.into(), name: b.name.into(), desc: b.desc.into(), warn: b.warn, installed: has(b.pkg) })
        .collect())
}

pub fn remove_appx(pkgs: &[String]) -> Result<Vec<AppxView>, String> {
    for p in pkgs {
        let b = BLOAT.iter().find(|b| b.pkg == p).ok_or("app desconhecido")?;
        let script = format!("Get-AppxPackage -Name '{}' | Remove-AppxPackage -ErrorAction SilentlyContinue", b.pkg);
        util::run_hidden("powershell.exe", &["-NoProfile", "-NonInteractive", "-Command", &script])?;
        monitor::log("sistema", format!("App removido: {}", b.name), 0);
    }
    appx()
}
