//! Shared by the main menu and the in-game journal. Reading never starts or stops a run.
use super::*;
use workshop::{Guide, GuideScroll};

pub(super) const HELP: Rect = Rect::new(164., 10., 161., 50.);
const BACK: Rect = Rect::new(620., 10., 196., 50.);
const ACTION: Rect = Rect::new(535., 404., 281., 56.);
const TABS: [(Guide, &str); 3] = [
    (Guide::Play, "游玩指南"),
    (Guide::Invite, "共创邀请"),
    (Guide::Submit, "投稿步骤"),
];

fn tab(i: usize) -> Rect {
    Rect::new(24. + i as f32 * 194., 10., 184., 50.)
}

impl workshop::Session {
    pub(super) fn guide_input(&mut self, p: &Paper, click: bool) -> bool {
        use KeyCode::*;
        let hit = |r: Rect| click && r.contains(p.cursor());
        let Some(page) = self.guide else {
            if self.campus.is_none() && PACKS.len() < PAGE && hit(INVITE) {
                self.set_guide(Some(Guide::Invite));
                return true;
            }
            if is_key_pressed(H) || hit(HELP) {
                self.set_guide(Some(Guide::Play));
                return true;
            }
            return false;
        };
        if is_key_pressed(H) || is_key_pressed(Backspace) || hit(BACK) {
            self.set_guide(None);
        } else if let Some((_, (next, _))) = TABS.iter().enumerate().find(|(i, _)| hit(tab(*i))) {
            self.set_guide(Some(*next));
        } else if is_key_pressed(Left) || is_key_pressed(Right) {
            self.set_guide(Some(page.step(is_key_pressed(Right))));
        } else if hit(ACTION) || is_key_pressed(G) {
            match page {
                Guide::Play => self.set_guide(Some(Guide::Invite)),
                Guide::Invite => update::open_workshop(true),
                Guide::Submit => update::open_workshop(false),
            }
        } else {
            let wheel = mouse_wheel().1;
            if hit(PAGE_UP) || is_key_pressed(PageUp) || is_key_pressed(Up) || wheel > 0. {
                self.guide_scroll.step.set(-1);
            } else if hit(PAGE_DOWN)
                || is_key_pressed(PageDown)
                || is_key_pressed(Down)
                || wheel < 0.
            {
                self.guide_scroll.step.set(1);
            }
        }
        true
    }
}

// Preserve every byte, including spaces in commands. Long URLs can break
// anywhere between characters, even when they contain no word separators.
fn wrap_guide<'a>(
    mut text: &'a str,
    max: f32,
    width: impl Fn(&str) -> f32,
    mut push: impl FnMut(&'a str),
) {
    if !text.is_empty() && width(text) <= max {
        push(text);
        return;
    }
    while !text.is_empty() {
        let mut end = 0;
        let mut space = 0;
        let mut used = 0.;
        for (i, ch) in text.char_indices() {
            let next = i + ch.len_utf8();
            used += width(&text[i..next]);
            if used > max && i != 0 {
                break;
            }
            end = next;
            if ch.is_whitespace() {
                space = next;
            }
        }
        if end < text.len() && space >= end / 2 && space > 0 {
            end = space;
        }
        push(&text[..end]);
        text = &text[end..];
    }
}

impl GuideScroll {
    fn page(&self, lines: &[(&str, u32)], per_page: usize) -> usize {
        let last = (lines.len() - 1) / per_page;
        let mut end = 0;
        let current = lines
            .iter()
            .position(|(text, _)| {
                end += text.len();
                end > self.anchor.get()
            })
            .map_or(last, |line| line / per_page);
        let target = current
            .saturating_add_signed(isize::from(self.step.replace(0)))
            .min(last);
        // Reflow alone must not round the anchor back to a new page start.
        if target != current {
            self.anchor.set(if target == last {
                usize::MAX
            } else {
                lines[..target * per_page]
                    .iter()
                    .map(|(s, _)| s.len())
                    .sum()
            });
        }
        target
    }
}

const PAGE_UP: Rect = Rect::new(24., 404., 150., 56.);
const PAGE_DOWN: Rect = Rect::new(355., 404., 150., 56.);

