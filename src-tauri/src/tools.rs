//! Ferramentas: timer do sistema, limpeza de RAM em espera, plano de energia, limpeza de
//! arquivos, ponto de restauração e início com o Windows.
use crate::reg::{self, Val};
use crate::util;
use serde::{Deserialize, Serialize};
use std::ffi::c_void;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::Mutex;

#[link(name = "ntdll")]
extern "system" {
    fn NtSetTimerResolution(desired: u32, set: u8, current: *mut u32) -> i32;
    fn NtQueryTimerResolution(min: *mut u32, max: *mut u32, current: *mut u32) -> i32;
    fn NtSetSystemInformation(class: i32, info: *mut c_void, len: u32) -> i32;
    fn NtQuerySystemInformation(class: i32, info: *mut c_void, len: u32, ret: *mut u32) -> i32;
}

const SYSTEM_MEMORY_LIST_INFORMATION: i32 = 80;
const MEMORY_PURGE_STANDBY_LIST: u32 = 4;

// ---------------------------------------------------------------- preferências

#[derive(Serialize, Deserialize, Clone, Default)]
pub struct Settings {
    /// Resolução do timer em unidades de 100 ns (5000 = 0,5 ms). 0 = padrão do Windows.
    #[serde(default)]
    pub timer: u32,
    #[serde(default)]
    pub auto_purge: bool,
    /// Limpa a RAM em espera quando a memória livre cai abaixo disso (MB).
    #[serde(default = "default_purge_mb")]
    pub purge_below_mb: u32,
    #[serde(default)]
    pub extra_games: Vec<crate::games::Extra>,
    /// Limpeza automática de temporários a cada N minutos (0 = desligada).
    #[serde(default)]
    pub auto_clean_min: u32,
    #[serde(default)]
    pub gamemode: crate::gamemode::Config,
}

fn default_purge_mb() -> u32 {
    1024
}

static SETTINGS: Mutex<Option<Settings>> = Mutex::new(None);

pub fn settings() -> Settings {
    let mut g = SETTINGS.lock().unwrap();
    if g.is_none() {
        let s = std::fs::read_to_string(util::data_dir().join("settings.json"))
            .ok()
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or(Settings { purge_below_mb: default_purge_mb(), ..Default::default() });
        *g = Some(s);
    }
    g.clone().unwrap()
}

pub fn save_settings(f: impl FnOnce(&mut Settings)) -> Settings {
    let mut s = settings();
    f(&mut s);
    let _ = std::fs::write(util::data_dir().join("settings.json"), serde_json::to_string_pretty(&s).unwrap());
    *SETTINGS.lock().unwrap() = Some(s.clone());
    s
}

/// Fica na bandeja ao fechar se algo precisa do processo vivo.
pub fn keep_alive() -> bool {
    let s = settings();
    s.timer != 0 || s.auto_purge || s.auto_clean_min != 0 || s.gamemode.enabled
}

// ---------------------------------------------------------------- timer

static TIMER_HELD: AtomicU32 = AtomicU32::new(0);

#[derive(Serialize)]
pub struct Timer {
    min_ms: f64,
    max_ms: f64,
    current_ms: f64,
    requested: u32,
}

pub fn timer_now_ms() -> f64 {
    let (mut a, mut b, mut c) = (0u32, 0u32, 0u32);
    unsafe { NtQueryTimerResolution(&mut a, &mut b, &mut c) };
    c as f64 / 10_000.0
}

pub fn timer_info() -> Timer {
    let (mut coarse, mut fine, mut cur) = (0u32, 0u32, 0u32);
    unsafe { NtQueryTimerResolution(&mut coarse, &mut fine, &mut cur) };
    Timer { min_ms: fine as f64 / 10_000.0, max_ms: coarse as f64 / 10_000.0, current_ms: cur as f64 / 10_000.0, requested: settings().timer }
}

/// Pede (ou solta) a resolução do timer. Vale enquanto o app estiver aberto.
pub fn set_timer(hundred_ns: u32) -> Timer {
    set_timer_temp(hundred_ns);
    save_settings(|s| s.timer = hundred_ns);
    timer_info()
}

