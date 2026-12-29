use crate::service::Service;
use serde::{Deserialize, Serialize};
use std::{
    fs,
    path::Path,
    sync::Mutex,
    time::{Duration, Instant},
};
use tauri::{AppHandle, Emitter, Manager};
use tauri_plugin_updater::{Update, UpdaterExt};

#[derive(Clone, Copy, Serialize, Deserialize)]
struct Preferences {
    automatic: bool,
}

impl Default for Preferences {
    fn default() -> Self {
        Self { automatic: true }
    }
}

#[derive(Clone, Serialize)]
pub struct Snapshot {
    automatic: bool,
    current: String,
    phase: String,
    version: Option<String>,
    downloaded: u64,
    total: Option<u64>,
}

struct State {
    snapshot: Snapshot,
    available: Option<Update>,
}

type Updates = Mutex<State>;

fn preferences_at(directory: &Path) -> Result<Preferences, String> {
    match fs::read(directory.join("updates.json")) {
        Ok(bytes) => {
            serde_json::from_slice(&bytes).map_err(|_| "update settings unreadable".into())
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Preferences::default()),
        Err(_) => Err("update settings unreadable".into()),
    }
}

fn save_at(directory: &Path, preferences: Preferences) -> Result<(), String> {
    let save = || -> Result<(), Box<dyn std::error::Error>> {
        fs::create_dir_all(directory)?;
        let mut file = tempfile::NamedTempFile::new_in(directory)?;
        serde_json::to_writer_pretty(&mut file, &preferences)?;
        file.as_file().sync_all()?;
        file.persist(directory.join("updates.json"))?;
        Ok(())
    };
    save().map_err(|_| "update settings not saved".into())
}

fn publish(app: &AppHandle) {
    let snapshot = update_status(app.clone());
    let _ = app.emit("update-changed", snapshot);
}

pub fn setup(app: &AppHandle) {
    let preferences = app
        .path()
        .app_config_dir()
        .map_err(|_| ())
        .and_then(|dir| preferences_at(&dir).map_err(|_| ()));
    app.manage(Mutex::new(State {
        snapshot: Snapshot {
            automatic: preferences.as_ref().is_ok_and(|p| p.automatic),
            current: app.package_info().version.to_string(),
            phase: if preferences.is_ok() {
                "idle"
            } else {
                "settings_error"
            }
            .into(),
            version: None,
            downloaded: 0,
            total: None,
        },
        available: None,
    }));
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        tokio::time::sleep(Duration::from_secs(15)).await;
        loop {
            // Automatic checks wait while a phone connection is active.
            if app.state::<Service>().lock().unwrap().can_edit_config() {
                let _ = check_update(app.clone(), true).await;
            }
            tokio::time::sleep(Duration::from_secs(6 * 60 * 60)).await;
        }
    });
}

#[tauri::command]
pub fn update_status(app: AppHandle) -> Snapshot {
    app.state::<Updates>().lock().unwrap().snapshot.clone()
}

#[tauri::command]
pub fn set_automatic_updates(app: AppHandle, automatic: bool) -> Result<(), String> {
    let state = app.state::<Updates>();
    let mut state = state.lock().unwrap();
    let directory = app
        .path()
        .app_config_dir()
        .map_err(|_| "update settings not saved")?;
    save_at(&directory, Preferences { automatic })?;
    state.snapshot.automatic = automatic;
    if state.snapshot.phase == "settings_error" {
        state.snapshot.phase = "idle".into();
    }
    drop(state);
    publish(&app);
    Ok(())
}

#[tauri::command]
pub async fn check_update(app: AppHandle, automatic: bool) -> Result<(), String> {
    {
        let state = app.state::<Updates>();
        let mut state = state.lock().unwrap();
        if automatic && !state.snapshot.automatic {
            return Ok(());
        }
        if matches!(
            state.snapshot.phase.as_str(),
            "checking" | "downloading" | "installing"
        ) {
            return Ok(());
        }
        state.snapshot.phase = "checking".into();
    }
    publish(&app);
    let result = async {
        app.updater_builder()
            .timeout(Duration::from_secs(30))
            .build()?
            .check()
            .await
    }
    .await;
    {
        let state = app.state::<Updates>();
        let mut state = state.lock().unwrap();
        match result {
            Ok(update) => {
                state.snapshot.phase = if update.is_some() {
                    "available"
                } else {
                    "current"
                }
                .into();
                state.snapshot.version = update.as_ref().map(|update| update.version.clone());
                state.available = update;
            }
            Err(error) => {
                eprintln!("Update check failed: {error}");
                state.snapshot.phase = match error {
                    tauri_plugin_updater::Error::ReleaseNotFound => "unpublished",
                    _ => "check_error",
                }
                .into();
                state.snapshot.version = None;
                state.available = None;
            }
        }
    }
    publish(&app);
    Ok(())
}

