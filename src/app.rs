//! Application wiring: boot, update, view, subscription and theme.

use iced::keyboard;
use iced::widget::{column, container, space};
use iced::{Element, Length, Subscription, Task, Theme, window};

use crate::message::Message;
use crate::state::{AppState, Page};
use crate::ui::components;
use crate::ui::library;
use crate::ui::settings;
use crate::ui::theme::styles;

/// The Purpily application.
pub struct App;

impl App {
    /// Creates the initial application state.
    pub fn new() -> AppState {
        AppState::default()
    }

    /// Applies a message to the state and returns any window tasks.
    pub fn update(state: &mut AppState, message: Message) -> Task<Message> {
        match message {
            Message::ToggleTheme => {
                state.toggle_theme();
                Task::none()
            }
            Message::SetTheme(theme) => {
                state.set_theme(theme);
                Task::none()
            }
            Message::OpenSettings => {
                state.open_settings();
                Task::none()
            }
            Message::CloseSettings => {
                state.close_settings();
                Task::none()
            }
            Message::OpenFileRequested => {
                state.show_open_notice();
                Task::none()
            }
            Message::DismissNotice => {
                state.dismiss_notice();
                Task::none()
            }
            Message::ToggleFullscreen => {
                let enabled = state.toggle_fullscreen();
                set_fullscreen_mode(enabled)
            }
            Message::Escape => {
                if state.is_fullscreen {
                    state.set_fullscreen(false);
                    set_fullscreen_mode(false)
                } else if state.page == Page::Settings {
                    state.close_settings();
                    Task::none()
                } else {
                    state.dismiss_notice();
                    Task::none()
                }
            }
        }
    }

    /// Builds the current window contents.
    pub fn view(state: &AppState) -> Element<'_, Message> {
        let tokens = state.theme.tokens();

        let content: Element<'_, Message> = match state.page {
            Page::Library => library::view(state, &tokens),
            Page::Settings => settings::view(state, &tokens),
        };

        let layout = column![
            components::toolbar::view(state, &tokens),
            container(space().height(1))
                .width(Length::Fill)
                .height(1)
                .style(styles::divider),
            content,
        ];

        container(layout)
            .width(Length::Fill)
            .height(Length::Fill)
            .style(styles::background)
            .into()
    }

    /// Subscribes to global keyboard shortcuts.
    pub fn subscription(_state: &AppState) -> Subscription<Message> {
        keyboard::listen().filter_map(|event| match event {
            keyboard::Event::KeyPressed {
                modified_key,
                repeat: false,
                ..
            } => match modified_key {
                keyboard::Key::Named(keyboard::key::Named::F11) => Some(Message::ToggleFullscreen),
                keyboard::Key::Named(keyboard::key::Named::Escape) => Some(Message::Escape),
                _ => None,
            },
            _ => None,
        })
    }

    /// Supplies the active Iced theme.
    pub fn theme(state: &AppState) -> Theme {
        state.theme.iced()
    }
}

fn set_fullscreen_mode(enabled: bool) -> Task<Message> {
    let mode = if enabled {
        window::Mode::Fullscreen
    } else {
        window::Mode::Windowed
    };

    window::latest().and_then(move |id| window::set_mode(id, mode))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::theme::ThemeKind;

    #[test]
    fn theme_messages_update_state() {
        let mut state = AppState::default();

        let _ = App::update(&mut state, Message::ToggleTheme);
        assert_eq!(state.theme, ThemeKind::Dark);
        assert_eq!(
            App::theme(&state).palette().background,
            ThemeKind::Dark.tokens().background
        );

        let _ = App::update(&mut state, Message::SetTheme(ThemeKind::Light));
        assert_eq!(state.theme, ThemeKind::Light);
    }

    #[test]
    fn open_file_request_shows_and_dismisses_notice() {
        let mut state = AppState::default();

        let _ = App::update(&mut state, Message::OpenFileRequested);
        assert!(state.open_notice_visible);

        let _ = App::update(&mut state, Message::DismissNotice);
        assert!(!state.open_notice_visible);
    }

    #[test]
    fn escape_leaves_settings_then_exits_fullscreen() {
        let mut state = AppState::default();
        state.open_settings();
        state.toggle_fullscreen();

        let _ = App::update(&mut state, Message::Escape);
        assert!(!state.is_fullscreen);
        assert_eq!(state.page, Page::Settings);

        let _ = App::update(&mut state, Message::Escape);
        assert_eq!(state.page, Page::Library);
    }

    #[test]
    fn escape_dismisses_notice_on_library() {
        let mut state = AppState::default();
        state.show_open_notice();

        let _ = App::update(&mut state, Message::Escape);
        assert!(!state.open_notice_visible);
    }
}
