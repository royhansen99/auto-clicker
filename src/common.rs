use rand::Rng;
use std::{time::SystemTime, time::UNIX_EPOCH};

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

// Get random number to match it to a random interval (makes it harder for anti-cheats to detect)
pub fn get_rands(speed: u8) -> u64 {
    let random = rand::thread_rng().gen_range(1..10);
    let _speed: f32 = match get_speed(speed) {
        Speed::Normal => 1.5, // 45 clicks/sec
        Speed::Fast => 1.0, // 62 clicks/sec
        Speed::Faster => 0.7, // 88 clicks/sec 
        Speed::Ultra => 0.5  // 130 clicks/Sec
    };

    let num = match random {
        // 1 => 27,
        // 2 => 25,
        // 3 => 34,
        // 4 => 23,
        // 5 => 20,
        // 6 => 30,
        // 7 => 32,
        // 8 => 21,
        // 9 => 29,
        // _ => 31 
        1 => 17,
        2 => 15,
        3 => 14,
        4 => 13,
        5 => 10,
        6 => 19,
        7 => 12,
        8 => 11,
        9 => 19,
        _ => 11 
    };

    (num as f32 * _speed) as u64
}

pub fn get_now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_millis() as u64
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
