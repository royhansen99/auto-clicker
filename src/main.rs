use inputbot::{MouseButton::*, handle_input_events};
use std::{thread,time::Duration};
use inputbot::KeybdKey::{LControlKey, QKey, CapsLockKey, Numrow4Key};
use std::process;
use rand::Rng;
use std::sync::{Arc, Mutex};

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
    let instance = Arc::new(Mutex::new(0));
    let caps_active = Arc::new(Mutex::new(false));
    let simulated_click = Arc::new(Mutex::new(false));
    
    {
        let caps_clone = caps_active.clone();
        let running_clone = running.clone();
        CapsLockKey.bind(move || {
            if let Ok(ref mut c) = caps_clone.lock() {
                **c = true;
            }

            if caps_timeout > 0 {
                // Abort after 500 ms if autoclicking hasn't started yet.
                thread::sleep(
                    Duration::from_millis(caps_timeout)
                );

                if running_clone.try_lock().is_ok() {
                    if let Ok(ref mut c) = caps_clone.lock() {
                        **c = false;
                    }
                }
            }
        });
    }

    {
        let caps_clone = caps_active.clone();
        Numrow4Key.bind(move || {
            if let Ok(ref mut cap) = caps_clone.lock() {
                **cap = false;
            }
        });
    }

    {
        let caps_clone = caps_active.clone();
        LeftButton.bind(move || {
            if LeftButton.is_pressed() && *caps_clone.lock().unwrap() {
                match running.try_lock() {
                    Ok(_) => {
                        let mut current_instance = *instance.lock().unwrap(); 

                            let mut i = 0;
                            while i < 70 {
                                let instance_check = *instance.lock().unwrap(); 

                                if current_instance != instance_check {
                                    current_instance = instance_check;
                                    i = 1;
                                } else {
                                    i += 1;
                                }

                                if *caps_clone.lock().unwrap() == false { break; }

                                if let Ok(ref mut sim) = simulated_click.lock() {
                                    **sim = true;
                                }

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
                                    let mut c = caps_clone.lock();

                                    if let Ok(ref mut caps_clone) = c {
                                        **caps_clone = false;
                                    }
                                }
                            }
                    },
                    Err(_) => {
                        if let Ok(ref mut sim) = simulated_click.lock() {
                            if **sim == true {
                                **sim = false;

                                return;
                            }
                        }

                        if let Ok(ref mut instance) = instance.lock() {
                            if **instance > 1000 {
                                **instance = 0;
                            } else {
                                **instance += 1;
                            }
                        }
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
