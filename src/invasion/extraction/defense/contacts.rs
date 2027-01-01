//! Dynamic contacts live on the sortie, never on the permanent campus grid.
use super::*;
use crate::traversal::Solid;

// Local x, z, width, depth, bottom, top relative to the 53 mm art offset.
// Match art.rs and fixtures.rs at rest. Lights, leaves, moving flaps and
// firing effects cannot trap a player or interrupt a shot through a gap.
const PLINTH: [f32; 6] = [0., 0., 1.235, 0.789, -0.03, 0.146];
const SHELLS: [&[[f32; 6]]; works::NAMES.len()] = [
    &[], // A speed bump follows the surface instead of standing on a footing.
    &[
        PLINTH,
        [0., 0., 0.95, 0.60, 0.135, 1.085],
        [0., 0., 1.01, 0.65, 1.055, 1.465],
        [0., 0., 1.04, 0.68, 1.447, 1.532],
        [0., 0., 0.72, 0.996, 1.182, 1.292],
        [-0.93, 0., 0.58, 0.68, -0.025, 0.683],
        [0.93, 0., 0.58, 0.68, -0.025, 0.683],
    ],
    &[
        [0., 0., 6., 1.42, -0.03, 0.33],
        [0., 0., 5.9, 0.67, 0.325, 2.375],
        [0., 0., 6., 0.86, 2.37, 2.53],
    ],
    &[
        PLINTH,
        [0., 0., 0.52, 0.41, 0.115, 0.825],
        [0., 0., 0.155, 0.15, 0.725, 1.395],
        [0., 0., 0.79, 0.872, 1.05, 1.84],
        [-1.04, 0., 0.86, 0.66, -0.04, 1.738],
        [1.04, 0., 0.86, 0.66, -0.04, 1.738],
    ],
    &[
        [0., 0., 3.05, 1.14, -0.04, 0.5],
        [0., 0., 3.2, 1.28, 0.415, 0.565],
    ],
    &[
        [0., -0.85, 3.52, 0.15, -0.04, 0.16],
        [0., 0.85, 3.52, 0.15, -0.04, 0.16],
        [-0.46, -0.48, 1.93, 0.13, -0.036, 0.676],
        [0., 0., 1.93, 0.13, 0.014, 0.726],
        [0.46, 0.48, 1.93, 0.13, 0.064, 0.776],
        [-0.46, -0.48, 1.2, 0.2, 0.62, 0.965],
        [0., 0., 1.2, 0.2, 0.67, 1.025],
        [0.46, 0.48, 1.2, 0.2, 0.72, 1.07],
    ],
    &[
        [0., 0., 2.55, 1.03, -0.04, 0.92],
        [0., 0., 2.73, 1.18, 0.89, 1.01],
        [0., 0., 1.84, 0.71, 1.01, 1.205],
        [-1.14, 0., 0.095, 0.095, 0.9, 2.16],
        [1.14, 0., 0.095, 0.095, 0.9, 2.16],
        [0., 0., 2.97, 1.62, 1.95, 2.16],
        [0., -0.81, 2.97, 0.035, 1.77, 1.95],
        [0., 0.81, 2.97, 0.035, 1.77, 1.95],
        [0., 0., 0.62, 0.62, 2.11, 2.85],
    ],
    &[
        [0., 0., 2.57, 1.45, -0.045, 0.325],
        [0., 0., 2.35, 1.24, 0.3, 1.3],
        [0., 0., 2.43, 1.32, 1.225, 1.415],
        [-0.9, 0., 0.2, 1.36, 1.4, 1.5],
        [0.9, 0., 0.2, 1.36, 1.4, 1.5],
    ],
    &[
        [-2.42, 0., 0.95, 1.45, -0.035, 0.435],
        [2.42, 0., 0.95, 1.45, -0.035, 0.435],
        [-2.42, 0., 0.71, 1.11, 0.35, 2.97],
        [2.42, 0., 0.71, 1.11, 0.35, 2.97],
        [-2.42, 0., 0.86, 1.28, 2.875, 3.045],
        [2.42, 0., 0.86, 1.28, 2.875, 3.045],
        [0., 0., 5.84, 1.13, 2.975, 3.185],
        [0., 0., 6., 1.34, 3.155, 3.305],
        [0., 0., 1.5, 1.53, 2.86, 3.96],
    ],
    &[
        [-0.97, -0.93, 0.23, 0.59, -0.02, 0.60],
        [-0.97, 0.93, 0.23, 0.59, -0.02, 0.60],
        [0.57, -0.93, 0.23, 0.59, -0.02, 0.60],
        [0.57, 0.93, 0.23, 0.59, -0.02, 0.60],
        [-0.2, 0., 1.59, 2.8, 0.455, 1.025],
        [-0.2, 0., 1.38, 2.36, 1.01, 1.99],
        [-0.2, 0., 1.73, 2.82, 1.947, 2.093],
        [-0.2, 0., 1.4, 2.45, 2.07, 2.17],
        [1.17, 0., 0.11, 0.11, -0.075, 2.415],
        [1.17, 0., 0.97, 0.17, 1.675, 2.585],
    ],
    &[
        PLINTH,
        [-3., 0., 0.23, 0.54, -0.01, 0.507],
        [3., 0., 0.23, 0.54, -0.01, 0.507],
        [-0.48, 0., 0.22, 0.48, 0.13, 1.17],
        [0.48, 0., 0.22, 0.48, 0.13, 1.17],
        [-0.48, 0., 0.25, 0.52, 1.085, 1.235],
        [0.48, 0., 0.25, 0.52, 1.085, 1.235],
    ],
];