struct Installation(AppHandle);

impl Drop for Installation {
    fn drop(&mut self) {
        self.0.state::<Service>().lock().unwrap().end_update();
    }
}

#[tauri::command]
pub async fn install_update(app: AppHandle) -> Result<(), String> {
    app.state::<Service>().lock().unwrap().begin_update()?;
    let _installation = Installation(app.clone());
    let update = {
        let state = app.state::<Updates>();
        let mut state = state.lock().unwrap();
        if state.snapshot.phase != "available" {
            return Err("no update ready".into());
        }
        let mut update = state.available.clone().ok_or("no update ready")?;
        update.timeout = Some(Duration::from_secs(15 * 60));
        // The endpoint is fixed and downloads must use HTTPS as well.
        if update.download_url.scheme() != "https" {
            return Err("insecure update download".into());
        }
        state.snapshot.phase = "downloading".into();
        state.snapshot.downloaded = 0;
        state.snapshot.total = None;
        update
    };
    publish(&app);
    let result = async {
        let mut last_progress = Instant::now();
        let bytes = update
            .download(
                |chunk, total| {
                    let updates = app.state::<Updates>();
                    let mut state = updates.lock().unwrap();
                    state.snapshot.downloaded += chunk as u64;
                    state.snapshot.total = total;
                    let finished = total.is_some_and(|total| state.snapshot.downloaded >= total);
                    drop(state);
                    if finished || last_progress.elapsed() >= Duration::from_millis(100) {
                        publish(&app);
                        last_progress = Instant::now();
                    }
                },
                || {},
            )
            .await?;
        app.state::<Updates>().lock().unwrap().snapshot.phase = "installing".into();
        publish(&app);
        tauri::async_runtime::spawn_blocking(move || update.install(bytes))
            .await
            .map_err(|_| {
                tauri_plugin_updater::Error::Io(std::io::Error::other("update worker stopped"))
            })?
    }
    .await;
    if let Err(error) = result {
        eprintln!("Update installation failed: {error}");
        app.state::<Updates>().lock().unwrap().snapshot.phase = "install_error".into();
        publish(&app);
        return Ok(());
    }
    drop(_installation);
    app.restart();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn automatic_checks_can_be_disabled_and_survive_restart() {
        let dir = tempfile::tempdir().unwrap();
        assert!(preferences_at(dir.path()).unwrap().automatic);
        save_at(dir.path(), Preferences { automatic: false }).unwrap();
        assert!(!preferences_at(dir.path()).unwrap().automatic);
        save_at(dir.path(), Preferences { automatic: true }).unwrap();
        assert!(preferences_at(dir.path()).unwrap().automatic);
        assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 1);
    }

    #[test]
    fn unreadable_preferences_are_reported_and_not_reset_silently() {
        let dir = tempfile::tempdir().unwrap();
        fs::write(dir.path().join("updates.json"), b"invalid").unwrap();
        assert!(preferences_at(dir.path()).is_err());
        assert_eq!(
            fs::read(dir.path().join("updates.json")).unwrap(),
            b"invalid"
        );
    }

    #[test]
    fn release_updates_require_https_signatures_and_newer_versions() {
        let config: serde_json::Value =
            serde_json::from_str(include_str!("../tauri.conf.json")).unwrap();
        let updater = &config["plugins"]["updater"];
        assert_eq!(updater["requireSignedVersion"], true);
        assert_eq!(updater["allowDowngrades"], false);
        assert_eq!(
            updater["endpoints"][0],
            "https://github.com/SakuraSymphonyReTranslation/Arisa32-Bridge/releases/latest/download/latest.json"
        );
        assert!(updater["dangerousInsecureTransportProtocol"].is_null());
        assert!(updater["pubkey"].as_str().is_some_and(|key| key.len() > 40));
    }
}
