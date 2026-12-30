use anyhow::{Context, Result, ensure};
use axum::{
    Router,
    extract::{Query, State},
    response::{Html, IntoResponse},
    routing::get,
};
use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use jsonwebtoken::{Algorithm, DecodingKey, Validation, decode, decode_header, jwk::JwkSet};
use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::{
    net::Ipv4Addr,
    path::Path,
    sync::Arc,
    time::{Duration, SystemTime, UNIX_EPOCH},
};
use tokio::{
    net::TcpListener,
    sync::{Mutex, oneshot},
    time::timeout,
};

#[derive(Deserialize)]
struct Credentials {
    installed: Desktop,
}
#[derive(Deserialize)]
struct Desktop {
    client_id: String,
    client_secret: String,
}
const DESKTOP_ID: &str = "330590725602-vlmt462qq62bo365ns289dvtvjhsp9t3.apps.googleusercontent.com";
pub(crate) const ANDROID_ID: &str =
    "330590725602-62dnq9i6espjp5uft96mucgatq9hvno4.apps.googleusercontent.com";
pub(crate) const CLOUD_PROOF: &str = "ARISA32:CLOUD:1";

pub const WEB_CLIENT: &str =
    "330590725602-qos8hna04tam3d80fihas0brmc896sp5.apps.googleusercontent.com";

fn desktop_credentials(path: &Path) -> Result<Desktop> {
    desktop_credentials_with_secret(path, option_env!("ARISA32_GOOGLE_DESKTOP_CLIENT_SECRET"))
}

fn desktop_credentials_with_secret(path: &Path, packaged_secret: Option<&str>) -> Result<Desktop> {
    if path.as_os_str().is_empty() {
        let secret = packaged_secret.unwrap_or_default().trim();
        ensure!(
            !secret.is_empty(),
            "Google desktop login is not configured in this build"
        );
        return Ok(Desktop {
            client_id: DESKTOP_ID.to_owned(),
            client_secret: secret.to_owned(),
        });
    }
    ensure!(
        path.is_absolute()
            && path
                .extension()
                .is_some_and(|ext| ext.eq_ignore_ascii_case("json")),
        "invalid desktop OAuth JSON"
    );
    let bytes = std::fs::read(path).context("read desktop OAuth JSON")?;
    let desktop = serde_json::from_slice::<Credentials>(&bytes)
        .map_err(|_| anyhow::anyhow!("invalid desktop OAuth JSON"))?
        .installed;
    ensure!(
        desktop.client_id == DESKTOP_ID && !desktop.client_secret.trim().is_empty(),
        "invalid desktop OAuth JSON"
    );
    Ok(desktop)
}

impl Desktop {
    fn exchange_fields<'a>(
        &'a self,
        code: &'a str,
        verifier: &'a str,
        redirect: &'a str,
    ) -> Vec<(&'static str, &'a str)> {
        vec![
            ("client_id", self.client_id.as_str()),
            ("client_secret", self.client_secret.as_str()),
            ("code", code),
            ("code_verifier", verifier),
            ("redirect_uri", redirect),
            ("grant_type", "authorization_code"),
        ]
    }
}

pub fn check_google(path: &Path, audience: &str) -> Result<()> {
    if !audience.is_empty() {
        ensure!(audience == WEB_CLIENT, "invalid Web OAuth ID");
    }
    if !path.as_os_str().is_empty() {
        desktop_credentials(path)?;
    }
    Ok(())
}

#[derive(Deserialize)]
struct Response {
    id_token: String,
}
#[derive(Clone, Deserialize)]
struct Claims {
    sub: String,
    nonce: Option<String>,
    azp: Option<String>,
    email_verified: bool,
    iat: u64,
    exp: u64,
}

pub struct Owner {
    pub subject: String,
    pub audience: String,
    pub keys: JwkSet,
}

pub fn random() -> String {
    let mut bytes = [0u8; 32];
    getrandom::fill(&mut bytes).expect("OS randomness required");
    URL_SAFE_NO_PAD.encode(bytes)
}

