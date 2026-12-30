use arisa32_bridge_core::{Config, Connection, Pairing, Startup};
use serde::Serialize;
use std::sync::Mutex;
use tauri::{AppHandle, Emitter, Manager, State};
use tokio::sync::oneshot;

#[derive(Clone, Default, Serialize)]
#[serde(tag = "phase", content = "detail", rename_all = "lowercase")]
pub enum Status {
    #[default]
    Stopped,
    Starting(Startup),
    Running,
    Stopping,
    Error(String),
}

#[derive(Default)]
pub struct Controller {
    status: Status,
    updating: bool,
    pairing: Option<Pairing>,
    cancel: Option<oneshot::Sender<()>>,
}

pub type Service = Mutex<Controller>;

impl Controller {
    pub fn can_edit_config(&self) -> bool {
        !self.updating && matches!(self.status, Status::Stopped | Status::Error(_))
    }

    pub fn is_updating(&self) -> bool {
        self.updating
    }

    pub fn begin_update(&mut self) -> Result<(), String> {
        if !self.can_edit_config() {
            return Err("update requires stopped Bridge".into());
        }
        self.updating = true;
        Ok(())
    }

    pub fn end_update(&mut self) {
        self.updating = false;
    }

    pub fn active_pairing(&self) -> Result<Pairing, String> {
        self.pairing.clone().ok_or_else(|| "Bridge stopped".into())
    }

    fn begin(&mut self) -> Result<oneshot::Receiver<()>, String> {
        if self.updating {
            return Err("update in progress".into());
        }
        if !matches!(self.status, Status::Stopped | Status::Error(_)) {
            return Err("Bridge is already active".into());
        }
        let (send, receive) = oneshot::channel();
        self.status = Status::Starting(Startup::SigningIn);
        self.cancel = Some(send);
        Ok(receive)
    }

    fn progress(&mut self, progress: Startup) {
        if matches!(self.status, Status::Starting(_)) {
            self.status = Status::Starting(progress);
        }
    }

    fn ready(&mut self, pairing: Pairing) {
        if matches!(self.status, Status::Starting(_)) {
            self.pairing = Some(pairing);
            self.status = Status::Running;
        }
    }

    fn stop(&mut self, confirmed: bool) -> bool {
        if !confirmed
            && self
                .pairing
                .as_ref()
                .is_some_and(|p| matches!(p.status(), Connection::Connected { .. }))
        {
            return false;
        }
        self.pairing = None;
        if let Some(cancel) = self.cancel.take() {
            self.status = Status::Stopping;
            let _ = cancel.send(());
        }
        true
    }

    fn finish(&mut self, result: Result<(), String>) {
        self.pairing = None;
        self.cancel = None;
        self.status = match result {
            Err(err) if !matches!(self.status, Status::Stopping) => Status::Error(err),
            _ => Status::Stopped,
        };
    }
}

#[tauri::command]
pub fn bridge_status(service: State<'_, Service>) -> (Status, Option<Connection>) {
    let controller = service.lock().unwrap();
    (
        controller.status.clone(),
        controller.pairing.as_ref().map(Pairing::status),
    )
}

#[tauri::command]
pub fn renew_code(service: State<'_, Service>) -> bool {
    service
        .lock()
        .unwrap()
        .pairing
        .as_ref()
        .is_some_and(Pairing::renew)
}

fn qr_pixels(code: &str) -> Result<Vec<bool>, String> {
    let qr = qrcode::QrCode::new(format!("ARISA32:1:{code}")).map_err(|e| e.to_string())?;
    Ok(qr
        .to_colors()
        .into_iter()
        .map(|v| v == qrcode::Color::Dark)
        .collect())
}

#[tauri::command]
pub fn pairing_qr(service: State<'_, Service>) -> Result<Option<Vec<bool>>, String> {
    let (_, state) = bridge_status(service);
    match state {
        Some(Connection::Waiting { code, .. }) => qr_pixels(&code).map(Some),
        _ => Ok(None),
    }
}

