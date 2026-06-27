use std::sync::{Arc, mpsc};
use std::time;
use rdev::{Key};
use std::sync::atomic::{Ordering};
use winit::application::ApplicationHandler;
use winit::event::{WindowEvent, ElementState, KeyEvent};
use winit::event_loop::{ActiveEventLoop, EventLoop};
use winit::keyboard::{PhysicalKey, KeyCode};
use winit::window::{Window, WindowId};
use egui::{Frame, Color32, CornerRadius, Margin, Stroke, RichText};
use super::app;

// Holds GPU resources once the window is physically created by the OS
struct RenderState {
    window: Arc<Window>,
    surface: wgpu::Surface<'static>,
    device: wgpu::Device,
    queue: wgpu::Queue,
    config: wgpu::SurfaceConfiguration,
    egui_state: egui_winit::State,
    egui_renderer: egui_wgpu::Renderer,
}

struct Menu {
    app: Arc<app::App>,

    render_state: Option<RenderState>,
    mode_value: app::Mode,
    speed_value: app::Speed,
    timeout: u64,
    fade: u64,
    ui_queue_tx: mpsc::Sender<rdev::Event>
}

impl ApplicationHandler for Menu {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.render_state.is_some() {
            return;
        }

        // 1. Initialize Window
        let window_attributes = Window::default_attributes().with_title("auto-clicker");
        let window = Arc::new(event_loop.create_window(window_attributes).unwrap());

        // 2. Initialize Core WGPU Resources
        let instance = wgpu::Instance::new(&wgpu::InstanceDescriptor {
            backends: wgpu::Backends::PRIMARY, 
            flags: wgpu::InstanceFlags::empty(), 
            memory_budget_thresholds: wgpu::MemoryBudgetThresholds::default(),
            backend_options: wgpu::BackendOptions::default(), 
        });

        let surface = instance.create_surface(window.clone()).unwrap();

