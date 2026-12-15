//! Vector icons and the Purpily brand mark.

use iced::widget::{Svg, svg};
use iced::{Color, Length};

/// A symbolic icon shipped in `assets/icons`.
#[derive(Debug, Clone, Copy)]
pub enum IconSource {
    /// Folder, used for the open action.
    Folder,
    /// Sun, shown when switching to the light theme.
    Sun,
    /// Crescent moon, shown when switching to the dark theme.
    Moon,
    /// Sliders, used for settings.
    Settings,
    /// Enter fullscreen.
    Fullscreen,
    /// Leave fullscreen.
    FullscreenExit,
    /// Navigate back.
    ArrowLeft,
    /// Dismiss or close.
    Close,
    /// Confirmation mark.
    Check,
}

impl IconSource {
    fn bytes(self) -> &'static [u8] {
        match self {
            Self::Folder => include_bytes!("../../../assets/icons/folder.svg").as_slice(),
            Self::Sun => include_bytes!("../../../assets/icons/sun.svg").as_slice(),
            Self::Moon => include_bytes!("../../../assets/icons/moon.svg").as_slice(),
            Self::Settings => include_bytes!("../../../assets/icons/settings.svg").as_slice(),
            Self::Fullscreen => include_bytes!("../../../assets/icons/fullscreen.svg").as_slice(),
            Self::FullscreenExit => {
                include_bytes!("../../../assets/icons/fullscreen-exit.svg").as_slice()
            }
            Self::ArrowLeft => include_bytes!("../../../assets/icons/arrow-left.svg").as_slice(),
            Self::Close => include_bytes!("../../../assets/icons/close.svg").as_slice(),
            Self::Check => include_bytes!("../../../assets/icons/check.svg").as_slice(),
        }
    }
}

/// Builds a tinted symbolic icon.
pub fn icon(source: IconSource, size: f32, color: Color) -> Svg<'static> {
    svg(svg::Handle::from_memory(source.bytes()))
        .width(Length::Fixed(size))
        .height(Length::Fixed(size))
        .style(move |_theme, _status| svg::Style { color: Some(color) })
}

/// Builds the full-colour Purpily brand mark from the original SVG.
pub fn brand_mark(size: f32) -> Svg<'static> {
    svg(svg::Handle::from_memory(
        include_bytes!("../../../assets/brand/purpily-icon.svg").as_slice(),
    ))
    .width(Length::Fixed(size))
    .height(Length::Fixed(size))
}
