mod config;

use config::Config;
use std::sync::Mutex;
use tauri::{
    menu::{Menu, MenuItem},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
    AppHandle, Manager, RunEvent, State, WebviewUrl, WebviewWindowBuilder,
};
use tauri_plugin_autostart::{MacosLauncher, ManagerExt};

/// Passed by the autostart entry so a login launch stays in the tray.
const TRAY_ARG: &str = "--tray";

/// The window is destroyed on close (not hidden) so no webview stays alive while idle.
fn open_settings(app: &AppHandle) {
    if let Some(w) = app.get_webview_window("settings") {
        let _ = w.unminimize();
        let _ = w.set_focus();
        return;
    }
    if let Err(e) = WebviewWindowBuilder::new(app, "settings", WebviewUrl::default())
        .title("Toolbelt")
        .inner_size(720.0, 480.0)
        .min_inner_size(560.0, 360.0)
        .build()
    {
        eprintln!("could not open settings window: {e}");
    }
}

#[tauri::command]
fn get_config(state: State<Mutex<Config>>) -> Config {
    state.lock().unwrap().clone()
}

#[tauri::command]
fn set_module(app: AppHandle, state: State<Mutex<Config>>, id: String, enabled: bool) -> Result<(), String> {
    let mut cfg = state.lock().unwrap();
    *cfg.modules.get_mut(&id).ok_or(format!("unknown module: {id}"))? = enabled;
    cfg.save(&app).map_err(|e| e.to_string())
}

#[tauri::command]
fn get_autostart(app: AppHandle) -> Result<bool, String> {
    app.autolaunch().is_enabled().map_err(|e| e.to_string())
}

#[tauri::command]
fn set_autostart(app: AppHandle, enabled: bool) -> Result<(), String> {
    let al = app.autolaunch();
    if enabled { al.enable() } else { al.disable() }.map_err(|e| e.to_string())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        // Must be registered first: a second launch just focuses the running instance.
        .plugin(tauri_plugin_single_instance::init(|app, _, _| open_settings(app)))
        .plugin(tauri_plugin_autostart::init(MacosLauncher::LaunchAgent, Some(vec![TRAY_ARG])))
        .invoke_handler(tauri::generate_handler![get_config, set_module, get_autostart, set_autostart])
        .setup(|app| {
            app.manage(Mutex::new(Config::load(app.handle())));

            let open = MenuItem::with_id(app, "open", "Open Toolbelt", true, None::<&str>)?;
            let quit = MenuItem::with_id(app, "quit", "Quit", true, None::<&str>)?;
            TrayIconBuilder::new()
                .icon(app.default_window_icon().unwrap().clone())
                .tooltip("Toolbelt")
                .menu(&Menu::with_items(app, &[&open, &quit])?)
                .show_menu_on_left_click(false)
                .on_menu_event(|app, e| match e.id.as_ref() {
                    "open" => open_settings(app),
                    "quit" => app.exit(0),
                    _ => {}
                })
                .on_tray_icon_event(|tray, e| {
                    if let TrayIconEvent::Click { button: MouseButton::Left, button_state: MouseButtonState::Up, .. } = e {
                        open_settings(tray.app_handle());
                    }
                })
                .build(app)?;

            if !std::env::args().any(|a| a == TRAY_ARG) {
                open_settings(app.handle());
            }
            Ok(())
        })
        .build(tauri::generate_context!())
        .expect("error while building tauri application")
        .run(|_, event| {
            // Closing the last window keeps the app in the tray; only "Quit" (exit with a code) ends it.
            if let RunEvent::ExitRequested { code: None, api, .. } = event {
                api.prevent_exit();
            }
        });
}
