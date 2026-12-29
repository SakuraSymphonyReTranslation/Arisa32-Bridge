use anyhow::Result;
use arisa32_bridge_core::{load, serve};
use std::path::PathBuf;

#[tokio::main(worker_threads = 2)]
async fn main() -> Result<()> {
    let mut args = std::env::args_os().skip(1);
    let command = args.next().unwrap_or_default();
    let path = args
        .next()
        .map(PathBuf::from)
        .unwrap_or_else(|| "bridge.json".into());
    match command.to_str() {
        Some("check") => {
            for game in load(&path)?.check()? {
                println!("{game}");
            }
        }
        Some("serve") => {
            serve(load(&path)?, |pairing| {
                if let arisa32_bridge_core::Connection::Waiting { manual, .. } = pairing.status() {
                    if manual.is_empty() {
                        eprintln!(
                            "Manual pairing unavailable. Use the desktop app and scan its QR code."
                        );
                        return;
                    }
                    let groups = manual
                        .as_bytes()
                        .chunks(4)
                        .map(|chunk| std::str::from_utf8(chunk).unwrap())
                        .collect::<Vec<_>>();
                    println!(
                        "Pairing code (5 min): {}\nPress Ctrl+C to stop.",
                        groups.join(" ")
                    );
                }
            })
            .await?;
        }
        _ => println!(
            "arisa32-bridge-core check|serve [bridge.json]\nFor the desktop app, open Arisa32 Bridge."
        ),
    }
    Ok(())
}
