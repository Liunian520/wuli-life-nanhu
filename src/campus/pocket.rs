//! Paths and circular planting outlines between the diagonal road and the
//! stepped western edge of the courts. No inferred inscriptions or statues.
use super::*;

const RINGS: [(f32, f32); 7] = [
    (-349.5, -178.),
    (-349.5, -169.5),
    (-349.5, -160.8),
    (-358.6, -160.8),
    (-366.8, -150.7),
    (-366.8, -142.3),
    (-366.8, -133.9),
];
const LINKS: &[&[(f32, f32)]] = &[
    &[
        (-380., -204.),
        (-368., -193.),
        (-358., -175.),
        (-362., -165.),
        (-372., -155.),
        (-378., -139.),
        (-381., -121.),
        (-381., -115.),
    ],
    &[(-381., -175.), (-373., -168.), (-362., -165.)],
    &[
        (-358., -175.),
        (-353., -179.),
        (-348., -183.),
        (-345., -184.),
    ],
    &[
        (-358., -175.),
        (-354., -165.),
        (-352., -155.),
        (-345., -155.),
    ],
    &[(-386., -154.), (-372., -155.), (-361., -155.)],
    &[(-388., -129.), (-378., -139.), (-370., -143.)],
    &[(-345., -184.), (-345., -170.), (-342., -170.)],
    &[
        (-362., -152.),
        (-362., -135.),
        (-362., -121.),
        (-324., -119.),
        (-324., -122.),
    ],
    &[(-288., -170.), (-269., -170.), (-256., -170.)],
    &[(-281., -128.), (-265., -135.), (-255., -145.)],
    &[(-278., -199.), (-264., -186.)],
];

fn spans(mut draw: impl FnMut(Vec2, Vec2)) {
    for row in LINKS {
        for pair in row.windows(2) {
            draw(pair[0].into(), pair[1].into());
        }
    }
}

fn planter(s: &mut Scene, p: Vec2, j: usize) {
    let r = 2.45;
    let stone = 0xd9d5bd;
    s.oval(p.x, 0.14, p.y, r, r, 0x70824a);
    // A continuous circular kerb with radial joints, not a square tree box.
    for i in 0..20 {
        let ray = |i| Vec2::from_angle(i as f32 * TAU / 20.);
        let a = ray(i);
        let b = ray(i + 1);
        let rim = |d: Vec2, l, y| xyz(p + d * l, y);
        let col = if i % 3 == 0 { 0xece2c9 } else { stone };
        for face in [
            [
                rim(a, r, 0.),
                rim(b, r, 0.),
                rim(b, r, 0.35),
                rim(a, r, 0.35),
            ],
            [
                rim(a, r, 0.35),
                rim(b, r, 0.35),
                rim(b, r - 0.45, 0.35),
                rim(a, r - 0.45, 0.35),
            ],
            [
                rim(a, r - 0.45, 0.35),
                rim(b, r - 0.45, 0.35),
                rim(b, r - 0.45, 0.14),
                rim(a, r - 0.45, 0.14),
            ],
        ] {
            s.quad(face, c(col), geometry::surface(STONE));
        }
    }
    for k in -2..=2 {
        let z = k as f32 * 0.96;
        let w = 2. * (r * r - z * z).sqrt();
        s.wall(p.x, p.y + z, w, 0.97);
        s.collider(vec3(p.x, 0.17, p.y + z), vec3(w, 0.34, 0.97));
    }
    s.scaled_tree(p.x, p.y, (j as i32 + 3) % 8, 0.81);
    for k in 0..8 {
        let q = p + dir(k as f32 * TAU / 8.) * 1.28;
        s.ball(
            xyz(q, 0.4),
            vec3(0.61, 0.34, 0.63),
            [0x5d763c, 0x758c42, 0x496938][(k + j) % 3],
        );
    }
}

pub(super) fn build(s: &mut Scene) {
    spans(|a, b| {
        let d = (b - a).normalize();
        let offset = d.perp();
        for (width, y, color) in [(1.09, 0.031, 0xc8b99a), (0.93, 0.036, 0xe5d6b6)] {
            let u = offset * width;
            s.quad(
                [a - u, b - u, b + u, a + u].map(|p| xyz(p, y)),
                c(color),
                geometry::surface(STONE),
            );
            for i in 0..6 {
                let edge = |j| b + dir(j as f32 * TAU / 12.) * width;
                let j = 2 * i;
                s.quad(
                    [b, edge(j), edge(j + 1), edge(j + 2)].map(|p| xyz(p, y)),
                    c(color),
                    geometry::surface(STONE),
                );
            }
        }
    });
    for (j, &p) in RINGS.iter().enumerate() {
        planter(s, p.into(), j);
    }
    for (i, (x, z)) in [
        (-365., -202.),
        (-354., -203.),
        (-360., -194.),
        (-351., -192.),
        (-371., -183.),
        (-377., -179.),
        (-377., -161.),
        (-382., -148.),
        (-369., -160.),
        (-373., -134.),
        (-365., -125.),
        (-387., -122.),
        (-279., -191.),
        (-283., -185.),
        (-277., -180.),
        (-278., -175.),
        (-283., -158.),
        (-279., -149.),
        (-282., -139.),
        (-271., -130.),
        (-275., -122.),
        (-378., -115.),
        (-366., -115.),
        (-353., -116.),
        (-340., -116.),
        (-311., -116.),
        (-297., -116.),
    ]
    .into_iter()
    .enumerate()
    {
        if clear(&s.walls, pt(x, z), 1.5) && grade(pt(x, z)) < 0.01 {
            s.scaled_tree(x, z, (i % 9) as i32, 0.91);
        }
    }
    // The eastern walk follows the old crescent. Edge it in two narrow bands.
    for segment in EAST.windows(2) {
        let a: Vec2 = segment[0].into();
        let b: Vec2 = segment[1].into();
        let u = (b - a).normalize().perp();
        for side in [-1., 1.] {
            let off = u * side * 2.11;
            let e = u * 0.094;
            s.quad(
                [a + off - e, b + off - e, b + off + e, a + off + e].map(|q| xyz(q, 0.041)),
                c(0x9c876d),
                geometry::surface(STONE),
            );
        }
    }
}
pub(super) const EAST: &[(f32, f32)] = &[
    (-250., -129.),
    (-265., -135.),
    (-268., -147.),
    (-269., -158.),
    (-269., -169.),
    (-268., -177.),
    (-264., -186.),
    (-257., -196.),
];
pub(super) fn map(mid: Vec2, k: f32) {
    spans(|p, q| {
        let a = mid + p * k;
        let b = mid + q * k;
        draw_line(a.x, a.y, b.x, b.y, (1.9 * k).max(0.7), c(STONE));
    });
    for p in RINGS {
        let q = mid + Vec2::from(p) * k;
        draw_circle(q.x, q.y, 2.45 * k, c(STONE));
        draw_circle(q.x, q.y, 1.68 * k, c(HEDGE));
    }
}
