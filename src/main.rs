#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use inputbot::{MouseButton::*, handle_input_events};
use std::{thread, time::Duration, time::SystemTime, time::UNIX_EPOCH};
use inputbot::KeybdKey::{LControlKey, QKey, CapsLockKey, Numrow4Key};
use rand::Rng;
use std::sync::{Arc, Mutex};
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicU8, Ordering};
use eframe::egui;

// Get random number to match it to a random interval (makes it harder for anti-cheats to detect)
fn get_rands(speed: &Arc<AtomicU8>) -> u64 {
    let random = rand::thread_rng().gen_range(1..10);
    let _speed: f32 = match get_speed(&speed) {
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

fn get_now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_millis() as u64
}

fn mode_to_enum(mode: &Arc<AtomicU8>) -> Mode {
    match mode.load(Ordering::Relaxed) {
        0 => Mode::ClickBoost,
        _ => Mode::AutoClick
    }
}

fn mode_is_click_boost(mode: &Arc<AtomicU8>) -> bool {
    mode_to_enum(&mode) == Mode::ClickBoost
}

fn mode_is_auto_click(mode: &Arc<AtomicU8>) -> bool {
    mode_to_enum(&mode) == Mode::AutoClick
}

fn get_speed(speed: &Arc<AtomicU8>) -> Speed {
    match speed.load(Ordering::Relaxed) {
        1 => Speed::Fast,
        2 => Speed::Faster,
        3 => Speed::Ultra,
        _ => Speed::Normal
    }
}

#[derive(PartialEq, Copy, Clone)]
#[repr(u8)]
enum Speed {
    Normal,
    Fast,
    Faster,
    Ultra
}

fn main() { 
    let speed = Arc::new(AtomicU8::new(1));
    let mode = Arc::new(AtomicU8::new(0));
    let caps_timeout = Arc::new(AtomicU64::new(300));
    let fade_timeout = Arc::new(AtomicU64::new(500));
    let exit = Arc::new(AtomicBool::new(false));
    let gui_ctx_slot: Arc<Mutex<Option<egui::Context>>> = Arc::new(Mutex::new(None));

    {
        let _mode = mode.clone();
        let gui_ctx_slot_clone = gui_ctx_slot.clone();
        let timeout = caps_timeout.clone();
        let fade = fade_timeout.clone();
        let _exit = exit.clone();
        let speed_clone = speed.clone();
        thread::spawn(move || {
            bind_and_click(_mode, timeout, fade, _exit, speed_clone, gui_ctx_slot_clone);
        });
    }

    let app = MenuUI::new(mode.clone(), speed.clone(), caps_timeout.clone(), fade_timeout.clone(), exit.clone());
    
    let _ = eframe::run_native(
        "auto-clicker",
        eframe::NativeOptions::default(),
        Box::new(move |cc| {
            egui_extras::install_image_loaders(&cc.egui_ctx);

            if let Ok(mut guard) = gui_ctx_slot.lock() {
                *guard = Some(cc.egui_ctx.clone());
            }

            return Ok(Box::new(app));
        }),
    );
}

fn bind_and_click(
    mode: Arc<AtomicU8>, timeout: Arc<AtomicU64>, fade: Arc<AtomicU64>, exit: Arc<AtomicBool>,
    speed: Arc<AtomicU8>, gui_ctx_slot: Arc<Mutex<Option<egui::Context>>>
) {
    let running = Arc::new(Mutex::new(1));
    let last_click = Arc::new(AtomicU64::new(0));
    let caps_active = Arc::new(AtomicBool::new(false));
    let simulated_click = Arc::new(AtomicBool::new(false));
    
    {
        let caps_clone = caps_active.clone();
        let running_clone = running.clone();
        let mode_clone = mode.clone();
        let speed_clone = speed.clone();
        CapsLockKey.bind(move || {
            if mode_is_click_boost(&mode_clone) {
                caps_clone.store(true, Ordering::Relaxed);

                let timeout = timeout.load(Ordering::Relaxed);            

                // Abort after <timeout> ms if autoclicking hasn't started yet.
                if timeout > 0 {
                    thread::sleep(
                        Duration::from_millis(timeout)
                    );

                    if running_clone.try_lock().is_ok() {
                        caps_clone.store(false, Ordering::Relaxed);
                    }
                }
            } else if mode_is_auto_click(&mode_clone) {
                match running_clone.try_lock() {
                    Ok(_) => {
                        caps_clone.store(true, Ordering::Relaxed);

                        loop {
                            if !caps_clone.load(Ordering::Relaxed) { break; }

                            LeftButton.press();

                            thread::sleep(
                                Duration::from_millis(get_rands(&speed_clone))
                            );

                            LeftButton.release();
                        }
                    },
                    Err(_) => {
                        caps_clone.store(false, Ordering::Relaxed);
                    }
                }
            }
        });
    }

    {
        let caps_clone = caps_active.clone();
        Numrow4Key.bind(move || {
            caps_clone.store(false, Ordering::Relaxed);
        });
    }

    {
        let caps_clone = caps_active.clone();
        let mode_clone = mode.clone();
        let speed_clone = speed.clone();
        LeftButton.bind(move || {
            if !mode_is_click_boost(&mode_clone) { return; }

            if LeftButton.is_pressed() && caps_clone.load(Ordering::Relaxed) {
                match running.try_lock() {
                    Ok(_) => {
                        last_click.store(get_now_ms(), Ordering::Relaxed);

                        loop {
                            let stamp = last_click.load(Ordering::Relaxed);

                            if stamp == 0 || (get_now_ms() - stamp) >= fade.load(Ordering::Relaxed) { break; }

                            if !caps_clone.load(Ordering::Relaxed) { break; }

                            simulated_click.store(true, Ordering::Relaxed);

                            LeftButton.press();

                            thread::sleep(
                                Duration::from_millis(get_rands(&speed_clone))
                            );

                            LeftButton.release();
                        }

                        caps_clone.store(false, Ordering::Relaxed);
                        last_click.store(0, Ordering::Relaxed);
                    },
                    Err(_) => {
                        let old = simulated_click.swap(false, Ordering::Relaxed);
                        if old == true { return; }

                        last_click.store(get_now_ms(), Ordering::Relaxed);
                    },
                };
            }
        });
    }

    // Quit
    QKey.bind(move || {
        if LControlKey.is_pressed() {
            if let Ok(guard) = gui_ctx_slot.lock() {
                if let Some(ctx) = guard.as_ref() {
                    exit.store(true, Ordering::Relaxed);
                    ctx.request_repaint(); // Wakes up the GUI thread safely
                }
            }
        }
    });

    handle_input_events();
}

#[derive(PartialEq, Copy, Clone)]
#[repr(u8)]
enum Mode {
    ClickBoost,
    AutoClick
}

struct MenuUI {
    mode_value: Mode,
    mode: Arc<AtomicU8>,
    speed_value: Speed,
    speed: Arc<AtomicU8>,
    timeout: u64,
    caps_timeout: Arc<AtomicU64>,
    fade: u64,
    fade_timeout: Arc<AtomicU64>,
    exit: Arc<AtomicBool>
}

impl MenuUI {
    pub fn new(
        mode: Arc<AtomicU8>, speed: Arc<AtomicU8>, caps_timeout: Arc<AtomicU64>,
        fade_timeout: Arc<AtomicU64>, exit: Arc<AtomicBool>
    ) -> Self {
        Self {
            mode_value: mode_to_enum(&mode),
            mode,
            speed_value: get_speed(&speed),
            speed,
            timeout: caps_timeout.load(Ordering::Relaxed),
            caps_timeout,
            fade: fade_timeout.load(Ordering::Relaxed),
            fade_timeout,
            exit
        }
    }
}

impl eframe::App for MenuUI {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.add_space(20.0);

            ui.label("Mode:");
            ui.horizontal( |ui| {
                let click_boost = ui.radio_value(&mut self.mode_value, Mode::ClickBoost, "Click-boost");
                let auto_click = ui.radio_value(&mut self.mode_value, Mode::AutoClick, "Auto-click");

                if click_boost.changed() || auto_click.changed() {
                    let mode_value = self.mode_value as u8;
                    self.mode.store(mode_value, Ordering::Relaxed);
                }
            });
            ui.end_row();

            ui.add_space(20.0);

            ui.label("Speed:");
            ui.horizontal( |ui| {
                let normal = ui.radio_value(&mut self.speed_value, Speed::Normal, "Normal (45 clicks/s)");
                let fast = ui.radio_value(&mut self.speed_value, Speed::Fast, "Fast (62 clicks/s)");
                let faster = ui.radio_value(&mut self.speed_value, Speed::Faster, "Faster (88 clicks/s)");
                let ultra = ui.radio_value(&mut self.speed_value, Speed::Ultra, "Ultra (130 clicks/sec");

                if normal.changed() || fast.changed() || faster.changed() || ultra.changed() {
                    let speed_value = self.speed_value as u8;
                    self.speed.store(speed_value, Ordering::Relaxed);
                }
            });
            ui.end_row();

            if mode_is_click_boost(&self.mode) {
                ui.add_space(20.0);

                ui.label("Caps timeout (ms):");

                let caps_seconds = (self.timeout as f64 / 1000 as f64).to_string();
                let caps_slider = ui.add(egui::Slider::new(&mut self.timeout, 0..=15000)
                    .text(format!("({caps_seconds} seconds)"))
                    .step_by(1.0));

                if caps_slider.changed() {
                    self.caps_timeout.store(self.timeout, Ordering::Relaxed);
                }

                ui.add_space(20.0);

                ui.label("Fadeout (ms):");

                let fade_seconds = (self.fade as f64 / 1000 as f64).to_string();
                let fade_slider = ui.add(egui::Slider::new(&mut self.fade, 0..=15000)
                    .text(format!("({fade_seconds} seconds)"))
                    .step_by(1.0));

                if fade_slider.changed() {
                    self.fade_timeout.store(self.fade, Ordering::Relaxed);
                }
            }

            ui.add_space(60.0);
            ui.heading("This window must be unfocused/minimized for keys to work.");

            ui.add(
                egui::Image::new(egui::include_image!("../troll.png"))
                    .max_width(150.0)
                    .max_height(150.0)
            );


            if self.exit.load(Ordering::Relaxed) {
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            }
        });
    }
}
