# Changelog

All notable changes to Purpily are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.1.0] - 2026-12-15

### Added

- Initial Rust and Iced 0.14 desktop application targeting Windows 10/11 x64.
- Maximized native window titled "Purpily — A cozy reader" with embedded
  application icon.
- Library landing screen with Purpily branding, "Your Library" heading, and a
  welcoming empty-library state.
- Unobtrusive Open File action that explains document opening is coming soon.
- Settings screen with Light and Dark theme selection, About information, and
  keyboard shortcut reference.
- Centralized theme system with semantic colour tokens for light and dark
  palettes.
- Bundled Lato typography and original SVG interface icons.
- Brand icon moved to `assets/brand/purpily-icon.svg`, with derived Windows
  `.ico` and runtime RGBA assets.
- Native fullscreen toggle with `F11`; `Esc` leaves fullscreen, returns from
  Settings, or dismisses the inline notice.
- GitHub Actions CI workflow for formatting, tests, type checks, release
  executable build, and artifact upload.
- GitHub Actions release workflow for tag-based Windows release packages.
- Documentation covering architecture, development workflow, and shortcuts.
- Automated tests for state transitions, theme contrast, and bundled assets.

### Known limitations

- Document parsing and rendering are not implemented yet; opening a file shows
  an informational notice.
- Theme selection is kept in memory for the current session; persistence will
  arrive with the storage layer.
