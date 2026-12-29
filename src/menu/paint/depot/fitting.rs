//! All look edits are local to this window until the player accepts a price.
use super::*;
use crate::armory::Armory;
use crate::wardrobe::{GLOVES, SKINS};

const PARTS: [&str; 3] = ["手套", "刀皮", "刀型"];
const PREVIEW: Rect = Rect::new(24., 149., 544., 308.);
const COMPARE: Rect = Rect::new(200., 160., 126., 44.);
const INSPECT: Rect = Rect::new(442., 160., 114., 44.);
const ZOOM: Rect = Rect::new(335., 160., 100., 44.);
const RESTORE: Rect = Rect::new(590., 585., 130., 49.);
const APPLY: Rect = Rect::new(732., 585., 302., 49.);
const CANCEL: Rect = Rect::new(322., 438., 143., 48.);
const CONFIRM: Rect = Rect::new(476., 438., 260., 48.);
const SOLO: Rect = Rect::new(24., 584., 215., 50.);
const LEFT: Rect = Rect::new(858., 142., 51., 44.);
const RIGHT: Rect = Rect::new(983., 142., 51., 44.);
fn choice(i: usize) -> Rect {
    Rect::new(24. + i as f32 * 184., 469., 176., 91.)
}
fn card(i: usize) -> Rect {
    Rect::new(
        590. + (i % 3) as f32 * 151.,
        192. + (i / 3) as f32 * 94.,
        142.,
        86.,
    )
}
pub(super) fn count(group: usize) -> usize {
    [GLOVES.len(), SKINS.len(), KNIVES.len()][group]
}

