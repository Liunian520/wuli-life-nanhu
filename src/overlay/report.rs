//! Presentation only. The simulation owns the outcome and restart timers.
use super::*;

pub(crate) struct Report<'a> {
    pub ui: Hud<'a>,
    pub x: f32,
    pub y: f32,
    accent: u32,
}

fn layout(w: f32, h: f32, width: f32, height: f32, touch: bool) -> Layout {
    // Match the bottom action strip in touch.css, even on a supersampled canvas.
    let usable = if touch { h * 0.78 } else { h };
    let k = (w / (width + 32.))
        .min(usable / (height + 20.))
        .clamp(0.001, 1.6);
    Layout {
        w: w / k,
        h: usable / k,
        k,
    }
}

impl<'a> Report<'a> {
    pub fn new(font: &'a Font, width: f32, height: f32, touch: bool, accent: u32) -> Self {
        let (w, h) = (screen_width(), screen_height());
        let layout = layout(w, h, width, height, touch);
        let (x, y) = (layout.w * 0.5, (layout.h - height) * 0.5);
        let ui = Hud { font, layout };
        draw_rectangle(0., 0., w, h, tint(0x021323, 0.66));
        ui.surface(x - width * 0.5, y, width, height);
        // Keep the outcome recognizable without relying on color.
        ui.tile(
            x - width * 0.5 + 16.,
            y,
            width - 32.,
            2.,
            1.,
            tint(accent, 0.82),
        );
        for side in [-1., 1.] {
            let cx = x + side * 122.;
            if accent == CORAL {
                let pulse = [
                    (-14., 0.),
                    (-7., 0.),
                    (-3., -8.),
                    (2., 8.),
                    (6., 0.),
                    (14., 0.),
                ];
                let at = |(dx, dy)| pt(cx + dx, y + 27. + dy) * layout.k;
                for pair in pulse.windows(2) {
                    let (a, b) = (at(pair[0]), at(pair[1]));
                    draw_line(a.x, a.y, b.x, b.y, 2. * layout.k, c(accent));
                }
            } else {
                ui.icon(Mark::Star, cx - 10., y + 17., 20., accent);
            }
            ui.tile(
                x + side * 174. - 32.,
                y + 26.,
                64.,
                1.5,
                0.,
                tint(accent, 0.55),
            );
        }
        Self { ui, x, y, accent }
    }
    pub fn heading(&self, mode: &str, title: &str, detail: &str) {
        let (x, y) = (self.x, self.y);
        self.ui.center(mode, x, y + 33., 17., self.accent, 214.);
        self.ui.center(title, x, y + 83., 43., PAPER, 410.);
        self.ui.center(detail, x, y + 113., 18., 0xd2e6ed, 472.);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reports_fit_above_touch_actions_at_all_canvas_scales() {
        for (w, h) in [
            (568., 320.),
            (844., 390.),
            (320., 480.),
            (1280., 720.),
            (3440., 1440.),
        ] {
            for ratio in [1., 1.5, 2.] {
                for (width, height) in [(520., 194.), (660., 316.), (660., 360.)] {
                    for touch in [false, true] {
                        let l = layout(w * ratio, h * ratio, width, height, touch);
                        assert!(l.w >= width && l.h >= height);
                        let bottom = (l.h + height) * 0.5 * l.k / ratio;
                        assert!(bottom <= if touch { h * 0.78 } else { h });
                    }
                }
            }
        }
    }
}
