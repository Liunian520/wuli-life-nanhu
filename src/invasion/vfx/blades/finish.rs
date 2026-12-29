//! Blade-local enamel. Split each bevel along its own pattern boundaries
//! instead of drawing decals above it. The two sides share the same seams,
//! including during a flip, and no pixels span the slots of an openwork blade.
use super::*;

#[derive(Clone, Copy)]
pub(super) struct Finish {
    pub(super) colors: [u32; 4],
    id: u8,
    openwork: bool,
}

fn blend(a: Color, b: Color, t: f32) -> Color {
    let t = t.clamp(0., 1.);
    Color::new(
        a.r + (b.r - a.r) * t,
        a.g + (b.g - a.g) * t,
        a.b + (b.b - a.b) * t,
        1.,
    )
}

// Four continuous strips with independent colours on either side of a seam.
// Moving the three internal boundaries along the length creates the inlay.
#[derive(Clone, Copy)]
struct Bands {
    at: [f32; 5],
    ink: [[Color; 2]; 4],
}
impl Finish {
    pub(super) fn new(knife: u8, id: u8) -> Option<Self> {
        if id == 0 {
            return None;
        }
        Some(Self {
            id,
            colors: crate::wardrobe::SKINS.get(id as usize)?.colors,
            openwork: knife == 20,
        })
    }

    fn bands(self, t: f32, spine: bool, cycle: f32) -> Bands {
        let [base, second, light, deep] = self.colors.map(c);
        let dark = blend(base, deep, if spine { 0.47 } else { 0.17 });
        match self.id {
            1..=3 => {
                // Winding anodised ribbon with a fine reflected highlight.
                let center = 0.49 + 0.27 * (t * 9.5 + if spine { 1.7 } else { 0. }).sin();
                let tone = blend(base, second, t * 1.45 - 0.17);
                let shade = blend(tone, deep, if spine { 0.40 } else { 0.11 });
                let rim = blend(light, tone, if spine { 0.63 } else { 0.32 });
                Bands {
                    at: [0., center - 0.13, center, center + 0.16, 1.],
                    ink: [[shade, tone], [tone, rim], [rim, tone], [tone, shade]],
                }
            }
            4..=6 => {
                // Mirrored racing chevrons. Each cell ends on an unpainted
                // panel, preventing a stripe from folding over at the repeat.
                let x = (t * 3. - cycle) * 1.84;
                let panel = if spine { blend(base, deep, 0.26) } else { base };
                Bands {
                    at: [
                        0.,
                        (x - 0.68).clamp(0., 1.),
                        (x - 0.48).clamp(0., 1.),
                        (x - 0.075).clamp(0., 1.),
                        1.,
                    ],
                    ink: [[panel; 2], [second; 2], [deep; 2], [panel; 2]],
                }
            }
            7..=9 => {
                // Broken lozenges, bright at the polished apex. Each half
                // meets at the raised central ridge, like a cloisonné cell.
                let v = (1. - ((t * 4.).fract() * 2. - 1.).abs()).clamp(0., 1.);
                let trim = blend(second, light, 0.44 + v * 0.47);
                let field = blend(dark, base, 0.23 + v * 0.53);
                let jewel = blend(base, second, 0.60 * v);
                let edge = 0.81 - 0.59 * v;
                Bands {
                    at: [0., 0.076, edge, edge + 0.115, 1.],
                    ink: [[trim; 2], [dark, field], [light, trim], [jewel, deep]],
                }
            }
            _ => {
                // A line of stars threaded through a pair of curved tracks.
                // Fine points widen to a four-point glint every third orbit.
                let phase = if spine { 0.5 } else { 0. };
                let center = 0.5 + 0.136 * (t * 13.4 + phase * 4.).sin();
                let gap = ((t * 3. + phase).fract() - 0.5).abs() * 2.;
                let glow = (1. - gap * 2.).max(0.);
                let radius = 0.034 + 0.31 * glow.powi(4);
                let trail = blend(second, light, glow.sqrt());
                let field = blend(
                    deep,
                    base,
                    (0.37 + 0.58 * t) * if spine { 0.74 } else { 1. },
                );
                let aura = blend(base, second, 0.21 + 0.61 * glow);
                Bands {
                    at: [0., center - radius, center, center + radius, 1.],
                    ink: [[field, aura], [trail, light], [light, trail], [aura, field]],
                }
            }
        }
    }
}

