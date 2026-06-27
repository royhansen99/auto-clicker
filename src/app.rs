use std::env;
use std::fs;
use std::fs::File;
use std::io::Write;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::sync::atomic::{AtomicBool, AtomicU8, AtomicU64, Ordering};

pub struct App {
    pub mode: Arc<AtomicU8>,
    pub speed: Arc<AtomicU8>,
    pub hotkey_timeout: Arc<AtomicU64>,
    pub fade_timeout: Arc<AtomicU64>,
    pub hotkey_serialized: Arc<Mutex<String>>,
    pub bind_hotkey: Arc<AtomicBool>,
    pub bind_str: Arc<Mutex<String>>,
}

const SAVE_VERSION: &str = "v1";

fn defaults() -> (u8, u8, u64, u64) {
    (0, 1, 300, 500)
}

impl App {
    pub fn new() -> App {
        let (mode, speed, caps, fade) = defaults();
        App {
            mode: Arc::new(AtomicU8::new(mode)),
            speed: Arc::new(AtomicU8::new(speed)),
            hotkey_timeout: Arc::new(AtomicU64::new(caps)),
            fade_timeout: Arc::new(AtomicU64::new(fade)),
            hotkey_serialized: Arc::new(Mutex::new(String::new())),
            bind_hotkey: Arc::new(AtomicBool::new(false)),
            bind_str: Arc::new(Mutex::new(String::new())),
        }
    }

    pub fn load(&self) {
        let path = get_save_path(false);

        if !path.exists() { return }

        let file = get_save_file(&path);        

        if !file.exists() { return }

        let contents = fs::read_to_string(&file).unwrap();

        if let Some(first_line) = contents.lines().next() {
            let parts: Vec<&str> = first_line.split(';').collect();
            
            if parts.len() == 6 && parts[0] == SAVE_VERSION {
                self.mode.store(parts[1].parse().unwrap(), Ordering::Relaxed);
                self.speed.store(parts[2].parse().unwrap(), Ordering::Relaxed);
                self.hotkey_timeout.store(parts[3].parse().unwrap(), Ordering::Relaxed);
                self.fade_timeout.store(parts[4].parse().unwrap(), Ordering::Relaxed);
                *self.hotkey_serialized.lock().unwrap() = parts[5].parse().unwrap();
            }
        }
    }

    pub fn save(&self) {
        let path = get_save_path(true);

        let mut file = File::create(&get_save_file(&path)).unwrap();

        let mode = self.mode.load(Ordering::Relaxed).to_string();
        let speed = self.speed.load(Ordering::Relaxed).to_string();
        let caps_timeout = self.hotkey_timeout.load(Ordering::Relaxed).to_string();
        let fade_timeout = self.fade_timeout.load(Ordering::Relaxed).to_string();
        let hotkey_serialized = self.hotkey_serialized.lock().unwrap().clone();

        let _ = writeln!(
            file,
            "{SAVE_VERSION};{mode};{speed};{caps_timeout};{fade_timeout};{hotkey_serialized}"
        );
    }

    pub fn reset(&self) {
        let (mode, speed, caps, fade) = defaults();

        self.mode.store(mode, Ordering::Relaxed);
        self.speed.store(speed, Ordering::Relaxed);
        self.hotkey_timeout.store(caps, Ordering::Relaxed);
        self.fade_timeout.store(fade, Ordering::Relaxed);

        self.save();
    }

    pub fn set_mode(&self, mode: u8) {
        self.mode.store(mode, Ordering::Relaxed);
        self.save();
    }

    pub fn set_speed(&self, speed: u8) {
        self.speed.store(speed, Ordering::Relaxed);
        self.save();
    }

    pub fn set_hotkey_timeout(&self, caps_timeout: u64) {
        self.hotkey_timeout.store(caps_timeout, Ordering::Relaxed);
        self.save();
    }

    pub fn set_fade_timeout(&self, fade_timeout: u64) {
        self.fade_timeout.store(fade_timeout, Ordering::Relaxed);
        self.save();
    }

    pub fn set_hotkey_serialized(&self, serialized: &String) {
        *self.hotkey_serialized.lock().unwrap() =
            String::from(serialized);

        self.save();
    }
}

fn get_save_path(create: bool) -> PathBuf {
    if cfg!(debug_assertions) { return PathBuf::from(".") }

    let mut path = match env::var_os("APPDATA") {
        Some(config_dir) => PathBuf::from(config_dir),
        None => PathBuf::from(".")
    };

    path.push("auto-clicker");

    if create && !path.exists() {
        fs::create_dir(&path).unwrap();
    }

    path
}

fn get_save_file(path: &PathBuf) -> PathBuf {
    let mut _path = path.clone();

    _path.push("settings.csv");

    _path
}

#[derive(PartialEq, Copy, Clone)]
#[repr(u8)]
pub enum Speed {
    Normal,
    Fast,
    Faster,
    Ultra
}

#[derive(PartialEq, Copy, Clone)]
#[repr(u8)]
pub enum Mode {
    ClickBoost,
    AutoClick
}

pub fn mode_to_enum(mode: u8) -> Mode {
    match mode {
        0 => Mode::ClickBoost,
        _ => Mode::AutoClick
    }
}

pub fn mode_is_click_boost(mode: u8) -> bool {
    mode_to_enum(mode) == Mode::ClickBoost
}

pub fn mode_is_auto_click(mode: u8) -> bool {
    mode_to_enum(mode) == Mode::AutoClick
}

pub fn get_speed(speed: u8) -> Speed {
    match speed {
        1 => Speed::Fast,
        2 => Speed::Faster,
        3 => Speed::Ultra,
        _ => Speed::Normal
    }
}
