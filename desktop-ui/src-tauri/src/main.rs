#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod service;
mod settings;
mod updates;

use service::{Service, bridge_status, pairing_qr, renew_code, start_bridge, stop_bridge};
use settings::{check_games, import_config, load_config, pick_game, pick_oauth, save_config};
use tauri::{
    AppHandle, Emitter, Manager, WindowEvent,
    menu::{Menu, MenuItem},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
};

fn restore(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.show();
        let _ = window.unminimize();
        let _ = window.set_focus();
    }
}

#[tauri::command]
fn quit(app: AppHandle, confirmed: bool) -> bool {
    if app.state::<Service>().lock().unwrap().is_updating() {
        return false;
    }
    if !stop_bridge(app.state::<Service>(), confirmed) {
        return false;
    }
    app.exit(0);
    true
}

fn request_quit(app: &AppHandle) {
    if app.state::<Service>().lock().unwrap().is_updating() {
        restore(app);
        let _ = app.emit("update-busy", ());
        return;
    }
    if !quit(app.clone(), false) {
        restore(app);
        let _ = app.emit("confirm-quit", ());
    }
}

struct TrayLabels {
    show: MenuItem<tauri::Wry>,
    exit: MenuItem<tauri::Wry>,
}

#[tauri::command]
fn profiles() -> &'static [(&'static str, &'static str)] {
    arisa32_bridge_core::PROFILES
}

#[tauri::command]
fn profile_policies() -> &'static [arisa32_bridge_core::ProfileSpec] {
    arisa32_bridge_core::PROFILE_CATALOG
}

#[tauri::command]
fn set_theme(app: AppHandle, theme: &str) -> Result<(), String> {
    let theme = match theme {
        "light" => Some(tauri::Theme::Light),
        "dark" => Some(tauri::Theme::Dark),
        "system" => None,
        _ => return Err("unknown theme".into()),
    };
    app.get_webview_window("main")
        .ok_or("main window unavailable")?
        .set_theme(theme)
        .map_err(|error| error.to_string())
}

#[tauri::command]
fn platform(app: AppHandle, indonesian: bool) -> (bool, bool) {
    let Some(labels) = app.try_state::<TrayLabels>() else {
        return (false, cfg!(unix));
    };
    let (show, exit) = if indonesian {
        ("Buka Arisa32 Bridge", "Keluar")
    } else {
        ("Open Arisa32 Bridge", "Quit")
    };
    let _ = labels.show.set_text(show);
    let _ = labels.exit.set_text(exit);
    (true, cfg!(unix))
}

fn install_tray(app: &AppHandle) -> Result<(), Box<dyn std::error::Error>> {
    let show = MenuItem::with_id(app, "open", "Open Arisa32 Bridge", true, None::<&str>)?;
    let exit = MenuItem::with_id(app, "quit", "Quit", true, None::<&str>)?;
    let menu = Menu::with_items(app, &[&show, &exit])?;
    let icon = app
        .default_window_icon()
        .ok_or("missing tray icon")?
        .clone();
    TrayIconBuilder::with_id("main")
        .icon(icon)
        .tooltip("Arisa32 Bridge")
        .menu(&menu)
        .show_menu_on_left_click(cfg!(not(windows)))
        .on_menu_event(|app, event| match event.id().as_ref() {
            "open" => restore(app),
            "quit" => request_quit(app),
            _ => (),
        })
        .on_tray_icon_event(|tray, event| {
            if cfg!(windows)
                && matches!(
                    event,
                    TrayIconEvent::Click {
                        button: MouseButton::Left,
                        button_state: MouseButtonState::Up,
                        ..
                    }
                )
            {
                restore(tray.app_handle());
            }
        })
        .build(app)?;
    app.manage(TrayLabels { show, exit });
    Ok(())
}

fn main() {
    let app = tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _, _| restore(app)))
        .plugin(tauri_plugin_updater::Builder::new().build())
        .manage(Service::default())
        .invoke_handler(tauri::generate_handler![
            start_bridge,
            stop_bridge,
            bridge_status,
            pairing_qr,
            renew_code,
            settings::lan_networks,
            save_config,
            load_config,
            import_config,
            pick_oauth,
            pick_game,
            check_games,
            settings::update_games,
            updates::update_status,
            updates::set_automatic_updates,
            updates::check_update,
            updates::install_update,
            set_theme,
            profiles,
            profile_policies,
            platform,
            quit
        ])
        .setup(|app| {
            updates::setup(app.handle());
            if let Err(err) = install_tray(app.handle()) {
                eprintln!("Tray unavailable: {err}");
            }
            Ok(())
        })
        .on_window_event(|window, event| {
            if window.label() != "main" {
                return;
            }
            let tray = window.try_state::<TrayLabels>().is_some();
            match event {
                WindowEvent::CloseRequested { api, .. } => {
                    api.prevent_close();
                    if !tray || window.hide().is_err() {
                        request_quit(window.app_handle());
                    }
                }
                WindowEvent::Resized(_) | WindowEvent::Focused(false)
                    if tray && window.is_minimized().unwrap_or(false) =>
                {
                    let _ = window.hide();
                }
                _ => (),
            }
        })
        .build(tauri::generate_context!());
    match app {
        Ok(app) => app.run(|_app, event| match event {
            tauri::RunEvent::ExitRequested { api, .. }
                if _app.state::<Service>().lock().unwrap().is_updating() =>
            {
                api.prevent_exit();
                restore(_app);
                let _ = _app.emit("update-busy", ());
            }
            #[cfg(target_os = "macos")]
            tauri::RunEvent::Reopen { .. } => restore(_app),
            tauri::RunEvent::Exit => {
                stop_bridge(_app.state::<Service>(), true);
            }
            _ => (),
        }),
        Err(err) => {
            rfd::MessageDialog::new()
                .set_title("Arisa32 Bridge")
                .set_level(rfd::MessageLevel::Error)
                .set_description(err.to_string())
                .show();
        }
    }
}
