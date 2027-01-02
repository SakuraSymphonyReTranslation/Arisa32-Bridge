use anyhow::{Result, bail};

#[derive(Debug, serde::Serialize)]
pub struct ProfileSpec {
    pub id: &'static str,
    pub display_name: &'static str,
    pub tier: &'static str,
    pub remote_play_policy: &'static str,
    pub save_format: &'static str,
    pub native_save_prefix: &'static str,
    pub mes_dialects: &'static [&'static str],
}

include!("profiles_generated.rs");

pub fn require_remote_profile(id: &str) -> Result<()> {
    let Some(profile) = PROFILE_CATALOG.iter().find(|p| p.id == id) else {
        bail!("Unknown Remote Play profile. Update Arisa32 and Bridge.");
    };
    if profile.remote_play_policy != "allow" {
        bail!(
            "Remote Play is unavailable for {}. Its native save format and Android profile have not been verified.",
            profile.display_name
        );
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use sha2::{Digest, Sha256};
    use std::collections::HashSet;

    #[test]
    fn generated_catalog_matches_every_manifest_field() {
        let bytes = include_bytes!("../profiles/game-profiles.json");
        assert_eq!(
            format!("{:x}", Sha256::digest(bytes)),
            PROFILE_MANIFEST_SHA256
        );
        let manifest: serde_json::Value = serde_json::from_slice(bytes).unwrap();
        assert_eq!(manifest["schema_version"], 1);
        assert_eq!(manifest["engine"], "adv32");
        let entries = manifest["profiles"].as_array().unwrap();
        assert_eq!(entries.len(), PROFILE_CATALOG.len());
        let mut ids = HashSet::new();
        let mut accepted = Vec::new();
        for (value, profile) in entries.iter().zip(PROFILE_CATALOG) {
            assert!(ids.insert(profile.id));
            for (key, actual) in [
                ("id", profile.id),
                ("display_name", profile.display_name),
                ("tier", profile.tier),
                ("remote_play_policy", profile.remote_play_policy),
            ] {
                assert_eq!(value[key], actual);
            }
            assert_eq!(value["save_format"]["kind"], profile.save_format);
            assert_eq!(
                value["save_format"]["native_prefix"],
                profile.native_save_prefix
            );
            assert_eq!(
                value["mes_dialects"],
                serde_json::json!(profile.mes_dialects)
            );
            let allowed = profile.remote_play_policy == "allow";
            assert_eq!(require_remote_profile(profile.id).is_ok(), allowed);
            if allowed {
                assert_eq!(profile.tier, "dedicated");
                accepted.push((profile.id, profile.display_name));
            }
        }
        assert_eq!(accepted.as_slice(), PROFILES);
        assert_eq!(PROFILES.len(), 18);
    }

    #[test]
    fn generic_and_unknown_profiles_fail_before_accessing_files() {
        for id in [
            "dconsen",
            "dc2fy",
            "cdcd",
            "cdcd2",
            "tpsakura",
            "dc",
            "dc2",
            "dc3",
            "dc3r",
            "dcdx",
            "circus_generic",
        ] {
            let error = require_remote_profile(id).unwrap_err().to_string();
            assert!(error.contains("native save format"), "{id}");
            assert!(!PROFILES.iter().any(|p| p.0 == id));
        }
        for id in ["", "unknown", "DC4", "dc4ph ", "../dc4"] {
            assert!(
                require_remote_profile(id)
                    .unwrap_err()
                    .to_string()
                    .contains("Update Arisa32 and Bridge")
            );
        }
    }
}
