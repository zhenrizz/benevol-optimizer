//! Ajustes do Windows com desfazer: antes da primeira alteração de cada ajuste o valor
//! anterior é guardado em %LOCALAPPDATA%\BenevolOptimizer\rollback.json.
//! Um ajuste pode mexer no registro, rodar um comando do Windows (bcdedit, powercfg…) ou os dois.
use crate::reg::{self, Val};
use crate::util;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::sync::Mutex;

#[derive(Deserialize, Clone)]
struct Op {
    k: String,
    n: String,
    on: serde_json::Value,
    #[serde(default)]
    off: serde_json::Value,
}

#[derive(Deserialize, Clone, Default)]
struct Cmd {
    #[serde(default)]
    on: Vec<String>,
    #[serde(default)]
    off: Vec<String>,
    /// Comando cuja saída diz se o ajuste está ligado (contém `match`).
    #[serde(default)]
    check: Vec<String>,
    #[serde(default, rename = "match")]
    matches: String,
}

#[derive(Deserialize, Clone)]
struct Tweak {
    id: String,
    cat: String,
    title: String,
    desc: String,
    /// Faz parte do nível Padrão.
    #[serde(default)]
    rec: bool,
    /// Entra também no nível Máximo.
    #[serde(default)]
    max: bool,
    /// Extra avançado: nunca entra nos níveis, só ligando à mão.
    #[serde(default)]
    adv: bool,
    #[serde(default)]
    reboot: bool,
    #[serde(default)]
    risk: Option<String>,
    #[serde(default)]
    reg: Vec<Op>,
    #[serde(default)]
    cmd: Option<Cmd>,
    /// O registro só serve para conferir o estado; quem aplica é o comando.
    #[serde(default)]
    checkonly: bool,
    #[serde(default)]
    dynamic: Option<String>,
    #[serde(default)]
    stop: Vec<String>,
    /// Condição para o ajuste fazer sentido neste PC.
    #[serde(default)]
    req: Option<String>,
    #[serde(default)]
    app: Option<String>,
}

#[derive(Serialize)]
pub struct View {
    id: String,
    cat: String,
    title: String,
    desc: String,
    rec: bool,
    max: bool,
    adv: bool,
    reboot: bool,
    risk: String,
    app: Option<String>,
    /// "on" (aplicado), "off", "partial" ou "na" (não se aplica a este PC)
    state: &'static str,
    /// Por que não se aplica.
    why: String,
    backup: bool,
}

#[derive(Serialize, Deserialize, Clone)]
struct Prior {
    k: String,
    n: String,
    v: Val,
}

type Rollback = BTreeMap<String, Vec<Prior>>;

static LOCK: Mutex<()> = Mutex::new(());

fn all() -> Vec<Tweak> {
    serde_json::from_str(include_str!("../tweaks.json")).expect("tweaks.json inválido")
}

const TCPIP: &str = r"HKLM\SYSTEM\CurrentControlSet\Services\Tcpip\Parameters\Interfaces";
const NET_CLASS: &str = r"HKLM\SYSTEM\CurrentControlSet\Control\Class\{4d36e972-e325-11ce-bfc1-08002be10318}";

fn has_ip(k: &str) -> bool {
    matches!(reg::read(k, "DhcpIPAddress"), Val::Str(ref s) if s != "0.0.0.0")
        || matches!(reg::read(k, "IPAddress"), Val::Str(ref s) if !s.is_empty() && s != "0.0.0.0")
}

/// Interfaces TCP/IP com endereço (as placas em uso).
fn live_interfaces() -> Vec<String> {
    reg::subkeys(TCPIP).into_iter().filter(|s| has_ip(&format!("{TCPIP}\\{s}"))).collect()
}

/// Chaves de driver das placas de rede físicas em uso.
fn live_adapters() -> Vec<String> {
    let ifs: Vec<String> = live_interfaces().iter().map(|s| s.to_lowercase()).collect();
    reg::subkeys(NET_CLASS)
        .into_iter()
        .filter(|k| k.chars().all(|c| c.is_ascii_digit()))
        .map(|k| format!("{NET_CLASS}\\{k}"))
        .filter(|k| matches!(reg::read(k, "NetCfgInstanceId"), Val::Str(ref id) if ifs.contains(&id.to_lowercase())))
        .collect()
}

