mod catalog;
mod discovery;
mod google;
#[cfg(windows)]
mod lease;
#[cfg(unix)]
#[path = "lease_unix.rs"]
mod lease;
mod server;
#[cfg(test)]
mod tests;

use anyhow::{Context, Result, ensure};
use axum_server::tls_rustls::RustlsConfig;
use catalog::Catalog;
pub use catalog::Game;
pub use google::WEB_CLIENT;
use serde::Deserialize;
pub use server::{Connection, Pairing};
use sha2::{Digest, Sha256};
use std::{
    net::{Ipv4Addr, SocketAddr},
    path::PathBuf,
    sync::Arc,
};

// Stable IDs used by GameProfileRegistry on Android. Multiple installs may use one profile.
pub const PROFILES: &[(&str, &str)] = &[
    ("dcpc", "D.C. Plus Communication"),
    ("dcws", "D.C. White Season"),
    ("dcsv", "D.C. Summer Vacation"),
    ("dcas", "D.C. After Seasons"),
    ("dconsen", "D.C. Onsen Hen"),
    ("dc2pc", "D.C. II Plus Communication"),
    ("dc2sc", "D.C. II Spring Celebration"),
    ("dc2ty", "D.C. II To You"),
    ("dc2fl", "D.C. II Fall in Love"),
    ("dc2dm", "D.C. II Dearest Marriage"),
    ("dc2fy", "D.C. II Featuring Yun2!"),
    ("dc3pp", "D.C. III Platinum Partner"),
    ("dc3wy", "D.C. III With You"),
    ("dc3dd", "D.C. III Dream Days"),
    ("dc4", "D.C. 4"),
    ("dc4ph", "D.C. 4 Plus Harmony"),
    ("dal_segno", "Dal Segno"),
    ("dalsegno_steam_adult", "Dal Segno (Steam 18+)"),
    ("dalsegno_all_age", "Dal Segno (All Ages)"),
    ("dsif", "Dal Segno in Future"),
    ("cdcd", "C.D. Christmas Days ~Circus Disc Christmas Days~"),
    ("cdcd2", "Circus Disk Christmas Days 2"),
    ("tpsakura", "T.P. Sakura ~Time Paladin Sakura~"),
];

#[derive(Deserialize, serde::Serialize)]
#[serde(deny_unknown_fields)]
pub struct Config {
    pc: Option<Ipv4Addr>,
    phone: Option<Ipv4Addr>,
    #[serde(default)]
    desktop_json: PathBuf,
    #[serde(default)]
    web_client: String,
    pub games: Vec<Game>,
}

fn same_lan(pc: Ipv4Addr, phone: Ipv4Addr, mask: Ipv4Addr) -> bool {
    let mask = u32::from(mask);
    let host = u32::from(phone) & !mask;
    pc.is_private()
        && phone.is_private()
        && pc != phone
        && mask.leading_ones() >= 8
        && mask.count_ones() == mask.leading_ones()
        && u32::from(pc) & mask == u32::from(phone) & mask
        && host != 0
        && host != !mask
}

#[derive(Clone, serde::Serialize)]
pub struct Network {
    pub name: String,
    pub pc: Ipv4Addr,
    mask: Ipv4Addr,
}

pub fn networks() -> Result<Vec<Network>> {
    let mut result = Vec::new();
    for i in if_addrs::get_if_addrs()? {
        if i.is_p2p
            || !matches!(
                i.oper_status,
                if_addrs::IfOperStatus::Up | if_addrs::IfOperStatus::Unknown
            )
        {
            continue;
        }
        let if_addrs::IfAddr::V4(v) = i.addr else {
            continue;
        };
        let name = i.name.to_ascii_lowercase();
        let prefix = u32::from(v.netmask).leading_ones();
        if !v.ip.is_private()
            || !(8..=30).contains(&prefix)
            || prefix != u32::from(v.netmask).count_ones()
            || [
                "tailscale",
                "zerotier",
                "wireguard",
                "vpn",
                "tun",
                "tap",
                "wg0",
                "virtual",
                "vmware",
                "vbox",
                "vethernet",
                "docker",
                "veth",
                "br-",
                "bridge",
            ]
            .iter()
            .any(|n| name.contains(n))
        {
            continue;
        }
        result.push(Network {
            name: i.name,
            pc: v.ip,
            mask: v.netmask,
        });
    }
    Ok(result)
}

async fn tls(ip: Ipv4Addr) -> Result<(RustlsConfig, [u8; 16])> {
    let pair = rcgen::generate_simple_self_signed(vec![ip.to_string()])?;
    let der = pair.cert.der().to_vec();
    let pin = Sha256::digest(&der)[..16].try_into()?;
    let config = RustlsConfig::from_der(vec![der], pair.signing_key.serialize_der()).await?;
    Ok((config, pin))
}

pub fn load(path: &std::path::Path) -> Result<Config> {
    let bytes = std::fs::read(path).context("read bridge.json")?;
    let mut config: Config = serde_json::from_slice(&bytes).context("invalid bridge.json")?;
    if !config.desktop_json.as_os_str().is_empty() && config.desktop_json.is_relative() {
        config.desktop_json = path
            .parent()
            .context("missing config directory")?
            .join(config.desktop_json);
    }
    Ok(config)
}