// Dropping this session's runtime also stops the OAuth callback and active TLS connections.
fn host(app: &AppHandle, config: Config, cancel: oneshot::Receiver<()>) -> Result<(), String> {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .map_err(|err| err.to_string())?;
    runtime.block_on(async {
        let progress_app = app.clone();
        let session = arisa32_bridge_core::serve(
            config,
            move |progress| {
                progress_app
                    .state::<Service>()
                    .lock()
                    .unwrap()
                    .progress(progress);
                let _ = progress_app.emit("bridge-changed", ());
            },
            |pairing| {
                app.state::<Service>().lock().unwrap().ready(pairing);
                let _ = app.emit("bridge-changed", ());
            },
        );
        tokio::select! {
            biased;
            _ = cancel => Ok(()),
            result = session => result.map_err(|err| format!("{err:#}")),
        }
    })
}

#[tauri::command]
pub fn start_bridge(
    app: AppHandle,
    service: State<'_, Service>,
    mut config: Config,
) -> Result<(), String> {
    if let Some((path, web)) = crate::settings::google_defaults(&app)? {
        config.apply_google_defaults(path, web);
    }
    let cancel = service.lock().unwrap().begin()?;
    tauri::async_runtime::spawn(async move {
        let owner = app.clone();
        let result = tauri::async_runtime::spawn_blocking(move || host(&owner, config, cancel))
            .await
            .unwrap_or_else(|_| Err("Bridge stopped unexpectedly".into()));
        app.state::<Service>().lock().unwrap().finish(result);
        let _ = app.emit("bridge-changed", ());
    });
    Ok(())
}

#[tauri::command]
pub fn stop_bridge(service: State<'_, Service>, confirmed: bool) -> bool {
    service.lock().unwrap().stop(confirmed)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn updating_and_remote_play_cannot_start_together() {
        let mut service = Controller::default();
        service.begin_update().unwrap();
        assert!(service.is_updating());
        assert!(service.begin_update().is_err());
        assert!(service.begin().is_err());
        assert!(!service.can_edit_config());
        service.end_update();
        let _cancel = service.begin().unwrap();
        assert!(service.begin_update().is_err());
        service.stop(false);
        assert!(service.begin_update().is_err());
        service.finish(Ok(()));
        service.begin_update().unwrap();
    }

    #[test]
    fn cancel_during_login_prevents_a_late_pin_or_duplicate_start() {
        let mut service = Controller::default();
        let mut cancel = service.begin().unwrap();
        assert!(!service.can_edit_config());
        assert!(service.begin().is_err());
        assert!(service.stop(false));
        assert!(cancel.try_recv().is_ok());
        assert!(service.pairing.is_none());
        assert!(matches!(service.status, Status::Stopping));
        service.progress(Startup::Connecting);
        assert!(matches!(service.status, Status::Stopping));
        assert!(service.begin().is_err());
        service.finish(Ok(()));
        assert!(matches!(service.status, Status::Stopped));
        assert!(service.can_edit_config());
    }

    #[test]
    fn startup_failure_is_visible_and_retry_clears_the_error() {
        let mut service = Controller::default();
        let _first = service.begin().unwrap();
        service.finish(Err("unavailable".into()));
        assert!(matches!(service.status, Status::Error(_)));
        assert!(service.can_edit_config());
        let _second = service.begin().unwrap();
        assert!(matches!(
            service.status,
            Status::Starting(Startup::SigningIn)
        ));
        assert!(service.stop(false));
        assert!(matches!(service.status, Status::Stopping));
    }

    #[test]
    fn pairing_qr_has_square_modules() {
        let pixels = qr_pixels(&"A".repeat(40)).unwrap();
        assert_eq!(pixels.len(), pixels.len().isqrt().pow(2));
        assert!(pixels[0] && pixels.iter().any(|p| !p));
    }

    #[test]
    fn startup_progress_is_reported_only_while_starting() {
        let mut service = Controller::default();
        service.progress(Startup::Connecting);
        assert!(matches!(service.status, Status::Stopped));
        let _cancel = service.begin().unwrap();
        service.progress(Startup::Checking {
            completed: 1,
            total: 2,
            title: "Game".into(),
        });
        let status = serde_json::to_value(&service.status).unwrap();
        assert_eq!(status["phase"], "starting");
        assert_eq!(status["detail"]["step"], "checking");
        assert_eq!(status["detail"]["completed"], 1);
        assert_eq!(status["detail"]["total"], 2);
        assert_eq!(status["detail"]["title"], "Game");
        service.finish(Err("scan failed".into()));
        service.progress(Startup::Connecting);
        assert!(matches!(service.status, Status::Error(_)));
    }
}
