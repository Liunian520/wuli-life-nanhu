//! Fingerless campus kit. Joints are in world space, offsets in millimetres.
//! The forearm ends at the wristband. Finger flexion is independent of the
//! forearm and of the revolute joints inside the knife models.
use super::*;
mod digit;
pub(super) mod mantle;
mod panels;
mod pose;

const CLOTH: u32 = 0x243449;
const RUBBER: u32 = 0x101a26;
const PANEL: u32 = 0x394d60;
const EDGE: u32 = 0x597282;
const TAB: u32 = 0x54dbbf;
type Digit = [Vec3; 4];

#[derive(Clone, Copy)]
struct Finish {
    style: u8,
    cloth: u32,
    panel: u32,
    tab: u32,
    rubber: u32,
    edge: u32,
}

impl Finish {
    fn new(id: u8) -> Self {
        let Some(swatch) = crate::wardrobe::GLOVES
            .get(usize::from(id))
            .filter(|_| id != 0)
        else {
            return Self {
                style: 0,
                cloth: CLOTH,
                panel: PANEL,
                tab: TAB,
                rubber: RUBBER,
                edge: EDGE,
            };
        };
        let [cloth, panel, tab, rubber] = swatch.colors;
        Self {
            style: id / 3,
            cloth,
            panel,
            tab,
            rubber,
            edge: tab,
        }
    }
}

#[derive(Clone, Copy)]
pub(super) struct Frame {
    pub x: Vec3,
    pub y: Vec3,
    pub z: Vec3,
}

impl Frame {
    fn at(self, x: f32, y: f32, z: f32) -> Vec3 {
        (self.x * x + self.y * y + self.z * z) * 0.001
    }
    fn grip(p: &WeaponPose) -> Self {
        Self {
            x: p.rot * Vec3::X,
            y: p.rot * Vec3::Y,
            z: p.rot * Vec3::Z,
        }
    }
    // The broad face of each palm or cuff follows the knuckle line.
    fn across(axis: Vec3, row: Vec3) -> Self {
        let y = axis.try_normalize().unwrap_or(Vec3::Y);
        let z = row
            .cross(y)
            .try_normalize()
            .unwrap_or_else(|| y.any_orthonormal_vector());
        Self {
            x: y.cross(z),
            y,
            z,
        }
    }
}

// Tailored cross sections with a flatter back than an ellipse. Rows consist
// of center, half width, half thickness and fabric color.
fn loft(b: &mut VfxBatch, f: Frame, rows: &[(Vec3, f32, f32, u32)]) {
    b.push_smooth_grid(12, rows.len() - 1, |i, j| {
        let (p, w, d, col) = rows[j];
        let (s, t) = (TAU * i as f32 / 12.).sin_cos();
        let flatten = |x: f32| x * (1.37 - 0.37 * x * x);
        let n = (f.x * t * (1.37 - 1.11 * s * s) * d + f.z * s * (1.37 - 1.11 * t * t) * w)
            .normalize_or_zero();
        let n = if j == 0 {
            (n - f.y).normalize_or_zero()
        } else if j + 1 == rows.len() {
            (n + f.y).normalize_or_zero()
        } else {
            n
        };
        (
            p + f.at(flatten(t) * w, 0., flatten(s) * d),
            Vec2::ZERO,
            shade(col, 0.80 + 0.20 * s.abs()),
            n.extend(1.),
        )
    });
}

fn patch(b: &mut VfxBatch, f: Frame, at: Vec3, size: Vec3, col: u32) {
    let w = 0.5 * size.x;
    let d = 0.5 * size.z;
    let h = f.y * (0.0005 * size.y);
    loft(
        b,
        f,
        &[
            (at - h, 0.01, 0.01, col),
            (at - h * 0.92, w * 0.86, d * 0.86, col),
            (at - h * 0.67, w, d, col),
            (at + h * 0.67, w, d, col),
            (at + h * 0.92, w * 0.86, d * 0.86, col),
            (at + h, 0.01, 0.01, col),
        ],
    );
}

pub(super) struct Hand {
    pub wrist: Vec3,
    right: bool,
    fingers: [Digit; 4],
    thumb: Digit,
}

