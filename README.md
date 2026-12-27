# QuickShelf

Lightweight, extensible terminal UI (TUI) framework and application container
for Linux under [XEH HQ](https://github.com/xehhq). Build custom TUI
applications, file managers, configuration screens, image browsers, and
interactive menus without modifying the core framework.

## Repository

- Local: `~/org/DOTS/quickShell/`
- GitHub: https://github.com/xehhq/quickShelf.git
- GitLab: https://gitlab.com/xehhq/quickShelf.git

## Branches

- `dev` — active development, testing, optimization
- `pre-prod` — validated release candidates awaiting human verification
- `prod` — stable production and release branch

## Framework features

- Component model: containers, divs, buttons, inputs, lists, panels, images
- Nested layouts, dynamic sizing, scrolling, alignment, padding, margins,
  borders, styling
- Mouse and keyboard interaction with focus management
- Configurable handlers: `onClick`, `onHover`, `onScroll`, `onKeyPress`
- Custom components, plugins, themes, and application state
- Application registration, loading, navigation, lifecycle, resource management
- Configuration-driven development (TOML, no recompile)
- Controlled external command execution (shortcuts)
- Terminal image rendering with capability detection, caching, scaling, and
  graceful fallback

QuickShelf is application-agnostic. Nothing is hardcoded to a specific
deployment; DEVdots-specific logic lives exclusively in the `DEVdots/`
repository.

## Build

```sh
cargo build --release          # optimized binary
cargo test                     # unit + doc tests
```

The release binary is a single stripped ELF (~0.8 MB) with no GTK or GUI
dependencies — suitable for low-resource Linux systems.

## Example

```rust
use quickshelf::{App, AppConfig};
use quickshelf::component::{Component, ComponentId};
use quickshelf::event::{Event, EventOutcome};
use quickshelf::state::AppState;
use quickshelf::component::TerminalBackend;
use ratatui::Frame;

struct Hello;
impl Component for Hello {
    fn id(&self) -> ComponentId { ComponentId::new("hello") }
    fn render(&self, frame: &mut Frame<'_>, area: ratatui::layout::Rect, _state: &AppState) {
        let _ = (frame, area);
    }
    fn handle_event(&mut self, _event: &Event, _state: &mut AppState) -> EventOutcome {
        EventOutcome::Ignored
    }
}

fn main() -> std::io::Result<()> {
    let mut app = App::new()?;
    app.add_component(Box::new(Hello));
    app.run()
}
```

## Window sizing

QuickShelf defaults to **Solid** mode, which keeps the terminal's size.
A **Flexible** app can fit its width, height, or both. On a dedicated Kitty
window, set `QUICKSHELF_WINDOW_MODE=flexible` and expose that window's private
socket through `QUICKSHELF_RESIZE_SOCKET`. The controller targets its own
`KITTY_WINDOW_ID`. The legacy `QUICKSHELF_FLEXIBLE=true` flag also works when the
explicit mode is unset. Inline sessions keep their current dimensions.

Use `layout::MainContent` to split a component into the frame, header, main
content and footer. Draw the border and title in `areas.frame` and the
content component or div in `areas.main_content`. The margin stays outside
the border, and the padding stays inside it.

In `after_render`, pass the intrinsic size of the main content before viewport
clipping. The window controller reserves the surrounding space separately.
For example, a list launcher with a fixed width can use:

```rust
use quickshelf::{
    layout::{MainContent, Margin},
    window::{FitAxis, FlexibleWindow},
};

let layout = MainContent {
    margin: Margin::new(2, 1),
    padding: Margin::new(2, 1),
    border: 1,
    header_rows: 3,
    footer_rows: 1,
};
if let Some(mut window) = FlexibleWindow::from_env() {
    window.fit_main_content((0, 14), layout, FitAxis::Fixed, FitAxis::Content { min: 1, max: 24 });
}
```

Store the controller on the component to coalesce resize requests.
Use `FitAxis::Content` on each axis that should follow the content.

## CI/CD

GitHub Actions runs on `dev`: format, lint, static analysis, security scan,
debug/release builds, unit/integration/e2e tests, component rendering, terminal
resizing, mouse/keyboard interaction, lifecycle, config parsing, persistence,
plugins, image loading/rendering/caching/fallbacks, and cross-repository binary
compatibility with DEVdots.

GitLab is used exclusively for source-code synchronization (mirror).

## License

See `LICENSE`.

## QuickShelf binaries

The QuickShelf repository publishes the x86-64 Linux runtime to
`ghcr.io/xehhq/quickshelf-dist`. Use `channel-dev` for the current development
build or `sha-<commit>` for a specific build. QuickShelf GitHub Releases also
provides the executable and its SHA-256 checksum.
