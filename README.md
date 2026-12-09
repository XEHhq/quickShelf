# QuickShelf

QuickShelf runs local terminal applications described by JSON or written in Rust. The Linux executable is `quick-shelf`. The standalone workspace checkout is `~/org/DOTS/QuickShelf/`.

## Run an application

```sh
cargo run --locked -- check examples/welcome.json
cargo run --locked -- run examples/welcome.json
quick-shelf run first.json second.json
```

Tab and Shift-Tab move focus across nested layouts. Enter activates a control. Mouse clicks focus the hit control, and scroll moves a list selection. Escape exits. F6 cycles through registered applications. With no files the runtime opens the bundled welcome application.

## Define a screen

An application declares a file-safe unique `name`, a `start` screen, and a map of `screens`. Each screen contains one root component. Optional fields are `theme`, `state`, `actions`, `on_load`, and `keys`. Theme names include nord, tokyonight, dracula and gruvbox.

```json
{
  "name": "notes", "start": "edit", "theme": "dracula",
  "screens": {
    "edit": {"kind":"panel","text":"Notes","children":[
      {"kind":"input","bind":"note","text":"Write a note"},
      {"kind":"row","size":3,"children":[
        {"kind":"button","text":"Save","on":{"click":"save"}},
        {"kind":"button","text":"Preview","on":{"click":"preview"}}
      ]}
    ]},
    "preview": {"kind":"label","bind":"note"}
  },
  "actions": {
    "save":{"type":"save"}, "preview":{"type":"screen","target":"preview"},
    "edit":{"type":"screen","target":"edit"}
  },
  "keys":{"ctrl-s":"save","f2":"edit"}
}
```

Rows split horizontally. Columns and bordered panels stack vertically. Children with a fixed `size` receive terminal cells, and the remaining children share free space. Each node accepts inner `padding`, outer `margin`, and optional `foreground` and `background` colors (for example `#b48ead`). Labels accept `align` values left, center or right. Nest containers to add outer spacing or position controls. Layout runs again on resize. Hit testing uses the same rectangles as rendering.

A label shows `text` or a string state variable named by `bind`. Inputs edit a bound string. Lists expose the selected value through `bind` and take an `items` array. For dynamic collections an action may return a JSON-encoded array in the state variable `<bind>.items`. An image node previews its bound path relative to the application file. Visible controls accept named bindings in `on` for click, right_click, hover, focus, blur, enter and change. Enter defaults to click. Radio-style choices can be built from lists.

Actions support `screen`, `set` (key and value), `quit`, `save`, `reload`, and `command`. Save atomically replaces the per-application JSON file under `$XDG_STATE_HOME/quick-shelf/` (normally ~/.local/state/quick-shelf). Startup merges saved state over defaults. A trusted program can use a command action to integrate another configuration format.

```json
{"type":"command","program":"python3","args":["settings.py","save"]}
```

Run trusted definitions with `--allow-commands` to enable fixed executable/argument arrays. The working directory is the definition's directory. Commands receive the string state map as JSON on stdin, return updated string values as a JSON object on stdout, and report errors on stderr. They run with the user's privileges. Input values stay in the JSON payload. Use short-lived handlers since rendering waits for completion. The `check` subcommand validates definitions offline.

## Rust SDK

Implement `Application` and `AppLifecycle` for a type that owns its state and components. Register each boxed application with `Runtime::register` and call `Runtime::run`. The registry initializes each application at first activation, deactivates it when switching away, and activates it again when selected. The active app receives keyboard, mouse, paste, resize, update and render calls. Returning true from handle_key exits. Custom controls implement `Component` and render into their assigned ratatui Rect. Use `ComponentRegistry` for programmatic lookup.

```rust
use quick_shelf::{Button, Container, Text};
let mut form = Container::vertical("form").border(true);
form.add_child(Box::new(Text::new("title", "Preferences")));
let button = Button::new("apply", "Apply", || println_to_log());
form.add_child(Box::new(button));
fn println_to_log() { /* update application state here */ }
```

Use the same container instance for drawing and input routing. Buttons support on_click, on_focus, on_blur, on_right_click and on_hover callbacks. Containers support fixed, percentage, minimum and weighted constraints. See the public modules through `cargo doc --open`.

## Terminal images and builds

Kitty graphics, iTerm2 inline images and Sixel use ratatui-image encoders. The backend chooses protocols from terminal environment hints. Unknown terminals and multiplexers use Unicode half blocks. TERM=dumb uses a filename. Native graphics require an emulator with the matching protocol. Cell geometry for graphics defaults to 8×16 pixels.

Use `cargo test --locked` and `cargo build --release --locked`. The GitHub Actions dev workflow uploads the Linux x86_64 executable, tar archive, and SHA-256 files in the quick-shelf-linux-x86_64 artifact.
