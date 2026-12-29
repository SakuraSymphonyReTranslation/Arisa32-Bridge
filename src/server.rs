use crate::{
    catalog::{Catalog, CheckProgress, MAX_BLOCKS},
    discovery::Manual,
    google::{Owner, random},
    lease::Lease,
};
use axum::{
    Json, Router,
    body::Bytes,
    extract::{ConnectInfo, DefaultBodyLimit, Path, State},
    http::{HeaderMap, StatusCode, header},
    middleware::{self, Next},
    response::{IntoResponse, Response},
    routing::{get, post},
};
use serde_json::{Value, json};
use std::{
    net::{IpAddr, Ipv4Addr, SocketAddr},
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};
use subtle::ConstantTimeEq;
use tokio::sync::Semaphore;

#[cfg(test)]
#[path = "pairing_tests.rs"]
mod tests;

type Error = StatusCode;
type App = Arc<Bridge>;
const UNAUTHORIZED: Error = StatusCode::UNAUTHORIZED;

const HEARTBEAT_TIMEOUT: Duration = Duration::from_secs(30);
const INVITE_TTL: Duration = Duration::from_secs(300);
const LOGIN_TTL: Duration = Duration::from_secs(240);

struct Invite {
    key: [u8; 5],
    manual: Arc<Manual>,
    issued: Instant,
    failures: u8,
}

impl Invite {
    fn new() -> Self {
        let mut key = [0; 5];
        getrandom::fill(&mut key).expect("OS randomness required");
        Self {
            key,
            manual: Arc::new(Manual::new()),
            issued: Instant::now(),
            failures: 0,
        }
    }
}

struct Pending {
    phone: IpAddr,
    nonce: String,
    issued: Instant,
}

#[derive(Clone, serde::Serialize)]
#[serde(tag = "state", rename_all = "lowercase")]
pub enum Connection {
    Waiting {
        code: String,
        manual: String,
        seconds: u64,
    },
    Authorizing,
    Connected {
        game: Option<usize>,
        title: Option<String>,
        in_use: Option<crate::Game>,
        preparing: bool,
    },
    Ended,
}

#[derive(Clone)]
pub struct Pairing {
    pub(crate) manual_available: bool,
    network: crate::Network,
    allowed: Option<Ipv4Addr>,
    pin: [u8; 16],
    login: Arc<Mutex<Login>>,
    editing: Arc<Mutex<()>>,
}

