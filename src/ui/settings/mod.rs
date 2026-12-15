//! The settings screen.

use iced::widget::{button, column, container, row, scrollable, space, text};
use iced::{Alignment, Element, Length};

use crate::message::Message;
use crate::state::AppState;
use crate::ui::components::icons::{IconSource, icon};
use crate::ui::theme::{self, ThemeKind, Tokens, styles};
use crate::utils::{APP_TAGLINE, APP_VERSION, PLANNED_FORMATS};

/// Builds the settings screen.
pub fn view<'a>(state: &'a AppState, tokens: &Tokens) -> Element<'a, Message> {
    let header = column![
        text("Settings")
            .size(32)
            .font(theme::bold_font())
            .color(tokens.text_primary),
        text("Make Purpily feel like yours.")
            .size(15)
            .color(tokens.text_muted),
    ]
    .spacing(6);

    let appearance = card(
        column![
            card_heading(
                "Appearance",
                "Choose the atmosphere that feels best for your eyes.",
                tokens,
            ),
            row![
                theme_option(ThemeKind::Light, state.theme, tokens),
                theme_option(ThemeKind::Dark, state.theme, tokens),
            ]
            .spacing(14)
            .width(Length::Fill),
        ]
        .spacing(16),
    );

    let about = card(
        column![
            card_heading(
                "About",
                "A calm, lightweight reader made for long comfortable sessions.",
                tokens,
            ),
            column![
                info_row("Version", APP_VERSION, tokens),
                info_row("Tagline", APP_TAGLINE, tokens),
                info_row("Built with", "Rust and Iced", tokens),
                info_row("Planned formats", PLANNED_FORMATS, tokens),
            ]
            .spacing(10),
        ]
        .spacing(16),
    );

    let shortcuts = card(
        column![
            card_heading(
                "Keyboard shortcuts",
                "A few keys to move around comfortably.",
                tokens,
            ),
            column![
                info_row("Toggle fullscreen", "F11", tokens),
                info_row("Back or dismiss", "Esc", tokens),
            ]
            .spacing(10),
        ]
        .spacing(16),
    );

    let content = container(
        column![header, appearance, about, shortcuts]
            .spacing(20)
            .width(Length::Fill),
    )
    .width(Length::Fill)
    .max_width(760)
    .padding([32, 48]);

    let centered = container(content)
        .width(Length::Fill)
        .align_x(Alignment::Center);

    scrollable(centered)
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
}

fn card<'a>(content: impl Into<Element<'a, Message>>) -> Element<'a, Message> {
    container(content)
        .width(Length::Fill)
        .padding(24)
        .style(styles::card)
        .into()
}

fn card_heading<'a>(title: &'a str, description: &'a str, tokens: &Tokens) -> Element<'a, Message> {
    column![
        text(title)
            .size(18)
            .font(theme::bold_font())
            .color(tokens.text_primary),
        text(description).size(14).color(tokens.text_secondary),
    ]
    .spacing(4)
    .into()
}

fn info_row<'a>(label: &'a str, value: &'a str, tokens: &Tokens) -> Element<'a, Message> {
    row![
        text(label).size(14).color(tokens.text_secondary),
        space().width(Length::Fill),
        text(value).size(14).color(tokens.text_primary),
    ]
    .align_y(Alignment::Center)
    .into()
}

fn theme_option<'a>(kind: ThemeKind, current: ThemeKind, tokens: &Tokens) -> Element<'a, Message> {
    let selected = kind == current;

    let icon_source = match kind {
        ThemeKind::Light => IconSource::Sun,
        ThemeKind::Dark => IconSource::Moon,
    };

    let icon_color = if selected {
        tokens.accent
    } else {
        tokens.text_secondary
    };

    let title_color = if selected {
        tokens.accent
    } else {
        tokens.text_primary
    };

    let mut title_row = row![
        icon(icon_source, 20.0, icon_color),
        text(kind.label())
            .size(15)
            .font(theme::bold_font())
            .color(title_color),
    ]
    .spacing(10)
    .align_y(Alignment::Center);

    if selected {
        title_row = title_row.push(space().width(Length::Fill));
        title_row = title_row.push(icon(IconSource::Check, 16.0, tokens.accent));
    }

    let content = column![
        title_row.width(Length::Fill),
        text(kind.description())
            .size(13)
            .color(tokens.text_secondary),
    ]
    .spacing(8);

    button(content)
        .width(Length::Fill)
        .padding(16)
        .style(if selected {
            styles::theme_option_selected
        } else {
            styles::theme_option
        })
        .on_press(Message::SetTheme(kind))
        .into()
}
