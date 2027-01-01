//! Reading furniture, glints and contact shading. Thin trim and lights
//! are rendered as faces rather than adding dozens of narrow colliders.
use super::*;

pub(in crate::library) fn shade_floor(s: &mut Scene, x: f32, z: f32, w: f32, d: f32, y: f32) {
    let corners = [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)];
    s.quad(
        corners.map(|(a, b)| vec3(x + a * w * 0.5, y, z + b * d * 0.5)),
        c(0xaaaead),
        -65.,
    );
}

fn workbench(s: &mut Scene, k: f32, z: f32) {
    let x = 5.78 * k;
    shade_floor(s, x, z, 2.67, 6.15, 0.046);
    s.cube(x, 0.46, z, 0.82, 0.78, 4.87, MAPLE);
    s.cube(x, 0.848, z, 1.22, 0.099, 4.94, 0xe8c399);
    s.cube(x + 0.54 * k, 1.06, z, 0.09, 0.39, 4.88, 0xb58960);
    s.cube(x + 0.54 * k, 1.27, z, 0.115, 0.045, 4.95, 0xd3a478);
    for i in -1..=1 {
        let b = z + 1.61 * i as f32;
        let seat = x - k * 0.91;
        s.cube(seat, 0.48, b, 0.47, 0.078, 0.49, 0xeee7db);
        s.cube(seat - k * 0.222, 0.70, b, 0.069, 0.43, 0.48, 0xd9ceb9);
        for side in [-1., 1.] {
            s.cube(seat, 0.242, b + side * 0.176, 0.39, 0.434, 0.04, RAIL);
        }
        if i != 1 {
            s.cube(x - 0.08 * k, 0.933, b, 0.36, 0.061, 0.265, 0x365465);
            s.cube(x - 0.09 * k, 0.977, b + 0.042, 0.32, 0.034, 0.244, 0xeee8d1);
        }
        let lamp = x + 0.29 * k;
        s.cube(lamp, 1.15, b, 0.049, 0.53, 0.049, RAIL);
        s.cube(lamp, 1.44, b, 0.087, 0.063, 0.835, 0x546362);
        s.cube(lamp - 0.035 * k, 1.405, b, 0.045, 0.044, 0.788, LIGHT);
    }
    for end in [-1., 1.] {
        let b = z + 2.34 * end;
        for h in [0.17, 0.46, 0.74] {
            s.cube(x, h, b + 0.13 * end, 1., 0.072, 0.075, 0xe1bb90);
        }
        for j in -4_i32..=4 {
            let color = [0x536472, 0xe6d0b4, 0x5e836d, 0x9e6351, 0xdbc6a2][(j + 5) as usize % 5];
            s.cube(
                x + j as f32 * 0.10,
                0.327,
                b + 0.118 * end,
                0.088,
                0.21,
                0.06,
                color,
            );
        }
        let a = 6.43 * k;
        s.cube(a, 1.45, b, 0.091, 2.9, 0.091, FRAME);
        s.cube(a, 2.44, b, 0.142, 1.08, 0.142, LIGHT);
        s.cube(a, 2.993, b, 0.142, 0.069, 0.142, FRAME);
    }
}

fn lamp_rays() -> [Vec2; 33] {
    // Keep the original seam sample at index 32, including floating point rounding.
    std::array::from_fn(|i| {
        let a = i as f32 * TAU / 32.;
        pt(a.cos(), a.sin())
    })
}

fn lamp_point(x: f32, h: f32, z: f32, r: f32, ray: Vec2) -> Vec3 {
    vec3(x + ray.x * r, h, z + ray.y * r)
}

fn lamps(s: &mut Scene, k: f32) {
    let y = LEVEL + 4.74;
    for i in -14..=14 {
        s.floor(
            k * 7.8,
            19.24 + i as f32 * 0.17,
            12.6,
            0.12,
            y - 0.012,
            0x513f32,
        );
    }
    let rays = lamp_rays();
    for j in 0..4 {
        let x = k * (3.24 + j as f32 * 2.8);
        let z = 19.1 + 0.55 * (j % 2) as f32;
        let h = y - 0.57 - (j % 2) as f32 * 0.44;
        let outer = rays.map(|ray| lamp_point(x, h, z, 1.07, ray));
        let inner = rays.map(|ray| lamp_point(x, h, z, 0.96, ray));
        for i in 0..32 {
            s.quad(
                [outer[i], outer[i + 1], inner[i + 1], inner[i]],
                c(LIGHT),
                15.,
            );
            if i % 8 == 0 {
                let p = lamp_point(x, h, z, 1., rays[i]);
                s.rod(p, p + Vec3::Y * (y - h), 0.01, 0.01, FRAME, 4);
            }
        }
    }
}

pub(super) fn finish(s: &mut Scene, k: f32) {
    for z in [-6.3, 7.7] {
        workbench(s, k, z);
    }
    for end in [-1., 1.] {
        shade_floor(s, k * 8.05, 13.68 * end, 3.39, 1.79, 0.05);
        for z in [5.8, 21., 27.] {
            shade_floor(s, k * 14.37, z * end, 6.19, 3.02, 0.047);
        }
        for z in [11., 15.] {
            shade_floor(s, k * 14.2, z * end, 6.2, 1.66, 0.051);
        }
    }
    shade_floor(s, 14.7 * k, 0., 4.96, 4.96, 0.047);
    for i in -10..=10 {
        let z = i as f32 * 2.99;
        let x = k * 37.40;
        s.cube(x, 2.6, z, 0.084, 3.80, 2.955, 0x99b3ba);
        s.cube(x - k * 0.061, 2.6, z + 1.47, 0.102, 3.85, 0.086, 0x465d64);
        for h in [0.72, 1.45, 3.76, 4.5] {
            s.cube(x - k * 0.052, h, z, 0.089, 0.085, 2.95, RAIL);
        }
        s.cube(x - k * 0.094, 0.65, z, 0.33, 0.125, 2.99, 0xe5d9c6);
    }
    lamps(s, k);
}

#[cfg(test)]
mod sampling_tests {
    use super::*;

    #[test]
    fn lamp_ring_and_hangers_reproduce_uncached_points() {
        let rays = lamp_rays();
        let mut cached_samples = 0;
        let mut legacy_samples = 0;
        for j in 0..4 {
            let (x, h, z) = (2.4 + j as f32 * 1.3, 3.2, 0.17);
            let old = |a: usize, r: f32| {
                vec3(
                    x + (a as f32 * TAU / 32.).cos() * r,
                    h,
                    z + (a as f32 * TAU / 32.).sin() * r,
                )
            };
            let outer = rays.map(|ray| lamp_point(x, h, z, 1.07, ray));
            let inner = rays.map(|ray| lamp_point(x, h, z, 0.96, ray));
            cached_samples += outer.len() + inner.len();
            for i in 0..32 {
                assert_eq!(
                    [outer[i], outer[i + 1], inner[i + 1], inner[i]],
                    [
                        old(i, 1.07),
                        old(i + 1, 1.07),
                        old(i + 1, 0.96),
                        old(i, 0.96)
                    ]
                );
                legacy_samples += 4;
                if i % 8 == 0 {
                    assert_eq!(lamp_point(x, h, z, 1., rays[i]), old(i, 1.));
                    cached_samples += 1;
                    legacy_samples += 1;
                }
            }
        }
        assert_eq!((legacy_samples, cached_samples, rays.len()), (528, 280, 33));
    }
}
