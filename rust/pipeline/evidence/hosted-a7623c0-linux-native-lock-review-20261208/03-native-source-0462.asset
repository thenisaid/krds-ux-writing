//! ForceAtlas2/Barnes–Hut calculations used by the original vis-network 9.1.9 renderer.
//! Reference sources are retained under characterization/reference and never linked.

#[derive(Clone, Debug)]
pub(crate) struct Point {
    pub x: f64,
    pub y: f64,
    pub vx: f64,
    pub vy: f64,
    pub radius: f64,
    pub mass: f64,
    pub degree: f64,
}

#[derive(Clone)]
pub(crate) struct Alea {
    state: [f64; 3],
    carry: f64,
}
impl Alea {
    pub fn new(seed: &str) -> Self {
        let mut n = 0xefc8249du32 as f64;
        let mut mash = |text: &str| {
            for unit in text.encode_utf16() {
                n += unit as f64;
                let mut h = 0.02519603282416938 * n;
                n = h.floor() % 4294967296.0;
                h -= n;
                h *= n;
                n = h.floor() % 4294967296.0;
                h -= n;
                n += h * 4294967296.0;
            }
            (n.floor() % 4294967296.0) * 2.3283064365386963e-10
        };
        let mut state = [mash(" "), mash(" "), mash(" ")];
        for s in &mut state {
            *s -= mash(seed);
            if *s < 0.0 {
                *s += 1.0;
            }
        }
        Self { state, carry: 1.0 }
    }
    pub fn next(&mut self) -> f64 {
        let t = 2091639.0 * self.state[0] + self.carry * 2.3283064365386963e-10;
        self.state[0] = self.state[1];
        self.state[1] = self.state[2];
        self.carry = t as i32 as f64;
        self.state[2] = t - self.carry;
        self.state[2]
    }
}

struct Branch {
    x: f64,
    y: f64,
    mass: f64,
    min_x: f64,
    min_y: f64,
    size: f64,
    inverse: f64,
    point: Option<usize>,
    children: Option<Box<[Branch; 4]>>,
}
impl Branch {
    fn new(min_x: f64, min_y: f64, size: f64, inverse: f64) -> Self {
        Self {
            x: 0.0,
            y: 0.0,
            mass: 0.0,
            min_x,
            min_y,
            size,
            inverse,
            point: None,
            children: None,
        }
    }
    fn add_mass(&mut self, node: &Point) {
        let total = self.mass + node.mass;
        let inverse = 1.0 / total;
        self.x = self.x * self.mass + node.x * node.mass;
        self.x *= inverse;
        self.y = self.y * self.mass + node.y * node.mass;
        self.y *= inverse;
        self.mass = total;
    }
    fn split(&mut self, points: &mut [Point], random: &mut Alea) {
        let point = self.point.take();
        if point.is_some() {
            self.x = 0.0;
            self.y = 0.0;
            self.mass = 0.0;
        }
        let size = self.size * 0.5;
        let inverse = self.inverse * 2.0;
        self.children = Some(Box::new([
            Self::new(self.min_x, self.min_y, size, inverse),
            Self::new(self.min_x + size, self.min_y, size, inverse),
            Self::new(self.min_x, self.min_y + size, size, inverse),
            Self::new(self.min_x + size, self.min_y + size, size, inverse),
        ]));
        if let Some(index) = point {
            self.insert(index, points, random);
        }
    }
    fn insert(&mut self, index: usize, points: &mut [Point], random: &mut Alea) {
        self.add_mass(&points[index]);
        let region = usize::from(points[index].x >= self.min_x + self.size * 0.5)
            + usize::from(points[index].y >= self.min_y + self.size * 0.5) * 2;
        let Some(children) = &mut self.children else {
            return;
        };
        let branch = &mut children[region];
        if branch.children.is_some() {
            branch.insert(index, points, random);
        } else if let Some(old) = branch.point {
            if points[old].x == points[index].x && points[old].y == points[index].y {
                points[index].x += random.next();
                points[index].y += random.next();
            } else {
                branch.split(points, random);
                branch.insert(index, points, random);
            }
        } else {
            branch.point = Some(index);
            branch.add_mass(&points[index]);
        }
    }
    fn force(&self, index: usize, node: &Point, random: &mut Alea, force: &mut (f64, f64)) {
        if self.point.is_none() && self.children.is_none() {
            return;
        }
        let mut dx = self.x - node.x;
        let dy = self.y - node.y;
        let mut distance = (dx * dx + dy * dy).sqrt();
        if distance * self.inverse > 2.0 || (self.children.is_none() && self.point != Some(index)) {
            if distance == 0.0 {
                distance = 0.1 * random.next();
                dx = distance;
            }
            if node.radius != 0.0 {
                distance = (0.1 + 0.7 * node.radius).max(distance - node.radius);
            }
            let gravity = -80.0 * self.mass * node.mass * node.degree / (distance * distance);
            force.0 += dx * gravity;
            force.1 += dy * gravity;
        } else if let Some(children) = &self.children {
            for child in children.iter() {
                child.force(index, node, random, force);
            }
        }
    }
}

