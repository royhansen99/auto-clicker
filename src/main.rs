#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::{thread};
use std::sync::{Arc, mpsc};
use rdev::{Event};
mod click;
mod app;
mod window_creator;
mod menu;
mod key_serializer;

fn main() { 
    let app = Arc::new(app::App::new());
    app.load();

    let (ui_queue_tx, ui_queue_rx) = mpsc::channel::<Event>();

    {
        let app_ref = app.clone();
        thread::spawn(|| { click::init(app_ref, ui_queue_rx) });
    }

    menu::init(app, ui_queue_tx);
}
