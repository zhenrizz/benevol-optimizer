//! Instalação de apps pelo winget e ajustes do Discord.
use crate::util;
use serde::Serialize;
use serde_json::{Map, Value};

/// Saída do `winget list`, para a interface marcar o que já está instalado.
pub fn installed() -> Result<String, String> {
    let (_, out) = util::run_hidden("winget.exe", &["list", "--accept-source-agreements", "--disable-interactivity"])?;
    Ok(out)
}

pub fn install(id: &str) -> Result<String, String> {
    if !id.chars().all(|c| c.is_ascii_alphanumeric() || ".-_+".contains(c)) {
        return Err("id inválido".into());
    }
    let (code, out) = util::run_hidden(
        "winget.exe",
        &["install", "-e", "--id", id, "--silent", "--accept-package-agreements", "--accept-source-agreements", "--disable-interactivity"],
    )?;
    // -1978335189 = já instalado e sem atualização
    if code == 0 || code == -1978335189 {
        Ok("Instalado.".into())
    } else {
        let last = out.lines().rev().find(|l| !l.trim().is_empty()).unwrap_or("").trim().to_string();
        Err(format!("O winget terminou com erro ({code}). {last}"))
    }
}

#[derive(Serialize)]
pub struct Discord {
    found: bool,
    running: bool,
    hw_accel: bool,
    open_on_startup: bool,
    skip_updates: bool,
}

fn discord_file() -> std::path::PathBuf {
    util::env_path("APPDATA").join("discord").join("settings.json")
}

fn discord_running() -> bool {
    util::run_hidden("tasklist.exe", &["/FI", "IMAGENAME eq Discord.exe", "/NH"])
        .map(|(_, o)| o.to_lowercase().contains("discord.exe"))
        .unwrap_or(false)
}

fn read_discord() -> Option<Map<String, Value>> {
    let s = std::fs::read_to_string(discord_file()).ok()?;
    serde_json::from_str::<Value>(&s).ok()?.as_object().cloned()
}

pub fn discord() -> Discord {
    let m = read_discord();
    let b = |k: &str, d: bool| m.as_ref().and_then(|m| m.get(k)).and_then(Value::as_bool).unwrap_or(d);
    Discord {
        found: m.is_some(),
        running: discord_running(),
        hw_accel: b("enableHardwareAcceleration", true),
        open_on_startup: b("OPEN_ON_STARTUP", true),
        skip_updates: b("SKIP_HOST_UPDATE", false),
    }
}

pub fn set_discord(key: &str, on: bool) -> Result<Discord, String> {
    let key = match key {
        "hw_accel" => "enableHardwareAcceleration",
        "open_on_startup" => "OPEN_ON_STARTUP",
        "skip_updates" => "SKIP_HOST_UPDATE",
        _ => return Err("opção desconhecida".into()),
    };
    if discord_running() {
        return Err("Feche o Discord (inclusive na bandeja) antes; ele regrava o arquivo ao sair.".into());
    }
    let mut m = read_discord().ok_or("Discord não encontrado.")?;
    m.insert(key.into(), Value::Bool(on));
    std::fs::write(discord_file(), serde_json::to_string_pretty(&Value::Object(m)).unwrap()).map_err(|e| e.to_string())?;
    Ok(discord())
}
