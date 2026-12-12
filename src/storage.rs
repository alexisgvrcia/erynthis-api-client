use std::{
    env,
    fs::{self, File},
    io::{self, BufReader, BufWriter, Write},
    path::{Path, PathBuf},
    sync::Mutex,
};

use anyhow::{Context as _, Result};
use directories::ProjectDirs;

use crate::workspace::Workspace;

pub struct Storage {
    path: PathBuf,
    _lock: File,
    saved_revision: Mutex<u64>,
}

impl Storage {
    pub fn open() -> Result<(Self, Workspace)> {
        let override_dir = env::var_os("ERYNTHIS_DATA_DIR").filter(|value| !value.is_empty());
        let dir = match override_dir {
            Some(dir) => PathBuf::from(dir),
            None => ProjectDirs::from("com", "api", "Erynthis")
                .context("Could not locate the application data directory")?
                .data_local_dir()
                .to_owned(),
        };
        Self::open_in(&dir)
    }

    fn open_in(dir: &Path) -> Result<(Self, Workspace)> {
        fs::create_dir_all(dir).context("Could not create the workspace directory")?;
        let lock = File::options()
            .write(true)
            .create(true)
            .truncate(false)
            .open(dir.join("workspace.lock"))
            .context("Could not open the workspace lock")?;
        lock.try_lock()
            .context("Could not lock the workspace. Is Erynthis already open?")?;
        let path = dir.join("workspace.json");
        let workspace = match File::open(&path) {
            Ok(file) => serde_json::from_reader(BufReader::new(file))
                .context("Could not read workspace.json; the existing file was preserved")?,
            Err(error) if error.kind() == io::ErrorKind::NotFound => Workspace::default(),
            Err(error) => return Err(error).context("Could not open workspace.json"),
        };
        Ok((
            Self {
                path,
                _lock: lock,
                saved_revision: Mutex::new(0),
            },
            workspace,
        ))
    }

    pub fn save(&self, revision: u64, workspace: &Workspace) -> Result<()> {
        let mut last = self
            .saved_revision
            .lock()
            .expect("workspace write lock poisoned");
        if revision > *last {
            write_workspace(&self.path, workspace).context("Could not save the workspace")?;
            *last = revision;
        }
        Ok(())
    }
}

fn write_workspace(path: &Path, workspace: &Workspace) -> Result<()> {
    let parent = path.parent().context("Workspace path has no directory")?;
    let mut temp = tempfile::NamedTempFile::new_in(parent)?;
    {
        let mut writer = BufWriter::new(temp.as_file_mut());
        serde_json::to_writer(&mut writer, workspace)?;
        writer.flush()?;
    }
    temp.as_file().sync_all()?;
    temp.persist(path)?;
    Ok(())
}

#[cfg(test)]
#[test]
fn saves_atomically_and_ignores_an_out_of_order_snapshot() {
    let dir = tempfile::tempdir().unwrap();
    let (storage, mut workspace) = Storage::open_in(dir.path()).unwrap();
    assert!(workspace.requests.is_empty());
    assert!(Storage::open_in(dir.path()).is_err());
    let request = workspace.create_request(None);
    storage.save(2, &workspace).unwrap();
    storage.save(1, &Workspace::default()).unwrap();
    drop(storage);
    let (_, restored) = Storage::open_in(dir.path()).unwrap();
    assert_eq!(restored.active_request_id, Some(request));
}
