use crate::catalog::{BLOCK, Catalog, CheckProgress, FileInfo, file_info, identity};
use anyhow::{Context, Result, ensure};
use std::{
    collections::{HashMap, HashSet},
    ffi::OsString,
    fs::{self, File, OpenOptions},
    io::{Read, Seek, SeekFrom},
    os::windows::{
        ffi::OsStringExt,
        fs::{MetadataExt, OpenOptionsExt},
        io::{AsRawHandle, FromRawHandle, OwnedHandle},
    },
    path::{Path, PathBuf},
    sync::{Mutex, mpsc},
    thread,
};
use windows_sys::Win32::{
    Foundation::{
        ERROR_INVALID_PARAMETER, ERROR_NO_MORE_FILES, INVALID_HANDLE_VALUE, WAIT_OBJECT_0,
    },
    Storage::FileSystem::{
        FILE_ATTRIBUTE_DIRECTORY, FILE_ATTRIBUTE_REPARSE_POINT, FILE_FLAG_BACKUP_SEMANTICS,
        FILE_FLAG_OPEN_REPARSE_POINT, FILE_SHARE_READ,
    },
    System::{
        Diagnostics::ToolHelp::{
            CreateToolhelp32Snapshot, PROCESSENTRY32W, Process32FirstW, Process32NextW,
            TH32CS_SNAPPROCESS,
        },
        Threading::{
            OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION, PROCESS_SYNCHRONIZE,
            QueryFullProcessImageNameW, WaitForSingleObject,
        },
    },
};

type Id = (u64, u64);
const MAX_HANDLES: usize = 100_000;

#[derive(Default)]
struct LinkedFiles(HashMap<Id, (u32, HashSet<PathBuf>)>);

impl LinkedFiles {
    fn record(&mut self, file: &File, path: &Path, exclusive: bool, info: &FileInfo) -> Result<Id> {
        let (id, links) = (info.id, info.links);
        if links == 1 {
            return Ok(id);
        }
        ensure!(
            !exclusive && file.metadata()?.is_file(),
            "linked program or script"
        );
        let (expected, names) = self.0.entry(id).or_insert_with(|| (links, HashSet::new()));
        ensure!(
            *expected == links && names.insert(path.to_owned()),
            "file links changed"
        );
        Ok(id)
    }

    fn validate(self) -> Result<()> {
        // Count only entries opened and held in this tree. Never follow a link outside it.
        for (expected, names) in self.0.into_values() {
            ensure!(
                names.len() == expected as usize,
                "file linked outside the game folder"
            );
        }
        Ok(())
    }
}

#[derive(PartialEq)]
pub struct Installation {
    root: PathBuf,
    root_id: Id,
    data_id: Id,
    executable: PathBuf,
    executable_id: Id,
}

fn open_checked(path: &Path, exclusive: bool) -> Result<(File, FileInfo)> {
    let file = OpenOptions::new()
        .read(true)
        .share_mode(if exclusive { 0 } else { FILE_SHARE_READ })
        .custom_flags(FILE_FLAG_BACKUP_SEMANTICS | FILE_FLAG_OPEN_REPARSE_POINT)
        .open(path)
        .with_context(|| format!("busy or inaccessible: {}", path.display()))?;
    // Query the held handle once, while sibling files are still opening in parallel.
    let info = file_info(&file)?;
    ensure!(
        info.attributes & FILE_ATTRIBUTE_REPARSE_POINT == 0,
        "linked location: {}",
        path.display()
    );
    Ok((file, info))
}

fn open(path: &Path, exclusive: bool) -> Result<File> {
    Ok(open_checked(path, exclusive)?.0)
}