impl Hand {
    pub(super) fn paint(&self, b: &mut VfxBatch, elbow: Vec3, glove: u8) {
        let finish = Finish::new(glove);
        let Finish {
            cloth,
            panel,
            tab,
            rubber,
            edge,
            style,
        } = finish;
        let wrist = self.wrist;
        let bases = self.fingers.map(|p| p[0]);
        let knuckles = bases.iter().copied().sum::<Vec3>() * 0.25;
        let row = if self.right {
            bases[3] - bases[0]
        } else {
            bases[0] - bases[3]
        };
        let palm = Frame::across(knuckles - wrist, row);
        let center = wrist.lerp(knuckles, 0.55);
        loft(
            b,
            palm,
            &[
                (wrist - palm.y * 0.021, 0.1, 0.1, rubber),
                (wrist - palm.y * 0.02, 29., 20., rubber),
                (wrist, 33., 22., rubber),
                (wrist.lerp(knuckles, 0.29), 36., 24., cloth),
                (center, 39., 23., cloth),
                (wrist.lerp(knuckles, 0.85), 41., 19., panel),
                (knuckles, 37., 16., cloth),
                (knuckles + palm.y * 0.011, 33., 9., rubber),
                (knuckles + palm.y * 0.012, 0.1, 0.1, rubber),
            ],
        );
        // Stitched, raised back panel and separately padded knuckles.
        panels::back(b, palm, wrist, knuckles, finish);
        for (i, points) in self.fingers.iter().enumerate() {
            let pos = knuckles.lerp(points[0], 0.88) - palm.y * 0.007
                + palm.z * if i == 3 { 0.019 } else { 0.015 };
            panels::knuckle(b, palm, pos, i, finish);
            digit::draw(
                b,
                *points,
                [0.0103, 0.0105, 0.0099, 0.009][i],
                finish,
                palm.x
                    .cross(points[1] - points[0])
                    .try_normalize()
                    .unwrap_or(palm.z),
                false,
            );
        }
        // A tapered gusset closes the web between the thumb and palm.
        let [base, joint, _, _] = self.thumb;
        let side = if self.right { -1. } else { 1. };
        let inner = wrist.lerp(center, 0.61) + palm.at(18. * side, 0., -5.);
        let lip = base.lerp(joint, 0.92);
        let web = Frame::across(lip - inner, palm.y);
        loft(
            b,
            web,
            &[
                (inner - web.y * 0.011, 0.1, 0.1, rubber),
                (inner, 23., 17., rubber),
                (inner.lerp(base, 0.68), 24., 18., cloth),
                (base.lerp(joint, 0.40), 21., 16., cloth),
                (base.lerp(joint, 0.70), 17., 15., panel),
                (lip, 14., 14., rubber),
                (lip + web.y * 0.003, 0.1, 0.1, rubber),
            ],
        );
        digit::draw(
            b,
            self.thumb,
            0.0122,
            finish,
            palm.x * side + palm.z * 0.25,
            true,
        );
        panels::lining(b, palm, center, finish);
        // Wrap the strap around the forearm rather than the weapon frame.
        let fore = (wrist - elbow).try_normalize().unwrap_or(palm.y);
        let cuff = Frame::across(fore, Quat::from_rotation_arc(palm.y, fore) * palm.x);
        let at = |y| wrist + cuff.at(0., y, 0.);
        if style != 0 {
            panels::strap(b, cuff, wrist, finish);
            return;
        }
        loft(
            b,
            cuff,
            &[
                (at(-37.), 0.01, 0.01, rubber),
                (at(-37.), 38., 36., rubber),
                (at(-27.), 41., 38., cloth),
                (at(-24.), 42., 39., edge),
                (at(-21.), 42., 38., rubber),
                (at(-2.), 39., 32., rubber),
                (at(0.), 38., 30., panel),
                (at(4.), 35., 25., rubber),
                (at(5.), 0.1, 0.1, rubber),
            ],
        );
        let buckle = at(-13.) + cuff.z * 0.036;
        patch(b, cuff, buckle, vec3(42., 22., 7.), edge);
        patch(b, cuff, buckle + cuff.z * 0.002, vec3(38., 18., 7.), cloth);
        patch(
            b,
            cuff,
            buckle + cuff.at(-10., 0., 6.),
            vec3(10., 5., 2.),
            tab,
        );
    }
}
