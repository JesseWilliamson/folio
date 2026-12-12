use super::*;
use crate::physics::{Scene, V};
use std::{cell::Cell, rc::Rc, time::Instant};
use ui::{ACC, DIM, col, row};

pub struct Network {
    owner: WeakEntity<Folio>,
    names: Vec<String>,
    total: usize,
    scene: Scene,
    bounds: Rc<Cell<Bounds<Pixels>>>,
    last: Instant,
    hover: Option<usize>,
    settings: bool,
}
fn vector(p: Point<Pixels>) -> V {
    point(p.x.into(), p.y.into())
}
impl Network {
    pub fn new(owner: WeakEntity<Folio>, vault: &Vault, key: &str) -> Self {
        let mut names: Vec<_> = vault.notes.keys().cloned().collect();
        names.sort_by_key(|k| k != key);
        let total = names.len();
        names.truncate(160);
        let indices: std::collections::HashMap<_, _> =
            names.iter().enumerate().map(|(i, k)| (k, i)).collect();
        let mut edges = std::collections::BTreeSet::new();
        for (i, k) in names.iter().enumerate() {
            for from in vault.incoming.get(k).into_iter().flatten() {
                if let Some(&j) = indices.get(from)
                    && i != j
                {
                    edges.insert((i.min(j), i.max(j)));
                }
            }
        }
        let scene = Scene::new(names.len(), edges.into_iter().collect());
        Self {
            owner,
            names,
            total,
            scene,
            bounds: Default::default(),
            last: Instant::now(),
            hover: None,
            settings: false,
        }
    }
    // Rebuild topology after edits without discarding the user's spatial arrangement.
    pub fn resume(&mut self, old: &Self) {
        let prior = &old.scene;
        self.scene.pan = prior.pan;
        self.scene.zoom = prior.zoom;
        self.scene.strength = prior.strength;
        self.scene.spacing = prior.spacing;
        self.scene.paused = prior.paused;
        self.settings = old.settings;
        for (node, name) in self.scene.nodes.iter_mut().zip(&self.names) {
            if let Some(j) = old.names.iter().position(|k| k == name) {
                node.pos = prior.nodes[j].pos;
            }
        }
    }
    fn local(&self, p: Point<Pixels>) -> V {
        vector(p - self.bounds.get().center())
    }
    fn fit(&mut self) {
        let b = self.bounds.get();
        self.scene
            .fit(point(b.size.width.into(), b.size.height.into()))
    }
    pub fn keyboard(&mut self, key: &str, shift: bool, cx: &mut Context<Self>) -> bool {
        let step = if shift { 96. } else { 32. };
        match key {
            "left" => self.scene.pan.x -= step,
            "right" => self.scene.pan.x += step,
            "up" => self.scene.pan.y -= step,
            "down" => self.scene.pan.y += step,
            "+" | "=" => self.scene.zoom_at(V::default(), 1.2),
            "-" => self.scene.zoom_at(V::default(), 1. / 1.2),
            "0" => self.fit(),
            _ => return false,
        }
        cx.notify();
        true
    }
    fn release(&mut self, e: &MouseUpEvent, w: &mut Window, cx: &mut Context<Self>) {
        if !self.scene.held() {
            return;
        }
        let p = self.local(e.position);
        if let Some(i) = self.scene.release(p, Instant::now()) {
            let key = self.names[i].clone();
            let _ = self.owner.update(cx, |s, cx| s.run(Open(key), w, cx));
        }
        cx.notify()
    }
    fn control(&self, label: &'static str, cx: &Context<Self>) -> Stateful<Div> {
        row()
            .id(label)
            .justify_center()
            .h(px(26.))
            .min_w(px(26.))
            .px_1()
            .rounded_md()
            .cursor_pointer()
            .hover(|d| d.bg(rgb(0x424242)))
            .child(label)
            .on_click(cx.listener(move |s, _, _, cx| {
                match label {
                    "Fit" => s.fit(),
                    "Pause" | "Resume" => s.scene.paused = !s.scene.paused,
                    "−" => s.scene.zoom_at(V::default(), 1. / 1.2),
                    "+" => s.scene.zoom_at(V::default(), 1.2),
                    "Less" => s.scene.strength = (s.scene.strength - 0.2).max(0.2),
                    "More" => s.scene.strength = (s.scene.strength + 0.2).min(3.),
                    "Shorter" => s.scene.spacing = (s.scene.spacing - 0.15).max(0.25),
                    "Longer" => s.scene.spacing = (s.scene.spacing + 0.15).min(2.5),
                    _ => {
                        s.scene.strength = 1.;
                        s.scene.spacing = 1.;
                        s.scene.paused = false;
                        s.fit()
                    }
                }
                s.scene.wake();
                cx.notify()
            }))
    }
}
impl Render for Network {
    fn render(&mut self, w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let now = Instant::now();
        let active = self.scene.advance((now - self.last).as_secs_f32());
        self.last = now;
        if active {
            w.request_animation_frame()
        }
        let pointer = w.mouse_position();
        let hot = self.scene.pinned().or_else(|| {
            if self.scene.held() || !self.bounds.get().contains(&pointer) {
                None
            } else {
                self.scene.hit(self.local(pointer))
            }
        });
        self.hover = hot;
        let mut neighbors = HashSet::new();
        for &(i, j) in &self.scene.edges {
            if Some(i) == hot || Some(j) == hot {
                neighbors.insert(i);
                neighbors.insert(j);
            }
        }
        let dots: Vec<_> = self
            .names
            .iter()
            .enumerate()
            .map(|(i, k)| {
                let bright = Some(i) == hot || neighbors.contains(&i);
                let muted = hot.is_some() && !bright;
                let color = if Some(i) == hot || i == 0 && !muted {
                    ACC
                } else if muted {
                    0x444444
                } else {
                    0xb7b7b7
                };
                let label = if (self.scene.zoom < 0.43 || muted) && !bright {
                    None
                } else {
                    let text: SharedString = title(k).replace(['\r', '\n'], " ").into();
                    let mut run = w.text_style().to_run(text.len());
                    run.color = rgb(if bright {
                        0xeeeeee
                    } else if i == 0 {
                        ACC
                    } else {
                        DIM
                    })
                    .into();
                    Some(w.text_system().shape_line(text, px(12.), &[run], None))
                };
                (self.scene.screen(i), self.scene.radius(i), color, label)
            })
            .collect();
        let edges = self.scene.edges.clone();
        let bounds = self.bounds.clone();
        let surface = div()
            .id("graph-surface")
            .absolute()
            .inset_0()
            .overflow_hidden()
            .cursor(if self.scene.held() {
                CursorStyle::ClosedHand
            } else if hot.is_some() {
                CursorStyle::PointingHand
            } else {
                CursorStyle::OpenHand
            })
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|s, e: &MouseDownEvent, _, cx| {
                    s.scene.press(s.local(e.position), Instant::now());
                    cx.notify()
                }),
            )
            .on_mouse_down(
                MouseButton::Right,
                cx.listener(|s, e: &MouseDownEvent, _, cx| {
                    if let Some(i) = s.scene.hit(s.local(e.position)) {
                        let key = s.names[i].clone();
                        let _ = s.owner.update(cx, |app, cx| {
                            app.popup = Some((Open(key), e.position));
                            cx.notify()
                        });
                    } else {
                        s.settings = !s.settings;
                        cx.notify()
                    }
                }),
            )
            .on_mouse_move(cx.listener(|s, e: &MouseMoveEvent, _, cx| {
                let p = s.local(e.position);
                if s.scene.held() {
                    s.scene.motion(p, Instant::now());
                    cx.notify()
                } else if s.hover != s.scene.hit(p) {
                    cx.notify()
                }
            }))
            .on_hover(cx.listener(|_, _, _, cx| cx.notify()))
            .on_mouse_up(MouseButton::Left, cx.listener(Self::release))
            .on_mouse_up_out(MouseButton::Left, cx.listener(Self::release))
            .on_scroll_wheel(cx.listener(|s, e: &ScrollWheelEvent, _, cx| {
                let dy = match e.delta {
                    ScrollDelta::Lines(d) => d.y.clamp(-1., 1.) * 42.,
                    ScrollDelta::Pixels(d) => d.y.into(),
                };
                s.scene
                    .zoom_at(s.local(e.position), (dy * 0.0035).clamp(-0.55, 0.55).exp());
                cx.stop_propagation();
                cx.notify()
            }))
            .child(
                canvas(
                    move |b, _, _| bounds.set(b),
                    move |b, _, w, cx| {
                        let pos = |i: usize| b.center() + point(px(dots[i].0.x), px(dots[i].0.y));
                        for (i, j) in edges {
                            let focus = Some(i) == hot || Some(j) == hot;
                            let mut path = PathBuilder::stroke(px(if focus { 1.55 } else { 1. }));
                            path.move_to(pos(i));
                            path.line_to(pos(j));
                            if let Ok(path) = path.build() {
                                w.paint_path(
                                    path,
                                    rgb(if focus {
                                        0x9873ed
                                    } else if hot.is_some() {
                                        0x2b2b2b
                                    } else {
                                        0x494949
                                    }),
                                )
                            }
                        }
                        let mut labels: Vec<Bounds<Pixels>> = vec![];
                        for (i, (_, r, color, _)) in dots.iter().enumerate() {
                            let p = pos(i);
                            let circle = |radius: f32, c: Rgba| {
                                let r = px(radius);
                                fill(Bounds::new(p - point(r, r), size(r * 2., r * 2.)), c)
                                    .corner_radii(r)
                            };
                            if Some(i) == hot {
                                w.paint_quad(circle(r + 7., rgba(0x9464ee40)))
                            }
                            w.paint_quad(circle(*r, rgb(*color)));
                        }
                        for (i, (_, r, _, line)) in dots.iter().enumerate() {
                            let Some(line) = line else { continue };
                            let p = pos(i) + point(-line.width * 0.5, px(r + 3.));
                            let rect = Bounds::new(p, size(line.width, px(17.)));
                            if hot != Some(i) && labels.iter().any(|other| other.intersects(&rect))
                            {
                                continue;
                            }
                            labels.push(rect);
                            let _ = line.paint(p, px(17.), w, cx);
                        }
                    },
                )
                .size_full(),
            );
        let controls = col()
            .absolute()
            .top_2()
            .right_2()
            .items_end()
            .gap_1()
            .child(
                row()
                    .id("graph-settings")
                    .occlude()
                    .size_8()
                    .justify_center()
                    .cursor_pointer()
                    .rounded_md()
                    .hover(|d| d.bg(rgb(0x353535)))
                    .child(
                        svg()
                            .path("icons/settings.svg")
                            .size(px(17.))
                            .text_color(rgb(0xaaaaaa)),
                    )
                    .on_click(cx.listener(|s, _, _, cx| {
                        s.settings = !s.settings;
                        cx.notify()
                    })),
            )
            .when(self.settings, |d| {
                d.child(
                    col()
                        .occlude()
                        .p_2()
                        .rounded_lg()
                        .border_1()
                        .border_color(rgb(0x444444))
                        .bg(rgb(0x282828))
                        .gap_1()
                        .child(
                            row()
                                .gap_1()
                                .child(self.control("−", cx))
                                .child(self.control("+", cx))
                                .child(self.control("Fit", cx))
                                .child(self.control(
                                    if self.scene.paused { "Resume" } else { "Pause" },
                                    cx,
                                )),
                        )
                        .child(
                            row()
                                .gap_1()
                                .child(format!("Repulsion  {:.1}", self.scene.strength))
                                .child(self.control("Less", cx))
                                .child(self.control("More", cx)),
                        )
                        .child(
                            row()
                                .gap_1()
                                .child(format!("Link length  {:.0}", self.scene.spacing * 136.))
                                .child(self.control("Shorter", cx))
                                .child(self.control("Longer", cx)),
                        )
                        .child(self.control("Reset", cx)),
                )
            });
        div()
            .relative()
            .size_full()
            .overflow_hidden()
            .child(surface)
            .child(controls)
            .when(self.total > self.names.len(), |d| {
                d.child(div().absolute().bottom_2().left_2().child(format!(
                    "Showing {} of {} notes",
                    self.names.len(),
                    self.total
                )))
            })
    }
}
