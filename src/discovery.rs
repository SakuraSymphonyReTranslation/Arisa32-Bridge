use crate::Pairing;
use ring::{aead, pbkdf2};
use std::{
    num::NonZeroU32,
    sync::OnceLock,
    time::{Duration, Instant},
};
use tokio::net::UdpSocket;

const LABEL: &[u8] = b"ARISA32:DISCOVER:1";
const PACKET: usize = 116;

#[test]
fn android_manual_code_fixture() {
    let packet = seal(
        "0123456789012345",
        "YCUGIBAAAEBAGBAFAYDQQCIKBMGA2DQPCAIREEYU",
        [1; 16],
        [2; 12],
    );
    assert_eq!(
        data_encoding::HEXLOWER.encode(&packet),
        concat!(
            "01010101010101010101010101010101020202020202020202020202",
            "a6288217144feea093d4921b741f497cca0e3d95c517498d8af0a42c90594845",
            "86757ece06d01918eec67cf260ae0d76cf2e6685b999c782"
        )
    );
}

pub(crate) struct Manual {
    pub digits: String,
    encrypted: OnceLock<Vec<u8>>,
}

impl Manual {
    pub fn new() -> Self {
        let mut digits = String::with_capacity(16);
        while digits.len() < 16 {
            let mut bytes = [0u8; 16];
            getrandom::fill(&mut bytes).expect("OS randomness required");
            for n in bytes
                .into_iter()
                .filter(|v| *v < 250)
                .take(16 - digits.len())
            {
                digits.push(char::from(b'0' + n % 10));
            }
        }
        Self {
            digits,
            encrypted: OnceLock::new(),
        }
    }

    fn envelope(&self, qr: &str) -> &[u8] {
        self.encrypted.get_or_init(|| {
            let mut salt = [0u8; 16];
            let mut nonce = [0u8; 12];
            getrandom::fill(&mut salt).expect("OS randomness required");
            getrandom::fill(&mut nonce).expect("OS randomness required");
            seal(&self.digits, qr, salt, nonce)
        })
    }
}

fn seal(digits: &str, qr: &str, salt: [u8; 16], nonce: [u8; 12]) -> Vec<u8> {
    // Android 5 supports PBKDF2WithHmacSHA1 and AES/GCM through the system provider.
    let mut key = [0u8; 16];
    pbkdf2::derive(
        pbkdf2::PBKDF2_HMAC_SHA1,
        NonZeroU32::new(200_000).unwrap(),
        &salt,
        digits.as_bytes(),
        &mut key,
    );
    let cipher = aead::LessSafeKey::new(aead::UnboundKey::new(&aead::AES_128_GCM, &key).unwrap());
    let mut content = qr.as_bytes().to_vec();
    cipher
        .seal_in_place_append_tag(
            aead::Nonce::assume_unique_for_key(nonce),
            aead::Aad::from(LABEL),
            &mut content,
        )
        .unwrap();
    [salt.as_slice(), &nonce, &content].concat()
}

pub async fn listen(pairing: Pairing, udp: UdpSocket) {
    let mut request = [0u8; PACKET + 1];
    let mut last = None;
    loop {
        let Ok((size, peer)) = udp.recv_from(&mut request).await else {
            tokio::time::sleep(Duration::from_millis(100)).await;
            continue;
        };
        if size != PACKET
            || !request.starts_with(LABEL)
            || !pairing.accepts(peer.ip())
            || last.is_some_and(|t: Instant| t.elapsed() < Duration::from_millis(100))
        {
            continue;
        }
        let Some((manual, qr)) = pairing.manual() else {
            continue;
        };
        last = Some(Instant::now());
        let Ok(envelope) = tokio::task::spawn_blocking(move || manual.envelope(&qr).to_vec()).await
        else {
            continue;
        };
        let mut response = [0u8; PACKET];
        response[..32].copy_from_slice(&request[..32]);
        response[32..].copy_from_slice(&envelope);
        let _ = udp.send_to(&response, peer).await;
    }
}
