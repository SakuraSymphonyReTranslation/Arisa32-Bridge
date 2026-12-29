use crate::catalog::{BLOCK, Catalog, CheckProgress, Entry, identity};
use anyhow::{Context, Result, ensure};
use cap_std::{
    ambient_authority,
    fs::{Dir, Metadata, MetadataExt, OpenOptions, OpenOptionsExt},
};
use std::{
    collections::HashSet,
    fs::{self, File},
    io::{Read, Seek, SeekFrom},
    path::{Component, Path, PathBuf},
};

type Id = (u64, u64);

fn directory_id(m: Metadata) -> Result<Id> {
    ensure!(m.is_dir(), "choose a directory without symlinks");
    Ok((m.dev(), m.ino()))
}

fn open_root(path: &Path) -> Result<Dir> {
    ensure!(fs::symlink_metadata(path)?.is_dir(), "linked game folder");
    Ok(Dir::open_ambient_dir(path, ambient_authority())?)
}

fn open_exe(root: &Dir, name: &str) -> Result<(File, Id)> {
    ensure!(root.symlink_metadata(name)?.is_file(), "invalid game EXE");
    let mut options = OpenOptions::new();
    options
        .read(true)
        .custom_flags(libc::O_NONBLOCK | libc::O_NOFOLLOW);
    let file = root.open_with(name, &options)?;
    let id = identity(&file)?;
    ensure!(file.metadata()?.is_file(), "invalid game EXE");
    Ok((file.into_std(), id))
}

#[derive(PartialEq)]
pub struct Installation {
    root: PathBuf,
    root_id: Id,
    data_name: String,
    data_id: Id,
    executable: String,
    executable_id: Id,
}

impl Installation {
    pub fn inspect(data: &Path, name: &str) -> Result<Self> {
        let parent = data.parent().context("missing game folder")?;
        ensure!(
            parent.parent().is_some() && !parent.components().any(|c| c == Component::ParentDir),
            "choose a dedicated game folder"
        );
        let root = open_root(parent)?;
        let root_id = directory_id(root.dir_metadata()?)?;
        let data_name = data
            .file_name()
            .and_then(|s| s.to_str())
            .context("invalid game folder")?;
        let data_id = directory_id(root.symlink_metadata(data_name)?)?;
        let (_, executable_id) = open_exe(&root, name)?;
        ensure!(
            data_id.0 == root_id.0 && executable_id.0 == root_id.0,
            "use one game filesystem"
        );
        Ok(Self {
            root: parent.into(),
            root_id,
            data_name: data_name.into(),
            data_id,
            executable: name.into(),
            executable_id,
        })
    }

    pub fn check_root(&self, root: &Dir) -> Result<()> {
        ensure!(
            directory_id(root.dir_metadata()?)? == self.root_id,
            "game directory changed"
        );
        Ok(())
    }

    pub fn check_data(&self, data: &Dir) -> Result<()> {
        ensure!(
            directory_id(data.dir_metadata()?)? == self.data_id,
            "AdvData changed"
        );
        Ok(())
    }
}

// POSIX locks coordinate Bridge instances. Other applications can ignore them,
// so every block must still match the original index before it leaves the host.
pub struct Lease {
    _exe: File,
    _script: File,
    root: Dir,
    entries: Vec<Entry>,
}

impl Lease {
    #[cfg(test)]
    pub fn acquire(game: &Catalog) -> Result<Self> {
        Self::acquire_while(game, |_| true)
    }
    pub fn acquire_while(
        game: &Catalog,
        mut report: impl FnMut(CheckProgress) -> bool,
    ) -> Result<Self> {
        let install = &game.install;
        let root = open_root(&install.root)?;
        install.check_root(&root)?;
        let (exe, id) = open_exe(&root, &install.executable)?;
        ensure!(id == install.executable_id, "game EXE changed");
        exe.try_lock().context("game already borrowed")?;
        ensure!(
            directory_id(root.symlink_metadata(&install.data_name)?)? == install.data_id,
            "AdvData changed"
        );
        let data = root.open_dir(&install.data_name)?;
        install.check_data(&data)?;
        let mut folders: HashSet<_> = game
            .files
            .iter()
            .flat_map(|item| Path::new(&item.source).ancestors().skip(1))
            .collect();
        let mut progress = CheckProgress {
            files: game.files.len() + 1,
            folders: folders.len(),
            checked_files: 1,
            ..Default::default()
        };
        let mut script = None;
        for (index, item) in game.files.iter().enumerate() {
            if index % 128 == 0 {
                ensure!(report(progress), "borrow cancelled");
            }
            ensure!(
                item.identity.0 == install.data_id.0,
                "asset on another filesystem"
            );
            let file = Catalog::open_entry(&root, item)?;
            for dir in Path::new(&item.source).ancestors().skip(1) {
                folders.remove(dir);
            }
            progress.checked_folders = progress.folders - folders.len();
            progress.checked_files += 1;
            if index == game.main_index {
                let main = file.into_std();
                main.try_lock().context("entry script already borrowed")?;
                script = Some(main);
            }
        }
        let script = script.context("missing entry script")?;
        ensure!(report(progress), "borrow cancelled");
        Ok(Self {
            _exe: exe,
            _script: script,
            root,
            entries: game.files.clone(),
        })
    }

    pub fn count(&self) -> usize {
        3
    }

    pub fn read(&self, id: usize, block: u64) -> Result<Vec<u8>> {
        let entry = self.entries.get(id).context("unknown asset")?;
        let offset = block.checked_mul(BLOCK as u64).context("bad offset")?;
        ensure!(offset < entry.len, "out of range");
        let mut bytes = vec![0; (entry.len - offset).min(BLOCK as u64) as usize];
        let mut file = Catalog::open_entry(&self.root, entry)?;
        file.seek(SeekFrom::Start(offset))?;
        file.read_exact(&mut bytes)?;
        let after = file.metadata()?;
        ensure!(
            after.nlink() == 1 && after.len() == entry.len && after.modified()? == entry.stamp,
            "asset changed"
        );
        Ok(bytes)
    }
}
