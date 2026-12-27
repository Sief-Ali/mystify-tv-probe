use std::sync::Arc;

use winit::{
    application::ApplicationHandler,
    event::{ElementState, WindowEvent},
    event_loop::{ActiveEventLoop, EventLoopProxy},
    keyboard::{Key, KeyCode, NamedKey, PhysicalKey},
    window::{Window, WindowAttributes},
};

use crate::{
    api,
    config,
    renderer::GpuRenderer,
    text::{ApiView, TextPainter},
    UserEvent,
};

pub struct ProbeApp {
    proxy: EventLoopProxy<UserEvent>,
    window: Option<Arc<Window>>,
    renderer: Option<GpuRenderer>,
    text: TextPainter,
    api: ApiView,
    fetch_started: bool,
    selected_action: usize,
    diagnostics_open: bool,
}

impl ProbeApp {
    pub fn new(proxy: EventLoopProxy<UserEvent>) -> Self {
        Self {
            proxy,
            window: None,
            renderer: None,
            text: TextPainter::new(),
            api: ApiView::Idle,
            fetch_started: false,
            selected_action: 0,
            diagnostics_open: false,
        }
    }

    fn request_api(&mut self) {
        if matches!(&self.api, ApiView::Loading) {
            return;
        }

        self.api = ApiView::Loading;
        self.request_redraw();

        let proxy = self.proxy.clone();
        let url = config::API_URL.to_owned();

        let spawn_result = std::thread::Builder::new()
            .name("probe-local-api".into())
            .spawn(move || {
                let result = match tokio::runtime::Builder::new_current_thread()
                    .enable_all()
                    .build()
                {
                    Ok(runtime) => runtime.block_on(api::fetch(&url)),
                    Err(error) => Err(format!("could not start async runtime: {error}")),
                };

                let _ = proxy.send_event(UserEvent::ApiFinished(result));
            });

        if let Err(error) = spawn_result {
            self.api = ApiView::Failed(format!("could not start request thread: {error}"));
            self.request_redraw();
        }
    }

    fn request_redraw(&self) {
        if let Some(window) = &self.window {
            window.request_redraw();
        }
    }

    fn activate_selected(&mut self) {
        match self.selected_action {
            0 => self.request_api(),
            _ => {
                self.diagnostics_open = !self.diagnostics_open;
                self.request_redraw();
            }
        }
    }

    fn draw(&mut self) {
        let Some(renderer) = self.renderer.as_mut() else {
            return;
        };

        let text = self.text.paint(
            &self.api,
            config::API_URL,
            self.selected_action,
            self.diagnostics_open,
            renderer.adapter_description(),
        );
        renderer.upload_text(&text);

        if let Err(error) = renderer.render() {
            log::warn!("surface presentation failed: {error:?}");
            if matches!(
                error,
                wgpu::SurfaceError::Lost | wgpu::SurfaceError::Outdated
            ) {
                if let Some(window) = &self.window {
                    renderer.resize(window.inner_size());
                    window.request_redraw();
                }
            }
        }
    }

    fn create_window(&mut self, event_loop: &ActiveEventLoop) {
        let attributes: WindowAttributes = Window::default_attributes()
            .with_title("Mystify TV Probe")
            .with_inner_size(winit::dpi::LogicalSize::new(1280.0, 720.0));

        match event_loop.create_window(attributes) {
            Ok(window) => {
                let window = Arc::new(window);
                match pollster::block_on(GpuRenderer::new(window.clone())) {
                    Ok(renderer) => {
                        log::info!("GPU adapter: {}", renderer.adapter_description());
                        self.renderer = Some(renderer);
                    }
                    Err(error) => log::error!("GPU initialization failed: {error}"),
                }

                self.window = Some(window);
                self.request_redraw();
            }
            Err(error) => log::error!("window creation failed: {error}"),
        }
    }
}

impl ApplicationHandler<UserEvent> for ProbeApp {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.window.is_none() {
            self.create_window(event_loop);
        }

        if !self.fetch_started {
            self.fetch_started = true;
            self.request_api();
        }
    }

    fn suspended(&mut self, _event_loop: &ActiveEventLoop) {
        // Android may destroy the native window surface while the Activity is suspended.
        // Drop the wgpu surface before releasing the winit window.
        self.renderer = None;
        self.window = None;
    }

    fn user_event(&mut self, _event_loop: &ActiveEventLoop, event: UserEvent) {
        match event {
            UserEvent::ApiFinished(Ok(reply)) => self.api = ApiView::Ready(reply),
            UserEvent::ApiFinished(Err(error)) => self.api = ApiView::Failed(error),
        }
        self.request_redraw();
    }

    fn window_event(
        &mut self,
        event_loop: &ActiveEventLoop,
        window_id: winit::window::WindowId,
        event: WindowEvent,
    ) {
        if self.window.as_ref().is_some_and(|window| window.id() != window_id) {
            return;
        }

        match event {
            WindowEvent::CloseRequested => event_loop.exit(),
            WindowEvent::Resized(size) => {
                if let Some(renderer) = &mut self.renderer {
                    renderer.resize(size);
                }
                self.request_redraw();
            }
            WindowEvent::RedrawRequested => self.draw(),
            WindowEvent::KeyboardInput { event, .. }
                if event.state == ElementState::Pressed =>
            {
                match &event.logical_key {
                    Key::Named(NamedKey::BrowserBack)
                    | Key::Named(NamedKey::Escape)
                    | Key::Named(NamedKey::Backspace) => {
                        event_loop.exit();
                        return;
                    }
                    Key::Named(NamedKey::Enter) => {
                        self.activate_selected();
                        return;
                    }
                    _ => {}
                }

                match event.physical_key {
                    PhysicalKey::Code(KeyCode::ArrowLeft)
                    | PhysicalKey::Code(KeyCode::ArrowUp) => {
                        self.selected_action = 0;
                        self.request_redraw();
                    }
                    PhysicalKey::Code(KeyCode::ArrowRight)
                    | PhysicalKey::Code(KeyCode::ArrowDown) => {
                        self.selected_action = 1;
                        self.request_redraw();
                    }
                    PhysicalKey::Code(KeyCode::Space) => self.activate_selected(),
                    _ => {}
                }
            }
            _ => {}
        }
    }
}
