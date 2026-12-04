mod catalog;
mod panels;
mod view;

use ely_gpui_component::{Assets, fluent2::FluentProvider};
use gpui::{App, AppContext, Bounds, TitlebarOptions, WindowBounds, WindowOptions, px, size};

fn main() {
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info")).init();
    gpui_platform::application()
        .with_assets(Assets)
        .run(|cx: &mut App| {
            FluentProvider::init(cx).expect("Fluent 2 example failed to initialize");
            let bounds = Bounds::centered(None, size(px(1440.0), px(960.0)), cx);
            let options = WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                titlebar: Some(TitlebarOptions {
                    title: Some("Fluent 2 · Ely GPUI".into()),
                    ..Default::default()
                }),
                ..Default::default()
            };
            cx.open_window(options, |window, cx| {
                #[cfg(feature = "performance-profiling")]
                window.set_debug_frame_overlay_mode(gpui::DebugFrameOverlayMode::Full);
                cx.new(|cx| view::Workbench::new(window, cx))
            })
            .expect("Fluent 2 example window failed to open");
            cx.activate(true);
        });
}
