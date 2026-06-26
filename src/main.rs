#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::{thread};
use std::sync::{Arc, mpsc, Mutex};
use std::sync::atomic::{AtomicU64, AtomicU8, AtomicBool};
use rdev::{Event};
mod common;
mod click;
mod save;
mod menu;

fn main() { 
    let (ok, load_mode, load_speed, load_caps, load_fade) = save::load();
    let (default_mode, default_speed, default_caps, default_fade) = save::defaults();

    let mode = Arc::new(AtomicU8::new(if ok { load_mode } else { default_mode }));
    let speed = Arc::new(AtomicU8::new(if ok { load_speed } else { default_speed }));
    let caps_timeout = Arc::new(AtomicU64::new(if ok { load_caps } else { default_caps }));
    let fade_timeout = Arc::new(AtomicU64::new(if ok { load_fade } else { default_fade }));
    let bind_trigger = Arc::new(AtomicBool::new(false));
    let bind_str = Arc::new(Mutex::new(String::new()));

    let (ui_queue_tx, ui_queue_rx) = mpsc::channel::<Event>();

    {
        let mode_clone = mode.clone();
        let timeout = caps_timeout.clone();
        let fade = fade_timeout.clone();
        let speed_clone = speed.clone();
        let bind_trigger_clone = bind_trigger.clone();
        let bind_str_clone = bind_str.clone();

        thread::spawn(move || {
            click::init(
                mode_clone, timeout, fade, speed_clone,
                bind_trigger_clone, bind_str_clone, ui_queue_rx
            );
        });
    }

    {
        menu::start(
            mode, speed, caps_timeout,
            fade_timeout, bind_trigger, bind_str, ui_queue_tx
        );
    }
}