fn bounds(p: Vec2, size: Vec2, bottom: f32, top: f32) -> (Vec3, Vec3) {
    let r = size * 0.5;
    (xyz(p - r, bottom), xyz(p + r, top))
}

impl Tower {
    pub(in crate::invasion::extraction) fn contact_radius(&self) -> f32 {
        match self.kind {
            0 => 5.1,
            2 | 8 | 10 => 3.3,
            _ => 2.4,
        }
    }

    // Keep XZ local and Y in world coordinates. Rays only need one rotation,
    // regardless of how many solid parts make up this tower.
    fn boxes(&self, axis: Vec2) -> impl Iterator<Item = (Vec3, Vec3)> + '_ {
        let h = floor(self.p);
        let base = art::footing(self.kind, self.p, self.yaw, h);
        let y = base.map_or(h, |(_, top)| top) + 0.053;
        let slab =
            base.map(|(size, top)| bounds(Vec2::ZERO, size.xz(), top + 0.04 - size.y, top + 0.04));
        let parts = SHELLS[self.kind];
        let count = if self.kind == 0 {
            // One continuous strip on the plaza; follow individual treads on steps.
            if (0.01..library::DECK).contains(&h) {
                16
            } else {
                1
            }
        } else {
            parts.len()
        };
        slab.into_iter().chain((0..count).map(move |i| {
            if self.kind == 0 {
                let width = 10. / count as f32;
                let x = (i as f32 + 0.5) * width - 5.;
                let ground = if count == 1 {
                    h
                } else {
                    floor(self.p + axis * x)
                };
                // Keep even the last upgrade within traversal's walkable step.
                let rise = (0.138 + 0.03 * self.level as f32).min(0.25);
                return bounds(pt(x, 0.), pt(width, 0.94), ground, ground + rise);
            }
            let [x, z, w, d, bottom, mut top] = parts[i];
            if self.kind == 1 && x != 0. {
                top += 0.135 * self.level.min(6) as f32;
            }
            bounds(pt(x, z), pt(w, d), y + bottom, y + top)
        }))
    }

    pub(in crate::invasion::extraction) fn solids(&self) -> impl Iterator<Item = Solid> + '_ {
        let axis = Vec2::from_angle(-self.yaw);
        self.boxes(axis).map(move |(lo, hi)| Solid {
            p: self.p + axis.rotate((lo + hi).xz() * 0.5),
            radius: (hi - lo).xz() * 0.5,
            axis,
            base: lo.y,
            top: hi.y,
        })
    }

    pub(in crate::invasion::extraction) fn ray_hit(&self, a: Vec3, b: Vec3) -> Option<Vec3> {
        if !segment_hits_circle(a.xz(), b.xz(), self.p, self.contact_radius()) {
            return None;
        }
        let axis = Vec2::from_angle(-self.yaw);
        let local = |q: Vec3| {
            let v = q.xz() - self.p;
            xyz(pt(v.dot(axis), v.dot(axis.perp())), q.y)
        };
        let hit = hall::first_box_hit(local(a), local(b), self.boxes(axis))?;
        Some(xyz(self.p + axis.rotate(hit.xz()), hit.y))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn towers(game: &mut Game) -> &mut Vec<Tower> {
        &mut game
            .raid
            .sortie
            .as_mut()
            .unwrap()
            .defense
            .as_mut()
            .unwrap()
            .towers
    }

    #[test]
    fn every_model_has_rotated_contacts_and_openings_at_both_floor_heights() {
        // One solid and one clear sightline per model, in local X/Y.
        let probes = [
            ((4.9, 0.1), (0., 0.35)),
            ((0., 1.42), (0.93, 1.42)),
            ((2.8, 1.5), (0., 2.65)),
            ((1.04, 1.5), (0.5, 1.5)),
            ((0., 0.4), (0., 0.9)),
            ((0., 0.5), (0., 1.35)),
            ((1.14, 1.5), (0., 1.5)),
            ((0., 1.31), (0., 1.7)),
            ((-2.42, 1.5), (0., 1.5)),
            ((1.17, 1.1), (1.5, 1.1)),
            ((0.48, 0.8), (0., 0.8)),
        ];
        assert_eq!(probes.len(), works::NAMES.len());
        for (kind, (closed, open)) in probes.into_iter().enumerate() {
            for (p, yaw) in [(pt(23., -130.), PI * 0.5), (approach::hub(), 0.65)] {
                let mut tower = Tower::new(kind, p, yaw);
                tower.flash = TRAVEL;
                let across = pt(yaw.cos(), -yaw.sin());
                let z = across.perp();
                for ((x, height), blocked) in [(closed, true), (open, false)] {
                    let q = p + across * x;
                    let y = floor(p) + height;
                    let beam = |d| xyz(q + z * d, y);
                    let hit = tower.ray_hit(beam(-8.), beam(8.));
                    assert_eq!(hit.is_some(), blocked, "kind {kind} at {p:?}");
                    if let Some(hit) = hit {
                        assert!(tower.solids().any(|s| s.overlaps(
                            hit.xz(),
                            0.001,
                            y - 0.01,
                            y + 0.01
                        )));
                    }
                }
                for s in tower.solids() {
                    assert!(s.base < s.top);
                    for sx in [-1., 1.] {
                        for sz in [-1., 1.] {
                            let corner = s.p + s.axis.rotate(pt(sx, sz) * s.radius);
                            assert!(corner.distance(p) < tower.contact_radius());
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn steps_support_the_same_footing_and_the_wide_bump_tracks_each_tread() {
        let p = library::CENTER
            + pt(
                library::NORTH_STAIR_X,
                -(library::STAIR_END + library::APRON) * 0.5,
            );
        let (size, top) = art::footing(2, p, 0., floor(p)).unwrap();
        let tower = Tower::new(2, p, 0.);
        let slab = tower.solids().next().unwrap();
        assert_eq!(slab.radius * 2., size.xz());
        assert_eq!(slab.top, top + 0.04);
        let bump = Tower::new(0, p, PI * 0.5);
        assert_eq!(bump.solids().count(), 16);
        for panel in bump.solids() {
            assert_eq!(panel.base, floor(panel.p));
            assert!(panel.top - panel.base < 0.255);
        }
    }

    #[test]
    fn walking_crosses_the_bump_and_both_gate_centres_but_stops_at_posts() {
        let mut g = Game::default();
        g.deploy_defense(0);
        let p = pt(23., -130.);
        let scene = Scene::stage();
        for (kind, offset, pass) in [
            (0, 0., true),
            (8, 0., true),
            (8, 2.42, false),
            (10, 0., true),
            (10, -0.48, false),
            (2, 0., false),
        ] {
            let mut tower = Tower::new(kind, p, 0.);
            tower.level = 5;
            *towers(&mut g) = vec![tower];
            g.p = p + pt(offset, -1.8);
            g.h = floor(g.p);
            g.vy = 0.;
            g.motion.grounded = true;
            g.nearby_solids(&scene);
            let mut high = 0_f32;
            for _ in 0..54 {
                g.velocity = Vec2::Y * 5.;
                g.foot_step_with_input(1. / 60., false, false, Vec2::Y);
                high = high.max(g.h);
            }
            assert_eq!(g.p.y > p.y + 1., pass, "kind {kind}, x = {offset}");
            if kind == 0 {
                assert!((0.2..0.255).contains(&high));
            }
        }
    }

    #[test]
    fn aim_and_fast_projectiles_hit_the_nearest_rotated_wall_from_either_side() {
        let mut g = Game::default();
        g.deploy_defense(0);
        g.step_insertion(0., &campus::world(), true);
        let p = pt(0., -140.);
        towers(&mut g).push(Tower::new(2, p, PI * 0.5));
        let r = &mut g.raid;
        let i = r
            .mini_frogs
            .iter()
            .position(|f| f.pos == pt(0., -136.))
            .unwrap();
        let hp = r.mini_frogs[i].hp;
        let target = r.mini_frogs[i].center();
        let start = target - Vec3::Z * 15.;
        let before = r.cover_hit(start, target).unwrap();
        let after = r.cover_hit(target, start).unwrap();
        assert!((before.z + 145.52).abs() < 0.001);
        assert!((after.z + 137.05).abs() < 0.001);
        let origin = target - Vec3::Z * 7.8;
        let (dot, _) = r.resolve_aim_point(origin, Vec3::Z);
        assert!((dot.z + 142.95).abs() < 0.001);
        r.firearm_projs.push(FirearmProj {
            origin,
            pos: origin,
            vel: Vec3::Z * 1200.,
            kind: FirearmKind::Smg,
            age: 0.,
            life: 1.,
        });
        r.step_firearms(1. / 60., 80);
        assert!(r.firearm_projs.is_empty());
        assert_eq!(r.mini_frogs[i].hp, hp);
    }
}