#[derive(Default, Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Look {
    pub glove: u8,
    pub skin: u8,
    pub blade: u8,
}
impl Look {
    pub(super) fn equipped(a: &Armory) -> Self {
        Self {
            glove: a.glove,
            skin: a.skin,
            blade: a.blade,
        }
    }
    fn id(self, group: usize) -> usize {
        [self.glove, self.skin, self.blade][group] as usize
    }
    fn with(mut self, group: usize, i: usize) -> Self {
        match group {
            0 => self.glove = i as u8,
            1 => self.skin = i as u8,
            _ => self.blade = i as u8,
        }
        self
    }
    fn label(self, group: usize) -> &'static str {
        let i = self.id(group);
        match group {
            0 => GLOVES[i].name,
            1 => SKINS[i].name,
            _ => KNIVES[i],
        }
    }
    fn line(self, group: usize) -> &'static str {
        match group {
            0 => GLOVES[self.glove as usize].line,
            1 => SKINS[self.skin as usize].line,
            _ => "近战",
        }
    }
    fn price(self, a: &Armory) -> u32 {
        a.look_price(self.blade, self.glove, self.skin)
            .expect("valid catalog selection")
    }
    fn cost(self, a: &Armory, group: usize) -> u32 {
        Self::equipped(a).with(group, self.id(group)).price(a)
    }
}
#[derive(Default)]
pub(super) struct Fitting {
    pub draft: Option<Look>,
    pub group: usize,
    pub bill: Option<Look>,
    inspect: Option<f32>,
    compare: bool,
    pub detail: bool,
    angle: f32,
    drag: Option<f32>,
    atlas: Studio,
    pub stage: Studio,
}
impl Fitting {
    pub(super) fn stop(&mut self) {
        self.compare = false;
        self.inspect = None;
        self.detail = false;
        self.drag = None;
        self.angle = 0.;
    }
    fn commit(&mut self, g: &mut Game, look: Look, msg: &mut String) {
        let charged = look.price(&g.store);
        *msg = g
            .store
            .wear(look.blade, look.glove, look.skin, &mut g.extraction_bank);
        if Look::equipped(&g.store) == look {
            *msg = if charged > 0 {
                format!("已解锁并装备，花费 {charged}")
            } else {
                "已装备搭配".into()
            };
        }
        self.bill = None;
        self.inspect = None;
    }
    fn checkout(&mut self, g: &mut Game, look: Look, msg: &mut String) {
        let total = look.price(&g.store);
        if total > g.extraction_bank {
            *msg = format!("余额不足，还差 {}", total - g.extraction_bank);
        } else if total > 0 {
            self.bill = Some(look);
            self.compare = false;
        } else if look != Look::equipped(&g.store) {
            self.commit(g, look, msg);
        }
    }
    pub(super) fn act(
        &mut self,
        g: &mut Game,
        input: InputState,
        pressed: &impl Fn(KeyCode) -> bool,
        msg: &mut String,
    ) {
        use KeyCode::*;
        let hit = |r: Rect| input.click && r.contains(input.local);
        if let Some(order) = self.bill {
            if hit(CANCEL) || pressed(Escape) || pressed(Backspace) || pressed(B) {
                self.bill = None;
            } else if hit(CONFIRM) || pressed(Enter) {
                self.commit(g, order, msg);
            }
            return;
        }
        let equipped = Look::equipped(&g.store);
        let mut look = self.draft.unwrap_or(equipped);
        let old = (self.group, look);
        for i in 0..3 {
            if hit(choice(i)) {
                self.group = i;
            }
        }
        if pressed(Q) {
            self.group = (self.group + 2) % 3;
        }
        if pressed(E) {
            self.group = (self.group + 1) % 3;
        }
        let group = self.group;
        let id = look.id(group);
        let n = count(group);
        let mut next = id;
        if pressed(W) || pressed(Up) || input.wheel > 0. {
            next = (id + n - 1) % n;
        }
        if pressed(S) || pressed(Down) || input.wheel < 0. {
            next = (id + 1) % n;
        }
        if n > 12 {
            let pages = n.div_ceil(12);
            if hit(LEFT) || pressed(PageUp) {
                next = ((id / 12 + pages - 1) % pages) * 12;
            } else if hit(RIGHT) || pressed(PageDown) {
                next = ((id / 12 + 1) % pages) * 12;
            }
        }
        let base = id / 12 * 12;
        for i in 0..12 {
            if i + base < n && hit(card(i)) {
                next = i + base;
            }
        }
        look = look.with(group, next);
        if hit(RESTORE) || pressed(R) {
            self.stop();
            look = equipped;
            msg.clear();
        }
        if old != (group, look) {
            msg.clear();
            self.inspect = None;
        }
        if hit(COMPARE) {
            self.drag = None;
        } else if pressed(V) || hit(ZOOM) {
            self.detail = !self.detail;
            self.inspect = None;
            self.drag = None;
            self.angle = 0.;
        } else if pressed(F) || hit(INSPECT) {
            self.inspect = Some(0.);
            self.detail = false;
            self.drag = None;
        } else if self.detail {
            if hit(PREVIEW) {
                self.drag = Some(input.local.x);
            }
            if !input.down {
                self.drag = None;
            }
            if let Some(x) = self.drag {
                self.angle += (input.local.x - x) * 0.012;
                self.drag = Some(input.local.x);
            }
        }
        if old.0 != group {
            self.angle = 0.;
        }

        if let Some(t) = &mut self.inspect {
            *t += input.dt;
            if *t > invasion::Raid::inspection_time(look.blade) {
                self.inspect = None;
            }
        }
        self.compare =
            input.compare || (input.down && self.drag.is_none() && COMPARE.contains(input.local));
        self.draft = Some(look);
        if self.compare {
            return;
        }
        if hit(APPLY) || pressed(Enter) {
            self.checkout(g, look, msg);
        } else if (hit(SOLO) || pressed(X)) && solo_available(look, equipped, group) {
            self.checkout(g, equipped.with(group, look.id(group)), msg);
        }
    }