impl Paper {
    pub(super) fn guide(&self, f: &Font, page: Guide, scroll: &GuideScroll) {
        let mint = 0x70dfcb;
        let gold = 0xffcf68;
        let sub = 0xb6cbda;
        let (title, cards, action) = match page {
            Guide::Play => (
                "选作品开始活动，或点「校园挑战」选择路线",
                [
                    (
                        "选择作品",
                        "主菜单可切换观赏或日常。游玩中从手册进入，或按 F2 再按 7。",
                        "点左侧作品，再点开始活动。键盘用上下键选择，回车开始。",
                    ),
                    (
                        "依次到站",
                        "按提示步行或骑行。需要停留时，离开范围会重新计时。",
                        "在广场停留两秒，再步行到主楼。限时作品要在倒计时内完成。",
                    ),
                    (
                        "继续或结束",
                        "地图和手册打开时暂停。点手册或按 F2，回到工坊继续或结束。",
                        "换作品、传送或重开会中止活动。工坊作品只记本轮进度。",
                    ),
                ],
                "我也想参与共创",
            ),
            Guide::Invite => (
                "一起设计下一条校园路线",
                [
                    (
                        "有个点子",
                        "欢迎同学、校友和每一位玩家。不会写代码也能提案。",
                        "在 GitHub 提案，说说起点、完成条件和失败后如何重试。",
                    ),
                    (
                        "想做作品",
                        "把地标串成路线，给每站设置步行、骑行或到达条件。",
                        "还可以加入连续停留和总时限。比如先骑行到图书馆，再步行到广场。",
                    ),
                    (
                        "一起打磨",
                        "只投稿有权按 MIT 发布的原创内容，注明作者，勿附私人信息。",
                        "作品通过仓库所有者审核后随游戏内置。新玩法接口请先提案讨论。",
                    ),
                ],
                "在 GitHub 提交提案",
            ),
            Guide::Submit => (
                "把路线做成作品，提交给维护者",
                [
                    (
                        "新建作品",
                        "Fork 仓库并新建分支，River 换成你的 GitHub 账号。",
                        "python tools/workshop.py new River lake-walk",
                    ),
                    (
                        "编辑与试玩",
                        "按文档配置 upstream，编辑 workshop/packs 中的 JSON。",
                        "python tools/workshop.py check --base upstream/main",
                    ),
                    (
                        "发起评审",
                        "检查字体并试玩，只提交作品文件，推送分支后向 main 发起 PR。",
                        "写明作者、作品 ID、版本、玩法与测试平台，再按评审意见修改。",
                    ),
                ],
                "在 GitHub 查看投稿文档",
            ),
        };
        let touch = controls::touch_screen();
        self.rect(22., 72., 802., 401., 0x102130);
        let link = "github.com/Liunian520/wuli-life-nanhu";
        let hint = if page == Guide::Play {
            "点上方标签查看共创邀请和投稿步骤"
        } else {
            "外部链接会打开 GitHub，新提案和投稿需要登录"
        };
        let base = 20. * self.s;
        #[cfg(target_arch = "wasm32")]
        let requested = {
            #[link(wasm_import_module = "env")]
            unsafe extern "C" {
                safe fn nanhu_guide_font(base: f32) -> f32;
            }
            nanhu_guide_font(base)
        };
        #[cfg(not(target_arch = "wasm32"))]
        let requested = base.max(15.);
        let fits = |line: &str, size: f32, w: f32| {
            text_width(f, line, (size * self.s).round().max(1.) as u16) <= w * self.s
        };
        // Each tab uses fixed copy and the same menu font. Layout depends on
        // effective panel scale, requested type size and DPI rounding, not position.
        let key = (page, self.s, requested, screen_dpi_scale());
        let mut layout = scroll.layout.borrow_mut();
        let cached = layout.key == Some(key);
        if cached
            || requested > base + 0.01
            || !fits(link, 18., 490.)
            || !fits(hint, 16., 490.)
            || !fits(title, 25., 774.)
            || !fits(action, 19., 253.)
            || cards.iter().any(|(name, a, b)| {
                !fits(name, 20., 110.) || !fits(a, 20., 632.) || !fits(b, 20., 632.)
            })
        {
            // Page the text only. The tabs, return and action keep the same
            // hit boxes across sizes and stay reachable on the final page.
            let px = requested.min(96. * self.s).floor().max(1.) as u16;
            let lines_per_page = ((310. * self.s / (1.5 * f32::from(px))).floor() as usize).max(1);
            let button_px = (requested * 0.94).min(35. * self.s).floor().max(1.) as u16;
            if !cached {
                layout.lines.clear();
                let mut add = |text: &'static str, color| {
                    wrap_guide(
                        text,
                        772. * self.s,
                        |s| text_width(f, s, px),
                        |row| layout.lines.push((row, color)),
                    )
                };
                add(title, mint);
                for (name, first, second) in cards {
                    add(name, mint);
                    add(first, WHITE_SMOKE);
                    add(
                        second,
                        if second.starts_with("python ") {
                            gold
                        } else {
                            WHITE_SMOKE
                        },
                    );
                }
                add(link, mint);
                add(hint, sub);
                let caption = if text_width(f, action, button_px) > 253. * self.s {
                    add(action, gold);
                    match page {
                        Guide::Play => "共创邀请",
                        Guide::Invite => "提交提案",
                        Guide::Submit => "投稿文档",
                    }
                } else {
                    action
                };
                layout.caption = caption;
                layout.key = Some(key);
            }
            let lines = &layout.lines;
            let pages = lines.len().div_ceil(lines_per_page);
            let current = scroll.page(lines, lines_per_page);
            self.rect(24., 76., 792., 318., 0x193246);
            for (i, (line, color)) in lines
                .iter()
                .skip(current * lines_per_page)
                .take(lines_per_page)
                .enumerate()
            {
                label(
                    f,
                    line,
                    self.x + 34. * self.s,
                    self.y + 80. * self.s + (1.05 + 1.5 * i as f32) * f32::from(px),
                    px,
                    c(*color),
                    false,
                );
            }
            for (i, (t, name)) in TABS.iter().enumerate() {
                self.workshop_button(
                    f,
                    tab(i),
                    name,
                    if *t == page { mint } else { sub },
                    button_px,
                );
            }
            self.workshop_button(f, BACK, "返回作品", sub, button_px);
            self.workshop_button(f, ACTION, layout.caption, gold, button_px);
            if current > 0 {
                self.workshop_button(f, PAGE_UP, "上一页", sub, button_px);
            }
            if current + 1 < pages {
                self.workshop_button(f, PAGE_DOWN, "下一页", mint, button_px);
            }
            label(
                f,
                &format!("{}/{}", current + 1, pages),
                self.x + 264. * self.s,
                self.y + 440. * self.s,
                button_px.min((25. * self.s).floor().max(1.) as u16),
                c(WHITE_SMOKE),
                true,
            );
            return;
        }
        scroll.step.set(0);
        for (i, (t, name)) in TABS.iter().enumerate() {
            if *t == page {
                self.chip(f, tab(i), name, mint);
            } else {
                let r = tab(i);
                self.rect(
                    r.x,
                    r.y,
                    r.w,
                    r.h,
                    if r.contains(self.cursor()) {
                        0x31516a
                    } else {
                        0x213c50
                    },
                );
                self.label(f, name, r.x + 52., 42., 20., WHITE_SMOKE);
            }
        }
        self.chip(f, BACK, "返回作品", sub);
        self.label(f, title, 28., 102., 25., WHITE_SMOKE);
        for (i, (name, first, second)) in cards.iter().enumerate() {
            let y = 118. + i as f32 * 91.;
            self.rect(24., y, 792., 82., 0x193246);
            self.rect(24., y, 4., 82., mint);
            self.label(f, &format!("0{}", i + 1), 45., y + 28., 16., sub);
            self.label(f, name, 45., y + 60., 20., mint);
            for (line, baseline) in [(first, y + 32.), (second, y + 63.)] {
                self.label(
                    f,
                    line,
                    162.,
                    baseline,
                    20.,
                    if line.starts_with("python ") {
                        gold
                    } else {
                        WHITE_SMOKE
                    },
                );
            }
        }
        self.label(f, link, 28., 428., 18., mint);
        self.label(f, hint, 28., 455., 16., sub);
        self.chip(f, ACTION, action, gold);
        if !touch {
            self.label(
                f,
                "左右键切换    /    G 选择金色按钮    /    Esc 返回作品",
                28.,
                509.,
                17.,
                sub,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reflow_preserves_the_anchor_and_follows_the_last_page() {
        let narrow = [
            ("阅读", 0),
            ("说明", 0),
            ("完成", 0),
            ("后返", 0),
            ("回", 0),
        ];
        let wide = [("阅读说", 0), ("明完成", 0), ("后返回", 0)];
        let scroll = GuideScroll::default();
        scroll.step.set(1);
        assert_eq!(scroll.page(&narrow, 2), 1);
        for _ in 0..3 {
            assert_eq!(scroll.page(&wide, 2), 0);
            assert_eq!(scroll.page(&narrow, 2), 1);
        }
        scroll.step.set(1);
        assert_eq!(scroll.page(&narrow, 2), 2);
        assert_eq!(scroll.page(&wide, 2), 1);
        assert_eq!(scroll.page(&wide, 3), 0);
        assert_eq!(scroll.page(&narrow, 1), 4);
        scroll.step.set(1);
        assert_eq!(scroll.page(&narrow, 1), 4);
        scroll.step.set(-1);
        assert_eq!(scroll.page(&narrow, 1), 3);
    }

    #[test]
    fn wrapping_keeps_the_last_character_and_preserves_links_and_spaces() {
        for text in [
            "请阅读说明，再返回查看下一项。",
            "https://example.invalid/long-path/0123456789/end",
            "a  b   c d",
        ] {
            for limit in [1, 3, 8, 20, 128] {
                let mut lines = Vec::new();
                wrap_guide(
                    text,
                    limit as f32,
                    |s| s.chars().count() as f32,
                    |s| lines.push(s),
                );
                assert!(
                    lines
                        .iter()
                        .all(|s| !s.is_empty() && s.chars().count() <= limit)
                );
                assert_eq!(lines.concat(), text);
            }
        }
    }

    #[test]
    fn guide_controls_do_not_overlap_and_fit_small_panels() {
        let rects = [tab(0), tab(1), tab(2), BACK, ACTION, PAGE_UP, PAGE_DOWN];
        for (i, r) in rects.iter().enumerate() {
            assert!(r.x >= 0. && r.y >= 0. && r.right() <= 846. && r.bottom() <= 464.);
            assert!(rects[..i].iter().all(|other| !r.overlaps(other)));
        }
        let header = [HELP, TAB, CATEGORY, QUIT];
        for (i, r) in header.iter().enumerate() {
            assert!(r.x >= 145. && r.right() <= 822. && r.bottom() <= 67.);
            assert!(!header[..i].iter().any(|b| b.overlaps(r)));
        }
    }
}
