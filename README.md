# QuickShelf — Extensible TUI Application Container

QuickShelf is a reusable terminal UI framework for building mouse-and-keyboard-driven
Linux terminal applications. It provides the UI infrastructure (component system,
layout engine, event handling, focus management, application lifecycle, theming)
while individual applications supply their own functionality.

Think of QuickShelf as a container in which developers can build and run completely
different TUI applications: file managers, configuration screens, image shelves,
developer utilities, dashboards, launchers, and system management interfaces.

## Architecture

QuickShelf is organized around a modular application architecture:

1. **Terminal rendering engine** (`renderer`) — ratatui + crossterm, alternate screen,
   mouse capture, bracketed paste, resize handling.
2. **Component and layout management** (`component`, `layout`) — DIY composable UI
   system: containers, divs, buttons, text, inputs, lists, scrollable areas, panels.
3. **Mouse and keyboard event handling** (`event`) — hover, click, right-click, scroll,
   navigation, shortcuts, focus management, tab-based navigation.
4. **Application lifecycle management** (`app`, `runtime`) — `Application` trait,
   registry, activate/deactivate, update/render loop.
5. **Theme and styling infrastructure** (`theme`) — built-in palettes and live theming.
6. **Image-container infrastructure** (`image_container`) — terminal image-protocol
   abstraction with graceful half-block fallback.

Applications register with the `Runtime` container and implement the `Application`
trait. Application logic stays separate from framework logic.

## Component API (DIY UI system)

Build interfaces programmatically from composable components:

```rust
use quick_shelf::{
    component::{Button, Container, List, Panel, Text},
    event::{KeyEvent, MouseEvent},
    runtime::Runtime,
    theme::Theme,
    app::Application,
};
use ratatui::Frame;
use ratatui::layout::Rect;

struct MyApp { /* ... */ }

impl Application for MyApp {
    fn name(&self) -> &'static str { "my-app" }
    fn theme(&self) -> &Theme { &Theme::default() }
    fn handle_key(&mut self, key: quick_shelf::event::KeyEvent) -> bool {
        matches!(key, quick_shelf::event::KeyEvent::Char('q'))
    }
    fn render(&mut self, frame: &mut Frame, area: Rect) {
        let root = Container::vertical("root");
        // add children, render...
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any { self }
}
```

Event handlers (`on_click`, `on_hover`, `on_focus`, `on_blur`, `on_right_click`) can
be attached to components. Both mouse and keyboard are first-class interaction
methods with parity.

## Running

```bash
cargo run -- run          # launch the container with registered apps
cargo run -- --help       # help
cargo run -- --version    # version
```

The bundled demo applications are:

- `config-screen` — DevDots configuration screen (built on QuickShelf).
- `image-shelf` — DevDots image shelf (built on QuickShelf).

Switch between registered apps at runtime; `q`/`Esc` quits the active app.

## Building from source

```bash
cargo build --release
```

The resulting binary is at `target/release/quick-shelf`.

## Developing applications on QuickShelf

QuickShelf is a reusable, standalone project under the XEH HQ ecosystem. It is not
tightly coupled to Devdots or any particular application. Applications are developed
independently and registered with the container:

1. Implement the `quick_shelf::app::Application` trait for your application.
2. Build its UI from `quick_shelf::component` widgets (`Container`, `Div`,
   `Button`, `List`, `Text`, `Input`, `Panel`, `Scrollable`).
3. Use `quick_shelf::layout` for horizontal/vertical layouts, padding, and
   constraints.
4. Attach event handlers for mouse/keyboard interaction.
5. Register your app with `quick_shelf::runtime::Runtime`.

Image browsing uses `quick_shelf::image_container` (`ImageContainer`,
`ImageRenderer`, `detect_image_capabilities()`) which abstracts terminal image
protocols (Kitty, iTerm2, Sixel, half-block fallback).

## License

Quick Shelf Source License and Non-Commercial Agreement. See [LICENSE](LICENSE).
