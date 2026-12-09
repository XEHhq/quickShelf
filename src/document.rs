//! Trusted local JSON application definitions built from QuickShelf widgets.
use crate::{
    AppLifecycle, Application, Button, Component, Constraint, ImageContainer, Input, KeyEvent,
    Layout, List, MouseEvent, Padding, Text, Theme,
};
use anyhow::{bail, Context, Result};
use ratatui::{
    layout::Rect,
    style::Style,
    widgets::{Block, Paragraph},
    Frame,
};
use serde::Deserialize;
use std::{
    any::Any,
    collections::BTreeMap,
    fs,
    io::Write,
    path::{Path, PathBuf},
    process::{Command, Stdio},
};

pub type State = BTreeMap<String, String>;
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Definition {
    name: String,
    start: String,
    screens: BTreeMap<String, Node>,
    #[serde(default)]
    theme: String,
    #[serde(default)]
    state: State,
    #[serde(default)]
    actions: BTreeMap<String, Action>,
    #[serde(default)]
    keys: BTreeMap<String, String>,
    #[serde(default)]
    on_load: Option<String>,
}
#[derive(Clone, Deserialize)]
#[serde(rename_all = "snake_case")]
enum Kind {
    Row,
    Column,
    Panel,
    Label,
    Input,
    Button,
    List,
    Image,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Node {
    kind: Kind,
    #[serde(default)]
    text: String,
    #[serde(default)]
    bind: String,
    #[serde(default)]
    children: Vec<Node>,
    #[serde(default)]
    size: Option<u16>,
    #[serde(default)]
    padding: u16,
    #[serde(default)]
    margin: u16,
    #[serde(default)]
    align: Option<String>,
    #[serde(default)]
    foreground: Option<String>,
    #[serde(default)]
    background: Option<String>,
    #[serde(default)]
    items: Vec<String>,
    #[serde(default)]
    on: BTreeMap<String, String>,
}
#[derive(Deserialize)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
enum Action {
    Screen {
        target: String,
    },
    Set {
        key: String,
        value: String,
    },
    Save,
    Reload,
    Quit,
    Command {
        program: String,
        #[serde(default)]
        args: Vec<String>,
    },
}

enum Widget {
    Label(Text),
    Edit(Input),
    Press(Button),
    Choices(List),
    Picture(ImageContainer),
}
struct Leaf {
    area: Rect,
    widget: Widget,
    field: String,
    events: BTreeMap<String, String>,
}
impl Leaf {
    fn focusable(&self) -> bool {
        matches!(
            self.widget,
            Widget::Edit(_) | Widget::Press(_) | Widget::Choices(_)
        )
    }
}
/// Loaded application. Commands are opt-in per launch and exchange JSON on stdin/stdout.
pub struct DocumentApp {
    def: Definition,
    screen: String,
    state: State,
    base: PathBuf,
    state_file: PathBuf,
    leaves: Vec<Leaf>,
    focus: Option<usize>,
    hover: Option<usize>,
    theme: Theme,
    status: String,
    quit: bool,
    allow_commands: bool,
}
impl DocumentApp {
    pub fn validate_file(path: &Path) -> Result<()> {
        Self::validate(&serde_json::from_slice(&fs::read(path)?)?)
    }
    fn validate(def: &Definition) -> Result<()> {
        if def.name.is_empty()
            || !def
                .name
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
        {
            bail!("name must be a file-safe application ID");
        }
        if !def.screens.contains_key(&def.start) {
            bail!("unknown start screen");
        }
        for action in def.actions.values() {
            if let Action::Screen { target } = action {
                if !def.screens.contains_key(target) {
                    bail!("unknown screen {target}")
                }
            }
        }
        for key in def.keys.values().chain(def.on_load.iter()) {
            if !def.actions.contains_key(key) {
                bail!("unknown action {key}")
            }
        }
        for root in def.screens.values() {
            validate(root, &def.actions)?;
        }
        Ok(())
    }
    pub fn load(path: &Path, allow_commands: bool) -> Result<Self> {
        let path = path.canonicalize()?;
        let def: Definition = serde_json::from_slice(&fs::read(&path)?)?;
        let state_dir = dirs::state_dir()
            .or_else(dirs::data_local_dir)
            .context("missing user state directory")?;
        Self::new(
            def,
            path.parent().unwrap().into(),
            state_dir.join("quick-shelf"),
            allow_commands,
        )
    }
    pub fn new(
        def: Definition,
        base: PathBuf,
        state_dir: PathBuf,
        allow_commands: bool,
    ) -> Result<Self> {
        Self::validate(&def)?;
        let state_file = state_dir.join(format!("{}.json", def.name));
        let mut app = Self {
            screen: def.start.clone(),
            theme: Theme::named(&def.theme),
            state: def.state.clone(),
            def,
            base,
            state_file,
            leaves: Vec::new(),
            focus: None,
            hover: None,
            status: String::new(),
            quit: false,
            allow_commands,
        };
        app.reload()?;
        if let Some(action) = app.def.on_load.clone() {
            app.execute(&action)?;
        }
        app.mount();
        Ok(app)
    }
    fn reload(&mut self) -> Result<()> {
        match fs::read(&self.state_file) {
            Ok(data) => self.state.extend(serde_json::from_slice::<State>(&data)?),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(e) => return Err(e.into()),
        }
        Ok(())
    }
    fn mount(&mut self) {
        self.leaves.clear();
        build(&self.def.screens[&self.screen], &mut self.leaves);
        self.hover = None;
        self.focus = self.leaves.iter().position(Leaf::focusable);
    }
    fn execute(&mut self, name: &str) -> Result<()> {
        match &self.def.actions[name] {
            Action::Screen { target } => {
                self.screen = target.clone();
                self.mount();
            }
            Action::Set { key, value } => {
                self.state.insert(key.clone(), value.clone());
            }
            Action::Quit => self.quit = true,
            Action::Save => {
                fs::create_dir_all(self.state_file.parent().unwrap())?;
                let mut tmp = tempfile::NamedTempFile::new_in(self.state_file.parent().unwrap())?;
                serde_json::to_writer_pretty(&mut tmp, &self.state)?;
                tmp.persist(&self.state_file)?;
                self.status = "Saved".into();
            }
            Action::Reload => {
                self.reload()?;
                self.status = "Reloaded".into();
            }
            Action::Command { program, args } => {
                if !self.allow_commands {
                    bail!("external actions require --allow-commands");
                }
                let mut child = Command::new(program)
                    .args(args)
                    .current_dir(&self.base)
                    .stdin(Stdio::piped())
                    .stdout(Stdio::piped())
                    .stderr(Stdio::piped())
                    .spawn()?;
                let mut input = child.stdin.take().unwrap();
                let payload = serde_json::to_vec(&self.state)?;
                let writer = std::thread::spawn(move || input.write_all(&payload));
                let output = child.wait_with_output()?;
                let written = writer
                    .join()
                    .map_err(|_| anyhow::anyhow!("command input interrupted"))?;
                if !output.status.success() {
                    bail!(
                        "{}: {}",
                        output.status,
                        String::from_utf8_lossy(&output.stderr).trim()
                    );
                }
                written?;
                if !output.stdout.is_empty() {
                    self.state
                        .extend(serde_json::from_slice::<State>(&output.stdout)?);
                }
                self.status = "Done".into();
            }
        }
        Ok(())
    }
    fn fire(&mut self, id: Option<String>) {
        if let Some(name) = id {
            if let Err(e) = self.execute(&name) {
                self.status = e.to_string();
            }
        }
    }
    fn emit(&mut self, i: usize, event: &str) {
        self.fire(
            self.leaves
                .get(i)
                .and_then(|leaf| leaf.events.get(event))
                .cloned(),
        );
    }
    fn select(&mut self, next: usize) {
        if self.focus == Some(next) {
            return;
        }
        let screen = self.screen.clone();
        if let Some(old) = self.focus {
            self.emit(old, "blur");
        }
        if self.screen == screen {
            self.focus = Some(next);
            self.emit(next, "focus");
        }
    }
    fn step(&mut self, reverse: bool) {
        let ids: Vec<_> = self
            .leaves
            .iter()
            .enumerate()
            .filter(|(_, l)| l.focusable())
            .map(|(i, _)| i)
            .collect();
        if ids.is_empty() {
            return;
        }
        let at = self
            .focus
            .and_then(|f| ids.iter().position(|i| *i == f))
            .unwrap_or(0);
        self.select(ids[(at + if reverse { ids.len() - 1 } else { 1 }) % ids.len()]);
    }
    fn update_value(&mut self, i: usize) {
        let leaf = &self.leaves[i];
        let value = match &leaf.widget {
            Widget::Edit(input) => Some(input.value()),
            Widget::Choices(list) => list.selected_item(),
            _ => None,
        };
        if let Some(value) = value {
            if self.state.get(&leaf.field).map(String::as_str) != Some(value) {
                self.state.insert(leaf.field.clone(), value.into());
                self.emit(i, "change");
            }
        }
    }
}
fn validate(node: &Node, actions: &BTreeMap<String, Action>) -> Result<()> {
    if let Some(align) = &node.align {
        if !["left", "center", "right"].contains(&align.as_str()) {
            bail!("unknown alignment {align}");
        }
    }
    for color in node.foreground.iter().chain(node.background.iter()) {
        if color.parse::<ratatui::style::Color>().is_err() {
            bail!("invalid color {color}");
        }
    }
    for (event, name) in &node.on {
        if ![
            "click",
            "hover",
            "right_click",
            "focus",
            "blur",
            "change",
            "enter",
        ]
        .contains(&event.as_str())
            || !actions.contains_key(name)
        {
            bail!("invalid binding {event} -> {name}")
        }
    }
    if matches!(node.kind, Kind::List | Kind::Image | Kind::Input) && node.bind.is_empty() {
        bail!("widget requires bind");
    }
    if !matches!(node.kind, Kind::Column | Kind::Row | Kind::Panel) && !node.children.is_empty() {
        bail!("only containers accept children");
    }
    for child in &node.children {
        validate(child, actions)?
    }
    Ok(())
}
fn build(node: &Node, leaves: &mut Vec<Leaf>) {
    let widget = match node.kind {
        Kind::Column | Kind::Row | Kind::Panel => {
            for c in &node.children {
                build(c, leaves)
            }
            return;
        }
        Kind::Label => Widget::Label(Text::new("label", &node.text).alignment(
            match node.align.as_deref() {
                Some("right") => crate::Alignment::Right,
                Some("center") => crate::Alignment::Center,
                _ => crate::Alignment::Left,
            },
        )),
        Kind::Button => Widget::Press(Button::new("button", &node.text, || {})),
        Kind::Image => Widget::Picture(ImageContainer::new()),
        Kind::List => Widget::Choices(List::new("list", node.items.clone())),
        Kind::Input => Widget::Edit(Input::new("input").placeholder(&node.text)),
    };
    leaves.push(Leaf {
        area: Rect::default(),
        widget,
        field: node.bind.clone(),
        events: node.on.clone(),
    });
}
struct View<'a> {
    leaves: &'a mut [Leaf],
    cursor: usize,
    focus: Option<usize>,
    hover: Option<usize>,
    state: &'a State,
    theme: &'a Theme,
    base: &'a Path,
}
impl View<'_> {
    fn draw(&mut self, node: &Node, f: &mut Frame, area: Rect) {
        let mut area = crate::layout::pad_rect(area, Padding::uniform(node.margin));
        let mut style = Style::default();
        if let Some(color) = node.foreground.as_ref().and_then(|c| c.parse().ok()) {
            style = style.fg(color);
        }
        if let Some(color) = node.background.as_ref().and_then(|c| c.parse().ok()) {
            style = style.bg(color);
        }
        f.render_widget(Block::default().style(style), area);
        if matches!(node.kind, Kind::Panel) {
            let block = Block::bordered().title(node.text.as_str());
            let inner = block.inner(area);
            f.render_widget(block, area);
            area = inner;
        }
        area = crate::layout::pad_rect(area, Padding::uniform(node.padding));
        if matches!(node.kind, Kind::Column | Kind::Row | Kind::Panel) {
            let sizes: Vec<_> = node
                .children
                .iter()
                .map(|n| {
                    n.size
                        .map(Constraint::Length)
                        .unwrap_or(Constraint::Ratio(1))
                })
                .collect();
            let layout = if matches!(node.kind, Kind::Row) {
                Layout::horizontal(sizes)
            } else {
                Layout::vertical(sizes)
            };
            for (child, rect) in node.children.iter().zip(layout.split(area)) {
                self.draw(child, f, rect);
            }
            return;
        }
        let idx = self.cursor;
        self.cursor += 1;
        let leaf = &mut self.leaves[idx];
        leaf.area = area;
        let value = self
            .state
            .get(&leaf.field)
            .map(String::as_str)
            .unwrap_or("");
        let active = self.focus == Some(idx);
        match &mut leaf.widget {
            Widget::Label(w) => {
                w.set_text(if node.bind.is_empty() {
                    &node.text
                } else {
                    value
                });
                w.render(f, area, self.theme);
            }
            Widget::Press(w) => {
                w.active = active;
                w.hovered = self.hover == Some(idx);
                w.render(f, area, self.theme);
            }
            Widget::Edit(w) => {
                w.focused = active;
                if w.value() != value {
                    w.set_value(value);
                }
                w.render(f, area, self.theme);
            }
            Widget::Choices(w) => {
                // A command may supply a JSON array in the <binding>.items state variable.
                if let Some(items) = self.state.get(&format!("{}.items", node.bind)) {
                    if let Ok(items) = serde_json::from_str::<Vec<String>>(items) {
                        w.items = items;
                    }
                }
                w.selected = w.items.iter().position(|s| s == value).unwrap_or(0);
                w.selected_style = Style::default().bg(if active {
                    self.theme.selected
                } else {
                    self.theme.card
                });
                w.render(f, area, self.theme);
            }
            Widget::Picture(w) => {
                if !value.is_empty() {
                    w.render_path(&self.base.join(value), area, f);
                }
            }
        }
    }
}
impl AppLifecycle for DocumentApp {}
impl Application for DocumentApp {
    fn name(&self) -> &str {
        &self.def.name
    }
    fn theme(&self) -> &Theme {
        &self.theme
    }
    fn render(&mut self, f: &mut Frame, area: Rect) {
        let bars = Layout::vertical(vec![Constraint::Ratio(1), Constraint::Length(1)]).split(area);
        f.render_widget(
            Block::default().style(
                Style::default()
                    .bg(self.theme.background)
                    .fg(self.theme.foreground),
            ),
            area,
        );
        View {
            leaves: &mut self.leaves,
            cursor: 0,
            focus: self.focus,
            hover: self.hover,
            state: &self.state,
            theme: &self.theme,
            base: &self.base,
        }
        .draw(&self.def.screens[&self.screen], f, bars[0]);
        f.render_widget(
            Paragraph::new(if self.status.is_empty() {
                "Tab focus   Enter activate   F6 next app   Esc exit"
            } else {
                &self.status
            }),
            bars[1],
        );
    }
    fn handle_key(&mut self, k: KeyEvent) -> bool {
        let name = match k {
            KeyEvent::Ctrl(c) => format!("ctrl-{c}"),
            KeyEvent::F(n) => format!("f{n}"),
            KeyEvent::Alt(c) => format!("alt-{c}"),
            KeyEvent::Char(c) => c.to_string(),
            _ => format!("{k:?}").to_lowercase(),
        };
        if self.def.keys.contains_key(&name) {
            self.fire(self.def.keys.get(&name).cloned());
        } else {
            match k {
                KeyEvent::Esc => return true,
                KeyEvent::Tab => self.step(false),
                KeyEvent::BackTab => self.step(true),
                _ => {
                    if let Some(i) = self.focus {
                        if k == KeyEvent::Enter {
                            self.update_value(i);
                            let event = if self
                                .leaves
                                .get(i)
                                .is_some_and(|l| l.events.contains_key("enter"))
                            {
                                "enter"
                            } else {
                                "click"
                            };
                            self.emit(i, event);
                        } else {
                            match &mut self.leaves[i].widget {
                                Widget::Edit(w) => {
                                    w.handle_key(if let KeyEvent::Shift(c) = k {
                                        KeyEvent::Char(c)
                                    } else {
                                        k
                                    });
                                }
                                Widget::Choices(w) => {
                                    w.handle_key(k);
                                }
                                Widget::Press(_) if k == KeyEvent::Char(' ') => {
                                    self.emit(i, "click");
                                    return self.quit;
                                }
                                _ => {}
                            }
                            self.update_value(i);
                        }
                    }
                }
            }
        }
        self.quit
    }
    fn handle_mouse(&mut self, m: MouseEvent) {
        let hit = self
            .leaves
            .iter()
            .position(|l| l.area.contains(m.position().into()));
        if matches!(m, MouseEvent::Move { .. }) {
            if hit != self.hover {
                self.hover = hit;
                if let Some(i) = hit {
                    self.emit(i, "hover");
                }
            }
            return;
        }
        let Some(i) = hit else { return };
        if matches!(
            m,
            MouseEvent::LeftClick { .. } | MouseEvent::RightClick { .. }
        ) && self.leaves[i].focusable()
        {
            let screen = self.screen.clone();
            self.select(i);
            if self.screen != screen {
                return;
            }
        }
        if let Widget::Choices(w) = &mut self.leaves[i].widget {
            w.handle_mouse(m);
            self.update_value(i);
        }
        match m {
            MouseEvent::LeftClick { .. } => self.emit(i, "click"),
            MouseEvent::RightClick { .. } => self.emit(i, "right_click"),
            _ => {}
        }
    }
    fn wants_exit(&self) -> bool {
        self.quit
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
    fn as_any_mut(&mut self) -> &mut dyn Any {
        self
    }
}
