use super::*;
use axum::{
    body::{Body, to_bytes},
    http::Request,
};
use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use jsonwebtoken::{Algorithm, EncodingKey, Header, encode};
use rsa::{RsaPrivateKey, pkcs1::EncodeRsaPrivateKey, traits::PublicKeyParts};
use std::time::{SystemTime, UNIX_EPOCH};
use tower::ServiceExt;

const PHONE: &str = "192.168.100.10";
const CODE: &str = "YCUGIBAAAEBAGBAFAYDQQCIKBMGA2DQPCAIREEYU";
fn example() -> Pairing {
    let network = crate::Network {
        name: "test".into(),
        pc: [192, 168, 100, 4].into(),
        mask: [255, 255, 255, 0].into(),
    };
    let pairing = Pairing::new(network, None, std::array::from_fn(|i| i as u8));
    pairing.login.lock().unwrap().invite.as_mut().unwrap().key = [16, 17, 18, 19, 20];
    pairing
}

#[test]
fn private_subnet_and_optional_restriction() {
    let mut pairing = example();
    let phone = PHONE.parse().unwrap();
    assert!(pairing.accepts(phone));
    for ip in [
        "::1",
        "127.0.0.1",
        "8.8.8.8",
        "192.168.101.10",
        "192.168.100.4",
        "192.168.100.0",
        "192.168.100.255",
    ] {
        assert!(!pairing.accepts(ip.parse().unwrap()));
    }
    pairing.allowed = Some([192, 168, 100, 11].into());
    assert!(!pairing.accepts(phone));
}

#[test]
fn android_fixture_and_one_time_invites() {
    let pairing = example();
    let (first, qr) = pairing.manual().unwrap();
    assert_eq!(qr, CODE);
    assert_eq!(first.digits.len(), 16);
    assert!(first.digits.bytes().all(|b| b.is_ascii_digit()));
    assert!(matches!(pairing.status(), Connection::Waiting{code,..} if code == CODE));
    let phone = PHONE.parse().unwrap();
    let key = [16, 17, 18, 19, 20];
    let mut login = pairing.login.lock().unwrap();
    assert!(login.challenge(phone, &[9; 5]).is_err());
    let nonce = login.challenge(phone, &key).unwrap();
    assert!(login.challenge(phone, &key).is_err());
    assert!(login.consume("192.168.100.11".parse().unwrap()).is_err());
    assert_eq!(login.consume(phone).unwrap(), nonce);
    assert!(login.consume(phone).is_err());
    assert!(login.challenge(phone, &key).is_err());
    drop(login);
    assert!(pairing.manual().is_none());
    assert!(pairing.renew());
    assert!(!Arc::ptr_eq(&first, &pairing.manual().unwrap().0));
    assert!(matches!(pairing.status(), Connection::Waiting {code,..} if code != CODE));
}

#[test]
fn cancel_timeout_and_guess_limit() {
    let p = example();
    let phone = PHONE.parse().unwrap();
    p.login.lock().unwrap().invite.as_mut().unwrap().issued -= INVITE_TTL;
    assert!(matches!(p.status(), Connection::Ended));
    p.renew();
    for _ in 0..8 {
        assert!(p.login.lock().unwrap().challenge(phone, &[]).is_err());
    }
    assert!(matches!(p.status(), Connection::Ended));
    for reset in [true, false] {
        p.renew();
        let mut login = p.login.lock().unwrap();
        let key = login.invite.as_ref().unwrap().key;
        login.challenge(phone, &key).unwrap();
        if !reset {
            login.pending.as_mut().unwrap().issued -= LOGIN_TTL;
        }
        drop(login);
        if reset {
            p.renew();
        }
        assert!(p.login.lock().unwrap().consume(phone).is_err());
    }
}

