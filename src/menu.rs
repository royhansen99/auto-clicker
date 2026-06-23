use eframe::egui;
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicU8, Ordering};
use std::sync::{Arc, Mutex};
use super::common;
use super::save;

pub struct MenuUI {
    mode_value: common::Mode,
    mode: Arc<AtomicU8>,
    speed_value: common::Speed,
    speed: Arc<AtomicU8>,
    timeout: u64,
    caps_timeout: Arc<AtomicU64>,
    fade: u64,
    fade_timeout: Arc<AtomicU64>,
    exit: Arc<AtomicBool>
}

pub type Context = Arc<Mutex<Option<egui::Context>>>;

pub fn create_context() -> Context { Arc::new(Mutex::new(None)) }

fn save(menu: &MenuUI) {
    save::save(
        menu.mode.load(Ordering::Relaxed),
        menu.speed.load(Ordering::Relaxed),
        menu.caps_timeout.load(Ordering::Relaxed),
        menu.fade_timeout.load(Ordering::Relaxed)
    );
}

fn reset(menu: &mut MenuUI) {
    let (mode, speed, caps, fade) = save::defaults();

    menu.mode_value = common::mode_to_enum(mode);
    menu.speed_value = common::get_speed(speed);
    menu.timeout = caps;
    menu.fade = fade;

    menu.mode.store(mode, Ordering::Relaxed);
    menu.speed.store(speed, Ordering::Relaxed);
    menu.caps_timeout.store(caps, Ordering::Relaxed);
    menu.fade_timeout.store(fade, Ordering::Relaxed);

    save(menu);
}

pub fn run(context: Context, app: MenuUI) {
    let _ = eframe::run_native(
        "auto-clicker",
        eframe::NativeOptions::default(),
        Box::new(move |cc| {
            egui_extras::install_image_loaders(&cc.egui_ctx);

            if let Ok(mut guard) = context.lock() {
                *guard = Some(cc.egui_ctx.clone());
            }

            return Ok(Box::new(app));
        }),
    );
}

impl MenuUI {
    pub fn new(
        mode: Arc<AtomicU8>, speed: Arc<AtomicU8>, caps_timeout: Arc<AtomicU64>,
        fade_timeout: Arc<AtomicU64>, exit: Arc<AtomicBool>
    ) -> Self {
        Self {
            mode_value: common::mode_to_enum(mode.load(Ordering::Relaxed)),
            mode,
            speed_value: common::get_speed(speed.load(Ordering::Relaxed)),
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
                let click_boost = ui.radio_value(&mut self.mode_value, common::Mode::ClickBoost, "Click-boost");
                let auto_click = ui.radio_value(&mut self.mode_value, common::Mode::AutoClick, "Auto-click");

                if click_boost.changed() || auto_click.changed() {
                    let mode_value = self.mode_value as u8;
                    self.mode.store(mode_value, Ordering::Relaxed);
                    save(self);
                }
            });
            ui.end_row();

            ui.add_space(20.0);

            ui.label("Speed:");
            ui.horizontal( |ui| {
                let normal = ui.radio_value(&mut self.speed_value, common::Speed::Normal, "Normal (45 clicks/s)");
                let fast = ui.radio_value(&mut self.speed_value, common::Speed::Fast, "Fast (62 clicks/s)");
                let faster = ui.radio_value(&mut self.speed_value, common::Speed::Faster, "Faster (88 clicks/s)");
                let ultra = ui.radio_value(&mut self.speed_value, common::Speed::Ultra, "Ultra (130 clicks/sec");

                if normal.changed() || fast.changed() || faster.changed() || ultra.changed() {
                    let speed_value = self.speed_value as u8;
                    self.speed.store(speed_value, Ordering::Relaxed);
                    save(self);
                }
            });
            ui.end_row();

            if common::mode_is_click_boost(self.mode.load(Ordering::Relaxed)) {
                ui.add_space(20.0);

                ui.label("Caps timeout (ms):");

                let caps_seconds = (self.timeout as f64 / 1000 as f64).to_string();
                let caps_slider = ui.add(egui::Slider::new(&mut self.timeout, 0..=15000)
                    .text(format!("({caps_seconds} seconds)"))
                    .step_by(1.0));

                if caps_slider.changed() {
                    self.caps_timeout.store(self.timeout, Ordering::Relaxed);
                    save(self);
                }

                ui.add_space(20.0);

                ui.label("Fadeout (ms):");

                let fade_seconds = (self.fade as f64 / 1000 as f64).to_string();
                let fade_slider = ui.add(egui::Slider::new(&mut self.fade, 0..=15000)
                    .text(format!("({fade_seconds} seconds)"))
                    .step_by(1.0));

                if fade_slider.changed() {
                    self.fade_timeout.store(self.fade, Ordering::Relaxed);
                    save(self);
                }
            }

            ui.add_space(30.0);
            if ui.button("Reset to defaults").clicked() {
                reset(self);
            }
            ui.end_row();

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