fn index(entries: Vec<Game>) -> Result<Vec<Arc<Catalog>>> {
    ensure!(!entries.is_empty(), "choose 1-32 games");
    reindex(entries, &[], None)
}

fn reindex(
    entries: Vec<Game>,
    previous: &[Arc<Catalog>],
    active: Option<&Arc<Catalog>>,
) -> Result<Vec<Arc<Catalog>>> {
    reindex_with_progress(entries, previous, active, |_, _| {})
}

fn reindex_with_progress(
    entries: Vec<Game>,
    previous: &[Arc<Catalog>],
    active: Option<&Arc<Catalog>>,
    checking: impl Fn(usize, &Game),
) -> Result<Vec<Arc<Catalog>>> {
    ensure!(entries.len() <= 32, "choose up to 32 games");
    let mut games = Vec::new();
    let mut ids = std::collections::HashSet::new();
    for (i, g) in entries.into_iter().enumerate() {
        checking(i, &g);
        let item = match active.filter(|item| item.registration == g) {
            Some(held) => held.clone(),
            None => {
                let old = previous.iter().find(|item| item.registration == g);
                let scan = match old {
                    Some(existing) => Catalog::scan(g, Some(existing)),
                    None => Catalog::open(g),
                };
                Arc::new(scan.with_context(|| format!("game {}", i + 1))?)
            }
        };
        ensure!(ids.insert(item.save_id("")), "duplicate game and profile");
        games.push(item);
    }
    Ok(games)
}

pub fn check(games: Vec<Game>) -> Result<Vec<String>> {
    Ok(index(games)?
        .iter()
        .map(|game| {
            format!(
                "{} ({})  {} assets",
                game.name,
                game.profile,
                game.files.len()
            )
        })
        .collect())
}

impl Config {
    pub fn validate_google(&self) -> Result<()> {
        google::check_google(&self.desktop_json, &self.web_client)
    }

    pub fn apply_google_defaults(&mut self, path: PathBuf, web: String) {
        if self.desktop_json.as_os_str().is_empty() {
            self.desktop_json = path;
        }
        if self.web_client.is_empty() {
            self.web_client = web;
        }
    }

    pub fn check(self) -> Result<Vec<String>> {
        check(self.games)
    }
}

#[derive(Clone, Debug, PartialEq, serde::Serialize)]
#[serde(tag = "step", rename_all = "snake_case")]
pub enum Startup {
    SigningIn,
    Checking {
        completed: usize,
        total: usize,
        title: String,
    },
    Connecting,
}

async fn prepare<T>(
    entries: Vec<Game>,
    sign_in: impl std::future::Future<Output = Result<T>>,
    progress: impl Fn(Startup) + Send + 'static,
) -> Result<(T, Vec<Arc<Catalog>>)> {
    ensure!(
        !entries.is_empty() && entries.len() <= 32,
        "choose 1-32 games"
    );
    progress(Startup::SigningIn);
    let owner = sign_in.await?;
    let games = tokio::task::spawn_blocking(move || {
        let total = entries.len();
        let games = reindex_with_progress(entries, &[], None, |completed, game| {
            progress(Startup::Checking {
                completed,
                total,
                title: game.name.clone(),
            });
        })?;
        progress(Startup::Connecting);
        Ok::<_, anyhow::Error>(games)
    })
    .await??;
    Ok((owner, games))
}

pub async fn serve(
    mut c: Config,
    progress: impl Fn(Startup) + Send + 'static,
    ready: impl FnOnce(Pairing),
) -> Result<()> {
    c.apply_google_defaults(PathBuf::new(), WEB_CLIENT.to_owned());
    ensure!(c.web_client == WEB_CLIENT, "invalid Web OAuth ID");
    let network = networks()?
        .into_iter()
        .find(|n| {
            c.pc.is_none_or(|ip| ip == n.pc) && c.phone.is_none_or(|ip| same_lan(n.pc, ip, n.mask))
        })
        .context("no local network")?;
    let (owner, games) = prepare(
        c.games,
        google::Owner::sign_in(&c.desktop_json, c.web_client),
        progress,
    )
    .await?;
    let (config, pin) = tls(network.pc).await?;
    let addr = SocketAddr::from((network.pc, 32432));
    let listener = std::net::TcpListener::bind(addr).context("cannot listen on local network")?;
    listener.set_nonblocking(true)?;
    let udp = tokio::net::UdpSocket::bind((Ipv4Addr::UNSPECIFIED, 32432))
        .await
        .ok();
    let mut pairing = Pairing::new(network, c.phone, pin);
    pairing.manual_available = udp.is_some();
    let mut background = tokio::task::JoinSet::new();
    if let Some(socket) = udp {
        background.spawn(discovery::listen(pairing.clone(), socket));
    }
    let service = server::router(pairing.clone(), owner, games)
        .into_make_service_with_connect_info::<SocketAddr>();
    let server = axum_server::from_tcp_rustls(listener, config)?;
    ready(pairing);
    server.serve(service).await?;
    Ok(())
}
