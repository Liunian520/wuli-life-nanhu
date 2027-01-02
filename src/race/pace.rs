//! Local practice targets. No physics bodies, score bonuses or network data.
use super::*;

// Use a sparse path only on the minimap. Even a car left parked overnight
// cannot grow the buffer past 3,000 samples, or affect another course.
const MAX_POINTS: usize = 3000;
const SAMPLE: f32 = 0.2;

#[derive(Default)]
pub(super) struct Trace {
    gates: Vec<f32>,
    samples: Vec<(f32, Vec2)>,
}

impl Trace {
    fn record(&mut self, time: f32, p: Vec2, force: bool) {
        if self.samples.len() < MAX_POINTS
            && (force
                || self
                    .samples
                    .last()
                    .is_none_or(|&(at, _)| time - at >= SAMPLE))
        {
            self.samples.push((time, p));
        }
    }

    fn position(&self, time: f32) -> Option<Vec2> {
        let next = self.samples.partition_point(|&(at, _)| at <= time);
        let &(a, p) = self.samples.get(next.checked_sub(1)?)?;
        let &(b, q) = self.samples.get(next)?;
        // Penalties, recovery and the meeting can stop or teleport a car.
        // Never draw a false shortcut across the infield.
        if b - a > 0.4 || p.distance_squared(q) > (NITRO_TOP * (b - a) + 1.).powi(2) {
            return Some(p);
        }
        Some(p.lerp(q, (time - a) / (b - a)))
    }
}

#[derive(Default)]
pub(super) struct Pace {
    current: Trace,
    pub delta: Option<f32>,
    pub clean: u8,
    pub streak: u8,
    pub longest: u8,
    pub dirty: bool,
}

impl Race {
    pub(super) fn sample(&mut self, p: Vec2) {
        self.pace.current.record(self.lap_clock, p, false);
    }
    pub(super) fn mark_gate(&mut self, time: f32, at: Vec2) {
        let pace = &mut self.pace;
        let line = &mut self.traces[self.track];
        pace.delta = line
            .gates
            .get(pace.current.gates.len())
            .map(|reference| time - reference);
        pace.current.gates.push(time);
        if !pace.dirty {
            pace.clean += 1;
            pace.streak += 1;
            pace.longest = pace.longest.max(pace.streak);
        }
        pace.dirty = false;
        if self.next == 0 {
            pace.current.record(time, at, true);
            if self.best.is_none_or(|previous| time < previous) {
                std::mem::swap(line, &mut pace.current);
            }
            pace.current.gates.clear();
            pace.current.samples.clear();
            pace.current.record(0., at, true);
        }
    }
    pub(super) fn break_streak(&mut self) {
        self.pace.dirty = true;
        self.pace.streak = 0;
    }
    pub(super) fn ghost(&self) -> Option<Vec2> {
        self.traces[self.track].position(self.lap_clock)
    }
    pub(super) fn chase_label(&self) -> String {
        match self.pace.delta {
            Some(diff) if diff.abs() < 0.005 => "持平".into(),
            Some(diff) if diff < 0. => format!("快 {:.2}s", -diff),
            Some(diff) => format!("慢 {diff:.2}s"),
            None if self.best.is_some() => "追最佳".into(),
            None => "首圈".into(),
        }
    }

    // Keep completed personal laps in this session only, even across the pause
    // menu or a trip to another mode. Never resume an unfinished attempt.
    pub(crate) fn between_rounds(&mut self) -> Self {
        if self.active {
            self.records[self.track] = self.best;
        }
        Self {
            records: self.records,
            traces: std::mem::take(&mut self.traces),
            ..Self::default()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn replay_is_bounded_and_never_cuts_across_a_recovery() {
        let mut trace = Trace::default();
        trace.record(0., Vec2::ZERO, true);
        trace.record(0.2, pt(6., 0.), false);
        trace.record(3.2, pt(56., 18.), false);
        assert_eq!(trace.position(0.1), Some(pt(3., 0.)));
        assert_eq!(trace.position(2.), Some(pt(6., 0.)));
        assert_eq!(trace.position(3.3), None);
        for i in 0..MAX_POINTS * 2 {
            trace.record(4. + i as f32, Vec2::X, false);
        }
        assert_eq!(trace.samples.len(), MAX_POINTS);
    }
}