    pub(super) fn draw(&self, l: &Layout, f: &Font, g: &Game, msg: &str) {
        let a = &g.store;
        let original = Look::equipped(a);
        let look = self.draft.unwrap_or(original);
        let viewed = if self.compare { original } else { look };
        let group = self.group;
        let selected = look.id(group);
        let n = count(group);
        let total = look.price(a);
        let active = look == original;
        let frame = if self.compare {
            None
        } else {
            self.inspect.map(|s| (s * 60.) as u16)
        };
        let tint = if group == 0 {
            GLOVES[viewed.glove as usize].colors[0]
        } else {
            SKINS[viewed.skin as usize].colors[0]
        };
        backdrop(l, PREVIEW, tint);
        if self.detail {
            self.stage
                .detail(l, PREVIEW, viewed, group == 0, self.angle);
            l.text(f, "拖动旋转", 41., 438., 14., c(PALE));
        } else {
            self.stage.worn(l, PREVIEW, viewed, frame);
        }
        button(
            l,
            f,
            COMPARE,
            "按住对比",
            if self.compare { MINT } else { TILE },
        );
        button(
            l,
            f,
            ZOOM,
            if self.detail {
                "上手   V"
            } else {
                "单品   V"
            },
            0x112435,
        );
        let caption = if self.compare {
            "原搭配"
        } else if active {
            "已装备"
        } else {
            "试穿中"
        };
        badge(
            l,
            f,
            Rect::new(39., 165., 80., 28.),
            caption,
            if active || self.compare { MINT } else { SUN },
        );
        button(
            l,
            f,
            INSPECT,
            if frame.is_some() {
                "重播   F"
            } else {
                "检视   F"
            },
            0x112435,
        );
        for (i, part) in PARTS.iter().enumerate() {
            let r = choice(i);
            let current = i == group;
            let hot = r.contains(l.local(mouse_position().into()));
            tile(l, r, current, hot);
            let status = if original.id(i) == look.id(i) {
                "已装备"
            } else if look.cost(a, i) == 0 {
                "已拥有"
            } else {
                "未解锁"
            };
            l.text(
                f,
                part,
                r.x + 14.,
                r.y + 24.,
                15.,
                c(if current { MINT } else { DIM }),
            );
            let label = if i == 2 {
                look.label(i).into()
            } else {
                format!("{} · {}", look.line(i), look.label(i))
            };
            l.text(f, &label, r.x + 14., r.y + 52., 19., WHITE);
            l.text(
                f,
                status,
                r.x + 14.,
                r.y + 76.,
                14.,
                c(if look.cost(a, i) > 0 { SUN } else { DIM }),
            );
            if i < 2 {
                let colors = if i == 0 {
                    GLOVES[look.glove as usize].colors
                } else {
                    SKINS[look.skin as usize].colors
                };
                swatch(l, pt(r.x + 109., r.y + 70.), colors);
            }
        }
        let titles = ["半指手套", "通用刀皮", "近战刀型"];
        l.text(f, titles[group], 591., 175., 22., WHITE);
        let owned = [a.gloves, a.skins, a.knives][group].count_ones();
        l.text(
            f,
            &format!("已拥有  {owned} / {n}"),
            706.,
            174.,
            15.,
            c(DIM),
        );
        if n > 12 {
            button(l, f, LEFT, "<", TILE);
            center(
                l,
                f,
                &format!("{} / {}", selected / 12 + 1, n.div_ceil(12)),
                946.,
                171.,
                16.,
                DIM,
            );
            button(l, f, RIGHT, ">", TILE);
        } else {
            right(l, f, "永久解锁", 1032., 174., 15., MINT);
        }
        let start = selected / 12 * 12;
        for i in 0..12.min(n - start) {
            let id = start + i;
            let r = card(i);
            let variant = look.with(group, id);
            let cost = variant.cost(a, group);
            let hot = r.contains(l.local(mouse_position().into()));
            tile(l, r, selected == id, hot);
            if group < 2 {
                let palette = if group == 0 {
                    GLOVES[id].colors
                } else {
                    SKINS[id].colors
                };
                for (j, color) in palette[..3].iter().enumerate() {
                    l.rect(
                        Rect::new(r.x + 8., r.y + 9. + j as f32 * 10., 5., 8.),
                        c(*color),
                    );
                }
            }
            self.atlas.sample(
                l,
                Rect::new(r.x + 12., r.y + 1., 119., 55.),
                group,
                look,
                id,
            );
            l.text(f, variant.label(group), r.x + 10., r.y + 74., 16., WHITE);
            let state = if original.id(group) == id {
                "已装备".to_owned()
            } else if cost == 0 {
                "已拥有".to_owned()
            } else {
                cost.to_string()
            };
            right(
                l,
                f,
                &state,
                r.x + r.w - 9.,
                r.y + 74.,
                14.,
                if cost == 0 { MINT } else { SUN },
            );
        }
        l.line(pt(24., 574.), pt(1034., 574.), 1., c(RULE));
        let solo = solo_available(look, original, group);
        if solo {
            let cost = look.cost(a, group);
            let label = if cost > 0 {
                format!("只买{}   {cost}   X", PARTS[group])
            } else {
                format!("只换{}   X", PARTS[group])
            };
            button(l, f, SOLO, &label, TILE);
        }
        let text_x = if solo { 256. } else { 25. };
        let caption = if !msg.is_empty() {
            msg
        } else if self.compare {
            "松开返回试穿"
        } else if active {
            "选择任意款式，免费试穿"
        } else {
            "按住对比查看已装备外观"
        };
        l.text(
            f,
            caption,
            text_x,
            605.,
            16.,
            c(if msg.is_empty() { PALE } else { SUN }),
        );
        l.text(
            f,
            if controls::touch_screen() {
                "点部位和款式试穿，按住对比"
            } else {
                "Q / E 切换部位    W / S 挑选"
            },
            text_x,
            629.,
            14.,
            c(DIM),
        );
        button(l, f, RESTORE, "恢复   R", TILE);
        let (title, color) = if active {
            ("已装备".into(), TILE)
        } else if total == 0 {
            ("装备整套".into(), MINT)
        } else if total > g.extraction_bank {
            (
                format!("合计 {total}    还差 {}", total - g.extraction_bank),
                TILE,
            )
        } else {
            (format!("结算搭配     {total}"), SUN)
        };
        button(l, f, APPLY, &title, color);
        if let Some(look) = self.bill {
            invoice(l, f, g, look);
        }
    }
}

