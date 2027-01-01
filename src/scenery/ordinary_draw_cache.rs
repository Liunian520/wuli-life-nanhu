use super::*;

/// Lazily baked only for ordinary scenic rendering. These values depend on
/// immutable decoration parameters, never on camera, time or scene state.
pub(super) struct OrdinaryDraw {
    pub egrets: Vec<EgretDraw>,
    pub butterflies: Vec<ButterflyDraw>,
    pub doves: Vec<DoveDraw>,
    pub koi: Vec<KoiDraw>,
    pub halos: Vec<HaloDraw>,
}
pub(super) struct EgretDraw {
    pub cull: f32,
    pub length: f32,
    pub height: f32,
    pub cross_height: f32,
}
pub(super) struct ButterflyDraw {
    pub cull: f32,
    pub length: f32,
    pub phase: f32,
    pub color: Color,
}
pub(super) struct DoveDraw {
    pub cull: f32,
    pub length: f32,
    pub phase: f32,
}
pub(super) struct KoiDraw {
    pub cull: f32,
    pub width: f32,
    pub length: f32,
    pub color: Color,
}
pub(super) struct HaloDraw {
    pub extent: Vec2,
    pub colors: [Color; 4],
}
impl OrdinaryDraw {
    pub(super) fn select<'a>(
        slot: &'a std::cell::OnceCell<Self>,
        data: &SceneryData,
        mode: crate::PlayMode,
        thermal: f32,
    ) -> Option<&'a Self> {
        (matches!(mode, crate::PlayMode::Sightseeing | crate::PlayMode::Daily) && thermal == 0.)
            .then(|| slot.get_or_init(|| Self::new(data)))
    }

    pub(super) fn new(data: &SceneryData) -> Self {
        Self {
            egrets: data
                .egrets
                .iter()
                .map(|e| EgretDraw {
                    cull: e.size * 1.5,
                    length: e.size * 0.95,
                    height: e.size * 0.62,
                    cross_height: e.size * 0.56,
                })
                .collect(),
            butterflies: data
                .butterflies
                .iter()
                .map(|b| ButterflyDraw {
                    cull: b.span * 2.0 + 0.3,
                    length: b.span * 0.95,
                    phase: b.phase * 3.0,
                    color: Color::from_hex(b.tint),
                })
                .collect(),
            doves: data
                .doves
                .iter()
                .map(|d| DoveDraw {
                    cull: d.span * 1.6,
                    length: d.span * 0.78,
                    phase: d.phase * 2.1,
                })
                .collect(),
            koi: data
                .koi
                .iter()
                .map(|k| KoiDraw {
                    cull: k.len + 0.5,
                    width: k.len * 0.36,
                    length: k.len * 0.5,
                    color: rgba_hex(k.tint, 0.86),
                })
                .collect(),
            halos: data
                .halos
                .iter()
                .map(|h| HaloDraw {
                    extent: Vec2::splat(h.size),
                    colors: [1.15, 0.45, 0.80, 0.28]
                        .map(|scale| rgba_hex(h.color, h.alpha * scale)),
                })
                .collect(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ordinary_cache_is_lazy_and_never_selected_outside_normal_visual_mode() {
        let data = SceneryData::bake();
        let slot = std::cell::OnceCell::new();
        assert!(OrdinaryDraw::select(&slot, &data, crate::PlayMode::Invasion, 0.).is_none());
        assert!(OrdinaryDraw::select(&slot, &data, crate::PlayMode::Daily, 1.).is_none());
        assert!(slot.get().is_none());
        let a = OrdinaryDraw::select(&slot, &data, crate::PlayMode::Sightseeing, 0.).unwrap();
        let b = OrdinaryDraw::select(&slot, &data, crate::PlayMode::Daily, 0.).unwrap();
        assert!(std::ptr::eq(a, b));
        assert!(OrdinaryDraw::select(&slot, &data, crate::PlayMode::Invasion, 0.).is_none());
    }

    type Bits = ([u32; 3], [u32; 2], [u32; 4], [u8; 4]);
    fn mesh(draw: impl FnOnce(&mut SceneryBatch<'_>)) -> (Vec<Bits>, Vec<u16>) {
        let mut scratch = SceneryScratch {
            vertices: Vec::new(),
            indices: Vec::new(),
        };
        let mut b = SceneryBatch::new(None, &mut scratch);
        draw(&mut b);
        assert_eq!(
            b.stats.flushes, 0,
            "test must inspect all preflush vertices"
        );
        (
            b.vertices
                .iter()
                .map(|v| {
                    (
                        v.position.to_array().map(f32::to_bits),
                        v.uv.to_array().map(f32::to_bits),
                        v.normal.to_array().map(f32::to_bits),
                        v.color,
                    )
                })
                .collect(),
            b.indices.clone(),
        )
    }
    const PLANES: [Vec4; 6] = [Vec4::W; 6];
    const CULL: f32 = 1000. * 1000.;
    fn birds(data: &SceneryData) {
        let cache = OrdinaryDraw::new(data);
        for time in [0., 0.125, 4.2, 19.7, 300.] {
            for (calm, raining) in [(false, false), (true, false), (false, true)] {
                let draw = |c, b: &mut SceneryBatch<'_>| {
                    emit_cutout_wildlife(
                        data,
                        c,
                        Vec3::ZERO,
                        &PLANES,
                        Vec3::X,
                        Vec3::Y,
                        time,
                        calm,
                        raining,
                        CULL,
                        b,
                    )
                };
                let old = mesh(|b| draw(None, b));
                let new = mesh(|b| draw(Some(&cache), b));
                assert!(
                    old == new,
                    "ordinary cached mesh differs from prior formula"
                );
                if !raining {
                    assert!(!new.0.is_empty());
                }
            }
        }
    }
    #[test]
    fn egret_cached_dimensions_are_bit_identical_in_rendered_mesh() {
        let mut data = SceneryData::bake();
        data.butterflies.clear();
        data.doves.clear();
        assert!(!data.egrets.is_empty());
        birds(&data);
    }
    #[test]
    fn butterfly_cached_tint_phase_and_dimensions_are_bit_identical() {
        let mut data = SceneryData::bake();
        data.egrets.clear();
        data.doves.clear();
        assert!(!data.butterflies.is_empty());
        birds(&data);
    }
    #[test]
    fn dove_cached_phase_and_dimensions_are_bit_identical() {
        let mut data = SceneryData::bake();
        data.egrets.clear();
        data.butterflies.clear();
        assert!(!data.doves.is_empty());
        birds(&data);
    }
    #[test]
    fn koi_cached_color_width_and_dimensions_leave_dynamic_wag_exact() {
        let data = SceneryData::bake();
        let cache = OrdinaryDraw::new(&data);
        for time in [0., 0.31, 4.2, 31.1, 300.] {
            for calm in [false, true] {
                let draw = |c, b: &mut SceneryBatch<'_>| {
                    emit_koi(&data, c, Vec3::ZERO, &PLANES, time, calm, CULL, b)
                };
                let old = mesh(|b| draw(None, b));
                let new = mesh(|b| draw(Some(&cache), b));
                assert!(!new.0.is_empty());
                assert!(
                    old == new,
                    "ordinary cached mesh differs from prior formula"
                );
            }
        }
    }
    #[test]
    fn halo_cached_moods_and_extents_match_all_ordinary_decoration_vertices() {
        let mut data = SceneryData::bake();
        let halos = std::mem::take(&mut data.halos);
        assert!(!halos.is_empty());
        for group in halos.chunks(256) {
            data.halos = group.to_vec();
            let cache = OrdinaryDraw::new(&data);
            for mood in [0u8, 1, 2, 3, 255] {
                let draw = |c, b: &mut SceneryBatch<'_>| {
                    emit_halos(
                        &data,
                        c,
                        Vec3::ZERO,
                        &PLANES,
                        Vec3::X,
                        Vec3::Y,
                        mood,
                        CULL,
                        b,
                    )
                };
                let old = mesh(|b| draw(None, b));
                let new = mesh(|b| draw(Some(&cache), b));
                assert!(!new.0.is_empty());
                assert!(
                    old == new,
                    "ordinary cached mesh differs from prior formula"
                );
            }
        }
    }
}