impl Pairing {
    pub(crate) fn new(network: crate::Network, allowed: Option<Ipv4Addr>, pin: [u8; 16]) -> Self {
        let login = Login {
            invite: Some(Invite::new()),
            ..Login::default()
        };
        Self {
            manual_available: true,
            network,
            allowed,
            pin,
            login: Arc::new(Mutex::new(login)),
            editing: Arc::new(Mutex::new(())),
        }
    }
    pub fn update_games(
        &self,
        config: &crate::Config,
        save: impl FnOnce() -> std::io::Result<()>,
    ) -> anyhow::Result<()> {
        let _edit = self
            .editing
            .try_lock()
            .map_err(|_| anyhow::anyhow!("library busy"))?;
        let (changed, previous, active) = {
            let mut login = self.login.lock().unwrap();
            login.expire();
            let changed = !config
                .games
                .iter()
                .eq(login.games.iter().map(|g| &g.registration));
            let active = login.protected_catalog().cloned();
            login.ensure_game_kept(&config.games)?;
            (changed, login.games.clone(), active)
        };
        // Apply also rescans installed packs. Never reopen a game that is on loan.
        let games = crate::reindex(config.games.clone(), &previous, active.as_ref())?;
        let mut login = self.login.lock().unwrap();
        login.apply_games(games, &previous, changed, save)
    }
    pub(crate) fn accepts(&self, ip: IpAddr) -> bool {
        let IpAddr::V4(phone) = ip else { return false };
        self.allowed.is_none_or(|addr| addr == phone)
            && crate::same_lan(self.network.pc, phone, self.network.mask)
    }
    pub fn renew(&self) -> bool {
        let mut login = self.login.lock().unwrap();
        login.expire();
        if login.session.is_some() {
            return false;
        }
        login.pending = None;
        login.invite = Some(Invite::new());
        true
    }
    pub fn status(&self) -> Connection {
        let mut login = self.login.lock().unwrap();
        login.expire();
        if let Some(session) = &login.session {
            let game = session
                .borrowed
                .as_ref()
                .map(|b| (b.game, &b.catalog))
                .or_else(|| {
                    session
                        .preparing
                        .as_ref()
                        .map(|(id, catalog)| (*id, catalog))
                });
            return Connection::Connected {
                game: game.map(|(id, _)| id),
                title: game.map(|(_, catalog)| catalog.name.clone()),
                in_use: game.map(|(_, catalog)| catalog.registration.clone()),
                preparing: session.preparing.is_some(),
            };
        }
        if login.pending.is_some() {
            return Connection::Authorizing;
        }
        let Some(invite) = &login.invite else {
            return Connection::Ended;
        };
        Connection::Waiting {
            code: self.qr(invite),
            manual: if self.manual_available {
                invite.manual.digits.clone()
            } else {
                String::new()
            },
            seconds: INVITE_TTL
                .as_secs()
                .saturating_sub(invite.issued.elapsed().as_secs()),
        }
    }
    pub(crate) fn manual(&self) -> Option<(Arc<Manual>, String)> {
        let mut login = self.login.lock().unwrap();
        login.expire();
        let invite = login.invite.as_ref()?;
        Some((invite.manual.clone(), self.qr(invite)))
    }
    fn qr(&self, invite: &Invite) -> String {
        let mut bytes = [0u8; 25];
        bytes[..4].copy_from_slice(&self.network.pc.octets());
        bytes[4..20].copy_from_slice(&self.pin);
        bytes[20..].copy_from_slice(&invite.key);
        data_encoding::BASE32_NOPAD.encode(&bytes)
    }
}
struct Borrowed {
    game: usize,
    catalog: Arc<Catalog>,
    locks: Arc<Lease>,
}
struct Session {
    phone: IpAddr,
    borrowed: Option<Borrowed>,
    preparing: Option<(usize, Arc<Catalog>)>,
    progress: Option<CheckProgress>,
    generation: u64,
    initial_revision: u64,
    token: String,
    last: Instant,
    started: Instant,
}
impl Session {
    fn alive(&self) -> bool {
        self.last.elapsed() < HEARTBEAT_TIMEOUT
            && self.started.elapsed() < Duration::from_secs(8 * 3600)
    }
}
#[derive(Default)]
struct Login {
    games: Vec<Arc<Catalog>>,
    revision: u64,
    invite: Option<Invite>,
    pending: Option<Pending>,
    session: Option<Session>,
}
impl Login {
    fn protected_catalog(&self) -> Option<&Arc<Catalog>> {
        let session = self.session.as_ref()?;
        session
            .borrowed
            .as_ref()
            .map(|borrowed| &borrowed.catalog)
            .or_else(|| session.preparing.as_ref().map(|(_, catalog)| catalog))
    }

    fn ensure_game_kept(&self, games: &[crate::Game]) -> anyhow::Result<()> {
        anyhow::ensure!(
            self.protected_catalog()
                .is_none_or(|active| games.contains(&active.registration)),
            "game in use"
        );
        Ok(())
    }

    fn apply_games(
        &mut self,
        mut games: Vec<Arc<Catalog>>,
        previous: &[Arc<Catalog>],
        changed: bool,
        save: impl FnOnce() -> std::io::Result<()>,
    ) -> anyhow::Result<()> {
        self.expire();
        // A phone can start a game while the other installations are being scanned.
        if let Some(active) = self.protected_catalog() {
            let game = games
                .iter_mut()
                .find(|game| game.registration == active.registration)
                .ok_or_else(|| anyhow::anyhow!("game in use"))?;
            *game = active.clone();
        }
        let refresh = changed
            || games.iter().zip(previous).any(|(new, old)| {
                !Arc::ptr_eq(new, old) && (new.files != old.files || new.patches != old.patches)
            });
        if changed {
            save()?;
        }
        self.games = games;
        if refresh {
            self.revision += 1;
        }
        Ok(())
    }