fn tree(points: &mut [Point], random: &mut Alea) -> Option<Branch> {
    let first = points.first()?;
    let (mut min_x, mut max_x, mut min_y, mut max_y) = (first.x, first.x, first.y, first.y);
    for point in points.iter().skip(1).filter(|p| p.mass > 0.0) {
        min_x = min_x.min(point.x);
        max_x = max_x.max(point.x);
        min_y = min_y.min(point.y);
        max_y = max_y.max(point.y);
    }
    let difference = (max_x - min_x).abs() - (max_y - min_y).abs();
    if difference > 0.0 {
        min_y -= 0.5 * difference;
        max_y += 0.5 * difference;
    } else {
        min_x += 0.5 * difference;
        max_x -= 0.5 * difference;
    }
    let size = 1e-5f64.max((max_x - min_x).abs());
    let mut root = Branch::new(
        0.5 * (min_x + max_x) - size * 0.5,
        0.5 * (min_y + max_y) - size * 0.5,
        size,
        1.0 / size,
    );
    root.split(points, random);
    for i in 0..points.len() {
        if points[i].mass > 0.0 {
            root.insert(i, points, random);
        }
    }
    Some(root)
}

fn step(
    points: &mut [Point],
    edges: &[(usize, usize)],
    timestep: f64,
    random: &mut Alea,
) -> (Vec<Point>, bool, bool) {
    let mut forces = points
        .iter()
        .map(|p| {
            let gravity = 0.005 * p.degree * p.mass;
            (-p.x * gravity, -p.y * gravity)
        })
        .collect::<Vec<_>>();
    if let Some(root) = tree(points, random)
        && let Some(children) = &root.children
    {
        for (i, node) in points.iter().enumerate() {
            if node.mass > 0.0 {
                for child in children.iter() {
                    child.force(i, node, random, &mut forces[i]);
                }
            }
        }
    }
    for &(a, b) in edges {
        if a == b {
            continue;
        }
        let dx = points[a].x - points[b].x;
        let dy = points[a].y - points[b].y;
        let distance = (dx * dx + dy * dy).sqrt().max(0.01);
        let spring = 0.06 * (270.0 - distance) / distance;
        forces[a].0 += dx * spring;
        forces[a].1 += dy * spring;
        forces[b].0 -= dx * spring;
        forces[b].1 -= dy * spring;
    }
    let previous = points.to_vec();
    let (mut maximum, mut average) = (0.0f64, 0.0f64);
    for (node, force) in points.iter_mut().zip(forces) {
        let df = 0.7 * node.vx;
        node.vx += (force.0 - df) / node.mass * timestep;
        node.vx = node.vx.clamp(-50.0, 50.0);
        node.x += node.vx * timestep;
        let df = 0.7 * node.vy;
        node.vy += (force.1 - df) / node.mass * timestep;
        node.vy = node.vy.clamp(-50.0, 50.0);
        node.y += node.vy * timestep;
        let velocity = (node.vx * node.vx + node.vy * node.vy).sqrt();
        maximum = maximum.max(velocity);
        average += velocity;
    }
    (
        previous,
        maximum < 0.75,
        average / (points.len() as f64) < 5.0,
    )
}

pub(crate) fn initialize(points: &mut [Point], seed: &str) {
    let mut rng = Alea::new(seed);
    let radius = points.len() as f64 + 50.0;
    for node in points {
        let angle = 2.0 * std::f64::consts::PI * rng.next();
        #[cfg(target_arch = "wasm32")]
        let (cos, sin) = (js_sys::Math::cos(angle), js_sys::Math::sin(angle));
        #[cfg(not(target_arch = "wasm32"))]
        let (cos, sin) = (angle.cos(), angle.sin());
        node.x = radius * cos;
        node.y = radius * sin;
        node.vx = 0.0;
        node.vy = 0.0;
    }
}

pub(crate) fn stabilize(points: &mut [Point], edges: &[(usize, usize)], iterations: usize) {
    if points.is_empty() {
        return;
    }
    let mut random = Alea::new("FORCE ATLAS 2 BASED REPULSION SOLVER");
    let (mut timestep, mut adaptive, mut counter) = (0.5, false, 0i32);
    for _ in 0..iterations {
        let (previous, stable, enabled) = if adaptive && counter % 3 == 0 {
            let original = points.to_vec();
            step(points, edges, timestep * 2.0, &mut random);
            let reference = points.to_vec();
            points.clone_from_slice(&original);
            step(points, edges, timestep, &mut random);
            let result = step(points, edges, timestep, &mut random);
            let quality = points.iter().zip(&reference).all(|(p, r)| {
                let (dx, dy) = (p.x - r.x, p.y - r.y);
                (dx * dx + dy * dy).sqrt() <= 0.3
            });
            if quality {
                timestep *= 1.2;
            } else if timestep / 1.2 < 0.5 {
                timestep = 0.5;
            } else {
                counter = -1;
                timestep = 0.5f64.max(timestep / 1.2);
            }
            counter += 1;
            result
        } else {
            if !adaptive {
                timestep = 0.5;
            }
            let result = step(points, edges, timestep, &mut random);
            if adaptive {
                counter += 1;
            }
            result
        };
        adaptive = enabled;
        if stable {
            points.clone_from_slice(&previous);
            break;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn empty_and_coincident_nodes_stabilize_without_nonfinite_coordinates() {
        stabilize(&mut [], &[], 300);
        let node = Point {
            x: 0.0,
            y: 0.0,
            vx: 0.0,
            vy: 0.0,
            radius: 15.0,
            mass: 1.0,
            degree: 2.0,
        };
        let mut points = vec![node.clone(), node];
        stabilize(&mut points, &[(0, 1)], 300);
        assert!(points.iter().all(|p| p.x.is_finite() && p.y.is_finite()));
        assert_ne!(points[0].x, points[1].x);
    }
}
