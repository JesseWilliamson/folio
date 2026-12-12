mod graph;
mod reader;
mod session;
mod ui;
mod vault;
use gpui::{prelude::*, *};
use gpui_component::{
    Root, Theme, ThemeMode,
    input::{Input, InputEvent, InputState},
};
use std::{collections::HashSet, path::PathBuf};
use vault::{Vault, links, title};

#[derive(Clone, PartialEq)]
enum Cmd {
    Recover,
    Open(String),
    Close(String),
    New,
    Daily,
    Search,
    Files,
    Graph,
    Read,
    Left,
    Right,
    Back,
    Forward,
    Folder(String),
    Save,
    Cancel,
    Submit,
    Palette,
    Switch,
    Reload,
    Sort,
    Star,
    Stars,
    Outline,
    Links,
    Follow(String),
    ToggleTask(usize),
}
use Cmd::*;
struct Folio {
    vault: Vault,
    key: String,
    tabs: Vec<String>,
    past: Vec<String>,
    future: Vec<String>,
    editor: Entity<InputState>,
    query: Entity<InputState>,
    focus: FocusHandle,
    mode: Cmd,
    selected: usize,
    buffers: std::collections::HashMap<String, (Entity<InputState>, bool)>,
    right_mode: Cmd,
    collapsed: HashSet<String>,
    stars: HashSet<String>,
    left: bool,
    right: bool,
    reading: bool,
    graph: bool,
    reverse: bool,
    error: String,
    dirty: bool,
    timer: Option<Task<()>>,
    subscription: Option<Subscription>,
}
impl Folio {
    fn new(vault: Vault, w: &mut Window, cx: &mut Context<Self>) -> Self {
        let query = cx.new(|cx| InputState::new(w, cx).placeholder("Type here…"));
        cx.subscribe_in(&query, w, |this, _, e, w, cx| {
            if matches!(e, InputEvent::Change) {
                this.selected = 0;
            }
            if matches!(e, InputEvent::PressEnter { .. }) {
                this.run(Submit, w, cx)
            }
            cx.notify()
        })
        .detach();
        let mut first = vault
            .notes
            .get_key_value("Field journal")
            .or_else(|| vault.notes.first_key_value())
            .map(|(k, _)| k.clone());
        let mut s = Self {
            vault,
            key: String::new(),
            tabs: vec![],
            past: vec![],
            future: vec![],
            editor: cx.new(|cx| InputState::new(w, cx)),
            query,
            focus: cx.focus_handle(),
            mode: Files,
            selected: 0,
            buffers: Default::default(),
            right_mode: Links,
            collapsed: HashSet::new(),
            stars: HashSet::new(),
            left: true,
            right: true,
            reading: true,
            graph: false,
            reverse: false,
            error: String::new(),
            dirty: false,
            timer: None,
            subscription: None,
        };
        if let Some(session) = session::Session::load(&s.vault) {
            if s.vault.notes.contains_key(&session.current) {
                first = Some(session.current)
            }
            s.tabs = session.tabs;
            s.stars = session.stars;
            s.left = session.left;
            s.right = session.right;
            s.collapsed = session.collapsed;
        }
        w.focus(&s.focus);
        if let Some(k) = first {
            s.open(k, w, cx)
        } else {
            s.run(New, w, cx)
        }
        s
    }
    fn open(&mut self, k: String, w: &mut Window, cx: &mut Context<Self>) {
        let Some(body) = self.vault.notes.get(&k) else {
            return;
        };
        if !self.tabs.contains(&k) {
            self.tabs.push(k.clone())
        }
        if self.tabs.contains(&self.key) && self.key != k {
            self.buffers
                .insert(self.key.clone(), (self.editor.clone(), self.reading));
        }
        self.key = k;
        self.graph = false;
        self.mode = Files;
        self.reading = !body.is_empty();
        self.dirty = false;
        if let Some((editor, reading)) = self
            .buffers
            .remove(&self.key)
            .filter(|(ed, _)| ed.read(cx).value().as_ref() == body.as_str())
        {
            self.editor = editor;
            self.reading = reading;
        } else {
            self.editor = cx.new(|cx| {
                InputState::new(w, cx)
                    .multi_line(true)
                    .soft_wrap(true)
                    .searchable(true)
                    .placeholder("Start writing…")
                    .default_value(body.clone())
            });
        }
        self.subscription = Some(cx.subscribe_in(&self.editor, w, |s, _, e, _, cx| {
            if matches!(e, InputEvent::Change) {
                s.dirty = true;
                cx.notify();
                s.timer = Some(cx.spawn(async move |weak, cx| {
                    cx.background_executor()
                        .timer(std::time::Duration::from_millis(350))
                        .await;
                    let _ = weak.update(cx, |s, cx| {
                        s.flush(cx);
                        cx.notify()
                    });
                }));
            }
        }));
        self.restore_focus(w, cx)
    }
    fn restore_focus(&self, w: &mut Window, cx: &mut Context<Self>) {
        if self.reading || self.graph {
            w.focus(&self.focus)
        } else {
            self.editor.update(cx, |i, cx| i.focus(w, cx))
        }
    }
    fn flush(&mut self, cx: &mut Context<Self>) -> bool {
        if !self.dirty {
            return true;
        }
        match self
            .vault
            .save(&self.key, self.editor.read(cx).value().to_string())
        {
            Ok(()) => {
                self.dirty = false;
                self.error.clear();
                true
            }
            Err(e) => {
                self.error = e.to_string();
                cx.notify();
                false
            }
        }
    }
    fn matches(&self, cx: &App) -> Vec<(String, Cmd)> {
        let q = self.query.read(cx).value().to_lowercase();
        if self.mode == New {
            return vec![];
        }
        if self.mode == Palette {
            return [
                ("New note", New),
                ("Open graph view", Graph),
                ("Toggle reading view", Read),
                ("Search vault", Search),
                ("Open daily note", Daily),
                ("Toggle left sidebar", Left),
                ("Toggle right sidebar", Right),
                ("Reload vault from disk", Reload),
                ("Bookmark current note", Star),
            ]
            .into_iter()
            .filter(|(name, _)| name.to_lowercase().contains(&q))
            .map(|(n, c)| (n.into(), c))
            .collect();
        }
        let mut list: Vec<_> = self
            .vault
            .notes
            .iter()
            .filter(|(k, v)| match self.mode {
                Stars => self.stars.contains(*k),
                Switch => k.to_lowercase().contains(&q),
                Search => k.to_lowercase().contains(&q) || v.to_lowercase().contains(&q),
                _ => true,
            })
            .map(|(k, _)| (k.clone(), Open(k.clone())))
            .collect();
        if self.reverse {
            list.reverse()
        }
        if self.mode == Files {
            list.sort_by_key(|(k, _)| !k.contains('/'))
        }
        if self.mode == Search {
            list.sort_by_key(|(k, _)| !title(k).to_lowercase().contains(&q))
        }
        list
    }
    fn run(&mut self, cmd: Cmd, w: &mut Window, cx: &mut Context<Self>) {
        cx.notify();
        if cmd == Recover {
            let body = self.editor.read(cx).value().to_string();
            let name = format!(
                "{} recovered {}",
                title(&self.key),
                chrono::Local::now().format("%Y%m%d-%H%M%S")
            );
            match self.vault.create(&name).and_then(|k| {
                self.vault.save(&k, body)?;
                Ok(k)
            }) {
                Ok(k) => {
                    self.dirty = false;
                    self.error.clear();
                    self.open(k, w, cx);
                    self.run(Reload, w, cx)
                }
                Err(e) => self.error = e.to_string(),
            }
            return;
        }
        if !self.flush(cx) {
            return;
        }
        self.error.clear();
        if matches!(self.mode, Palette | Switch) && cmd != Submit {
            self.mode = Files;
            self.restore_focus(w, cx);
        }
        match cmd {
            Recover | Save => {}
            Open(k) => {
                if k != self.key && !self.key.is_empty() {
                    self.past.push(self.key.clone());
                    self.future.clear()
                }
                self.open(k, w, cx)
            }
            Close(k) => {
                self.tabs.retain(|v| v != &k);
                self.buffers.remove(&k);
                if self.key == k {
                    if let Some(last) = self.tabs.last() {
                        self.open(last.clone(), w, cx)
                    } else {
                        self.key.clear();
                        self.graph = false;
                        self.reading = true;
                        w.focus(&self.focus)
                    }
                }
            }
            Back => {
                if let Some(k) = self.past.pop() {
                    if !self.key.is_empty() {
                        self.future.push(self.key.clone())
                    }
                    self.open(k, w, cx)
                }
            }
            Forward => {
                if let Some(k) = self.future.pop() {
                    if !self.key.is_empty() {
                        self.past.push(self.key.clone())
                    }
                    self.open(k, w, cx)
                }
            }
            Search | New | Palette | Switch => {
                self.selected = 0;
                self.left = true;
                self.mode = cmd;
                self.query.update(cx, |q, cx| {
                    q.set_value("", w, cx);
                    q.focus(w, cx)
                })
            }
            Daily => self.run(
                Follow(format!("Daily/{}", chrono::Local::now().format("%Y-%m-%d"))),
                w,
                cx,
            ),
            Follow(k) => {
                if let Some(k) = self.vault.resolve(&self.key, &k) {
                    self.run(Open(k), w, cx)
                } else if self
                    .vault
                    .notes
                    .keys()
                    .filter(|n| title(n).eq_ignore_ascii_case(&k))
                    .count()
                    > 1
                {
                    self.error = "Ambiguous link. Include the folder name.".into()
                } else if !k.contains(':') {
                    match self.vault.create(k.split('#').next().unwrap_or_default()) {
                        Ok(k) => self.run(Open(k), w, cx),
                        Err(e) => self.error = e.to_string(),
                    }
                } else {
                    self.error = "External link. Copy it from source to open.".into()
                }
            }
            Submit => {
                if self.mode == New {
                    match self.vault.create(&self.query.read(cx).value()) {
                        Ok(k) => self.run(Open(k), w, cx),
                        Err(e) => self.error = e.to_string(),
                    }
                } else if let Some((_, c)) = self.matches(cx).get(self.selected) {
                    self.mode = Files;
                    self.restore_focus(w, cx);
                    self.run(c.clone(), w, cx)
                }
            }
            Cancel | Files => {
                self.mode = Files;
                self.restore_focus(w, cx)
            }
            Graph => {
                self.graph = !self.graph;
                self.mode = Files;
                self.restore_focus(w, cx)
            }
            Read => {
                if !self.key.is_empty() {
                    self.graph = false;
                    self.reading = !self.reading;
                    self.restore_focus(w, cx)
                }
            }
            Left => self.left = !self.left,
            Right => self.right = !self.right,
            Folder(f) => {
                if !self.collapsed.remove(&f) {
                    self.collapsed.insert(f);
                }
            }
            Sort => self.reverse = !self.reverse,
            Star => {
                if !self.key.is_empty() && !self.stars.remove(&self.key) {
                    self.stars.insert(self.key.clone());
                }
            }
            Stars => self.mode = Stars,
            Outline | Links => self.right_mode = cmd,
            Reload => match Vault::load(&self.vault.root) {
                Ok(v) => {
                    self.vault = v;
                    self.buffers.clear();
                    self.tabs.retain(|k| self.vault.notes.contains_key(k));
                    self.past.clear();
                    self.future.clear();
                    if !self.vault.notes.contains_key(&self.key) {
                        self.key = self.vault.notes.keys().next().cloned().unwrap_or_default()
                    }
                    self.open(self.key.clone(), w, cx)
                }
                Err(e) => self.error = e.to_string(),
            },
            ToggleTask(at) => {
                let mut body = self.vault.notes[&self.key].clone();
                if let Some(mark) = body.get(at..at + 3) {
                    let next = if mark == "[ ]" { "[x]" } else { "[ ]" };
                    body.replace_range(at..at + 3, next);
                    match self.vault.save(&self.key, body) {
                        Ok(()) => self.open(self.key.clone(), w, cx),
                        Err(e) => self.error = e.to_string(),
                    }
                }
            }
        }
    }
    fn keys(&mut self, e: &KeyDownEvent, w: &mut Window, cx: &mut Context<Self>) {
        let m = e.keystroke.modifiers;
        let k = e.keystroke.key.as_str();
        if matches!(self.mode, Palette | Switch) && matches!(k, "up" | "down") {
            let len = self.matches(cx).len().min(10);
            if len > 0 {
                self.selected = (self.selected + if k == "up" { len - 1 } else { 1 }) % len;
            }
            cx.stop_propagation();
            w.prevent_default();
            cx.notify();
            return;
        }
        let c = if m.control || m.platform {
            match k {
                "n" => New,
                "p" => Palette,
                "o" => Switch,
                "g" => Graph,
                "e" => Read,
                "s" => Save,
                "w" if self.graph => Graph,
                "w" => Close(self.key.clone()),
                "b" if m.shift => Left,
                "f" if m.shift => Search,
                _ => return,
            }
        } else if k == "escape" {
            Cancel
        } else {
            return;
        };
        cx.stop_propagation();
        w.prevent_default();
        self.run(c, w, cx)
    }
}
fn main() -> anyhow::Result<()> {
    let root = std::env::args_os()
        .nth(1)
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("sample"));
    let vault = Vault::load(&root)?;
    Application::new()
        .with_assets(gpui_component_assets::Assets)
        .run(move |cx| {
            gpui_component::init(cx);
            use gpui_component::input::{MoveToEnd, MoveToStart};
            cx.bind_keys([
                KeyBinding::new("ctrl-end", MoveToEnd, Some("Input")),
                KeyBinding::new("ctrl-home", MoveToStart, Some("Input")),
            ]);
            Theme::change(ThemeMode::Dark, None, cx);
            cx.on_window_closed(|cx| {
                if cx.windows().is_empty() {
                    cx.quit()
                }
            })
            .detach();
            let bounds = Bounds::centered(None, size(px(1320.), px(810.)), cx);
            cx.open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(bounds)),
                    ..Default::default()
                },
                move |w, cx| {
                    w.set_window_title("Folio");
                    let view = cx.new(|cx| Folio::new(vault, w, cx));
                    let weak = view.downgrade();
                    w.on_window_should_close(cx, move |_, cx| {
                        weak.update(cx, |s, cx| {
                            if !s.flush(cx) {
                                return false;
                            }
                            if let Err(e) = session::Session::save(s) {
                                eprintln!("Workspace preferences: {e}")
                            }
                            true
                        })
                        .unwrap_or(true)
                    });
                    cx.new(|cx| Root::new(view, w, cx))
                },
            )
            .expect("open Folio");
            cx.activate(true)
        });
    Ok(())
}
