//! Modo Jogo: percebe quando um jogo da biblioteca abre, aplica o preset durante a partida
//! e desfaz tudo quando o jogo fecha.
use crate::{monitor, procs, tools};
use serde::{Deserialize, Serialize};
use std::sync::Mutex;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

#[derive(Serialize, Deserialize, Clone)]
pub struct Config {
    #[serde(default)]
    pub enabled: bool,
    /// Prioridade alta para o processo do jogo.
    #[serde(default = "yes")]
    pub priority: bool,
    /// Troca para o plano Benevol Performance e volta ao anterior no fim.
    #[serde(default = "yes")]
    pub plan: bool,
    /// Limpa a RAM em espera ao abrir o jogo.
    #[serde(default = "yes")]
    pub purge: bool,
    /// Timer de 0,5 ms durante a partida.
    #[serde(default = "yes")]
    pub timer: bool,
    /// Reduz a memória dos outros programas ao abrir o jogo.
    #[serde(default)]
    pub trim: bool,
    /// Prioridade baixa para launchers e apps pesados enquanto joga.
    #[serde(default)]
    pub lower_bg: bool,
}

fn yes() -> bool {
    true
}

impl Default for Config {
    fn default() -> Self {
        Config { enabled: false, priority: true, plan: true, purge: true, timer: true, trim: false, lower_bg: false }
    }
}

#[derive(Serialize, Deserialize, Clone, Default)]
pub struct Session {
    game: String,
    start: u64,
    secs: u64,
    actions: Vec<String>,
    freed: u64,
}

#[derive(Default)]
struct Active {
    exe: String,
    pid: u32,
    prev_plan: Option<String>,
    prev_timer: Option<u32>,
    lowered: Vec<u32>,
    session: Session,
}

#[derive(Serialize)]
pub struct Status {
    config: Config,
    playing: Option<Session>,
    last: Option<Session>,
}

static ACTIVE: Mutex<Option<Active>> = Mutex::new(None);

fn now() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

fn last_path() -> std::path::PathBuf {
    crate::util::data_dir().join("last-session.json")
}

pub fn status() -> Status {
    let playing = ACTIVE.lock().unwrap().as_ref().map(|a| {
        let mut s = a.session.clone();
        s.secs = now().saturating_sub(s.start);
        s
    });
    let last = std::fs::read_to_string(last_path()).ok().and_then(|s| serde_json::from_str(&s).ok());
    Status { config: tools::settings().gamemode, playing, last }
}

pub fn set_config(c: Config) -> Status {
    let off = !c.enabled;
    tools::save_settings(|s| s.gamemode = c);
    if off {
        end();
    }
    status()
}

const BG_APPS: &[&str] = &[
    "steamwebhelper.exe", "epicgameslauncher.exe", "epicwebhelper.exe", "battle.net.exe", "eadesktop.exe",
    "ubisoftconnect.exe", "upc.exe", "riotclientservices.exe", "onedrive.exe", "msedgewebview2.exe",
    "searchhost.exe", "widgets.exe", "phoneexperiencehost.exe",
];

fn set_priority(pid: u32, class: u32) -> bool {
    use windows_sys::Win32::Foundation::CloseHandle;
    use windows_sys::Win32::System::Threading::{OpenProcess, SetPriorityClass, PROCESS_SET_INFORMATION};
    unsafe {
        let h = OpenProcess(PROCESS_SET_INFORMATION, 0, pid);
        if h.is_null() {
            return false;
        }
        let ok = SetPriorityClass(h, class) != 0;
        CloseHandle(h);
        ok
    }
}

fn begin(title: String, exe: String, pid: u32) {
    use windows_sys::Win32::System::Threading::{BELOW_NORMAL_PRIORITY_CLASS, HIGH_PRIORITY_CLASS};
    let c = tools::settings().gamemode;
    let mut a = Active { exe, pid, session: Session { game: title.clone(), start: now(), ..Default::default() }, ..Default::default() };
    if c.priority && set_priority(pid, HIGH_PRIORITY_CLASS) {
        a.session.actions.push("Prioridade alta para o jogo".into());
    }
    if c.plan {
        if let Some(g) = tools::benevol_plan() {
            let prev = tools::active_plan();
            if prev != g && tools::set_plan(&g).is_ok() {
                a.prev_plan = Some(prev);
                a.session.actions.push("Plano Benevol Performance".into());
            }
        }
    }
    if c.timer && tools::settings().timer == 0 {
        a.prev_timer = Some(0);
        tools::set_timer_temp(5000);
        a.session.actions.push("Timer de 0,5 ms".into());
    }
    if c.trim {
        a.session.freed += procs::trim_all();
        a.session.actions.push("Memória dos outros programas reduzida".into());
    }
    if c.purge {
        if let Ok(b) = tools::purge_standby() {
            a.session.freed += b;
            a.session.actions.push("RAM em espera liberada".into());
        }
    }
    if c.lower_bg {
        for p in procs::processes() {
            if BG_APPS.iter().any(|b| b.eq_ignore_ascii_case(&p.name)) && set_priority(p.pid, BELOW_NORMAL_PRIORITY_CLASS) {
                a.lowered.push(p.pid);
            }
        }
        if !a.lowered.is_empty() {
            a.session.actions.push(format!("{} apps de fundo com prioridade baixa", a.lowered.len()));
        }
    }
    monitor::log("jogo", format!("Modo Jogo ligado: {title}"), a.session.freed);
    *ACTIVE.lock().unwrap() = Some(a);
}

fn end() {
    use windows_sys::Win32::System::Threading::NORMAL_PRIORITY_CLASS;
    let Some(a) = ACTIVE.lock().unwrap().take() else { return };
    if let Some(p) = a.prev_plan {
        let _ = tools::set_plan(&p);
    }
    if a.prev_timer.is_some() && tools::settings().timer == 0 {
        tools::set_timer_temp(0);
    }
    for pid in a.lowered {
        set_priority(pid, NORMAL_PRIORITY_CLASS);
    }
    let mut s = a.session;
    s.secs = now().saturating_sub(s.start);
    monitor::log("jogo", format!("Modo Jogo desligado: {} ({} min)", s.game, s.secs / 60), 0);
    let _ = std::fs::write(last_path(), serde_json::to_string(&s).unwrap_or_default());
}

pub fn start() {
    std::thread::spawn(|| {
        let mut games: Vec<(String, String)> = Vec::new();
        let mut tick = 0u32;
        loop {
            std::thread::sleep(Duration::from_secs(3));
            if !tools::settings().gamemode.enabled {
                continue;
            }
            if tick % 20 == 0 {
                games = crate::games::exe_names();
            }
            tick = tick.wrapping_add(1);
            let ps = procs::processes();
            let active = ACTIVE.lock().unwrap().as_ref().map(|a| (a.exe.clone(), a.pid));
            match active {
                Some((_, pid)) => {
                    if !ps.iter().any(|p| p.pid == pid) {
                        end();
                    }
                }
                None => {
                    if let Some((title, exe, pid)) = ps.iter().find_map(|p| {
                        games.iter().find(|(_, e)| e.eq_ignore_ascii_case(&p.name)).map(|(t, e)| (t.clone(), e.clone(), p.pid))
                    }) {
                        begin(title, exe, pid);
                    }
                }
            }
        }
    });
}