/// Segura (ou solta) a resolução sem gravar nas preferências (usado pelo Modo Jogo).
pub fn set_timer_temp(hundred_ns: u32) {
    let mut cur = 0u32;
    let held = TIMER_HELD.swap(0, Ordering::SeqCst);
    if held != 0 {
        unsafe { NtSetTimerResolution(held, 0, &mut cur) };
    }
    if hundred_ns != 0 {
        unsafe { NtSetTimerResolution(hundred_ns, 1, &mut cur) };
        TIMER_HELD.store(hundred_ns, Ordering::SeqCst);
    }
}

#[derive(Serialize)]
pub struct SleepTest {
    avg_ms: f64,
    max_ms: f64,
}

/// Mede quanto um Sleep(1 ms) realmente dorme: mostra o efeito do timer na prática.
pub fn sleep_test() -> SleepTest {
    let mut v = Vec::with_capacity(60);
    for _ in 0..60 {
        let t = std::time::Instant::now();
        std::thread::sleep(std::time::Duration::from_millis(1));
        v.push(t.elapsed().as_secs_f64() * 1000.0);
    }
    v.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let v = &v[5..];
    SleepTest { avg_ms: v.iter().sum::<f64>() / v.len() as f64, max_ms: *v.last().unwrap() }
}

// ---------------------------------------------------------------- RAM

#[repr(C)]
#[derive(Default)]
struct MemList {
    zero: usize,
    free: usize,
    modified: usize,
    modified_no_write: usize,
    bad: usize,
    standby_by_priority: [usize; 8],
    repurposed_by_priority: [usize; 8],
    modified_pagefile: usize,
}

static PRIV: AtomicBool = AtomicBool::new(false);

fn ensure_priv() {
    if !PRIV.load(Ordering::Relaxed) {
        PRIV.store(util::enable_privilege("SeProfileSingleProcessPrivilege"), Ordering::Relaxed);
    }
}

fn mem_lists() -> Option<MemList> {
    ensure_priv();
    let mut m = MemList::default();
    let st = unsafe {
        NtQuerySystemInformation(
            SYSTEM_MEMORY_LIST_INFORMATION,
            &mut m as *mut _ as *mut c_void,
            std::mem::size_of::<MemList>() as u32,
            std::ptr::null_mut(),
        )
    };
    (st >= 0).then_some(m)
}

pub fn standby_bytes() -> Option<u64> {
    mem_lists().map(|m| m.standby_by_priority.iter().sum::<usize>() as u64 * 4096)
}

/// Páginas realmente livres (zeradas + livres), sem contar o cache em espera.
fn free_bytes() -> u64 {
    mem_lists().map(|m| (m.zero + m.free) as u64 * 4096).unwrap_or(0)
}

/// Esvazia a lista de memória em espera. Devolve quantos bytes ficaram livres.
pub fn purge_standby() -> Result<u64, String> {
    ensure_priv();
    let before = free_bytes();
    let mut cmd = MEMORY_PURGE_STANDBY_LIST;
    let st = unsafe { NtSetSystemInformation(SYSTEM_MEMORY_LIST_INFORMATION, &mut cmd as *mut _ as *mut c_void, 4) };
    if st < 0 {
        return Err("O Windows recusou: precisa de administrador.".into());
    }
    let after = free_bytes();
    Ok(after.saturating_sub(before))
}

/// Laço da limpeza automática (estilo ISLC): confere a cada 5 s.
pub fn start_auto_purge() {
    std::thread::spawn(|| loop {
        std::thread::sleep(std::time::Duration::from_secs(5));
        let s = settings();
        if !s.auto_purge {
            continue;
        }
        let free_mb = free_bytes() / 1_048_576;
        if free_mb < s.purge_below_mb as u64 && standby_bytes().unwrap_or(0) > 512 * 1_048_576 {
            if let Ok(b) = purge_standby() {
                crate::monitor::log("memoria", "Limpeza automática da RAM em espera", b);
            }
        }
    });
}

// ---------------------------------------------------------------- energia

#[derive(Serialize)]
pub struct Plan {
    guid: String,
    name: String,
    active: bool,
}

const SCHEMES: &str = r"HKLM\SYSTEM\CurrentControlSet\Control\Power\User\PowerSchemes";
const PLAN_NAME: &str = "Benevol Performance";

