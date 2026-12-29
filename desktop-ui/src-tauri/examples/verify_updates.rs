use base64::{Engine, engine::general_purpose::STANDARD};
use minisign_verify::{PublicKey, Signature};
use std::{fs, path::PathBuf};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let directory = PathBuf::from(
        std::env::args_os()
            .nth(1)
            .ok_or("pass a package directory")?,
    );
    let config: serde_json::Value = serde_json::from_str(include_str!("../tauri.conf.json"))?;
    let public_key = STANDARD.decode(
        config["plugins"]["updater"]["pubkey"]
            .as_str()
            .ok_or("missing public key")?,
    )?;
    let public_key = PublicKey::decode(std::str::from_utf8(&public_key)?)?;
    let version = config["version"].as_str().ok_or("missing version")?;
    let mut count = 0;
    for entry in fs::read_dir(directory)? {
        let path = entry?.path();
        if path.extension().is_none_or(|extension| extension != "sig") {
            continue;
        }
        let signature = STANDARD.decode(fs::read_to_string(&path)?.trim())?;
        let signature = Signature::decode(std::str::from_utf8(&signature)?)?;
        let bytes = fs::read(path.with_extension(""))?;
        public_key.verify(&bytes, &signature, true)?;
        if !signature
            .trusted_comment()
            .split_whitespace()
            .any(|field| field == format!("version:{version}"))
        {
            return Err(format!("signature version mismatch in {}", path.display()).into());
        }
        println!("Verified {}", path.file_name().unwrap().to_string_lossy());
        count += 1;
    }
    if count == 0 {
        return Err("no signed packages found".into());
    }
    Ok(())
}
