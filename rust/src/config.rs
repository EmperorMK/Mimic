use std::env;
use std::path::{Path, PathBuf};

use anyhow::{Context, bail};

/// Mirrors the Python scripts: an explicit override first, then the big-disk
/// location, then the small-disk fallback.
pub struct Config {
    pub api_id: i32,
    pub api_hash: String,
    pub session_path: PathBuf,
    dir: PathBuf,
}

impl Config {
    pub fn resolve() -> anyhow::Result<Self> {
        let dir = match env::var("TG_CONFIG_DIR") {
            Ok(d) if !d.is_empty() => PathBuf::from(d),
            _ => {
                let big = Path::new("/home/assistant/.config/telegram");
                let small = Path::new("/workspace/.config/telegram");
                if big.is_dir() {
                    big.to_path_buf()
                } else if small.is_dir() {
                    small.to_path_buf()
                } else {
                    PathBuf::from(env::var("HOME").unwrap_or_else(|_| ".".into()))
                        .join(".config/telegram")
                }
            }
        };

        let api_id: i32 = std::fs::read_to_string(dir.join("api_id"))
            .with_context(|| format!("reading {}/api_id", dir.display()))?
            .trim()
            .parse()
            .context("api_id is not a number")?;
        let api_hash = std::fs::read_to_string(dir.join("api_hash"))
            .with_context(|| format!("reading {}/api_hash", dir.display()))?
            .trim()
            .to_string();
        let session_path = dir.join("mimic.session");

        Ok(Self {
            api_id,
            api_hash,
            session_path,
            dir,
        })
    }

    /// Phone number for the login flow: `TG_PHONE`, or a `phone` file next to
    /// api_id/api_hash. Never hardcoded.
    pub fn phone(&self) -> anyhow::Result<String> {
        if let Ok(p) = env::var("TG_PHONE") {
            if !p.is_empty() {
                return Ok(p);
            }
        }
        if let Ok(p) = std::fs::read_to_string(self.dir.join("phone")) {
            let p = p.trim();
            if !p.is_empty() {
                return Ok(p.to_string());
            }
        }
        bail!("no phone number: set TG_PHONE or write it to {}/phone", self.dir.display())
    }
}
