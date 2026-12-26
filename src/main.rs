#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod config;
mod media;
mod yandex;
mod yandex_protocol;

use eframe::egui;
use windows_sys::Win32::Foundation::{CloseHandle, GetLastError, ERROR_ALREADY_EXISTS};
use windows_sys::Win32::System::Threading::CreateMutexW;

struct InstanceGuard(windows_sys::Win32::Foundation::HANDLE);

impl Drop for InstanceGuard {
    fn drop(&mut self) {
        unsafe { CloseHandle(self.0) };
    }
}

fn single_instance() -> Option<InstanceGuard> {
    let name: Vec<u16> = "Local\\MusicMiniPlayer_Yandex"
        .encode_utf16()
        .chain(Some(0))
        .collect();
    let handle = unsafe { CreateMutexW(std::ptr::null(), 0, name.as_ptr()) };
    if handle.is_null() {
        eprintln!(
            "Не удалось создать блокировку MusicMiniPlayer: {}",
            std::io::Error::last_os_error()
        );
        return None;
    }
    if unsafe { GetLastError() } == ERROR_ALREADY_EXISTS {
        unsafe { CloseHandle(handle) };
        return None;
    }
    Some(InstanceGuard(handle))
}

fn main() -> eframe::Result {
    let Some(_instance) = single_instance() else {
        return Ok(());
    };
    let cfg = config::load_config();
    let state = config::load_state();
    let (snap_rx, cmd_tx) = media::spawn();

    let mut viewport = egui::ViewportBuilder::default()
        .with_title("Music Mini Player")
        .with_inner_size([app::WIDTH, app::HEIGHT])
        .with_decorations(false)
        .with_resizable(false)
        .with_transparent(true)
        .with_taskbar(true)
        .with_visible(!cfg.hide_on_start);
    if cfg.always_on_top {
        viewport = viewport.with_always_on_top();
    }
    let has_pos = matches!((state.x, state.y), (Some(_), Some(_)));
    if let (Some(x), Some(y)) = (state.x, state.y) {
        viewport = viewport.with_position([x as f32, y as f32]);
    }

    let options = eframe::NativeOptions {
        viewport,
        centered: !has_pos,
        ..Default::default()
    };

    let cfg_for_app = cfg.clone();
    eframe::run_native(
        "Music Mini Player",
        options,
        Box::new(move |cc| {
            Ok(Box::new(app::MiniPlayerApp::new(
                cc,
                cfg_for_app,
                snap_rx,
                cmd_tx,
            )))
        }),
    )
}
