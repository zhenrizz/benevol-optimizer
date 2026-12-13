//! Ajustes por jogo. A lista vem da biblioteca do Benevol (%APPDATA%\Benevol\config.json)
//! mais os jogos adicionados aqui.
use crate::reg::{self, Val};
use crate::util;
use base64::Engine;
use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Serialize, Deserialize, Clone)]
pub struct Extra {
    pub title: String,
    pub exe: String,
}

#[derive(Serialize)]
pub struct Game {
    title: String,
    exe: String,
    from_launcher: bool,
    cover: Option<String>,
    supported: bool,
    cpu_high: bool,
    gpu_high: bool,
    fso_off: bool,
}

const IFEO: &str = r"HKLM\SOFTWARE\Microsoft\Windows NT\CurrentVersion\Image File Execution Options";
const GPU_PREF: &str = r"HKCU\Software\Microsoft\DirectX\UserGpuPreferences";
const LAYERS: &str = r"HKCU\Software\Microsoft\Windows NT\CurrentVersion\AppCompatFlags\Layers";
const FSO_FLAG: &str = "DISABLEDXMAXIMIZEDWINDOWEDMODE";

fn exe_name(exe: &str) -> String {
    Path::new(exe).file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default()
}

fn cover(path: &str) -> Option<String> {
    let bytes = std::fs::read(path).ok().filter(|b| b.len() < 3_000_000)?;
    let mime = if path.ends_with(".png") { "image/png" } else { "image/jpeg" };
    Some(format!("data:{mime};base64,{}", base64::engine::general_purpose::STANDARD.encode(bytes)))
}

fn layers(exe: &str) -> Vec<String> {
    match reg::read(LAYERS, exe) {
        Val::Str(s) => s.split_whitespace().map(String::from).collect(),
        _ => Vec::new(),
    }
}

fn state(title: String, exe: String, from_launcher: bool, cover: Option<String>) -> Game {
    let supported = exe.to_lowercase().ends_with(".exe");
    let name = exe_name(&exe);
    Game {
        cpu_high: supported && reg::read(&format!("{IFEO}\\{name}\\PerfOptions"), "CpuPriorityClass") == Val::Dword(3),
        gpu_high: supported && matches!(reg::read(GPU_PREF, &exe), Val::Str(ref s) if s.contains("GpuPreference=2")),
        fso_off: supported && layers(&exe).iter().any(|f| f == FSO_FLAG),
        title,
        exe,
        from_launcher,
        cover,
        supported,
    }
}

pub fn list() -> Vec<Game> {
    let mut out = Vec::new();
    let cfg = util::env_path("APPDATA").join("Benevol").join("config.json");
    if let Some(c) = std::fs::read_to_string(cfg).ok().and_then(|s| serde_json::from_str::<serde_json::Value>(s.trim_start_matches('\u{feff}')).ok()) {
        for g in c["custom"].as_array().into_iter().flatten() {
            let (Some(title), Some(exe)) = (g["title"].as_str(), g["exe"].as_str()) else { continue };
            let id = g["id"].as_str().unwrap_or("");
            let art = c["art"][id]["cover"].as_str().and_then(cover);
            out.push(state(title.into(), exe.into(), true, art));
        }
    }
    for e in crate::tools::settings().extra_games {
        if !out.iter().any(|g| g.exe.eq_ignore_ascii_case(&e.exe)) {
            out.push(state(e.title, e.exe, false, None));
        }
    }
    out
}

/// Só nome e executável (sem capas), para o Modo Jogo conferir a cada poucos segundos.
pub fn exe_names() -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = Vec::new();
    let cfg = util::env_path("APPDATA").join("Benevol").join("config.json");
    if let Some(c) = std::fs::read_to_string(cfg).ok().and_then(|s| serde_json::from_str::<serde_json::Value>(s.trim_start_matches('\u{feff}')).ok()) {
        for g in c["custom"].as_array().into_iter().flatten() {
            if let (Some(t), Some(e)) = (g["title"].as_str(), g["exe"].as_str()) {
                out.push((t.into(), exe_name(e)));
            }
        }
    }
    for e in crate::tools::settings().extra_games {
        out.push((e.title, exe_name(&e.exe)));
    }
    out.retain(|(_, e)| e.to_lowercase().ends_with(".exe"));
    out
}

pub fn add(exe: String) -> Result<Vec<Game>, String> {
    let exe = exe.trim().trim_matches('"').to_string();
    if !exe.to_lowercase().ends_with(".exe") || !Path::new(&exe).is_file() {
        return Err("Informe o caminho completo de um .exe que exista.".into());
    }
    let title = Path::new(&exe).file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
    crate::tools::save_settings(|s| {
        if !s.extra_games.iter().any(|g| g.exe.eq_ignore_ascii_case(&exe)) {
            s.extra_games.push(Extra { title, exe: exe.clone() });
        }
    });
    Ok(list())
}

pub fn remove(exe: String) -> Vec<Game> {
    crate::tools::save_settings(|s| s.extra_games.retain(|g| !g.exe.eq_ignore_ascii_case(&exe)));
    list()
}

pub fn set(exe: String, what: String, on: bool) -> Result<(), String> {
    if !exe.to_lowercase().ends_with(".exe") {
        return Err("Atalhos (.lnk) não podem receber ajustes por jogo.".into());
    }
    match what.as_str() {
        "cpu" => {
            let key = format!("{IFEO}\\{}\\PerfOptions", exe_name(&exe));
            reg::write(&key, "CpuPriorityClass", &if on { Val::Dword(3) } else { Val::Missing })
        }
        "gpu" => reg::write(GPU_PREF, &exe, &if on { Val::Str("GpuPreference=2;".into()) } else { Val::Missing }),
        "fso" => {
            let mut flags: Vec<String> = layers(&exe).into_iter().filter(|f| f != "~" && f != FSO_FLAG).collect();
            if on {
                flags.push(FSO_FLAG.into());
            }
            let v = if flags.is_empty() { Val::Missing } else { Val::Str(format!("~ {}", flags.join(" "))) };
            reg::write(LAYERS, &exe, &v)
        }
        _ => Err("opção desconhecida".into()),
    }
}