fn plan_name(guid: &str, raw: &str) -> String {
    match guid {
        "381b4222-f694-41f0-9685-ff5bb260df2e" => "Equilibrado".into(),
        "8c5e7fda-e8bf-4a96-9a85-a6e23a8c635c" => "Alto desempenho".into(),
        "a1841308-3541-4fab-bc81-f71556f20b4a" => "Economia de energia".into(),
        "e9a42b02-d5df-448d-aa00-03f14749eb61" => "Desempenho máximo".into(),
        _ if raw.starts_with('@') => raw.rsplit(',').next().unwrap_or(raw).to_string(),
        _ => raw.to_string(),
    }
}

pub fn plans() -> Vec<Plan> {
    let active = match reg::read(SCHEMES, "ActivePowerScheme") {
        Val::Str(s) => s.to_lowercase(),
        _ => String::new(),
    };
    let mut v: Vec<Plan> = reg::subkeys(SCHEMES)
        .into_iter()
        .map(|g| {
            let g = g.to_lowercase();
            let raw = match reg::read(&format!("{SCHEMES}\\{g}"), "FriendlyName") {
                Val::Str(s) => s,
                _ => g.clone(),
            };
            Plan { name: plan_name(&g, &raw), active: g == active, guid: g }
        })
        .filter(|p: &Plan| !p.name.contains("Overlay"))
        .collect();
    v.sort_by_key(|p| (p.name != PLAN_NAME, !p.active, p.name.clone()));
    v
}

fn find_guid(text: &str) -> Option<String> {
    let b = text.as_bytes();
    (0..b.len().saturating_sub(35)).find_map(|i| {
        let s = &text.get(i..i + 36)?;
        let ok = s.char_indices().all(|(j, c)| if [8, 13, 18, 23].contains(&j) { c == '-' } else { c.is_ascii_hexdigit() });
        ok.then(|| s.to_lowercase())
    })
}

/// Cria (ou atualiza) o plano "Benevol Performance" a partir do Desempenho Máximo e ativa.
pub fn create_plan() -> Result<Vec<Plan>, String> {
    let guid = match plans().into_iter().find(|p| p.name == PLAN_NAME) {
        Some(p) => p.guid,
        None => {
            let mut g = None;
            for base in ["e9a42b02-d5df-448d-aa00-03f14749eb61", "8c5e7fda-e8bf-4a96-9a85-a6e23a8c635c"] {
                let (code, out) = util::run_hidden("powercfg.exe", &["-duplicatescheme", base])?;
                if code == 0 {
                    g = find_guid(&out);
                    if g.is_some() {
                        break;
                    }
                }
            }
            let g = g.ok_or("Não consegui criar o plano de energia.")?;
            util::run_hidden("powercfg.exe", &["-changename", &g, PLAN_NAME, "Criado pelo Benevol Optimizer: CPU sempre no máximo, sem economia em USB, PCIe e disco."])?;
            g
        }
    };
    let set = |sub: &str, setting: &str, v: &str| {
        let _ = util::run_hidden("powercfg.exe", &["-setacvalueindex", &guid, sub, setting, v]);
        let _ = util::run_hidden("powercfg.exe", &["-setdcvalueindex", &guid, sub, setting, v]);
    };
    set("SUB_PROCESSOR", "PROCTHROTTLEMIN", "100");
    set("SUB_PROCESSOR", "PROCTHROTTLEMAX", "100");
    set("SUB_PROCESSOR", "CPMINCORES", "100");
    set("SUB_PCIEXPRESS", "ASPM", "0");
    set("SUB_DISK", "DISKIDLE", "0");
    set("SUB_SLEEP", "STANDBYIDLE", "0");
    set("2a737441-1930-4402-8d77-b2bebba308a3", "48e6b7a6-50f5-4782-a5d4-53bb8f07e226", "0");
    set_plan(&guid)
}

pub fn active_plan() -> String {
    match reg::read(SCHEMES, "ActivePowerScheme") {
        Val::Str(s) => s.to_lowercase(),
        _ => String::new(),
    }
}

/// Guid do plano Benevol Performance, criando se ainda não existe (sem ativar).
pub fn benevol_plan() -> Option<String> {
    let before = active_plan();
    if let Some(p) = plans().into_iter().find(|p| p.name == PLAN_NAME) {
        return Some(p.guid);
    }
    create_plan().ok()?;
    let g = active_plan();
    let _ = set_plan(&before);
    Some(g)
}