fn verify(keys: &JwkSet, token: &str, audience: &str) -> Result<Claims> {
    let header = decode_header(token)?;
    ensure!(
        header.alg == Algorithm::RS256,
        "unexpected signing algorithm"
    );
    let jwk = keys
        .find(header.kid.as_deref().context("missing key id")?)
        .context("unknown key id")?;
    let mut check = Validation::new(Algorithm::RS256);
    check.set_issuer(&["accounts.google.com", "https://accounts.google.com"]);
    check.set_audience(&[audience]);
    check.set_required_spec_claims(&["sub", "aud", "exp", "iss"]);
    check.validate_nbf = true;
    check.leeway = 0;
    let c = decode::<Claims>(token, &DecodingKey::from_jwk(jwk)?, &check)?.claims;
    let now = SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs();
    ensure!(
        c.email_verified
            && !c.sub.is_empty()
            && c.iat <= now + 60
            && c.exp > now
            && c.exp > c.iat
            && c.exp - c.iat <= 3660,
        "invalid account proof"
    );
    Ok(c)
}

// Google may reuse an Android ID token. The pinned TLS challenge is a single-use key.
fn open_proof(proof: &str, challenge: &str) -> Result<String> {
    use ring::aead::{AES_256_GCM, Aad, LessSafeKey, Nonce, UnboundKey};
    let key = URL_SAFE_NO_PAD.decode(challenge)?;
    let cipher =
        UnboundKey::new(&AES_256_GCM, &key).map_err(|_| anyhow::anyhow!("invalid challenge"))?;
    let mut message = URL_SAFE_NO_PAD.decode(proof)?;
    ensure!(message.len() > 28, "incomplete proof");
    let (iv, data) = message.split_at_mut(12);
    let nonce = Nonce::assume_unique_for_key(iv.try_into()?);
    let token = LessSafeKey::new(cipher)
        .open_in_place(nonce, Aad::from(CLOUD_PROOF.as_bytes()), data)
        .map_err(|_| anyhow::anyhow!("invalid challenge response"))?;
    Ok(std::str::from_utf8(token)?.to_owned())
}

#[derive(Deserialize)]
struct Callback {
    state: Option<String>,
    code: Option<String>,
}

#[derive(Clone, Copy, Debug)]
enum Page {
    Success,
    Cancelled,
    Failed,
    Invalid,
}

impl IntoResponse for Page {
    fn into_response(self) -> axum::response::Response {
        let (kind, title, hint, english_title, english_hint) = match self {
            Self::Success => (
                "ok",
                "Berhasil masuk di PC",
                "Tutup tab ini dan kembali ke Arisa32 Bridge.",
                "Signed in on this PC",
                "Close this tab and return to Arisa32 Bridge.",
            ),
            Self::Cancelled => (
                "cancel",
                "Login dibatalkan",
                "Tutup tab ini. Untuk mencoba lagi, pilih Masuk dengan Google di Arisa32 Bridge.",
                "Sign-in cancelled",
                "Close this tab. To try again, choose Sign in with Google in Arisa32 Bridge.",
            ),
            Self::Failed => (
                "fail",
                "Login gagal",
                "Tutup tab ini dan lihat petunjuk di Arisa32 Bridge.",
                "Sign-in failed",
                "Close this tab and check Arisa32 Bridge for instructions.",
            ),
            Self::Invalid => (
                "fail",
                "Tautan tidak berlaku",
                "Tutup tab ini dan mulai login dari Arisa32 Bridge.",
                "Invalid link",
                "Close this tab and start sign-in from Arisa32 Bridge.",
            ),
        };
        let html = include_str!("login.html")
            .replace("{brand}", include_str!("../desktop-ui/src/wordmark.svg"))
            .replace("{kind}", kind)
            .replace("{title}", title)
            .replace("{hint}", hint)
            .replace("{english_title}", english_title)
            .replace("{english_hint}", english_hint);
        ([
            ("cache-control", "no-store"),
            ("referrer-policy", "no-referrer"),
            ("x-content-type-options", "nosniff"),
            ("x-frame-options", "DENY"),
            ("content-security-policy", "default-src 'none'; style-src 'unsafe-inline'; base-uri 'none'; frame-ancestors 'none'"),
        ], Html(html)).into_response()
    }
}

type ReturnCode = (Option<String>, oneshot::Sender<Page>);
struct Browser {
    state: String,
    sender: Mutex<Option<oneshot::Sender<ReturnCode>>>,
}

