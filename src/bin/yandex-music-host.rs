#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

#[path = "../yandex_protocol.rs"]
mod protocol;

use protocol::{Command, Update};
use std::fs;
use std::io::{self, Read, Write};
use std::process::{Command as ProcessCommand, Stdio};

fn start_player() -> io::Result<()> {
    let exe = std::env::current_exe()?.with_file_name("MusicMiniPlayer.exe");
    ProcessCommand::new(exe)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()?;
    Ok(())
}

fn main() -> io::Result<()> {
    let directory = protocol::directory()?;
    let mut had_source = false;
    let mut input = io::stdin().lock();
    let mut output = io::stdout().lock();
    loop {
        let mut length = [0; 4];
        match input.read_exact(&mut length) {
            Ok(()) => {}
            Err(error) if error.kind() == io::ErrorKind::UnexpectedEof => return Ok(()),
            Err(error) => return Err(error),
        }
        let length = u32::from_le_bytes(length) as usize;
        if length > 16_384 {
            return Err(io::Error::other("native message too large"));
        }
        let mut bytes = vec![0; length];
        input.read_exact(&mut bytes)?;
        let update: Update = serde_json::from_slice(&bytes)?;
        protocol::publish(&directory.join("state.json"), &bytes)?;
        let has_source = update.state.is_some();
        if has_source && !had_source {
            if let Err(error) = start_player() {
                eprintln!("Не удалось запустить MusicMiniPlayer: {error}");
            }
        }
        had_source = has_source;
        let mut pending = fs::read_dir(&directory)?
            .filter_map(Result::ok)
            .map(|entry| entry.path())
            .filter(|path| {
                path.file_name()
                    .and_then(|name| name.to_str())
                    .is_some_and(|name| name.starts_with("command-") && name.ends_with(".json"))
            })
            .collect::<Vec<_>>();
        pending.sort();
        let mut commands = Vec::new();
        for path in pending {
            let Ok(bytes) = fs::read(&path) else { continue };
            if fs::remove_file(&path).is_err() {
                continue;
            }
            let Ok(command) = serde_json::from_slice::<Command>(&bytes) else {
                continue;
            };
            if update
                .state
                .as_ref()
                .is_some_and(|state| state.tab == command.tab)
                && protocol::timestamp()
                    .checked_sub(command.sent_at)
                    .is_some_and(|age| age < 4_000)
            {
                commands.push(command);
            }
        }
        let reply = serde_json::to_vec(&serde_json::json!({ "commands": commands }))?;
        output.write_all(&(reply.len() as u32).to_le_bytes())?;
        output.write_all(&reply)?;
        output.flush()?;
    }
}
