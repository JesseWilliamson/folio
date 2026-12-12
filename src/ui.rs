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
fn button(name: &'static str, c: Cmd, cx: &Context<Folio>) -> Stateful<Div> {
    let tip = match c {
        Graph => "Graph view",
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
        .child(icon(name))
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
    fn explorer(&self, cx: &Context<Self>) -> Div {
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
        let list = uniform_list(
            "files",
            rows.len(),
            cx.processor(move |_, range: std::ops::Range<usize>, _, cx| {
                range
                    .map(|n| {
                        let (cmd, text, indent, folder, active) = &rows[n];
                        action(("entry", n), cmd.clone(), cx)
                            .h(px(27.))
                            .mx(px(9.))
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
        .flex_1()
        .min_h_0();
        let mut panel = col()
            .w(px(229.))
            .h_full()
            .flex_shrink_0()
            .bg(rgb(SIDE))
            .border_r_1()
            .border_color(rgb(LINE))
            .text_color(rgb(0xbcbcbc));
        panel = panel.child(
            bar()
                .child(button("folder-closed", Files, cx))
                .child(button("search", Search, cx))
                .child(button("star", Stars, cx))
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
                    .child(button("redo-2", Reload, cx)),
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
    fn inspector(&self, body: &str, cx: &Context<Self>) -> Div {
        let mut panel = col()
            .w(px(246.))
            .flex_shrink_0()
            .h_full()
            .border_l_1()
            .border_color(rgb(LINE))
            .bg(rgb(SIDE))
            .child(
                bar()
                    .child(button("arrow-left", Links, cx))
                    .child(button("menu", Outline, cx))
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
            list = list.child(section("Outline".into()));
            for l in body
                .lines()
                .filter(|l| l.starts_with('#') && l.trim_start_matches('#').starts_with(' '))
            {
                list = list.child(
                    div()
                        .py_1()
                        .pl(px((l.len() - l.trim_start_matches('#').len()) as f32 * 9.))
                        .child(l.trim_start_matches('#').trim().to_string()),
                )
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
            list = list.child(section(format!("Linked mentions   {}", incoming.len())));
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
            let targets = links(body);
            list = list.child(section(format!("Outgoing links   {}", targets.len())));
            for (i, t) in targets.into_iter().enumerate() {
                list = list.child(
                    action(("dest", i), Follow(t.clone()), cx)
                        .px_2()
                        .h_7()
                        .child(label(t)),
                )
            }
        }
        panel = panel.child(list);
        panel
    }
}
fn section(name: String) -> Div {
    row()
        .flex_shrink_0()
        .gap_1()
        .mt_3()
        .mb_1()
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(rgb(0xd3d3d3))
        .child(icon("chevron-down").size(px(13.)))
        .child(name)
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
        for (i, k) in self.tabs.iter().enumerate() {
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
        if self.graph {
            tabs = tabs.child(
                action("graph-tab", Graph, cx)
                    .bg(rgb(BG))
                    .px_3()
                    .h(px(34.))
                    .child("Graph view    ×"),
            )
        }
        let right = self.right && w.viewport_size().width > px(960.);
        let mut center = col()
            .flex_1()
            .min_w_0()
            .h_full()
            .bg(rgb(BG))
            .child(
                bar()
                    .bg(rgb(SIDE))
                    .when(!self.left, |d| d.child(button("panel-left", Left, cx)))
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
            self.network(cx).into_any_element()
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
                col()
                    .id(SharedString::from(format!("reading/{}", self.key)))
                    .flex_1()
                    .overflow_y_scroll()
                    .child(
                        page.flex_shrink_0()
                            .pb_20()
                            .children(reader::render(&body, cx)),
                    )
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
            .child(button("chart-pie", Graph, cx))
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
                    .when(
                        self.left && w.viewport_size().width > px(620.)
                            || matches!(self.mode, Search | New),
                        |d| d.child(self.explorer(cx).id("explorer")),
                    )
                    .child(center)
                    .when(right, |d| {
                        d.child(self.inspector(&body, cx).id("inspector"))
                    }),
            )
            .when(matches!(self.mode, Palette | Switch), |d| {
                d.child(self.picker(cx))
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