pub fn set_plan(guid: &str) -> Result<Vec<Plan>, String> {
    if find_guid(guid).as_deref() != Some(&guid.to_lowercase()[..]) {
        return Err("Plano inválido.".into());
    }
    let (code, out) = util::run_hidden("powercfg.exe", &["-setactive", guid])?;
    if code != 0 {
        return Err(out.trim().to_string());
    }
    Ok(plans())
}

// ---------------------------------------------------------------- limpeza

#[derive(Serialize)]
pub struct CleanTarget {
    id: &'static str,
    group: &'static str,
    title: &'static str,
    desc: &'static str,
    bytes: u64,
    warn: bool,
    /// Seguro para a limpeza automática.
    auto: bool,
}

struct Target {
    id: &'static str,
    group: &'static str,
    title: &'static str,
    desc: &'static str,
    dirs: Vec<PathBuf>,
    /// Só arquivos cujo nome começa com um destes (vazio = tudo).
    prefix: &'static [&'static str],
    warn: bool,
    auto: bool,
}

fn t(id: &'static str, group: &'static str, title: &'static str, desc: &'static str, dirs: Vec<PathBuf>) -> Target {
    Target { id, group, title, desc, dirs, prefix: &[], warn: false, auto: false }
}

/// Pastas de cache de navegadores e apps baseados em Chromium, para cada perfil.
fn chromium(base: PathBuf) -> Vec<PathBuf> {
    let mut v = Vec::new();
    let Ok(rd) = std::fs::read_dir(&base) else { return v };
    for e in rd.filter_map(Result::ok) {
        let n = e.file_name().to_string_lossy().to_string();
        if n == "Default" || n.starts_with("Profile ") {
            for c in ["Cache", "Code Cache", "GPUCache", "DawnGraphiteCache", "DawnWebGPUCache"] {
                v.push(e.path().join(c));
            }
        }
    }
    v
}

fn targets() -> Vec<Target> {
    let local = util::env_path("LOCALAPPDATA");
    let roam = util::env_path("APPDATA");
    let win = util::env_path("SystemRoot");
    let mut browsers = chromium(local.join(r"Google\Chrome\User Data"));
    browsers.extend(chromium(local.join(r"Microsoft\Edge\User Data")));
    browsers.extend(chromium(local.join(r"BraveSoftware\Brave-Browser\User Data")));
    browsers.extend(chromium(roam.join(r"Opera Software\Opera GX Stable")));
    let mut launchers = vec![
        local.join(r"Steam\htmlcache"),
        local.join(r"EpicGamesLauncher\Saved\webcache"),
        local.join(r"EpicGamesLauncher\Saved\webcache_4147"),
        local.join(r"EpicGamesLauncher\Saved\webcache_4430"),
        local.join(r"EpicGamesLauncher\Saved\Logs"),
        local.join(r"Battle.net\Cache"),
        local.join(r"Riot Games\Riot Client\Logs"),
        local.join(r"Electronic Arts\EA Desktop\cache"),
    ];
    for app in ["discord", "Spotify"] {
        for c in ["Cache", "Code Cache", "GPUCache"] {
            launchers.push(roam.join(app).join(c));
        }
    }
    vec![
        Target { auto: true, ..t("temp", "sistema", "Arquivos temporários", "Sua pasta TEMP e a do Windows. Arquivos em uso são pulados.",
            vec![util::env_path("TEMP"), win.join("Temp")]) },
        Target { auto: true, ..t("dumps", "sistema", "Relatórios de falha", "Despejos de memória e relatórios deixados por programas que travaram.",
            vec![local.join("CrashDumps"), win.join("Minidump"), win.join("LiveKernelReports"),
                 util::env_path("ProgramData").join(r"Microsoft\Windows\WER\ReportArchive"),
                 util::env_path("ProgramData").join(r"Microsoft\Windows\WER\ReportQueue")]) },
        t("wu", "sistema", "Sobras do Windows Update", "Instaladores de atualizações que já foram aplicadas.",
            vec![win.join(r"SoftwareDistribution\Download")]),
        Target { prefix: &["thumbcache_", "iconcache_"], ..t("thumbs", "sistema", "Miniaturas e ícones", "O Explorador recria as miniaturas aos poucos. Os que estão em uso agora ficam.",
            vec![local.join(r"Microsoft\Windows\Explorer")]) },
        t("prefetch", "sistema", "Prefetch", "Rastros de inicialização de programas. O Windows refaz os que precisar.",
            vec![win.join("Prefetch")]),
        t("recent", "sistema", "Lista de arquivos recentes", "Limpa o histórico de arquivos abertos do Explorador (não apaga os arquivos).",
            vec![roam.join(r"Microsoft\Windows\Recent\AutomaticDestinations"), roam.join(r"Microsoft\Windows\Recent\CustomDestinations")]),
        t("recycle", "sistema", "Lixeira", "Esvazia a Lixeira de todos os discos. Não tem volta.", vec![]),
        t("dns", "sistema", "Cache de DNS", "Esquece os endereços guardados. Resolve sites que mudaram de servidor.", vec![]),
        Target { warn: true, ..t("shader-nvidia", "jogos", "Cache de shaders da NVIDIA", "Pode ficar enorme. Os jogos recompilam os shaders na próxima vez (primeiras partidas com engasgos).",
            vec![local.join(r"NVIDIA\DXCache"), local.join(r"NVIDIA\GLCache"), util::env_path("ProgramData").join(r"NVIDIA Corporation\NV_Cache")]) },
        Target { warn: true, ..t("shader-dx", "jogos", "Cache de shaders do DirectX e AMD", "Mesma ideia do cache da NVIDIA, para DirectX e placas AMD.",
            vec![local.join("D3DSCache"), local.join(r"AMD\DxCache"), local.join(r"AMD\DxcCache"), local.join(r"AMD\VkCache")]) },
        t("launchers", "jogos", "Cache de launchers e apps", "Páginas e logs guardados por Steam, Epic, Battle.net, Riot, EA, Discord e Spotify. Feche-os antes para limpar tudo.",
            launchers),
        t("browsers", "navegadores", "Cache dos navegadores", "Chrome, Edge, Brave e Opera GX. Não mexe em senhas, histórico nem logins.", browsers),
    ]
}

