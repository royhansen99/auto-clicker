use std::sync::{Arc, mpsc};
use std::time;
use rdev::{Key};
use std::sync::atomic::{Ordering};
use winit::event::{ElementState, KeyEvent};
use winit::keyboard::{PhysicalKey, KeyCode};
use egui::{Frame, Color32, CornerRadius, Margin, Stroke, RichText};
use super::app;
use super::window_creator;

struct Menu {
    app: Arc<app::App>,
    mode_value: app::Mode,
    speed_value: app::Speed,
    timeout: u64,
    fade: u64,
    ui_queue_tx: mpsc::Sender<rdev::Event>
}

impl Menu {
    fn new(
        app: Arc<app::App>,
        ui_queue_tx: mpsc::Sender<rdev::Event>,
    ) -> Self {
        let app_ref = app.clone();

        Self {
            app: app_ref,
            mode_value: app::mode_to_enum(app.mode.load(Ordering::Relaxed)),
            speed_value: app::get_speed(app.speed.load(Ordering::Relaxed)),
            timeout: app.hotkey_timeout.load(Ordering::Relaxed),
            fade: app.fade_timeout.load(Ordering::Relaxed),
            ui_queue_tx
        }
    }

    fn refresh(&mut self) {
        self.mode_value =
            app::mode_to_enum(self.app.mode.load(Ordering::Relaxed));

        self.speed_value =
            app::get_speed(self.app.speed.load(Ordering::Relaxed));

        self.timeout =
            self.app.hotkey_timeout.load(Ordering::Relaxed);

        self.fade =
            self.app.fade_timeout.load(Ordering::Relaxed);
    }
}

impl window_creator::CreatorUi for Menu {
    fn build_ui(&mut self, ui: &mut egui::Ui, _ctx: &egui::Context) {
        ui.add_space(20.0);

        ui.label("Mode:");
        ui.horizontal( |ui| {
            let click_boost = ui.radio_value(&mut self.mode_value, app::Mode::ClickBoost, "Click-boost");
            let auto_click = ui.radio_value(&mut self.mode_value, app::Mode::AutoClick, "Auto-click");

            if click_boost.changed() || auto_click.changed() {
                let mode_value = self.mode_value as u8;
                self.app.set_mode(mode_value);
            }
        });
        ui.end_row();

        ui.add_space(20.0);

        ui.label("Hotkey:");

        let bind_active = self.app.bind_hotkey.load(Ordering::Relaxed);
        Frame::NONE
            .fill(Color32::from_rgb(40, 44, 52))       // Background color
            .stroke(Stroke::new(if bind_active { 1.5 } else { 0.0 }, Color32::RED))
            .corner_radius(CornerRadius::same(8))             // Rounded corners
            .inner_margin(Margin::same(16))          // Padding inside the box
            .show(ui, |ui| {
                if bind_active {
                    ui.label(RichText::new("Recording").color(Color32::RED));
                } else {
                    ui.label(self.app.bind_str.lock().unwrap().clone());
                }
            });

        if self.app.bind_hotkey.load(Ordering::Relaxed) {
            if ui.button("Cancel").clicked() {
                self.app.bind_hotkey.store(false, Ordering::Relaxed);
            }
        } else {
            if ui.button("Record hotkey").clicked() {
                self.app.bind_hotkey.store(true, Ordering::Relaxed);
            }
        }

        ui.add_space(20.0);

        ui.label("Speed:");
        ui.horizontal( |ui| {
            let normal = ui.radio_value(&mut self.speed_value, app::Speed::Normal, "Normal (45 clicks/s)");
            let fast = ui.radio_value(&mut self.speed_value, app::Speed::Fast, "Fast (62 clicks/s)");
            let faster = ui.radio_value(&mut self.speed_value, app::Speed::Faster, "Faster (88 clicks/s)");
            let ultra = ui.radio_value(&mut self.speed_value, app::Speed::Ultra, "Ultra (130 clicks/sec");

            if normal.changed() || fast.changed() || faster.changed() || ultra.changed() {
                let speed_value = self.speed_value as u8;
                self.app.set_speed(speed_value);
            }
        });
        ui.end_row();

        if app::mode_is_click_boost(self.app.mode.load(Ordering::Relaxed)) {
            ui.add_space(20.0);

            ui.label("Hotkey timeout (ms):");

            let hotkey_seconds = (self.timeout as f64 / 1000 as f64).to_string();
            let hotkey_slider = ui.add(egui::Slider::new(&mut self.timeout, 0..=15000)
                .text(format!("({hotkey_seconds} seconds)"))
                .step_by(1.0));

            if hotkey_slider.changed() {
                self.app.set_hotkey_timeout(self.timeout);
            }

            ui.add_space(20.0);

            ui.label("Fadeout (ms):");

            let fade_seconds = (self.fade as f64 / 1000 as f64).to_string();
            let fade_slider = ui.add(egui::Slider::new(&mut self.fade, 0..=15000)
                .text(format!("({fade_seconds} seconds)"))
                .step_by(1.0));

            if fade_slider.changed() {
                self.app.set_fade_timeout(self.fade);
            }
        }

        ui.add_space(30.0);
        if ui.button("Reset to defaults").clicked() {
            self.app.reset();
            self.refresh();
        }
        ui.end_row();

        ui.add_space(30.0);

        ui.add(
            egui::Image::new(egui::include_image!("../troll.png"))
                .max_width(150.0)
                .max_height(150.0)
        );
    }

