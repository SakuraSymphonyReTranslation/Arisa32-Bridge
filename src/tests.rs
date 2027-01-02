use crate::{
    catalog::{BLOCK, Catalog, Game},
    lease::Lease,
};
use std::fs;
#[cfg(windows)]
use std::{
    io::Read,
    path::Path,
    process::{Command, Stdio},
};
use tempfile::TempDir;

#[tokio::test]
async fn startup_opens_sign_in_before_checking_game_files() {
    use crate::Startup;
    use std::sync::{Arc, Mutex};
    let (_temp, game) = fixture();
    let steps = Arc::new(Mutex::new(Vec::new()));
    let events = steps.clone();
    let sign_in = async {
        assert_eq!(*steps.lock().unwrap(), [Startup::SigningIn]);
        Ok("signed in")
    };
    let (owner, games) = crate::prepare(vec![game.registration], sign_in, move |step| {
        events.lock().unwrap().push(step);
    })
    .await
    .unwrap();
    assert_eq!(owner, "signed in");
    assert_eq!(games.len(), 1);
    assert_eq!(
        *steps.lock().unwrap(),
        [
            Startup::SigningIn,
            Startup::Checking {
                completed: 0,
                total: 1,
                title: "Game".into()
            },
            Startup::Connecting,
        ]
    );
}

#[tokio::test]
async fn failed_or_cancelled_sign_in_does_not_scan_games() {
    use crate::Startup;
    use std::sync::{Arc, Mutex};
    let (_temp, mut game) = fixture();
    game.registration.data = std::env::temp_dir().join("missing-game/AdvData");
    let steps = Arc::new(Mutex::new(Vec::new()));
    let events = steps.clone();
    let error = crate::prepare(
        vec![game.registration.clone()],
        async { Err::<(), _>(anyhow::anyhow!("sign-in rejected")) },
        move |step| events.lock().unwrap().push(step),
    )
    .await
    .err()
    .unwrap();
    assert_eq!(error.to_string(), "sign-in rejected");
    assert_eq!(*steps.lock().unwrap(), [Startup::SigningIn]);
    steps.lock().unwrap().clear();
    let events = steps.clone();
    let pending = crate::prepare(
        vec![game.registration],
        std::future::pending::<anyhow::Result<()>>(),
        move |step| events.lock().unwrap().push(step),
    );
    assert!(
        tokio::time::timeout(std::time::Duration::from_millis(20), pending)
            .await
            .is_err()
    );
    assert_eq!(*steps.lock().unwrap(), [Startup::SigningIn]);
}

#[test]
#[ignore = "checks local patch folders from ARISA32_TEST_CONFIG without borrowing games"]
fn configured_patch_catalogs() -> anyhow::Result<()> {
    let path = std::env::var_os("ARISA32_TEST_CONFIG").expect("set ARISA32_TEST_CONFIG");
    let config = crate::load(std::path::Path::new(&path))?;
    let mut failed = Vec::new();
    for game in config.games {
        let name = game.profile.clone();
        match Catalog::open(game) {
            Ok(catalog) => println!("{} {:?}", catalog.profile, catalog.patches),
            Err(error) => failed.push(format!("{name}: {error:#}")),
        }
    }
    anyhow::ensure!(failed.is_empty(), "{}", failed.join(", "));
    Ok(())
}

#[test]
#[ignore = "briefly locks games in ARISA32_TEST_CONFIG without starting a server"]
fn configured_games_can_be_borrowed() -> anyhow::Result<()> {
    let path = std::env::var_os("ARISA32_TEST_CONFIG").expect("set ARISA32_TEST_CONFIG");
    let config = crate::load(std::path::Path::new(&path))?;
    let start = std::time::Instant::now();
    let games = crate::index(config.games)?;
    println!("Index time: {:?}", start.elapsed());
    for game in games {
        let start = std::time::Instant::now();
        let lease = Lease::acquire(&game)?;
        println!("Lease time: {:?}", start.elapsed());
        assert!(!lease.read(game.main_index, 0)?.is_empty());
        for lang in &game.patches {
            let folder = match *lang {
                "id" => "id_data/mes/",
                "jp" => "jp_data/mes/",
                _ => "eng_data/mes/",
            };
            let sample = game
                .files
                .iter()
                .position(|f| f.path.to_ascii_lowercase().starts_with(folder))
                .unwrap();
            assert!(!lease.read(sample, 0)?.is_empty());
        }
        println!(
            "{}: {} entries, {} handles, patches {:?}",
            game.profile,
            game.files.len(),
            lease.count(),
            game.patches
        );
    }
    Ok(())
}