async fn call(
    router: &Router,
    from: &str,
    route: &str,
    body: &str,
    token: &str,
) -> (StatusCode, Bytes) {
    let addr = SocketAddr::new(from.parse().unwrap(), 49152);
    let method = if route.starts_with("block/") || route.starts_with("index/") || route == "games" {
        "GET"
    } else {
        "POST"
    };
    let request = Request::builder()
        .uri(format!("/v1/{route}"))
        .method(method)
        .header(header::AUTHORIZATION, format!("Bearer {token}"))
        .extension(ConnectInfo(addr))
        .body(Body::from(body.to_owned()))
        .unwrap();
    let response = router.clone().oneshot(request).await.unwrap();
    (
        response.status(),
        to_bytes(response.into_body(), 1024 * 1024).await.unwrap(),
    )
}

fn cloud_proof(challenge: &Value, token: &str) -> String {
    use ring::aead::{AES_256_GCM, Aad, LessSafeKey, Nonce, UnboundKey};
    let secret = URL_SAFE_NO_PAD
        .decode(challenge["nonce"].as_str().unwrap())
        .unwrap();
    let cipher = LessSafeKey::new(UnboundKey::new(&AES_256_GCM, &secret).unwrap());
    let mut body = token.as_bytes().to_vec();
    let iv = [7; 12];
    cipher
        .seal_in_place_append_tag(
            Nonce::assume_unique_for_key(iv),
            Aad::from(challenge["proof"].as_str().unwrap().as_bytes()),
            &mut body,
        )
        .unwrap();
    URL_SAFE_NO_PAD.encode([iv.as_slice(), &body].concat())
}

