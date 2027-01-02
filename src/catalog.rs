use anyhow::{Context, Result, ensure};
use cap_std::{
    ambient_authority,
    fs::{Dir, File, Metadata, MetadataExt},
};
use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::{
    collections::HashSet,
    io::{Read, Seek, SeekFrom},
    path::{Path, PathBuf},
};

pub const BLOCK: usize = 256 * 1024;
pub const MAX_BLOCKS: usize = 4;

#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub(crate) struct CheckProgress {
    pub files: usize,
    pub folders: usize,
    pub checked_files: usize,
    pub checked_folders: usize,
    pub counting: bool,
}
const MAX_FILES: usize = 50_000;
const MAX_MANIFEST: usize = 8 * 1024 * 1024;

#[derive(Clone, PartialEq, Deserialize, serde::Serialize)]
#[serde(deny_unknown_fields)]
pub struct Game {
    pub profile: String,
    pub name: String,
    pub data: PathBuf,
    pub executable: String,
}

#[derive(Clone, PartialEq)]
pub(crate) struct Entry {
    // The phone sees a virtual path under AdvData. Only the host uses the installation-relative source.
    pub path: String,
    pub source: String,
    pub len: u64,
    pub stamp: cap_std::time::SystemTime,
    pub identity: (u64, u64),
}

pub struct Catalog {
    pub registration: Game,
    pub install: crate::lease::Installation,
    pub files: Vec<Entry>,
    pub profile: String,
    pub name: String,
    pub patches: Vec<&'static str>,
    pub manifest: axum::body::Bytes,
    pub(crate) main_index: usize,
    main_hash: [u8; 32],
}

#[cfg(windows)]
fn linked(m: &Metadata) -> bool {
    m.file_attributes() & 0x400 != 0
}
#[cfg(unix)]
fn linked(m: &Metadata) -> bool {
    m.file_type().is_symlink()
}

#[cfg(windows)]
pub(crate) struct FileInfo {
    pub id: (u64, u64),
    pub links: u32,
    pub attributes: u32,
}

#[cfg(windows)]
pub(crate) fn file_info(file: &impl std::os::windows::io::AsRawHandle) -> Result<FileInfo> {
    use windows_sys::Win32::Storage::FileSystem::{
        BY_HANDLE_FILE_INFORMATION, GetFileInformationByHandle,
    };
    let mut info = BY_HANDLE_FILE_INFORMATION::default();
    // The file owns the handle for this call. Windows fills the entire structure on success.
    if unsafe { GetFileInformationByHandle(file.as_raw_handle(), &mut info) } == 0 {
        return Err(std::io::Error::last_os_error().into());
    }
    ensure!(info.nNumberOfLinks > 0, "unavailable file");
    let id = (
        info.dwVolumeSerialNumber as u64,
        (info.nFileIndexHigh as u64) << 32 | info.nFileIndexLow as u64,
    );
    Ok(FileInfo {
        id,
        links: info.nNumberOfLinks,
        attributes: info.dwFileAttributes,
    })
}
#[cfg(windows)]
pub fn identity(file: &impl std::os::windows::io::AsRawHandle) -> Result<(u64, u64)> {
    let info = file_info(file)?;
    ensure!(info.links == 1, "unavailable file");
    Ok(info.id)
}
#[cfg(unix)]
pub(crate) fn identity(file: &File) -> Result<(u64, u64)> {
    let m = file.metadata()?;
    ensure!(m.nlink() == 1, "unavailable file");
    Ok((m.dev(), m.ino()))
}

fn valid_part(s: &str) -> bool {
    !s.is_empty()
        && !s.starts_with('.')
        && !s.ends_with([' ', '.'])
        && !s.contains(['/', '\\', ':'])
        && !s.chars().any(char::is_control)
}

fn allowed(path: &str) -> bool {
    let key = path.to_ascii_lowercase();
    let key = key
        .strip_prefix("dcshoot2/advdata/")
        .or_else(|| key.strip_prefix("banana/advdata/"))
        .unwrap_or(&key);
    if matches!(
        key,
        "voice.dat" | "dat/names.dat" | "grp/names.dat" | "circuspt/data.tcd"
    ) {
        return true;
    }
    let (folder, _) = key.split_once('/').unwrap_or(("", key));
    let Some((_, ext)) = key.rsplit_once('.') else {
        return false;
    };
    match folder {
        "mes" => ext == "mes",
        "grp" | "dat" => matches!(ext, "crx" | "crm" | "pck" | "png" | "crb" | "bmp" | "jpg"),
        "music" | "se" | "voice" | "bgm" => matches!(ext, "pcm" | "wav" | "ogg" | "mp3"),
        "st" => ext == "bon",
        "movie" | "movies" | "" => matches!(
            ext,
            "mpg"
                | "mpeg"
                | "wmv"
                | "asf"
                | "mp4"
                | "m4v"
                | "ogv"
                | "mkv"
                | "avi"
                | "webm"
                | "ts"
                | "mp5"
        ),
        _ => false,
    }
}