pub(crate) fn fixture() -> (TempDir, Catalog) {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path().join("game");
    let data = root.join("AdvData");
    for dir in ["GRP", "MES", "SaveData", "blank", "banana/advdata/st"] {
        fs::create_dir_all(data.join(dir)).unwrap();
    }
    let main = exe(&temp);
    fs::copy(std::env::current_exe().unwrap(), &main).unwrap();
    for name in ["launcher.exe", "AdvData/banana/side.exe"] {
        fs::copy(std::env::current_exe().unwrap(), root.join(name)).unwrap();
    }
    fs::write(data.join("GRP/one.crx"), vec![4; BLOCK + 5]).unwrap();
    fs::write(data.join("MES/main.mes"), b"test").unwrap();
    fs::write(data.join("SaveData/private.mes"), b"local").unwrap();
    fs::write(data.join("banana/advdata/st/init.bon"), b"subgame").unwrap();
    fs::write(root.join("patch.ini"), b"local").unwrap();
    let game = Catalog::open(Game {
        data,
        name: "Game".into(),
        profile: "dcsv".into(),
        executable: main.file_name().unwrap().to_str().unwrap().into(),
    })
    .unwrap();
    (temp, game)
}
fn exe(temp: &TempDir) -> std::path::PathBuf {
    // Parallel tests must not match a different fixture's exiting process by name.
    let id = temp.path().file_name().unwrap().to_string_lossy();
    temp.path().join("game").join(format!("game-{id}.exe"))
}
#[cfg(windows)]
fn launch(path: &Path) -> std::io::Result<std::process::Output> {
    Command::new(path).arg("--list").output()
}

#[test]
fn patch_catalog_matches_scripts_and_keeps_the_original_save_id() {
    let (temp, base) = fixture();
    let root = temp.path().join("game");
    let catalog = || {
        Catalog::open(Game {
            data: root.join("AdvData"),
            name: "Game".into(),
            profile: base.profile.clone(),
            executable: exe(&temp).file_name().unwrap().to_str().unwrap().into(),
        })
        .unwrap()
    };
    for dir in [
        "eng_data/MES",
        "id_Data/MES",
        "id_Data/GRP",
        "id_Data/SaveData",
        "AdvData/en/MES",
    ] {
        fs::create_dir_all(root.join(dir)).unwrap();
    }
    fs::write(root.join("id_Data/MES/unrelated.mes"), b"no match").unwrap();
    assert!(catalog().patches.is_empty());
    fs::write(root.join("AdvData/MES/title.mes"), b"base").unwrap();
    fs::write(root.join("id_Data/MES/title.mes"), b"judul").unwrap();
    fs::write(root.join("id_Data/GRP/one.crx"), b"image").unwrap();
    fs::write(root.join("id_Data/SaveData/private.mes"), b"local").unwrap();
    assert_eq!(catalog().patches, ["id"]);
    fs::write(root.join("AdvData/en/MES/Title.mes"), b"title").unwrap();
    let game = catalog();
    assert_eq!(game.patches, ["en", "id"]);
    assert_eq!(game.save_id("owner"), base.save_id("owner"));
    assert!(!game.files.iter().any(|f| f.path.contains("private")));
    let lease = Lease::acquire(&game).unwrap();
    let read = |path: &str| {
        lease
            .read(game.files.iter().position(|f| f.path == path).unwrap(), 0)
            .unwrap()
    };
    assert_eq!(read("id_data/MES/title.mes"), b"judul");
    assert_eq!(read("id_data/GRP/one.crx"), b"image");
    assert_eq!(read("eng_data/MES/Title.mes"), b"title");
    assert_eq!(read("MES/main.mes"), b"test");
}