impl Installation {
    pub fn inspect(data: &Path, name: &str) -> Result<Self> {
        let parent = data.parent().context("missing game folder")?;
        ensure!(
            parent.parent().is_some()
                && parent
                    .components()
                    .all(|c| !matches!(c, std::path::Component::ParentDir)),
            "choose a dedicated game folder"
        );
        for path in parent.ancestors() {
            ensure!(
                fs::symlink_metadata(path)?.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT == 0,
                "linked game folder"
            );
        }
        let root = parent.canonicalize()?;
        ensure!(
            matches!(root.components().next(), Some(std::path::Component::Prefix(p)) if matches!(p.kind(), std::path::Prefix::VerbatimDisk(_) | std::path::Prefix::Disk(_))),
            "use a local drive"
        );
        let root_id = identity(&open(&root, false)?)?;
        let data_id = identity(&open(data, false)?)?;
        let executable = root.join(name);
        let exe = open(&executable, false)?;
        ensure!(exe.metadata()?.is_file(), "invalid game EXE");
        Ok(Self {
            root,
            root_id,
            data_id,
            executable,
            executable_id: identity(&exe)?,
        })
    }
    pub fn check_root(&self, handle: &impl AsRawHandle) -> Result<()> {
        ensure!(identity(handle)? == self.root_id, "game directory changed");
        Ok(())
    }
    pub fn check_data(&self, handle: &impl AsRawHandle) -> Result<()> {
        ensure!(identity(handle)? == self.data_id, "AdvData changed");
        Ok(())
    }
}

// Windows can keep an image mapped after the loader closes its file handle.
// Check running images after denying new opens, without stopping processes.
fn check_processes(exes: &HashMap<String, Vec<PathBuf>>) -> Result<()> {
    // SAFETY: the snapshot and process handles are transferred to OwnedHandle on success.
    let raw = unsafe { CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) };
    if raw == INVALID_HANDLE_VALUE {
        return Err(std::io::Error::last_os_error().into());
    }
    let snap = unsafe { OwnedHandle::from_raw_handle(raw) };
    let mut item = PROCESSENTRY32W {
        dwSize: size_of::<PROCESSENTRY32W>() as u32,
        ..Default::default()
    };
    let mut found = unsafe { Process32FirstW(snap.as_raw_handle(), &mut item) };
    while found != 0 {
        let len = item
            .szExeFile
            .iter()
            .position(|c| *c == 0)
            .unwrap_or(item.szExeFile.len());
        let name = String::from_utf16_lossy(&item.szExeFile[..len]).to_lowercase();
        if let Some(paths) = exes.get(&name)
            && let Some(image) = process_path(item.th32ProcessID)
                .with_context(|| format!("check {name} (PID {})", item.th32ProcessID))?
        {
            ensure!(
                !paths
                    .iter()
                    .any(|p| p.as_os_str().eq_ignore_ascii_case(image.as_os_str())),
                "already running: {name}"
            );
        }
        found = unsafe { Process32NextW(snap.as_raw_handle(), &mut item) };
    }
    let error = std::io::Error::last_os_error();
    ensure!(
        error.raw_os_error() == Some(ERROR_NO_MORE_FILES as i32),
        "cannot check running games: {error}"
    );
    Ok(())
}

fn process_path(pid: u32) -> Result<Option<PathBuf>> {
    let raw = unsafe {
        OpenProcess(
            PROCESS_QUERY_LIMITED_INFORMATION | PROCESS_SYNCHRONIZE,
            0,
            pid,
        )
    };
    if raw.is_null() {
        let err = std::io::Error::last_os_error();
        if pid != 0 && err.raw_os_error() == Some(ERROR_INVALID_PARAMETER as i32) {
            return Ok(None);
        }
        return Err(err.into());
    }
    let handle = unsafe { OwnedHandle::from_raw_handle(raw) };
    // ToolHelp can still list a process after its image has been unmapped.
    let exited = || unsafe { WaitForSingleObject(handle.as_raw_handle(), 0) == WAIT_OBJECT_0 };
    if exited() {
        return Ok(None);
    }
    let mut buffer = vec![0u16; 32768];
    let mut len = buffer.len() as u32;
    // SAFETY: len is the writable capacity in UTF-16 code units.
    if unsafe {
        QueryFullProcessImageNameW(handle.as_raw_handle(), 0, buffer.as_mut_ptr(), &mut len)
    } == 0
    {
        let err = std::io::Error::last_os_error();
        if exited() {
            return Ok(None);
        }
        return Err(err).context("query running image");
    }
    let path = PathBuf::from(OsString::from_wide(&buffer[..len as usize]));
    Ok(Some(path.canonicalize().context("resolve running image")?))
}

