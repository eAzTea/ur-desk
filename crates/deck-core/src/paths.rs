use std::path::PathBuf;

/// Location of all persisted data (config, devices, backups, images, logs).
#[derive(Debug, Clone)]
pub struct DataDir {
    root: PathBuf,
}

impl DataDir {
    pub fn new(root: impl Into<PathBuf>) -> std::io::Result<Self> {
        let root = root.into();
        std::fs::create_dir_all(&root)?;
        Ok(Self { root })
    }

    /// `%APPDATA%\<brand name>`.
    pub fn default_location() -> std::io::Result<Self> {
        let base = std::env::var_os("APPDATA")
            .map(PathBuf::from)
            .or_else(|| std::env::var_os("USERPROFILE").map(PathBuf::from))
            .unwrap_or_else(std::env::temp_dir);
        Self::new(base.join(crate::brand::NAME))
    }

    pub fn root(&self) -> &PathBuf {
        &self.root
    }
    pub fn config_file(&self) -> PathBuf {
        self.root.join("config.json")
    }
    pub fn devices_file(&self) -> PathBuf {
        self.root.join("devices.json")
    }
    pub fn backups_dir(&self) -> PathBuf {
        self.root.join("backups")
    }
    pub fn logs_dir(&self) -> PathBuf {
        self.root.join("logs")
    }
    pub fn images_dir(&self) -> PathBuf {
        self.root.join("images")
    }
}
