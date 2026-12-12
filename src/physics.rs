// World units are pixels at zoom 1. Time is in seconds.
use gpui::{Point, point};
use std::time::Instant;
pub type V = Point<f32>;
pub fn len(p: V) -> f32 {
    p.x.hypot(p.y)
}
fn cap(p: V, limit: f32) -> V {
    p * (limit / len(p).max(limit))
}
pub struct Body {
    pub pos: V,
    pub vel: V,
    pub radius: f32,
}
struct Grab {
    node: Option<usize>,
    start: V,
    last: V,
    time: Instant,
    speed: V,
    moved: bool,
}
pub struct Scene {
    pub nodes: Vec<Body>,
    pub edges: Vec<(usize, usize)>,
    pub pan: V,
    pub zoom: f32,
    drift: V,
    grab: Option<Grab>,
    forces: Vec<V>,
    sleeping: bool,
    pub paused: bool,
    accumulator: f32,
    pub strength: f32,
    pub spacing: f32,
}
impl Scene {
    pub fn new(n: usize, edges: Vec<(usize, usize)>) -> Self {
        let mut degree = vec![0; n];
        for &(i, j) in &edges {
            degree[i] += 1;
            degree[j] += 1
        }
        let nodes = (0..n)
            .map(|i| {
                let a = i as f32 * 2.39996;
                Body {
                    pos: point(a.cos(), a.sin()) * (48. * (i as f32).sqrt()),
                    vel: V::default(),
                    radius: 4.5 + 1.5 * (degree[i] as f32).sqrt().min(6.),
                }
            })
            .collect();
        Self {
            nodes,
            edges,
            pan: V::default(),
            zoom: (10. / n.max(1) as f32).sqrt().min(1.),
            drift: V::default(),
            grab: None,
            forces: vec![V::default(); n],
            sleeping: false,
            paused: false,
            accumulator: 0.,
            strength: 1.,
            spacing: 1.,
        }
    }
    pub fn screen(&self, i: usize) -> V {
        self.nodes[i].pos * self.zoom + self.pan
    }
    pub fn radius(&self, i: usize) -> f32 {
        self.nodes[i].radius * self.zoom.sqrt().clamp(0.5, 2.)
    }
    pub fn hit(&self, p: V) -> Option<usize> {
        (0..self.nodes.len())
            .filter(|&i| len(p - self.screen(i)) <= self.radius(i) + 2.)
            .min_by(|&i, &j| len(p - self.screen(i)).total_cmp(&len(p - self.screen(j))))
    }
    pub fn zoom_at(&mut self, p: V, factor: f32) {
        if self.grab.is_some() {
            return;
        }
        let next = (self.zoom * factor).clamp(0.08, 5.);
        self.pan = p - (p - self.pan) * (next / self.zoom);
        self.zoom = next;
        self.drift = V::default()
    }
    pub fn fit(&mut self, size: V) {
        let mut lo = point(f32::MAX, f32::MAX);
        let mut hi = point(f32::MIN, f32::MIN);
        for b in &self.nodes {
            lo.x = lo.x.min(b.pos.x);
            lo.y = lo.y.min(b.pos.y);
            hi.x = hi.x.max(b.pos.x);
            hi.y = hi.y.max(b.pos.y)
        }
        if !self.nodes.is_empty() {
            self.zoom = ((size.x - 130.) / (hi.x - lo.x).max(1.))
                .min((size.y - 100.) / (hi.y - lo.y).max(1.))
                .clamp(0.08, 1.5);
            self.pan = (lo + hi) * (-0.5 * self.zoom);
        }
        self.drift = V::default()
    }
    pub fn press(&mut self, p: V, t: Instant) {
        self.drift = V::default();
        let node = self.hit(p);
        if let Some(i) = node {
            self.nodes[i].vel = V::default()
        }
        self.grab = Some(Grab {
            node,
            start: p,
            last: p,
            time: t,
            speed: V::default(),
            moved: false,
        });
    }
    pub fn held(&self) -> bool {
        self.grab.is_some()
    }
    pub fn pinned(&self) -> Option<usize> {
        self.grab.as_ref().and_then(|g| g.node)
    }
    pub fn motion(&mut self, p: V, t: Instant) {
        let Some(g) = &mut self.grab else { return };
        if !g.moved && len(p - g.start) < 4. {
            return;
        }
        let delta = p - g.last;
        if len(delta) < 0.01 {
            return;
        }
        let dt = (t - g.time).as_secs_f32().max(0.005);
        let weight = 1. - (-dt * 36.).exp();
        g.speed = g.speed * (1. - weight) + cap(delta / dt, 1700.) * weight;
        g.moved = true;
        g.last = p;
        g.time = t;
        if let Some(i) = g.node {
            self.nodes[i].pos += delta / self.zoom;
            self.sleeping = false
        } else {
            self.pan += delta
        }
    }
    pub fn release(&mut self, p: V, t: Instant) -> Option<usize> {
        self.motion(p, t);
        let g = self.grab.take()?;
        if !g.moved {
            return g.node.filter(|&i| self.hit(p) == Some(i));
        }
        let speed = g.speed * (0.82 * (-(t - g.time).as_secs_f32() * 22.).exp());
        if let Some(i) = g.node {
            if !self.paused {
                self.nodes[i].vel = cap(speed / self.zoom, 1200.)
            }
            self.sleeping = false
        } else {
            self.drift = speed
        }
        None
    }
    pub fn wake(&mut self) {
        self.sleeping = false
    }
    pub fn advance(&mut self, dt: f32) -> bool {
        let dt = dt.min(0.08);
        if len(self.drift) > 1. {
            let decay = (-5.8 * dt).exp();
            self.pan += self.drift * ((1. - decay) / 5.8);
            self.drift *= decay
        }
        const STEP: f32 = 1. / 120.;
        if !self.paused && !self.sleeping {
            self.accumulator += dt;
            while self.accumulator >= STEP {
                self.accumulator -= STEP;
                self.step(STEP);
            }
        }
        len(self.drift) > 1. || (!self.sleeping && !self.paused)
    }
    fn step(&mut self, h: f32) {
        let pinned = self.pinned();
        for (f, b) in self.forces.iter_mut().zip(&self.nodes) {
            *f = b.pos * (-1.25)
        }
        for i in 0..self.nodes.len() {
            for j in 0..i {
                let d = self.nodes[i].pos - self.nodes[j].pos;
                let r2 = d.x * d.x + d.y * d.y + 225.;
                let force = d * (2_400_000. * self.strength / (r2 * r2.sqrt()));
                self.forces[i] += force;
                self.forces[j] -= force;
            }
        }
        for &(i, j) in &self.edges {
            let d = self.nodes[i].pos - self.nodes[j].pos;
            let spring = d * ((1. - 136. * self.spacing / len(d).max(1.)) * 8.);
            self.forces[i] -= spring;
            self.forces[j] += spring;
        }
        let mut still = true;
        for (i, b) in self.nodes.iter_mut().enumerate() {
            if pinned == Some(i) {
                continue;
            }
            b.vel = cap((b.vel + self.forces[i] * h) * (-4.6 * h).exp(), 1400.);
            b.pos += b.vel * h;
            still &= len(b.vel) < 0.45 && len(self.forces[i]) < 2.5;
        }
        self.sleeping = still
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;
    #[test]
    fn circle_not_label() {
        let s = Scene::new(1, vec![]);
        assert_eq!(s.hit(point(0., 0.)), Some(0));
        assert_eq!(s.hit(point(30., 3.)), None)
    }
    #[test]
    fn zoom_anchor() {
        let mut s = Scene::new(2, vec![]);
        let p = point(100., -45.);
        s.zoom_at(p, 1.7);
        assert!(len((p - s.pan) / s.zoom - p) < 0.001)
    }
    #[test]
    fn release_is_not_click() {
        let mut s = Scene::new(2, vec![(0, 1)]);
        let t = Instant::now();
        let p = point(90., 10.);
        s.press(V::default(), t);
        s.motion(p, t + Duration::from_millis(80));
        s.advance(0.05);
        assert_eq!(s.screen(0), p);
        assert_eq!(s.release(p, t + Duration::from_millis(85)), None);
        s.advance(0.016);
        assert!(s.screen(0).x > 90.);
    }
    #[test]
    fn pan_coasts_then_stops() {
        let mut s = Scene::new(1, vec![]);
        let t = Instant::now();
        s.press(point(50., 0.), t);
        s.release(point(100., 0.), t + Duration::from_millis(60));
        s.advance(0.016);
        assert!(s.pan.x > 50.);
        for _ in 0..180 {
            s.advance(0.016);
        }
        assert!(!s.advance(0.016))
    }
    #[test]
    fn click_tolerates_jitter() {
        let mut s = Scene::new(1, vec![]);
        let t = Instant::now();
        s.press(V::default(), t);
        assert_eq!(s.release(point(2., 1.), t), Some(0))
    }
    #[test]
    fn simulations_agree_across_frame_rates() {
        let make = || Scene::new(3, vec![(0, 1), (1, 2)]);
        let (mut a, mut b) = (make(), make());
        for _ in 0..60 {
            a.advance(1. / 60.);
        }
        for _ in 0..30 {
            b.advance(1. / 30.);
        }
        assert!(len(a.screen(1) - b.screen(1)) < 0.1);
    }
}