fn index(
    dir: &Dir,
    folder: &str,
    prefix: &str,
    depth: usize,
    files: &mut Vec<Entry>,
) -> Result<()> {
    let patch = !folder.eq_ignore_ascii_case("AdvData");
    ensure!(
        depth + usize::from(patch) <= 12,
        "nested folders exceed the limit"
    );
    for entry in dir.entries()? {
        let entry = entry?;
        let Ok(name) = entry.file_name().into_string() else {
            continue;
        };
        if !valid_part(&name) {
            continue;
        }
        let path = format!("{prefix}{name}");
        if path.len() + if patch { 9 } else { 0 } > 512 {
            continue;
        }
        if patch
            && depth == 0
            && !matches!(
                name.to_ascii_lowercase().as_str(),
                "mes" | "grp" | "movie" | "movies"
            )
        {
            continue;
        }
        let m = dir.symlink_metadata(&name)?;
        if linked(&m) {
            continue;
        }
        if m.is_dir() {
            let lower = name.to_ascii_lowercase();
            if lower.starts_with("save")
                || matches!(lower.as_str(), "backup" | "saves" | "logs" | "cache")
            {
                continue;
            }
            if (depth == 0
                || prefix.eq_ignore_ascii_case("dcshoot2/advdata/")
                || prefix.eq_ignore_ascii_case("banana/advdata/"))
                && !matches!(
                    lower.as_str(),
                    "mes"
                        | "grp"
                        | "dat"
                        | "music"
                        | "se"
                        | "voice"
                        | "bgm"
                        | "movie"
                        | "movies"
                        | "circuspt"
                        | "dcshoot2"
                        | "banana"
                        | "st"
                )
            {
                continue;
            }
            if (prefix.eq_ignore_ascii_case("dcshoot2/") || prefix.eq_ignore_ascii_case("banana/"))
                && lower != "advdata"
            {
                continue;
            }
            index(
                &dir.open_dir(&name)?,
                folder,
                &format!("{path}/"),
                depth + 1,
                files,
            )?;
            continue;
        }
        if !m.is_file() || m.len() == 0 || !allowed(&path) {
            continue;
        }
        let f = dir.open(&name)?;
        // Only names and metadata are indexed here. A Windows lease must account for
        // every name of a shared asset before the phone can read it.
        #[cfg(windows)]
        let id = file_info(&f)?.id;
        #[cfg(unix)]
        let Ok(id) = identity(&f) else { continue };
        ensure!(files.len() < MAX_FILES, "too many assets");
        files.push(Entry {
            source: format!("{folder}/{path}"),
            path,
            len: m.len(),
            stamp: m.modified()?,
            identity: id,
        });
    }
    Ok(())
}

fn mes_version(root: &Dir, entry: &Entry, classic: bool) -> Result<u32> {
    let mut script = Catalog::open_entry(root, entry)?;
    let mut count = [0; 4];
    script.read_exact(&mut count)?;
    let count = u32::from_le_bytes(count);
    ensure!(count <= 0x100000, "invalid MES table");
    let stride = if classic { 4 } else { 6 };
    script.seek(SeekFrom::Start(4 + u64::from(count) * stride))?;
    let mut version = [0; 4];
    script.read_exact(&mut version[..if classic { 2 } else { 3 }])?;
    Ok(u32::from_le_bytes(version))
}

fn patch_dirs(dir: &Dir, parent: &str) -> Result<Vec<(String, String)>> {
    let mut names = Vec::new();
    for item in dir.entries()? {
        let Ok(name) = item?.file_name().into_string() else {
            continue;
        };
        let lower = name.to_ascii_lowercase();
        if !matches!(
            lower.as_str(),
            "eng_data" | "en_data" | "en" | "id_data" | "id" | "jp_data" | "jpn_data"
        ) {
            continue;
        }
        let meta = dir.symlink_metadata(&name)?;
        if meta.is_dir() && !linked(&meta) {
            names.push((lower, format!("{parent}{name}")));
        }
    }
    names.sort_unstable();
    Ok(names)
}

