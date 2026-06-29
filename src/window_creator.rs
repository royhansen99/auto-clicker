use std::sync::{Arc};
use winit::application::ApplicationHandler;
use winit::event::{WindowEvent, KeyEvent};
use winit::event_loop::{ActiveEventLoop, EventLoop};
use winit::window::{Window, WindowId};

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

pub trait CreatorUi {
    fn build_ui(&mut self, ui: &mut egui::Ui, _ctx: &egui::Context);

    fn keyboard_event(&self, event: KeyEvent); 
}

struct WindowCreator<T: CreatorUi> {
    render_state: Option<RenderState>,
    ui: T
}

impl<T: CreatorUi> ApplicationHandler for WindowCreator<T> {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.render_state.is_some() { return; }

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
                        self.ui.build_ui(ui, ctx);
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
                self.ui.keyboard_event(event);
            }
            // Dont need this, since mouse events are detected by rdev.
            // WindowEvent::MouseInput { state, button, .. } => {
            //     println!("{:#?} {:#?}", button, state);
            // }
            _ => {}
        }
    }
}

pub fn init<T: CreatorUi>(ui: T) {
    let mut creator = WindowCreator { ui, render_state: None };
    let event_loop = EventLoop::new().unwrap();
    let _ = event_loop.run_app(&mut creator);
}
