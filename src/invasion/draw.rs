//! Solid 3D physical meshes for Invasion Mode: Boxue concrete rubble & rebar, solid debris
//! and glass shards, student/teacher walker squads, charging racing car, supply drone, and
//! flanking animation clone bodies. All glowing energy VFX, magic circles, beams, explosions,
//! smoke clouds, and the sculpted Milk-Frog live in `vfx.rs`.
use super::*;

fn cross_badge(s: &mut Scene, p: Vec3, col: u32) {
    let a = vec3(0.28, 0., 0.);
    let b = vec3(0., 0.08, 0.);
    let e = vec3(0., 0.28, 0.);
    let f = vec3(0.08, 0., 0.);
    let z = vec3(0., 0., 0.07);
    for (u, v) in [(a, b), (f, e)] {
        for off in [-z, z] {
            let q = p + off;
            s.quad([q - u - v, q + u - v, q + u + v, q - u + v], c(col), 32.);
        }
    }
}

impl Raid {
    fn arena(&self, s: &mut Scene) {
        // Bent dark-steel rebar skeletons on collapsed Boxue & Nanhu Campus landmark zones.
        for b in &self.buildings {
            let lv = b.collapse;
            if lv <= 0.04 {
                continue;
            }
            let pos = if b.id < 6 { section(b.id) } else { b.center };
            let gy = ground(pos);
            let spread = if b.id < 6 {
                1.0
            } else {
                (b.radius * 0.14).clamp(1.4, 3.6)
            };
            s.origin = xyz(pos, gy);
            s.yaw = (b.id as f32) * 1.1;
            for j in 0..6 {
                let a = j as f32 * 1.05;
                let p0 = vec3(a.sin() * 2.8 * spread, 0.2, a.cos() * 2.0 * spread);
                let p1 = p0
                    + vec3(
                        a.cos() * 1.1,
                        (3.8 + if b.id < 6 { 0. } else { 1.6 }) * lv,
                        a.sin() * 0.9,
                    );
                s.rod(p0, p1, 0.12, 0.08, 0x3b3532, 5);
                s.rod(
                    p1,
                    p1 + vec3(a.sin() * 0.95, 0.75 * lv, -a.cos() * 0.85),
                    0.075,
                    0.045,
                    0x4b423c,
                    4,
                );
            }
            s.origin = Vec3::ZERO;
            s.yaw = 0.;
        }
    }

    fn particles(&self, s: &mut Scene) {
        // Smoke, Spark, and Orb particles are drawn as textured sprites in `vfx.rs`.
        for p in &self.particles {
            let u = p.age / p.life;
            let fade = (1. - u).max(0.08);
            match p.kind {
                ParticleKind::Debris => {
                    let w = p.size * (0.6 + 0.4 * fade);
                    s.cube(p.pos.x, p.pos.y, p.pos.z, w, w * 0.78, w, p.color);
                }
                ParticleKind::Glass => {
                    let r = p.size * fade;
                    let tilt = p.age * 9.;
                    let ux = vec3(tilt.cos(), tilt.sin(), 0.) * r;
                    let uy = vec3(-tilt.sin(), tilt.cos(), 0.4).normalize() * r * 0.65;
                    s.quad(
                        [
                            p.pos - ux - uy,
                            p.pos + ux - uy,
                            p.pos + ux + uy,
                            p.pos - ux + uy,
                        ],
                        c(p.color),
                        31.,
                    );
                }
                _ => {}
            }
        }
    }