async fn callback(State(waiting): State<Arc<Browser>>, Query(q): Query<Callback>) -> Page {
    if q.state.as_deref() != Some(&waiting.state) {
        return Page::Invalid;
    }
    let Some(sender) = waiting.sender.lock().await.take() else {
        return Page::Invalid;
    };
    let (reply, result) = oneshot::channel();
    if sender.send((q.code, reply)).is_err() {
        return Page::Invalid;
    }
    result.await.unwrap_or(Page::Cancelled)
}

async fn browser_login(desktop: &Desktop, audience: String) -> Result<Owner> {
    let nonce = random();
    let verifier = random();
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).await?;
    let redirect = format!("http://{}/", listener.local_addr()?);
    let state = random();
    let mut url = url::Url::parse("https://accounts.google.com/o/oauth2/v2/auth")?;
    url.query_pairs_mut().extend_pairs([
        ("client_id", desktop.client_id.as_str()),
        ("response_type", "code"),
        ("redirect_uri", &redirect),
        ("scope", "openid email"),
        ("prompt", "select_account"),
        ("state", &state),
        ("nonce", &nonce),
        ("code_challenge_method", "S256"),
        (
            "code_challenge",
            &URL_SAFE_NO_PAD.encode(Sha256::digest(&verifier)),
        ),
    ]);
    let (sender, rx) = oneshot::channel();
    let app = Router::new()
        .route("/", get(callback))
        .with_state(Arc::new(Browser {
            state,
            sender: Mutex::new(Some(sender)),
        }));
    let (shutdown, closing) = oneshot::channel::<()>();
    let task = tokio::spawn(async move {
        axum::serve(listener, app)
            .with_graceful_shutdown(async {
                let _ = closing.await;
            })
            .await
    });
    webbrowser::open(url.as_str()).context("cannot open browser")?;
    let (code, reply) = timeout(Duration::from_secs(240), rx)
        .await
        .context("Google login timed out")??;
    let result = match code.as_deref() {
        Some(code) => Owner::exchange(desktop, audience, code, &verifier, &redirect, &nonce).await,
        None => Err(anyhow::anyhow!("Google login cancelled")),
    };
    let _ = reply.send(match (&result, code) {
        (Ok(_), _) => Page::Success,
        (Err(_), None) => Page::Cancelled,
        (Err(_), _) => Page::Failed,
    });
    let _ = shutdown.send(());
    let _ = timeout(Duration::from_secs(2), task).await;
    result
}

