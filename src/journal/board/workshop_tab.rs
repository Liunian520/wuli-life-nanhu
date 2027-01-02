//! Journal tab. The same rectangles are used for keyboard, touch and pointer input.
use super::*;
use workshop::{CAMPUS, PACKS};
mod help;
const PAGE: usize = 4;
const TAB: Rect = Rect::new(336., 10., 178., 50.);
const CATEGORY: Rect = Rect::new(525., 10., 137., 50.);
const INVITE: Rect = Rect::new(24., 324., 284., 62.);
const QUIT: Rect = Rect::new(673., 10., 149., 50.);
const PREV: Rect = Rect::new(24., 398., 128., 60.);
const NEXT: Rect = Rect::new(180., 398., 128., 60.);
const ROUTE: Rect = Rect::new(350., 234., 470., 170.);
const TRACK_CHIPS: [Rect; race::COURSES] = [
    Rect::new(358., 162., 72., 36.),
    Rect::new(435., 162., 72., 36.),
    Rect::new(512., 162., 72., 36.),
    Rect::new(589., 162., 72., 36.),
    Rect::new(666., 162., 72., 36.),
    Rect::new(743., 162., 72., 36.),
];
fn row(i: usize) -> Rect {
    Rect::new(24., 88. + i as f32 * 76., 284., 68.)
}
impl Paper {
    fn workshop_row(&self, f: &Font, i: usize, sel: bool, title: &str, detail: &str, status: &str) {
        let (mint, white, sub, gold) = (0x70dfcb, WHITE_SMOKE, 0xb6cbda, 0xffcf68);
        let text = |s: &str, x, y, size, n| self.label(f, s, x, y, size, n);
        let r = row(i);
        self.rect(
            r.x,
            r.y,
            r.w,
            r.h,
            if sel {
                0x1d494f
            } else if r.contains(self.cursor()) {
                0x2b445a
            } else {
                0x193246
            },
        );
        if sel {
            self.rect(r.x, r.y, 5., r.h, mint);
            for dy in [-7., 7.] {
                self.line((282., r.y + 24. + dy), (289., r.y + 24.), 2., mint);
            }
        }
        text(title, 42., r.y + 27., 20., if sel { mint } else { white });
        text(detail, 42., r.y + 53., 16., sub);
        text(status, 235., r.y + 53., 15., gold);
    }
    fn chip(&self, f: &Font, r: Rect, title: &str, color: u32) {
        self.workshop_button(f, r, title, color, (20. * self.s).round().max(1.) as u16);
    }

