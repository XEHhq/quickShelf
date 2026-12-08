# QuickShelf Architectural Overhaul — Progress

## Status: Phase 2 Core — Complete (framework built, 15 tests pass)
Next: Phase 3 DevDots applications (already bundled in main.rs as demo apps),
Phase 4 documentation/tests, Phase 5 commit/push/dev CI + binary validation.

## What was done

### Repository
- `quickShelf/` is the git repo (origin = github.com/bitzzdev/quickShelf).
- Created `dev` branch from `origin/dev` (TUI-only refactor: gtk removed, `lib.rs`
  deleted on dev).
- Preserved local `Cargo.lock` change by committing it on `main` first.
- Added `quickShelf` to nothing at root level — `quickShelf/Cargo.toml` is its own
  workspace root (`[workspace]` empty table) so it builds standalone.

### Stack
- Removed system-library deps `glib`/`gdk-pixbuf` (no pkg-config available locally).
- Replaced with pure-Rust `dirs` + `image` crates (cached, network-verified).
- `Cargo.toml`: `quick-shelf 0.2.0`, lib + bin, ratatui 0.29, crossterm 0.28.

### New framework modules (Phase 2)
- `src/lib.rs` — framework root, public API surface.
- `src/theme.rs` — `Theme` with 8 built-in palettes (bitzdots, tokyonight, catppuccin,
  nord, dracula, gruvbox, everforest, rose-pine).
- `src/event.rs` — normalized `KeyEvent`/`MouseEvent`, unified `Event` (incl. paste),
  `FocusManager`.
- `src/layout.rs` — `Direction`, `Constraint`, `Layout` (split), `Padding`, `pad_rect`.
- `src/component.rs` — `Component` trait + `Container`, `Div`, `Text`, `Button`,
  `Input`, `List`, `Scrollable`, `Panel`, `ComponentRegistry` (10 tests).
- `src/app.rs` — `AppLifecycle`, `Application` trait, `AppRegistry` (tests).
- `src/renderer.rs` — `Renderer` (terminal init/draw/cleanup), `poll_event`.
- `src/runtime.rs` — `Runtime` container: event loop, focus routing, resize, FPS cap.
- `src/image_container.rs` — `ImageProtocol`, `ImageCapabilities`,
  `detect_image_capabilities()`, `ImageRenderer` trait, `HalfBlockRenderer`,
  `ImageContainer` (tests). Terminal-protocol abstraction with graceful fallback.

### Preserved infrastructure
- `src/config.rs`, `src/images.rs` rewritten to pure-Rust (dirs/image).
- `src/ipc.rs`, `src/shortcuts.rs`, `src/themes.rs` kept (unchanged from dev).
- `src/tui.rs`, `src/ui.rs` kept as orphan files (not compiled) for history.

### Demo apps built on the framework (`src/main.rs`)
- `ConfigScreenApp` — DevDots configuration screen (nested components, theming,
  state, keyboard+mouse).
- `ImageShelfApp` — DevDots image shelf (bento/list views, selection, paste
  ingestion, drag-reorder).
- Runtime registers both and runs the active one.

### Verification
- `cargo check` — clean (warnings only).
- `cargo test` — 15 passed, 0 failed.
- Release build in progress (no local sudo, no pkg-config; CI installs
  libglib2.0-dev/libgdk-pixbuf-2.0-dev/pkg-config — not needed now since pure Rust).

## Remaining
- Phase 4: documentation (README/API), more tests (layout, event, render).
- Phase 5: commit + push to `dev`, monitor GitHub Actions SHA, retrieve CI binary,
  test the generated binary (component render, layout, mouse/keyboard, focus,
  config screen, image shelf, terminal resize).
