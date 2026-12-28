//! Campus visitor. Only the simplified, painted mesh is read at runtime.
//! Credit and the original model's license are in web/CREDITS.txt.
use super::*;
use std::sync::OnceLock;

const NAME: &str = "灭建国";
const QUESTION: &str = "蚁人去哪了？";
const HEIGHT: f32 = 2.28;
const COLOURS: [u32; 4] = [0x244ca0, 0xaf89ce, 0xf9f7ff, 0x50382e];

struct MeshLevel {
    vertices: Vec<(Vec3, Vec3, [u8; 4])>,
    quads: Vec<([u16; 4], u8)>,
}

fn levels() -> &'static [MeshLevel; 3] {
    static LEVELS: OnceLock<[MeshLevel; 3]> = OnceLock::new();
    LEVELS.get_or_init(|| {
        // Only skin faces use the baked tint, so the detail never bleeds
        // onto a shared collar edge.
        let mut data = include_bytes!("../assets/visitors/guest.mesh")
            .strip_prefix(b"MJG2")
            .expect("guest mesh header");
        let word = |b: &[u8]| u16::from_le_bytes([b[0], b[1]]);
        // Each pair of adjacent, similarly painted triangles shares a diagonal.
        // An unpaired triangle repeats its last index, preserving quad batching.
        let meshes = std::array::from_fn(|_| {
            let nv = word(data) as usize;
            let nq = word(&data[2..]) as usize;
            data = &data[4..];
            let vertices = data[..nv * 12]
                .as_chunks::<12>()
                .0
                .iter()
                .map(|b| {
                    let p = |i| word(&b[i..]) as i16 as f32 * 0.0001;
                    let n = |i: usize| b[i] as i8 as f32 / 127.;
                    (
                        vec3(p(0), p(2), p(4)),
                        vec3(n(6), n(7), n(8)),
                        [b[9], b[10], b[11], 255],
                    )
                })
                .collect();
            data = &data[nv * 12..];
            let quads = data[..nq * 9]
                .as_chunks::<9>()
                .0
                .iter()
                .map(|b| (std::array::from_fn(|i| word(&b[i * 2..])), b[8]))
                .collect();
            data = &data[nq * 9..];
            MeshLevel { vertices, quads }
        });
        assert!(data.is_empty());
        meshes
    })
}

pub(super) struct Guest {
    feet: Vec3,
    yaw: f32,
    talking: bool,
}

impl Guest {
    fn spawn(scene: &Scene, props: &street::Props, seed: u32) -> Option<Self> {
        // Pick a landmark first. Keep a clear approach from its walkable
        // destination, rather than guessing a random point inside a building.
        let mut rng = light::Seed(seed);
        let first = seed as usize % STOPS.len();
        let mut fixtures = Vec::new();
        for i in 0..STOPS.len() {
            let anchor = stop((first + i) % STOPS.len());
            let initial = TAU * rng.unit();
            for j in 0..24 {
                let yaw = initial + j as f32 * 2.4;
                let p = anchor - dir(yaw) * (5. + 13. * rng.unit());
                let base = traversal::surface_height(p, 99.);
                if !clear(&scene.walls, p, 1.4)
                    || !clear_segment(&scene.walls, anchor, p, 0.4)
                    || lake::depth(p) > 0.
                    || campus::on_road(scene, p)
                    || (traversal::surface_height(anchor, 99.) - base).abs() > 0.19
                    || scene
                        .contact_candidates(p)
                        .any(|s| s.overlaps(p, 1.25, base, base + HEIGHT))
                {
                    continue;
                }
                fixtures.clear();
                props.contacts_near(p, &mut fixtures);
                if fixtures
                    .iter()
                    .any(|s| s.overlaps(p, 1.25, base, base + HEIGHT))
                {
                    continue;
                }
                return Some(Self {
                    feet: xyz(p, base + street::ground(p)),
                    yaw,
                    talking: false,
                });
            }
        }
        None
    }

    pub(super) fn contact(&self, p: Vec2, h: f32) -> Option<traversal::Solid> {
        let at = self.feet.xz();
        if p.distance_squared(at) > 16. * 16. {
            return None;
        }
        let body =
            traversal::Solid::new(at, 0., Vec2::splat(0.76), self.feet.y, self.feet.y + HEIGHT);
        // A player dismounting at this point must still be able to step out.
        (!body.overlaps(p, 0.29, h, h + 1.74)).then_some(body)
    }