    fn keyboard_event(&self, event: KeyEvent) {
        let key = map_key(event.physical_key);

        self.ui_queue_tx.send(
            rdev::Event {
                event_type: if event.state == ElementState::Pressed {
                    rdev::EventType::KeyPress(key)
                } else {
                    rdev::EventType::KeyRelease(key)
                }, 
                name: None,
                time: time::SystemTime::now()
            }
        ).unwrap();
    }
}

pub fn init(
    app: Arc<app::App>,
    ui_queue_tx: mpsc::Sender<rdev::Event>,
) {
    let app = Menu::new(app, ui_queue_tx);
    window_creator::init(app);
}

fn map_key(key: PhysicalKey) -> rdev::Key {
    match key {
        PhysicalKey::Code(code) => match code {
            KeyCode::Backquote => Key::BackQuote,
            KeyCode::Backslash => Key::BackSlash,
            KeyCode::Backspace => Key::Backspace,
            KeyCode::BracketLeft => Key::LeftBracket,
            KeyCode::BracketRight => Key::RightBracket,
            KeyCode::Comma => Key::Comma,
            KeyCode::Digit0 => Key::Num0,
            KeyCode::Digit1 => Key::Num1,
            KeyCode::Digit2 => Key::Num2,
            KeyCode::Digit3 => Key::Num3,
            KeyCode::Digit4 => Key::Num4,
            KeyCode::Digit5 => Key::Num5,
            KeyCode::Digit6 => Key::Num6,
            KeyCode::Digit7 => Key::Num7,
            KeyCode::Digit8 => Key::Num8,
            KeyCode::Digit9 => Key::Num9,
            KeyCode::Equal => Key::Equal,
            KeyCode::IntlBackslash => Key::IntlBackslash,
            KeyCode::KeyA => Key::KeyA,
            KeyCode::KeyB => Key::KeyB,
            KeyCode::KeyC => Key::KeyC,
            KeyCode::KeyD => Key::KeyD,
            KeyCode::KeyE => Key::KeyE,
            KeyCode::KeyF => Key::KeyF,
            KeyCode::KeyG => Key::KeyG,
            KeyCode::KeyH => Key::KeyH,
            KeyCode::KeyI => Key::KeyI,
            KeyCode::KeyJ => Key::KeyJ,
            KeyCode::KeyK => Key::KeyK,
            KeyCode::KeyL => Key::KeyL,
            KeyCode::KeyM => Key::KeyM,
            KeyCode::KeyN => Key::KeyN,
            KeyCode::KeyO => Key::KeyO,
            KeyCode::KeyP => Key::KeyP,
            KeyCode::KeyQ => Key::KeyQ,
            KeyCode::KeyR => Key::KeyR,
            KeyCode::KeyS => Key::KeyS,
            KeyCode::KeyT => Key::KeyT,
            KeyCode::KeyU => Key::KeyU,
            KeyCode::KeyV => Key::KeyV,
            KeyCode::KeyW => Key::KeyW,
            KeyCode::KeyX => Key::KeyX,
            KeyCode::KeyY => Key::KeyY,
            KeyCode::KeyZ => Key::KeyZ,
            KeyCode::Minus => Key::Minus,
            KeyCode::Period => Key::Dot,
            KeyCode::Quote => Key::Quote,
            KeyCode::Semicolon => Key::SemiColon,
            KeyCode::Slash => Key::Slash,

            KeyCode::AltLeft => Key::Alt,
            KeyCode::AltRight => Key::AltGr,
            KeyCode::CapsLock => Key::CapsLock,
            KeyCode::ControlLeft => Key::ControlLeft,
            KeyCode::ControlRight => Key::ControlRight,
            KeyCode::SuperLeft => Key::MetaLeft,
            KeyCode::SuperRight => Key::MetaRight,
            KeyCode::ShiftLeft => Key::ShiftLeft,
            KeyCode::ShiftRight => Key::ShiftRight,
            KeyCode::Space => Key::Space,
            KeyCode::Tab => Key::Tab,

            KeyCode::Delete => Key::Delete,
            KeyCode::End => Key::End,
            KeyCode::Home => Key::Home,
            KeyCode::Insert => Key::Insert,
            KeyCode::PageDown => Key::PageDown,
            KeyCode::PageUp => Key::PageUp,
            KeyCode::Enter => Key::Return,

            KeyCode::ArrowDown => Key::DownArrow,
            KeyCode::ArrowLeft => Key::LeftArrow,
            KeyCode::ArrowRight => Key::RightArrow,
            KeyCode::ArrowUp => Key::UpArrow,

            KeyCode::Escape => Key::Escape,
            KeyCode::PrintScreen => Key::PrintScreen,
            KeyCode::ScrollLock => Key::ScrollLock,
            KeyCode::Pause => Key::Pause,

            KeyCode::NumLock => Key::NumLock,
            KeyCode::Numpad0 => Key::Kp0,
            KeyCode::Numpad1 => Key::Kp1,
            KeyCode::Numpad2 => Key::Kp2,
            KeyCode::Numpad3 => Key::Kp3,
            KeyCode::Numpad4 => Key::Kp4,
            KeyCode::Numpad5 => Key::Kp5,
            KeyCode::Numpad6 => Key::Kp6,
            KeyCode::Numpad7 => Key::Kp7,
            KeyCode::Numpad8 => Key::Kp8,
            KeyCode::Numpad9 => Key::Kp9,
            KeyCode::NumpadAdd => Key::KpPlus,
            KeyCode::NumpadDecimal => Key::KpDelete,
            KeyCode::NumpadDivide => Key::KpDivide,
            KeyCode::NumpadEnter => Key::KpReturn,
            KeyCode::NumpadEqual => Key::Equal,
            KeyCode::NumpadMultiply => Key::KpMultiply,
            KeyCode::NumpadSubtract => Key::KpMinus,

            KeyCode::F1 => Key::F1,
            KeyCode::F2 => Key::F2,
            KeyCode::F3 => Key::F3,
            KeyCode::F4 => Key::F4,
            KeyCode::F5 => Key::F5,
            KeyCode::F6 => Key::F6,
            KeyCode::F7 => Key::F7,
            KeyCode::F8 => Key::F8,
            KeyCode::F9 => Key::F9,
            KeyCode::F10 => Key::F10,
            KeyCode::F11 => Key::F11,
            KeyCode::F12 => Key::F12,

            // `rdev` lacks dedicated enums for these, map to Unidentified/None or customize
            _ => Key::Unknown(0), 
        },
        PhysicalKey::Unidentified(_) => Key::Unknown(0),
    }
}
