//! Journal tab. The same rectangles are used for keyboard, touch and pointer input.
use super::*;
use workshop::PACKS;
const PAGE: usize = 4;
const TAB: Rect = Rect::new(340., 10., 204., 50.);
const QUIT: Rect = Rect::new(600., 10., 216., 50.);
const PREV: Rect = Rect::new(24., 398., 128., 60.);
const NEXT: Rect = Rect::new(180., 398., 128., 60.);
const ROUTE: Rect = Rect::new(350., 205., 470., 180.);
fn row(i: usize) -> Rect {
    Rect::new(24., 88. + i as f32 * 76., 284., 68.)
}
impl Paper {
    fn chip(&self, f: &Font, r: Rect, title: &str, color: u32) {
        self.rect(
            r.x,
            r.y,
            r.w,
            r.h,
            if r.contains(self.cursor()) {
                WHITE_SMOKE
            } else {
                color
            },
        );
        label(
            f,
            title,
            self.x + (r.x + r.w / 2.) * self.s,
            self.y + (r.y + r.h / 2. + 7.) * self.s,
            (19. * self.s).round() as u16,
            c(0x102130),
            true,
        );
    }
}
impl Game {
    pub(super) fn workshop_tab(&self, p: &Paper, f: &Font) {
        let caption = match (self.journal.workshop.browsing, controls::touch_screen()) {
            (true, true) => "校园手册",
            (true, false) => "7  校园手册",
            (false, true) => "创意工坊",
            (false, false) => "7  创意工坊",
        };
        p.chip(f, TAB, caption, 0x70dfcb);
    }
    pub(super) fn workshop_input(&mut self, p: &Paper, click: bool) -> Option<bool> {
        use KeyCode::*;
        if !self.workshop_allowed() {
            return None;
        }
        let hit = |r: Rect| click && r.contains(p.cursor());
        let w = &mut self.journal.workshop;
        if is_key_pressed(Key7) || hit(TAB) {
            w.browsing = !w.browsing;
            return Some(false);
        }
        if !w.browsing {
            return None;
        }
        let active = w.current().map(|(_, r)| r.pack);
        if is_key_pressed(Backspace) || hit(QUIT) {
            if active.is_some() {
                w.stop();
                self.say("已结束工坊活动".into());
            }
            return Some(true);
        }
        let picked = self.pick_workshop(p, click);
        if picked && active != Some(self.journal.workshop.selected) {
            self.start_workshop();
        }
        Some(picked)
    }
    pub(crate) fn workshop_menu_input(&mut self) -> workshop::PickerAction {
        use workshop::PickerAction::*;
        let p = Paper::new();
        let click = is_mouse_button_pressed(MouseButton::Left);
        if click && QUIT.contains(p.cursor()) {
            return Back;
        }
        if is_key_pressed(KeyCode::Key7) || click && TAB.contains(p.cursor()) {
            return Switch;
        }
        if self.pick_workshop(&p, click) {
            Start
        } else {
            Stay
        }
    }
    fn pick_workshop(&mut self, p: &Paper, click: bool) -> bool {
        use KeyCode::*;
        let hit = |r: Rect| click && r.contains(p.cursor());
        let w = &mut self.journal.workshop;
        let page = w.selected / PAGE;
        let pages = PACKS.len().div_ceil(PAGE);
        for (i, key) in [Key1, Key2, Key3, Key4].into_iter().enumerate() {
            let index = page * PAGE + i;
            if index < PACKS.len() && (is_key_pressed(key) || hit(row(i))) {
                w.select(index);
            }
        }
        if is_key_pressed(Up) || is_key_pressed(W) {
            w.select(w.selected + PACKS.len() - 1);
        }
        if is_key_pressed(Down) || is_key_pressed(S) {
            w.select(w.selected + 1);
        }
        if pages > 1 && hit(PREV) {
            w.select((page + pages - 1) % pages * PAGE);
        }
        if pages > 1 && hit(NEXT) {
            w.select((page + 1) % pages * PAGE);
        }
        let count = PACKS[w.selected].steps.len().div_ceil(PAGE);
        if is_key_pressed(Right) || hit(ROUTE) {
            w.preview = (w.preview + 1) % count;
        }
        if is_key_pressed(Left) {
            w.preview = (w.preview + count - 1) % count;
        }
        is_key_pressed(Enter) || click && p.button()
    }

