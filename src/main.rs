#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::{thread};
use std::sync::{Arc};
use std::sync::atomic::{AtomicU64, AtomicU8, AtomicBool};
mod common;
mod menu;
mod click;
mod save;

fn main() { 
    let (ok, load_mode, load_speed, load_caps, load_fade) = save::load();
    let (default_mode, default_speed, default_caps, default_fade) = save::defaults();

    let mode = Arc::new(AtomicU8::new(if ok { load_mode } else { default_mode }));
    let speed = Arc::new(AtomicU8::new(if ok { load_speed } else { default_speed }));
    let caps_timeout = Arc::new(AtomicU64::new(if ok { load_caps } else { default_caps }));
    let fade_timeout = Arc::new(AtomicU64::new(if ok { load_fade } else { default_fade }));
    let bind_trigger = Arc::new(AtomicBool::new(false));

    {
        let mode_clone = mode.clone();
        let timeout = caps_timeout.clone();
        let fade = fade_timeout.clone();
        let speed_clone = speed.clone();
        let bind_trigger_clone = bind_trigger.clone();

        thread::spawn(move || {
            click::init(
                mode_clone, timeout, fade, speed_clone,
                bind_trigger_clone
            );
        });
    }

    {
        let app = menu::MenuUI::new(mode.clone(), speed.clone(),
            caps_timeout.clone(), fade_timeout.clone());

        let menu_context = menu::create_context();
        menu::run(menu_context, app);
    }
}