    fn workshop_button(&self, f: &Font, r: Rect, title: &str, color: u32, px: u16) {
        let over = r.contains(self.cursor());
        let secondary = color == 0xb6cbda;
        let bg = if over {
            WHITE_SMOKE
        } else if secondary {
            0x24445a
        } else {
            color
        };
        let ink = if secondary && !over {
            WHITE_SMOKE
        } else {
            0x092438
        };
        self.rect(r.x, r.y, r.w, r.h, bg);
        let width = text_width(f, title, px).max(1.);
        let scale = ((r.w - 14.) * self.s / width).min(1.);
        draw_text_ex(
            title,
            self.x + (r.x + r.w * 0.5) * self.s - width * scale * 0.5,
            self.y + (r.y + r.h * 0.5) * self.s + 0.36 * px as f32 * scale,
            TextParams {
                font: Some(f),
                font_size: px,
                font_scale: scale,
                color: c(ink),
                ..Default::default()
            },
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
    pub(super) fn workshop_input(
        &mut self,
        p: &Paper,
        click: bool,
        walls: &[Block],
    ) -> Option<bool> {
        use KeyCode::*;
        if !self.workshop_allowed() {
            return None;
        }
        let hit = |r: Rect| click && r.contains(p.cursor());
        let w = &mut self.journal.workshop;
        if w.browsing && w.guide_input(p, click) {
            return Some(false);
        }
        if is_key_pressed(Key7) || hit(TAB) {
            w.campus = None;
            w.browsing = !w.browsing;
            return Some(false);
        }
        if !w.browsing {
            return None;
        }
        if w.campus.is_some() && (is_key_pressed(Backspace) || hit(QUIT)) {
            w.campus = None;
            return Some(hit(QUIT));
        }
        let active = w.current().map(|(_, r)| r.pack);
        if is_key_pressed(Backspace) || hit(QUIT) {
            if self.race.active {
                self.stop_race();
            } else if active.is_some() {
                w.stop();
                self.say("已结束工坊活动".into());
            }
            return Some(true);
        }
        let picked = self.pick_workshop(p, click);
        if let Some(i) = self.journal.workshop.campus {
            if picked {
                self.start_campus_route(walls, i);
            }
        } else if picked && self.race.active {
            // A race owns the wheel; a pack starts only after it ends.
            self.say("先按 Backspace 结束比赛，再开始其他作品".into());
        } else if picked && active != Some(self.journal.workshop.selected) {
            self.start_workshop();
        }
        Some(picked)
    }
    pub(crate) fn workshop_menu_input(&mut self) -> workshop::PickerAction {
        use workshop::PickerAction::*;
        let p = Paper::new();
        let click = is_mouse_button_pressed(MouseButton::Left);
        if self.journal.workshop.guide_input(&p, click) {
            return Stay;
        }
        if click && QUIT.contains(p.cursor()) {
            self.journal.workshop.campus = None;
            return Back;
        }
        if is_key_pressed(KeyCode::Key7) || click && TAB.contains(p.cursor()) {
            return Switch;
        }
        if self.pick_workshop(&p, click) {
            self.journal.workshop.campus.map_or(Start, Challenge)
        } else {
            Stay
        }
    }
    fn pick_workshop(&mut self, p: &Paper, click: bool) -> bool {
        use KeyCode::*;
        let hit = |r: Rect| click && r.contains(p.cursor());
        let w = &mut self.journal.workshop;
        if is_key_pressed(Key5) || hit(CATEGORY) {
            w.campus = if w.campus.is_some() { None } else { Some(0) };
            return false;
        }
        if let Some(i) = w.campus.as_mut() {
            for (j, key) in [Key1, Key2, Key3].into_iter().enumerate() {
                if is_key_pressed(key) || hit(row(j)) {
                    *i = j;
                }
            }
            if is_key_pressed(Up) || is_key_pressed(W) {
                *i = (*i + CAMPUS.len() - 1) % CAMPUS.len();
            }
            if is_key_pressed(Down) || is_key_pressed(S) {
                *i = (*i + 1) % CAMPUS.len();
            }
            return crate::controls::command_pressed(Enter)
                || is_key_pressed(Space)
                || click && p.button();
        }
        let entries = workshop::entries();
        let page = w.selected / PAGE;
        let pages = entries.div_ceil(PAGE);
        for (i, key) in [Key1, Key2, Key3, Key4].into_iter().enumerate() {
            let index = page * PAGE + i;
            if index < entries && (is_key_pressed(key) || hit(row(i))) {
                w.select(index);
            }
        }
        if is_key_pressed(Up) || is_key_pressed(W) {
            w.select(w.selected + entries - 1);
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
        if workshop::pack_of(w.selected).is_none() && is_key_pressed(T) {
            w.track = (w.track + 1) % race::COURSES;
            w.preview = 0;
        }
        for (i, chip) in TRACK_CHIPS.into_iter().enumerate() {
            if hit(chip) {
                w.track = i;
                w.preview = 0;
            }
        }
        let count = match workshop::pack_of(w.selected) {
            Some(pack) => PACKS[pack].steps.len().div_ceil(PAGE),
            None => race::track(w.track).gates.len().div_ceil(PAGE),
        };
        if is_key_pressed(Right) || hit(ROUTE) {
            w.preview = (w.preview + 1) % count;
        }
        if is_key_pressed(Left) {
            w.preview = (w.preview + count - 1) % count;
        }
        crate::controls::command_pressed(Enter) || click && p.button()
    }

    fn campus_panel(&self, p: &Paper, f: &Font, i: usize, launch: bool) {
        let (gold, mint, sub) = (0xffcf68, 0x70dfcb, 0xb6cbda);
        let text = |s: &str, x, y, size, n| p.label(f, s, x, y, size, n);
        for (j, (name, _)) in CAMPUS.iter().enumerate() {
            // Starting in the journal can use a different residence.
            let detail = match j {
                0 if launch => "平稳通学  /  5 条减速带",
                1 if launch => "平稳通学  /  8 条减速带",
                0 | 1 => "平稳通学",
                _ => "环校计时  /  7 处地标",
            };
            p.workshop_row(
                f,
                j,
                j == i,
                name,
                detail,
                if self.on_campus_route(j) {
                    "进行中"
                } else {
                    ""
                },
            );
        }
        let (name, dest) = CAMPUS[i];
        let touch = controls::touch_screen();
        let route = match dest {
            Some(target) if launch => format!("卓园 1 舍  →  {}", STOPS[target].0),
            Some(target) => format!("宿舍  →  {}", STOPS[target].0),
            None => "博学广场出发   /   计时打卡 7 处地标".to_owned(),
        };
        text(name, 358., 116., 27., WHITE_SMOKE);
        text(&route, 358., 157., 20., mint);
        let steps = if dest.is_some() {
            [
                "沿导航骑行，留意路上的减速带。",
                "过带时速不超过 12 km/h。",
                "到达终点，在金圈内停稳 1 秒。",
            ]
        } else {
            [
                "沿金色箭头打卡，可自由选择路线。",
                if touch {
                    "点地图改选目标。"
                } else {
                    "按 M 打开地图，改选目标。"
                },
                if touch {
                    "在更多中结束计时。"
                } else {
                    "按 T 退出计时。"
                },
            ]
        };
        for (j, line) in steps.iter().enumerate() {
            let y = 189. + j as f32 * 49.;
            p.rect(358., y, 456., 43., 0x193246);
            p.rect(358., y, 44., 43., 0x204557);
            text(&format!("{:02}", j + 1), 371., y + 28., 16., mint);
            text(line, 416., y + 28., 18., WHITE_SMOKE);
        }
        let ongoing = self.on_campus_route(i);
        let hint = if launch {
            "选好路线，再选择游玩模式。"
        } else if ongoing {
            "返回漫游，继续当前挑战。"
        } else if dest.is_none() {
            "开始环校打卡将重开本轮，保留最佳成绩。"
        } else {
            "开始挑战会结束当前活动。"
        };
        text(hint, 358., 374., 17., sub);
        let action = if launch {
            "选择模式"
        } else if ongoing {
            "继续挑战"
        } else {
            "开始挑战"
        };
        p.chip(f, Rect::new(358., 406., 456., 48.), action, gold);
        text(
            if touch {
                "点击左侧选择路线"
            } else {
                "上下键选择  /  回车确认"
            },
            34.,
            423.,
            17.,
            sub,
        );
        p.rect(24., 476., 798., 1., 0x365266);
    }
    pub(crate) fn draw_workshop_menu(&self, f: &Font, mode: PlayMode) {
        let p = Paper::new();
        p.frame(0xffcf68);
        self.workshop_panel(&p, f, Some(mode));
    }
    pub(super) fn workshop_panel(&self, p: &Paper, f: &Font, launch: Option<PlayMode>) {
        let w = &self.journal.workshop;
        let active = w.current().map(|(_, r)| r.pack);
        if let Some(page) = w.guide {
            p.guide(f, page, &w.guide_scroll);
            return;
        }
        let mint = 0x70dfcb;
        let gold = 0xffcf68;
        let sub = 0xb6cbda;
        let white = WHITE_SMOKE;
        let text = |s: &str, x, y, size, n| p.label(f, s, x, y, size, n);
        let campus = w.campus.is_some();
        text(
            if campus {
                "校园挑战"
            } else {
                "创意工坊"
            },
            28.,
            46.,
            27.,
            white,
        );
        let category = match (campus, controls::touch_screen()) {
            (true, true) => "工坊作品",
            (true, false) => "5  工坊作品",
            (false, true) => "校园挑战",
            (false, false) => "5  校园挑战",
        };
        p.chip(f, CATEGORY, category, if campus { mint } else { gold });
        p.chip(
            f,
            help::HELP,
            if controls::touch_screen() {
                "玩法与共创"
            } else {
                "H  玩法与共创"
            },
            gold,
        );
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
            } else if !campus && active.is_some() {
                "结束工坊活动"
            } else {
                "返回漫游"
            },
            if !campus && active.is_some() {
                0xffac8b
            } else {
                0xb6cbda
            },
        );
        p.rect(24., 67., 798., 1., 0x365266);
        if let Some(i) = w.campus {
            self.campus_panel(p, f, i, launch.is_some());
            return;
        }
        let page = w.selected / PAGE;
        for slot in 0..PAGE {
            let entry = page * PAGE + slot;
            if entry >= workshop::entries() {
                break;
            }
            let (title, detail, status) = match workshop::pack_of(entry) {
                Some(index) => {
                    let pack = &PACKS[index];
                    let timer = if pack.limit == 0 {
                        "自由".to_owned()
                    } else {
                        format!("{} 秒", pack.limit)
                    };
                    let status = if active == Some(index) {
                        "进行中"
                    } else if w.done(entry) {
                        "已完成"
                    } else {
                        ""
                    };
                    (
                        pack.title,
                        format!("{}  /  {} 站", timer, pack.steps.len()),
                        status.to_owned(),
                    )
                }
                None => {
                    let status = if self.race.active {
                        "进行中".to_owned()
                    } else if let Some(best) = self.race.best {
                        format!("最佳 {best:.2}s")
                    } else {
                        String::new()
                    };
                    (
                        "武理飞车",
                        format!(
                            "{} 圈计时  /  {} 条赛道  /  {} 个计时点",
                            race::LAPS,
                            race::COURSES,
                            race::track(self.journal.workshop.track).gates.len()
                        ),
                        status,
                    )
                }
            };
            p.workshop_row(f, slot, entry == w.selected, title, &detail, &status);
        }
        if workshop::entries() < PAGE {
            let r = INVITE;
            p.rect(
                r.x,
                r.y,
                r.w,
                r.h,
                if r.contains(p.cursor()) {
                    0x285269
                } else {
                    0x193246
                },
            );
            for dy in [-7., 7.] {
                p.line((282., r.y + 28. + dy), (289., r.y + 28.), 2., gold);
            }
            text("邀请你来共创校园活动", 36., 349., 20., gold);
            text("点击查看共创邀请和投稿步骤", 36., 375., 17., white);
        }
        if workshop::entries() > PAGE {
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
        if workshop::pack_of(w.selected).is_none() {
            let t = race::track(w.track);
            text("武理飞车", 358., 110., 26., white);
            text("内置活动  /  日常模式的南湖校区", 358., 142., 16., sub);
            text("T 换赛道  ·  1–3 经典  4–6 加长", 588., 110., 13., gold);
            for (i, r) in TRACK_CHIPS.into_iter().enumerate() {
                let track = race::track(i);
                let on = i == w.track;
                p.rect(
                    r.x,
                    r.y,
                    r.w,
                    r.h,
                    if on {
                        0x2b7d72
                    } else if r.contains(p.cursor()) {
                        0x24506a
                    } else {
                        0x193246
                    },
                );
                text(
                    track.name,
                    r.x + 7.,
                    r.y + 23.,
                    14.,
                    if on || i < race::TRACKS.len() {
                        white
                    } else {
                        mint
                    },
                );
            }
            text(t.blurb, 358., 216., 15., white);
            for (i, gate) in t.gates.iter().enumerate().skip(w.preview * PAGE).take(PAGE) {
                let y = 240. + (i % PAGE) as f32 * 40.;
                p.rect(358., y, 456., 35., 0x193246);
                p.rect(358., y, 44., 35., 0x204557);
                text(&format!("{:02}", i + 1), 371., y + 24., 16., mint);
                text(gate.name, 419., y + 24., 18., white);
                if i == 0 {
                    text("起点  /  三圈计时", 583., y + 24., 16., sub);
                } else {
                    let gap = race::route_to(t, t.gates[i - 1].at, gate.at, |_, _| {});
                    text(&format!("{gap:.0} 米"), 583., y + 24., 17., sub);
                }
            }
            let pages = t.gates.len().div_ceil(PAGE);
            if pages > 1 {
                text(
                    &format!("计时点 {}/{}", w.preview + 1, pages),
                    712.,
                    216.,
                    13.,
                    gold,
                );
            }
            let action = if self.race.active {
                "重新开始比赛"
            } else if self.race.best.is_some() {
                "再跑一次"
            } else {
                "开始比赛"
            };
            p.chip(f, Rect::new(358., 406., 456., 48.), action, gold);
            p.rect(24., 476., 798., 1., 0x365266);
            if !controls::touch_screen() {
                text(
                    &format!(
                        "{} / {}    共 {} 个作品",
                        page + 1,
                        workshop::entries().div_ceil(PAGE),
                        workshop::entries()
                    ),
                    30.,
                    511.,
                    16.,
                    sub,
                );
                text(
                    "W A S D 驾驶  /  空格手刹  /  Shift 氮气  /  R 重新开始",
                    358.,
                    510.,
                    11.,
                    sub,
                );
            }
            return;
        }
        let pack = &PACKS[workshop::pack_of(w.selected).unwrap()];
        text(pack.title, 358., 110., 26., white);
        text(
            &format!("@{}   v{}", pack.author, pack.version),
            358.,
            142.,
            16.,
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
            p.rect(358., y, 44., 37., 0x204557);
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
        p.chip(f, Rect::new(358., 406., 456., 48.), action, gold);
        p.rect(24., 476., 798., 1., 0x365266);
        if !controls::touch_screen() {
            text(
                &format!(
                    "{} / {}    共 {} 个作品",
                    page + 1,
                    workshop::entries().div_ceil(PAGE),
                    workshop::entries()
                ),
                30.,
                511.,
                16.,
                sub,
            );
        }
        text(pack.id, 358., 510., 11., sub);
    }
}