#[test]
fn spring_celebration_uses_its_classic_title_as_entry_script() {
    let (temp, base) = fixture();
    let mes = temp.path().join("game/AdvData/MES");
    fs::remove_file(mes.join("main.mes")).unwrap();
    let title = mes.join("TITLE_01.mes");
    let mut registration = base.registration.clone();
    registration.profile = "dc2sc".into();
    let script = [1, 0, 0, 0, 0, 0, 0, 0, 0x69, 0x3b, 0];
    fs::write(&title, script).unwrap();
    fs::write(mes.join("story_select.mes"), b"selection").unwrap();
    assert!(Catalog::open(registration.clone()).is_err());
    fs::write(mes.join("scr_bgm.mes"), b"music").unwrap();
    assert!(Catalog::open(base.registration).is_err());
    let game = Catalog::open(registration.clone()).unwrap();
    let lease = Lease::acquire(&game).unwrap();
    assert_eq!(lease.read(game.main_index, 0).unwrap(), script);
    #[cfg(windows)]
    assert!(fs::read(&title).is_err());
    drop(lease);
    fs::write(&title, [0; 10]).unwrap();
    assert!(Catalog::open(registration).is_err());
}

#[test]
fn language_packs_follow_the_same_rules_for_every_registered_profile() {
    let (temp, base) = fixture();
    let root = temp.path().join("game");
    let script = [0, 0, 0, 0, 7, 6, 5, 1];
    fs::write(root.join("AdvData/MES/main.mes"), script).unwrap();
    for path in ["Id_DaTa/MES", "AdvData/EnG_dAtA/AdvData/mes", "jp_Data/MES"] {
        fs::create_dir_all(root.join(path)).unwrap();
        fs::write(root.join(path).join("MAIN.mes"), script).unwrap();
    }
    for &(id, _) in crate::PROFILES {
        let mut entry = base.registration.clone();
        entry.profile = id.to_owned();
        let game = Catalog::open(entry).unwrap();
        assert_eq!(game.patches, ["jp", "en", "id"], "{id}");
    }
    let mut incompatible = base.registration;
    incompatible.profile = "dc3pp".into();
    fs::write(root.join("Id_DaTa/MES/MAIN.mes"), [0u8; 8]).unwrap();
    assert_eq!(Catalog::open(incompatible).unwrap().patches, ["jp", "en"]);
}

#[test]
fn dcas_profile_indexes_classic_scripts_and_language_patches() {
    let (temp, base) = fixture();
    let root = temp.path().join("game");
    let main_script = [0, 0, 0, 0, 0x69, 0x4e, 0, 0, 0];
    fs::remove_file(root.join("AdvData/MES/main.mes")).unwrap();
    fs::write(root.join("AdvData/MES/MAIN.mes"), main_script).unwrap();
    fs::write(root.join("AdvData/MES/as_00_main.mes"), main_script).unwrap();
    fs::create_dir_all(root.join("id_Data/MES")).unwrap();
    fs::create_dir_all(root.join("eng_data/MES")).unwrap();
    fs::write(root.join("id_Data/MES/as_00_main.mes"), main_script).unwrap();
    fs::write(root.join("eng_data/MES/as_00_main.mes"), main_script).unwrap();

    let mut reg = base.registration;
    reg.profile = "dcas".into();
    let game = Catalog::open(reg).unwrap();
    assert_eq!(game.profile, "dcas");
    assert_eq!(game.patches, ["en", "id"]);
    assert_eq!(game.save_id("owner").len(), 64);
}

