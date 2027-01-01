use super::*;

const HEADER: Rect = Rect::new(358., 91., 456., 28.);
const IMAGE: Rect = Rect::new(454., 121., 264., 148.5);
const PREVIOUS: Rect = Rect::new(358., 121., 92., 148.5);
const NEXT: Rect = Rect::new(722., 121., 92., 148.5);
const PAGES: [Rect; 3] = [
    Rect::new(358., 274., 148., 52.),
    Rect::new(512., 274., 148., 52.),
    Rect::new(666., 274., 148., 52.),
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Navigation {
    Previous,
    Next,
    Page(usize),
}

pub(super) fn hit(cursor: Vec2) -> Option<Navigation> {
    if PREVIOUS.contains(cursor) {
        Some(Navigation::Previous)
    } else if NEXT.contains(cursor) || IMAGE.contains(cursor) {
        Some(Navigation::Next)
    } else {
        PAGES
            .iter()
            .position(|r| r.contains(cursor))
            .map(Navigation::Page)
    }
}

pub(super) fn advance(page: usize, action: Navigation) -> usize {
    match action {
        Navigation::Previous => (page + 2) % 3,
        Navigation::Next => (page + 1) % 3,
        Navigation::Page(i) => i,
    }
}

fn fit_photo(bounds: Rect, width: f32, height: f32) -> Rect {
    let scale = (bounds.w / width).min(bounds.h / height);
    let w = width * scale;
    let h = height * scale;
    Rect::new(
        bounds.x + (bounds.w - w) * 0.5,
        bounds.y + (bounds.h - h) * 0.5,
        w,
        h,
    )
}

fn fill(p: &Paper, bounds: Rect, color: u32) {
    p.rect(bounds.x, bounds.y, bounds.w, bounds.h, color);
}

pub(super) fn draw(p: &Paper, f: &Font, j: &Journal, tint: u32, caption: &str) {
    let photo = j.photos[j.page].as_ref();
    fill(p, HEADER, 0x11212e);
    p.label(f, caption, 370., 110., 15., tint);
    p.label(
        f,
        if photo.is_some() { "已拍" } else { "未拍" },
        753.,
        110.,
        15.,
        0xa2b9cb,
    );
    fill(p, IMAGE, 0x0a1925);
    if let Some(tex) = photo {
        let rect = fit_photo(IMAGE, tex.width(), tex.height());
        draw_texture_ex(
            tex,
            p.x + rect.x * p.s,
            p.y + rect.y * p.s,
            WHITE,
            DrawTextureParams {
                dest_size: Some(pt(rect.w, rect.h) * p.s),
                ..Default::default()
            },
        );
    } else {
        // Compact empty-state illustration, neither a photograph nor a claim of capture.
        p.rect(546., 173., 80., 47., 0x305064);
        p.rect(570., 165., 33., 11., 0x527385);
        for (r, color) in [(21., tint), (17., 0x102130), (12., 0x406587)] {
            p.dot(586., 197., r, color);
        }
        p.label(f, "未拍", 569., 249., 16., 0xa2b9cb);
    }
    let cursor = p.cursor();
    for (bounds, previous) in [(PREVIOUS, true), (NEXT, false)] {
        fill(
            p,
            bounds,
            if bounds.contains(cursor) {
                0x305064
            } else {
                0x172b3d
            },
        );
        let x = bounds.x + bounds.w * 0.5;
        let sign = if previous { -1. } else { 1. };
        p.line(
            (x - 11. * sign, 185. - 11.),
            (x + 3. * sign, 185.),
            3.,
            tint,
        );
        p.line(
            (x + 3. * sign, 185.),
            (x - 11. * sign, 185. + 11.),
            3.,
            tint,
        );
        p.label(
            f,
            if previous { "上页" } else { "下页" },
            x - 18.,
            231.,
            17.,
            WHITE_SMOKE,
        );
    }
    for (i, bounds) in PAGES.iter().copied().enumerate() {
        let active = i == j.page;
        fill(
            p,
            bounds,
            if active || bounds.contains(cursor) {
                0x254356
            } else {
                0x172b3d
            },
        );
        if active {
            p.rect(bounds.x, bounds.y, bounds.w, 4., tint);
        }
        p.label(
            f,
            &(i + 1).to_string(),
            bounds.x + 12.,
            bounds.y + 33.,
            20.,
            if active { tint } else { WHITE_SMOKE },
        );
        p.label(
            f,
            if j.photos[i].is_some() {
                "已拍"
            } else {
                "未拍"
            },
            bounds.x + 48.,
            bounds.y + 32.,
            16.,
            0xa2b9cb,
        );
        p.dot(
            bounds.x + 123.,
            bounds.y + 26.,
            5.,
            if j.photos[i].is_some() {
                tint
            } else {
                0x30495d
            },
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn center(r: Rect) -> Vec2 {
        pt(r.x + r.w * 0.5, r.y + r.h * 0.5)
    }

    #[test]
    fn header_and_image_have_separate_bounds() {
        const { assert!(HEADER.y + HEADER.h < IMAGE.y) };
        assert_eq!(hit(center(HEADER)), None);
        assert_eq!(hit(center(IMAGE)), Some(Navigation::Next));
    }
    #[test]
    fn fit_preserves_full_image_aspect_and_centers() {
        for (w, h) in [(480., 270.), (960., 540.), (200., 400.), (640., 200.)] {
            let r = fit_photo(IMAGE, w, h);
            assert!((r.w / r.h - w / h).abs() < 0.00001);
            assert!((center(r) - center(IMAGE)).length() < 0.001);
            assert!(r.w <= IMAGE.w + 0.001 && r.h <= IMAGE.h + 0.001);
        }
    }
    #[test]
    fn arrows_and_full_photo_cycle_both_directions() {
        let prev = hit(center(PREVIOUS)).unwrap();
        let next = hit(center(NEXT)).unwrap();
        assert_eq!(prev, Navigation::Previous);
        assert_eq!(next, Navigation::Next);
        for i in 0..3 {
            assert_eq!(advance(advance(i, prev), next), i);
            assert_eq!(advance(i, hit(center(IMAGE)).unwrap()), (i + 1) % 3);
        }
    }
    #[test]
    fn direct_pages_are_distinct_and_never_start_activity() {
        for (i, r) in PAGES.iter().copied().enumerate() {
            assert_eq!(hit(center(r)), Some(Navigation::Page(i)));
            for old in 0..3 {
                assert_eq!(advance(old, Navigation::Page(i)), i);
            }
            assert!(r.y + r.h < 406.);
        }
        assert_eq!(hit(pt(586., 430.)), None);
    }
    #[test]
    fn navigation_centers_are_reachable_in_landscape_and_portrait() {
        for (w, h) in [
            (568_f32, 320_f32),
            (390., 844.),
            (320., 568.),
            (844., 390.),
            (1280., 720.),
        ] {
            let s = ((w - 28.) / 846.).min((h - 26.) / 534.).clamp(0.1, 1.28);
            let offset = pt(w * 0.5 - 423. * s, h * 0.5 - 267. * s);
            for r in [PREVIOUS, NEXT, IMAGE, PAGES[0], PAGES[1], PAGES[2]] {
                let logical = center(r);
                let physical = offset + logical * s;
                assert!(physical.x > 0. && physical.x < w && physical.y > 0. && physical.y < h);
                assert_eq!(hit((physical - offset) / s), hit(logical));
                assert!(r.w * s >= 31. && r.h * s >= 17.);
            }
        }
    }
}