    fn visible_from(&self, scene: &Scene, from: Vec2) -> bool {
        let p = self.feet.xz();
        clear_segment(&scene.walls, from, p, 0.02)
            && !scene
                .contact_candidates(p)
                .any(|b| b.between(from, p, self.feet.y))
    }

    fn step(&mut self, scene: &Scene, player: Vec3, on_foot: bool, dt: f32) {
        let delta = player - self.feet;
        let d2 = delta.xz().length_squared();
        if d2 > 100. || delta.y.abs() > 1.35 || !self.visible_from(scene, player.xz()) {
            self.talking = false;
            return;
        }
        if d2 > 0.01 {
            let angle = delta.x.atan2(-delta.z) - self.yaw;
            self.yaw += angle.sin().atan2(angle.cos()) * (1. - (-7. * dt).exp());
        }
        // A wider exit radius avoids flickering when a player stops on the edge.
        let range = if self.talking { 5.0 } else { 3.8 };
        self.talking = on_foot && d2 <= range * range;
    }

    pub(super) fn draw(&self, s: &mut Scene, cam: &Camera3D, time: f32) {
        let distance = self.feet.distance_squared(cam.position);
        if distance > 64. * 64. || !s.needs_walker(self.feet) {
            return;
        }
        let level = if distance < 9. * 9. {
            0
        } else if distance < 24. * 24. {
            1
        } else {
            2
        };
        let mesh = &levels()[level];
        let old = (s.origin, s.yaw);
        s.origin = self.feet;
        s.yaw = self.yaw;
        let breath = (time * 1.75).sin() * 0.006;
        let colors: [[u8; 4]; 4] = COLOURS.map(|colour| c(colour).into());
        for &(indices, paint) in &mesh.quads {
            let corners = indices.map(|i| mesh.vertices[i as usize]);
            let positions = corners.map(|(mut point, ..)| {
                point.y += (point.y - 1.).max(0.) * breath;
                point
            });
            let tints = if paint == 1 {
                corners.map(|(_, _, skin)| skin)
            } else {
                [colors[paint as usize]; 4]
            };
            s.emit_colored_quad(positions, tints, 10., corners.map(|(_, normal, _)| normal));
        }
        (s.origin, s.yaw) = old;
    }

    pub(super) fn caption(&self, font: &Font, cam: &Camera3D, game: &Game, scene: &Scene) {
        if game.bird
            || game.wildlife.watching
            || game.p.distance_squared(self.feet.xz()) > 14. * 14.
        {
            return;
        }
        let clip = cam.matrix() * (self.feet + Vec3::Y * (HEIGHT + 0.14)).extend(1.);
        if clip.w <= 0. || clip.x.abs() > clip.w || !self.visible_from(scene, cam.position.xz()) {
            return;
        }
        let (w, h) = (screen_width(), screen_height());
        let x = (0.5 + 0.5 * clip.x / clip.w) * w;
        let y = (0.5 - 0.5 * clip.y / clip.w) * h;
        let (width, height) = if self.talking {
            (text_width(font, QUESTION, 20) + 36., 70.)
        } else {
            (text_width(font, NAME, 16) + 24., 29.)
        };
        if w < width + 12. || h < height + 14. || y > h || (!self.talking && y < height) {
            return;
        }
        let mut center = x.clamp(width * 0.5 + 6., w - width * 0.5 - 6.);
        let mut bottom = y.clamp(height + 6., h - 8.);
        if game.ttl > 0. {
            // Keep the caption clear of temporary HUD notices (e.g. F1).
            let ui = overlay::Layout::screen();
            let half = (text_width(font, &game.toast, 18) + 42.).clamp(138., 530.) * ui.k * 0.5;
            let spacing = half + width * 0.5 + 10.;
            if (center - w * 0.5).abs() < spacing
                && bottom > ui.k * 121. - 8.
                && bottom - height < ui.k * 163. + 8.
            {
                if spacing + width * 0.5 + 6. < w * 0.5 {
                    center = w * 0.5 + if center < w * 0.5 { -spacing } else { spacing };
                } else {
                    bottom = (ui.k * 163. + height + 8.).min(h - 8.);
                }
            }
        }
        let box_at = Rect::new(center - width * 0.5, bottom - height, width, height);
        let ink = Color::new(0.09, 0.067, 0.18, 0.94);
        overlay::rounded(box_at, 11., ink);
        let tip = x.clamp(box_at.x + 16., box_at.x + width - 16.);
        draw_triangle(
            vec2(tip - 6., bottom - 1.),
            vec2(tip + 6., bottom - 1.),
            vec2(tip + (x - tip).clamp(-9., 9.), bottom + 6.),
            ink,
        );
        label(font, NAME, center, box_at.y + 21., 16, c(0xe0bcff), true);
        if self.talking {
            label(font, QUESTION, center, bottom - 14., 20, WHITE, true);
        }
    }
}

