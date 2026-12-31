use arisa32_bridge_core::{Config, Game};
use std::{
    fs,
    path::{Path, PathBuf},
};
use tauri::{AppHandle, Manager};

fn settings_dir(app: &AppHandle) -> Result<PathBuf, String> {
    app.path().app_config_dir().map_err(|e| e.to_string())
}

#[tauri::command]
pub fn lan_networks() -> Result<Vec<arisa32_bridge_core::Network>, String> {
    arisa32_bridge_core::networks().map_err(|_| "no local network".into())
}

#[derive(serde::Deserialize)]
struct GoogleSettings {
    #[serde(default)]
    desktop_json: PathBuf,
    #[serde(default)]
    web_client: String,
}

pub fn google_defaults(app: &AppHandle) -> Result<Option<(PathBuf, String)>, String> {
    let path = settings_dir(app)?.join("bridge-google.json");
    let bytes = match fs::read(path) {
        Ok(bytes) => bytes,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(_) => return Err("read desktop OAuth JSON".into()),
    };
    let settings: GoogleSettings =
        serde_json::from_slice(&bytes).map_err(|_| "configure Desktop and Web OAuth clients")?;
    Ok(Some((settings.desktop_json, settings.web_client)))
}

fn save_at(directory: &Path, config: &Config) -> std::io::Result<()> {
    fs::create_dir_all(directory)?;
    let mut new = tempfile::NamedTempFile::new_in(directory)?;
    serde_json::to_writer_pretty(&mut new, config)?;
    new.as_file().sync_all()?;
    new.persist(directory.join("bridge.json"))?;
    Ok(())
}

#[tauri::command]
pub fn save_config(app: AppHandle, config: Config) -> Result<(), String> {
    let service = app.state::<crate::service::Service>();
    let controller = service.lock().unwrap();
    if !controller.can_edit_config() {
        return Err("Bridge running; use Manage games".into());
    }
    config.validate_google().map_err(|e| e.to_string())?;
    save_at(&settings_dir(&app)?, &config).map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn update_games(app: AppHandle, games: Vec<Game>) -> Result<(), String> {
    let pairing = app
        .state::<crate::service::Service>()
        .lock()
        .unwrap()
        .active_pairing()?;
    let directory = settings_dir(&app)?;
    tauri::async_runtime::spawn_blocking(move || {
        let mut config = arisa32_bridge_core::load(&directory.join("bridge.json"))
            .map_err(|e| format!("{e:#}"))?;
        config.games = games;
        pairing
            .update_games(&config, || save_at(&directory, &config))
            .map_err(|e| format!("{e:#}"))
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
pub fn load_config(app: AppHandle) -> Result<Option<Config>, String> {
    let path = settings_dir(&app)?.join("bridge.json");
    if !path.try_exists().map_err(|e| e.to_string())? {
        return Ok(None);
    }
    arisa32_bridge_core::load(&path)
        .map(Some)
        .map_err(|e| format!("{e:#}"))
}

#[tauri::command]
pub async fn import_config() -> Result<Option<Config>, String> {
    let Some(file) = rfd::AsyncFileDialog::new()
        .add_filter("bridge.json", &["json"])
        .pick_file()
        .await
    else {
        return Ok(None);
    };
    arisa32_bridge_core::load(file.path())
        .map(Some)
        .map_err(|e| format!("{e:#}"))
}

#[tauri::command]
pub async fn pick_oauth() -> Option<PathBuf> {
    rfd::AsyncFileDialog::new()
        .add_filter("OAuth Desktop", &["json"])
        .pick_file()
        .await
        .map(|file| file.path().to_owned())
}

#[tauri::command]
pub async fn pick_game() -> Result<Option<(String, PathBuf, Option<&'static str>)>, String> {
    let Some(file) = rfd::AsyncFileDialog::new()
        .add_filter("ADV32", &["exe", "EXE"])
        .pick_file()
        .await
    else {
        return Ok(None);
    };
    let parent = file.path().parent().ok_or("Choose the game's main EXE")?;
    let dirs = fs::read_dir(parent).map_err(|e| e.to_string())?;
    let mut candidates = dirs.flatten().filter(|e| {
        e.file_name().eq_ignore_ascii_case("AdvData") && e.file_type().is_ok_and(|t| t.is_dir())
    });
    let data = candidates
        .next()
        .ok_or("AdvData missing beside EXE")?
        .path();
    if candidates.next().is_some() {
        return Err("Ambiguous AdvData directory".into());
    }
    let executable = file.file_name();
    let profile = profile_for(&executable);
    Ok(Some((executable, data, profile)))
}

fn profile_for(exe: &str) -> Option<&'static str> {
    let lower = exe.to_ascii_lowercase();
    let stem = lower.strip_suffix(".exe")?;
    let id = match stem {
        "dcpcdvd" => "dcpc",
        "dcasdvd" => "dcas",
        "dc2scdvd" => "dc2sc",
        "dc4phdl" => "dc4ph",
        "dsao" => "dal_segno",
        // DST.exe can be either Steam edition. Let the owner choose.
        "dst" => return None,
        name => name.strip_suffix("launcher").unwrap_or(name),
    };
    arisa32_bridge_core::PROFILES
        .iter()
        .find(|(key, _)| *key == id)
        .map(|(key, _)| *key)
}

#[tauri::command]
pub async fn check_games(games: Vec<Game>) -> Result<Vec<String>, String> {
    tauri::async_runtime::spawn_blocking(move || arisa32_bridge_core::check(games))
        .await
        .map_err(|e| e.to_string())?
        .map_err(|e| format!("{e:#}"))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn suggests_known_exes_but_never_guesses_an_edition() {
        assert_eq!(profile_for("DC4PHDL.EXE"), Some("dc4ph"));
        assert_eq!(profile_for("DCSV.exe"), Some("dcsv"));
        assert_eq!(profile_for("DCAS.exe"), Some("dcas"));
        assert_eq!(profile_for("DCASLauncher.exe"), Some("dcas"));
        assert_eq!(profile_for("DCOnsen.exe"), Some("dconsen"));
        assert_eq!(profile_for("DC2FY.exe"), Some("dc2fy"));
        assert_eq!(profile_for("CDCD.exe"), Some("cdcd"));
        assert_eq!(profile_for("CDCD2.exe"), Some("cdcd2"));
        assert_eq!(profile_for("TPSakura.exe"), Some("tpsakura"));
        assert_eq!(profile_for("DC2SCLauncher.exe"), Some("dc2sc"));
        for exe in ["DST.exe", "dc3r.exe", "custom.exe", "dc4.ini"] {
            assert_eq!(profile_for(exe), None);
        }
    }
    #[test]
    fn saved_settings_round_trip_and_do_not_embed_oauth_contents() {
        let temp = tempfile::tempdir().unwrap();
        let sample = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../bridge.example.json");
        let config = arisa32_bridge_core::load(&sample).unwrap();
        for _ in 0..2 {
            save_at(temp.path(), &config).unwrap();
        }
        let read = arisa32_bridge_core::load(&temp.path().join("bridge.json")).unwrap();
        let json = serde_json::to_value(read).unwrap();
        assert_eq!(json, serde_json::to_value(config).unwrap());
        assert!(json.get("client_secret").is_none());
        assert_eq!(fs::read_dir(temp.path()).unwrap().count(), 1);
    }
}
