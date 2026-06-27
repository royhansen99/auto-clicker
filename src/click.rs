use rdev::{listen, simulate, Event, EventType, Key, Button};
use std::{thread, time::Duration};
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicU8, Ordering};
use std::sync::{Arc, Mutex, mpsc};
use super::common;

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
enum KeyType { A(Key), B(Button) }

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
struct KeySlot {
    key: KeyType,
    active: bool
}

type KeyList = [KeySlot; 10];

struct ClickContext {
    mode: Arc<AtomicU8>, timeout: Arc<AtomicU64>, fade: Arc<AtomicU64>,
    speed: Arc<AtomicU8>,
    
    running: Arc<Mutex<i32>>,
    last_click: Arc<AtomicU64>,
    trigger_active: Arc<AtomicBool>,
    simulated_click: Arc<AtomicBool>,
    bind_trigger: Arc<AtomicBool>,
    bind_str: Arc<Mutex<String>>,

    triggers: Arc<Mutex<[KeySlot; 4]>>,
    quit: [KeySlot; 4],
    stop: [KeySlot; 4],
}

pub fn init(
    mode: Arc<AtomicU8>, timeout: Arc<AtomicU64>,
    fade: Arc<AtomicU64>, speed: Arc<AtomicU8>,
    bind_trigger: Arc<AtomicBool>, bind_str: Arc<Mutex<String>>,
    ui_queue_rx: mpsc::Receiver<Event> 
) {
    let bind_str_copy = bind_str.clone();
    let click_context = Arc::new(ClickContext {
        mode, timeout, fade, speed,

        running: Arc::new(Mutex::new(1)),
        last_click: Arc::new(AtomicU64::new(0)),
        trigger_active: Arc::new(AtomicBool::new(false)),
        simulated_click: Arc::new(AtomicBool::new(false)),
        bind_trigger,
        bind_str: bind_str_copy,
        triggers: Arc::new(Mutex::new([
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

    let bind_str_copy = bind_str.clone();
    trigger_to_str(&bind_str_copy, &(*click_context.triggers.lock().unwrap()));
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

    if click_context.bind_trigger.load(Ordering::Relaxed) && is_pressed {
        return
    } else if let Some(cur) = current {
        process(&click_context, &copy_keys.unwrap(), cur, is_pressed);
    }
}

fn process(click_context: &ClickContext, keys: &KeyList, current: KeyType, is_pressed: bool) {
    let speed = click_context.speed.load(Ordering::Relaxed); 
    let mode = click_context.mode.load(Ordering::Relaxed);
    let fade = click_context.fade.load(Ordering::Relaxed); 

    if is_pressed && current == KeyType::B(Button::Left) { // Left mouse
        if !common::mode_is_click_boost(mode) { return }
        if !click_context.trigger_active.load(Ordering::Relaxed) { return }
        if click_context.bind_trigger.load(Ordering::Relaxed) { return }

        if let Ok(_) = click_context.running.try_lock() {
            click_context.last_click.store(common::get_now_ms(), Ordering::Relaxed);

            loop {
                let stamp = click_context.last_click.load(Ordering::Relaxed);

                if stamp == 0 ||
                    (common::get_now_ms() - stamp)
                    >= fade { break; }

                if !click_context.trigger_active.load(Ordering::Relaxed) { break; }

                click_context.simulated_click.store(true, Ordering::Relaxed);

                let _ = simulate(&EventType::ButtonPress(Button::Left));
                let _ = simulate(&EventType::ButtonRelease(Button::Left));

                click_context.simulated_click.store(false, Ordering::Relaxed);

                thread::sleep(
                    Duration::from_millis(
                        common::get_rands(speed)
                    )
                );

            }

            click_context.trigger_active.store(false, Ordering::Relaxed);
            click_context.last_click.store(0, Ordering::Relaxed);
        } else {
            let old = click_context.simulated_click.swap(false, Ordering::Relaxed);
            if old == true { return; }

            click_context.last_click.store(common::get_now_ms(), Ordering::Relaxed);
        }
    } else if is_pressed { // Check for triggers
        if click_context.bind_trigger.load(Ordering::Relaxed) { return }

        let main_triggers = click_context.triggers.lock().unwrap().clone();

        if keys_match(&main_triggers, keys, current) { // Main trigger
            if common::mode_is_click_boost(mode) {
                click_context.trigger_active.store(true, Ordering::Relaxed);

                let timeout = click_context.timeout.load(Ordering::Relaxed);
                if timeout > 0 {
                    thread::sleep(
                        Duration::from_millis(timeout)
                    );

                    if let Ok(_) = click_context.running.try_lock() {
                        click_context.trigger_active.store(false, Ordering::Relaxed);
                    }
                }
            } else if common::mode_is_auto_click(mode) {
                if let Ok(_) = click_context.running.try_lock() {
                    click_context.trigger_active.store(true, Ordering::Relaxed);

                    loop {
                        if !click_context.trigger_active.load(Ordering::Relaxed) { break; }

                        let _ = simulate(&EventType::ButtonPress(Button::Left));

                        thread::sleep(
                            Duration::from_millis(
                                common::get_rands(speed)
                            )
                        );

                        let _ = simulate(&EventType::ButtonRelease(Button::Left));
                    }
                } else {
                    click_context.trigger_active.store(false, Ordering::Relaxed);
                }
            }
        } else if keys_match(&click_context.quit, keys, current) { // Quit
            std::process::exit(0);
        } else if keys_match(&click_context.stop, keys, current) { // Immediately stop autoclicking. 
            if common::mode_is_click_boost(mode) {
                click_context.trigger_active.store(false, Ordering::Relaxed);
            }
        }
    } else { // Releasing keys, used for keybind registration. 
        if !click_context.bind_trigger.load(Ordering::Relaxed) { return }

        // If only left mouse, dont register.
        if current == KeyType::B(Button::Left) {
            let mut count = 0;
            for i in 0..10 {
                if keys[i].active { count += 1 }
            }

            if count == 1 { return }
        }

        click_context.bind_trigger.store(false, Ordering::Relaxed);

        if let Ok(mut triggers) = click_context.triggers.lock() {
            let mut index = 0;
            for i in 0..10 {
                if index >= 4 { break }

                if keys[i].active {
                    triggers[index].active = true; 
                    triggers[index].key = keys[i].key; 
                    index += 1;
                }
            }

            while index < 4 {
                triggers[index].active = false;
                index += 1;
            }
            
            trigger_to_str(&click_context.bind_str, &(*triggers));
        }
    }
}

fn trigger_to_str(str: &Arc<Mutex<String>>, trigger: &[KeySlot; 4]) {
    if let Ok(mut s) = str.try_lock() {
        s.clear();

        for i in 0..4 {
            if !trigger[i].active { continue } 

            if s.len() > 0 {
                s.push_str(" + ");
            }

            s.push_str(
                &format!("[{}]",
                    match trigger[i].key {
                        KeyType::A(key) => map_key_to_name(key),
                        KeyType::B(button) => map_button_to_name(button),
                    }
                )
            );
        }
    }
}

fn map_key_to_name(key: Key) -> &'static str {
    match key {
        // --- Letters ---
        Key::KeyA => "A",     Key::KeyB => "B",     Key::KeyC => "C",     Key::KeyD => "D",
        Key::KeyE => "E",     Key::KeyF => "F",     Key::KeyG => "G",     Key::KeyH => "H",
        Key::KeyI => "I",     Key::KeyJ => "J",     Key::KeyK => "K",     Key::KeyL => "L",
        Key::KeyM => "M",     Key::KeyN => "N",     Key::KeyO => "O",     Key::KeyP => "P",
        Key::KeyQ => "Q",     Key::KeyR => "R",     Key::KeyS => "S",     Key::KeyT => "T",
        Key::KeyU => "U",     Key::KeyV => "V",     Key::KeyW => "W",     Key::KeyX => "X",
        Key::KeyY => "Y",     Key::KeyZ => "Z",

        // --- Numbers ---
        Key::Num0 => "0",     Key::Num1 => "1",     Key::Num2 => "2",     Key::Num3 => "3",
        Key::Num4 => "4",     Key::Num5 => "5",     Key::Num6 => "6",     Key::Num7 => "7",
        Key::Num8 => "8",     Key::Num9 => "9",

        // --- Modifiers & System Controls ---
        Key::ShiftLeft => "Left Shift",
        Key::ShiftRight => "Right Shift",
        Key::ControlLeft => "Left Ctrl",
        Key::ControlRight => "Right Ctrl",
        Key::Alt => "Left Alt",
        Key::AltGr => "Right Alt (AltGr)",
        Key::MetaLeft => "Left Super/Win",
        Key::MetaRight => "Right Super/Win",
        Key::CapsLock => "Caps Lock",
        Key::NumLock => "Num Lock",
        Key::ScrollLock => "Scroll Lock",

        // --- Structural & Navigation ---
        Key::Return => "Enter",
        Key::Space => "Space",
        Key::Escape => "Esc",
        Key::Backspace => "Backspace",
        Key::Tab => "Tab",
        Key::PrintScreen => "Print Screen",
        Key::Pause => "Pause/Break",
        Key::Insert => "Insert",
        Key::Delete => "Delete",
        Key::Home => "Home",
        Key::End => "End",
        Key::PageUp => "Page Up",
        Key::PageDown => "Page Down",

        // --- Directional Arrows ---
        Key::UpArrow => "Up Arrow",
        Key::DownArrow => "Down Arrow",
        Key::LeftArrow => "Left Arrow",
        Key::RightArrow => "Right Arrow",

        // --- Function Keys ---
        Key::F1 => "F1",     Key::F2 => "F2",     Key::F3 => "F3",     Key::F4 => "F4",
        Key::F5 => "F5",     Key::F6 => "F6",     Key::F7 => "F7",     Key::F8 => "F8",
        Key::F9 => "F9",     Key::F10 => "F10",   Key::F11 => "F11",   Key::F12 => "F12",

        // --- Punctuation & Math Operators ---
        Key::BackQuote => "`",
        Key::Minus => "-",
        Key::Equal => "=",
        Key::LeftBracket => "[",
        Key::RightBracket => "]",
        Key::BackSlash => "\\",
        Key::SemiColon => ";",
        Key::Quote => "'",
        Key::Comma => ",",
        Key::Dot => ".",
        Key::Slash => "/",

        // --- Numpad (Specific Hardware Variants) ---
        Key::Kp0 => "Numpad 0",       Key::Kp1 => "Numpad 1",       Key::Kp2 => "Numpad 2",
        Key::Kp3 => "Numpad 3",       Key::Kp4 => "Numpad 4",       Key::Kp5 => "Numpad 5",
        Key::Kp6 => "Numpad 6",       Key::Kp7 => "Numpad 7",       Key::Kp8 => "Numpad 8",
        Key::Kp9 => "Numpad 9",
        Key::KpMinus => "Numpad -",   Key::KpPlus => "Numpad +",    Key::KpMultiply => "Numpad *",
        Key::KpDivide => "Numpad /",  Key::KpReturn => "Numpad Enter", Key::KpDelete => "Numpad .",

        // --- Fallback Safe-Catch ---
        // Handles media keys (Volume, Play/Pause) or OS-defined Unknown codes
        // Key::Unknown(code) => {
        //     let mut name = String::with_capacity(16);
        //     let _ = write!(name, "{:?}", code);

        //     name
        // }
        _ => "Unknown"
    }
}

fn map_button_to_name(button: Button) -> &'static str {
    match button {
        Button::Left => "Mouse-left",
        Button::Right => "Mouse-right",
        Button::Middle => "Mouse-middle",
        Button::Unknown(code) =>
            match code {
                1 => "Mouse-backward",
                2 => "Mouse-forward",
                _ => "Unknown"
            }
    }
}
