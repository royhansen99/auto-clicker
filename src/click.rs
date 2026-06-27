use rdev::{listen, simulate, Event, EventType, Key, Button};
use std::{thread, time::Duration};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, mpsc};
use std::{time::SystemTime, time::UNIX_EPOCH};
use rand::Rng;
use super::app;
use super::key_serializer;

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum KeyType { A(Key), B(Button) }

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
struct KeySlot {
    key: KeyType,
    active: bool
}

type KeyList = [KeySlot; 10];

struct ClickContext {
    app: Arc<app::App>, 

    running: Arc<Mutex<i32>>,
    last_click_timestamp: Arc<AtomicU64>,
    hotkey_active: Arc<AtomicBool>,
    simulating_click: Arc<AtomicBool>,

    hotkey: Arc<Mutex<[KeySlot; 4]>>,
    quit: [KeySlot; 4],
    stop: [KeySlot; 4],
}

pub fn init(
    app: Arc<app::App>,
    ui_queue_rx: mpsc::Receiver<Event> 
) {
    let click_context = Arc::new(ClickContext {
        app: app,
        running: Arc::new(Mutex::new(1)),
        last_click_timestamp: Arc::new(AtomicU64::new(0)),
        hotkey_active: Arc::new(AtomicBool::new(false)),
        simulating_click: Arc::new(AtomicBool::new(false)),
        hotkey: Arc::new(Mutex::new([
            KeySlot { active: true, key: KeyType::A(Key::CapsLock) },
            KeySlot { active: false, key: KeyType::A(Key::KeyA) },
            KeySlot { active: false, key: KeyType::A(Key::KeyA) },
            KeySlot { active: false, key: KeyType::A(Key::KeyA) },
        ])),
        quit: [
            KeySlot { active: true, key: KeyType::A(Key::ControlLeft) },
            KeySlot { active: true, key: KeyType::A(Key::KeyQ) },
            KeySlot { active: false, key: KeyType::A(Key::KeyA) },
            KeySlot { active: false, key: KeyType::A(Key::KeyA) },
        ], 
        stop: [
            KeySlot { active: true, key: KeyType::A(Key::Num4) },
            KeySlot { active: false, key: KeyType::A(Key::KeyA) },
            KeySlot { active: false, key: KeyType::A(Key::KeyA) },
            KeySlot { active: false, key: KeyType::A(Key::KeyA) },
        ]
    });

    let keys_active: Arc<Mutex<KeyList>> = Arc::new(Mutex::new(
        [KeySlot { active: false, key: KeyType::A(Key::KeyA) }; 10]
    ));

    let w1 = Arc::new(Mutex::new(true));
    let (w1_tx, w1_rx) = mpsc::channel::<Event>();

    let w2 = Arc::new(Mutex::new(true));
    let (w2_tx, w2_rx) = mpsc::channel::<Event>();

    let w3 = Arc::new(Mutex::new(true));
    let (w3_tx, w3_rx) = mpsc::channel::<Event>();

    let w4 = Arc::new(Mutex::new(true));
    let (w4_tx, w4_rx) = mpsc::channel::<Event>();

    {
        let w1_ref = w1.clone();
        let w2_ref = w2.clone();
        let w3_ref = w3.clone();
        let w4_ref = w4.clone();
        let w1_tx_ref = w1_tx.clone();
        let w2_tx_ref = w2_tx.clone();
        let w3_tx_ref = w3_tx.clone();
        let w4_tx_ref = w4_tx.clone();

        thread::spawn(move || {
            let _ = listen(move |event| {
                if let EventType::MouseMove { x: _, y: _ } = event.event_type {
                    return;
                }

                if let EventType::Wheel { delta_x: _, delta_y: _ } = event.event_type {
                    return;
                }

                loop {
                    if let Ok(mut is_empty) = w1_ref.try_lock() && *is_empty {
                        *is_empty = false;
                        let _ = w1_tx_ref.send(event);

                        break;
                    } else if let Ok(mut is_empty) = w2_ref.try_lock() && *is_empty {
                        *is_empty = false;
                        let _ = w2_tx_ref.send(event);

                        break;
                    } else if let Ok(mut is_empty) = w3_ref.try_lock() && *is_empty {
                        *is_empty = false;
                        let _ = w3_tx_ref.send(event);

                        break;
                    } else if let Ok(mut is_empty) = w4_ref.try_lock() && *is_empty {
                        *is_empty = false;
                        let _ = w4_tx_ref.send(event);

                        break;
                    }
                }
            });
        });
    }

    {
        let w1_ref = w1.clone();
        let w2_ref = w2.clone();
        let w3_ref = w3.clone();
        let w4_ref = w4.clone();
        let w1_tx_ref = w1_tx.clone();
        let w2_tx_ref = w2_tx.clone();
        let w3_tx_ref = w3_tx.clone();
        let w4_tx_ref = w4_tx.clone();

        thread::spawn(move || {
            for event in ui_queue_rx {
                if let EventType::MouseMove { x: _, y: _ } = event.event_type {
                    return;
                }

                if let EventType::Wheel { delta_x: _, delta_y: _ } = event.event_type {
                    return;
                }

                loop {
                    if let Ok(mut is_empty) = w1_ref.try_lock() && *is_empty {
                        *is_empty = false;
                        let _ = w1_tx_ref.send(event);

                        break;
                    } else if let Ok(mut is_empty) = w2_ref.try_lock() && *is_empty {
                        *is_empty = false;
                        let _ = w2_tx_ref.send(event);

                        break;
                    } else if let Ok(mut is_empty) = w3_ref.try_lock() && *is_empty {
                        *is_empty = false;
                        let _ = w3_tx_ref.send(event);

                        break;
                    } else if let Ok(mut is_empty) = w4_ref.try_lock() && *is_empty {
                        *is_empty = false;
                        let _ = w4_tx_ref.send(event);

                        break;
                    }
                }
            }
        });
    }

    {
        let w1_ref = w1.clone();
        let keys_active_ref = keys_active.clone();
        let click_context_ref = click_context.clone();

        thread::spawn(move || {
            for event in w1_rx {
                let mut lock = w1_ref.lock().unwrap();

                handler(&click_context_ref, &keys_active_ref, event);

                *lock = true;
            }
        });
    }

    {
        let w2_ref = w2.clone();
        let keys_active_ref = keys_active.clone();
        let click_context_ref = click_context.clone();

        thread::spawn(move || {
            for event in w2_rx {
                let mut lock = w2_ref.lock().unwrap();

                handler(&click_context_ref, &keys_active_ref, event);

                *lock = true;
            }
        });
    }

    {
        let w3_ref = w3.clone();
        let keys_active_ref = keys_active.clone();
        let click_context_ref = click_context.clone();

        thread::spawn(move || {
            for event in w3_rx {
                let mut lock = w3_ref.lock().unwrap();

                handler(&click_context_ref, &keys_active_ref, event);

                *lock = true;
            }
        });
    }

    {
        let w4_ref = w4.clone();
        let keys_active_ref = keys_active.clone();
        let click_context_ref = click_context.clone();

        thread::spawn(move || {
            for event in w4_rx {
                let mut lock = w4_ref.lock().unwrap();

                handler(&click_context_ref, &keys_active_ref, event);

                *lock = true;
            }
        });
    }

    deserialize_trigger(&click_context);

    display_trigger_as_str(&click_context.app.bind_str, &(*click_context.hotkey.lock().unwrap()));
}

