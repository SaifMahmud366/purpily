//! The Purpily theme system.
//!
//! Every colour and font used by the interface is defined in this module.
//! Components never hardcode colours; they read [`Tokens`] instead.

use iced::font::{Font, Weight};
use iced::theme::Palette;
use iced::{Color, Theme as IcedTheme};

pub mod styles;

/// The font family bundled with Purpily.
pub const FONT_FAMILY: &str = "Lato";

/// Returns the regular body font.
pub fn regular_font() -> Font {
    Font::with_name(FONT_FAMILY)
}

/// Returns the bold display font.
pub fn bold_font() -> Font {
    Font {
        weight: Weight::Bold,
        ..Font::with_name(FONT_FAMILY)
    }
}

/// The supported colour themes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ThemeKind {
    /// A bright, paper-like theme with soft lavender accents.
    #[default]
    Light,
    /// A calm, low-glare theme for dim environments.
    Dark,
}

impl ThemeKind {
    /// All themes in display order.
    pub const ALL: [Self; 2] = [Self::Light, Self::Dark];

    /// Human-readable theme name.
    pub fn label(self) -> &'static str {
        match self {
            Self::Light => "Light",
            Self::Dark => "Dark",
        }
    }

    /// Short description shown on the theme selector.
    pub fn description(self) -> &'static str {
        match self {
            Self::Light => "Soft lavender on paper white",
            Self::Dark => "Deep plum for late-night reading",
        }
    }

    /// Returns the opposite theme.
    pub fn toggled(self) -> Self {
        match self {
            Self::Light => Self::Dark,
            Self::Dark => Self::Light,
        }
    }

    /// Builds the Iced theme for this variant.
    pub fn iced(self) -> IcedTheme {
        IcedTheme::custom(self.name(), self.palette())
    }

    /// Builds the colour palette handed to Iced.
    pub fn palette(self) -> Palette {
        let tokens = self.tokens();

        Palette {
            background: tokens.background,
            text: tokens.text_primary,
            primary: tokens.accent,
            success: tokens.success,
            warning: tokens.warning,
            danger: tokens.danger,
        }
    }

    /// The full set of semantic colour tokens for this theme.
    pub fn tokens(self) -> Tokens {
        match self {
            Self::Light => Tokens::light(),
            Self::Dark => Tokens::dark(),
        }
    }

    fn name(self) -> &'static str {
        match self {
            Self::Light => "Purpily Light",
            Self::Dark => "Purpily Dark",
        }
    }
}

/// Semantic colours shared by every UI component.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Tokens {
    /// Main application background.
    pub background: Color,
    /// Toolbar and other raised chrome.
    pub surface: Color,
    /// Card and button surfaces.
    pub card: Color,
    /// Hairline borders and dividers.
    pub border: Color,
    /// Primary reading text.
    pub text_primary: Color,
    /// Supporting text.
    pub text_secondary: Color,
    /// Quiet captions and hints.
    pub text_muted: Color,
    /// Primary lavender accent.
    pub accent: Color,
    /// Accent while hovered.
    pub accent_hover: Color,
    /// Accent while pressed.
    pub accent_pressed: Color,
    /// Soft accent tint for selected or highlighted surfaces.
    pub accent_soft: Color,
    /// Soft accent tint while hovered.
    pub accent_soft_hover: Color,
    /// Text and icons placed on top of the accent colour.
    pub on_accent: Color,
    /// Background of the inline notice.
    pub notice_background: Color,
    /// Border of the inline notice.
    pub notice_border: Color,
    /// Positive status colour (reserved for future use).
    pub success: Color,
    /// Caution status colour (reserved for future use).
    pub warning: Color,
    /// Error status colour (reserved for future use).
    pub danger: Color,
}

impl Tokens {
    fn light() -> Self {
        Self {
            background: rgb(0xF6F3FC),
            surface: rgb(0xFCFAFF),
            card: rgb(0xFFFFFF),
            border: rgb(0xE5DDF5),
            text_primary: rgb(0x2B2440),
            text_secondary: rgb(0x5C5375),
            text_muted: rgb(0x6E6589),
            accent: rgb(0x6F50C9),
            accent_hover: rgb(0x5F42B8),
            accent_pressed: rgb(0x52379F),
            accent_soft: rgb(0xEEE8FB),
            accent_soft_hover: rgb(0xE3D9F8),
            on_accent: rgb(0xFFFFFF),
            notice_background: rgb(0xF0EBFC),
            notice_border: rgb(0xD7C9F3),
            success: rgb(0x2F7D5B),
            warning: rgb(0x9A6B1F),
            danger: rgb(0xB0443F),
        }
    }

    fn dark() -> Self {
        Self {
            background: rgb(0x17141F),
            surface: rgb(0x1E1A2A),
            card: rgb(0x241F33),
            border: rgb(0x332C48),
            text_primary: rgb(0xF1ECFB),
            text_secondary: rgb(0xC3BAD9),
            text_muted: rgb(0x9C92B8),
            accent: rgb(0xB39DF2),
            accent_hover: rgb(0xC3B0F7),
            accent_pressed: rgb(0xA58BEA),
            accent_soft: rgb(0x2E2745),
            accent_soft_hover: rgb(0x3A3157),
            on_accent: rgb(0x1B142B),
            notice_background: rgb(0x2A2340),
            notice_border: rgb(0x403566),
            success: rgb(0x6FCFA1),
            warning: rgb(0xE3B563),
            danger: rgb(0xF08A85),
        }
    }
}

/// Returns the theme variant behind an Iced theme.
pub fn kind_of(theme: &IcedTheme) -> ThemeKind {
    if theme.palette().background.r < 0.5 {
        ThemeKind::Dark
    } else {
        ThemeKind::Light
    }
}

/// Returns the colour tokens for an Iced theme.
pub fn tokens(theme: &IcedTheme) -> Tokens {
    kind_of(theme).tokens()
}

fn rgb(hex: u32) -> Color {
    let red = ((hex >> 16) & 0xFF) as f32 / 255.0;
    let green = ((hex >> 8) & 0xFF) as f32 / 255.0;
    let blue = (hex & 0xFF) as f32 / 255.0;

    Color::from_rgb(red, green, blue)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn custom_theme_round_trips_through_palette() {
        for kind in ThemeKind::ALL {
            let theme = kind.iced();
            assert_eq!(kind_of(&theme), kind);
            assert_eq!(tokens(&theme), kind.tokens());
        }
    }

    #[test]
    fn theme_toggle_is_an_involution() {
        for kind in ThemeKind::ALL {
            assert_eq!(kind.toggled().toggled(), kind);
        }
    }

    #[test]
    fn palette_uses_central_tokens() {
        for kind in ThemeKind::ALL {
            let tokens = kind.tokens();
            let palette = kind.palette();

            assert_eq!(palette.background, tokens.background);
            assert_eq!(palette.text, tokens.text_primary);
            assert_eq!(palette.primary, tokens.accent);
        }
    }
}
