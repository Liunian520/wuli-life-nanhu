//! Exact nearest-sample center crop of a bottom-up framebuffer.
const W: usize = 480;
const H: usize = 270;

pub(super) fn center_crop(w: usize, h: usize, src: &[u8]) -> Option<Vec<u8>> {
    if w == 0 || h == 0 || src.len() != w.checked_mul(h)?.checked_mul(4)? {
        return None;
    }
    let scale = (w as f32 / W as f32).min(h as f32 / H as f32);
    // The same original pixel-center expression, computed once per axis.
    // Keep the original float operation order, clamp and framebuffer row flip.
    let columns: [usize; W] = std::array::from_fn(|x| {
        let u = (w as f32 * 0.5 + (x as f32 - 239.5) * scale) as usize;
        u.min(w - 1) * 4
    });
    let rows: [usize; H] = std::array::from_fn(|y| {
        let v = (h as f32 * 0.5 + (y as f32 - 134.5) * scale) as usize;
        (h - 1 - v.min(h - 1)) * w * 4
    });
    let mut pixels = Vec::with_capacity(W * H * 4);
    for row in rows {
        for &col in &columns {
            let at = row + col;
            pixels.extend_from_slice(&src[at..at + 4]);
        }
    }
    Some(pixels)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn previous(w: usize, h: usize, src: &[u8]) -> Vec<u8> {
        let scale = (w as f32 / 480.).min(h as f32 / 270.);
        let mut out = Vec::new();
        for y in 0..270 {
            for x in 0..480 {
                let u = (w as f32 * 0.5 + (x as f32 - 239.5) * scale) as usize;
                let v = (h as f32 * 0.5 + (y as f32 - 134.5) * scale) as usize;
                let at = ((h - 1 - v.min(h - 1)) * w + u.min(w - 1)) * 4;
                out.extend_from_slice(&src[at..at + 4]);
            }
        }
        out
    }

    #[test]
    fn crop_is_byte_exact_across_aspect_ratios_and_scales() {
        for (w, h) in [
            (1, 1),
            (2, 3),
            (3, 2),
            (480, 270),
            (844, 390),
            (390, 844),
            (1280, 720),
            (1324, 612),
            (1920, 1080),
            (1365, 767),
        ] {
            let src: Vec<_> = (0..w * h * 4)
                .map(|i| ((i * 17 + (i / 4) * 31 + (i / 173) * 13) % 251) as u8)
                .collect();
            assert_eq!(
                center_crop(w, h, &src).unwrap(),
                previous(w, h, &src),
                "{w}×{h}"
            );
        }
    }

    #[test]
    fn invalid_readback_never_uploads_a_partial_photo() {
        assert!(center_crop(0, 1, &[]).is_none());
        assert!(center_crop(1, 1, &[0; 3]).is_none());
        assert!(center_crop(usize::MAX, 2, &[]).is_none());
    }
}
