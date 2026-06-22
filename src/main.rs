#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::{thread};
use std::sync::{Arc};
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicU8};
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

    let exit = Arc::new(AtomicBool::new(false));
    let menu_context = menu::create_context();

    {
        let _mode = mode.clone();
        let menu_context_clone = menu_context.clone();
        let timeout = caps_timeout.clone();
        let fade = fade_timeout.clone();
        let _exit = exit.clone();
        let speed_clone = speed.clone();

        thread::spawn(move || {
            click::bind_and_click(_mode, timeout, fade, _exit, speed_clone,
                menu_context_clone);
        });
    }

    let app = menu::MenuUI::new(mode.clone(), speed.clone(),
        caps_timeout.clone(), fade_timeout.clone(), exit.clone());

    menu::run(menu_context, app);
}
