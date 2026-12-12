use super::*;
use ui::{ACC, DIM, action};
impl Folio {
    pub fn network(&self, cx: &Context<Self>) -> Div {
        let mut nodes: Vec<_> = self.vault.notes.keys().collect();
        nodes.sort_by_key(|k| *k != &self.key);
        let count = nodes.len();
        nodes.truncate(160);
        let mut edges = vec![];
        let mut degree = vec![0; nodes.len()];
        for (i, k) in nodes.iter().enumerate() {
            for dest in links(&self.vault.notes[*k]) {
                if let Some(target) = self.vault.resolve(k, &dest)
                    && let Some(j) = nodes.iter().position(|p| **p == target)
                    && i != j
                {
                    edges.push((i, j));
                    degree[i] += 1;
                    degree[j] += 1;
                }
            }
        }
        let coords = layout(nodes.len(), &edges);
        let positions = coords.clone();
        let mut layer = div().flex_1().relative().overflow_hidden().child(
            canvas(
                move |_, _, _| (),
                move |bounds, _, w, _| {
                    let pos = |i: usize| {
                        point(
                            bounds.left() + bounds.size.width * positions[i].0,
                            bounds.top() + bounds.size.height * positions[i].1,
                        )
                    };
                    for (i, j) in edges {
                        let mut p = PathBuilder::stroke(px(1.));
                        p.move_to(pos(i));
                        p.line_to(pos(j));
                        if let Ok(path) = p.build() {
                            w.paint_path(
                                path,
                                rgb(if i == 0 || j == 0 { 0x746296 } else { 0x444444 }),
                            )
                        }
                    }
                },
            )
            .absolute()
            .size_full(),
        );
        for (i, (x, y)) in coords.into_iter().enumerate() {
            let k = nodes[i];
            let r = 4. + (degree[i] as f32).sqrt() * 1.8;
            layer = layer.child(
                action(("node", i), Open(k.clone()), cx)
                    .absolute()
                    .left(relative(x))
                    .top(relative(y))
                    .ml(px(-57.))
                    .mt(px(-r))
                    .w(px(114.))
                    .flex_col()
                    .gap_1()
                    .text_size(px(12.))
                    .text_color(rgb(if i == 0 { ACC } else { DIM }))
                    .child(div().rounded_full().size(px(r * 2.)).bg(rgb(if i == 0 {
                        ACC
                    } else {
                        0xb8b8b8
                    })))
                    .child(
                        div()
                            .w(px(114.))
                            .text_center()
                            .truncate()
                            .child(title(k).to_owned()),
                    ),
            )
        }
        if count > nodes.len() {
            layer = layer.child(
                div()
                    .absolute()
                    .bottom_2()
                    .left_2()
                    .child(format!("Showing {} of {count} notes", nodes.len())),
            )
        }
        layer
    }
}
// Keep the current note fixed and relax a deterministic spiral using springs and repulsion.
fn layout(n: usize, edges: &[(usize, usize)]) -> Vec<(f32, f32)> {
    let mut pts: Vec<_> = (0..n)
        .map(|i| {
            let a = i as f32 * 2.4;
            let r = (i as f32 / n as f32).sqrt() * 0.4;
            (0.5 + r * a.cos(), 0.5 + r * a.sin())
        })
        .collect();
    let spacing = 0.68 / (n.max(1) as f32).sqrt();
    for step in 0..70 {
        let mut forces = vec![(0., 0.); n];
        for i in 1..n {
            let (x, y) = pts[i];
            forces[i] = ((0.5 - x) * 0.26, (0.5 - y) * 0.26);
            for (j, &(u, v)) in pts.iter().enumerate() {
                if i != j {
                    let (dx, dy) = (x - u, y - v);
                    let f = spacing * spacing * 0.18 / (dx * dx + dy * dy + 0.0001);
                    forces[i].0 += f * dx;
                    forces[i].1 += f * dy;
                }
            }
        }
        for &(i, j) in edges {
            let (dx, dy) = (pts[i].0 - pts[j].0, pts[i].1 - pts[j].1);
            let f = 0.34 * (1. - spacing / (dx.hypot(dy).max(0.001)));
            forces[i].0 -= dx * f;
            forces[i].1 -= dy * f;
            forces[j].0 += dx * f;
            forces[j].1 += dy * f;
        }
        let speed = 0.018 * (1. - step as f32 / 70.);
        for i in 1..n {
            let (dx, dy) = forces[i];
            pts[i].0 = (pts[i].0 + dx.clamp(-speed, speed)).clamp(0.11, 0.89);
            pts[i].1 = (pts[i].1 + dy.clamp(-speed, speed)).clamp(0.09, 0.89)
        }
    }
    pts
}
#[::core::prelude::v1::test]
fn stable_layout() {
    let v = layout(12, &[(0, 4), (2, 7)]);
    assert_eq!(v[0], (0.5, 0.5));
    assert!(
        v.iter()
            .all(|(x, y)| *x > 0. && *x < 1. && *y > 0. && *y < 1.)
    )
}
