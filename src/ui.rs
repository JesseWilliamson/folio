use super::*;
pub const BG: u32 = 0x1e1e1e;
const SIDE: u32 = 0x262626;
const LINE: u32 = 0x363636;
pub const DIM: u32 = 0x999999;
pub const ACC: u32 = 0xb39afa;
pub fn row() -> Div {
    div().flex().items_center()
}
pub fn col() -> Div {
    div().flex().flex_col()
}
fn space() -> Div {
    div().flex_1()
}
fn icon(name: &str) -> Svg {
    svg()
        .path(format!("icons/{name}.svg"))
        .size(px(17.))
        .text_color(rgb(0xbababa))
}
pub fn action(id: impl Into<ElementId>, cmd: Cmd, cx: &Context<Folio>) -> Stateful<Div> {
    row()
        .id(id)
        .flex_shrink_0()
        .cursor_pointer()
        .rounded(px(5.))
        .hover(|d| d.bg(rgb(0x393939)))
        .on_click(cx.listener(move |s, _, w, cx| {
            cx.stop_propagation();
            s.run(cmd.clone(), w, cx)
        }))
}
fn graph_icon() -> impl IntoElement {
    canvas(
        |_, _, _| (),
        |b, _, w, _| {
            let a = b.center() + point(px(-5.), px(-3.));
            let c = b.center() + point(px(5.), px(-5.));
            let d = b.center() + point(px(2.), px(5.));
            let mut p = PathBuilder::stroke(px(1.4));
            p.move_to(c);
            p.line_to(a);
            p.line_to(d);
            if let Ok(p) = p.build() {
                w.paint_path(p, rgb(0xbababa))
            }
            for pos in [a, c, d] {
                let r = px(2.8);
                w.paint_quad(
                    fill(
                        Bounds::new(pos - point(r, r), size(r * 2., r * 2.)),
                        rgb(0xbababa),
                    )
                    .corner_radii(r),
                );
                let r = px(1.35);
                w.paint_quad(
                    fill(
                        Bounds::new(pos - point(r, r), size(r * 2., r * 2.)),
                        rgb(SIDE),
                    )
                    .corner_radii(r),
                );
            }
        },
    )
    .size(px(17.))
}
fn button(name: &'static str, c: Cmd, cx: &Context<Folio>) -> Stateful<Div> {
    let tip = match c {
        CollapseAll => "Collapse or expand all folders",
        Reveal => "Reveal active file",
        Graph | ShowGraph => "Graph view",
        New => "New note",
        Daily => "Open today's daily note",
        Palette => "Command palette",
        Files => "File explorer",
        Stars => "Bookmarks",
        Star => "Toggle bookmark",
        Left => "Toggle left sidebar",
        Right => "Toggle right sidebar",
        Sort => "Reverse sort order",
        Links => "Backlinks",
        Outline => "Outline",
        Read => "Switch reading and editing views",
        Search => "Search vault",
        Switch => "Quick switcher",
        Back => "Go back",
        Forward => "Go forward",
        Reload => "Reload vault",
        _ => name,
    };
    action(name, c, cx)
        .size(px(29.))
        .justify_center()
        .tooltip(move |w, cx| gpui_component::tooltip::Tooltip::new(tip).build(w, cx))
        .map(|d| {
            if name == "graph" {
                d.child(graph_icon())
            } else {
                d.child(icon(name))
            }
        })
}
fn bar() -> Div {
    row().flex_shrink_0().h(px(39.)).px(px(8.)).gap(px(2.))
}
fn label(s: impl Into<SharedString>) -> Div {
    div().truncate().child(s.into())
}
impl Folio {
    fn picker(&self, cx: &Context<Self>) -> Stateful<Div> {
        let choices = self.matches(cx);
        let mut panel = col()
            .id("picker")
            .w(relative(0.84))
            .max_w(px(568.))
            .bg(rgb(SIDE))
            .rounded(px(12.))
            .border_1()
            .border_color(rgb(0x474747))
            .shadow_lg()
            .p_2()
            .gap_1()
            .on_click(|_, _, cx| cx.stop_propagation())
            .child(
                div().p_2().child(
                    Input::new(&self.query)
                        .prefix(icon("search"))
                        .appearance(false)
                        .bordered(false),
                ),
            )
            .child(div().h_px().bg(rgb(LINE)));
        if choices.is_empty() {
            panel = panel.child(div().p_3().text_color(rgb(DIM)).child("No results"))
        }
        for (i, (name, c)) in choices.into_iter().take(10).enumerate() {
            panel = panel.child(
                action(("option", i), c, cx)
                    .px_3()
                    .h(px(33.))
                    .when(self.selected == i, |d| d.bg(rgb(0x424242)))
                    .child(label(name)),
            )
        }
        panel = panel.child(
            row()
                .px_3()
                .py_2()
                .text_color(rgb(DIM))
                .text_size(px(12.))
                .child("↑ ↓   Navigate       Enter   Select       Esc   Dismiss"),
        );
        div()
            .id("shade")
            .absolute()
            .inset_0()
            .bg(rgba(0x00000066))
            .flex()
            .justify_center()
            .pt(relative(0.12))
            .items_start()
            .occlude()
            .on_click(cx.listener(|s, _, w, cx| s.run(Cancel, w, cx)))
            .child(panel)
    }
    fn context_actions(
        &self,
        target: Cmd,
        p: Point<Pixels>,
        w: &Window,
        cx: &Context<Self>,
    ) -> Stateful<Div> {
        let pos = point(
            p.x.min((w.viewport_size().width - px(218.)).max(px(0.))),
            p.y.min((w.viewport_size().height - px(160.)).max(px(0.))),
        );
        let mut menu = col()
            .id("note-menu")
            .absolute()
            .top(pos.y)
            .left(pos.x)
            .w(px(208.))
            .p_1()
            .rounded_lg()
            .bg(rgb(0x292929))
            .border_1()
            .border_color(rgb(0x444444))
            .shadow_lg()
            .occlude();
        let items = match target {
            Open(k) => vec![
                ("Open in tab", Open(k.clone())),
                ("Reveal in explorer", Locate(k.clone())),
                ("Copy wiki link", CopyLink(k.clone())),
                (
                    if self.stars.contains(&k) {
                        "Remove bookmark"
                    } else {
                        "Bookmark"
                    },
                    Mark(k),
                ),
            ],
            Folder(k) => vec![
                ("New note in folder", NewIn(k.clone())),
                (
                    if self.collapsed.contains(&k) {
                        "Expand folder"
                    } else {
                        "Collapse folder"
                    },
                    Folder(k),
                ),
            ],
            _ => vec![],
        };
        for (name, c) in items {
            menu = menu.child(action(name, c, cx).h(px(30.)).px_2().child(name))
        }
        div()
            .id("dismiss-menu")
            .absolute()
            .inset_0()
            .occlude()
            .on_click(cx.listener(|s, _, _, cx| {
                s.popup = None;
                cx.notify()
            }))
            .on_mouse_down(
                MouseButton::Right,
                cx.listener(|s, _, _, cx| {
                    s.popup = None;
                    cx.notify()
                }),
            )
            .child(menu)
    }
    fn divider(&self, side: usize, offset: f32, cx: &Context<Self>) -> Stateful<Div> {
        let width = self.widths[side];
        div()
            .id(("divider", side))
            .absolute()
            .top_0()
            .bottom_0()
            .w(px(7.))
            .when(side == 0, |d| d.left(px(offset - 3.5)))
            .when(side == 1, |d| d.right(px(offset - 3.5)))
            .occlude()
            .cursor(CursorStyle::ResizeLeftRight)
            .hover(|d| d.bg(rgba(0x9873ed66)))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |s, e: &MouseDownEvent, _, cx| {
                    cx.stop_propagation();
                    if e.click_count == 2 {
                        s.widths[side] = [229., 246.][side]
                    } else {
                        s.resizing = Some((side, e.position.x.into(), width))
                    }
                    cx.notify()
                }),
            )
    }
    fn explorer(&mut self, width: f32, cx: &Context<Self>) -> Div {
        let mut rows = Vec::new();
        let mut folders = HashSet::new();
        let entries = if matches!(self.mode, Palette | Switch) {
            self.vault
                .notes
                .keys()
                .map(|k| (k.clone(), Open(k.clone())))
                .collect()
        } else {
            self.matches(cx)
        };
        for (key, cmd) in entries {
            let mut indent = 0.;
            let mut skip = false;
            if matches!(self.mode, Files | Palette | Switch) {
                let mut prefix = String::new();
                let mut parts = key.split('/').peekable();
                while let Some(part) = parts.next() {
                    if parts.peek().is_none() {
                        break;
                    }
                    if !prefix.is_empty() {
                        prefix.push('/')
                    }
                    prefix.push_str(part);
                    let closed = self.collapsed.contains(&prefix);
                    if folders.insert(prefix.clone()) {
                        rows.push((
                            Folder(prefix.clone()),
                            part.to_owned(),
                            indent,
                            Some(closed),
                            false,
                        ));
                    }
                    if closed {
                        skip = true;
                        break;
                    }
                    indent += 15.;
                }
            }
            if skip {
                continue;
            }
            let text = if matches!(self.mode, Files | Palette | Switch) {
                title(&key).to_owned()
            } else {
                key.clone()
            };
            rows.push((cmd, text, indent, None, self.key == key && !self.graph));
        }
        if self.reveal && self.mode == Files {
            self.reveal = false;
            if let Some(n) = rows.iter().position(|row| row.4) {
                self.file_scroll.scroll_to_item(n, ScrollStrategy::Center)
            }
        }
        let list = uniform_list(
            "files",
            rows.len(),
            cx.processor(move |_, range: std::ops::Range<usize>, _, cx| {
                range
                    .map(|n| {
                        let (cmd, text, indent, folder, active) = &rows[n];
                        let entry = cmd.clone();
                        let target = cmd.clone();
                        let middle = cmd.clone();
                        row()
                            .id(("entry", n))
                            .cursor_pointer()
                            .rounded(px(5.))
                            .hover(|d| d.bg(rgb(0x393939)))
                            .on_click(cx.listener(move |s, e: &ClickEvent, w, cx| {
                                cx.stop_propagation();
                                let m = e.modifiers();
                                if let Open(k) = &entry
                                    && !m.control
                                    && !m.platform
                                    && !s.graph
                                    && !s.tabs.contains(k)
                                    && s.flush(cx)
                                    && let Some(i) = s.tabs.iter().position(|v| v == &s.key)
                                {
                                    s.tabs[i] = k.clone();
                                }
                                s.run(entry.clone(), w, cx)
                            }))
                            .on_mouse_down(
                                MouseButton::Middle,
                                cx.listener(move |s, _, w, cx| {
                                    if let Open(_) = middle {
                                        s.run(middle.clone(), w, cx)
                                    }
                                }),
                            )
                            .on_mouse_down(
                                MouseButton::Right,
                                cx.listener(move |s, e: &MouseDownEvent, _, cx| {
                                    s.popup = Some((target.clone(), e.position));
                                    cx.notify()
                                }),
                            )
                            .w(px(width - 13.))
                            .h(px(27.))
                            .mx(px(6.))
                            .pl(px(indent + if folder.is_some() { 4. } else { 21. }))
                            .pr_1()
                            .gap_1()
                            .when_some(*folder, |d, closed| {
                                d.child(
                                    icon(if closed {
                                        "chevron-right"
                                    } else {
                                        "chevron-down"
                                    })
                                    .size(px(14.)),
                                )
                            })
                            .when(*active, |d| d.bg(rgb(0x3d3d3d)).text_color(rgb(0xe5e5e5)))
                            .child(label(text.clone()))
                    })
                    .collect()
            }),
        )
        .track_scroll(self.file_scroll.clone())
        .flex_1()
        .min_h_0();
        let mut panel = col()
            .w(px(width))
            .h_full()
            .flex_shrink_0()
            .bg(rgb(SIDE))
            .border_r_1()
            .border_color(rgb(LINE))
            .text_color(rgb(0xbcbcbc));
        panel = panel.child(
            bar()
                .child(
                    button("folder-closed", Files, cx)
                        .when(self.mode == Files, |d| d.bg(rgb(0x404040))),
                )
                .child(
                    button("search", Search, cx).when(self.mode == Search, |d| d.bg(rgb(0x404040))),
                )
                .child(button("star", Stars, cx).when(self.mode == Stars, |d| d.bg(rgb(0x404040))))
                .child(space())
                .child(button("panel-left", Left, cx)),
        );
        panel = if matches!(self.mode, New | Search) {
            panel.child(
                col()
                    .p_2()
                    .gap_2()
                    .child(match self.mode {
                        New => "New note · Folder/Name",
                        Search => "Search all notes",
                        _ => "Command palette",
                    })
                    .child(Input::new(&self.query).cleanable(true))
                    .when(self.mode == New, |d| {
                        d.child(
                            action("create", Submit, cx)
                                .justify_center()
                                .bg(rgb(0x7854ce))
                                .text_color(white())
                                .h_7()
                                .child("Create note"),
                        )
                    }),
            )
        } else {
            panel.child(
                bar()
                    .justify_center()
                    .child(button("plus", New, cx))
                    .child(button(
                        if self.reverse {
                            "sort-descending"
                        } else {
                            "sort-ascending"
                        },
                        Sort,
                        cx,
                    ))
                    .child(button("inspector", Reveal, cx))
                    .child(button("chevrons-up-down", CollapseAll, cx)),
            )
        };
        panel.child(list).child(
            bar()
                .border_t_1()
                .border_color(rgb(LINE))
                .child(icon("folder"))
                .child(div().w_1())
                .child(label(
                    self.vault
                        .root
                        .file_name()
                        .unwrap_or_default()
                        .to_string_lossy()
                        .to_string(),
                ))
                .child(space())
                .child(button("square-terminal", Palette, cx)),
        )
    }
    fn inspector(
        &self,
        width: f32,
        body: &str,
        headings: Vec<(usize, usize, String)>,
        cx: &Context<Self>,
    ) -> Div {
        let mut panel = col()
            .w(px(width))
            .flex_shrink_0()
            .h_full()
            .border_l_1()
            .border_color(rgb(LINE))
            .bg(rgb(SIDE))
            .child(
                bar()
                    .child(
                        button("arrow-left", Links, cx)
                            .when(self.right_mode == Links, |d| d.bg(rgb(0x404040))),
                    )
                    .child(
                        button("menu", Outline, cx)
                            .when(self.right_mode == Outline, |d| d.bg(rgb(0x404040))),
                    )
                    .child(space())
                    .child(button("panel-right", Right, cx)),
            );
        let mut list = col()
            .id("refs")
            .flex_1()
            .overflow_y_scroll()
            .px_3()
            .text_color(rgb(0xbababa));
        if self.right_mode == Outline {
            list = list.child(self.section("Outline".into(), 0, cx));
            if self.sections[0] {
                for (index, level, title) in headings {
                    list = list.child(
                        action(("heading", index), Heading(index), cx)
                            .py_1()
                            .pl(px(level as f32 * 10.))
                            .child(label(title)),
                    )
                }
            }
        } else {
            let incoming: Vec<_> = self
                .vault
                .incoming
                .get(&self.key)
                .into_iter()
                .flatten()
                .map(|k| (k, &self.vault.notes[k]))
                .collect();
            list = list.child(self.section(format!("Linked mentions   {}", incoming.len()), 1, cx));
            if self.sections[1] {
                for (i, (k, v)) in incoming.into_iter().enumerate() {
                    let snippet = v
                        .lines()
                        .find(|l| {
                            links(l)
                                .iter()
                                .any(|t| self.vault.resolve(k, t).as_ref() == Some(&self.key))
                        })
                        .unwrap_or_default()
                        .replace("[[", "")
                        .replace("]]", "")
                        .replace("**", "");
                    list = list.child(
                        action(("ref", i), Open(k.clone()), cx)
                            .flex_col()
                            .items_start()
                            .px_2()
                            .py_2()
                            .gap_1()
                            .child(
                                div()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .child(title(k).to_string()),
                            )
                            .child(
                                div()
                                    .text_size(px(12.))
                                    .text_color(rgb(DIM))
                                    .line_height(px(18.))
                                    .child(snippet.chars().take(110).collect::<String>()),
                            ),
                    )
                }
            }
            let targets = links(body);
            list = list.child(self.section(format!("Outgoing links   {}", targets.len()), 2, cx));
            if self.sections[2] {
                for (i, t) in targets.into_iter().enumerate() {
                    list = list.child(
                        action(("dest", i), Follow(t.clone()), cx)
                            .px_2()
                            .h_7()
                            .child(label(t)),
                    )
                }
            }
        }
        panel = panel.child(list);
        panel
    }
}
impl Folio {
    fn section(&self, name: String, i: usize, cx: &Context<Self>) -> Stateful<Div> {
        action(("section", i), Section(i), cx)
            .h_7()
            .flex_shrink_0()
            .gap_1()
            .mt_3()
            .mb_1()
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(rgb(0xd3d3d3))
            .child(
                icon(if self.sections[i] {
                    "chevron-down"
                } else {
                    "chevron-right"
                })
                .size(px(13.)),
            )
            .child(name)
    }
}
impl Render for Folio {
    fn render(&mut self, w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let body = if self.key.is_empty() {
            SharedString::default()
        } else {
            self.editor.read(cx).value()
        };
        let mut tabs = row()
            .id("tabs")
            .flex_1()
            .h_full()
            .overflow_x_scroll()
            .items_end();
        for i in 0..=self.tabs.len() {
            if self.network.is_some() && i == self.graph_tab.min(self.tabs.len()) {
                tabs = tabs.child(
                    action("graph-tab", ShowGraph, cx)
                        .rounded_b_none()
                        .rounded_t(px(8.))
                        .h(px(34.))
                        .pl_3()
                        .pr_1()
                        .gap_2()
                        .when(self.graph, |d| d.bg(rgb(BG)))
                        .child(graph_icon())
                        .child("Graph view")
                        .child(
                            action("close-graph", CloseGraph, cx)
                                .p_1()
                                .child(icon("close").size(px(13.))),
                        ),
                );
            }
            let Some(k) = self.tabs.get(i) else { continue };
            tabs = tabs.child(
                action(("tab", i), Open(k.clone()), cx)
                    .rounded_b_none()
                    .rounded_t(px(8.))
                    .gap_2()
                    .h(px(34.))
                    .w(px(161.))
                    .pl_3()
                    .pr_1()
                    .when(self.key == *k && !self.graph, |d| d.bg(rgb(BG)))
                    .child(icon("file").size(px(14.)))
                    .child(label(title(k).to_string()))
                    .child(space())
                    .child(
                        action(("close", i), Close(k.clone()), cx)
                            .p_1()
                            .child(icon("close").size(px(13.))),
                    ),
            )
        }
        let total = f32::from(w.viewport_size().width);
        let left = self.left && total > 600. || matches!(self.mode, Search | New);
        let right = self.right && total > if left { 820. } else { 600. };
        let available = (total - 43. - 330.).max(200.);
        let lw = self.widths[0].clamp(192., (available - if right { 184. } else { 0. }).max(192.));
        let rw = self.widths[1].clamp(184., (available - if left { lw } else { 0. }).max(184.));
        let mut headings = vec![];
        if self.right_mode == Outline && (!self.reading || self.graph) {
            let _ = reader::render(&body, cx, &mut headings);
        }

        let mut center = col()
            .flex_1()
            .min_w_0()
            .h_full()
            .bg(rgb(BG))
            .child(
                bar()
                    .bg(rgb(SIDE))
                    .when(!left, |d| d.child(button("panel-left", Left, cx)))
                    .child(tabs.child(button("plus", New, cx)))
                    .when(!right, |d| d.child(button("panel-right", Right, cx))),
            )
            .child(
                bar()
                    .child(button("arrow-left", Back, cx))
                    .child(button("arrow-right", Forward, cx))
                    .child(space())
                    .child(label(if self.graph {
                        "Graph view".into()
                    } else {
                        self.key.replace('/', "   /   ")
                    }))
                    .child(space())
                    .child(button(
                        if self.stars.contains(&self.key) {
                            "star-off"
                        } else {
                            "star"
                        },
                        Star,
                        cx,
                    ))
                    .child(button(
                        if self.reading { "file" } else { "book-open" },
                        Read,
                        cx,
                    ))
                    .child(button("ellipsis", Palette, cx)),
            );
        let content = if self.graph {
            div()
                .relative()
                .flex_1()
                .min_h_0()
                .children(self.network.clone())
                .into_any_element()
        } else if self.key.is_empty() {
            col()
                .flex_1()
                .items_center()
                .justify_center()
                .gap_3()
                .child(
                    action("new", New, cx)
                        .text_color(rgb(ACC))
                        .child("Create a new note"),
                )
                .child(action("switch", Search, cx).child("Open a note"))
                .into_any_element()
        } else {
            let page = col()
                .w_full()
                .max_w(px(754.))
                .mx_auto()
                .px(px(32.))
                .pt(px(30.))
                .text_size(px(16.))
                .line_height(px(25.))
                .text_color(rgb(0xdadada))
                .child(
                    div()
                        .flex_shrink_0()
                        .text_size(px(30.))
                        .line_height(px(40.))
                        .font_weight(FontWeight::BOLD)
                        .mb(px(17.))
                        .child(title(&self.key).to_string()),
                );
            if self.reading {
                page.id(SharedString::from(format!("reading/{}", self.key)))
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .track_scroll(&self.reading_scroll)
                    .pb_20()
                    .children(reader::render(&body, cx, &mut headings))
                    .into_any_element()
            } else {
                page.flex_1()
                    .min_h_0()
                    .pb_3()
                    .child(
                        div().flex_1().min_h_0().child(
                            Input::new(&self.editor)
                                .appearance(false)
                                .bordered(false)
                                .focus_bordered(false)
                                .h_full(),
                        ),
                    )
                    .into_any_element()
            }
        };
        center = center.child(content).child(
            row()
                .flex_shrink_0()
                .justify_end()
                .gap_3()
                .px_3()
                .h(px(26.))
                .text_size(px(12.))
                .text_color(rgb(DIM))
                .child(if self.dirty { "Saving…" } else { "" })
                .child(format!("{} words", body.split_whitespace().count()))
                .child(format!("{} characters", body.chars().count())),
        );
        let rail = col()
            .id("ribbon")
            .w(px(43.))
            .flex_shrink_0()
            .pt_1()
            .items_center()
            .gap_1()
            .bg(rgb(SIDE))
            .border_r_1()
            .border_color(rgb(LINE))
            .child(button("search", Switch, cx))
            .child(button("plus", New, cx))
            .child(button("graph", ShowGraph, cx).when(self.graph, |d| d.bg(rgb(0x414141))))
            .child(button("calendar", Daily, cx))
            .child(button("square-terminal", Palette, cx))
            .child(space())
            .child(button("panel-left", Left, cx))
            .child(div().h_1());
        col()
            .size_full()
            .track_focus(&self.focus)
            .capture_key_down(cx.listener(Self::keys))
            .text_size(px(13.))
            .text_color(rgb(0xc6c6c6))
            .child(
                div()
                    .flex()
                    .flex_1()
                    .min_h_0()
                    .child(rail)
                    .when(left, |d| d.child(self.explorer(lw, cx).id("explorer")))
                    .child(center)
                    .when(right, |d| {
                        d.child(self.inspector(rw, &body, headings, cx).id("inspector"))
                    }),
            )
            .when(left, |d| d.child(self.divider(0, 43. + lw, cx)))
            .when(right, |d| d.child(self.divider(1, rw, cx)))
            .when_some(self.resizing, |d, (side, from, width)| {
                d.child(
                    div()
                        .id("resizing")
                        .absolute()
                        .inset_0()
                        .occlude()
                        .cursor(CursorStyle::ResizeLeftRight)
                        .on_mouse_move(cx.listener(move |s, e: &MouseMoveEvent, _, cx| {
                            if e.pressed_button != Some(MouseButton::Left) {
                                s.resizing = None;
                            } else {
                                let delta = (f32::from(e.position.x) - from)
                                    * if side == 0 { 1. } else { -1. };
                                let limit = available
                                    - if side == 0 && right {
                                        rw
                                    } else if side == 1 && left {
                                        lw
                                    } else {
                                        0.
                                    };
                                s.widths[side] = (width + delta)
                                    .clamp([192., 184.][side], limit.clamp(192., 580.));
                            }
                            cx.notify()
                        })),
                )
            })
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|s, _, _, cx| {
                    if s.resizing.take().is_some() {
                        cx.notify()
                    }
                }),
            )
            .on_mouse_up_out(
                MouseButton::Left,
                cx.listener(|s, _, _, cx| {
                    if s.resizing.take().is_some() {
                        cx.notify()
                    }
                }),
            )
            .when(matches!(self.mode, Palette | Switch), |d| {
                d.child(self.picker(cx))
            })
            .when_some(self.popup.clone(), |d, (target, p)| {
                d.child(self.context_actions(target, p, w, cx))
            })
            .when(!self.error.is_empty(), |d| {
                d.child(
                    row()
                        .bg(rgb(0x632635))
                        .p_2()
                        .child(self.error.clone())
                        .child(space())
                        .when(self.dirty, |d| {
                            d.child(
                                action("recover", Recover, cx)
                                    .px_3()
                                    .py_1()
                                    .bg(rgb(0x422332))
                                    .child("Save draft as new note"),
                            )
                        }),
                )
            })
    }
}
