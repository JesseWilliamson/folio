use super::*;
use crate::ui::*;
use pulldown_cmark::{Event, Tag, TagEnd};
use std::ops::Range;
#[derive(Default)]
struct Block {
    text: String,
    styles: Vec<(Range<usize>, HighlightStyle)>,
    anchors: Vec<(Range<usize>, String)>,
    heading: usize,
    bullet: Option<String>,
    task: Option<(usize, bool)>,
}
impl Block {
    fn finish(&mut self, rows: &mut Vec<Div>, quote: bool, code: bool, cx: &Context<Folio>) {
        if self.text.is_empty() && self.task.is_none() {
            return;
        }
        let b = std::mem::take(self);
        let i = rows.len();
        let mut line = div()
            .flex()
            .flex_shrink_0()
            .w_full()
            .gap_2()
            .mb(px(if b.bullet.is_some() { 4. } else { 14. }));
        if b.heading > 0 {
            let size = match b.heading {
                1 => 28.,
                2 => 23.,
                3 => 20.,
                _ => 17.,
            };
            line = line
                .mt(px(9.))
                .text_size(px(size))
                .line_height(px(size + 8.))
                .font_weight(FontWeight::BOLD)
        }
        if quote {
            line = line
                .border_l_2()
                .border_color(rgb(0x9675ee))
                .pl_4()
                .py_1()
                .text_color(rgb(0xbfbfbf))
        }
        if code {
            line = line
                .font_family("monospace")
                .text_size(px(14.))
                .p_3()
                .bg(rgb(0x282828))
                .rounded_md()
        }
        if let Some((at, done)) = b.task {
            line = line
                .child(
                    action(("task", i), ToggleTask(at), cx)
                        .mt(px(5.))
                        .size(px(15.))
                        .rounded(px(3.))
                        .border_1()
                        .border_color(rgb(if done { ACC } else { DIM }))
                        .when(done, |d| {
                            d.bg(rgb(0x956aea)).child(
                                svg()
                                    .path("icons/check.svg")
                                    .size_full()
                                    .text_color(white()),
                            )
                        }),
                )
                .when(done, |d| d.text_color(rgb(DIM)))
        } else if let Some(mark) = b.bullet {
            line = line.child(div().ml_1().text_color(rgb(DIM)).child(mark))
        }
        let styled = StyledText::new(b.text).with_highlights(b.styles);
        let layout = styled.layout().clone();
        let anchors = b.anchors;
        let content = div()
            .flex_1()
            .min_w_0()
            .id(("line", i))
            .child(styled)
            .on_click(cx.listener(move |s, e: &ClickEvent, w, cx| {
                if let Ok(at) = layout.index_for_position(e.position())
                    && let Some((_, url)) = anchors.iter().find(|(r, _)| r.contains(&at))
                {
                    s.run(Follow(url.clone()), w, cx);
                }
            }));
        rows.push(line.child(content))
    }
}
pub fn render(
    body: &str,
    cx: &Context<Folio>,
    headings: &mut Vec<(usize, usize, String)>,
) -> Vec<Div> {
    let mut rows = vec![];
    let mut b = Block::default();
    let (mut bold, mut italic, mut strike, mut quote, mut code) =
        (false, false, false, false, false);
    let mut link = None;
    let mut lists = Vec::new();
    for (event, range) in vault::markdown(body).into_offset_iter() {
        match event {
            Event::Start(tag) => match tag {
                Tag::Heading { level, .. } => b.heading = level as usize,
                Tag::Emphasis => italic = true,
                Tag::Strong => bold = true,
                Tag::Strikethrough => strike = true,
                Tag::BlockQuote(_) => quote = true,
                Tag::CodeBlock(_) => code = true,
                Tag::Link { dest_url, .. } => link = Some(dest_url.to_string()),
                Tag::List(start) => lists.push(start),
                Tag::Item => {
                    b.finish(&mut rows, quote, code, cx);
                    b.bullet = Some(if let Some(Some(n)) = lists.last_mut() {
                        let s = format!("{n}.");
                        *n += 1;
                        s
                    } else {
                        "•".into()
                    })
                }
                _ => {}
            },
            Event::End(tag) => match tag {
                TagEnd::Paragraph | TagEnd::Heading(_) | TagEnd::Item => {
                    if b.heading > 0 && !b.text.is_empty() {
                        headings.push((rows.len(), b.heading, b.text.clone()));
                    }
                    b.finish(&mut rows, quote, code, cx)
                }
                TagEnd::List(_) => {
                    lists.pop();
                    rows.push(div().flex_shrink_0().h(px(10.)))
                }
                TagEnd::BlockQuote(_) => quote = false,
                TagEnd::CodeBlock => {
                    b.finish(&mut rows, quote, code, cx);
                    code = false
                }
                TagEnd::Emphasis => italic = false,
                TagEnd::Strong => bold = false,
                TagEnd::Strikethrough => strike = false,
                TagEnd::Link => link = None,
                _ => {}
            },
            Event::TaskListMarker(done) => b.task = Some((range.start, done)),
            Event::HardBreak | Event::SoftBreak => b.text.push('\n'),
            Event::Rule => rows.push(div().h_px().bg(rgb(0x444444)).my_3()),
            Event::Text(ref t)
            | Event::Code(ref t)
            | Event::Html(ref t)
            | Event::InlineHtml(ref t) => {
                let at = b.text.len();
                b.text.push_str(t);
                let r = at..b.text.len();
                let mut style = HighlightStyle::default();
                if let Some(url) = &link {
                    b.anchors.push((r.clone(), url.clone()));
                    style.color = Some(rgb(ACC).into());
                    style.underline = Some(UnderlineStyle {
                        thickness: px(1.),
                        ..Default::default()
                    })
                }
                if bold {
                    style.font_weight = Some(FontWeight::BOLD)
                }
                if italic {
                    style.font_style = Some(FontStyle::Italic)
                }
                if strike || matches!(b.task, Some((_, true))) {
                    style.strikethrough = Some(StrikethroughStyle {
                        thickness: px(1.),
                        ..Default::default()
                    })
                }
                if matches!(event, Event::Code(_)) {
                    style.background_color = Some(rgb(0x383838).into())
                }
                b.styles.push((r, style))
            }
            _ => {}
        }
    }
    b.finish(&mut rows, quote, code, cx);
    rows
}
