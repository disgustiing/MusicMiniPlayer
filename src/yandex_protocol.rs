use serde::{Deserialize, Serialize};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Serialize, Deserialize)]
pub struct State {
    pub tab: u64,
    pub title: String,
    pub artist: String,
    pub playing: bool,
}

#[derive(Serialize, Deserialize)]
pub struct Update {
    pub state: Option<State>,
}

#[derive(Serialize, Deserialize)]
pub struct Command {
    pub tab: u64,
    pub action: String,
    pub sent_at: u64,
}

pub fn directory() -> io::Result<PathBuf> {
    let path = PathBuf::from(
        std::env::var_os("LOCALAPPDATA").ok_or_else(|| io::Error::other("LOCALAPPDATA missing"))?,
    )
    .join("MusicMiniPlayer")
    .join("firefox");
    fs::create_dir_all(&path)?;
    Ok(path)
}

pub fn timestamp() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as u64
}

pub fn publish(path: &Path, data: &[u8]) -> io::Result<()> {
    let temp = path.with_extension(format!("{}.tmp", std::process::id()));
    fs::write(&temp, data)?;
    fs::rename(temp, path)
}