impl Owner {
    pub async fn sign_in(path: &Path, audience: String) -> Result<Self> {
        ensure!(audience == WEB_CLIENT, "invalid Web OAuth ID");
        let desktop = desktop_credentials(path)?;
        browser_login(&desktop, audience).await
    }
    async fn exchange(
        desktop: &Desktop,
        audience: String,
        code: &str,
        verifier: &str,
        redirect: &str,
        nonce: &str,
    ) -> Result<Self> {
        let client = reqwest::Client::builder()
            .https_only(true)
            .redirect(reqwest::redirect::Policy::none())
            .timeout(Duration::from_secs(20))
            .build()?;
        let response = client
            .post("https://oauth2.googleapis.com/token")
            .form(&desktop.exchange_fields(code, verifier, redirect))
            .send()
            .await?;
        if response.status().is_client_error() {
            let body = response
                .json::<serde_json::Value>()
                .await
                .unwrap_or_default();
            if body["error"] == "invalid_client"
                || body["error_description"]
                    .as_str()
                    .is_some_and(|s| s.contains("client_secret"))
            {
                anyhow::bail!("Google rejected desktop OAuth client");
            }
            anyhow::bail!("Google login verification failed");
        }
        let proof = response.error_for_status()?.json::<Response>().await?;
        let keys = client
            .get("https://www.googleapis.com/oauth2/v3/certs")
            .send()
            .await?
            .error_for_status()?
            .json::<JwkSet>()
            .await?;
        let desktop_proof = verify(&keys, &proof.id_token, &desktop.client_id)?;
        let now = SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs();
        ensure!(
            desktop_proof.nonce.as_deref() == Some(nonce)
                && now.saturating_sub(desktop_proof.iat) <= 300,
            "invalid desktop login"
        );
        Ok(Self {
            subject: desktop_proof.sub,
            audience,
            keys,
        })
    }
    pub fn matches(&self, proof: &str, challenge: &str) -> bool {
        open_proof(proof, challenge)
            .and_then(|token| verify(&self.keys, &token, &self.audience))
            .is_ok_and(|c| c.azp.as_deref() == Some(ANDROID_ID) && c.sub == self.subject)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn opens_android_cloud_fixture_only_for_its_challenge() {
        let challenge = "AAECAwQFBgcICQoLDA0ODxAREhMUFRYXGBkaGxwdHh8";
        let message = "AJOzwNANyRKv83tqY8Xf8QSVZ1vu39yRPbtmTpuZdgxfN_vlY-_WouD6adCOH1vK";
        assert_eq!(
            open_proof(message, challenge).unwrap(),
            "test.android.payload"
        );
        assert!(open_proof(message, &random()).is_err());
        assert!(open_proof(&message[..24], challenge).is_err());
    }

    #[tokio::test]
    async fn callback_waits_for_verification_and_hides_credentials() {
        use axum::body::{Body, to_bytes};
        use axum::http::Request;
        use tower::ServiceExt;
        let (tx, rx) = oneshot::channel();
        let app = Router::new()
            .route("/", get(callback))
            .with_state(Arc::new(Browser {
                state: "expected".into(),
                sender: Mutex::new(Some(tx)),
            }));
        let send = |url: &str| {
            app.clone()
                .oneshot(Request::get(url).body(Body::empty()).unwrap())
        };
        let wrong = send("/?state=other").await.unwrap();
        assert_eq!(wrong.headers()["cache-control"], "no-store");
        let body = to_bytes(wrong.into_body(), 4096).await.unwrap();
        assert!(std::str::from_utf8(&body).unwrap().contains("Invalid link"));
        let pending = tokio::spawn(send("/?state=expected&code=private-code"));
        let (code, reply) = rx.await.unwrap();
        assert_eq!(code.as_deref(), Some("private-code"));
        assert!(!pending.is_finished());
        reply.send(Page::Failed).unwrap();
        let response = pending.await.unwrap().unwrap();
        assert_eq!(
            response.headers()["content-type"],
            "text/html; charset=utf-8"
        );
        let body = to_bytes(response.into_body(), 4096).await.unwrap();
        let html = std::str::from_utf8(&body).unwrap();
        assert!(html.contains("Login gagal") && html.contains("Sign-in failed"));
        assert!(!html.contains("private-code") && !html.contains("expected"));
        assert!(!html.contains("<script") && !html.contains("Signed in"));
    }

    #[tokio::test]
    async fn login_result_reuses_the_offline_wordmark_without_scripts() {
        let response = Page::Success.into_response();
        let bytes = axum::body::to_bytes(response.into_body(), 8192)
            .await
            .unwrap();
        let html = std::str::from_utf8(&bytes).unwrap();
        assert!(html.contains(include_str!("../desktop-ui/src/wordmark.svg")));
        assert!(html.contains("prefers-color-scheme: dark"));
        assert!(html.contains("Berhasil masuk di PC") && html.contains("Signed in"));
        assert!(!html.contains("<script") && !html.contains("{brand}"));
        assert!(!html.contains("@import") && !html.contains("<link"));
    }

    #[tokio::test]
    #[ignore = "Opens the system browser for an interactive Google sign-in on this PC"]
    async fn desktop_login_only() {
        let path = std::env::var_os("ARISA32_DESKTOP_JSON").unwrap_or_default();
        match Owner::sign_in(Path::new(&path), WEB_CLIENT.to_owned()).await {
            Ok(owner) => assert!(!owner.subject.is_empty()),
            Err(error) => match error.to_string().as_str() {
                "Google rejected desktop OAuth client" => panic!("Desktop client rejected"),
                "Google login timed out" => panic!("Login timed out"),
                "Google login cancelled" => panic!("Login cancelled or code rejected"),
                "cannot open browser" => panic!("Could not open the browser"),
                "invalid desktop OAuth JSON" | "read desktop OAuth JSON" => {
                    panic!("Check the local desktop OAuth configuration")
                }
                _ => panic!("Google sign-in or identity verification failed"),
            },
        }
    }

    #[test]
    fn packaged_login_uses_desktop_configuration_and_pkce_without_local_files() {
        let desktop =
            desktop_credentials_with_secret(Path::new(""), Some("desktop-fixture")).unwrap();
        let fields = desktop.exchange_fields("code", "verifier", "redirect");
        assert!(fields.contains(&("client_id", DESKTOP_ID)));
        assert!(fields.contains(&("client_secret", "desktop-fixture")));
        assert!(fields.contains(&("code_verifier", "verifier")));
        assert!(fields.contains(&("redirect_uri", "redirect")));
        assert!(fields.contains(&("grant_type", "authorization_code")));
    }

    #[test]
    fn missing_packaged_configuration_stops_before_opening_a_browser() {
        for secret in [None, Some(""), Some(" \n\t")] {
            let error = desktop_credentials_with_secret(Path::new(""), secret)
                .err()
                .expect("missing configuration must fail");
            assert_eq!(
                error.to_string(),
                "Google desktop login is not configured in this build"
            );
        }
    }

    #[test]
    fn compiled_login_configuration_matches_build_environment() {
        let configured = option_env!("ARISA32_GOOGLE_DESKTOP_CLIENT_SECRET")
            .is_some_and(|secret| !secret.trim().is_empty());
        let desktop = desktop_credentials(Path::new(""));
        assert_eq!(desktop.is_ok(), configured);
        if let Ok(desktop) = desktop {
            assert!(desktop.client_id == DESKTOP_ID);
            assert!(!desktop.client_secret.trim().is_empty());
        }
    }

    #[tokio::test]
    #[ignore = "Contacts Google with an invalid authorization code to check the packaged Desktop client"]
    async fn packaged_desktop_token_endpoint_accepts_client_configuration() {
        let desktop = desktop_credentials(Path::new("")).unwrap();
        let response = reqwest::Client::builder()
            .https_only(true)
            .redirect(reqwest::redirect::Policy::none())
            .timeout(Duration::from_secs(20))
            .build()
            .unwrap()
            .post("https://oauth2.googleapis.com/token")
            .form(&desktop.exchange_fields(
                "arisa32-diagnostic-invalid-code",
                &random(),
                "http://127.0.0.1:49152/",
            ))
            .send()
            .await
            .unwrap();
        assert!(response.status().is_client_error());
        let body = response.json::<serde_json::Value>().await.unwrap();
        assert!(body["error"] == "invalid_grant");
    }

    #[test]
    fn optional_desktop_file_overrides_packaged_configuration_without_fallback_on_error() {
        let folder = tempfile::tempdir().unwrap();
        let file = folder.path().join("desktop.json");
        let json = serde_json::json!({"installed":{"client_id":DESKTOP_ID,"client_secret":"file-fixture"}});
        fs::write(&file, json.to_string()).unwrap();
        for secret in [None, Some("packaged-fixture")] {
            let desktop = desktop_credentials_with_secret(&file, secret).unwrap();
            assert!(desktop.client_secret == "file-fixture");
        }
        fs::write(&file, b"invalid JSON").unwrap();
        assert!(desktop_credentials_with_secret(&file, Some("packaged-fixture")).is_err());
    }

    #[test]
    fn desktop_and_web_have_separate_roles() {
        let folder = tempfile::tempdir().unwrap();
        let file = folder.path().join("test.json");
        let web = WEB_CLIENT;
        for id in [DESKTOP_ID, ANDROID_ID, web, ""] {
            let json = serde_json::json!({"installed":{"client_id":id,"client_secret":"fixture"}});
            fs::write(&file, json.to_string()).unwrap();
            assert_eq!(check_google(&file, web).is_ok(), id == DESKTOP_ID);
        }
        for id in [
            DESKTOP_ID,
            ANDROID_ID,
            "123-other.apps.googleusercontent.com",
            "330590725602-other.apps.googleusercontent.com",
        ] {
            assert!(check_google(Path::new(""), id).is_err());
        }
        fs::write(
            &file,
            br#"{"installed":{"client_id":{},"client_secret":"private"}}"#,
        )
        .unwrap();
        assert_eq!(
            check_google(&file, web).unwrap_err().to_string(),
            "invalid desktop OAuth JSON"
        );
    }
}
