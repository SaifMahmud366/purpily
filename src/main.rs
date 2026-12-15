#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use iced::Size;
use iced::window;
use purpily::app::App;
use purpily::ui::theme;

const ICON_SIZE: u32 = 128;
const ICON_PIXELS: &[u8] = include_bytes!("../assets/brand/purpily-icon-128.rgba");

fn main() -> iced::Result {
    init_logging();

    tracing::info!(
        version = env!("CARGO_PKG_VERSION"),
        "starting {}",
        purpily::utils::APP_NAME
    );

    let icon = window::icon::from_rgba(ICON_PIXELS.to_vec(), ICON_SIZE, ICON_SIZE)
        .inspect_err(|error| tracing::warn!(%error, "could not load window icon"))
        .ok();

    let window_settings = window::Settings {
        size: Size::new(1280.0, 820.0),
        maximized: true,
        min_size: Some(Size::new(900.0, 640.0)),
        icon,
        ..window::Settings::default()
    };

    iced::application(App::new, App::update, App::view)
        .title(purpily::utils::APP_TITLE)
        .theme(App::theme)
        .subscription(App::subscription)
        .default_font(theme::regular_font())
        .font(include_bytes!("../assets/fonts/Lato-Regular.ttf").as_slice())
        .font(include_bytes!("../assets/fonts/Lato-Bold.ttf").as_slice())
        .window(window_settings)
        .antialiasing(true)
        .run()
}

fn init_logging() {
    let _ = tracing_subscriber::fmt()
        .with_max_level(tracing::Level::INFO)
        .with_target(false)
        .try_init();
}
