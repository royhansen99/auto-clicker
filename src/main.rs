use inputbot::{MouseButton::*, handle_input_events};
use std::{thread,time::Duration};
use inputbot::KeybdKey::{LControlKey, QKey, CapsLockKey, Numrow4Key};
use std::process;
use rand::Rng;
use std::sync::{Arc, Mutex};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

// Get random number to match it to a random interval (makes it harder for anti-cheats to detect)
fn get_rands(n: &u64) -> u64 {
    match n {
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
    }
}

fn main() { 
    //Menu
    println!("AUTO-CLICKER!");
    println!("Autoclick: Caps-lock + Left-click");
    println!("Quit: Q + Left CTRL");

    let caps_timeout = 300;
    let running = Arc::new(Mutex::new(1));
    let instance = Arc::new(AtomicUsize::new(0));
    let caps_active = Arc::new(AtomicBool::new(false));
    let simulated_click = Arc::new(AtomicBool::new(false));
    
    {
        let caps_clone = caps_active.clone();
        let running_clone = running.clone();
        CapsLockKey.bind(move || {
            caps_clone.store(true, Ordering::Relaxed);

            if caps_timeout > 0 {
                // Abort after 500 ms if autoclicking hasn't started yet.
                thread::sleep(
                    Duration::from_millis(caps_timeout)
                );

                if running_clone.try_lock().is_ok() {
                    caps_clone.store(false, Ordering::Relaxed);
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
        LeftButton.bind(move || {
            if LeftButton.is_pressed() && caps_clone.load(Ordering::Relaxed) {
                match running.try_lock() {
                    Ok(_) => {
                        let mut current_instance = instance.load(Ordering::Relaxed); 

                            let mut i = 0;
                            while i < 70 {
                                let instance_check = instance.load(Ordering::Relaxed); 

                                if current_instance != instance_check {
                                    current_instance = instance_check;
                                    i = 1;
                                } else {
                                    i += 1;
                                }

                                if !caps_clone.load(Ordering::Relaxed) { break; }

                                simulated_click.store(true, Ordering::Relaxed);

                                LeftButton.press();

                                {
                                    // Gets random number
                                    let random = rand::thread_rng().gen_range(1..10);
                                    let time_between_clicks = get_rands(&random);

                                    thread::sleep(
                                        Duration::from_millis(time_between_clicks)
                                    ); // Interval
                                }

                                LeftButton.release();

                                if i == 50 {
                                    caps_clone.store(false, Ordering::Relaxed);
                                }
                            }
                    },
                    Err(_) => {
                        let old = simulated_click.swap(false, Ordering::Relaxed);
                        if old == true { return; }

                        let _ = instance.fetch_update(
                            Ordering::Relaxed,
                            Ordering::Relaxed,
                            |current| {
                                if current > 1000 {
                                    Some(0)
                                } else {
                                    Some(current + 1)
                                }
                        });
                    },
                };
            }
        });
    }

    // Quit
    QKey.bind(|| {
        if LControlKey.is_pressed() {
            process::exit(0);
        }
    });
    
    handle_input_events();
}