// Some installers unpack one extra directory under the language folder.
// Only accept a single AdvData there. Never search the rest of the installation.
fn packaged_data(dir: &Dir) -> Result<Option<String>> {
    let mut candidates = Vec::new();
    for item in dir.entries()? {
        let Ok(name) = item?.file_name().into_string() else {
            continue;
        };
        let lower = name.to_ascii_lowercase();
        if !valid_part(&name)
            || lower.starts_with("save")
            || lower.contains("backup")
            || lower.contains("cache")
            || lower.contains("original")
        {
            continue;
        }
        let metadata = dir.symlink_metadata(&name)?;
        if !metadata.is_dir() || linked(&metadata) {
            continue;
        }
        if lower == "advdata" {
            candidates.push(name);
            continue;
        }
        if !lower.contains("patch") && !lower.contains("translation") {
            continue;
        }
        let wrapper = dir.open_dir(&name)?;
        for child in wrapper.entries()? {
            let child = child?.file_name();
            if !child.eq_ignore_ascii_case("AdvData") {
                continue;
            }
            let m = wrapper.symlink_metadata(&child)?;
            if m.is_dir() && !linked(&m) {
                candidates.push(format!("{name}/{}", child.to_string_lossy()));
            }
        }
    }
    Ok(if candidates.len() == 1 {
        candidates.pop()
    } else {
        None
    })
}

fn patch_files(root: &Dir, folder: &str) -> Result<Vec<Entry>> {
    let dir = root.open_dir(folder)?;
    let mut patch = Vec::new();
    index(&dir, folder, "", 0, &mut patch)?;
    if !patch
        .iter()
        .any(|f| f.path.to_ascii_lowercase().starts_with("mes/"))
        && let Some(package) = packaged_data(&dir)?
    {
        patch.clear();
        index(
            &dir.open_dir(&package)?,
            &format!("{folder}/{package}"),
            "",
            0,
            &mut patch,
        )?;
    }
    Ok(patch)
}

fn index_patches(
    root: &Dir,
    data: &Dir,
    data_name: &str,
    profile: &str,
    files: &mut Vec<Entry>,
) -> Result<Vec<&'static str>> {
    let mut dirs = patch_dirs(root, "")?;
    dirs.extend(patch_dirs(data, &format!("{data_name}/"))?);
    if dirs.is_empty() {
        return Ok(Vec::new());
    }
    let base: HashSet<_> = files.iter().map(|f| f.path.to_ascii_lowercase()).collect();
    let expected = match profile {
        "dc3pp" | "dc3wy" | "dc3dd" | "dal_segno" | "dalsegno_steam_adult" | "dalsegno_all_age" => {
            let main = files
                .iter()
                .find(|f| f.path.eq_ignore_ascii_case("mes/main.mes"))
                .context("missing MES/main.mes")?;
            Some(mes_version(root, main, false)?)
        }
        _ => None,
    };
    let mut patches = Vec::new();
    for (language, aliases) in [
        ("jp", &["jp_data", "jpn_data"][..]),
        ("en", &["eng_data", "en_data", "en"][..]),
        ("id", &["id_data", "id"][..]),
    ] {
        let candidates = aliases
            .iter()
            .flat_map(|alias| dirs.iter().filter(move |(name, _)| name == alias));
        for (_, folder) in candidates {
            let patch = patch_files(root, folder)?;
            let mut scripts = patch
                .iter()
                .filter(|f| f.path.to_ascii_lowercase().starts_with("mes/"));
            if !scripts
                .clone()
                .any(|f| base.contains(&f.path.to_ascii_lowercase()))
            {
                continue;
            }
            if let Some(version) = expected
                && scripts.any(|f| mes_version(root, f, false).ok() != Some(version))
            {
                continue;
            }
            ensure!(files.len() + patch.len() <= MAX_FILES, "too many assets");
            for mut entry in patch {
                entry.path = format!("{}/{}", aliases[0], entry.path);
                files.push(entry);
            }
            patches.push(language);
            break;
        }
    }
    Ok(patches)
}

impl Catalog {
    pub fn open(game: Game) -> Result<Self> {
        Self::scan(game, None)
    }

