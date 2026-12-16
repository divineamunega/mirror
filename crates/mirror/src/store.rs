//! Remembers what was live and which outputs were on, so a crash or restart
//! mid-service comes back showing the same thing in the same places.

use std::fs;
use std::io::Write as _;
use std::path::{Path, PathBuf};

use mirror_core::history::History;
use mirror_core::live::Live;
use mirror_core::setup::Setup;
use serde::{Deserialize, Serialize};

/// What survives a restart.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Saved {
    pub live: Live,
    /// Saves from before outputs could be switched have none: all on.
    #[serde(default)]
    pub setup: Setup,
    /// The Bible version the operator last chose.
    pub version: Option<String>,
    /// Saves from before history have none.
    #[serde(default)]
    pub history: History,
}

#[derive(Debug, thiserror::Error)]
#[error("can't save to {path}: {source}")]
pub struct SaveError {
    path: PathBuf,
    source: std::io::Error,
}

/// A JSON file written atomically: a crash mid-write leaves the previous save.
#[derive(Debug)]
pub struct Store {
    path: PathBuf,
}

impl Store {
    #[must_use]
    pub fn new(path: PathBuf) -> Self {
        Self { path }
    }

    #[must_use]
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// The last save. A missing file is a first run; an unreadable one is
    /// moved aside (so it can be inspected) and Mirror starts fresh.
    pub fn load(&self) -> Saved {
        let text = match fs::read_to_string(&self.path) {
            Ok(text) => text,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Saved::default(),
            Err(error) => {
                tracing::warn!(path = %self.path.display(), %error, "can't read the saved state");
                return Saved::default();
            }
        };
        serde_json::from_str(&text).unwrap_or_else(|error| {
            let aside = self.path.with_extension("json.unreadable");
            tracing::warn!(path = %self.path.display(), %error, "saved state is unreadable; moved aside");
            if let Err(error) = fs::rename(&self.path, &aside) {
                tracing::warn!(%error, "can't move the unreadable state aside");
            }
            Saved::default()
        })
    }

    pub fn save(&self, saved: &Saved) -> Result<(), SaveError> {
        self.write(saved).map_err(|source| SaveError {
            path: self.path.clone(),
            source,
        })
    }

    fn write(&self, saved: &Saved) -> std::io::Result<()> {
        if let Some(folder) = self.path.parent() {
            fs::create_dir_all(folder)?;
        }
        let json = serde_json::to_vec_pretty(saved).map_err(std::io::Error::other)?;
        let temporary = self.path.with_extension("json.tmp");
        let mut file = fs::File::create(&temporary)?;
        file.write_all(&json)?;
        file.sync_all()?;
        drop(file);
        fs::rename(&temporary, &self.path)
    }
}