    fn library(&self, owner: &str) -> Value {
        let games: Vec<_> = self
            .games
            .iter()
            .map(|g| {
                json!({
                    "profile":g.profile,"name":g.name,"id":g.save_id(owner),"patches":g.patches
                })
            })
            .collect();
        json!({"games": games, "revision": self.revision})
    }
    fn expire(&mut self) {
        if self
            .invite
            .as_ref()
            .is_some_and(|i| i.issued.elapsed() >= INVITE_TTL)
        {
            self.invite = None;
        }
        if self
            .pending
            .as_ref()
            .is_some_and(|p| p.issued.elapsed() >= LOGIN_TTL)
        {
            self.pending = None;
        }
        if self.session.as_ref().is_some_and(|s| !s.alive()) {
            self.session = None;
        }
    }
    fn challenge(&mut self, phone: IpAddr, key: &[u8]) -> Result<String, Error> {
        self.expire();
        if self.session.is_some() || self.pending.is_some() {
            return Err(StatusCode::CONFLICT);
        }
        let invite = self.invite.as_mut().ok_or(StatusCode::GONE)?;
        if !bool::from(invite.key.as_slice().ct_eq(key)) {
            invite.failures += 1;
            if invite.failures >= 8 {
                self.invite = None;
            }
            return Err(UNAUTHORIZED);
        }
        self.invite = None;
        let nonce = random();
        self.pending = Some(Pending {
            phone,
            nonce: nonce.clone(),
            issued: Instant::now(),
        });
        Ok(nonce)
    }
    fn consume(&mut self, phone: IpAddr) -> Result<String, Error> {
        self.expire();
        if self.pending.as_ref().is_none_or(|p| p.phone != phone) {
            return Err(UNAUTHORIZED);
        }
        Ok(self.pending.take().unwrap().nonce)
    }
    fn require(&mut self, headers: &HeaderMap) -> Result<&mut Session, Error> {
        self.expire();
        let token = headers
            .get(header::AUTHORIZATION)
            .and_then(|h| h.to_str().ok())
            .and_then(|h| h.strip_prefix("Bearer "))
            .ok_or(UNAUTHORIZED)?;
        let session = self.session.as_mut().ok_or(UNAUTHORIZED)?;
        if !bool::from(session.token.as_bytes().ct_eq(token.as_bytes())) {
            return Err(UNAUTHORIZED);
        }
        Ok(session)
    }
    fn locked(&mut self, headers: &HeaderMap, game: usize) -> Result<&Borrowed, Error> {
        self.require(headers)?
            .borrowed
            .as_ref()
            .filter(|b| b.game == game)
            .ok_or(StatusCode::CONFLICT)
    }
}
struct Bridge {
    pairing: Pairing,
    owner: Owner,
    login: Arc<Mutex<Login>>,
    readers: Arc<Semaphore>,
    acquiring: Arc<Semaphore>,
}

async fn peer(
    State(app): State<App>,
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    req: axum::extract::Request,
    next: Next,
) -> Result<Response, Error> {
    if !app.pairing.accepts(addr.ip())
        || req.headers().contains_key("forwarded")
        || req.headers().contains_key("x-forwarded-for")
        || req.headers().contains_key("origin")
    {
        return Err(StatusCode::FORBIDDEN);
    }
    {
        let mut login = app.login.lock().unwrap();
        login.expire();
        if login.session.as_ref().is_some_and(|s| s.phone != addr.ip())
            || login.pending.as_ref().is_some_and(|p| p.phone != addr.ip())
        {
            return Err(StatusCode::FORBIDDEN);
        }
    }
    let mut response = next.run(req).await;
    response.headers_mut().insert(
        header::CACHE_CONTROL,
        header::HeaderValue::from_static("no-store"),
    );
    Ok(response)
}
async fn challenge(
    State(app): State<App>,
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    key: String,
) -> Result<Json<Value>, Error> {
    let key = data_encoding::BASE32_NOPAD
        .decode(key.as_bytes())
        .map_err(|_| UNAUTHORIZED)?;
    let nonce = app.login.lock().unwrap().challenge(addr.ip(), &key)?;
    Ok(Json(
        json!({"nonce":nonce,"client":app.owner.audience,"proof":crate::google::CLOUD_PROOF,"library":true}),
    ))
}
async fn pair(
    State(app): State<App>,
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    proof: String,
) -> Result<Json<Value>, Error> {
    let mut login = app.login.lock().unwrap();
    let nonce = login.consume(addr.ip())?;
    if !app.owner.matches(&proof, &nonce) {
        return Err(UNAUTHORIZED);
    }
    let token = random();
    login.session = Some(Session {
        phone: addr.ip(),
        borrowed: None,
        preparing: None,
        progress: None,
        generation: 0,
        initial_revision: login.revision,
        token: token.clone(),
        last: Instant::now(),
        started: Instant::now(),
    });
    let mut reply = login.library(&app.owner.subject);
    reply["token"] = json!(token);
    reply["blockWindow"] = json!(MAX_BLOCKS);
    reply["fileProgress"] = json!(true);
    Ok(Json(reply))
}

