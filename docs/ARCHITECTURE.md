# Architecture

Purpily is a native Rust desktop application built with Iced 0.14. It follows a
simple unidirectional flow: user interactions produce messages, `App::update`
changes state and returns tasks, and `App::view` renders the current state.

## High-level layout

```text
src/
├── main.rs        Native entry point, logging, fonts, window settings, icon
├── lib.rs         Library root (used by the binary and integration tests)
├── app.rs         Application wiring: boot, update, view, subscriptions, theme
├── message.rs     Message enum describing every user interaction
├── state.rs       AppState, Page, and pure state transitions
├── ui/
│   ├── mod.rs
│   ├── theme/     ThemeKind, semantic colour tokens, fonts, widget styles
│   ├── components/
│   │   ├── icons.rs     Embedded SVG icons and the Purpily brand mark
│   │   ├── controls.rs  Reusable button controls
│   │   └── toolbar.rs   Compact top toolbar
│   ├── library/   Library landing screen and empty state
│   └── settings/  Settings screen (appearance, about, shortcuts)
└── utils/         Shared constants such as app name, title, and version
```

Modules are added only when they contain real behaviour. Future phases will add
document, format, rendering, and storage modules under `src/core`,
`src/formats`, `src/rendering`, and `src/storage` once they are needed.

## Application flow

`src/main.rs`:

- hides the console window in release builds on Windows;
- initialises structured logging with `tracing`;
- builds the runtime window icon from the embedded RGBA pixels;
- loads the bundled Lato fonts;
- configures a 1280×820 window that starts maximized, with a 900×640 minimum
  size and the Purpily icon;
- starts Iced with `App::new`, `App::update`, `App::view`, `App::theme`, and
  `App::subscription`.

`src/app.rs`:

- `App::update` applies each `Message` to `AppState`. Only fullscreen changes
  produce window tasks (`window::set_mode`); every other interaction is
  synchronous state work.
- `App::view` composes the toolbar, a one-pixel divider, and the active page
  inside a themed background container.
- `App::subscription` listens for global keyboard events. `F11` toggles
  fullscreen and `Esc` resolves contextually (leave fullscreen, return from
  Settings, or dismiss the inline notice).
- `App::theme` maps `ThemeKind` to a custom Iced theme.

## State

`AppState` currently holds:

| Field | Purpose |
| --- | --- |
| `theme` | Active `ThemeKind` (`Light` or `Dark`) |
| `page` | Active `Page` (`Library` or `Settings`) |
| `is_fullscreen` | Mirrors the native window fullscreen mode |
| `open_notice_visible` | Shows the inline "opening is coming soon" notice |

State transitions live as small methods on `AppState`, which keeps them easy to
unit test without a window or renderer.

## Theme system

All colours are defined once in `src/ui/theme/mod.rs` as semantic `Tokens` for
the light and dark themes. Components never hardcode colours; they read tokens
or call style functions from `src/ui/theme/styles.rs`.

- `ThemeKind::iced()` builds a custom Iced theme from the same tokens.
- `kind_of(&Theme)` and `tokens(&Theme)` recover the variant/tokens inside
  widget style callbacks, which only receive `&Theme`.
- Text and accent pairs are checked for WCAG contrast in
  `tests/theme_contrast.rs` so readability is enforced in CI.

Typography uses the bundled Lato regular and bold fonts. Fonts are registered in
`main.rs` and referenced through `theme::regular_font()` and
`theme::bold_font()`.

## Components and pages

- **Toolbar** — brand mark, wordmark, tagline, theme toggle, fullscreen toggle,
  and settings button. On the settings page it shows a back button and marks the
  settings button as active.
- **Library** — page heading plus a centered, intentional empty state with the
  brand mark, a short welcome, and the primary Open File action. Activating Open
  File reveals a dismissible inline notice; no document parsing exists yet.
- **Settings** — scrollable cards for Appearance (selectable light/dark theme
  options), About (version, tagline, stack, planned formats), and Keyboard
  shortcuts.

Components live in `src/ui/components` and take borrowed state plus tokens,
returning `Element<'_, Message>`. No widget owns application data.

## Assets and branding

```text
assets/
├── brand/
│   ├── purpily-icon.svg          Original artwork (preserved unchanged)
│   ├── purpily-icon.ico          Multi-size Windows icon derived from the SVG
│   └── purpily-icon-128.rgba     Raw 128×128 RGBA for the runtime window icon
├── fonts/
│   ├── Lato-Regular.ttf
│   ├── Lato-Bold.ttf
│   └── OFL.txt
└── icons/                        Symbolic SVG icons tinted at runtime
```

- The original SVG is embedded directly for in-app branding.
- The runtime window icon is embedded as raw RGBA pixels to avoid pulling in a
  runtime image decoder dependency.
- The `.ico` is embedded into the executable on Windows MSVC builds by
  `build.rs` using `winresource`, so Explorer and the taskbar show the Purpily
  icon.
- Symbolic icons are tinted through Iced's SVG colour filter using theme tokens.

## Build and release pipeline

- `.cargo/config.toml` enables the static MSVC runtime for
  `x86_64-pc-windows-msvc`, keeping the executable self-contained.
- `Cargo.lock` is committed so builds are reproducible.
- `.github/workflows/ci.yml` runs formatting, tests, type checks, a release
  build, and uploads the staged artifact.
- `.github/workflows/release.yml` runs on `v*` tags, packages a zip, and
  publishes a GitHub Release.

## Testing strategy

- Unit tests in `state.rs`, `app.rs`, and `ui/theme/mod.rs` cover state
  transitions, message handling, and theme round-tripping.
- `tests/theme_contrast.rs` verifies readability of both palettes.
- `tests/assets.rs` verifies the bundled SVG, ICO, RGBA icon, fonts, and icons
  are present and structurally valid.
