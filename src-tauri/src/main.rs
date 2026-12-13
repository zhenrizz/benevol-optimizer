#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod apps;
mod gamemode;
mod games;
mod monitor;
mod net;
mod procs;
mod reg;
mod system;
mod tools;
mod tweaks;
mod util;

use std::collections::BTreeMap;
use tauri::menu::{Menu, MenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Manager, WindowEvent};

type R<T> = Result<T, String>;

/// Roda trabalho pesado fora da thread da interface.
async fn bg<T: Send + 'static>(f: impl FnOnce() -> T + Send + 'static) -> R<T> {
    tauri::async_runtime::spawn_blocking(f).await.map_err(|e| e.to_string())
}

// ------------------------------------------------------------ sistema
#[tauri::command]
async fn sys_info() -> R<system::Info> { bg(system::info).await }
#[tauri::command]
fn sys_live() -> system::Live { system::live() }
#[tauri::command]
fn cpu_now() -> f32 { monitor::cpu_percent() }
#[tauri::command]
async fn ping_now() -> R<Option<u32>> {
    bg(|| monitor::ping([1, 1, 1, 1], 1000).or_else(|| monitor::ping([8, 8, 8, 8], 1000))).await
}
#[tauri::command]
fn history() -> Vec<monitor::Event> { monitor::history() }

// ------------------------------------------------------------ ajustes
#[tauri::command]
async fn tweaks_list() -> R<Vec<tweaks::View>> { bg(tweaks::list).await }
#[tauri::command]
async fn tweak_set(id: String, on: bool) -> R<tweaks::View> {
    bg(move || {
        let r = if on { tweaks::apply(&id) } else { tweaks::revert(&id) };
        if r.is_ok() {
            monitor::log("ajuste", format!("{}: {}", if on { "Aplicado" } else { "Desfeito" }, tweaks::title(&id)), 0);
        }
        r
    })
    .await?
}
#[tauri::command]
async fn tweaks_batch(ids: Vec<String>, on: bool, label: Option<String>) -> R<BTreeMap<String, String>> {
    bg(move || {
        let errs = tweaks::batch(&ids, on);
        let ok = ids.len() - errs.len();
        if ok > 0 {
            let what = label.unwrap_or_else(|| if on { "Ajustes aplicados".into() } else { "Ajustes desfeitos".into() });
            monitor::log("ajuste", format!("{what} ({ok})"), 0);
        }
        errs
    })
    .await
}

// ------------------------------------------------------------ ferramentas
#[tauri::command]
fn timer_info() -> tools::Timer { tools::timer_info() }
#[tauri::command]
async fn sleep_test() -> R<tools::SleepTest> { bg(tools::sleep_test).await }
#[tauri::command]
fn timer_set(value: u32) -> tools::Timer { tools::set_timer(value) }
#[tauri::command]
async fn ram_purge(trim: Option<bool>) -> R<u64> {
    bg(move || {
        let mut b = if trim.unwrap_or(false) { procs::trim_all() } else { 0 };
        b += tools::purge_standby()?;
        monitor::log("memoria", "Memória liberada", b);
        Ok(b)
    })
    .await?
}
#[tauri::command]
async fn ram_top() -> R<Vec<procs::Usage>> { bg(|| procs::top_memory(12)).await }
#[tauri::command]
fn auto_clean_set(minutes: u32) -> tools::Settings { tools::save_settings(|s| s.auto_clean_min = minutes.min(240)) }
#[tauri::command]
fn settings_get() -> tools::Settings { tools::settings() }
#[tauri::command]
fn auto_purge_set(on: bool, below_mb: u32) -> tools::Settings {
    tools::save_settings(|s| {
        s.auto_purge = on;
        s.purge_below_mb = below_mb.clamp(256, 8192);
    })
}
#[tauri::command]
async fn power_plans() -> R<Vec<tools::Plan>> { bg(tools::plans).await }
#[tauri::command]
async fn power_create() -> R<Vec<tools::Plan>> { bg(tools::create_plan).await? }
#[tauri::command]
async fn power_set(guid: String) -> R<Vec<tools::Plan>> { bg(move || tools::set_plan(&guid)).await? }
#[tauri::command]
async fn clean_scan() -> R<Vec<tools::CleanTarget>> { bg(tools::scan).await }
#[tauri::command]
async fn clean_run(ids: Vec<String>) -> R<u64> {
    bg(move || {
        let b = tools::clean(&ids);
        monitor::log("limpeza", format!("Limpeza de {} itens", ids.len()), b);
        b
    })
    .await
}
#[tauri::command]
async fn restore_point() -> R<String> { bg(tools::restore_point).await? }
#[tauri::command]
async fn autostart_get() -> R<bool> { bg(tools::autostart_enabled).await }
#[tauri::command]
async fn autostart_set(on: bool) -> R<bool> { bg(move || tools::set_autostart(on)).await? }

// ------------------------------------------------------------ rede
#[tauri::command]
async fn net_route() -> R<net::Route> { bg(net::route).await }
#[tauri::command]
async fn dns_bench() -> R<Vec<net::Bench>> { bg(net::bench).await }
#[tauri::command]
async fn dns_set(id: String) -> R<net::Route> { bg(move || net::set_dns(&id)).await? }
#[tauri::command]
fn dns_has_prior() -> bool { net::has_prior() }
#[tauri::command]
async fn net_flush() -> R<()> { bg(net::flush).await? }

