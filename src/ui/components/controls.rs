//! Shared interactive controls.

use iced::widget::{Button, button};
use iced::{Color, Theme};

use crate::message::Message;

use super::icons::{IconSource, icon};

/// The signature of a button style function.
pub type ButtonStyle = fn(&Theme, button::Status) -> button::Style;

/// A 38×38 toolbar button centred around a 20px vector icon.
pub fn icon_button(
    source: IconSource,
    color: Color,
    message: Message,
    style: ButtonStyle,
) -> Button<'static, Message> {
    button(icon(source, 20.0, color))
        .width(38)
        .height(38)
        .padding(9)
        .style(style)
        .on_press(message)
}