/// Ajustes cujas chaves dependem do PC (por exemplo, uma por placa de rede).
fn ops(t: &Tweak) -> Vec<Op> {
    let null = serde_json::Value::Null;
    match t.dynamic.as_deref() {
        Some("nagle") => live_interfaces()
            .into_iter()
            .flat_map(|s| {
                let k = format!("{TCPIP}\\{s}");
                ["TcpAckFrequency", "TCPNoDelay"].map(|n| Op { k: k.clone(), n: n.into(), on: 1.into(), off: null.clone() })
            })
            .collect(),
        Some("nicpower") => live_adapters()
            .into_iter()
            .flat_map(|k| {
                let mut v = vec![Op { k: k.clone(), n: "PnPCapabilities".into(), on: 24.into(), off: null.clone() }];
                for n in ["*EEE", "EEELinkAdvertisement", "*SelectiveSuspend"] {
                    if matches!(reg::read(&k, n), Val::Str(_)) {
                        v.push(Op { k: k.clone(), n: n.into(), on: "0".into(), off: "1".into() });
                    }
                }
                v
            })
            .collect(),
        Some("nicirq") => live_adapters()
            .into_iter()
            .filter(|k| matches!(reg::read(k, "*InterruptModeration"), Val::Str(_)))
            .map(|k| Op { k, n: "*InterruptModeration".into(), on: "0".into(), off: "1".into() })
            .collect(),
        _ => t.reg.clone(),
    }
}

/// Devolve o motivo se o ajuste não serve para este PC.
fn unmet(t: &Tweak) -> Option<String> {
    let req = t.req.as_deref()?;
    let ok = match req.split_once(':') {
        Some(("svc", name)) => reg::read(&format!(r"HKLM\SYSTEM\CurrentControlSet\Services\{name}"), "Start") != Val::Missing,
        Some(("app", name)) => {
            let exe = if name == "edge" { "msedge.exe".to_string() } else { format!("{name}.exe") };
            reg::read(&format!(r"HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\App Paths\{exe}"), "") != Val::Missing
        }
        _ => match req {
            "ram16" => crate::system::mem().0 >= 13 * 1024 * 1024 * 1024,
            "nvidia" => !reg::subkeys(r"HKLM\SOFTWARE\NVIDIA Corporation").is_empty(),
            _ => true,
        },
    };
    if ok {
        return None;
    }
    Some(match req.split_once(':') {
        Some(("svc", _)) => "O serviço não existe nesta versão do Windows.".into(),
        Some(("app", _)) => "O programa não está instalado.".into(),
        _ if req == "ram16" => "Só vale a pena com 16 GB de RAM ou mais.".into(),
        _ if req == "nvidia" => "Não há placa NVIDIA neste PC.".into(),
        _ => "Não se aplica a este PC.".into(),
    })
}

fn run(args: &[String]) -> Result<String, String> {
    let (exe, rest) = args.split_first().ok_or("comando vazio")?;
    let rest: Vec<&str> = rest.iter().map(String::as_str).collect();
    let (code, out) = util::run_hidden(exe, &rest)?;
    if code == 0 {
        Ok(out)
    } else {
        Err(format!("{} falhou: {}", exe, out.lines().find(|l| !l.trim().is_empty()).unwrap_or("").trim()))
    }
}

fn cmd_on(c: &Cmd) -> bool {
    let norm = |s: &str| s.to_lowercase().split_whitespace().collect::<Vec<_>>().join(" ");
    run(&c.check).map(|o| norm(&o).contains(&norm(&c.matches))).unwrap_or(false)
}

fn rollback_path() -> std::path::PathBuf {
    util::data_dir().join("rollback.json")
}

fn load() -> Rollback {
    std::fs::read_to_string(rollback_path()).ok().and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default()
}

fn save(r: &Rollback) -> Result<(), String> {
    let s = serde_json::to_string_pretty(r).map_err(|e| e.to_string())?;
    std::fs::write(rollback_path(), s).map_err(|e| e.to_string())
}

