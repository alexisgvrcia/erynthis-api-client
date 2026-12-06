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
        let use_default = override_dir.is_none();
        let dir = match override_dir {
            Some(dir) => PathBuf::from(dir),
            None => ProjectDirs::from("com", "api", "Erynthis")
                .context("Could not locate the application data directory")?
                .data_local_dir()
                .to_owned(),
        };
        Self::open_in(&dir, use_default)
    }

    fn open_in(dir: &Path, import: bool) -> Result<(Self, Workspace)> {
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
            Err(error) if error.kind() == io::ErrorKind::NotFound => {
                #[cfg(target_os = "macos")]
                if import && let Some(workspace) = legacy::load()? {
                    write_workspace(&path, &workspace)
                        .context("Could not save the imported workspace")?;
                    return Ok((
                        Self {
                            path,
                            _lock: lock,
                            saved_revision: Mutex::new(0),
                        },
                        workspace,
                    ));
                }
                let _ = import;
                Workspace::default()
            }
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

#[cfg(target_os = "macos")]
mod legacy {
    use std::time::SystemTime;

    use rusqlite::{Connection, OpenFlags, types::ValueRef};
    use serde_json::{Map, Value};

    use super::*;

    pub fn load() -> Result<Option<Workspace>> {
        let Some(home) = env::home_dir() else {
            return Ok(None);
        };
        let webkit = home.join("Library/WebKit");
        let mut paths = Vec::new();
        for id in ["erynthis-api-client", "com.api.erynthis"] {
            collect_databases(&webkit.join(id).join("WebsiteData"), 5, &mut paths)?;
        }
        paths.sort_by_key(|path| {
            let wal = path.with_file_name(format!(
                "{}-wal",
                path.file_name().unwrap_or_default().to_string_lossy()
            ));
            std::cmp::Reverse(
                [path.as_path(), &wal]
                    .into_iter()
                    .filter_map(|path| fs::metadata(path).and_then(|meta| meta.modified()).ok())
                    .max()
                    .unwrap_or(SystemTime::UNIX_EPOCH),
            )
        });
        let mut error = None;
        for path in paths {
            match read_database(&path) {
                Ok(Some(workspace)) => return Ok(Some(workspace)),
                Ok(None) => {}
                Err(cause) => error = Some(cause),
            }
        }
        match error {
            Some(error) => Err(error).context("Could not import the previous Erynthis workspace"),
            None => Ok(None),
        }
    }

    fn collect_databases(dir: &Path, depth: usize, paths: &mut Vec<PathBuf>) -> io::Result<()> {
        let entries = match fs::read_dir(dir) {
            Ok(entries) => entries,
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(()),
            Err(error) => return Err(error),
        };
        for entry in entries {
            let entry = entry?;
            let kind = entry.file_type()?;
            if kind.is_dir() && depth > 0 {
                collect_databases(&entry.path(), depth - 1, paths)?;
            } else if kind.is_file()
                && (entry.file_name() == "localstorage.sqlite3"
                    || entry
                        .path()
                        .extension()
                        .is_some_and(|ext| ext == "localstorage"))
            {
                paths.push(entry.path());
            }
        }
        Ok(())
    }

    fn read_database(path: &Path) -> Result<Option<Workspace>> {
        let conn = Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_ONLY)?;
        let mut query = conn.prepare(
            "SELECT value FROM ItemTable WHERE key IN ('http-store', 'environment-store', 'ui-store')",
        )?;
        let mut rows = query.query([])?;
        let mut state = Map::new();
        while let Some(row) = rows.next()? {
            let value = match row.get_ref(0)? {
                ValueRef::Blob(bytes) if bytes.starts_with(b"{\0") => {
                    let (text, malformed) =
                        encoding_rs::UTF_16LE.decode_without_bom_handling(bytes);
                    anyhow::ensure!(!malformed, "Invalid text in the previous workspace");
                    serde_json::from_str::<Value>(&text)?
                }
                ValueRef::Text(bytes) | ValueRef::Blob(bytes) => serde_json::from_slice(bytes)?,
                _ => continue,
            };
            if let Some(stored) = value.get("state").and_then(Value::as_object) {
                state.extend(stored.clone());
            }
        }
        if state.is_empty() {
            return Ok(None);
        }
        let mut workspace: Workspace = serde_json::from_value(Value::Object(state))?;
        for item in &mut workspace.requests {
            // The old editor wrote the Params table into the URL. Remove its
            // copy only if it matches, so manually entered query strings survive.
            let request = &mut item.request;
            crate::http::remove_legacy_auth_copy(request);
            if request.body_type == crate::workspace::BodyType::Binary && !request.body.is_empty() {
                request.binary_base64 = Some(std::mem::take(&mut request.body));
            }
            let Some((base, query)) = request.url.split_once('?') else {
                continue;
            };
            let (query, fragment) = query
                .split_once('#')
                .map_or((query, ""), |(query, fragment)| (query, fragment));
            let mut params = request
                .params
                .iter()
                .filter(|row| {
                    row.enabled && !row.key.trim().is_empty() && !row.value.trim().is_empty()
                })
                .peekable();
            if params.peek().is_some()
                && url::form_urlencoded::parse(query.as_bytes())
                    .eq(params.map(|row| (row.key.as_str().into(), row.value.as_str().into())))
            {
                request.url = if fragment.is_empty() {
                    base.to_owned()
                } else {
                    format!("{base}#{fragment}")
                };
            }
        }
        Ok(Some(workspace))
    }

    #[cfg(test)]
    #[test]
    fn imports_utf16_workspace_and_separates_legacy_url_params() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("localstorage.sqlite3");
        let conn = Connection::open(&path).unwrap();
        conn.execute(
            "CREATE TABLE ItemTable (key TEXT PRIMARY KEY, value BLOB NOT NULL)",
            [],
        )
        .unwrap();
        let json = serde_json::json!({
            "state": {
                "activeRequestId": "request-1",
                "requests": [{
                    "id": "request-1",
                    "name": "Petición",
                    "request": {
                        "url": "https://example.com?name=Jos%C3%A9#section",
                        "params": [{"id": "p", "key": "name", "value": "José", "enabled": true}]
                    },
                    "responses": [{
                        "id": "result", "timestamp": 1,
                        "response": {
                            "status": 200, "status_text": "OK", "headers": {"Content-Type": "text/plain"},
                            "body": "Hola", "body_pretty": "Hola", "response_time": 1
                        }
                    }]
                }]
            },
            "version": 0
        });
        let bytes: Vec<_> = json
            .to_string()
            .encode_utf16()
            .flat_map(u16::to_le_bytes)
            .collect();
        conn.execute("INSERT INTO ItemTable VALUES ('http-store', ?1)", [&bytes])
            .unwrap();
        let imported = read_database(&path).unwrap().unwrap();
        let request = imported.active_request().unwrap();
        assert_eq!(request.name, "Petición");
        assert_eq!(request.request.url, "https://example.com#section");
        assert_eq!(
            request
                .selected_response()
                .unwrap()
                .response
                .as_ref()
                .unwrap()
                .content_type(),
            "text/plain"
        );
    }
}

#[cfg(test)]
#[test]
fn saves_atomically_and_ignores_an_out_of_order_snapshot() {
    let dir = tempfile::tempdir().unwrap();
    let (storage, mut workspace) = Storage::open_in(dir.path(), false).unwrap();
    assert!(Storage::open_in(dir.path(), false).is_err());
    let request = workspace.create_request(None);
    storage.save(2, &workspace).unwrap();
    storage.save(1, &Workspace::default()).unwrap();
    drop(storage);
    let (_, restored) = Storage::open_in(dir.path(), false).unwrap();
    assert_eq!(restored.active_request_id, Some(request));
}
