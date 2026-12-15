//! The library landing screen.

use iced::widget::{button, column, container, row, text};
use iced::{Alignment, Element, Length};

use crate::message::Message;
use crate::state::AppState;
use crate::ui::components::icons::{IconSource, brand_mark, icon};
use crate::ui::theme::{self, Tokens, styles};

/// Builds the library screen, including the welcoming empty state.
pub fn view<'a>(state: &'a AppState, tokens: &Tokens) -> Element<'a, Message> {
    let header = column![
        text("Your Library")
            .size(32)
            .font(theme::bold_font())
            .color(tokens.text_primary),
        text("A calm corner for everything you read.")
            .size(15)
            .color(tokens.text_muted),
    ]
    .spacing(6);

    let open_button = button(
        row![
            icon(IconSource::Folder, 18.0, tokens.on_accent),
            text("Open File").size(15).font(theme::bold_font()),
        ]
        .spacing(9)
        .align_y(Alignment::Center),
    )
    .padding([12, 22])
    .style(styles::primary)
    .on_press(Message::OpenFileRequested);

    let mut actions = column![open_button].spacing(16).align_x(Alignment::Center);

    if state.open_notice_visible {
        actions = actions.push(open_notice(tokens));
    }

    let empty_state = column![
        brand_mark(104.0),
        column![
            text("Your shelves are empty")
                .size(24)
                .font(theme::bold_font())
                .color(tokens.text_primary),
            text(
                "Your library is ready for its first book. \
                 PDF, EPUB, and TXT support is on the way.",
            )
            .size(15)
            .color(tokens.text_secondary)
            .width(Length::Fixed(440.0))
            .align_x(Alignment::Center),
        ]
        .spacing(8)
        .align_x(Alignment::Center),
        actions,
    ]
    .spacing(22)
    .align_x(Alignment::Center);

    let body = container(empty_state)
        .width(Length::Fill)
        .height(Length::Fill)
        .align_x(Alignment::Center)
        .align_y(Alignment::Center);

    let content = container(column![header, body].spacing(28).height(Length::Fill))
        .width(Length::Fill)
        .max_width(1080)
        .padding([32, 48]);

    container(content)
        .width(Length::Fill)
        .height(Length::Fill)
        .align_x(Alignment::Center)
        .into()
}

fn open_notice<'a>(tokens: &Tokens) -> Element<'a, Message> {
    container(
        row![
            text("Opening documents isn't available yet — it's coming very soon.")
                .size(14)
                .color(tokens.text_primary)
                .width(Length::Fill),
            button(icon(IconSource::Close, 16.0, tokens.text_secondary))
                .padding(6)
                .style(styles::subtle)
                .on_press(Message::DismissNotice),
        ]
        .spacing(12)
        .align_y(Alignment::Center),
    )
    .width(Length::Fixed(480.0))
    .padding([10, 14])
    .style(styles::notice)
    .into()
}