fn keys_match(triggers: &[KeySlot; 4], keys: &KeyList, current: KeyType) -> bool {
    #[derive(PartialEq)]
    enum IsTrigger { Probe, No, Yes }

    let mut is_trigger: IsTrigger = IsTrigger::Probe;

    for slot in triggers {
        if !slot.active { continue }

        if current == slot.key {
            is_trigger = IsTrigger::Yes
        } else {
            let find = keys.iter().any(|i| i.active && i.key == slot.key);

            if !find {
                is_trigger = IsTrigger::No;
                break;
            }
        }
    }

    if is_trigger == IsTrigger::Yes { return true; }

    return false;
}

fn handler(click_context: &ClickContext, keys_active: &Arc<Mutex<KeyList>>, event: Event) {
    let mut keys = keys_active.lock().unwrap();
    let mut current: Option<KeyType> = None;
    let mut is_pressed = false;
    let mut copy_keys: Option<KeyList> = None;

    match event.event_type {
        EventType::KeyPress(key) => {
            let exists =
                keys.iter().any(|slot| slot.active
                    && slot.key == KeyType::A(key));

            if !exists {
                let avail_slot =
                    keys.iter_mut().find(|slot| !slot.active); 

                if let Some(slot) = avail_slot {
                    slot.active = true;
                    slot.key = KeyType::A(key);
                    current = Some(slot.key);
                    is_pressed = true;
                }

                copy_keys = Some(keys.clone()); // Copy after changes.
            }
        }
        EventType::KeyRelease(key) => {
            copy_keys = Some(keys.clone()); // Copy before changes.

            let find =
                keys.iter_mut().find(|slot|
                    slot.active && slot.key == KeyType::A(key)
                ); 

            if let Some(slot) = find {
                slot.active = false;
                current = Some(slot.key);
            }
        }
        EventType::ButtonPress(key) => {
            let exists =
                keys.iter().any(|slot| slot.active
                    && slot.key == KeyType::B(key));

            if !exists {
                let avail_slot =
                    keys.iter_mut().find(|slot| !slot.active); 

                if let Some(slot) = avail_slot {
                    slot.active = true;
                    slot.key = KeyType::B(key);
                    current = Some(slot.key);
                    is_pressed = true;
                }

                copy_keys = Some(keys.clone()); // Copy after changes.
            }
        }
        EventType::ButtonRelease(key) => {
            copy_keys = Some(keys.clone()); // Copy before changes.

            let find =
                keys.iter_mut().find(|slot|
                    slot.active && slot.key == KeyType::B(key)
                );

            if let Some(slot) = find {
                slot.active = false;
                current = Some(slot.key);
            }
        }
        _ => { }
    }

    drop(keys);

    if click_context.app.bind_hotkey.load(Ordering::Relaxed) && is_pressed {
        return
    } else if let Some(cur) = current {
        process(&click_context, &copy_keys.unwrap(), cur, is_pressed);
    }
}