fn dir_size(p: &Path, prefix: &[&str]) -> u64 {
    let Ok(rd) = std::fs::read_dir(p) else { return 0 };
    rd.filter_map(Result::ok)
        .map(|e| match e.file_type() {
            Ok(t) if t.is_dir() && prefix.is_empty() => dir_size(&e.path(), prefix),
            Ok(t) if t.is_file() && keep(&e, prefix) => e.metadata().map(|m| m.len()).unwrap_or(0),
            _ => 0,
        })
        .sum()
}

fn keep(e: &std::fs::DirEntry, prefix: &[&str]) -> bool {
    prefix.is_empty() || {
        let n = e.file_name().to_string_lossy().to_lowercase();
        prefix.iter().any(|p| n.starts_with(p))
    }
}

/// Apaga o conteúdo da pasta (não a pasta), pulando o que estiver em uso.
fn clear_dir(p: &Path, prefix: &[&str]) -> u64 {
    let Ok(rd) = std::fs::read_dir(p) else { return 0 };
    let mut freed = 0;
    for e in rd.filter_map(Result::ok) {
        let path = e.path();
        match e.file_type() {
            Ok(t) if t.is_dir() => {
                if prefix.is_empty() {
                    freed += clear_dir(&path, prefix);
                    let _ = std::fs::remove_dir(&path);
                }
            }
            Ok(_) if keep(&e, prefix) => {
                let len = e.metadata().map(|m| m.len()).unwrap_or(0);
                if std::fs::remove_file(&path).is_ok() {
                    freed += len;
                }
            }
            _ => {}
        }
    }
    freed
}

fn recycle_size() -> u64 {
    use windows_sys::Win32::UI::Shell::{SHQueryRecycleBinW, SHQUERYRBINFO};
    let mut i = SHQUERYRBINFO { cbSize: std::mem::size_of::<SHQUERYRBINFO>() as u32, i64Size: 0, i64NumItems: 0 };
    unsafe { SHQueryRecycleBinW(std::ptr::null(), &mut i) };
    i.i64Size.max(0) as u64
}