fn solo_available(look: Look, original: Look, group: usize) -> bool {
    look.id(group) != original.id(group) && look != original.with(group, look.id(group))
}
fn invoice(l: &Layout, f: &Font, g: &Game, order: Look) {
    let a = &g.store;
    let cost = order.price(a);
    draw_rectangle(0., 0., l.w, l.h, Color::new(0.005, 0.015, 0.035, 0.78));
    let r = Rect::new(297., 133., 464., 378.);
    l.rect(r, c(0x102639));
    outline(l, r, 1.5, 0x54778a);
    l.text(f, "确认购买", 322., 179., 25., WHITE);
    right(l, f, "永久解锁", 736., 177., 16., MINT);
    for (i, part) in PARTS.iter().enumerate() {
        let y = 223. + i as f32 * 42.;
        l.text(f, part, 322., y, 17., c(DIM));
        l.text(f, order.label(i), 410., y, 18., WHITE);
        let price = order.cost(a, i);
        let ans = if price == 0 {
            "已拥有".into()
        } else {
            price.to_string()
        };
        right(
            l,
            f,
            &ans,
            736.,
            y,
            17.,
            if price == 0 { MINT } else { SUN },
        );
    }
    l.line(pt(322., 330.), pt(736., 330.), 1., c(RULE));
    l.text(f, "合计", 322., 369., 20., WHITE);
    right(l, f, &cost.to_string(), 736., 369., 24., SUN);
    let after = g.extraction_bank.saturating_sub(cost);
    right(
        l,
        f,
        &format!("购买后余额    {after}"),
        736.,
        403.,
        16.,
        DIM,
    );
    button(l, f, CANCEL, "取消   Esc", TILE);
    button(l, f, CONFIRM, "购买并装备    Enter", SUN);
}