fn process(click_context: &ClickContext, keys: &KeyList, current: KeyType, is_pressed: bool) {
    let speed = click_context.app.speed.load(Ordering::Relaxed); 
    let mode = click_context.app.mode.load(Ordering::Relaxed);
    let fade = click_context.app.fade_timeout.load(Ordering::Relaxed); 
    let bind_hotkey = click_context.app.bind_hotkey.load(Ordering::Relaxed);

    if is_pressed && current == KeyType::B(Button::Left) { // Left mouse
        if !app::mode_is_click_boost(mode) { return }
        if !click_context.hotkey_active.load(Ordering::Relaxed) { return }
        if bind_hotkey { return }

        if let Ok(_) = click_context.running.try_lock() {
            click_context.last_click_timestamp.store(get_now_ms(), Ordering::Relaxed);

            loop {
                let stamp = click_context.last_click_timestamp.load(Ordering::Relaxed);

                if stamp == 0 ||
                    (get_now_ms() - stamp)
                    >= fade { break; }

                if !click_context.hotkey_active.load(Ordering::Relaxed) { break; }

                click_context.simulating_click.store(true, Ordering::Relaxed);

                let _ = simulate(&EventType::ButtonPress(Button::Left));
                let _ = simulate(&EventType::ButtonRelease(Button::Left));

                click_context.simulating_click.store(false, Ordering::Relaxed);

                thread::sleep(
                    Duration::from_millis(
                        get_rands(speed)
                    )
                );

            }

            click_context.hotkey_active.store(false, Ordering::Relaxed);
            click_context.last_click_timestamp.store(0, Ordering::Relaxed);
        } else {
            let old = click_context.simulating_click.swap(false, Ordering::Relaxed);
            if old == true { return; }

            click_context.last_click_timestamp.store(get_now_ms(), Ordering::Relaxed);
        }
    } else if is_pressed { // Check for triggers
        if bind_hotkey { return }

        let hotkey = click_context.hotkey.lock().unwrap().clone();

        if keys_match(&hotkey, keys, current) { // Hotkey 
            if app::mode_is_click_boost(mode) {
                click_context.hotkey_active.store(true, Ordering::Relaxed);

                let timeout = click_context.app.hotkey_timeout.load(Ordering::Relaxed);
                if timeout > 0 {
                    thread::sleep(
                        Duration::from_millis(timeout)
                    );

                    if let Ok(_) = click_context.running.try_lock() {
                        click_context.hotkey_active.store(false, Ordering::Relaxed);
                    }
                }
            } else if app::mode_is_auto_click(mode) {
                if let Ok(_) = click_context.running.try_lock() {
                    click_context.hotkey_active.store(true, Ordering::Relaxed);

                    loop {
                        if !click_context.hotkey_active.load(Ordering::Relaxed) { break; }

                        let _ = simulate(&EventType::ButtonPress(Button::Left));

                        thread::sleep(
                            Duration::from_millis(
                                get_rands(speed)
                            )
                        );

                        let _ = simulate(&EventType::ButtonRelease(Button::Left));
                    }
                } else {
                    click_context.hotkey_active.store(false, Ordering::Relaxed);
                }
            }
        } else if keys_match(&click_context.quit, keys, current) { // Quit
            std::process::exit(0);
        } else if keys_match(&click_context.stop, keys, current) { // Immediately stop autoclicking. 
            if app::mode_is_click_boost(mode) {
                click_context.hotkey_active.store(false, Ordering::Relaxed);
            }
        }
    } else { // Releasing keys, used for keybind registration. 
        if !bind_hotkey { return }

        // If only left mouse, dont register.
        if current == KeyType::B(Button::Left)
            && keys.iter().filter(|i| i.active).count() == 1 
        {
            return
        }

        click_context.app.bind_hotkey.store(false, Ordering::Relaxed);

        if let Ok(mut key) = click_context.hotkey.lock() {
            let mut index = 0;
            for slot in keys {
                if index >= 4 { break }

                if slot.active {
                    key[index].active = true; 
                    key[index].key = slot.key; 
                    index += 1;
                }
            }

            while index < 4 {
                key[index].active = false;
                index += 1;
            }
            
            display_trigger_as_str(&click_context.app.bind_str, &(*key));

            click_context.app.set_hotkey_serialized(
                &serialize_trigger(&(*key))
            );
        }
    }
}

