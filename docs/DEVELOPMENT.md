# Development

## No local toolchain required

Purpily is developed and verified entirely through GitHub Actions. Contributors
do not need Rust, Cargo, Visual Studio, or any other toolchain installed
locally:

1. Edit files in the repository.
2. Commit and push to a branch or open a pull request against `main`.
3. GitHub Actions runs the full verification pipeline on `windows-latest`.

If you do have Rust installed, the same commands the workflow runs are:

```sh
cargo fmt --all -- --check
cargo test --all-targets --locked
cargo check --all-targets --locked
cargo build --release --locked
```

Formatting can be fixed with:

```sh
cargo fmt --all
```

## CI pipeline

`.github/workflows/ci.yml` triggers on pushes and pull requests to `main` with
read-only repository permissions. It:

1. checks out the repository;
2. installs stable Rust with the `x86_64-pc-windows-msvc` target and `rustfmt`;
3. restores Cargo dependency and build caches via `Swatinem/rust-cache`;
4. runs `cargo fmt --all -- --check`;
5. runs `cargo test --all-targets --locked`;
6. runs `cargo check --all-targets --locked`;
7. runs `cargo build --release --locked`;
8. stages `purpily.exe` with `README.md`, `LICENSE`, and the Lato font licence;
9. uploads the `dist/` folder as the `purpily-windows-x64` artifact.

The workflow uses concurrency groups to cancel superseded runs on the same ref.

## Release process

Push a version tag to publish a release:

```sh
git tag v0.1.0
git push origin v0.1.0
```

`.github/workflows/release.yml` reruns formatting, tests, and the release build,
packages the executable and notices into `purpily-windows-x64.zip`, uploads it
as a workflow artifact, and attaches it to a GitHub Release.

Before tagging, update `CHANGELOG.md` and the version in `Cargo.toml`, then
refresh `Cargo.lock` through CI so the locked build stays reproducible.

## Dependency policy

- Prefer stable, maintained crates that fit the native Rust/Iced approach.
- Avoid web views, browser engines, Electron/Tauri, and unnecessary runtimes.
- Commit `Cargo.lock`; CI builds with `--locked`.
- Add dependencies only when a phase needs them. Phase 1 uses Iced (with wgpu,
  tiny-skia, SVG, thread-pool, crisp, and web-colors features), tracing,
  tracing-subscriber, and `winresource` as a Windows build dependency.

## Working with assets

- `assets/brand/purpily-icon.svg` is the source of truth and must not be
  redrawn. Keep the original artwork intact.
- `assets/brand/purpily-icon.ico` and `assets/brand/purpily-icon-128.rgba` are
  derived from the SVG. If the SVG ever changes, regenerate both from it (the
  ICO contains 16, 24, 32, 48, 64, 128, and 256 pixel PNG-compressed entries;
  the RGBA file is 128×128 pixels, 4 bytes per pixel).
- Symbolic interface icons live in `assets/icons/` as 24×24 stroke SVGs with
  `#000000` strokes; the app tints them at runtime through theme tokens.
- Do not use emoji as application UI icons.
- Fonts live in `assets/fonts/` with their licence file.

## Code conventions

- **No hardcoded colours in components.** Add or adjust semantic tokens in
  `src/ui/theme/mod.rs`; widget-specific styling belongs in
  `src/ui/theme/styles.rs`.
- **Reuse components.** Shared controls belong in `src/ui/components/`.
- **Small modules with real implementations.** Do not create empty future-phase
  modules ahead of time.
- **Keep updates pure where possible.** State transitions on `AppState` should
  be testable without a window; window operations return `Task`s from
  `App::update`.
- **Preserve working behaviour.** Fix errors introduced in the current phase and
  keep earlier functionality intact.
- **Test what matters.** Add unit or integration tests for state logic, theme
  readability, and asset integrity as features grow.

## Adding a UI element

1. Pick colours from `theme::tokens(...)`; if a new semantic colour is needed,
   add it to `Tokens` for both themes and cover it with a contrast test.
2. Add or reuse a style function in `src/ui/theme/styles.rs`.
3. Add a message variant in `src/message.rs`.
4. Handle it in `App::update` and update state through a method on `AppState`.
5. Build the widget in the relevant page or component view.
6. Update tests and `docs/KEYBOARD_SHORTCUTS.md` if a shortcut was added.

## Troubleshooting CI

- **Formatting job fails:** run `cargo fmt --all` with a local Rust toolchain or
  fix indentation/trailing commas to match `rustfmt` output shown in the log.
- **`--locked` failure:** `Cargo.toml` changed without updating `Cargo.lock`.
- **Icon resource failure on Windows:** confirm
  `assets/brand/purpily-icon.ico` exists and `build.rs` reports a valid resource
  compile step in the log.
