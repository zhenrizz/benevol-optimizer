//! Rede: rota da conexão, teste de servidores DNS, troca de DNS com volta e limpeza do cache.
use crate::monitor;
use crate::util;
use serde::{Deserialize, Serialize};
use std::net::{Ipv4Addr, UdpSocket};
use std::time::{Duration, Instant};

#[derive(Serialize, Deserialize, Default, Clone)]
pub struct Conn {
    pub idx: u32,
    pub alias: String,
    pub desc: String,
    pub ip: String,
    pub gw: String,
    pub dns: Vec<String>,
    pub speed: String,
    /// DNS definido à mão (false = automático pelo roteador).
    #[serde(default)]
    pub manual: bool,
}

#[derive(Serialize)]
pub struct Route {
    conn: Option<Conn>,
    gw_ms: Option<u32>,
    dns_ms: Option<u32>,
    net_ms: Option<u32>,
}

const PS_CONN: &str = r#"$c = Get-NetIPConfiguration | Where-Object { $_.IPv4DefaultGateway -and $_.NetAdapter.Status -eq 'Up' } | Select-Object -First 1
if ($c) {
  $a = Get-NetAdapter -InterfaceIndex $c.InterfaceIndex
  $g = (Get-NetAdapter -InterfaceIndex $c.InterfaceIndex).InterfaceGuid
  $ns = (Get-ItemProperty "HKLM:\SYSTEM\CurrentControlSet\Services\Tcpip\Parameters\Interfaces\$g" -Name NameServer -ErrorAction SilentlyContinue).NameServer
  [pscustomobject]@{ idx = [uint32]$c.InterfaceIndex; alias = [string]$c.InterfaceAlias; desc = [string]$c.InterfaceDescription;
    ip = [string]($c.IPv4Address | Select-Object -First 1).IPAddress; gw = [string]($c.IPv4DefaultGateway | Select-Object -First 1).NextHop;
    dns = @(Get-DnsClientServerAddress -InterfaceIndex $c.InterfaceIndex -AddressFamily IPv4 | ForEach-Object { $_.ServerAddresses });
    speed = [string]$a.LinkSpeed; manual = [bool]$ns } | ConvertTo-Json -Compress
}"#;

fn ps(script: &str) -> Result<String, String> {
    let (code, out) = util::run_hidden("powershell.exe", &["-NoProfile", "-NonInteractive", "-Command", script])?;
    if code == 0 {
        Ok(out)
    } else {
        Err(out.lines().find(|l| !l.trim().is_empty()).unwrap_or("PowerShell falhou").trim().to_string())
    }
}

pub fn conn() -> Option<Conn> {
    let out = ps(PS_CONN).ok()?;
    serde_json::from_str(out.trim()).ok()
}

fn ip4(s: &str) -> Option<[u8; 4]> {
    s.parse::<Ipv4Addr>().ok().map(|a| a.octets())
}

pub fn route() -> Route {
    let conn = conn();
    let (gw, dns) = conn.as_ref().map(|c| (c.gw.clone(), c.dns.first().cloned().unwrap_or_default())).unwrap_or_default();
    let (gw_ms, dns_ms, net_ms) = std::thread::scope(|s| {
        let a = s.spawn(|| ip4(&gw).and_then(|ip| monitor::ping(ip, 1000)));
        let b = s.spawn(|| ip4(&dns).and_then(|ip| monitor::ping(ip, 1000)));
        let c = s.spawn(|| monitor::ping([1, 1, 1, 1], 1000).or_else(|| monitor::ping([8, 8, 8, 8], 1000)));
        (a.join().unwrap(), b.join().unwrap(), c.join().unwrap())
    });
    Route { conn, gw_ms, dns_ms, net_ms }
}

// ---------------------------------------------------------------- teste de DNS

