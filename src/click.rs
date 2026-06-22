use inputbot::{MouseButton::*, handle_input_events};
use std::{thread, time::Duration};
use inputbot::KeybdKey::{LControlKey, QKey, CapsLockKey, Numrow4Key};
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicU8, Ordering};
use std::sync::{Arc, Mutex};
use super::common;
use super::menu;

pub fn bind_and_click(
    mode: Arc<AtomicU8>, timeout: Arc<AtomicU64>, fade: Arc<AtomicU64>, exit: Arc<AtomicBool>,
    speed: Arc<AtomicU8>, context: menu::Context 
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
            let mode = mode_clone.load(Ordering::Relaxed);

            if common::mode_is_click_boost(mode) {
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
            } else if common::mode_is_auto_click(mode) {
                match running_clone.try_lock() {
                    Ok(_) => {
                        caps_clone.store(true, Ordering::Relaxed);

                        loop {
                            if !caps_clone.load(Ordering::Relaxed) { break; }

                            LeftButton.press();

                            thread::sleep(
                                Duration::from_millis(
                                    common::get_rands(speed_clone.load(Ordering::Relaxed))
                                )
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
            if !common::mode_is_click_boost(mode_clone.load(Ordering::Relaxed)) { return; }

            if LeftButton.is_pressed() && caps_clone.load(Ordering::Relaxed) {
                match running.try_lock() {
                    Ok(_) => {
                        last_click.store(common::get_now_ms(), Ordering::Relaxed);

                        loop {
                            let stamp = last_click.load(Ordering::Relaxed);

                            if stamp == 0 || (common::get_now_ms() - stamp) >= fade.load(Ordering::Relaxed) { break; }

                            if !caps_clone.load(Ordering::Relaxed) { break; }

                            simulated_click.store(true, Ordering::Relaxed);

                            LeftButton.press();

                            thread::sleep(
                                Duration::from_millis(
                                    common::get_rands(speed_clone.load(Ordering::Relaxed))
                                )
                            );

                            LeftButton.release();
                        }

                        caps_clone.store(false, Ordering::Relaxed);
                        last_click.store(0, Ordering::Relaxed);
                    },
                    Err(_) => {
                        let old = simulated_click.swap(false, Ordering::Relaxed);
                        if old == true { return; }

                        last_click.store(common::get_now_ms(), Ordering::Relaxed);
                    },
                };
            }
        });
    }

    // Quit
    QKey.bind(move || {
        if LControlKey.is_pressed() {
            if let Ok(guard) = context.lock() {
                if let Some(ctx) = guard.as_ref() {
                    exit.store(true, Ordering::Relaxed);
                    ctx.request_repaint(); // Wakes up the GUI thread safely
                }
            }
        }
    });

    handle_input_events();
}