#[tokio::test]
async fn local_pair_borrow_read_and_disconnect() {
    let private = RsaPrivateKey::new(&mut rand::thread_rng(), 2048).unwrap();
    let key = EncodingKey::from_rsa_der(private.to_pkcs1_der().unwrap().as_bytes());
    let owner = Owner { subject: "owner".into(), audience: "test-web".into(),
        keys: serde_json::from_value(json!({"keys":[{"kty":"RSA","alg":"RS256","kid":"test",
            "e":URL_SAFE_NO_PAD.encode(private.e().to_bytes_be()), "n": URL_SAFE_NO_PAD.encode(private.n().to_bytes_be())}]})).unwrap() };
    let (_temp, game) = crate::tests::fixture();
    let pairing = example();
    let router = router(pairing.clone(), owner, vec![Arc::new(game)]);
    let other = "192.168.100.19";
    assert_eq!(
        call(&router, "192.168.101.2", "challenge", &CODE[32..], "")
            .await
            .0,
        StatusCode::FORBIDDEN
    );
    let mut stale = String::new();
    for case in [
        "other-account",
        "wrong-app",
        "wrong-audience",
        "unverified",
        "wrong-issuer",
        "future",
        "excess-lifetime",
        "expired",
        "bare-token",
        "old-challenge",
        "owner",
    ] {
        let Connection::Waiting { code, .. } = pairing.status() else {
            panic!()
        };
        let (status, data) = call(&router, PHONE, "challenge", &code[32..], "").await;
        assert_eq!(status, StatusCode::OK);
        let challenge: Value = serde_json::from_slice(&data).unwrap();
        let mut header = Header::new(Algorithm::RS256);
        header.kid = Some("test".into());
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs();
        let mut claims = json!({"sub":"owner","aud":challenge["client"],"iss":"https://accounts.google.com",
            "azp":crate::google::ANDROID_ID,"email_verified":true,"iat":now-600,"exp":now+3000});
        match case {
            "other-account" => claims["sub"] = json!(case),
            "wrong-app" => claims["azp"] = json!(case),
            "wrong-audience" => claims["aud"] = json!(case),
            "unverified" => claims["email_verified"] = json!(false),
            "wrong-issuer" => claims["iss"] = json!("https://example.invalid"),
            "future" => claims["iat"] = json!(now + 300),
            "excess-lifetime" => claims["exp"] = json!(now + 3600),
            "expired" => claims["exp"] = json!(now - 1),
            _ => (),
        }
        let jwt = encode(&header, &claims, &key).unwrap();
        let proof = match case {
            "bare-token" => {
                stale = cloud_proof(&challenge, &jwt);
                jwt
            }
            "old-challenge" => stale.clone(),
            _ => cloud_proof(&challenge, &jwt),
        };
        assert_eq!(
            call(&router, other, "pair", &proof, "").await.0,
            StatusCode::FORBIDDEN
        );
        let (status, data) = call(&router, PHONE, "pair", &proof, "").await;
        if case != "owner" {
            assert_eq!(status, UNAUTHORIZED);
            assert_eq!(
                call(&router, PHONE, "pair", &proof, "").await.0,
                UNAUTHORIZED
            );
            assert!(pairing.renew());
            continue;
        }
        assert_eq!(status, StatusCode::OK);
        assert!(!pairing.renew());
        let reply: Value = serde_json::from_slice(&data).unwrap();
        let token = reply["token"].as_str().unwrap();
        assert_eq!(reply["games"][0]["patches"], json!([]));
        assert_eq!(
            call(&router, PHONE, "heartbeat", "", token).await.0,
            StatusCode::OK
        );
        assert_eq!(
            call(&router, other, "borrow/0", "", token).await.0,
            StatusCode::FORBIDDEN
        );
        assert_eq!(
            call(&router, PHONE, "borrow/0", "", "wrong").await.0,
            UNAUTHORIZED
        );
        assert_eq!(
            call(&router, PHONE, "index/0", "", token).await.0,
            StatusCode::CONFLICT
        );
        assert_eq!(
            call(&router, PHONE, "borrow/0", "", token).await.0,
            StatusCode::OK
        );
        assert!(matches!(
            pairing.status(),
            Connection::Connected { game: Some(0), .. }
        ));
        assert_eq!(
            call(&router, PHONE, "block/0/0/1", "", token)
                .await
                .1
                .as_ref(),
            &[4u8; 5]
        );
        assert_eq!(
            call(&router, PHONE, "heartbeat", "", token).await.0,
            StatusCode::OK
        );
        assert_eq!(
            call(&router, PHONE, "return", "", "wrong").await.0,
            UNAUTHORIZED
        );
        assert!(matches!(
            pairing.status(),
            Connection::Connected { game: Some(0), .. }
        ));
        assert_eq!(
            call(&router, PHONE, "return", "", token).await.0,
            StatusCode::OK
        );
        assert!(matches!(
            pairing.status(),
            Connection::Connected { game: None, .. }
        ));
        assert!(!pairing.renew());
        assert_eq!(
            call(&router, PHONE, "heartbeat", "", token).await.0,
            StatusCode::OK
        );
        assert_eq!(
            call(&router, PHONE, "block/0/0/1", "", token).await.0,
            StatusCode::CONFLICT
        );
        assert_eq!(
            call(&router, PHONE, "borrow/0", "", token).await.0,
            StatusCode::OK
        );
        assert_eq!(
            call(&router, PHONE, "index/0", "", token).await.0,
            StatusCode::OK
        );
        pairing.login.lock().unwrap().session.as_mut().unwrap().last -= HEARTBEAT_TIMEOUT;
        assert_eq!(
            call(&router, PHONE, "index/0", "", token).await.0,
            UNAUTHORIZED
        );
        assert!(matches!(pairing.status(), Connection::Ended));
    }
}

