//! Acesso ao registro: valores DWORD e texto, sempre na visão de 64 bits.
use serde::{Deserialize, Serialize};
use winreg::enums::*;
use winreg::RegKey;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Val {
    Dword(u32),
    Str(String),
    /// O valor não existe.
    Missing,
}

impl Val {
    /// Converte o JSON da lista de ajustes: número → DWORD, texto → REG_SZ, null → apagar.
    pub fn from_json(v: &serde_json::Value) -> Val {
        match v {
            serde_json::Value::Number(n) => Val::Dword(n.as_u64().unwrap_or(0) as u32),
            serde_json::Value::String(s) => Val::Str(s.clone()),
            _ => Val::Missing,
        }
    }
}

fn split(key: &str) -> (RegKey, &str) {
    let (hive, path) = key.split_once('\\').unwrap_or((key, ""));
    let root = match hive {
        "HKLM" => HKEY_LOCAL_MACHINE,
        "HKCR" => HKEY_CLASSES_ROOT,
        "HKU" => HKEY_USERS,
        _ => HKEY_CURRENT_USER,
    };
    (RegKey::predef(root), path)
}

pub fn read(key: &str, name: &str) -> Val {
    let (root, path) = split(key);
    let Ok(k) = root.open_subkey_with_flags(path, KEY_READ | KEY_WOW64_64KEY) else {
        return Val::Missing;
    };
    if let Ok(v) = k.get_value::<u32, _>(name) {
        return Val::Dword(v);
    }
    if let Ok(v) = k.get_value::<String, _>(name) {
        return Val::Str(v);
    }
    Val::Missing
}

pub fn write(key: &str, name: &str, val: &Val) -> Result<(), String> {
    let (root, path) = split(key);
    if let Val::Missing = val {
        return match root.open_subkey_with_flags(path, KEY_SET_VALUE | KEY_WOW64_64KEY) {
            Ok(k) => match k.delete_value(name) {
                Ok(()) => Ok(()),
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
                Err(e) => Err(friendly(e, key)),
            },
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Err(e) => Err(friendly(e, key)),
        };
    }
    let (k, _) = root
        .create_subkey_with_flags(path, KEY_SET_VALUE | KEY_WOW64_64KEY)
        .map_err(|e| friendly(e, key))?;
    match val {
        Val::Dword(d) => k.set_value(name, d),
        Val::Str(s) => k.set_value(name, s),
        Val::Missing => unreachable!(),
    }
    .map_err(|e| friendly(e, key))
}

/// Nomes das subchaves (por exemplo, as placas de rede em Tcpip\Parameters\Interfaces).
pub fn subkeys(key: &str) -> Vec<String> {
    let (root, path) = split(key);
    root.open_subkey_with_flags(path, KEY_READ | KEY_WOW64_64KEY)
        .map(|k| k.enum_keys().filter_map(Result::ok).collect())
        .unwrap_or_default()
}

fn friendly(e: std::io::Error, key: &str) -> String {
    if e.kind() == std::io::ErrorKind::PermissionDenied {
        "Sem permissão: abra o Benevol Optimizer como administrador.".into()
    } else {
        format!("{key}: {e}")
    }
}
