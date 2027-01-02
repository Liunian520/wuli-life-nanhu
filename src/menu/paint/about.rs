//! Public project credits. All controls use the same rectangles as menu input.
use super::*;

const BLUE: u32 = 0x70c5ff;
const MINT: u32 = 0x87efd3;

impl Layout {
    fn outside_arrow(&self, x: f32, y: f32, ink: Color) {
        self.line(pt(x - 6., y + 6.), pt(x + 6., y - 6.), 2.4, ink);
        self.line(pt(x - 6., y - 6.), pt(x + 7., y - 6.), 2.4, ink);
        self.line(pt(x + 6., y - 6.), pt(x + 6., y + 7.), 2.4, ink);
    }

    // 陈(ง •̀_•́)ง — draw the arms and combining accents explicitly. The
    // bundled SC subset lacks Thai and the game font renderer has no shaping.
    fn chen(&self, font: &Font, x: f32, y: f32) {
        self.text(font, "陈(", x, y, 24., WHITE);
        let arm = |x: f32| {
            self.ring(pt(x + 8., y - 12.), 2.2, 1.65, WHITE);
            self.line(pt(x + 10., y - 12.), pt(x + 10., y - 1.), 2., WHITE);
            self.line(pt(x + 10., y - 1.), pt(x + 1., y - 9.), 2., WHITE);
        };
        arm(x + 34.);
        for side in [-1., 1.] {
            let eye = pt(x + 67. + side * 12., y - 9.);
            let p = self.origin + eye * self.scale;
            draw_circle(p.x, p.y, 2.85 * self.scale, WHITE);
            self.line(
                eye + pt(side * 4., -10.),
                eye + pt(-side * 1., -6.),
                2.,
                WHITE,
            );
        }
        self.line(pt(x + 60., y), pt(x + 74., y), 2., WHITE);
        self.text(font, ")", x + 86., y, 24., WHITE);
        arm(x + 96.);
    }
}

impl Menu {
    pub(super) fn about(&self, l: &Layout, font: &Font) {
        let body = l.body().max(21.);
        l.tab(Rect::new(612., 111., 308., 43.), c(NAVY));
        l.text(font, "武理人生 · 南湖", 635., 141., 22., WHITE);
        l.fit(
            font,
            &format!("v{}", update::APP_VERSION_NAME),
            pt(812., 141.),
            21.,
            88.,
            c(SUN),
        );
        for (x, title, accent, lines) in [
            (
                0.,
                "免责声明",
                SUN,
                [
                    "本作是玩家自制的非官方校园游戏。",
                    "角色和情节均属虚构，不代表学校立场。",
                    "请勿据此导航或模仿游戏中的危险行为。",
                ],
            ),
            (
                468.,
                "文明游玩",
                MINT,
                [
                    "尊重每一位玩家，遇到分歧先沟通。",
                    "爱护校园设施，骑行时主动礼让行人。",
                    "分享截图前，先遮住他人的个人信息。",
                ],
            ),
        ] {
            l.plate(Rect::new(x, 172., 452., 164.), c(accent));
            l.text(font, title, x + 24., 210., 26., c(accent));
            for (i, line) in lines.iter().enumerate() {
                l.fit(
                    font,
                    line,
                    pt(x + 24., 246. + i as f32 * 34.),
                    body,
                    408.,
                    c(PALE),
                );
            }
        }

        l.plate(Rect::new(0., 349., 562., 196.), c(SUN));
        l.text(font, "项目鸣谢", 24., 384., 25., c(SUN));
        let profile = About.row(0);
        if self.selected == 0 {
            l.rect(profile, c(0x153c5b));
            l.rect(Rect::new(profile.x, profile.y, 3., profile.h), c(BLUE));
        }
        l.text(font, "流年酱", 30., 427., 25., c(BLUE));
        l.line(pt(30., 434.), pt(105., 434.), 1.6, c(BLUE));
        l.text(font, "GitHub", 125., 425., 18., c(BLUE));
        l.outside_arrow(222., 417., c(BLUE));
        l.text(font, "Blueberry", 30., 473., 24., WHITE);
        l.chen(font, 30., 519.);
        for (i, role) in ["总负责人", "图书馆攻防", "武理飞车 创始人"]
            .iter()
            .enumerate()
        {
            let y = 427. + i as f32 * 46.;
            l.line(pt(270., y - 9.), pt(288., y - 9.), 2., c(0x618398));
            l.text(font, role, 310., y, body, c(PALE));
        }

        l.plate(Rect::new(578., 349., 342., 196.), c(MINT));
        l.text(font, "联系负责人", 604., 384., 25., c(MINT));
        l.text(font, "欢迎反馈问题或参与共创", 604., 437., body, c(PALE));
        l.line(pt(604., 458.), pt(896., 458.), 1.5, c(0x3c6075));
        l.text(font, "QQ", 604., 507., 23., c(MINT));
        l.text(font, "3510858636", 662., 508., 34., WHITE);

        let r = About.row(1);
        let focus = self.selected == 1;
        let ink = if focus { c(NAVY) } else { c(BLUE) };
        l.option(r, focus);
        l.text(
            font,
            "项目地址",
            r.x + 23.,
            r.y + 34.,
            22.,
            if focus { ink } else { WHITE },
        );
        l.fit(
            font,
            update::AboutLink::Repository.url(),
            pt(r.x + 135., r.y + 34.),
            22.,
            554.,
            ink,
        );
        l.outside_arrow(r.x + r.w - 35., r.y + r.h * 0.5, ink);
        self.button(l, font, 2, "返回", None);
    }
}
