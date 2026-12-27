//! Shared ground navigation. A search runs only for blocked actors and is
//! sliced over simulation ticks. Movement still sweeps the real body every tick.
use super::*;
use mini_walls::Grid;
use std::{
    cmp::Reverse,
    collections::{BinaryHeap, HashMap},
};

type Cell = (i16, i16);
const ROOT: Cell = (0, 0);
const STEPS: [Cell; 8] = [
    (1, 0),
    (0, 1),
    (-1, 0),
    (0, -1),
    (1, 1),
    (-1, 1),
    (-1, -1),
    (1, -1),
];
const LIMIT: usize = 4096;

#[derive(Default)]
struct Search {
    origin: Vec2,
    pitch: f32,
    goal: Vec2,
    best: Cell,
    distance: f32,
    // Total estimate, distance to destination, cost so far, position.
    queue: BinaryHeap<Reverse<(u32, u32, u32, Cell)>>,
    nodes: HashMap<Cell, (u32, Cell)>,
}

impl Search {
    fn point(&self, c: Cell) -> Vec2 {
        self.origin + pt(c.0 as f32, c.1 as f32) * self.pitch
    }
    fn begin(&mut self, grid: &Grid, p: Vec2, target: Vec2, r: f32) {
        self.origin = p;
        self.pitch = if r > 1. { 4. } else { 1.5 };
        self.goal = clamp_campus(target);
        // Building centres and some moving goals are not walkable. Aim for
        // the outer face on the approach side, never an interior cell.
        if !clear(grid.near(self.goal), self.goal, r) {
            let d = p - self.goal;
            let n = (d.length() / self.pitch).ceil().max(1.) as usize;
            for i in 1..=n {
                let q = self.goal + d * (i as f32 / n as f32);
                if clear(grid.near(q), q, r) {
                    self.goal = q;
                    break;
                }
            }
        }
        self.nodes.clear();
        self.queue.clear();
        self.queue.push(Reverse((0, 0, 0, ROOT)));
        self.nodes.insert(ROOT, (0, ROOT));
        self.best = ROOT;
        self.distance = p.distance_squared(self.goal);
    }

    // Weighted A* with an explicit work limit. Check every diagonal as a
    // segment; two free endpoints alone do not make a corner passable.
    fn expand(&mut self, grid: &Grid, r: f32, steps: usize) -> Option<Cell> {
        for i in 0..steps {
            let Some(Reverse((_, _, g, c))) = self.queue.pop() else {
                return Some(self.best);
            };
            if self.nodes[&c].0 != g {
                continue;
            }
            let here = self.point(c);
            let d = here.distance_squared(self.goal);
            if d < self.distance {
                self.best = c;
                self.distance = d;
            }
            if (d <= self.pitch * self.pitch * 2. || i % 12 == 0) && grid.line(here, self.goal, r) {
                return Some(c);
            }
            if self.nodes.len() >= LIMIT {
                return Some(self.best);
            }
            for (dx, dy) in STEPS {
                let next = (c.0 + dx, c.1 + dy);
                let cost = g + if dx == 0 || dy == 0 { 10 } else { 14 };
                if self.nodes.get(&next).is_some_and(|&(v, _)| v <= cost) {
                    continue;
                }
                let q = self.point(next);
                if q != clamp_campus(q) || !grid.line(here, q, r) {
                    continue;
                }
                let h = (q.distance(self.goal) * 11.5 / self.pitch) as u32;
                self.nodes.insert(next, (cost, c));
                self.queue.push(Reverse((cost + h, h, cost, next)));
            }
        }
        None
    }
}

#[derive(Default)]
pub(super) struct Route {
    search: Search,
    path: Vec<Vec2>,
    target: Vec2,
    retry: f32,
    check: f32,
    active: bool,
}

impl Route {
    pub(super) fn waiting(&self) -> bool {
        self.retry > 0.
    }
    // None means a clear direct route. Otherwise return the next safe point.
    pub(super) fn waypoint(
        &mut self,
        grid: &Grid,
        p: Vec2,
        target: Vec2,
        r: f32,
        dt: f32,
    ) -> Option<Vec2> {
        self.check -= dt;
        self.retry -= dt;
        let drift = self.target.distance_squared(target);
        if self.check <= 0.
            || drift > 16. * 16.
            || (self.path.is_empty() && !self.active && self.retry <= 0.)
        {
            self.check = 0.18;
            if grid.line(p, target, r) {
                self.path.clear();
                self.active = false;
                self.retry = 0.;
                return None;
            }
        }
        if drift > 16. * 16. || (self.active && p.distance_squared(self.search.origin) > 0.25) {
            self.path.clear();
            self.active = false;
            self.retry = 0.;
        }
        while self
            .path
            .last()
            .is_some_and(|q| q.distance_squared(p) < 0.16)
        {
            self.path.pop();
        }
        if let Some(&q) = self.path.last()
            && !grid.line(p, q, r)
        {
            self.path.clear();
        }
        if self.path.is_empty() && !self.active {
            if self.retry > 0. {
                return Some(p);
            }
            self.target = target;
            self.search.begin(grid, p, target, r);
            self.active = true;
        }
        if self.active {
            let steps = if r > 1. { 96 } else { 48 };
            let Some(mut c) = self.search.expand(grid, r, steps) else {
                return Some(p);
            };
            self.active = false;
            let end = self.search.point(c);
            if grid.line(end, self.search.goal, r) && end.distance_squared(self.search.goal) > 0.16
            {
                self.path.push(self.search.goal);
            }
            while c != ROOT {
                self.path.push(self.search.point(c));
                c = self.search.nodes[&c].1;
            }
            if self.path.is_empty() {
                self.retry = 0.55;
                return Some(p);
            }
        }
        // Pull the next corners straight only if the full footprint fits.
        while self.path.len() > 1 && grid.line(p, self.path[self.path.len() - 2], r) {
            self.path.pop();
        }
        self.path.last().copied()
    }
}