#[tokio::test]
async fn idle_library_disconnect_and_timeout() {
    let owner = Owner {
        subject: "owner".into(),
        audience: "test-web".into(),
        keys: serde_json::from_value(json!({"keys":[]})).unwrap(),
    };
    let pairing = example();
    let router = router(pairing.clone(), owner, vec![]);
    for logout in [true, false] {
        let token = random();
        pairing.login.lock().unwrap().session = Some(Session {
            phone: PHONE.parse().unwrap(),
            borrowed: None,
            progress: None,
            generation: 0,
            initial_revision: 1,
            token: token.clone(),
            last: Instant::now(),
            started: Instant::now(),
        });
        assert_eq!(
            call(&router, PHONE, "heartbeat", "", &token).await.0,
            StatusCode::OK
        );
        if logout {
            assert_eq!(
                call(&router, PHONE, "logout", "", &token).await.0,
                StatusCode::OK
            );
        } else {
            pairing.login.lock().unwrap().session.as_mut().unwrap().last -= HEARTBEAT_TIMEOUT;
        }
        assert_eq!(
            call(&router, PHONE, "heartbeat", "", &token).await.0,
            UNAUTHORIZED
        );
        assert!(pairing.renew());
    }
}

#[tokio::test]
async fn applying_the_same_list_refreshes_patches_without_another_pairing() {
    let (temp, game) = crate::tests::fixture();
    let config = crate::Config {
        games: vec![game.registration.clone()],
        pc: None,
        phone: None,
        desktop_json: Default::default(),
        web_client: String::new(),
    };
    let pairing = example();
    let owner = Owner {
        subject: "owner".into(),
        audience: "test".into(),
        keys: serde_json::from_value(json!({"keys":[]})).unwrap(),
    };
    let router = router(pairing.clone(), owner, vec![Arc::new(game)]);
    let token = random();
    pairing.login.lock().unwrap().session = Some(Session {
        phone: PHONE.parse().unwrap(),
        borrowed: None,
        progress: None,
        generation: 0,
        initial_revision: 1,
        token: token.clone(),
        last: Instant::now(),
        started: Instant::now(),
    });
    let patch = temp.path().join("game/id_Data/MES/main.mes");
    std::fs::create_dir_all(patch.parent().unwrap()).unwrap();
    for (revision, languages) in [(1, json!([])), (2, json!(["id"])), (3, json!([]))] {
        if revision == 2 {
            std::fs::write(&patch, b"judul").unwrap();
        }
        if revision == 3 {
            std::fs::remove_file(&patch).unwrap();
        }
        pairing
            .update_games(&config, || panic!("settings unchanged"))
            .unwrap();
        let reply: Value =
            serde_json::from_slice(&call(&router, PHONE, "games", "", &token).await.1).unwrap();
        assert_eq!(reply["revision"], revision);
        assert_eq!(reply["games"][0]["patches"], languages);
    }
}