#[cfg(test)]
mod tests {
    use super::*;
    fn setup() -> (Depot, Game) {
        let mut d = Depot::default();
        let mut g = Game {
            extraction_bank: 5000,
            ..Game::default()
        };
        click(&mut d, &mut g, tab(8));
        (d, g)
    }
    fn click(d: &mut Depot, g: &mut Game, r: Rect) {
        assert!(!d.act(g, r.center(), true, true, 0., |_| false));
    }
    fn key(d: &mut Depot, g: &mut Game, k: KeyCode) {
        assert!(!d.act(g, Vec2::ZERO, false, false, 0., |x| x == k));
    }
    #[test]
    fn hold_comparison_releases_without_purchase() {
        let (mut d, mut g) = setup();
        let before = (g.store, g.extraction_bank);
        click(&mut d, &mut g, card(1));
        let draft = d.room.draft;
        click(&mut d, &mut g, COMPARE);
        assert!(d.room.compare);
        d.act(&mut g, COMPARE.center(), false, false, 0., |_| false);
        assert!(!d.room.compare);
        assert_eq!(d.room.draft, draft);
        assert_eq!((g.store, g.extraction_bank), before);
    }
    #[test]
    fn preview_drag_compare_restore_and_cancel_leave_inventory_untouched() {
        use KeyCode::*;
        let (mut d, mut g) = setup();
        let before = g.store;
        click(&mut d, &mut g, card(9));
        key(&mut d, &mut g, E);
        key(&mut d, &mut g, S);
        click(&mut d, &mut g, choice(2));
        click(&mut d, &mut g, card(7));
        let look = Look {
            blade: 7,
            glove: 9,
            skin: 1,
        };
        assert_eq!(d.room.draft, Some(look));
        click(&mut d, &mut g, ZOOM);
        assert!(d.room.detail);
        click(&mut d, &mut g, PREVIEW);
        d.act(
            &mut g,
            PREVIEW.center() + pt(89., 0.),
            false,
            true,
            0.,
            |_| false,
        );
        assert!(d.room.angle > 1.);
        key(&mut d, &mut g, F);
        assert!(!d.room.detail && d.room.inspect.is_some());
        d.handle(
            &mut g,
            InputState {
                compare: true,
                ..Default::default()
            },
            |k| k == Enter,
        );
        assert!(d.room.compare && d.room.bill.is_none());
        key(&mut d, &mut g, Enter);
        assert_eq!(d.room.bill, Some(look));
        click(&mut d, &mut g, tab(0));
        assert_eq!(d.section, 8);
        key(&mut d, &mut g, Escape);
        assert_eq!(d.room.bill, None);
        key(&mut d, &mut g, R);
        assert_eq!(d.room.draft, Some(Look::equipped(&before)));
        assert_eq!((g.extraction_bank, g.store), (5000, before));
    }
    #[test]
    fn single_piece_then_whole_outfit_only_charges_for_missing_items() {
        let (mut d, mut g) = setup();
        click(&mut d, &mut g, card(7));
        click(&mut d, &mut g, choice(1));
        click(&mut d, &mut g, card(8));
        click(&mut d, &mut g, choice(2));
        click(&mut d, &mut g, card(1));
        click(&mut d, &mut g, choice(0));
        click(&mut d, &mut g, SOLO);
        assert_eq!(g.extraction_bank, 5000);
        assert_eq!(
            d.room.bill.unwrap(),
            Look {
                glove: 7,
                ..Default::default()
            }
        );
        click(&mut d, &mut g, CONFIRM);
        assert_eq!(g.extraction_bank, 5000 - GLOVES[7].price);
        assert_eq!(g.store.skin, 0);
        click(&mut d, &mut g, APPLY);
        assert_eq!(d.room.bill.unwrap().price(&g.store), SKINS[8].price);
        key(&mut d, &mut g, KeyCode::Enter);
        let target = Look {
            glove: 7,
            skin: 8,
            blade: 1,
        };
        assert_eq!(Look::equipped(&g.store), target);
        click(&mut d, &mut g, APPLY);
        assert_eq!(g.extraction_bank, 5000 - GLOVES[7].price - SKINS[8].price);
        g.deploy(0);
        assert_eq!(g.raid.outfit(), (7, 8));
    }
    #[test]
    fn low_balance_and_last_knife_page_cannot_partially_buy() {
        let (mut d, mut g) = setup();
        g.extraction_bank = 100;
        let before = g.store;
        click(&mut d, &mut g, choice(2));
        click(&mut d, &mut g, RIGHT);
        click(&mut d, &mut g, card(10));
        assert_eq!(d.room.draft.unwrap().blade, 22);
        click(&mut d, &mut g, card(11));
        assert_eq!(d.room.draft.unwrap().blade, 22);
        click(&mut d, &mut g, APPLY);
        assert!(d.room.bill.is_none() && d.msg.contains("余额不足"));
        assert_eq!((g.extraction_bank, g.store), (100, before));
        click(&mut d, &mut g, LEFT);
        assert_eq!(d.room.draft.unwrap().blade, 0);
        key(&mut d, &mut g, KeyCode::Q);
        key(&mut d, &mut g, KeyCode::W);
        assert_eq!(d.room.draft.unwrap().skin as usize, SKINS.len() - 1);
    }
    #[test]
    fn all_cards_and_controls_are_inside_the_menu_and_do_not_overlap() {
        let menu = Rect::new(0., 0., WIDTH, HEIGHT);
        let mut controls = vec![INSPECT, ZOOM, RESTORE, APPLY, SOLO, LEFT, RIGHT, BACK];
        controls.extend((0..12).map(card));
        controls.extend((0..3).map(choice));
        controls.extend((0..TABS.len()).map(tab));
        for (i, r) in controls.iter().enumerate() {
            assert!(menu.contains(pt(r.x, r.y)) && r.right() <= WIDTH && r.bottom() <= HEIGHT);
            for other in &controls[..i] {
                let w = r.right().min(other.right()) - r.x.max(other.x);
                let h = r.bottom().min(other.bottom()) - r.y.max(other.y);
                assert!(w <= 0. || h <= 0., "{r:?} / {other:?}");
            }
        }
    }
}
