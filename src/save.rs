use std::env;
use std::fs;
use std::fs::File;
use std::io::Write;
use std::path::PathBuf;

pub fn defaults() -> (u8, u8, u64, u64) {
    (0, 1, 300, 500)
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

pub fn load() -> (bool, u8, u8, u64, u64) {
    let path = get_save_path(false);

    if !path.exists() { return (false, 0, 0, 0, 0) }

    let file = get_save_file(&path);        

    if !file.exists() { return (false, 0, 0, 0, 0) }

    let contents = fs::read_to_string(&file).unwrap();

    if let Some(first_line) = contents.lines().next() {
        let parts: Vec<&str> = first_line.split(';').collect();
        
        if parts.len() == 4 {
            let mode: u8 = parts[0].parse().unwrap();
            let speed: u8 = parts[1].parse().unwrap();
            let caps_timeout: u64 = parts[2].parse().unwrap();
            let fade_timeout: u64 = parts[3].parse().unwrap();

            return (true, mode, speed, caps_timeout, fade_timeout);
        }
    }

    return (false, 0, 0, 0, 0)
}

pub fn save(mode: u8, speed: u8, caps_timeout: u64, fade_timeout: u64) {
    let path = get_save_path(true);

    let mut file = File::create(&get_save_file(&path)).unwrap();

    let _mode = mode.to_string();
    let _speed = speed.to_string();
    let _caps_timeout = caps_timeout.to_string();
    let _fade_timeout = fade_timeout.to_string();

    let _ = writeln!(file, "{_mode};{_speed};{_caps_timeout};{_fade_timeout}");
}