// Only handles validated against the original asset index can serve blocks.
pub struct Lease {
    held: Vec<File>,
    assets: Vec<(Mutex<File>, u64)>,
}
impl Lease {
    #[cfg(test)]
    pub fn acquire(game: &Catalog) -> Result<Self> {
        Self::acquire_while(game, |_| true)
    }

    pub fn acquire_while(
        game: &Catalog,
        report: impl FnMut(CheckProgress) -> bool,
    ) -> Result<Self> {
        let script = game.install.root.join(&game.files[game.main_index].source);
        thread::scope(|scope| {
            let mut workers = Vec::new();
            Self::lock_tree(game, report, |paths| {
                open_batch(
                    scope,
                    &mut workers,
                    paths,
                    &game.install.executable,
                    &script,
                )
            })
        })
    }

    fn lock_tree(
        game: &Catalog,
        mut report: impl FnMut(CheckProgress) -> bool,
        mut open_siblings: impl FnMut(Vec<PathBuf>) -> Result<Vec<Opened>>,
    ) -> Result<Self> {
        let install = &game.install;
        let root = open(&install.root, false)?;
        install.check_root(&root)?;
        let exe = open(&install.executable, true)?;
        ensure!(identity(&exe)? == install.executable_id, "game EXE changed");
        let mut held = vec![root, exe];
        let mut exes = HashMap::<String, Vec<PathBuf>>::new();
        let data = install.root.join("AdvData");
        let mut progress = CheckProgress {
            counting: true,
            folders: 1,
            ..Default::default()
        };
        let mut pending = vec![(install.root.clone(), 0)];
        let mut folders = Vec::new();
        let mut links = LinkedFiles::default();
        let mut checked_data = false;
        // Hold each parent before enumerating it. Keep only names until the totals are known.
        while let Some((dir, depth)) = pending.pop() {
            ensure!(depth < 48, "too many nested directories");
            let mut names = Vec::new();
            for (index, entry) in fs::read_dir(&dir)?.enumerate() {
                if index % 256 == 0 {
                    ensure!(report(progress), "borrow cancelled");
                }
                ensure!(
                    progress.files + progress.folders < MAX_HANDLES,
                    "game folder too large"
                );
                let entry = entry?;
                if !entry.file_type()?.is_dir() {
                    names.push(entry.file_name());
                    progress.files += 1;
                    continue;
                }
                let path = entry.path();
                let (file, info) = open_checked(&path, false)?;
                ensure!(
                    info.attributes & FILE_ATTRIBUTE_DIRECTORY != 0,
                    "directory changed"
                );
                links.record(&file, &path, false, &info)?;
                if path.as_os_str().eq_ignore_ascii_case(data.as_os_str()) {
                    install.check_data(&file)?;
                    checked_data = true;
                }
                pending.push((path, depth + 1));
                held.push(file);
                progress.folders += 1;
            }
            folders.push((dir, names));
        }
        ensure!(checked_data, "missing AdvData");
        progress.counting = false;
        let indexed: HashMap<_, _> = game
            .files
            .iter()
            .map(|e| (e.source.to_ascii_lowercase(), e))
            .collect();
        let mut assets = HashMap::new();
        for (dir, names) in folders {
            ensure!(report(progress), "borrow cancelled");
            for batch in names.chunks(256) {
                let paths = batch.iter().map(|name| dir.join(name)).collect();
                for (path, file, is_exe, exclusive) in open_siblings(paths)? {
                    if is_exe {
                        let name = path.file_name().unwrap().to_string_lossy().to_lowercase();
                        exes.entry(name).or_default().push(path.clone());
                    }
                    let Some((file, info)) = file else { continue };
                    let id = links.record(&file, &path, exclusive, &info)?;
                    ensure!(
                        info.attributes & FILE_ATTRIBUTE_DIRECTORY == 0,
                        "file changed"
                    );
                    let relative = path
                        .strip_prefix(&install.root)?
                        .to_string_lossy()
                        .replace('\\', "/")
                        .to_ascii_lowercase();
                    let Some(entry) = indexed.get(&relative) else {
                        held.push(file);
                        continue;
                    };
                    ensure!(id == entry.identity, "asset replaced");
                    let meta = file.metadata()?;
                    ensure!(
                        meta.len() == entry.len && meta.modified()? == entry.stamp.into_std(),
                        "asset changed: {}",
                        entry.path
                    );
                    ensure!(
                        assets.insert(relative, file).is_none(),
                        "ambiguous file name"
                    );
                }
                progress.checked_files += batch.len();
                ensure!(report(progress), "borrow cancelled");
            }
            progress.checked_folders += 1;
        }
        links.validate()?;
        check_processes(&exes).context("check running game executables")?;
        let mut ordered = Vec::with_capacity(game.files.len());
        for entry in &game.files {
            let file = assets
                .remove(&entry.source.to_ascii_lowercase())
                .context("asset missing or replaced")?;
            ordered.push((Mutex::new(file), entry.len));
        }
        ensure!(
            held.len() + ordered.len() == progress.files + progress.folders,
            "game folder changed"
        );
        ensure!(report(progress), "borrow cancelled");
        Ok(Self {
            held,
            assets: ordered,
        })
    }