    pub(crate) fn scan(game: Game, previous: Option<&Self>) -> Result<Self> {
        crate::require_remote_profile(&game.profile)?;
        ensure!(
            valid_part(&game.name)
                && game.name.len() <= 100
                && crate::PROFILES.iter().any(|(id, _)| *id == game.profile),
            "invalid game name or profile"
        );
        ensure!(
            game.data.is_absolute()
                && game
                    .data
                    .file_name()
                    .is_some_and(|n| n.eq_ignore_ascii_case("AdvData")),
            "select the game's absolute AdvData directory"
        );
        ensure!(
            valid_part(&game.executable) && game.executable.to_ascii_lowercase().ends_with(".exe"),
            "specify the main EXE filename"
        );
        let install = crate::lease::Installation::inspect(&game.data, &game.executable)?;
        let root = Dir::open_ambient_dir(
            game.data.parent().context("missing game directory")?,
            ambient_authority(),
        )?;
        install.check_root(&root)?;
        let data_name = game
            .data
            .file_name()
            .and_then(|s| s.to_str())
            .context("invalid game folder")?;
        let data = root.open_dir(data_name)?;
        install.check_data(&data)?;
        // The lease checks every asset again. Refresh packs without reopening thousands of base files.
        let mut files = match previous.filter(|old| {
            old.install == install
                && old.registration == game
                && Self::open_entry(&root, &old.files[old.main_index]).is_ok()
        }) {
            Some(old) => old
                .files
                .iter()
                .filter(|f| {
                    !f.path.starts_with("id_data/")
                        && !f.path.starts_with("eng_data/")
                        && !f.path.starts_with("jp_data/")
                })
                .cloned()
                .collect(),
            None => Vec::new(),
        };
        if files.is_empty() {
            index(&data, data_name, "", 0, &mut files)?;
        }
        let patches = index_patches(&root, &data, data_name, &game.profile, &mut files)?;
        files.sort_unstable_by(|a, b| a.path.cmp(&b.path));
        let mut keys = HashSet::new();
        let mut manifest = String::new();
        for entry in &files {
            ensure!(
                keys.insert(entry.path.to_ascii_lowercase()),
                "ambiguous asset name"
            );
            manifest.push_str(&format!("{}\t{}\n", entry.len, entry.path));
            ensure!(manifest.len() <= MAX_MANIFEST, "index too large");
        }
        ensure!(keys.iter().any(|p| p.starts_with("grp/")), "no GRP assets");
        let main_index = if let Some(index) = files
            .iter()
            .position(|f| f.path.eq_ignore_ascii_case("mes/main.mes"))
        {
            index
        } else {
            ensure!(
                game.profile == "dc2sc"
                    && keys.contains("mes/story_select.mes")
                    && keys.contains("mes/scr_bgm.mes"),
                "missing MES/main.mes"
            );
            let title = files
                .iter()
                .position(|f| f.path.eq_ignore_ascii_case("mes/title_01.mes"))
                .context("missing Spring Celebration title")?;
            ensure!(
                mes_version(&root, &files[title], true)? == 0x3b69,
                "incorrect Spring Celebration title"
            );
            title
        };
        let mut script = Self::open_entry(&root, &files[main_index])?;
        let mut hash = Sha256::new();
        std::io::copy(&mut script, &mut hash)?;
        Ok(Self {
            registration: game.clone(),
            install,
            files,
            profile: game.profile,
            name: game.name,
            patches,
            manifest: manifest.into_bytes().into(),
            main_index,
            main_hash: hash.finalize().into(),
        })
    }

    pub(crate) fn open_entry(root: &Dir, entry: &Entry) -> Result<File> {
        let path = Path::new(&entry.source);
        let m = root.symlink_metadata(path)?;
        ensure!(!linked(&m) && m.is_file(), "unavailable file");
        let file = root.open(path)?;
        let meta = file.metadata()?;
        ensure!(
            identity(&file)? == entry.identity
                && meta.len() == entry.len
                && meta.modified()? == entry.stamp,
            "asset changed"
        );
        Ok(file)
    }

    pub fn save_id(&self, owner: &str) -> String {
        let mut h = Sha256::new();
        h.update(b"arisa32-bridge-v1\0");
        h.update(owner.as_bytes());
        h.update([0]);
        h.update(self.profile.as_bytes());
        h.update(self.main_hash);
        format!("{:x}", h.finalize())
    }
}