async fn games(State(app): State<App>, headers: HeaderMap) -> Result<Json<Value>, Error> {
    let mut login = app.login.lock().unwrap();
    login.require(&headers)?;
    Ok(Json(login.library(&app.owner.subject)))
}

fn progress_reply(progress: Option<CheckProgress>) -> Response {
    // Older clients cap the heartbeat body at 16 bytes.
    let mut response = "ok".into_response();
    if let Some(p) = progress {
        let value = if p.counting {
            format!("scan {} {}", p.files, p.folders)
        } else {
            format!(
                "check {} {} {} {}",
                p.checked_files, p.files, p.checked_folders, p.folders
            )
        };
        response
            .headers_mut()
            .insert("x-arisa32-progress", value.parse().unwrap());
    }
    response
}

struct Preparation {
    login: Arc<Mutex<Login>>,
    headers: HeaderMap,
    generation: u64,
}

impl Drop for Preparation {
    fn drop(&mut self) {
        let mut login = self.login.lock().unwrap();
        if let Ok(session) = login.require(&self.headers) {
            if session.generation == self.generation {
                session.preparing = None;
                session.progress = None;
            }
        }
    }
}

async fn borrow(
    State(app): State<App>,
    headers: HeaderMap,
    Path(game): Path<usize>,
) -> Result<Response, Error> {
    let permit = app
        .acquiring
        .clone()
        .try_acquire_owned()
        .map_err(|_| StatusCode::CONFLICT)?;
    let (generation, catalog) = {
        let mut login = app.login.lock().unwrap();
        let revision = login.revision;
        let session = login.require(&headers)?;
        let selected = match headers.get("x-arisa32-revision") {
            Some(value) => value
                .to_str()
                .ok()
                .and_then(|s| s.parse().ok())
                .ok_or(StatusCode::BAD_REQUEST)?,
            None => session.initial_revision,
        };
        if selected != revision {
            return Err(StatusCode::PRECONDITION_FAILED);
        }
        if session.borrowed.is_some() || session.preparing.is_some() {
            return Err(StatusCode::CONFLICT);
        }
        session.progress = None;
        session.generation += 1;
        let generation = session.generation;
        let catalog = login
            .games
            .get(game)
            .cloned()
            .ok_or(StatusCode::NOT_FOUND)?;
        login.session.as_mut().unwrap().preparing = Some((game, catalog.clone()));
        (generation, catalog)
    };
    let preparation = Preparation {
        login: app.login.clone(),
        headers: headers.clone(),
        generation,
    };
    let ctx = app.clone();
    let selected = catalog.clone();
    let (cancel, keep_alive) = tokio::sync::oneshot::channel::<()>();
    let request = headers.clone();
    let (locks, _preparation) = tokio::task::spawn_blocking(move || {
        let _permit = permit;
        let locks = Lease::acquire_while(&selected, |progress| {
            if cancel.is_closed() {
                return false;
            }
            let mut login = ctx.login.lock().unwrap();
            let Ok(session) = login.require(&request) else {
                return false;
            };
            if session.generation != generation {
                return false;
            }
            session.progress = Some(progress);
            true
        });
        (locks, preparation)
    })
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    drop(keep_alive);
    let mut login = app.login.lock().unwrap();
    let listed = login.games.iter().any(|item| Arc::ptr_eq(item, &catalog));
    let session = login.require(&headers)?;
    if session.generation != generation || session.borrowed.is_some() {
        return Err(StatusCode::CONFLICT);
    }
    let progress = session.progress.take();
    if !listed {
        return Err(StatusCode::PRECONDITION_FAILED);
    }
    let locks = locks.map_err(|err| {
        eprintln!("Cannot borrow {}: {err:#}", catalog.name);
        StatusCode::LOCKED
    })?;
    println!("Borrowed {} ({} handles)", catalog.name, locks.count());
    session.borrowed = Some(Borrowed {
        game,
        catalog,
        locks: Arc::new(locks),
    });
    session.preparing = None;
    Ok(progress_reply(progress))
}
async fn heartbeat(State(app): State<App>, headers: HeaderMap) -> Result<Response, Error> {
    let mut login = app.login.lock().unwrap();
    // File reads and long-running lock acquisition are not proof the phone is still connected.
    let session = login.require(&headers)?;
    session.last = Instant::now();
    let mut response = progress_reply(session.progress);
    response
        .headers_mut()
        .insert("x-arisa32-revision", login.revision.into());
    Ok(response)
}
async fn return_game(State(app): State<App>, headers: HeaderMap) -> Result<&'static str, Error> {
    let held = {
        let mut login = app.login.lock().unwrap();
        let session = login.require(&headers)?;
        // A cancelled preparation must not install its lease after the phone returns to the library.
        session.generation += 1;
        session.progress = None;
        session.preparing = None;
        session.borrowed.take()
    };
    if let Some(game) = held {
        tokio::task::spawn_blocking(move || drop(game))
            .await
            .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    }
    Ok("ok")
}
async fn logout(State(app): State<App>, headers: HeaderMap) -> Result<&'static str, Error> {
    let mut login = app.login.lock().unwrap();
    login.require(&headers)?;
    login.session = None;
    Ok("ok")
}
async fn manifest(
    State(app): State<App>,
    headers: HeaderMap,
    Path(game): Path<usize>,
) -> Result<Bytes, Error> {
    Ok(app
        .login
        .lock()
        .unwrap()
        .locked(&headers, game)?
        .catalog
        .manifest
        .clone())
}
async fn block(
    State(app): State<App>,
    headers: HeaderMap,
    Path((game, id, number)): Path<(usize, usize, u64)>,
) -> Result<Bytes, Error> {
    let lease = app
        .login
        .lock()
        .unwrap()
        .locked(&headers, game)?
        .locks
        .clone();
    let original = Arc::downgrade(&lease);
    let count = match headers.get("x-arisa32-blocks") {
        None => 1,
        Some(value) => value
            .to_str()
            .ok()
            .and_then(|v| v.parse::<usize>().ok())
            .filter(|n| (1..=MAX_BLOCKS).contains(n))
            .ok_or(StatusCode::BAD_REQUEST)?,
    };
    let permit = app
        .readers
        .clone()
        .try_acquire_owned()
        .map_err(|_| StatusCode::TOO_MANY_REQUESTS)?;
    let bytes = tokio::task::spawn_blocking(move || {
        let _permit = permit;
        let mut bytes = lease.read(id, number).ok()?;
        if count > 1 {
            bytes.reserve_exact((count - 1) * crate::catalog::BLOCK);
        }
        for i in 1..count {
            let next = number.checked_add(i as u64)?;
            bytes.extend(lease.read(id, next).ok()?);
        }
        Some(bytes)
    })
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    let current = app
        .login
        .lock()
        .unwrap()
        .locked(&headers, game)?
        .locks
        .clone();
    if !original.ptr_eq(&Arc::downgrade(&current)) {
        return Err(StatusCode::CONFLICT);
    }
    bytes.map(Bytes::from).ok_or(StatusCode::NOT_FOUND)
}
pub fn router(pairing: Pairing, owner: Owner, initial: Vec<Arc<Catalog>>) -> Router {
    {
        let mut login = pairing.login.lock().unwrap();
        login.games = initial;
        login.revision = 1;
    }
    let app = Arc::new(Bridge {
        login: pairing.login.clone(),
        pairing,
        owner,
        readers: Arc::new(Semaphore::new(3)),
        acquiring: Arc::new(Semaphore::new(1)),
    });
    let weak = Arc::downgrade(&app);
    tokio::spawn(async move {
        loop {
            tokio::time::sleep(Duration::from_secs(1)).await;
            let Some(app) = weak.upgrade() else { break };
            app.login.lock().unwrap().expire();
        }
    });
    Router::new()
        .route("/v1/challenge", post(challenge))
        .route("/v1/pair", post(pair))
        .route("/v1/games", get(games))
        .route("/v1/borrow/{game}", post(borrow))
        .route("/v1/heartbeat", post(heartbeat))
        .route("/v1/return", post(return_game))
        .route("/v1/release", post(logout))
        .route("/v1/logout", post(logout))
        .route("/v1/index/{game}", get(manifest))
        .route("/v1/block/{game}/{id}/{number}", get(block))
        .layer(DefaultBodyLimit::max(8192))
        .layer(middleware::from_fn_with_state(app.clone(), peer))
        .with_state(app)
}
