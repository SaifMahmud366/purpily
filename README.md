<p align="center">
  <img src="assets/brand/purpily-icon.svg" alt="Purpily icon" width="112" height="112">
</p>

<h1 align="center">Purpily</h1>
<p align="center"><em>A cozy reader</em></p>

Purpily is a modern, lightweight, customizable desktop PDF and ebook reader for
Windows 10 and 11, written in Rust with [Iced](https://iced.rs). It is built to
feel calm and uncluttered: a quiet library, a compact toolbar, and as much room
for reading as possible.

## Design philosophy

- **Calm by default.** Soft lavender accents, generous spacing, and readable
  contrast in both light and dark themes. No loud colours or distracting motion.
- **Comfortable for long sessions.** Typography, spacing, and themes are chosen
  for extended reading rather than for visual noise.
- **Native and fast.** A single native Rust executable, lazy work, bounded
  caches, and no web view or browser engine.
- **Minimal chrome.** Controls stay compact and unobtrusive so the page remains
  the focus.
- **Consistent and reusable.** Every colour lives in the theme system, and
  interface pieces are shared components rather than copy-pasted widgets.

## Planned formats

Purpily is being built to read:

- PDF (rendered natively with PDFium)
- EPUB
- Plain text (TXT)

Document parsing and rendering are not part of the current foundation release.
In this version, choosing **Open File** shows a short inline notice explaining
that opening is coming soon.

## Building with GitHub Actions

You do not need Rust, Cargo, Visual Studio, or any other toolchain installed on
your computer. Every check and build runs on GitHub-hosted Windows runners:

1. Push a commit or open a pull request against `main`.
2. The **CI** workflow installs stable Rust (MSVC), caches Cargo dependencies
   and build artifacts, checks formatting, runs tests, type-checks the project,
   builds the release executable, and uploads the result as the
   `purpily-windows-x64` artifact.
3. Download the artifact from the workflow run's **Artifacts** section.

To publish a release package, push a tag such as `v0.1.0`. The **Release**
workflow runs the checks, builds the release executable, packages
`purpily-windows-x64.zip`, and attaches it to a GitHub Release.

The executable is linked with the static MSVC runtime so end users do not need
to install a separate Visual C++ redistributable.

## Current status

**Phase 1 — Foundation, branding, and build pipeline** is complete:

- Native Iced application with a maximized initial window and custom icon.
- Library landing screen with an intentional empty-library state.
- Light and dark lavender themes with centralized colour tokens and contrast
  tests.
- Settings screen with working theme selection and an About section.
- Native fullscreen with `F11` (and `Esc` to leave fullscreen).
- Branding assets in `assets/brand/`, custom Lato typography, and SVG interface
  icons.
- Windows CI and release workflows.

See [CHANGELOG.md](CHANGELOG.md) for the full history and
[docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) for how the project is organised.

## Project layout

```text
purpily/
├── .github/workflows/     CI and release pipelines
├── assets/
│   ├── brand/             Original SVG plus derived Windows icon assets
│   ├── fonts/             Bundled Lato fonts and their OFL licence
│   └── icons/             Symbolic interface icons
├── docs/                  Architecture, development, and shortcut notes
├── src/
│   ├── main.rs            Native entry point and window setup
│   ├── lib.rs             Library root for tests and binaries
│   ├── app.rs             Boot, update, view, subscriptions, theme
│   ├── message.rs         Application messages
│   ├── state.rs           In-memory application state
│   ├── ui/                Theme, shared components, library, settings
│   └── utils/             Shared constants
└── tests/                 Asset and theme contrast tests
```

## Fonts and licence

Purpily bundles [Lato](https://www.lato-fonts.com/) by Łukasz Dziedzic under the
SIL Open Font License 1.1; see `assets/fonts/OFL.txt`. The original Purpily
icon artwork is preserved in `assets/brand/purpily-icon.svg`.

Purpily is free software licensed under the GNU General Public License v3.0 or
later. See [LICENSE](LICENSE).
