//! Persistent in-memory application state.

use crate::ui::theme::ThemeKind;

/// The primary pages of the application.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Page {
    /// The library landing screen.
    #[default]
    Library,
    /// The settings screen.
    Settings,
}

/// The complete state of a running Purpily window.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppState {
    /// The active colour theme.
    pub theme: ThemeKind,
    /// The page currently on screen.
    pub page: Page,
    /// Whether the window is in native fullscreen mode.
    pub is_fullscreen: bool,
    /// Whether the inline "opening is coming soon" notice is visible.
    pub open_notice_visible: bool,
}

impl Default for AppState {
    fn default() -> Self {
        Self {
            theme: ThemeKind::default(),
            page: Page::default(),
            is_fullscreen: false,
            open_notice_visible: false,
        }
    }
}

impl AppState {
    /// Switches to the opposite theme.
    pub fn toggle_theme(&mut self) {
        self.theme = self.theme.toggled();
    }

    /// Selects a theme explicitly.
    pub fn set_theme(&mut self, theme: ThemeKind) {
        self.theme = theme;
    }

    /// Opens the settings page.
    pub fn open_settings(&mut self) {
        self.page = Page::Settings;
    }

    /// Returns to the library page.
    pub fn close_settings(&mut self) {
        self.page = Page::Library;
    }

    /// Toggles fullscreen state and returns the new value.
    pub fn toggle_fullscreen(&mut self) -> bool {
        self.is_fullscreen = !self.is_fullscreen;
        self.is_fullscreen
    }

    /// Sets fullscreen state explicitly.
    pub fn set_fullscreen(&mut self, enabled: bool) {
        self.is_fullscreen = enabled;
    }

    /// Shows the inline notice about document opening.
    pub fn show_open_notice(&mut self) {
        self.open_notice_visible = true;
    }

    /// Hides the inline notice.
    pub fn dismiss_notice(&mut self) {
        self.open_notice_visible = false;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn starts_on_the_library_page_in_light_theme() {
        let state = AppState::default();

        assert_eq!(state.page, Page::Library);
        assert_eq!(state.theme, ThemeKind::Light);
        assert!(!state.is_fullscreen);
        assert!(!state.open_notice_visible);
    }

    #[test]
    fn toggles_between_light_and_dark() {
        let mut state = AppState::default();

        state.toggle_theme();
        assert_eq!(state.theme, ThemeKind::Dark);

        state.toggle_theme();
        assert_eq!(state.theme, ThemeKind::Light);
    }

    #[test]
    fn selects_theme_explicitly() {
        let mut state = AppState::default();

        state.set_theme(ThemeKind::Dark);
        assert_eq!(state.theme, ThemeKind::Dark);

        state.set_theme(ThemeKind::Dark);
        assert_eq!(state.theme, ThemeKind::Dark);
    }

    #[test]
    fn navigates_between_library_and_settings() {
        let mut state = AppState::default();

        state.open_settings();
        assert_eq!(state.page, Page::Settings);

        state.close_settings();
        assert_eq!(state.page, Page::Library);
    }

    #[test]
    fn toggles_fullscreen_flag() {
        let mut state = AppState::default();

        assert!(state.toggle_fullscreen());
        assert!(state.is_fullscreen);

        assert!(!state.toggle_fullscreen());
        assert!(!state.is_fullscreen);
    }

    #[test]
    fn shows_and_dismisses_the_open_notice() {
        let mut state = AppState::default();

        state.show_open_notice();
        assert!(state.open_notice_visible);

        state.dismiss_notice();
        assert!(!state.open_notice_visible);
    }
}