#[test]
fn a_pack_inside_id_data_uses_the_same_virtual_path_as_a_direct_pack() {
    let (temp, base) = fixture();
    let root = temp.path().join("game/id_Data");
    fs::create_dir_all(root.join("MES")).unwrap();
    let add = |path: &str| {
        let data = root.join(path).join("AdvData");
        fs::create_dir_all(data.join("MES")).unwrap();
        fs::write(data.join("MES/main.mes"), b"indo").unwrap();
        fs::write(data.join("launcher.exe"), b"private").unwrap();
    };
    let scan = || Catalog::open(base.registration.clone()).unwrap();
    add("PatchBackup");
    add(".original_cache");
    assert!(scan().patches.is_empty());
    add("Game INDO PATCH");
    let catalog = scan();
    assert_eq!(catalog.patches, ["id"]);
    assert_eq!(catalog.files.len(), base.files.len() + 1);
    assert_eq!(catalog.save_id("player"), base.save_id("player"));
    let id = catalog
        .files
        .iter()
        .position(|f| f.path == "id_data/MES/main.mes")
        .unwrap();
    let lease = Lease::acquire(&catalog).unwrap();
    assert_eq!(lease.read(id, 0).unwrap(), b"indo");
    drop(lease);
    add("Another translation");
    assert!(scan().patches.is_empty());
    fs::write(root.join("MES/main.mes"), b"direct").unwrap();
    let direct = scan();
    assert_eq!(direct.patches, ["id"]);
    assert_eq!(direct.files[id].source, "id_Data/MES/main.mes");
}

#[test]
fn cancelled_preparation_releases_game_files() {
    let (_temp, game) = fixture();
    let error = Lease::acquire_while(&game, |_| false).err().unwrap();
    assert_eq!(error.to_string(), "borrow cancelled");
    let retry = Lease::acquire(&game).unwrap();
    assert_eq!(retry.read(0, 1).unwrap(), [4u8; 5]);
}

#[test]
#[cfg(windows)]
fn progress_counts_all_entries_and_workers_release_on_failure() {
    let (temp, game) = fixture();
    let folder = temp.path().join("game/extra");
    fs::create_dir(&folder).unwrap();
    for i in 0..510 {
        fs::write(folder.join(i.to_string()), b"extra").unwrap();
    }
    let mut snapshots = Vec::new();
    let lease = Lease::acquire_while(&game, |p| {
        snapshots.push(p);
        true
    })
    .unwrap();
    assert!(snapshots[0].counting);
    let checks: Vec<_> = snapshots.iter().filter(|p| !p.counting).collect();
    assert!(checks.iter().all(|p| (p.files, p.folders) == (518, 10)));
    assert!(
        checks
            .windows(2)
            .all(|p| p[0].checked_files <= p[1].checked_files
                && p[0].checked_folders <= p[1].checked_folders)
    );
    let done = checks.last().unwrap();
    assert_eq!((done.checked_files, done.checked_folders), (518, 10));
    assert_eq!(lease.count(), 528);
    drop(lease);
    let cancelled = Lease::acquire_while(&game, |p| p.checked_files < 256);
    assert!(cancelled.is_err());
    let mut removed = false;
    let missing = Lease::acquire_while(&game, |p| {
        if !p.counting && !removed {
            fs::remove_file(folder.join("220")).unwrap();
            removed = true;
        }
        true
    });
    assert!(removed && missing.is_err());
    fs::write(folder.join("220"), b"extra").unwrap();
    assert_eq!(Lease::acquire(&game).unwrap().count(), 528);
}

#[test]
fn registered_profiles_and_save_namespaces() {
    let ids: std::collections::HashSet<_> = crate::PROFILES.iter().map(|(id, _)| id).collect();
    assert_eq!(ids.len(), crate::PROFILES.len());
    let (temp, game) = fixture();
    assert_ne!(game.save_id("owner-a"), game.save_id("owner-b"));
    let invalid = Game {
        data: temp.path().join("game/AdvData"),
        name: "Unknown".into(),
        profile: "unknown".into(),
        executable: exe(&temp).file_name().unwrap().to_str().unwrap().into(),
    };
    assert!(Catalog::open(invalid).is_err());
}

#[test]
fn unavailable_profiles_are_rejected_before_opening_an_installation() {
    for profile in crate::PROFILE_CATALOG
        .iter()
        .filter(|p| p.remote_play_policy == "deny")
    {
        let registration = Game {
            data: std::env::temp_dir().join("missing-arisa32-fr4-installation/AdvData"),
            name: "Preserved custom name".into(),
            profile: profile.id.into(),
            executable: "test.exe".into(),
        };
        let error = Catalog::open(registration).err().unwrap().to_string();
        assert!(error.contains(profile.display_name), "{error}");
        assert!(error.contains("native save format"), "{error}");
    }
}

