// コンソールの窓は、デバッグ版でも出さない (ログは %LOCALAPPDATA%\m3imdl\logs に書く)
#![windows_subsystem = "windows"]

mod assets;
mod fonts;
mod page_download;
mod page_history;
mod page_settings;
mod splash;
mod state;
mod theme_bridge;
mod view;
mod widgets;

use gpui_kit::*;

fn init_logging() {
    let dir = m3_core::paths::logs_dir();
    let _ = std::fs::create_dir_all(&dir);
    if let Ok(f) = std::fs::OpenOptions::new().create(true).append(true).open(dir.join("m3imdl.log")) {
        let _ = tracing_subscriber::fmt().with_writer(std::sync::Mutex::new(f)).with_ansi(false).with_env_filter("warn,m3imdl=info,m3_engine=info").try_init();
    }
}

fn main() {
    init_logging();
    std::panic::set_hook(Box::new(|info| tracing::error!("panic: {info}")));
    gpui_kit::application().with_assets(assets::AppAssets).run(|cx| {
        gpui_kit::init(cx);
        fonts::ensure(m3_core::i18n::resolve(&m3_core::settings::Settings::load().language), cx);
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(Bounds::centered(None, size(px(1100.0), px(760.0)), cx))),
            window_min_size: Some(size(px(800.0), px(560.0))),
            titlebar: Some(TitlebarOptions { title: Some(m3_core::i18n::APP_NAME.into()), ..Default::default() }),
            ..Default::default()
        };
        let (handle, _) = gpui_kit::open_window(options, cx, |window, cx| cx.new(|cx| splash::Shell::new(window, cx))).expect("ウィンドウを開けません");
        let main_id = handle.window_id();
        cx.on_window_closed(move |cx, id| {
            if id == main_id || cx.windows().is_empty() {
                cx.quit();
            }
        })
        .detach();
        cx.activate(true);
    });
}