#[tokio::test]
async fn live_list_keeps_the_original_lease_and_rejects_stale_selections() {
    let (temp, game) = crate::tests::fixture();
    let (other, second) = crate::tests::fixture();
    std::fs::write(
        other.path().join("game/AdvData/MES/main.mes"),
        b"another script",
    )
    .unwrap();
    let first = game.registration.clone();
    let mut second = second.registration.clone();
    second.name = "Second".into();
    let owner = Owner {
        subject: "owner".into(),
        audience: "test".into(),
        keys: serde_json::from_value(json!({"keys":[]})).unwrap(),
    };
    let pairing = example();
    let router = router(pairing.clone(), owner, vec![Arc::new(game)]);
    let token = random();
    pairing.login.lock().unwrap().session = Some(Session {
        phone: PHONE.parse().unwrap(),
        borrowed: None,
        progress: None,
        generation: 0,
        initial_revision: 1,
        token: token.clone(),
        last: Instant::now(),
        started: Instant::now(),
    });
    let request = |route: &str, method: &str| {
        Request::builder()
            .uri(format!("/v1/{route}"))
            .method(method)
            .extension(ConnectInfo(SocketAddr::new(PHONE.parse().unwrap(), 49152)))
            .header(header::AUTHORIZATION, format!("Bearer {token}"))
    };
    assert_eq!(
        call(&router, PHONE, "games", "", "wrong").await.0,
        UNAUTHORIZED
    );
    let borrow = router
        .clone()
        .oneshot(request("borrow/0", "POST").body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(borrow.status(), StatusCode::OK);
    #[cfg(windows)]
    assert_eq!(borrow.headers()["x-arisa32-progress"], "check 8 8 9 9");
    let before = call(&router, PHONE, "index/0", "", &token).await.1;
    let mut config = crate::Config {
        pc: None,
        phone: None,
        desktop_json: Default::default(),
        web_client: String::new(),
        games: vec![first.clone(), first.clone()],
    };
    assert!(
        pairing
            .update_games(&config, || panic!("invalid list saved"))
            .is_err()
    );
    config.games = vec![first, second.clone()];
    assert!(
        pairing
            .update_games(&config, || Err(std::io::Error::other("disk full")))
            .is_err()
    );
    assert_eq!(pairing.login.lock().unwrap().revision, 1);
    pairing.update_games(&config, || Ok(())).unwrap();
    assert_eq!(pairing.login.lock().unwrap().games.len(), 2);
    config.games = vec![second];
    pairing.update_games(&config, || Ok(())).unwrap();
    let json: Value =
        serde_json::from_slice(&call(&router, PHONE, "games", "", &token).await.1).unwrap();
    assert_eq!(json["revision"], 3);
    assert_eq!(json["games"][0]["name"], "Second");
    assert!(json.get("token").is_none());
    assert_eq!(call(&router, PHONE, "index/0", "", &token).await.1, before);
    let pulse = router
        .clone()
        .oneshot(request("heartbeat", "POST").body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(pulse.headers()["x-arisa32-revision"], "3");
    assert!(pulse.headers().get("x-arisa32-progress").is_none());
    assert_eq!(to_bytes(pulse.into_body(), 16).await.unwrap(), "ok");
    for count in [0, 2, 3, 5] {
        let response = router
            .clone()
            .oneshot(
                request("block/0/0/0", "GET")
                    .header("x-arisa32-blocks", count)
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        match count {
            2 => assert_eq!(
                to_bytes(response.into_body(), 1024 * 1024)
                    .await
                    .unwrap()
                    .as_ref(),
                vec![4u8; crate::catalog::BLOCK + 5]
            ),
            3 => assert_eq!(response.status(), StatusCode::NOT_FOUND),
            _ => assert_eq!(response.status(), StatusCode::BAD_REQUEST),
        }
    }
    assert_eq!(
        call(&router, PHONE, "return", "", &token).await.0,
        StatusCode::OK
    );
    assert!(
        temp.path()
            .join("game/AdvData/SaveData/private.mes")
            .exists()
    );
    assert_eq!(
        call(&router, PHONE, "borrow/0", "", &token).await.0,
        StatusCode::PRECONDITION_FAILED
    );
    let borrow = router
        .clone()
        .oneshot(
            request("borrow/0", "POST")
                .header("x-arisa32-revision", 3)
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(borrow.status(), StatusCode::OK);
    assert_ne!(call(&router, PHONE, "index/0", "", &token).await.1, before);

    let active = config.games.pop().unwrap();
    pairing.update_games(&config, || Ok(())).unwrap();
    let empty: Value =
        serde_json::from_slice(&call(&router, PHONE, "games", "", &token).await.1).unwrap();
    assert_eq!(empty, json!({"games": [], "revision": 4}));
    assert_eq!(
        call(&router, PHONE, "index/0", "", &token).await.0,
        StatusCode::OK
    );
    config.games.push(active);
    pairing.update_games(&config, || Ok(())).unwrap();
    pairing
        .update_games(&config, || panic!("no change"))
        .unwrap();
    let login = pairing.login.lock().unwrap();
    assert_eq!(login.revision, 5);
    let held = login.session.as_ref().unwrap().borrowed.as_ref().unwrap();
    assert!(Arc::ptr_eq(&held.catalog, &login.games[0]));
}