    pub(crate) fn draw_workshop_menu(&self, f: &Font, mode: PlayMode) {
        let p = Paper::new();
        p.frame(0x70dfcb);
        self.workshop_panel(&p, f, Some(mode));
    }
    pub(super) fn workshop_panel(&self, p: &Paper, f: &Font, launch: Option<PlayMode>) {
        let w = &self.journal.workshop;
        let active = w.current().map(|(_, r)| r.pack);
        let mint = 0x70dfcb;
        let gold = 0xffcf68;
        let sub = 0xb6cbda;
        let white = WHITE_SMOKE;
        let text = |s: &str, x, y, size, n| p.label(f, s, x, y, size, n);
        text("创意工坊", 28., 46., 27., white);
        text(&format!("{} 个作品", PACKS.len()), 178., 44., 16., sub);
        if let Some(mode) = launch {
            let key = if controls::touch_screen() { "" } else { "7  " };
            p.chip(f, TAB, &format!("{key}切换  /  {}", mode.label()), mint);
        } else {
            self.workshop_tab(p, f);
        }
        p.chip(
            f,
            QUIT,
            if launch.is_some() {
                "返回主菜单"
            } else if active.is_some() {
                "结束工坊活动"
            } else {
                "返回漫游"
            },
            if active.is_some() { 0xffac8b } else { 0xb6cbda },
        );
        p.rect(24., 67., 798., 1., 0x365266);
        let page = w.selected / PAGE;
        for (i, pack) in PACKS.iter().enumerate().skip(page * PAGE).take(PAGE) {
            let r = row(i % PAGE);
            let sel = i == w.selected;
            p.rect(
                r.x,
                r.y,
                r.w,
                r.h,
                if sel {
                    0x1d494f
                } else if r.contains(p.cursor()) {
                    0x2b445a
                } else {
                    0x193246
                },
            );
            if sel {
                p.rect(r.x, r.y, 5., r.h, mint);
            }
            text(
                pack.title,
                42.,
                r.y + 27.,
                20.,
                if sel { mint } else { white },
            );
            let timer = if pack.limit == 0 {
                "自由".to_owned()
            } else {
                format!("{} 秒", pack.limit)
            };
            text(
                &format!("{}  /  {} 站", timer, pack.steps.len()),
                42.,
                r.y + 53.,
                16.,
                sub,
            );
            let status = if active == Some(i) {
                "进行中"
            } else if w.done(i) {
                "已完成"
            } else {
                ""
            };
            text(status, 235., r.y + 53., 15., gold);
        }
        if PACKS.len() > PAGE {
            p.chip(f, PREV, "上一页", 0xb6cbda);
            p.chip(f, NEXT, "下一页", 0xb6cbda);
        } else {
            text(
                if controls::touch_screen() {
                    "点击左侧选择作品"
                } else {
                    "上下键选择  /  回车开始"
                },
                34.,
                420.,
                17.,
                sub,
            );
            text("活动进度仅限本轮", 34., 449., 16., sub);
        }
        let pack = &PACKS[w.selected];
        text(pack.title, 358., 110., 25., mint);
        text(
            &format!("@{}   v{}", pack.author, pack.version),
            358.,
            142.,
            13.,
            sub,
        );
        text(pack.summary, 358., 178., 18., white);
        let n = pack.steps.len().div_ceil(PAGE);
        for (i, step) in pack
            .steps
            .iter()
            .enumerate()
            .skip(w.preview * PAGE)
            .take(PAGE)
        {
            let y = 208. + (i % PAGE) as f32 * 42.;
            p.rect(358., y, 456., 37., 0x193246);
            text(&format!("{:02}", i + 1), 371., y + 25., 16., mint);
            text(STOPS[step.place].0, 419., y + 25., 18., white);
            text(step.travel.label(), 583., y + 25., 17., sub);
            if step.hold > 0 {
                text(&format!("停留 {} 秒", step.hold), 678., y + 25., 16., gold);
            }
        }
        if n > 1 {
            text(
                &format!("点击路线翻页  {}/{}", w.preview + 1, n),
                640.,
                200.,
                14.,
                gold,
            );
        }
        let action = if active == Some(w.selected) {
            "继续活动"
        } else if active.is_some() {
            "结束当前活动，开始新作品"
        } else if w.done(w.selected) {
            "再玩一次"
        } else {
            "开始活动"
        };
        p.chip(f, Rect::new(358., 406., 456., 48.), action, mint);
        p.rect(24., 476., 798., 1., 0x365266);
        if controls::touch_screen() {
            return;
        }
        text(
            &format!("{} / {}    仅限本轮", page + 1, PACKS.len().div_ceil(PAGE)),
            30.,
            511.,
            16.,
            sub,
        );
        text(pack.id, 358., 510., 11., sub);
    }
}
