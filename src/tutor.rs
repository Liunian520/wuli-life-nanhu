//! Paused conversation. Mouse targets and paint use the same logical rectangles.
use super::*;
use overlay::{Hud, MINT, MUTED, Mark, NIGHT, PAPER, SUN, tint};
pub(crate) struct Lesson {
    pub title: &'static str,
    pub icon: Mark,
    pub question: &'static str,
    pub intro: &'static str,
    pub rows: [(&'static str, &'static str, &'static str); 3],
}
use Mark::*;
const PAGES: &[Lesson] = &[
    Lesson {
        title: "初到南湖",
        icon: Campus,
        question: "第一次来，先去哪儿？",
        intro: "从博学广场出发，试着跟随金色箭头去第一个地标。",
        rows: [
            (
                "WASD",
                "走到广场中央",
                "按住 Shift 加速，按空格跳过矮障碍。",
            ),
            (
                "F1",
                "换个视角",
                "在第一、第三人称间切换。按 B 可以俯瞰校园。",
            ),
            (
                "M",
                "选一个目的地",
                "在地图上点选地标，回到路上跟着箭头走。",
            ),
        ],
    },
    Lesson {
        title: "校园生活",
        icon: Book,
        question: "除了逛校园，还能玩什么？",
        intro: "观赏模式可以安心探索。日常模式还会发生碰撞和追捕。",
        rows: [
            (
                "F2",
                "在手册里挑一项活动",
                "想去约跑、拍照或集章，就从这里开始。",
            ),
            (
                "G",
                "走近目标再互动",
                "到窗口买饭，在柜台集章，或到驿站取件。",
            ),
            (
                "Enter",
                "跟着帮送路线走",
                "按回车跟踪包裹，找到收件同学后按 G 交件。",
            ),
        ],
    },
    Lesson {
        title: "骑行驾驶",
        icon: Bike,
        question: "怎么骑车去上课？",
        intro: "按 F 骑电动车，按 X 换滑板车，按 C 开汽车。再按一次下车。",
        rows: [
            (
                "WASD",
                "起步和转向",
                "第一人称骑行和驾驶时，W 前进，A 和 D 转向。",
            ),
            (
                "空格",
                "在减速带前刹车",
                "骑电动车按住 J 慢行，平稳通过后再加速。",
            ),
            (
                "F3 / F4",
                "试试平稳通学",
                "漫游时选图书馆或博学楼，按提示控速，在终点停稳。",
            ),
        ],
    },
    Lesson {
        title: "日常防身",
        icon: Shield,
        question: "遇到追捕，怎么脱身？",
        intro: "右上角会显示追捕者的方向和距离。先拉开距离再找掩体。",
        rows: [
            (
                "Shift",
                "跑出追捕范围",
                "看右上角的进度条，保持距离直到追捕结束。",
            ),
            (
                "J / N",
                "利用掩体藏身",
                "躲到建筑后面，按 J 下蹲或 N 趴下，别被发现。",
            ),
            (
                "Tab",
                "日常模式切换武器",
                "左键使用。向左或右移动时按空格可以侧闪。",
            ),
        ],
    },
    Lesson {
        title: "环校计时",
        icon: Clock,
        question: "怎样跑完环校挑战？",
        intro: "从博学广场出发，集齐七个地标。路线自己定，耗时越短越好。",
        rows: [
            (
                "T",
                "开始或退出计时",
                "在漫游中开启挑战会重置本轮任务。退出不提交成绩。",
            ),
            (
                "M",
                "看路线，选下一站",
                "计时中只能导航，不能直达。看地图时计时暂停。",
            ),
            (
                "F / X / C",
                "灵活换车",
                "换车不停表。靠近地标自动打卡，第七处完成后上传。",
            ),
        ],
    },
    Lesson {
        title: "奶蛙入侵",
        icon: Target,
        question: "怎样守住南湖？",
        intro: "保护校园建筑，击败大奶蛙。红圈出现就移动，冲击波来了就跳。",
        rows: [
            (
                "左键",
                "开火，集中攻击弱点",
                "右键开镜，Q/E 探头，F5 激光，T 红外，Tab 切枪。",
            ),
            (
                "E / Q",
                "释放专业技能与合击",
                "关镜后按 E 解救同学，能量满按 Q。绿色十字箱自动补弹。",
            ),
            (
                "1 - 6",
                "呼叫支援",
                "1 护楼，2 破甲，3 减速，4 补给，5 增伤，6 分身。",
            ),
        ],
    },
    Lesson {
        title: "战斗进阶",
        icon: Bolt,
        question: "破甲以后怎么打？",
        intro: "先用物理攻击削减护甲。破甲倒计时出现后，集中火力打出爆发。",
        rows: [
            (
                "5 / 6",
                "先锁定，再用分身",
                "按4最多回40血，老师每9.5秒最多回14血。",
            ),
            (
                "空格",
                "看预警躲开重击",
                "跳过冲击波。听到音波预警，躲到完好的建筑后面。",
            ),
            (
                "F3 / U",
                "调整战斗难度",
                "入侵模式用 F3 切换难度，U 切换辅助瞄准。",
            ),
        ],
    },
    Lesson {
        title: "云端排行",
        icon: Star,
        question: "不登录也能上榜吗？",
        intro: "可以。联网开始挑战，获胜或完成环校后，游戏会自动提交成绩。",
        rows: [
            (
                "B",
                "在主菜单打开排行榜",
                "奶蛙榜记录最高分，竞速榜记录最短用时。",
            ),
            (
                "昵称",
                "两张榜共用一个昵称",
                "可用 2 至 12 个汉字、英文字母或数字，每月可改一次。",
            ),
            (
                "游客",
                "保留本机的游客身份",
                "请保留游戏数据。清除浏览器站点数据会更换游客身份。",
            ),
        ],
    },
    #[cfg(pro_edition)]
    crate::pro_hook::ui::FREEPLAY_LESSON,
];
pub fn initial(g: &Game) -> usize {
    #[cfg(pro_edition)]
    if g.mode == PlayMode::Freeplay && !g.trial && !g.bike && !g.driving && g.pursuit.is_none() {
        return PAGES.len() - 1;
    }
    if g.mode == PlayMode::Invasion {
        5
    } else if g.pursuit.is_some() {
        3
    } else if g.trial {
        4
    } else if g.bike || g.driving || g.challenge.is_some() {
        2
    } else if g.journal.active.is_some() {
        1
    } else {
        0
    }
}
fn layout() -> HudLayout {
    HudLayout::new(screen_width(), screen_height())
}
struct HudLayout {
    scale: f32,
    origin: Vec2,
}
impl HudLayout {
    fn new(w: f32, h: f32) -> Self {
        let scale = (w / 924.).min(h / 586.).min(1.45);
        Self {
            scale,
            origin: pt(w / scale - 860., h / scale - 536.) * 0.5,
        }
    }
    fn point(&self) -> Vec2 {
        Vec2::from(mouse_position()) / self.scale - self.origin
    }
}
fn tab(i: usize) -> Rect {
    Rect::new(
        18.,
        100. + i as f32 * (367. / PAGES.len() as f32),
        189.,
        39.,
    )
}
const NEXT: Rect = Rect::new(653., 462., 171., 46.);
const EXIT: Rect = Rect::new(258., 462., 150., 46.);
pub fn input(page: usize, click: bool) -> Option<usize> {
    let mouse = layout().point();
    let pressed = |a, b| is_key_pressed(a) || is_key_pressed(b);
    use KeyCode::*;
    if pressed(Escape, F6) || is_key_pressed(G) || (click && EXIT.contains(mouse)) {
        return None;
    }
    if click && let Some(i) = (0..PAGES.len()).find(|&i| tab(i).contains(mouse)) {
        return Some(i);
    }
    if is_key_pressed(Enter) || (click && NEXT.contains(mouse)) {
        return (page + 1 < PAGES.len()).then_some(page + 1);
    }
    if pressed(Up, W) || pressed(Left, A) {
        return Some(page.saturating_sub(1));
    }
    if pressed(Down, S) || pressed(Right, D) {
        return Some((page + 1).min(PAGES.len() - 1));
    }
    Some(page)
}
pub fn draw(font: &Font, page: usize) {
    let touch = controls::touch_screen();
    let a = layout();
    let mut u = Hud::new(font);
    u.layout.k = a.scale;
    let (x, y) = (a.origin.x, a.origin.y);
    let m = a.point();
    let topic = &PAGES[page];
    draw_rectangle(0., 0., screen_width(), screen_height(), tint(0x041021, 0.6));
    u.surface(x, y, 860., 536.);
    u.tile(x + 2., y + 2., 221., 532., 13., c(0x112a39));
    u.tile(x + 19., y + 29., 47., 47., 15., c(MINT));
    u.icon(Talk, x + 29., y + 39., 27., NIGHT);
    u.text("南湖讲解师", x + 77., y + 49., 21., PAPER);
    u.text("博学广场", x + 77., y + 72., 15., MINT);
    for (i, p) in PAGES.iter().enumerate() {
        let r = tab(i);
        let active = i == page;
        if active || r.contains(m) {
            u.tile(
                x + r.x,
                y + r.y,
                r.w,
                r.h,
                9.,
                c(if active { MINT } else { 0x284656 }),
            );
        }
        u.icon(
            p.icon,
            x + r.x + 13.,
            y + r.y + 9.,
            22.,
            if active { NIGHT } else { MUTED },
        );
        u.line(
            p.title,
            pt(x + 68., y + r.y + 27.),
            17.,
            if active { NIGHT } else { PAPER },
            109.,
            false,
        );
        if active {
            u.text(">", x + 181., y + r.y + 27., 18., NIGHT);
        }
    }
    u.text(
        if touch {
            "点击切换主题"
        } else {
            "方向键切换主题"
        },
        x + 42.,
        y + 508.,
        15.,
        MUTED,
    );
    u.text(
        &format!("玩法讲解    /    {:02}   ·   {:02}", page + 1, PAGES.len()),
        x + 259.,
        y + 48.,
        16.,
        MINT,
    );
    u.tile(x + 722., y + 25., 102., 32., 10., c(0x233a4b));
    u.center("游戏已暂停", x + 773., y + 47., 15., MUTED, 96.);
    u.line(
        topic.question,
        pt(x + 257., y + 101.),
        30.,
        PAPER,
        565.,
        false,
    );
    let intro = if touch && page == 2 {
        "点骑车上车，点更多换滑板车或汽车。点下车返回步行。"
    } else {
        topic.intro
    };
    u.line(intro, pt(x + 259., y + 142.), 16., MUTED, 565., false);
    for (i, (key, title, detail)) in topic.rows.iter().enumerate() {
        #[cfg(target_arch = "wasm32")]
        let (key, detail) = if touch {
            match (page, *key) {
                (0, "WASD") => ("左手", "向外推加速，点跳跃跳过矮障碍。"),
                (0, "F1") => ("视角", "在第一、第三人称间切换。点鸟瞰可以俯瞰校园。"),
                (0 | 4, "M") => ("地图", *detail),
                (1, "F2") => ("手册", *detail),
                (1, "G") => ("互动", *detail),
                (1, "Enter") => ("导航", "点更多中的导航跟踪包裹，找到收件同学后点互动交件。"),
                (2, "WASD") => ("左手", "向前推前进，向左右推转向。"),
                (2, "空格") => ("刹车", "按住刹车慢行，平稳通过后再加速。"),
                (2, "F3 / F4") | (4, "F / X / C") => ("更多", *detail),
                (4, "T") => ("计时", *detail),
                _ => (*key, *detail),
            }
        } else {
            (*key, *detail)
        };
        let top = y + 175. + i as f32 * 89.;
        u.tile(x + 258., top, 564., 1., 0., c(0x304557));
        u.tile(x + 259., top + 22., 77., 37., 9., c(0x203e4d));
        u.center(key, x + 297., top + 47., 17., MINT, 71.);
        u.line(title, pt(x + 355., top + 35.), 19., PAPER, 448., false);
        u.line(detail, pt(x + 355., top + 63.), 16., MUTED, 448., false);
    }
    if page == 5 || page == 6 {
        u.center(
            "大小奶蛙模型  /  Naiwa Hub",
            x + 530.,
            y + 491.,
            14.,
            MUTED,
            224.,
        );
    }
    u.tile(
        x + EXIT.x,
        y + EXIT.y,
        EXIT.w,
        EXIT.h,
        10.,
        c(if EXIT.contains(m) { 0x395060 } else { 0x213748 }),
    );
    u.center(
        if touch {
            "返回游戏"
        } else {
            "Esc   返回游戏"
        },
        x + 333.,
        y + 491.,
        16.,
        PAPER,
        140.,
    );
    u.tile(
        x + NEXT.x,
        y + NEXT.y,
        NEXT.w,
        NEXT.h,
        10.,
        c(if NEXT.contains(m) { PAPER } else { SUN }),
    );
    u.center(
        match (page + 1 == PAGES.len(), touch) {
            (true, true) => "知道了",
            (false, true) => "下一页",
            (true, false) => "知道了   Enter",
            (false, false) => "下一页   Enter",
        },
        x + 738.,
        y + 492.,
        17.,
        NIGHT,
        154.,
    );
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn guide_tracks_mode_and_keeps_targets_separate() {
        let mut g = Game::default();
        assert_eq!(initial(&g), 0);
        #[cfg(pro_edition)]
        {
            g.mode = PlayMode::Freeplay;
            assert_eq!(initial(&g), PAGES.len() - 1);
        }
        g.trial = true;
        assert_eq!(PAGES[initial(&g)].title, "环校计时");
        g.mode = PlayMode::Invasion;
        assert_eq!(PAGES[initial(&g)].title, "奶蛙入侵");
        for i in 0..PAGES.len() {
            assert!(!tab(i).overlaps(&EXIT) && !tab(i).overlaps(&NEXT));
            if i > 0 {
                assert!(!tab(i).overlaps(&tab(i - 1)));
            }
        }
        for t in PAGES {
            assert!(t.intro.chars().count() <= 35, "{}", t.title);
            for (_, _, s) in t.rows {
                assert!(s.chars().count() <= 30, "{s}");
            }
        }
    }
}
