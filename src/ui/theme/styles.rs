//! Reusable widget styles derived from the theme tokens.

use iced::widget::{button, container};
use iced::{Border, Color, Shadow, Theme};

use super::tokens;

/// The root application background.
pub fn background(theme: &Theme) -> container::Style {
    let tokens = tokens(theme);

    container::Style {
        background: Some(tokens.background.into()),
        text_color: Some(tokens.text_primary),
        ..container::Style::default()
    }
}

/// The compact top toolbar.
pub fn toolbar(theme: &Theme) -> container::Style {
    let tokens = tokens(theme);

    container::Style {
        background: Some(tokens.surface.into()),
        text_color: Some(tokens.text_primary),
        ..container::Style::default()
    }
}

/// A one-pixel divider.
pub fn divider(theme: &Theme) -> container::Style {
    container::Style {
        background: Some(tokens(theme).border.into()),
        ..container::Style::default()
    }
}

/// A calm, bordered settings card.
pub fn card(theme: &Theme) -> container::Style {
    let tokens = tokens(theme);

    container::Style {
        background: Some(tokens.card.into()),
        text_color: Some(tokens.text_primary),
        border: border(1.0, tokens.border, 16.0),
        ..container::Style::default()
    }
}

/// The inline notice shown below the empty-state action.
pub fn notice(theme: &Theme) -> container::Style {
    let tokens = tokens(theme);

    container::Style {
        background: Some(tokens.notice_background.into()),
        text_color: Some(tokens.text_primary),
        border: border(1.0, tokens.notice_border, 12.0),
        ..container::Style::default()
    }
}

/// The main lavender action button.
pub fn primary(theme: &Theme, status: button::Status) -> button::Style {
    let tokens = tokens(theme);

    let (background, text_color) = match status {
        button::Status::Active => (tokens.accent, tokens.on_accent),
        button::Status::Hovered => (tokens.accent_hover, tokens.on_accent),
        button::Status::Pressed => (tokens.accent_pressed, tokens.on_accent),
        button::Status::Disabled => (tokens.accent_soft, tokens.text_muted),
    };

    button::Style {
        background: Some(background.into()),
        text_color,
        border: border(0.0, Color::TRANSPARENT, 12.0),
        shadow: Shadow::default(),
        ..button::Style::default()
    }
}

/// A quiet toolbar icon button.
pub fn ghost(theme: &Theme, status: button::Status) -> button::Style {
    icon_button_style(theme, status, None)
}

/// A toolbar icon button that represents the active page.
pub fn ghost_active(theme: &Theme, status: button::Status) -> button::Style {
    let tokens = tokens(theme);
    icon_button_style(theme, status, Some(tokens.accent_soft))
}

/// A borderless small button used inside notices.
pub fn subtle(theme: &Theme, status: button::Status) -> button::Style {
    let tokens = tokens(theme);

    let background = match status {
        button::Status::Hovered => Some(tokens.accent_soft.into()),
        button::Status::Pressed => Some(tokens.accent_soft_hover.into()),
        button::Status::Active | button::Status::Disabled => None,
    };

    button::Style {
        background,
        text_color: tokens.text_secondary,
        border: border(0.0, Color::TRANSPARENT, 8.0),
        shadow: Shadow::default(),
        ..button::Style::default()
    }
}

/// An unselected theme option card.
pub fn theme_option(theme: &Theme, status: button::Status) -> button::Style {
    let tokens = tokens(theme);

    let (background, border_color) = match status {
        button::Status::Hovered | button::Status::Pressed => (tokens.accent_soft, tokens.accent),
        button::Status::Active | button::Status::Disabled => (tokens.card, tokens.border),
    };

    button::Style {
        background: Some(background.into()),
        text_color: tokens.text_primary,
        border: border(1.0, border_color, 14.0),
        shadow: Shadow::default(),
        ..button::Style::default()
    }
}

/// The currently selected theme option card.
pub fn theme_option_selected(theme: &Theme, status: button::Status) -> button::Style {
    let tokens = tokens(theme);

    let background = match status {
        button::Status::Hovered | button::Status::Pressed => tokens.accent_soft_hover,
        button::Status::Active | button::Status::Disabled => tokens.accent_soft,
    };

    button::Style {
        background: Some(background.into()),
        text_color: tokens.text_primary,
        border: border(1.5, tokens.accent, 14.0),
        shadow: Shadow::default(),
        ..button::Style::default()
    }
}

fn icon_button_style(
    theme: &Theme,
    status: button::Status,
    resting: Option<Color>,
) -> button::Style {
    let tokens = tokens(theme);

    let background = match status {
        button::Status::Hovered => Some(tokens.accent_soft.into()),
        button::Status::Pressed => Some(tokens.accent_soft_hover.into()),
        button::Status::Active | button::Status::Disabled => resting.map(Into::into),
    };

    button::Style {
        background,
        text_color: tokens.text_secondary,
        border: border(0.0, Color::TRANSPARENT, 10.0),
        shadow: Shadow::default(),
        ..button::Style::default()
    }
}

fn border(width: f32, color: Color, radius: f32) -> Border {
    Border {
        color,
        width,
        radius: radius.into(),
    }
}