#[test]
fn unavailable_legacy_profiles_remain_in_the_saved_configuration() {
    for profile in ["dconsen", "dc2fy", "cdcd", "cdcd2", "tpsakura"] {
        let temp = tempfile::tempdir().unwrap();
        let path = temp.path().join("bridge.json");
        let value = serde_json::json!({"games": [{
            "profile": profile,
            "name": "Preserved custom name",
            "data": temp.path().join("AdvData"),
            "executable": "test.exe"
        }]});
        let original = serde_json::to_vec_pretty(&value).unwrap();
        std::fs::write(&path, &original).unwrap();
        let config = crate::load(&path).unwrap();
        assert_eq!(
            serde_json::to_value(&config).unwrap()["games"],
            value["games"]
        );
        let error = crate::check(config.games).unwrap_err();
        assert!(format!("{error:#}").contains("native save format"));
        assert_eq!(std::fs::read(&path).unwrap(), original);
        assert!(!temp.path().join("AdvData").exists());
    }
}

#[test]
#[cfg(windows)]
fn lock_tree_and_release() {
    let (temp, game) = fixture();
    let root = temp.path().join("game");
    assert!(launch(&exe(&temp)).unwrap().status.success());
    let lease = Lease::acquire(&game).unwrap();
    assert_eq!(game.files.len(), 3);
    assert_eq!(lease.read(0, 1).unwrap(), vec![4; 5]);
    assert_eq!(lease.read(1, 0).unwrap(), b"test");
    assert_eq!(lease.read(2, 0).unwrap(), b"subgame");
    assert!(lease.read(3, 0).is_err());
    assert!(lease.read(0, u64::MAX).is_err());
    assert!(Lease::acquire(&game).is_err());
    assert!(launch(&exe(&temp)).is_err());
    for name in ["launcher.exe", "AdvData/banana/side.exe"] {
        assert!(launch(&root.join(name)).is_err(), "launched {name}");
    }
    assert!(fs::read(root.join("AdvData/MES/main.mes")).is_err());
    for name in [
        "AdvData/GRP/one.crx",
        "AdvData/SaveData/private.mes",
        "patch.ini",
    ] {
        let file = root.join(name);
        assert!(fs::write(&file, b"changed").is_err());
        assert!(fs::remove_file(&file).is_err());
        assert!(fs::rename(&file, temp.path().join("moved")).is_err());
    }
    let empty = root.join("AdvData/blank");
    assert!(fs::remove_dir(&empty).is_err());
    for dir in [root.clone(), root.join("AdvData"), empty.clone()] {
        assert!(fs::rename(dir, temp.path().join("moved")).is_err());
    }
    drop(lease);
    assert!(launch(&exe(&temp)).unwrap().status.success());
    fs::write(root.join("patch.ini"), b"edited").unwrap();
    fs::remove_file(root.join("AdvData/GRP/one.crx")).unwrap();
    fs::remove_dir(empty).unwrap();
    fs::rename(root, temp.path().join("moved")).unwrap();
}

#[test]
#[cfg(windows)]
fn rollback_busy_and_changed_data() {
    let (temp, game) = fixture();
    let path = temp.path().join("game/AdvData/GRP/one.crx");
    let writer = fs::OpenOptions::new().write(true).open(&path).unwrap();
    assert!(Lease::acquire(&game).is_err());
    assert!(launch(&exe(&temp)).unwrap().status.success());
    drop(writer);
    drop(Lease::acquire(&game).unwrap());
    fs::rename(&path, temp.path().join("game/old.crx")).unwrap();
    fs::write(&path, b"changed").unwrap();
    assert!(Lease::acquire(&game).is_err());
    assert!(launch(&exe(&temp)).unwrap().status.success());
}