impl Game {
    pub(super) fn update_guest(&mut self, scene: &Scene, dt: f32) {
        if self.guest.is_none() {
            let seed = (macroquad::miniquad::date::now() * 1_000_000.) as u64;
            self.guest = Guest::spawn(scene, &self.props, seed as u32);
        }
        if let Some(visitor) = &mut self.guest {
            let walking = !self.bird
                && !self.bike
                && !self.driving
                && !self.wildlife.watching
                && self.vehicle_action.is_none();
            visitor.step(
                scene,
                xyz(self.p, self.h + street::ground(self.p)),
                walking,
                dt,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn painted_levels_share_the_floor_and_fit_the_actor_stream() {
        let mut last = usize::MAX;
        for mesh in levels() {
            assert!(mesh.quads.len() < last && mesh.quads.len() > 300);
            last = mesh.quads.len();
            let mut used = [false; 4];
            for &(q, k) in &mesh.quads {
                used[k as usize] = true;
                for id in q {
                    let (p, n, _) = mesh.vertices[id as usize];
                    assert!(p.is_finite() && n.is_finite() && p.y >= 0. && p.y <= HEIGHT + 0.001);
                }
            }
            assert!(used.into_iter().all(|v| v));
            assert!(mesh.vertices.iter().any(|(p, ..)| p.y < 0.001));
        }
    }

    #[test]
    fn preserve_facial_relief_and_shading_without_inflating_the_far_mesh() {
        let [near, middle, far] = levels();
        let portrait = |level: &MeshLevel| {
            let mut count = 0;
            let mut shades = [false; 256];
            for &(p, _, tint) in &level.vertices {
                if p.y > 1.87 && p.x.abs() < 0.152 && p.z < -0.106 {
                    count += 1;
                    shades[tint[0] as usize] = true;
                }
            }
            (count, shades.into_iter().filter(|&v| v).count())
        };
        let (detail, shades) = portrait(near);
        assert!(detail > 3000 && shades > 100);
        assert!(portrait(middle).0 > 380);
        assert!(near.quads.len() < 14000 && far.quads.len() < 600);
    }

    #[test]
    fn one_visitor_per_round_on_reachable_ground() {
        let scene = world();
        let mut g = Game::default();
        let mut places = std::collections::HashSet::new();
        for seed in 0..64 {
            let v = Guest::spawn(&scene, &g.props, seed * 32771).unwrap();
            let p = v.feet.xz();
            assert!(
                clear(&scene.walls, p, 1.4) && lake::depth(p) == 0. && !campus::on_road(&scene, p)
            );
            assert!((0..STOPS.len()).any(
                |i| stop(i).distance(p) < 18.1 && clear_segment(&scene.walls, stop(i), p, 0.4)
            ));
            assert!(v.visible_from(&scene, p + dir(v.yaw) * 2.5));
            places.insert((p.x as i32, p.y as i32));
            g.guest = Some(v);
            g.p = p + dir(g.guest.as_ref().unwrap().yaw) * 2.5;
            g.h = traversal::surface_height(p, 99.);
            for _ in 0..5 {
                g.update_guest(&scene, 1. / 60.);
            }
            let one = g.guest.as_ref().unwrap();
            assert_eq!(one.feet.xz(), p);
            assert!(one.talking);
            assert!(one.contact(g.p, g.h).is_some());
            assert!(one.contact(one.feet.xz(), g.h).is_none());
        }
        assert!(places.len() > 30);
        g.reset_round(false);
        assert!(g.guest.is_none());
    }

    #[test]
    fn approach_reentry_and_occlusion() {
        let mut s = Scene::stage();
        let mut v = Guest {
            feet: Vec3::ZERO,
            yaw: 0.,
            talking: false,
        };
        for (z, y, walk, expected) in [
            (4., 0., true, false),
            (3., 0., true, true),
            (4., 0., true, true),
            (5.1, 0., true, false),
            (2., 0., false, false),
            (2., 3., true, false),
            (2., 0., true, true),
        ] {
            v.step(&s, vec3(0., y, z), walk, 0.05);
            assert_eq!(v.talking, expected);
        }
        s.wall(0., 1., 4., 0.25);
        v.step(&s, Vec3::Z * 2., true, 0.05);
        assert!(!v.talking);
        assert_eq!(QUESTION, "蚁人去哪了？");
    }
}
