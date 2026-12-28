mod api;
mod app;
mod config;
mod renderer;
mod text;

use winit::event_loop::EventLoop;

pub(crate) enum UserEvent {
    ApiFinished(Result<api::ApiReply, String>),
}

/// Starts the probe as a desktop app. Useful for developing on Linux before installing the APK.
pub fn run_desktop() -> Result<(), String> {
    let event_loop = EventLoop::<UserEvent>::with_user_event()
        .build()
        .map_err(|error| format!("could not create the event loop: {error}"))?;
    run(event_loop)
}

fn run(event_loop: EventLoop<UserEvent>) -> Result<(), String> {
    let mut application = app::ProbeApp::new(event_loop.create_proxy());
    event_loop
        .run_app(&mut application)
        .map_err(|error| format!("event loop failed: {error}"))
}

#[cfg(target_os = "android")]
#[no_mangle]
pub fn android_main(app: winit::platform::android::activity::AndroidApp) {
    use winit::platform::android::EventLoopBuilderExtAndroid;

    android_logger::init_once(
        android_logger::Config::default().with_max_level(log::LevelFilter::Info),
    );
    log::info!("Starting Mystify TV Probe");

    let mut builder = EventLoop::<UserEvent>::with_user_event();
    builder.with_android_app(app);

    match builder.build().map_err(|error| error.to_string()).and_then(run) {
        Ok(()) => log::info!("Mystify TV Probe stopped"),
        Err(error) => log::error!("Mystify TV Probe failed: {error}"),
    }
}