#[test]
#[cfg(windows)]
fn patch_and_advdata_can_share_an_asset_only_inside_the_locked_game() {
    let (temp, _) = fixture();
    let root = temp.path().join("game");
    let original = root.join("AdvData/GRP/one.crx");
    let patch = root.join("id_Data/GRP/one.crx");
    fs::create_dir_all(patch.parent().unwrap()).unwrap();
    fs::hard_link(&original, &patch).unwrap();
    let game = Catalog::open(Game {
        data: root.join("AdvData"),
        name: "Game".into(),
        profile: "dc2pc".into(),
        executable: exe(&temp).file_name().unwrap().to_str().unwrap().into(),
    })
    .unwrap();
    assert_eq!(game.files.len(), 3);
    let lease = Lease::acquire(&game).unwrap();
    assert_eq!(lease.read(0, 1).unwrap(), vec![4; 5]);
    for name in [&original, &patch] {
        assert!(fs::OpenOptions::new().write(true).open(name).is_err());
        assert!(fs::remove_file(name).is_err());
        assert!(fs::rename(name, root.join("moved")).is_err());
    }
    drop(lease);
    let outside = temp.path().join("outside.crx");
    fs::hard_link(&original, &outside).unwrap();
    assert!(Lease::acquire(&game).is_err());
    fs::remove_file(outside).unwrap();
    drop(Lease::acquire(&game).unwrap());
    fs::remove_file(patch).unwrap();
}

#[test]
#[cfg(windows)]
fn rejects_linked_assets() {
    let (temp, game) = fixture();
    let other = temp.path().join("outside");
    fs::write(&other, b"other").unwrap();
    fs::hard_link(&other, temp.path().join("game/AdvData/GRP/other.crx")).unwrap();
    assert!(Lease::acquire(&game).is_err());
    fs::write(&other, b"still writable").unwrap();
}

#[test]
#[cfg(windows)]
fn running_copy_waits_for_parent() {
    if std::env::var_os("ARISA32_TEST_CHILD").is_some() {
        let _ = std::io::stdin().read(&mut [0u8]);
    }
}
#[test]
#[cfg(windows)]
fn refuse_running_game() {
    let (temp, game) = fixture();
    let mut child = Command::new(exe(&temp))
        .env("ARISA32_TEST_CHILD", "1")
        .args(["--exact", "tests::running_copy_waits_for_parent"])
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .spawn()
        .unwrap();
    let result = Lease::acquire(&game);
    assert!(child.try_wait().unwrap().is_none());
    drop(child.stdin.take());
    assert!(child.wait().unwrap().success());
    assert!(result.is_err());
    drop(Lease::acquire(&game).unwrap());
}

#[cfg(unix)]
#[test]
fn unix_lease_checks_every_block_and_releases() {
    let (temp, game) = fixture();
    let lease = Lease::acquire(&game).unwrap();
    assert!(Lease::acquire(&game).is_err());
    assert_eq!(lease.read(0, 1).unwrap(), vec![4; 5]);
    assert_eq!(lease.read(1, 0).unwrap(), b"test");
    assert!(lease.read(0, u64::MAX).is_err());
    assert!(lease.read(3, 0).is_err());
    drop(lease);
    let lease = Lease::acquire(&game).unwrap();
    let path = temp.path().join("game/AdvData/GRP/one.crx");
    fs::write(path, b"changed").unwrap();
    assert!(lease.read(0, 0).is_err());
    drop(lease);
    assert!(Lease::acquire(&game).is_err());
}

#[cfg(unix)]
#[test]
fn unix_lease_rejects_replacement_links() {
    let (temp, game) = fixture();
    let lease = Lease::acquire(&game).unwrap();
    let path = temp.path().join("game/AdvData/GRP/one.crx");
    let outside = temp.path().join("outside");
    fs::rename(&path, &outside).unwrap();
    std::os::unix::fs::symlink(&outside, &path).unwrap();
    assert!(lease.read(0, 0).is_err());
    fs::remove_file(&path).unwrap();
    fs::hard_link(&outside, &path).unwrap();
    assert!(lease.read(0, 0).is_err());
    drop(lease);
    assert!(Lease::acquire(&game).is_err());
}