    fn team(&self, s: &mut Scene, lite: bool) {
        for (i, _) in COLORS.iter().enumerate() {
            let pos = squad(i, self.time, self.frog_pos);
            if pos.distance(self.player) > 145. {
                continue;
            }
            let f = (self.frog_pos - pos).normalize_or_zero();
            let yaw = f.x.atan2(-f.y);
            let t = self.time + i as f32;
            for k in 0..if lite { 3 } else { 5 } {
                let faculty = k == 0;
                let d = match k {
                    0 => 0.,
                    1 => -1.8,
                    2 => 1.8,
                    3 => -3.3,
                    _ => 3.3,
                };
                let p = pos + f.perp() * d + f * if faculty { -1.4 } else { 0. };
                if !faculty
                    && self
                        .assimilated_students
                        .iter()
                        .any(|st| st.squad_idx == i && st.pos.distance(p) < 8.5)
                {
                    continue;
                }
                let model = if faculty {
                    models::Walker::Teacher(i)
                } else {
                    models::Walker::Student(i * 4 + k)
                };
                let cheer = if self.outcome == Result::Won {
                    0.8 * (t + self.end_time * 6.).sin().abs()
                } else {
                    0.
                };
                let gy = ground(p);
                if !s.needs_walker(xyz(p, gy + cheer)) {
                    continue;
                }
                model.draw(
                    s,
                    xyz(p, gy + cheer),
                    yaw,
                    (self.time * 6. + k as f32, 0.67),
                    Ride::Walk,
                    false,
                );
                s.origin = Vec3::ZERO;
                s.yaw = 0.;
                if faculty {
                    cross_badge(s, xyz(p, gy + 2.25 + cheer), 0xfff4cb);
                }
            }
        }
    }

    fn props(&self, s: &mut Scene) {
        let py = self.player_h;
        let forward = dir(self.player_face);
        let right = forward.perp();

        // Vehicle charge racing car body & wheels.
        if self.active[1] > 0. {
            let p = self.launch.lerp(self.frog_pos, ease(1. - self.active[1]));
            let fwd = self.frog_pos - self.launch;
            s.origin = xyz(p, ground(p));
            s.yaw = fwd.x.atan2(-fwd.y);
            s.cube(0., 0.6, 0., 2.2, 0.6, 4.25, COLORS[1]);
            s.cube(0., 1.08, 0.2, 1.67, 0.66, 2.01, 0x345676);
            for k in [-1., 1.] {
                for z in [-1.4, 1.4] {
                    s.rod(
                        vec3(k * 0.85, 0.41, z),
                        vec3(k * 1.25, 0.41, z),
                        0.46,
                        0.46,
                        0x27374b,
                        10,
                    );
                }
            }
            s.origin = Vec3::ZERO;
            s.yaw = 0.;
        }

        // Supply drone hovering over player.
        if self.active[3] > 0. {
            let p = xyz(self.player, py + 2.4 + 2. * self.active[3]);
            s.cube(p.x, p.y, p.z, 1.1, 0.78, 1.1, COLORS[3]);
            for side in [-1., 1.] {
                s.oval(p.x + side * 0.73, p.y + 0.56, p.z, 0.46, 0.46, INK);
            }
        }

        // Two flanking Animation Clones (real player body/limbs are drawn by main.rs!).
        if self.active[5] > 0. {
            for j in [-1., 1.] {
                let p = self.player + right * j * 2.4;
                person(
                    s,
                    p,
                    py,
                    self.player_face,
                    (self.stride, unit(self.speed / 6.)),
                    Ride::Walk,
                    COLORS[5],
                );
                s.origin = Vec3::ZERO;
                s.yaw = 0.;
            }
        }
    }

    fn assimilated(&self, s: &mut Scene) {
        // Real campus student silhouettes for infected classmates (glowing parasite halo & thermal overlay live in `vfx.rs`).
        for st in &self.assimilated_students {
            let gy = ground(st.pos);
            if !s.needs_walker(xyz(st.pos, gy)) {
                continue;
            }
            models::Walker::Student(st.squad_idx * 4 + (st.id as usize % 3) + 1).draw(
                s,
                xyz(st.pos, gy),
                st.yaw,
                (st.phase, 0.95),
                Ride::Walk,
                false,
            );
            s.origin = Vec3::ZERO;
            s.yaw = 0.;
        }
    }

    pub(crate) fn draw(&self, s: &mut Scene, lite: bool, _first_person: bool) {
        if self.extracting() {
            self.draw_sortie(s);
            self.particles(s);
            return;
        }
        self.arena(s);
        self.frog(s);
        self.team(s, lite);
        self.assimilated(s);
        self.draw_restored(s);
        self.props(s);
        self.particles(s);
    }
}
