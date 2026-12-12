//! Atomic JSON persistence with rotating backups, corruption recovery and schema migrations.

use parking_lot::Mutex;
use serde::de::DeserializeOwned;
use serde::Serialize;
use serde_json::Value;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

const BACKUP_INTERVAL: Duration = Duration::from_secs(10 * 60);
const BACKUPS_KEPT: usize = 20;

/// Migrates a document from schema version `n` to `n + 1`. The slice index is `n - 1`.
pub type Migration = fn(Value) -> Result<Value, String>;

#[derive(Debug, thiserror::Error)]
pub enum LoadError {
    #[error("the file was written by a newer version of the app (schema {found}, supported {supported})")]
    NewerVersion { found: u32, supported: u32 },
    #[error("io error: {0}")]
    Io(#[from] std::io::Error),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LoadStatus {
    /// No file existed; defaults were used.
    Fresh,
    Ok,
    /// The main file was unreadable; an automatic backup was used.
    RecoveredFromBackup,
    /// The main file was unreadable and no usable backup existed; defaults were used.
    Reset,
}

pub fn write_atomic(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    let mut tmp = path.as_os_str().to_owned();
    tmp.push(".tmp");
    let tmp = PathBuf::from(tmp);
    {
        let mut f = fs::File::create(&tmp)?;
        f.write_all(bytes)?;
        f.sync_all()?;
    }
    fs::rename(&tmp, path)
}

pub struct Store {
    path: PathBuf,
    backup_dir: PathBuf,
    last_backup: Mutex<Option<SystemTime>>,
}

impl Store {
    pub fn new(path: PathBuf, backup_dir: PathBuf) -> Self {
        Self { path, backup_dir, last_backup: Mutex::new(None) }
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    fn stem(&self) -> String {
        self.path.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_else(|| "data".into())
    }

    pub fn save<T: Serialize>(&self, value: &T) -> std::io::Result<()> {
        let bytes = serde_json::to_vec_pretty(value).map_err(std::io::Error::other)?;
        self.backup_if_due(false);
        write_atomic(&self.path, &bytes)
    }

    fn backup_if_due(&self, force: bool) {
        if !self.path.exists() {
            return;
        }
        let mut last = self.last_backup.lock();
        let due = force || last.map(|t| t.elapsed().map(|e| e >= BACKUP_INTERVAL).unwrap_or(true)).unwrap_or(true);
        if !due {
            return;
        }
        if fs::create_dir_all(&self.backup_dir).is_err() {
            return;
        }
        let name = format!("{}-{:020}.json", self.stem(), crate::util::now_unix_ms());
        if fs::copy(&self.path, self.backup_dir.join(name)).is_ok() {
            *last = Some(SystemTime::now());
            self.prune();
        }
    }

    fn backups_newest_first(&self) -> Vec<PathBuf> {
        let prefix = format!("{}-", self.stem());
        let mut files: Vec<PathBuf> = fs::read_dir(&self.backup_dir)
            .map(|rd| {
                rd.filter_map(|e| e.ok())
                    .map(|e| e.path())
                    .filter(|p| {
                        p.file_name().map(|n| n.to_string_lossy().starts_with(&prefix)).unwrap_or(false)
                            && p.extension().map(|e| e == "json").unwrap_or(false)
                    })
                    .collect()
            })
            .unwrap_or_default();
        files.sort();
        files.reverse();
        files
    }

    fn prune(&self) {
        for old in self.backups_newest_first().into_iter().skip(BACKUPS_KEPT) {
            let _ = fs::remove_file(old);
        }
    }

    /// Loads, migrates and deserializes the document. A broken main file is quarantined and the newest
    /// usable backup is used instead. A file from a newer app version is never overwritten.
    pub fn load<T: DeserializeOwned>(
        &self,
        current_version: u32,
        migrations: &[Migration],
        default: impl FnOnce() -> T,
    ) -> Result<(T, LoadStatus), LoadError> {
        let main_existed = self.path.exists();
        if main_existed {
            match read_and_parse::<T>(&self.path, current_version, migrations) {
                Ok(v) => return Ok((v, LoadStatus::Ok)),
                Err(ParseFailure::Newer(found)) => {
                    return Err(LoadError::NewerVersion { found, supported: current_version })
                }
                Err(ParseFailure::Broken(reason)) => {
                    tracing::warn!(file = %self.path.display(), %reason, "data file unreadable, trying backups");
                    let quarantine = format!("{}.corrupt-{}", self.path.display(), crate::util::now_unix());
                    let _ = fs::rename(&self.path, quarantine);
                }
            }
            for backup in self.backups_newest_first() {
                match read_and_parse::<T>(&backup, current_version, migrations) {
                    Ok(v) => {
                        tracing::warn!(backup = %backup.display(), "restored data from backup");
                        return Ok((v, LoadStatus::RecoveredFromBackup));
                    }
                    Err(ParseFailure::Newer(found)) => {
                        return Err(LoadError::NewerVersion { found, supported: current_version })
                    }
                    Err(ParseFailure::Broken(_)) => continue,
                }
            }
            return Ok((default(), LoadStatus::Reset));
        }
        Ok((default(), LoadStatus::Fresh))
    }
}

enum ParseFailure {
    Newer(u32),
    Broken(String),
}

fn read_and_parse<T: DeserializeOwned>(
    path: &Path,
    current: u32,
    migrations: &[Migration],
) -> Result<T, ParseFailure> {
    let text = fs::read_to_string(path).map_err(|e| ParseFailure::Broken(e.to_string()))?;
    let value: Value = serde_json::from_str(&text).map_err(|e| ParseFailure::Broken(e.to_string()))?;
    let migrated = migrate(value, current, migrations)?;
    serde_json::from_value(migrated).map_err(|e| ParseFailure::Broken(e.to_string()))
}

fn migrate(mut value: Value, current: u32, migrations: &[Migration]) -> Result<Value, ParseFailure> {
    let mut version = value
        .get("schemaVersion")
        .and_then(Value::as_u64)
        .ok_or_else(|| ParseFailure::Broken("missing schemaVersion".into()))? as u32;
    if version > current {
        return Err(ParseFailure::Newer(version));
    }
    if version == 0 {
        return Err(ParseFailure::Broken("invalid schemaVersion".into()));
    }
    while version < current {
        let step = migrations
            .get((version - 1) as usize)
            .ok_or_else(|| ParseFailure::Broken(format!("no migration from schema {version}")))?;
        value = step(value).map_err(ParseFailure::Broken)?;
        version += 1;
        value["schemaVersion"] = Value::from(version);
    }
    Ok(value)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde::Deserialize;

    #[derive(Debug, Serialize, Deserialize, PartialEq, Clone)]
    #[serde(rename_all = "camelCase")]
    struct Doc {
        schema_version: u32,
        name: String,
    }

    fn doc(name: &str) -> Doc {
        Doc { schema_version: 2, name: name.into() }
    }

    fn v1_to_v2(mut v: Value) -> Result<Value, String> {
        let old = v["title"].take();
        v["name"] = old;
        v.as_object_mut().unwrap().remove("title");
        Ok(v)
    }

    fn store(dir: &Path) -> Store {
        Store::new(dir.join("doc.json"), dir.join("backups"))
    }

    #[test]
    fn missing_file_gives_default() {
        let d = tempfile::tempdir().unwrap();
        let (v, status) = store(d.path()).load(2, &[v1_to_v2], || doc("default")).unwrap();
        assert_eq!(v, doc("default"));
        assert_eq!(status, LoadStatus::Fresh);
    }

    #[test]
    fn save_and_load_roundtrip() {
        let d = tempfile::tempdir().unwrap();
        let s = store(d.path());
        s.save(&doc("a")).unwrap();
        let (v, status) = s.load(2, &[v1_to_v2], || doc("x")).unwrap();
        assert_eq!(v, doc("a"));
        assert_eq!(status, LoadStatus::Ok);
        assert!(!d.path().join("doc.json.tmp").exists());
    }

    #[test]
    fn migrates_old_schema() {
        let d = tempfile::tempdir().unwrap();
        fs::write(d.path().join("doc.json"), r#"{"schemaVersion":1,"title":"old"}"#).unwrap();
        let (v, _) = store(d.path()).load(2, &[v1_to_v2], || doc("x")).unwrap();
        assert_eq!(v, doc("old"));
    }

    #[test]
    fn newer_schema_is_refused_and_not_touched() {
        let d = tempfile::tempdir().unwrap();
        let text = r#"{"schemaVersion":9,"name":"future"}"#;
        fs::write(d.path().join("doc.json"), text).unwrap();
        let err = store(d.path()).load(2, &[v1_to_v2], || doc("x")).unwrap_err();
        assert!(matches!(err, LoadError::NewerVersion { found: 9, supported: 2 }));
        assert_eq!(fs::read_to_string(d.path().join("doc.json")).unwrap(), text);
    }

    #[test]
    fn corrupt_file_recovers_from_backup() {
        let d = tempfile::tempdir().unwrap();
        let s = store(d.path());
        s.save(&doc("good")).unwrap();
        s.backup_if_due(true);
        fs::write(d.path().join("doc.json"), "{ this is not json").unwrap();
        let (v, status) = s.load(2, &[v1_to_v2], || doc("x")).unwrap();
        assert_eq!(v, doc("good"));
        assert_eq!(status, LoadStatus::RecoveredFromBackup);
        let quarantined = fs::read_dir(d.path())
            .unwrap()
            .filter_map(|e| e.ok())
            .any(|e| e.file_name().to_string_lossy().contains(".corrupt-"));
        assert!(quarantined);
    }

    #[test]
    fn corrupt_file_without_backup_resets() {
        let d = tempfile::tempdir().unwrap();
        fs::write(d.path().join("doc.json"), "garbage").unwrap();
        let (v, status) = store(d.path()).load(2, &[v1_to_v2], || doc("fresh")).unwrap();
        assert_eq!(v, doc("fresh"));
        assert_eq!(status, LoadStatus::Reset);
    }

    #[test]
    fn backups_are_pruned() {
        let d = tempfile::tempdir().unwrap();
        let s = store(d.path());
        s.save(&doc("a")).unwrap();
        for _ in 0..(BACKUPS_KEPT + 5) {
            s.backup_if_due(true);
            std::thread::sleep(Duration::from_millis(2));
        }
        assert_eq!(s.backups_newest_first().len(), BACKUPS_KEPT);
    }
}
