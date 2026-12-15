//! The compact top toolbar.

use iced::widget::{column, container, row, space, text};
use iced::{Alignment, Element, Length};

use crate::message::Message;
use crate::state::{AppState, Page};
use crate::ui::theme::{self, ThemeKind, Tokens, styles};
use crate::utils::{APP_NAME, APP_TAGLINE};

use super::controls::icon_button;
use super::icons::{IconSource, brand_mark};

/// Builds the unobtrusive toolbar shown on every page.
pub fn view<'a>(state: &'a AppState, tokens: &Tokens) -> Element<'a, Message> {
    let mut leading = row![].spacing(8).align_y(Alignment::Center);

    if state.page == Page::Settings {
        leading = leading.push(icon_button(
            IconSource::ArrowLeft,
            tokens.text_secondary,
            Message::CloseSettings,
            styles::ghost,
        ));
    }

    leading = leading.push(
        row![
            brand_mark(32.0),
            column![
                text(APP_NAME)
                    .size(18)
                    .font(theme::bold_font())
                    .color(tokens.text_primary),
                text(APP_TAGLINE).size(12).color(tokens.text_muted),
            ]
            .spacing(0),
        ]
        .spacing(10)
        .align_y(Alignment::Center),
    );

    let theme_icon = match state.theme {
        ThemeKind::Light => IconSource::Moon,
        ThemeKind::Dark => IconSource::Sun,
    };

    let fullscreen_icon = if state.is_fullscreen {
        IconSource::FullscreenExit
    } else {
        IconSource::Fullscreen
    };

    let settings_active = state.page == Page::Settings;
    let settings_style = if settings_active {
        styles::ghost_active
    } else {
        styles::ghost
    };
    let settings_color = if settings_active {
        tokens.accent
    } else {
        tokens.text_secondary
    };

    let trailing = row![
        icon_button(
            theme_icon,
            tokens.text_secondary,
            Message::ToggleTheme,
            styles::ghost,
        ),
        icon_button(
            fullscreen_icon,
            tokens.text_secondary,
            Message::ToggleFullscreen,
            styles::ghost,
        ),
        icon_button(
            IconSource::Settings,
            settings_color,
            Message::OpenSettings,
            settings_style,
        ),
    ]
    .spacing(6)
    .align_y(Alignment::Center);

    container(
        row![leading, space().width(Length::Fill), trailing]
            .align_y(Alignment::Center)
            .width(Length::Fill),
    )
    .width(Length::Fill)
    .height(60)
    .padding([0, 20])
    .style(styles::toolbar)
    .into()
}