pub fn scan() -> Vec<CleanTarget> {
    let ts = targets();
    std::thread::scope(|s| {
        let hs: Vec<_> = ts
            .iter()
            .map(|t| {
                s.spawn(move || CleanTarget {
                    id: t.id,
                    group: t.group,
                    title: t.title,
                    desc: t.desc,
                    bytes: if t.id == "recycle" { recycle_size() } else { t.dirs.iter().map(|d| dir_size(d, t.prefix)).sum() },
                    warn: t.warn,
                    auto: t.auto,
                })
            })
            .collect();
        hs.into_iter().map(|h| h.join().unwrap()).collect()
    })
}

pub fn clean(ids: &[String]) -> u64 {
    let mut freed = 0;
    for t in targets().into_iter().filter(|t| ids.iter().any(|i| i == t.id)) {
        match t.id {
            "recycle" => {
                use windows_sys::Win32::UI::Shell::{SHEmptyRecycleBinW, SHERB_NOCONFIRMATION, SHERB_NOPROGRESSUI, SHERB_NOSOUND};
                let b = recycle_size();
                let r = unsafe { SHEmptyRecycleBinW(std::ptr::null_mut(), std::ptr::null(), SHERB_NOCONFIRMATION | SHERB_NOPROGRESSUI | SHERB_NOSOUND) };
                if r >= 0 {
                    freed += b;
                }
            }
            "dns" => {
                let _ = util::run_hidden("ipconfig.exe", &["/flushdns"]);
            }
            _ => freed += t.dirs.iter().map(|d| clear_dir(d, t.prefix)).sum::<u64>(),
        }
    }
    freed
}

/// Limpeza automática dos itens seguros, no intervalo escolhido.
pub fn start_auto_clean() {
    std::thread::spawn(|| {
        let mut last = std::time::Instant::now();
        loop {
            std::thread::sleep(std::time::Duration::from_secs(30));
            let min = settings().auto_clean_min;
            if min == 0 || last.elapsed().as_secs() < min as u64 * 60 {
                continue;
            }
            last = std::time::Instant::now();
            let ids: Vec<String> = targets().into_iter().filter(|t| t.auto).map(|t| t.id.to_string()).collect();
            let b = clean(&ids);
            if b > 0 {
                crate::monitor::log("limpeza", "Limpeza automática de temporários", b);
            }
        }
    });
}

// ---------------------------------------------------------------- segurança e início

pub fn restore_point() -> Result<String, String> {
    let (code, out) = util::run_hidden(
        "powershell.exe",
        &["-NoProfile", "-NonInteractive", "-Command",
          "Enable-ComputerRestore -Drive \"$env:SystemDrive\\\" -ErrorAction SilentlyContinue; Checkpoint-Computer -Description 'Benevol Optimizer' -RestorePointType MODIFY_SETTINGS -ErrorAction Stop"],
    )?;
    if code == 0 {
        Ok("Ponto de restauração criado.".into())
    } else if out.contains("1440") || out.to_lowercase().contains("24") {
        Ok("O Windows só cria um ponto a cada 24 horas; já existe um recente.".into())
    } else {
        Err(format!("Não foi possível criar o ponto de restauração. {}", out.lines().next().unwrap_or("").trim()))
    }
}

const TASK: &str = "Benevol Optimizer";

pub fn autostart_enabled() -> bool {
    util::run_hidden("schtasks.exe", &["/query", "/tn", TASK]).map(|(c, _)| c == 0).unwrap_or(false)
}

/// Tarefa agendada no logon com privilégio máximo (a chave Run não abre apps que pedem administrador).
pub fn set_autostart(on: bool) -> Result<bool, String> {
    if on {
        let exe = std::env::current_exe().map_err(|e| e.to_string())?;
        let tr = format!("\"{}\" --tray", exe.display());
        let (code, out) = util::run_hidden(
            "schtasks.exe",
            &["/create", "/tn", TASK, "/tr", &tr, "/sc", "onlogon", "/rl", "highest", "/delay", "0000:15", "/f"],
        )?;
        if code != 0 {
            return Err(out.trim().to_string());
        }
    } else {
        let _ = util::run_hidden("schtasks.exe", &["/delete", "/tn", TASK, "/f"]);
    }
    Ok(autostart_enabled())
}