// ------------------------------------------------------------ inicialização e apps de fábrica
#[tauri::command]
async fn startup_list() -> R<Vec<procs::Startup>> { bg(procs::startup).await }
#[tauri::command]
async fn startup_set(id: String, on: bool) -> R<Vec<procs::Startup>> { bg(move || procs::set_startup(&id, on)).await? }
#[tauri::command]
async fn appx_list() -> R<Vec<procs::AppxView>> { bg(procs::appx).await? }
#[tauri::command]
async fn appx_remove(pkgs: Vec<String>) -> R<Vec<procs::AppxView>> { bg(move || procs::remove_appx(&pkgs)).await? }

// ------------------------------------------------------------ modo jogo
#[tauri::command]
fn gamemode_get() -> gamemode::Status { gamemode::status() }
#[tauri::command]
async fn gamemode_set(config: gamemode::Config) -> R<gamemode::Status> { bg(move || gamemode::set_config(config)).await }

// ------------------------------------------------------------ jogos e apps
#[tauri::command]
async fn games_list() -> R<Vec<games::Game>> { bg(games::list).await }
#[tauri::command]
async fn game_add(exe: String) -> R<Vec<games::Game>> { bg(move || games::add(exe)).await? }
#[tauri::command]
async fn game_remove(exe: String) -> R<Vec<games::Game>> { bg(move || games::remove(exe)).await }
#[tauri::command]
async fn game_set(exe: String, what: String, on: bool) -> R<()> { bg(move || games::set(exe, what, on)).await? }
#[tauri::command]
async fn apps_installed() -> R<String> { bg(apps::installed).await? }
#[tauri::command]
async fn app_install(id: String) -> R<String> { bg(move || apps::install(&id)).await? }
#[tauri::command]
async fn discord_get() -> R<apps::Discord> { bg(apps::discord).await }
#[tauri::command]
async fn discord_set(key: String, on: bool) -> R<apps::Discord> { bg(move || apps::set_discord(&key, on)).await? }

// ------------------------------------------------------------ janela
fn show(app: &AppHandle) {
    if let Some(w) = app.get_webview_window("main") {
        let _ = w.show();
        let _ = w.unminimize();
        let _ = w.set_focus();
    }
}

/// Fechar: se o timer ou a limpeza automática estão ligados, vai para a bandeja.
#[tauri::command]
fn app_close(app: AppHandle) -> bool {
    if tools::keep_alive() {
        if let Some(w) = app.get_webview_window("main") {
            let _ = w.hide();
        }
        true
    } else {
        app.exit(0);
        false
    }
}
#[tauri::command]
fn app_quit(app: AppHandle) { app.exit(0) }

fn main() {
    // Reaplica o que precisa do processo vivo.
    let s = tools::settings();
    if s.timer != 0 {
        tools::set_timer(s.timer);
    }
    tools::start_auto_purge();
    tools::start_auto_clean();
    gamemode::start();
    let start_hidden = std::env::args().any(|a| a == "--tray");

    tauri::Builder::default()
        .setup(move |app| {
            let open = MenuItem::with_id(app, "open", "Abrir Benevol Optimizer", true, None::<&str>)?;
            let quit = MenuItem::with_id(app, "quit", "Sair", true, None::<&str>)?;
            let menu = Menu::with_items(app, &[&open, &quit])?;
            TrayIconBuilder::with_id("tray")
                .icon(app.default_window_icon().unwrap().clone())
                .tooltip("Benevol Optimizer")
                .menu(&menu)
                .show_menu_on_left_click(false)
                .on_menu_event(|app, e| match e.id.as_ref() {
                    "open" => show(app),
                    "quit" => app.exit(0),
                    _ => {}
                })
                .on_tray_icon_event(|tray, e| {
                    if let TrayIconEvent::Click { button: MouseButton::Left, button_state: MouseButtonState::Up, .. } = e {
                        show(tray.app_handle());
                    }
                })
                .build(app)?;
            // A janela nasce invisível (sem piscar branco); só aparece se não for início na bandeja.
            if !(start_hidden && tools::keep_alive()) {
                show(app.handle());
            }
            Ok(())
        })
        .on_window_event(|w, e| {
            if let WindowEvent::CloseRequested { api, .. } = e {
                if tools::keep_alive() {
                    api.prevent_close();
                    let _ = w.hide();
                }
            }
        })
        .invoke_handler(tauri::generate_handler![
            sys_info, sys_live, tweaks_list, tweak_set, tweaks_batch, timer_info, timer_set, ram_purge,
            settings_get, auto_purge_set, power_plans, power_create, power_set, clean_scan, clean_run,
            restore_point, autostart_get, autostart_set, games_list, game_add, game_remove, game_set,
            apps_installed, app_install, discord_get, discord_set, app_close, app_quit, cpu_now, ping_now,
            history, ram_top, auto_clean_set, net_route, dns_bench, dns_set, dns_has_prior, net_flush,
            startup_list, startup_set, appx_list, appx_remove, gamemode_get, gamemode_set, sleep_test
        ])
        .run(tauri::generate_context!())
        .expect("erro ao iniciar o Benevol Optimizer");
}
