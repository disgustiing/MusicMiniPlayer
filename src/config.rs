use std::fs;
use std::path::PathBuf;
use std::str::FromStr;

use global_hotkey::hotkey::{Code, HotKey, Modifiers};
use serde::{Deserialize, Serialize};

/// Настройки из config.json (лежит рядом с exe).
#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(default)]
pub struct Config {
    /// Горячая клавиша показать/скрыть, например "Ctrl+Alt+M".
    pub hotkey: String,
    /// Непрозрачность фона плашки: 0.1 .. 1.0.
    pub opacity: f32,
    /// Держать плашку поверх всех окон.
    pub always_on_top: bool,
    /// Запускаться сразу скрытой.
    pub hide_on_start: bool,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            hotkey: "Ctrl+Alt+M".to_string(),
            opacity: 0.72,
            always_on_top: true,
            hide_on_start: false,
        }
    }
}

/// Сохранённая позиция окна (state.json).
#[derive(Serialize, Deserialize, Clone, Debug, Default)]
#[serde(default)]
pub struct State {
    pub x: Option<i32>,
    pub y: Option<i32>,
}

pub fn exe_dir() -> PathBuf {
    std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(PathBuf::from))
        .unwrap_or_else(|| PathBuf::from("."))
}

pub fn load_config() -> Config {
    let path = exe_dir().join("config.json");
    if !path.exists() {
        let cfg = Config::default();
        if let Ok(s) = serde_json::to_string_pretty(&cfg) {
            let _ = fs::write(&path, s);
        }
        return cfg;
    }
    match fs::read_to_string(&path)
        .map_err(|e| e.to_string())
        .and_then(|s| serde_json::from_str::<Config>(&s).map_err(|e| e.to_string()))
    {
        Ok(mut cfg) => {
            cfg.opacity = cfg.opacity.clamp(0.1, 1.0);
            cfg
        }
        Err(e) => {
            eprintln!("config.json: {e}; используются значения по умолчанию");
            Config::default()
        }
    }
}

pub fn load_state() -> State {
    let path = exe_dir().join("state.json");
    fs::read_to_string(&path)
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

pub fn save_state(state: &State) {
    let path = exe_dir().join("state.json");
    if let Ok(s) = serde_json::to_string(state) {
        let _ = fs::write(&path, s);
    }
}

/// "Ctrl+Alt+M" -> HotKey. Понимает Ctrl/Alt/Shift/Win + букву, цифру, F1-F24,
/// а также имена вроде Space, Enter, MediaNextTrack.
pub fn parse_hotkey(s: &str) -> Option<HotKey> {
    let parts: Vec<&str> = s.split('+').map(str::trim).filter(|p| !p.is_empty()).collect();
    let (key_name, mod_names) = parts.split_last()?;
    let mut mods = Modifiers::empty();
    for m in mod_names {
        match m.to_ascii_lowercase().as_str() {
            "ctrl" | "control" => mods |= Modifiers::CONTROL,
            "alt" => mods |= Modifiers::ALT,
            "shift" => mods |= Modifiers::SHIFT,
            "win" | "super" | "meta" => mods |= Modifiers::META,
            _ => return None,
        }
    }
    let code = parse_code(key_name)?;
    Some(HotKey::new(if mods.is_empty() { None } else { Some(mods) }, code))
}

fn parse_code(name: &str) -> Option<Code> {
    let up = name.to_ascii_uppercase();
    let named: &str = match up.as_str() {
        "SPACE" => "Space",
        "ENTER" | "RETURN" => "Enter",
        "TAB" => "Tab",
        "BACKSPACE" => "Backspace",
        "INSERT" | "INS" => "Insert",
        "DELETE" | "DEL" => "Delete",
        "HOME" => "Home",
        "END" => "End",
        "PAGEUP" | "PGUP" => "PageUp",
        "PAGEDOWN" | "PGDN" => "PageDown",
        "UP" | "ARROWUP" => "ArrowUp",
        "DOWN" | "ARROWDOWN" => "ArrowDown",
        "LEFT" | "ARROWLEFT" => "ArrowLeft",
        "RIGHT" | "ARROWRIGHT" => "ArrowRight",
        "PAUSE" => "Pause",
        "PRINTSCREEN" => "PrintScreen",
        "SCROLLLOCK" => "ScrollLock",
        "NUMLOCK" => "NumLock",
        "CAPSLOCK" => "CapsLock",
        "MEDIANEXT" | "MEDIANEXTTRACK" | "NEXTTRACK" => "MediaTrackNext",
        "MEDIAPREV" | "MEDIAPREVIOUSTRACK" | "PREVTRACK" => "MediaTrackPrevious",
        "MEDIAPLAYPAUSE" | "PLAYPAUSE" => "MediaPlayPause",
        "MEDIASTOP" => "MediaStop",
        "MINUS" => "Minus",
        "EQUAL" | "PLUS" => "Equal",
        "COMMA" => "Comma",
        "PERIOD" => "Period",
        "SLASH" => "Slash",
        "BACKQUOTE" | "TILDE" => "Backquote",
        "BRACKETLEFT" => "BracketLeft",
        "BRACKETRIGHT" => "BracketRight",
        "SEMICOLON" => "Semicolon",
        "QUOTE" => "Quote",
        "BACKSLASH" => "Backslash",
        _ => "",
    };
    if !named.is_empty() {
        return Code::from_str(named).ok();
    }

    let mut chars = up.chars();
    let c = chars.next()?;
    if chars.next().is_none() {
        if c.is_ascii_alphabetic() {
            return Code::from_str(&format!("Key{c}")).ok();
        }
        if c.is_ascii_digit() {
            return Code::from_str(&format!("Digit{c}")).ok();
        }
        return None;
    }
    if let Some(num) = up.strip_prefix('F') {
        if let Ok(n) = num.parse::<u8>() {
            if (1..=24).contains(&n) {
                return Code::from_str(&format!("F{n}")).ok();
            }
        }
    }
    // На случай записи напрямую в формате keyboard-types: "KeyM", "MediaTrackNext".
    Code::from_str(name).ok()
}
