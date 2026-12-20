use crate::media::{Cmd, Source};
use crate::yandex_protocol::{self as protocol, Command, State, Update};
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

pub const ID: u64 = 0;
static NEXT_COMMAND: AtomicU64 = AtomicU64::new(0);

fn read() -> Option<(PathBuf, State)> {
    let directory = protocol::directory().ok()?;
    let file = std::fs::File::open(directory.join("state.json")).ok()?;
    let elapsed = file.metadata().ok()?.modified().ok()?.elapsed().ok()?;
    if elapsed.as_secs() >= 4 {
        return None;
    }
    let update: Update = serde_json::from_reader(file).ok()?;
    Some((directory, update.state?))
}

pub fn source() -> Option<Source> {
    let (_, state) = read()?;
    Some(Source {
        id: ID,
        app: "Яндекс Музыка".into(),
        title: state.title,
        artist: state.artist,
        playing: state.playing,
    })
}

pub fn send(cmd: Cmd) -> std::io::Result<()> {
    let Some((directory, state)) = read() else {
        return Ok(());
    };
    let action = match cmd {
        Cmd::Prev => "prev",
        Cmd::Next => "next",
        Cmd::Toggle => "toggle",
    };
    let sent_at = protocol::timestamp();
    let sequence = NEXT_COMMAND.fetch_add(1, Ordering::Relaxed);
    let command = Command {
        tab: state.tab,
        action: action.into(),
        sent_at,
    };
    let path = directory.join(format!(
        "command-{sent_at:016}-{:010}-{sequence:020}.json",
        std::process::id()
    ));
    protocol::publish(&path, &serde_json::to_vec(&command)?)
}