        let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::default(),
            compatible_surface: Some(&surface),
            force_fallback_adapter: false,
        })).unwrap();

        let (device, queue) = pollster::block_on(adapter.request_device(
            &wgpu::DeviceDescriptor {
                label: Some("Device Descriptor"),
                required_features: wgpu::Features::empty(),
                // required_limits: wgpu::Limits::default(),
                required_limits: wgpu::Limits {
                    // Forcefully constrain the internal binding alignment layouts
                    max_bind_groups: 4,
                    max_vertex_buffers: 2,
                    // Use standard webgl limits for everything else
                    ..wgpu::Limits::downlevel_webgl2_defaults()
                },
                memory_hints: wgpu::MemoryHints::MemoryUsage,
                experimental_features: wgpu::ExperimentalFeatures::disabled(),
                trace: wgpu::Trace::Off
            },
        )).unwrap();

        // 3. Configure Surface Dimensions
        let size = window.inner_size();
        let surface_caps = surface.get_capabilities(&adapter);
        let texture_format = surface_caps.formats[0];

        let config = wgpu::SurfaceConfiguration {
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            format: texture_format,
            width: size.width,
            height: size.height,
            present_mode: wgpu::PresentMode::Fifo,
            alpha_mode: surface_caps.alpha_modes[0],
            view_formats: vec![],
            desired_maximum_frame_latency: 1,
        };
        surface.configure(&device, &config);

        // 4. Hook egui Framework Contexts
        let egui_ctx = egui::Context::default();

        egui_extras::install_image_loaders(&egui_ctx);

        let viewport_id = egui_ctx.viewport_id();
        
        let egui_state = egui_winit::State::new(
            egui_ctx,
            viewport_id,
            &window,
            None,
            None,
            None,
        );

        let egui_renderer = egui_wgpu::Renderer::new(
            &device, texture_format, egui_wgpu::RendererOptions::default()
        );

        // Save allocated objects back to App
        self.render_state = Some(RenderState {
            window,
            surface,
            device,
            queue,
            config,
            egui_state,
            egui_renderer,
        });
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _id: WindowId, event: WindowEvent) {
        let state = match &mut self.render_state {
            Some(s) => s,
            None => return,
        };

        // Forward window events directly to egui-winit
        let _response = state.egui_state.on_window_event(&state.window, &event);
        // if _response.consumed {
        //     return; // Key press / click targeted a UI component, skip other logic
        // }

        match event {
            WindowEvent::CloseRequested => {
                event_loop.exit();
            }
            WindowEvent::Resized(new_size) => {
                if new_size.width > 0 && new_size.height > 0 {
                    state.config.width = new_size.width;
                    state.config.height = new_size.height;
                    state.surface.configure(&state.device, &state.config);
                    state.window.request_redraw();
                }
            }
            WindowEvent::RedrawRequested => {
                let mut state = self.render_state.take().unwrap();

                // Prepare immediate mode UI data
                let raw_input = state.egui_state.take_egui_input(&state.window);
                
                let full_output = state.egui_state.egui_ctx().run(raw_input, |ctx| {
                    egui::CentralPanel::default().show(ctx, |ui| {
                        self.build_ui(ui, ctx);
                    });
                });

                // Convert UI tree nodes into triangles wgpu understands
                state.egui_state.handle_platform_output(&state.window, full_output.platform_output);

                let tris = state.egui_state.egui_ctx().tessellate(full_output.shapes, full_output.pixels_per_point);

                // Fetch target frame texture to write into
                let output = match state.surface.get_current_texture() {
                    Ok(frame) => frame,
                    Err(wgpu::SurfaceError::Outdated) => {
                        state.surface.configure(&state.device, &state.config);
                        self.render_state = Some(state);
                        return;
                    }
                    Err(e) => {
                        eprintln!("Surface error: {:?}", e);
                        self.render_state = Some(state);
                        return;
                    }
                };

                let view = output.texture.create_view(&wgpu::TextureViewDescriptor::default());
                let mut encoder = state.device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
                    label: Some("Render Encoder"),
                });

                let screen_descriptor = egui_wgpu::ScreenDescriptor {
                    size_in_pixels: [state.config.width, state.config.height],
                    pixels_per_point: full_output.pixels_per_point,
                };

                // Update fonts and auxiliary textures used inside egui panels
                for (id, image_delta) in &full_output.textures_delta.set {
                    state.egui_renderer.update_texture(&state.device, &state.queue, *id, image_delta);
                }

                state.egui_renderer.update_buffers(
                    &state.device,
                    &state.queue,
                    &mut encoder,
                    &tris,
                    &screen_descriptor,
                );

                // Render Pass execution block
                {
                    let mut render_pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                        label: Some("egui Main Pass"),
                        color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                            depth_slice: None,
                            view: &view,
                            resolve_target: None,
                            ops: wgpu::Operations {
                                load: wgpu::LoadOp::Clear(wgpu::Color { r: 0.1, g: 0.1, b: 0.1, a: 1.0 }),
                                store: wgpu::StoreOp::Store,
                            },
                        })],
                        depth_stencil_attachment: None,
                        timestamp_writes: None,
                        occlusion_query_set: None,
                    }).forget_lifetime();

                    state.egui_renderer.render(&mut render_pass, &tris, &screen_descriptor);
                }

                state.queue.submit(std::iter::once(encoder.finish()));
                output.present();

                // clear deleted textures:
                for id in &full_output.textures_delta.free {
                    state.egui_renderer.free_texture(id);
                }

                // 1. Process the window event and catch the response
                let response = state.egui_state.on_window_event(&state.window, &event);
                if response.consumed {
                    self.render_state = Some(state);
                    return; 
                }

                // 🌟 Add this line to handle input-driven repainting reactively:
                if response.repaint {
                    state.window.request_redraw();
                }

                self.render_state = Some(state);
            }
            WindowEvent::KeyboardInput { event, .. } => {
                self.keyboard_event(event);
            }
            // Dont need this, since mouse events are detected by rdev.
            // WindowEvent::MouseInput { state, button, .. } => {
            //     println!("{:#?} {:#?}", button, state);
            // }
            _ => {}
        }
    }
}

impl Menu {
    pub fn new(
        app: Arc<app::App>,
        ui_queue_tx: mpsc::Sender<rdev::Event>,
    ) -> Self {
        let app_ref = app.clone();

        Self {
            app: app_ref,
            render_state: None,
            mode_value: app::mode_to_enum(app.mode.load(Ordering::Relaxed)),
            speed_value: app::get_speed(app.speed.load(Ordering::Relaxed)),
            timeout: app.hotkey_timeout.load(Ordering::Relaxed),
            fade: app.fade_timeout.load(Ordering::Relaxed),
            ui_queue_tx
        }
    }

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

pub fn init(
    app: Arc<app::App>,
    ui_queue_tx: mpsc::Sender<rdev::Event>,
) {
    let event_loop = EventLoop::new().unwrap();
    let mut app = Menu::new(app, ui_queue_tx);
    let _ = event_loop.run_app(&mut app);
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