pub struct Provider {
    pub id: &'static str,
    pub name: &'static str,
    pub note: &'static str,
    pub v4: [&'static str; 2],
}

pub const PROVIDERS: &[Provider] = &[
    Provider { id: "cloudflare", name: "Cloudflare", note: "Rápido e com foco em privacidade.", v4: ["1.1.1.1", "1.0.0.1"] },
    Provider { id: "google", name: "Google", note: "Estável no mundo todo.", v4: ["8.8.8.8", "8.8.4.4"] },
    Provider { id: "quad9", name: "Quad9", note: "Bloqueia sites maliciosos conhecidos.", v4: ["9.9.9.9", "149.112.112.112"] },
    Provider { id: "opendns", name: "OpenDNS", note: "Da Cisco, bom fallback.", v4: ["208.67.222.222", "208.67.220.220"] },
    Provider { id: "adguard", name: "AdGuard", note: "Bloqueia anúncios e rastreadores.", v4: ["94.140.14.14", "94.140.15.15"] },
    Provider { id: "controld", name: "Control D", note: "Sem filtro, servidores no Brasil.", v4: ["76.76.2.0", "76.76.10.0"] },
    Provider { id: "cleanbrowsing", name: "CleanBrowsing", note: "Filtro de segurança.", v4: ["185.228.168.9", "185.228.169.9"] },
    Provider { id: "level3", name: "Level3", note: "Backbone de internet.", v4: ["4.2.2.1", "4.2.2.2"] },
];

#[derive(Serialize)]
pub struct Bench {
    id: String,
    name: String,
    note: String,
    servers: Vec<String>,
    /// Mediana em ms; None = não respondeu.
    ms: Option<f32>,
    lost: u32,
    current: bool,
}

fn query(name: &str, id: u16) -> Vec<u8> {
    let mut q = vec![(id >> 8) as u8, id as u8, 1, 0, 0, 1, 0, 0, 0, 0, 0, 0];
    for part in name.split('.') {
        q.push(part.len() as u8);
        q.extend_from_slice(part.as_bytes());
    }
    q.extend_from_slice(&[0, 0, 1, 0, 1]);
    q
}

fn resolve_ms(server: &str, name: &str, id: u16) -> Option<f32> {
    let sock = UdpSocket::bind("0.0.0.0:0").ok()?;
    sock.set_read_timeout(Some(Duration::from_millis(1500))).ok()?;
    sock.connect((server, 53)).ok()?;
    let t = Instant::now();
    sock.send(&query(name, id)).ok()?;
    let mut buf = [0u8; 512];
    loop {
        let n = sock.recv(&mut buf).ok()?;
        if n >= 2 && buf[0] == (id >> 8) as u8 && buf[1] == id as u8 {
            return Some(t.elapsed().as_secs_f32() * 1000.0);
        }
    }
}

fn bench_one(server: &str) -> (Option<f32>, u32) {
    const NAMES: [&str; 6] = ["google.com", "steampowered.com", "discord.com", "riotgames.com", "epicgames.com", "youtube.com"];
    let mut v: Vec<f32> = Vec::new();
    let mut lost = 0;
    for (i, n) in NAMES.iter().enumerate() {
        match resolve_ms(server, n, 0x4b00 + i as u16) {
            Some(ms) => v.push(ms),
            None => lost += 1,
        }
    }
    v.sort_by(|a, b| a.total_cmp(b));
    (v.get(v.len() / 2).copied(), lost)
}

pub fn bench() -> Vec<Bench> {
    let cur = conn();
    let cur_dns = cur.as_ref().map(|c| c.dns.clone()).unwrap_or_default();
    let mut list: Vec<(String, String, String, Vec<String>)> = PROVIDERS
        .iter()
        .map(|p| (p.id.into(), p.name.into(), p.note.into(), p.v4.iter().map(|s| s.to_string()).collect()))
        .collect();
    if let Some(first) = cur_dns.first() {
        if !PROVIDERS.iter().any(|p| p.v4.contains(&first.as_str())) {
            list.insert(0, ("atual".into(), "DNS atual".into(), "O que o PC usa agora (normalmente o do roteador ou da operadora).".into(), cur_dns.clone()));
        }
    }
    let mut out: Vec<Bench> = std::thread::scope(|s| {
        let hs: Vec<_> = list
            .iter()
            .map(|(id, name, note, servers)| {
                let cur_dns = &cur_dns;
                s.spawn(move || {
                    let (ms, lost) = bench_one(&servers[0]);
                    Bench { id: id.clone(), name: name.clone(), note: note.clone(), servers: servers.clone(), ms, lost,
                            current: cur_dns.first() == servers.first() }
                })
            })
            .collect();
        hs.into_iter().map(|h| h.join().unwrap()).collect()
    });
    out.sort_by(|a, b| a.ms.unwrap_or(f32::MAX).total_cmp(&b.ms.unwrap_or(f32::MAX)));
    out
}

// ---------------------------------------------------------------- troca de DNS

fn prior_path() -> std::path::PathBuf {
    util::data_dir().join("dns-prior.json")
}

/// Troca o DNS da conexão em uso. "auto" volta ao automático; "anterior" restaura o de antes do Benevol.
pub fn set_dns(id: &str) -> Result<Route, String> {
    let c = conn().ok_or("Nenhuma conexão com internet encontrada.")?;
    if !prior_path().exists() {
        let prior = if c.manual { c.dns.clone() } else { Vec::new() };
        let _ = std::fs::write(prior_path(), serde_json::to_string(&prior).unwrap_or_default());
    }
    let servers: Vec<String> = match id {
        "auto" => Vec::new(),
        "anterior" => std::fs::read_to_string(prior_path()).ok().and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default(),
        _ => PROVIDERS.iter().find(|p| p.id == id).ok_or("DNS desconhecido.")?.v4.iter().map(|s| s.to_string()).collect(),
    };
    if servers.iter().any(|s| s.parse::<Ipv4Addr>().is_err()) {
        return Err("Endereço de DNS inválido.".into());
    }
    let script = if servers.is_empty() {
        format!("Set-DnsClientServerAddress -InterfaceIndex {} -ResetServerAddresses -ErrorAction Stop", c.idx)
    } else {
        format!("Set-DnsClientServerAddress -InterfaceIndex {} -ServerAddresses {} -ErrorAction Stop", c.idx, servers.join(","))
    };
    ps(&script)?;
    let _ = util::run_hidden("ipconfig.exe", &["/flushdns"]);
    if id == "anterior" {
        let _ = std::fs::remove_file(prior_path());
    }
    let label = match id {
        "auto" => "automático".to_string(),
        "anterior" => "o de antes".to_string(),
        _ => PROVIDERS.iter().find(|p| p.id == id).map(|p| p.name.to_string()).unwrap_or_default(),
    };
    monitor::log("rede", format!("DNS trocado para {label}"), 0);
    Ok(route())
}

pub fn has_prior() -> bool {
    prior_path().exists()
}

pub fn flush() -> Result<(), String> {
    util::run_hidden("ipconfig.exe", &["/flushdns"])?;
    let _ = util::run_hidden("netsh.exe", &["interface", "ip", "delete", "arpcache"]);
    monitor::log("rede", "Cache de DNS e ARP limpos", 0);
    Ok(())
}