fn view(t: &Tweak, rb: &Rollback) -> View {
    let why = unmet(t);
    let state = if why.is_some() {
        "na"
    } else if let Some(c) = t.cmd.as_ref().filter(|c| !c.check.is_empty()) {
        if cmd_on(c) { "on" } else { "off" }
    } else {
        let ops = ops(t);
        let hits = ops.iter().filter(|o| reg::read(&o.k, &o.n) == Val::from_json(&o.on)).count();
        if ops.is_empty() {
            "na"
        } else if hits == ops.len() {
            "on"
        } else if hits == 0 {
            "off"
        } else {
            "partial"
        }
    };
    let why = why.unwrap_or_else(|| {
        if state == "na" { "Nenhuma placa compatível está em uso.".into() } else { String::new() }
    });
    View {
        id: t.id.clone(),
        cat: t.cat.clone(),
        title: t.title.clone(),
        desc: t.desc.clone(),
        rec: t.rec,
        max: t.max,
        adv: t.adv,
        reboot: t.reboot,
        risk: t.risk.clone().unwrap_or_else(|| "seguro".into()),
        app: t.app.clone(),
        state,
        why,
        backup: rb.contains_key(&t.id),
    }
}

pub fn list() -> Vec<View> {
    let rb = load();
    let ts = all();
    // Os comandos de conferência são lentos (bcdedit, PowerShell): roda tudo em paralelo.
    std::thread::scope(|s| {
        let hs: Vec<_> = ts.iter().map(|t| s.spawn(|| view(t, &rb))).collect();
        hs.into_iter().map(|h| h.join().unwrap()).collect()
    })
}

fn find(id: &str) -> Result<Tweak, String> {
    all().into_iter().find(|t| t.id == id).ok_or_else(|| format!("ajuste desconhecido: {id}"))
}

pub fn title(id: &str) -> String {
    find(id).map(|t| t.title).unwrap_or_else(|_| id.to_string())
}

pub fn apply(id: &str) -> Result<View, String> {
    let _g = LOCK.lock().unwrap();
    let t = find(id)?;
    if let Some(w) = unmet(&t) {
        return Err(w);
    }
    let ops = if t.checkonly { Vec::new() } else { ops(&t) };
    if ops.is_empty() && t.cmd.is_none() {
        return Err("Este ajuste não se aplica a este PC.".into());
    }
    let mut rb = load();
    if !rb.contains_key(id) {
        let priors = ops.iter().map(|o| Prior { k: o.k.clone(), n: o.n.clone(), v: reg::read(&o.k, &o.n) }).collect();
        rb.insert(id.to_string(), priors);
        save(&rb)?;
    }
    for o in &ops {
        reg::write(&o.k, &o.n, &Val::from_json(&o.on))?;
    }
    if let Some(c) = t.cmd.as_ref().filter(|c| !c.on.is_empty()) {
        run(&c.on)?;
    }
    for s in &t.stop {
        let _ = util::run_hidden("sc.exe", &["stop", s]);
    }
    Ok(view(&t, &rb))
}

pub fn revert(id: &str) -> Result<View, String> {
    let _g = LOCK.lock().unwrap();
    let t = find(id)?;
    let mut rb = load();
    match rb.get(id) {
        Some(priors) => {
            for p in priors {
                reg::write(&p.k, &p.n, &p.v)?;
            }
        }
        // Aplicado por outro programa ou antes do Benevol: volta ao padrão do Windows.
        None if !t.checkonly => {
            for o in ops(&t) {
                reg::write(&o.k, &o.n, &Val::from_json(&o.off))?;
            }
        }
        None => {}
    }
    if let Some(c) = t.cmd.as_ref().filter(|c| !c.off.is_empty()) {
        // bcdedit /deletevalue falha se o valor já não existe: tudo bem.
        let _ = run(&c.off);
    }
    rb.remove(id);
    save(&rb)?;
    Ok(view(&t, &rb))
}

/// Aplica (ou desfaz) uma lista de ajustes e devolve os erros por id.
pub fn batch(ids: &[String], on: bool) -> BTreeMap<String, String> {
    let mut errs = BTreeMap::new();
    for id in ids {
        let r = if on { apply(id) } else { revert(id) };
        if let Err(e) = r {
            errs.insert(id.clone(), e);
        }
    }
    errs
}