type Station = (f32, f32, f32);
fn section((height, l, r): Station, side: f32) -> [Vec3; 5] {
    let a = vec3(l, height, 0.);
    let b = vec3(r, height, 0.);
    let z = Vec3::Z * side * ((r - l) * 0.19).min(0.0075);
    [
        a,
        a.lerp(b, 0.12) + z * 0.46,
        a.lerp(b, 0.59) + z,
        a.lerp(b, 0.94) + z * 0.51,
        b,
    ]
}

impl Tool<'_> {
    // Vertex colour interpolation stays on the existing metal shader. A seam
    // can collapse to a point at either end, in which case emit one triangle.
    fn enamel(&mut self, p: [Vec3; 4], ink: [Color; 4], normal: Vec3) {
        let a = p[0] != p[1];
        let b = p[2] != p[3];
        if !a && !b {
            return;
        }
        self.batch.reserve(4, 6);
        let start = self.batch.vertices.len() as u16;
        for (pos, tint) in p.into_iter().zip(ink) {
            let mut v = Vertex::new2(pos, Vec2::splat(-2.), tint);
            v.normal = normal.extend(0.);
            self.batch.vertices.push(v);
        }
        if a {
            self.batch.indices.extend([start, start + 1, start + 2]);
        }
        if b {
            self.batch.indices.extend([start, start + 2, start + 3]);
        }
    }

    pub(super) fn paint_facets(&mut self, profile: &[Station], finish: Finish) {
        let (start, end) = if finish.openwork {
            // Keep the phase aligned across both rails of all three slots.
            (0.078, 0.319)
        } else {
            (profile[0].0, profile[profile.len() - 1].0)
        };
        let span = (end - start).max(0.0001);
        let [base, second, light, deep] = finish.colors.map(c);
        let edge = blend(light, WHITE, 0.48);
        let bevel = blend(second, deep, 0.45);
        let divs = if span < 0.06 {
            1
        } else {
            match finish.id {
                1..=3 => 16,
                4..=6 => 24,
                7..=9 => 16,
                _ => 30,
            }
        };
        for pair in profile.windows(2) {
            let lo = ((pair[0].0 - start) / span).clamp(0., 1.);
            let hi = ((pair[1].0 - start) / span).clamp(0., 1.);
            if hi <= lo {
                continue;
            }
            let mut t = lo;
            for step in 1..=divs {
                let e = (step as f32 / divs as f32).min(hi);
                if e - t < 0.00001 {
                    continue;
                }
                let cycle = ((t + e) * 1.5).floor();
                let band = |spine| (finish.bands(t, spine, cycle), finish.bands(e, spine, cycle));
                let left = band(false);
                let right = band(true);
                for side in [1., -1.] {
                    let a = section(pair[0], side);
                    let b = section(pair[1], side);
                    let row = |f: f32| -> [Vec3; 5] {
                        std::array::from_fn(|i| self.at(a[i].lerp(b[i], (f - lo) / (hi - lo))))
                    };
                    let p = row(t);
                    let q = row(e);
                    for i in 0..4 {
                        let n = (p[i + 1] - p[i])
                            .cross(q[i] - p[i])
                            .try_normalize()
                            .unwrap_or(self.q * Vec3::Z)
                            * side;
                        let mut emit = |mut pts: [Vec3; 4], mut cols: [Color; 4]| {
                            if side < 0. {
                                pts.reverse();
                                cols.reverse();
                            }
                            self.enamel(pts, cols, n);
                        };
                        if i == 0 || i == 3 || span < 0.06 {
                            let (l, r) = match i {
                                0 => (edge, light),
                                1 => (base, second),
                                2 => (second, deep),
                                _ => (bevel, edge),
                            };
                            emit([p[i], p[i + 1], q[i + 1], q[i]], [l, r, r, l]);
                            continue;
                        }
                        let (low, high) = if i == 1 { left } else { right };
                        for j in 0..4 {
                            let strip = |row: [Vec3; 5], s: Bands| {
                                let (a, b) = if i == 1 {
                                    (row[1], row[2])
                                } else {
                                    (row[3], row[2])
                                };
                                [a.lerp(b, s.at[j]), a.lerp(b, s.at[j + 1])]
                            };
                            let [a, b] = strip(p, low);
                            let [c, d] = strip(q, high);
                            let [ca, cb] = low.ink[j];
                            let [cc, cd] = high.ink[j];
                            if i == 1 {
                                emit([a, b, d, c], [ca, cb, cd, cc]);
                            } else {
                                emit([b, a, c, d], [cb, ca, cc, cd]);
                            }
                        }
                    }
                }
                t = e;
                if t >= hi {
                    break;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn verify(batch: VfxBatch) -> u64 {
        let meshes = batch.finish_collected();
        assert!(!meshes.is_empty());
        let mut palette = 17u64;
        for mesh in meshes {
            assert!(!mesh.indices.is_empty() && mesh.indices.len().is_multiple_of(3));
            assert!(
                mesh.indices
                    .iter()
                    .all(|&idx| usize::from(idx) < mesh.vertices.len())
            );
            for v in mesh.vertices {
                assert!(v.position.is_finite() && v.normal.is_finite() && v.uv.is_finite());
                assert!(v.normal.truncate().length_squared() > 0.8);
                palette = palette
                    .wrapping_mul(31)
                    .wrapping_add(u64::from(u32::from_le_bytes(v.color)));
            }
        }
        palette
    }

    #[test]
    fn every_blade_has_distinct_finite_store_finishes_and_factory_fallback() {
        for blade in 0..crate::armory::KNIVES.len() as u8 {
            let mut palettes = Vec::new();
            for skin in 0..crate::wardrobe::SKINS.len() as u8 {
                let mut batch = VfxBatch::new_collector(None);
                display_skin(&mut batch, blade, skin);
                let key = verify(batch);
                assert!(!palettes.contains(&key), "blade {blade}, finish {skin}");
                palettes.push(key);
            }
            let mut raw = VfxBatch::new_collector(None);
            display(&mut raw, blade);
            assert_eq!(palettes[0], verify(raw));
            let mut fallback = VfxBatch::new_collector(None);
            display_skin(&mut fallback, blade, u8::MAX);
            assert_eq!(palettes[0], verify(fallback));
        }
    }

    #[test]
    fn enamel_follows_the_butterfly_without_recolouring_its_neighbours() {
        for id in [1, 4, 7, 10] {
            let mut batch = VfxBatch::new_collector(None);
            batch.quad_uv([Vec3::ZERO; 4], [Vec2::ZERO; 4], WHITE, Vec3::Y.extend(0.));
            let mut blade = Tool {
                batch: &mut batch,
                p: vec3(9., 1.6, -125.),
                q: Quat::from_rotation_x(0.43),
                scale: 0.95,
                finish: Finish::new(1, id),
            };
            blade.butterfly(1.14, 2.3, 0.69, 0.74);
            let meshes = batch.finish_collected();
            assert!(meshes[0].vertices[..4].iter().all(|v| v.color == [255; 4]));
            assert!(
                meshes
                    .iter()
                    .flat_map(|m| &m.vertices)
                    .all(|v| v.position.is_finite() && v.normal.is_finite())
            );
        }
    }
}
