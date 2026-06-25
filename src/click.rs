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

    triggers: Arc<Mutex<[KeySlot; 4]>>,
    quit: [KeySlot; 4],
    stop: [KeySlot; 4],
}

pub fn init(
    mode: Arc<AtomicU8>, timeout: Arc<AtomicU64>,
    fade: Arc<AtomicU64>, speed: Arc<AtomicU8>,
    bind_trigger: Arc<AtomicBool>
) {
    let click_context = Arc::new(ClickContext {
        mode, timeout, fade, speed,

        running: Arc::new(Mutex::new(1)),
        last_click: Arc::new(AtomicU64::new(0)),
        trigger_active: Arc::new(AtomicBool::new(false)),
        simulated_click: Arc::new(AtomicBool::new(false)),
        bind_trigger,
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
                    if let Ok(mut is_empty) = w1_ref.try_lock() {
                        if *is_empty {
                            *is_empty = false;
                            let _ = w1_tx_ref.send(event);

                            break;
                        }
                    } else if let Ok(mut is_empty) = w2_ref.try_lock() {
                        if *is_empty {
                            *is_empty = false;
                            let _ = w2_tx_ref.send(event);

                            break;
                        }
                    } else if let Ok(mut is_empty) = w3_ref.try_lock() {
                        if *is_empty {
                            *is_empty = false;
                            let _ = w3_tx_ref.send(event);

                            break;
                        }
                    } else if let Ok(mut is_empty) = w4_ref.try_lock() {
                        if *is_empty {
                            *is_empty = false;
                            let _ = w4_tx_ref.send(event);

                            break;
                        }
                    }
                }
            });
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

    if let Some(cur) = current {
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

                thread::sleep(
                    Duration::from_millis(
                        common::get_rands(speed)
                    )
                );

                let _ = simulate(&EventType::ButtonRelease(Button::Left));
            }

            click_context.trigger_active.store(false, Ordering::Relaxed);
            click_context.last_click.store(0, Ordering::Relaxed);
        } else {
            let old = click_context.simulated_click.swap(false, Ordering::Relaxed);
            if old == true { return; }

            click_context.last_click.store(common::get_now_ms(), Ordering::Relaxed);
        }
    } else if is_pressed { // Check for triggers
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
        }
    }
}
