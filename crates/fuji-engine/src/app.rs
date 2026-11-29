use std::sync::Arc;
use std::time::Instant;

use winit::application::ApplicationHandler;
use winit::event::WindowEvent;
use winit::event_loop::{ActiveEventLoop, EventLoop};
use winit::window::{Window, WindowId};

use crate::gfx::Gfx;

pub trait Game: 'static {
    fn new(gfx: &Gfx) -> Self;
    fn update(&mut self, dt: f32);
    fn resize(&mut self, gfx: &Gfx, width: u32, height: u32);
    fn render(
        &mut self,
        gfx: &Gfx,
        view: &wgpu::TextureView,
        depth_view: &wgpu::TextureView,
        encoder: &mut wgpu::CommandEncoder,
    );
}

struct AppState<G: Game> {
    gfx: Gfx,
    game: G,
    last_frame: Instant,
}

#[derive(Default)]
struct App<G: Game> {
    title: String,
    state: Option<AppState<G>>,
}

impl<G: Game> ApplicationHandler for App<G> {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.state.is_some() {
            return;
        }

        let window = Arc::new(
            event_loop
                .create_window(Window::default_attributes().with_title(self.title.clone()))
                .expect("failed to create window"),
        );

        let gfx = pollster::block_on(Gfx::new(window));
        gfx.window.request_redraw();
        let game = G::new(&gfx);

        self.state = Some(AppState {
            gfx,
            game,
            last_frame: Instant::now(),
        });
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _id: WindowId, event: WindowEvent) {
        let Some(state) = self.state.as_mut() else {
            return;
        };

        match event {
            WindowEvent::CloseRequested => event_loop.exit(),
            WindowEvent::Resized(size) => {
                state.gfx.resize(size.width, size.height);
                state.game.resize(&state.gfx, size.width, size.height);
            }
            WindowEvent::RedrawRequested => {
                let now = Instant::now();
                let dt = (now - state.last_frame).as_secs_f32();
                state.last_frame = now;

                state.game.update(dt);

                let Some(frame) = state.gfx.acquire_frame() else {
                    return;
                };
                let view = frame
                    .texture
                    .create_view(&wgpu::TextureViewDescriptor::default());

                let mut encoder =
                    state
                        .gfx
                        .device
                        .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                            label: Some("frame_encoder"),
                        });

                state
                    .game
                    .render(&state.gfx, &view, state.gfx.depth_view(), &mut encoder);

                state.gfx.queue.submit(Some(encoder.finish()));
                state.gfx.window.pre_present_notify();
                frame.present();

                state.gfx.window.request_redraw();
            }
            _ => {}
        }
    }
}

pub fn run<G: Game>(title: impl Into<String>) {
    let event_loop = EventLoop::new().expect("failed to create event loop");
    let mut app = App::<G> {
        title: title.into(),
        state: None,
    };
    event_loop.run_app(&mut app).expect("event loop error");
}