fn display_trigger_as_str(str: &Arc<Mutex<String>>, trigger: &[KeySlot; 4]) {
    if let Ok(mut s) = str.try_lock() {
        s.clear();

        for slot in trigger {
            if !slot.active { continue } 

            if s.len() > 0 {
                s.push_str(" + ");
            }

            s.push_str(
                &format!("[{}]",
                    match slot.key {
                        KeyType::A(key) => key_serializer::key_to_name(key),
                        KeyType::B(button) => key_serializer::button_to_name(button),
                    }
                )
            );
        }
    }
}

fn serialize_trigger(trigger: &[KeySlot; 4]) -> String {
    let mut str = String::new();

    for slot in trigger {
        if !slot.active { continue } 

        if str.len() > 0 { str.push_str(","); }

        str.push_str(
           &key_serializer::serialize(slot.key)
        );
    }

    str
}

fn deserialize_trigger(click_context: &ClickContext) {
    let serialized =
        click_context.app.hotkey_serialized
            .lock().unwrap().clone();

    if serialized.len() == 0 { return }

    let split: Vec<&str> = serialized.split(",").collect();
    let mut hotkey = click_context.hotkey.lock().unwrap();

    let mut count = 0;
    for key in &mut *hotkey {
        if count < split.len() {
            key.key = key_serializer::deserialize(split[count]);
            key.active = true;
        } else {
            key.active = false;
        }

        count += 1;
    }
}

// Get random number to match it to a random interval (makes it harder for anti-cheats to detect)
pub fn get_rands(speed: u8) -> u64 {
    let random = rand::thread_rng().gen_range(1..10);
    let _speed: f32 = match app::get_speed(speed) {
        app::Speed::Normal => 1.5, // 45 clicks/sec
        app::Speed::Fast => 1.0, // 62 clicks/sec
        app::Speed::Faster => 0.7, // 88 clicks/sec 
        app::Speed::Ultra => 0.5  // 130 clicks/Sec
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
