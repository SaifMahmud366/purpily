//! Application messages.

use crate::ui::theme::ThemeKind;

/// Every interaction that can change application state.
#[derive(Debug, Clone)]
pub enum Message {
    /// Switch between the light and dark themes.
    ToggleTheme,
    /// Select a specific theme.
    SetTheme(ThemeKind),
    /// Open the settings page.
    OpenSettings,
    /// Return from the settings page to the library.
    CloseSettings,
    /// The user asked to open a document.
    OpenFileRequested,
    /// Dismiss the inline notice.
    DismissNotice,
    /// Toggle native fullscreen mode.
    ToggleFullscreen,
    /// The Escape key was pressed.
    Escape,
}