    pub fn count(&self) -> usize {
        self.held.len() + self.assets.len()
    }

    pub fn read(&self, id: usize, block: u64) -> Result<Vec<u8>> {
        let (file, len) = self.assets.get(id).context("unknown asset")?;
        let offset = block.checked_mul(BLOCK as u64).context("bad offset")?;
        ensure!(offset < *len, "out of range");
        let mut data = vec![0; (len - offset).min(BLOCK as u64) as usize];
        let mut file = file.lock().unwrap();
        file.seek(SeekFrom::Start(offset))?;
        file.read_exact(&mut data)?;
        Ok(data)
    }
}

type Opened = (PathBuf, Option<(File, FileInfo)>, bool, bool);

fn open_one(path: PathBuf, executable: &Path, script: &Path) -> Result<Opened> {
    let is_exe = path
        .extension()
        .is_some_and(|n| n.eq_ignore_ascii_case("exe"));
    let exclusive = is_exe
        || path == script
        || path
            .file_name()
            .is_some_and(|n| n.eq_ignore_ascii_case("main.mes"));
    let file = if path
        .as_os_str()
        .eq_ignore_ascii_case(executable.as_os_str())
    {
        None
    } else {
        Some(open_checked(&path, exclusive)?)
    };
    Ok((path, file, is_exe, exclusive))
}

struct Worker {
    paths: mpsc::Sender<Vec<PathBuf>>,
    opened: mpsc::Receiver<Result<Vec<Opened>>>,
}

// Keep workers for one borrow. Every batch still waits for its parent to be locked.
fn open_batch<'scope>(
    scope: &'scope thread::Scope<'scope, '_>,
    workers: &mut Vec<Worker>,
    paths: Vec<PathBuf>,
    executable: &'scope Path,
    script: &'scope Path,
) -> Result<Vec<Opened>> {
    if paths.len() < 16 {
        return paths
            .into_iter()
            .map(|p| open_one(p, executable, script))
            .collect();
    }
    while workers.len() < 6 {
        let (paths, tasks) = mpsc::channel::<Vec<PathBuf>>();
        let (results, opened) = mpsc::channel();
        thread::Builder::new().spawn_scoped(scope, move || {
            for batch in tasks {
                let files = batch
                    .into_iter()
                    .map(|p| open_one(p, executable, script))
                    .collect();
                if results.send(files).is_err() {
                    break;
                }
            }
        })?;
        workers.push(Worker { paths, opened });
    }
    let mut opened = Vec::with_capacity(paths.len());
    let mut paths = paths.into_iter();
    for (i, worker) in workers.iter().enumerate() {
        let n = paths.len().div_ceil(workers.len() - i);
        worker
            .paths
            .send(paths.by_ref().take(n).collect())
            .context("file worker stopped")?;
    }
    for worker in workers {
        opened.extend(worker.opened.recv().context("file worker stopped")??);
    }
    Ok(opened)
}
