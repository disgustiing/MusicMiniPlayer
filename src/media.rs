//! Состояние Яндекс Музыки и команды локальному дополнению Firefox.

use std::sync::mpsc::{channel, Receiver, RecvTimeoutError, Sender};
use std::time::Duration;

use crate::yandex;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Snapshot {
    pub source: Option<Source>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Source {
    pub id: u64,
    pub app: String,
    pub title: String,
    pub artist: String,
    pub playing: bool,
}

#[derive(Clone, Copy, Debug)]
pub enum Cmd {
    Prev,
    Next,
    Toggle,
}

pub fn spawn() -> (Receiver<Snapshot>, Sender<Cmd>) {
    let (snap_tx, snap_rx) = channel();
    let (cmd_tx, cmd_rx) = channel();
    std::thread::Builder::new()
        .name("yandex-music".into())
        .spawn(move || run(snap_tx, cmd_rx))
        .expect("не удалось запустить поток Яндекс Музыки");
    (snap_rx, cmd_tx)
}

fn run(snap_tx: Sender<Snapshot>, cmd_rx: Receiver<Cmd>) {
    let mut last = None;
    loop {
        match cmd_rx.recv_timeout(Duration::from_millis(300)) {
            Ok(cmd) => {
                if let Err(error) = yandex::send(cmd) {
                    eprintln!("Яндекс Музыка: {error}");
                }
            }
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => break,
        }

        let snapshot = Snapshot {
            source: yandex::source(),
        };
        if last.as_ref() != Some(&snapshot) {
            let _ = snap_tx.send(snapshot.clone());
            last = Some(snapshot);
        }
    }
}
