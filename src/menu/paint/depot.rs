//! The equipment room shares a single layout for pointer input and drawing.
use super::*;
mod fitting;
mod studio;
mod trim;
use fitting::{Fitting, Look, count};
use studio::Studio;
use trim::*;
const RULE: u32 = 0x2a4458;
const FIT: Rect = Rect::new(710., 318., 300., 45.);
#[derive(Clone, Copy, Default)]
struct InputState {
    local: Vec2,
    click: bool,
    down: bool,
    wheel: f32,
    compare: bool,
    dt: f32,
}
use crate::armory::{FIELD_GUNS, GUNS, ITEMS, KNIVES, PRICE, STEP, blade_price, slot};

const MINT: u32 = 0x75e1c6;
const DIM: u32 = 0x9bbaca;
const INK: u32 = 0x0b2231;
const TILE: u32 = 0x20394d;
const TABS: [&str; 4] = ["我的仓库", "枪械", "近战", "外观搭配"];
const FIREARMS: usize = 1;

// Presentation order only. Inventory, previews and saves use stable gun IDs.
fn gun_order() -> impl Iterator<Item = usize> {
    FIELD_GUNS
        .into_iter()
        .chain((0..GUNS.len()).filter(|id| !FIELD_GUNS.contains(id)))
}
fn gun_at(row: usize) -> usize {
    gun_order().nth(row).expect("valid catalog row")
}
const BLADES: usize = 2;
const OUTFITS: usize = 3;
const BACK: Rect = Rect::new(880., 22., 154., 46.);
const EQUIP: Rect = Rect::new(521., 470., 210., 58.);
const BUY: Rect = Rect::new(744., 470., 265., 58.);
const OPEN: Rect = Rect::new(748., 474., 262., 53.);
const PREV: Rect = Rect::new(24., 525., 122., 46.);
const NEXT: Rect = Rect::new(350., 525., 122., 46.);
const WIDTH: f32 = 1058.;
const HEIGHT: f32 = 656.;
const SIZE: usize = 5;
fn frame() -> Layout {
    let (w, h) = (screen_width(), screen_height());
    let scale = (w / (WIDTH + 38.)).min(h / (HEIGHT + 30.));
    Layout {
        scale,
        w,
        h,
        origin: pt((w - WIDTH * scale) * 0.5, (h - HEIGHT * scale) * 0.5),
    }
}
fn tab(i: usize) -> Rect {
    let width = (WIDTH - 48.) / TABS.len() as f32;
    Rect::new(24. + i as f32 * width, 81., width, 52.)
}
fn line_item(i: usize) -> Rect {
    Rect::new(24., 157. + i as f32 * 73., 448., 66.)
}
fn toggle(i: usize) -> Rect {
    Rect::new(382., 197. + i as f32 * 75., 116., 45.)
}
fn switch(i: usize) -> Rect {
    Rect::new(512., 197. + i as f32 * 75., 148., 45.)
}
fn less(i: usize) -> Rect {
    Rect::new(376., 347. + i as f32 * 75., 44., 45.)
}
fn more(i: usize) -> Rect {
    Rect::new(465., 347. + i as f32 * 75., 44., 45.)
}
fn buy_item(i: usize) -> Rect {
    Rect::new(521., 347. + i as f32 * 75., 139., 45.)
}
const KNIFE: Rect = Rect::new(710., 267., 300., 44.);
fn center(l: &Layout, f: &Font, name: &str, x: f32, y: f32, px: f32, col: u32) {
    l.text(
        f,
        name,
        x - text_width(f, name, 36) * px / 72.,
        y,
        px,
        c(col),
    );
}
fn button(l: &Layout, f: &Font, r: Rect, label: &str, fill: u32) {
    // Separate keyboard shortcuts from labels on the touch layout.
    let label = if controls::touch_screen() {
        label
            .rsplit_once("  ")
            .and_then(|(text, shortcut)| {
                matches!(
                    shortcut,
                    "V" | "F" | "X" | "R" | "B" | "E" | "O" | "Esc" | "Enter"
                )
                .then_some(text.trim_end())
            })
            .unwrap_or(label)
    } else {
        label
    };
    let hot = r.contains(l.local(mouse_position().into()));
    let center_pt = r.center();
    l.rect(r, c(fill));
    if hot {
        l.rect(r, Color::new(1., 1., 1., 0.105));
        l.rect(Rect::new(r.x, r.y + r.h - 2., r.w, 2.), c(0xfff1bd));
    }
    center(
        l,
        f,
        label,
        center_pt.x,
        center_pt.y + 6.,
        17.,
        if fill == SUN || fill == MINT {
            INK
        } else {
            0xe3f1f7
        },
    );
}
#[derive(Default)]
pub(in crate::menu) struct Depot {
    defense: bool,
    viewer: Viewer,
    room: Fitting,
    section: usize,
    index: usize,
    msg: String,
}
impl Depot {
    #[cfg(target_arch = "wasm32")]
    pub(in crate::menu) fn showing_guns(&self) -> bool {
        self.section == FIREARMS
    }
    pub(in crate::menu) fn new(defense: bool) -> Self {
        Self {
            defense,
            ..Default::default()
        }
    }
    #[cfg(not(target_arch = "wasm32"))]
    pub(in crate::menu) fn preview(which: usize) -> Self {
        let (section, index) = match which {
            0 => (0, 0),
            1 => (FIREARMS, 0),
            2 => (BLADES, 1),
            _ => (OUTFITS, 0),
        };
        let mut d = Self {
            section,
            index,
            ..Self::new(true)
        };
        if section == OUTFITS {
            let (group, glove, skin, blade) = [
                (0, 9, 1, 7),
                (1, 7, 8, 1),
                (2, 3, 4, 14),
                (1, 5, 6, 1),
                (0, 2, 3, 0),
                (0, 6, 7, 10),
                (1, 9, 10, 7),
                (2, 5, 6, 7),
                (0, 0, 0, 0),
            ][which - 3];
            d.room.group = group;
            let preview = Look { glove, skin, blade };
            d.room.draft = Some(preview);
            d.room.detail = matches!(which, 8 | 9);
            if which == 6 {
                d.room.bill = Some(preview);
            }
        }
        d
    }
    fn len(&self) -> usize {
        match self.section {
            0 => 5,
            BLADES => KNIVES.len(),
            FIREARMS => GUNS.len(),
            _ => 0,
        }
    }
    fn id(&self) -> usize {
        if self.section == FIREARMS {
            gun_at(self.index)
        } else {
            self.index
        }
    }
    fn goto(&mut self, tab: usize) {
        self.viewer.reset();
        self.room.stop();
        self.section = tab;
        self.index = 0;
        self.msg.clear();
    }
    fn item(&mut self, i: usize) {
        self.viewer.reset();
        self.index = i % self.len();
        self.msg.clear();
    }
    fn page(&mut self, forward: bool) {
        let count = self.len().div_ceil(SIZE);
        let page = self.index / SIZE;
        self.item(((page + if forward { 1 } else { count - 1 }) % count) * SIZE);
    }
    pub(in crate::menu) fn update(&mut self, g: &mut Game) -> bool {
        self.handle(
            g,
            InputState {
                local: frame().local(mouse_position().into()),
                click: is_mouse_button_pressed(MouseButton::Left),
                down: is_mouse_button_down(MouseButton::Left),
                wheel: mouse_wheel().1,
                compare: is_key_down(KeyCode::C),
                dt: get_frame_time().min(0.1),
            },
            crate::controls::command_pressed,
        )
    }
    #[cfg(test)]
    fn act(
        &mut self,
        g: &mut Game,
        local: Vec2,
        click: bool,
        down: bool,
        wheel: f32,
        pressed: impl Fn(KeyCode) -> bool,
    ) -> bool {
        self.handle(
            g,
            InputState {
                local,
                click,
                down,
                wheel,
                ..Default::default()
            },
            pressed,
        )
    }
    fn handle(
        &mut self,
        g: &mut Game,
        input: InputState,
        pressed: impl Fn(KeyCode) -> bool,
    ) -> bool {
        use KeyCode::*;
        let InputState {
            local,
            click,
            down,
            wheel,
            ..
        } = input;
        let hit = |r: Rect| click && r.contains(local);
        // A delayed checkpoint write still owns the previous balance. Do not
        // spend it in the shop or fitting room while that write is retried.
        if g.guard.wallet_pending() {
            self.room.bill = None;
            self.msg = "守馆余额尚未保存，请稍后再试".into();
            return pressed(Escape) || pressed(Backspace) || pressed(B) || hit(BACK);
        }
        if self.room.bill.is_some() {
            self.room.act(g, input, &pressed, &mut self.msg);
            return false;
        }
        if pressed(Escape) || pressed(Backspace) || pressed(B) || hit(BACK) {
            return true;
        }
        if matches!(self.section, FIREARMS | BLADES) {
            if hit(Rect::new(515., 217., 494., 156.)) {
                self.viewer.anchor = Some(local.x);
            }
            if !down {
                self.viewer.anchor = None;
            }
            if let Some(old) = self.viewer.anchor {
                self.viewer.anchor = Some(local.x);
                self.viewer.angle =
                    (self.viewer.angle + (local.x - old) * 0.017) % std::f32::consts::TAU;
            } else {
                self.viewer.anchor = None;
            }
        }
        if pressed(Left) || pressed(A) {
            self.goto((self.section + TABS.len() - 1) % TABS.len());
        } else if pressed(Right) || pressed(D) || pressed(Tab) {
            self.goto((self.section + 1) % TABS.len());
        }
        for n in 0..TABS.len() {
            if hit(tab(n)) {
                self.goto(n);
                return false;
            }
        }
        if self.section == OUTFITS {
            self.room.act(g, input, &pressed, &mut self.msg);
            return false;
        }
        if pressed(Up) || pressed(W) {
            self.item(self.index + self.len() - 1);
        }
        if pressed(Down) || pressed(S) {
            self.item(self.index + 1);
        }
        let a = &mut g.store;
        let bank = &mut g.extraction_bank;
        if self.section == 0 {
            for i in 0..2 {
                if hit(toggle(i)) || (self.index == i && pressed(Enter)) {
                    a.enabled[i] = !a.enabled[i];
                    self.index = i;
                    self.msg = if a.enabled[i] && self.defense {
                        "守馆可借用装备"
                    } else if a.enabled[i] {
                        "库存充足时自动携带"
                    } else {
                        "已卸下，装备留在仓库"
                    }
                    .into();
                } else if hit(switch(i)) || (self.index == i && pressed(E)) {
                    let id = a.selected[i];
                    self.goto(FIREARMS);
                    self.index = gun_order().position(|v| v == id).unwrap_or(0);
                    return false;
                }
            }
            for i in 0..3 {
                let focused = self.index == 2 + i;
                if hit(less(i)) || hit(more(i)) || focused && (pressed(Minus) || pressed(Equal)) {
                    self.index = 2 + i;
                    a.adjust(i, hit(more(i)) || pressed(Equal));
                    self.msg = if self.defense {
                        "已调整携带数量。守馆提供基础补给，不扣库存。"
                    } else {
                        "携带数量已调整，出发时按实际库存扣除"
                    }
                    .into();
                }
                if hit(buy_item(i)) || focused && pressed(Enter) {
                    self.index = 2 + i;
                    self.msg = a.buy_supply(i, bank);
                }
            }
            if hit(OPEN) || pressed(O) {
                self.msg = a.unpack()
            }
            if hit(FIT) || pressed(F) {
                self.goto(OUTFITS);
                self.room.draft = None;
                self.room.group = 0;
                return false;
            }
            if hit(KNIFE) {
                self.goto(BLADES);
                self.index = a.blade as usize;
            }
        } else {
            if self.len() > SIZE {
                if hit(PREV) || wheel > 0. || pressed(PageUp) {
                    self.page(false);
                } else if hit(NEXT) || wheel < 0. || pressed(PageDown) {
                    self.page(true);
                }
            }
            let start = self.index / SIZE * SIZE;
            for i in 0..SIZE {
                if start + i < self.len() && hit(line_item(i)) {
                    self.item(start + i);
                }
            }
            let id = self.id();
            if self.section == BLADES {
                if hit(BUY) || pressed(Enter) {
                    self.msg = a.knife(id, bank);
                    self.room.draft = None;
                }
                if hit(EQUIP) || pressed(E) {
                    let mut look = Look::equipped(a);
                    look.blade = id as u8;
                    self.room.draft = Some(look);
                    self.room.group = 1;
                    self.goto(OUTFITS);
                }
            } else if hit(BUY) || pressed(Enter) {
                self.msg = a.buy_gun(id, bank)
            } else if hit(EQUIP) || pressed(E) {
                self.msg = if self.defense && FIELD_GUNS.contains(&id) {
                    a.borrow_gun(id)
                } else {
                    a.equip(id)
                }
            }
        }
        false
    }
    pub(super) fn draw(&self, f: &Font, g: &Game) {
        let l = &frame();
        header(l, f, g, self.section, self.defense);
        if self.section == OUTFITS {
            self.room.draw(l, f, g, &self.msg);
            return;
        }
        if self.section == 0 {
            self.loadout(l, f, g);
        } else {
            self.catalog(l, f, g);
        }
        l.line(pt(25., 589.), pt(1033., 589.), 1., c(0x284957));
        let hint = if !self.msg.is_empty() {
            self.msg.as_str()
        } else if self.defense && matches!(self.section, 0 | FIREARMS) {
            "守馆可免费借用前四把枪，不扣库存。搜打撤需自备枪械和弹药。"
        } else if self.section == 0 {
            "成功撤离带回装备和剩余物资。失败损失带入物品，近战武器永久保留。"
        } else if controls::touch_screen() {
            "点选物品查看详情，拖动预览可旋转。"
        } else if self.section == BLADES {
            "解锁后永久保留，可随时换装。按 3 切刀，F 检视，按住连续检视。"
        } else {
            "购买后自动装备。已有库存按 E 装备，弹药可在「我的仓库」补充。"
        };
        let px = (736. * 36. / text_width(f, hint, 36)).min(17.);
        l.text(
            f,
            hint,
            26.,
            628.,
            px,
            c(if self.msg.is_empty() { PALE } else { MINT }),
        );
        l.text(
            f,
            if controls::touch_screen() {
                "点分类和物品进行选择"
            } else {
                "A / D 分类     W / S 选择"
            },
            799.,
            628.,
            16.,
            c(DIM),
        );
    }
    fn loadout(&self, l: &Layout, f: &Font, g: &Game) {
        let a = &g.store;
        let bag = if self.defense {
            a.defense_bag()
        } else {
            a.bag()
        };
        for (x, s) in [
            (40., "物品"),
            (245., "库存"),
            (380., "本局携带"),
            (520., "换装 / 补给"),
        ] {
            l.text(f, s, x, 176., 15., c(DIM));
        }
        for i in 0..5 {
            let y = 188. + i as f32 * 75.;
            let cy = y + 32.;
            l.rect(
                Rect::new(24., y, 652., 64.),
                c(if i == self.index { 0x1a4354 } else { 0x132839 }),
            );
            if self.index == i {
                l.rect(Rect::new(24., y, 4., 64.), c(MINT));
            }
            if i < 2 {
                let id = a.selected[i];
                l.text(f, &format!("0{}", i + 1), 39., cy + 5., 17., c(MINT));
                l.text(f, GUNS[id].name, 78., cy + 6., 20., WHITE);
                l.text(
                    f,
                    &format!("{} 把", a.guns[id]),
                    245.,
                    cy + 6.,
                    18.,
                    c(PALE),
                );
                let label = if !a.enabled[i] {
                    "已卸下"
                } else if self.defense && bag.guns[i] == Some(id) {
                    "守馆借用"
                } else if a.guns[id] == 0 {
                    "无库存"
                } else if bag.guns[i].is_none() {
                    "缺弹药"
                } else {
                    "携带中"
                };
                button(
                    l,
                    f,
                    toggle(i),
                    label,
                    if bag.guns[i].is_some() {
                        0x236359
                    } else {
                        0x324859
                    },
                );
                button(l, f, switch(i), "换枪 / 购买", 0x28506a);
            } else {
                let k = i - 2;
                let col = if k == 2 { MINT } else { SUN };
                if k == 2 {
                    l.rect(Rect::new(46., cy - 12., 8., 24.), c(col));
                    l.rect(Rect::new(38., cy - 4., 24., 8.), c(col));
                } else {
                    for j in 0..3 {
                        l.rect(Rect::new(39. + j as f32 * 9., cy - 9., 6., 19.), c(col));
                    }
                }
                l.text(f, ITEMS[k], 78., cy - 1., 18., WHITE);
                l.text(
                    f,
                    &format!("每份 ×{}    实带 {}", STEP[k], bag.supplies[k]),
                    78.,
                    cy + 19.,
                    13.,
                    c(if bag.supplies[k] < a.plan[k] {
                        SUN
                    } else {
                        DIM
                    }),
                );
                l.text(f, &a.stock[k].to_string(), 245., cy + 6., 19., c(PALE));
                button(l, f, less(k), "-", 0x2a4d60);
                center(l, f, &a.plan[k].to_string(), 442., cy + 6., 18., 0xffffff);
                button(l, f, more(k), "+", 0x2a4d60);
                button(l, f, buy_item(k), &format!("购买   {}", PRICE[k]), SUN);
            }
        }
        let panel = Rect::new(690., 157., 344., 411.);
        l.rect(panel, c(0x132839));
        let equipped = Look::equipped(a);
        let scene = Rect::new(690., 157., 344., 105.);
        backdrop(l, scene, crate::wardrobe::SKINS[a.skin as usize].colors[0]);
        self.room
            .stage
            .worn(l, Rect::new(845., 158., 184., 104.), equipped, None);
        l.text(f, KNIVES[a.blade as usize], 710., 189., 23., WHITE);
        l.text(
            f,
            &format!("手套   {}", crate::wardrobe::GLOVES[a.glove as usize].name),
            710.,
            219.,
            15.,
            c(PALE),
        );
        l.text(
            f,
            &format!("刀皮   {}", crate::wardrobe::SKINS[a.skin as usize].name),
            710.,
            242.,
            15.,
            c(PALE),
        );
        button(l, f, KNIFE, "选择近战武器", TILE);
        button(l, f, FIT, "外观搭配    F", MINT);
        l.line(pt(721., 369.), pt(1009., 369.), 1., c(0x375563));
        l.text(f, "撤离带回", 721., 401., 20., WHITE);
        l.text(
            f,
            &format!("物资包  {}       稀有包  {}", a.packs[0], a.packs[1]),
            721.,
            439.,
            17.,
            c(SUN),
        );
        button(
            l,
            f,
            OPEN,
            "全部打开    O",
            if a.packs == [0, 0] { TILE } else { MINT },
        );
    }
    fn catalog(&self, l: &Layout, f: &Font, g: &Game) {
        let a = &g.store;
        let knife = self.section == BLADES;
        let start = self.index / SIZE * SIZE;
        let name = |i: usize| if knife { KNIVES[i] } else { GUNS[i].name };
        for i in 0..(self.len() - start).min(SIZE) {
            let item = start + i;
            let id = if knife { item } else { gun_at(item) };
            let r = line_item(i);
            let active = item == self.index;
            let y = r.center().y;
            let on = if knife {
                id == a.blade as usize
            } else {
                let k = slot(id);
                a.enabled[k]
                    && a.selected[k] == id
                    && (self.defense && FIELD_GUNS.contains(&id) || a.guns[id] > 0)
            };
            let fill = if active {
                0x235365
            } else if r.contains(l.local(mouse_position().into())) {
                0x1a4257
            } else {
                0x132839
            };
            l.rect(r, c(fill));
            if active {
                l.rect(Rect::new(r.x, r.y, 4., r.h), c(MINT));
            }
            self.viewer.list.inventory(l, self.section, item, a.skin);
            l.text(f, name(id), r.x + 139., y + 6., 18., WHITE);
            let label = if on {
                "已选".into()
            } else if knife && a.owns(id) {
                "已拥有".into()
            } else if !knife && self.defense && FIELD_GUNS.contains(&id) {
                "免费借用".into()
            } else if !knife && a.guns[id] > 0 {
                format!("库存 {}", a.guns[id])
            } else if knife {
                format!("{}", blade_price(id))
            } else {
                format!("{}", GUNS[id].price)
            };
            right(
                l,
                f,
                &label,
                r.x + r.w - 18.,
                y + 6.,
                16.,
                if on { MINT } else { SUN },
            );
        }
        if self.len() > SIZE {
            button(l, f, PREV, "上一页", TILE);
            button(l, f, NEXT, "下一页", TILE);
            center(
                l,
                f,
                &format!(
                    "{}   /   {}",
                    1 + self.index / SIZE,
                    self.len().div_ceil(SIZE)
                ),
                248.,
                553.,
                17.,
                DIM,
            );
        }
        let id = self.id();
        l.rect(Rect::new(493., 157., 541., 411.), c(0x132839));
        l.text(f, name(id), 519., 204., 30., WHITE);
        let label = if knife {
            "03   永久近战"
        } else if slot(id) == 1 {
            "02   狙击弹"
        } else {
            "01   通用弹"
        };
        l.text(f, label, 847., 199., 17., c(MINT));
        let accent = if knife {
            crate::wardrobe::SKINS[a.skin as usize].colors[0]
        } else {
            GUNS[id].color
        };
        backdrop(l, Rect::new(494., 215., 539., 168.), accent);
        self.viewer.studio.object(
            l,
            knife,
            id,
            if knife { a.skin } else { 0 },
            self.viewer.angle,
        );
        l.text(f, "拖动旋转", 926., 356., 13., c(DIM));
        if knife {
            let desc = match id {
                0 => "短刃   /   两段连击",
                1 => "双柄开合   /   按住 F 连续翻转",
                2 => "龙纹重刃   /   重击",
                7 | 14 => "指环   /   按住 F 连续旋转",
                10 => "双持   /   交替出手",
                _ => "近战收藏   /   永久保留",
            };
            l.text(f, desc, 520., 402., 19., WHITE);
            l.text(
                f,
                &format!("移速  {:.0}%", crate::armory::BLADE_PACE * 100.),
                900.,
                402.,
                16.,
                c(MINT),
            );
            let hint = if id == 0 {
                "左键连击   按住连续攻击     F 检视"
            } else {
                "左键轻击   右键重击     F 检视"
            };
            l.text(f, hint, 520., 437., 16., c(DIM));
            button(l, f, EQUIP, "搭配外观    E", TILE);
            let buy = if a.owns(id) {
                "装备".into()
            } else {
                format!("永久解锁   {}", blade_price(id))
            };
            button(l, f, BUY, &buy, if a.owns(id) { MINT } else { SUN });
        } else {
            let gun = GUNS[id];
            let power = if gun.pellets == 1 {
                format!("{}", gun.damage)
            } else {
                format!("{} × {}", gun.damage, gun.pellets)
            };
            for (i, (title, value)) in [
                ("弹匣", gun.mag.to_string()),
                ("伤害", power),
                ("间隔", format!("{:.2} 秒", gun.interval)),
                (
                    "移速",
                    format!("{:.0}%", crate::armory::gun_pace(id) * 100.),
                ),
                ("库存", a.guns[id].to_string()),
            ]
            .into_iter()
            .enumerate()
            {
                let x = 522. + i as f32 * 99.;
                l.text(f, title, x, 397., 15., c(DIM));
                l.text(f, &value, x, 431., 21., WHITE);
            }
            button(
                l,
                f,
                EQUIP,
                if self.defense && FIELD_GUNS.contains(&id) {
                    "守馆借用    E"
                } else {
                    "装备库存    E"
                },
                if self.defense && FIELD_GUNS.contains(&id) || a.guns[id] > 0 {
                    MINT
                } else {
                    TILE
                },
            );
            let buy = if self.defense {
                format!("买入仓库   {}", gun.price)
            } else {
                format!("购买并装备   {}", gun.price)
            };
            button(l, f, BUY, &buy, SUN);
        }
    }
}

#[derive(Default)]
struct Viewer {
    angle: f32,
    anchor: Option<f32>,
    studio: Studio,
    list: Studio,
}
impl Viewer {
    fn reset(&mut self) {
        self.angle = 0.;
        self.anchor = None;
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn pending_guard_purchases_block_spending_but_allow_leaving() {
        let mut d = Depot::default();
        let mut g = Game {
            extraction_bank: 3000,
            ..Game::default()
        };
        d.goto(FIREARMS);
        g.guard = crate::guard::Guard::pending_purchase(1000);
        let before = (g.store, g.extraction_bank);
        assert!(!d.act(&mut g, BUY.center(), true, true, 0., |_| false));
        assert_eq!((g.store, g.extraction_bank), before);
        assert!(d.act(&mut g, BACK.center(), true, true, 0., |_| false));
    }

    #[test]
    fn click_through_purchase_compare_drag_equip_and_deploy() {
        let mut d = Depot::default();
        let mut g = Game {
            extraction_bank: 3000,
            ..Game::default()
        };
        let click =
            |d: &mut Depot, g: &mut Game, r: Rect| d.act(g, r.center(), true, true, 0., |_| false);
        click(&mut d, &mut g, tab(FIREARMS));
        assert_eq!(d.id(), 23);
        click(&mut d, &mut g, Rect::new(600., 260., 1., 1.));
        d.act(&mut g, pt(715., 260.), false, true, 0., |_| false);
        assert!(d.viewer.angle > 1.);
        click(&mut d, &mut g, BUY);
        assert_eq!(g.extraction_bank, 600);
        assert_eq!(g.store.guns[23], 1);
        click(&mut d, &mut g, NEXT);
        assert_eq!(d.id(), 1);
        click(&mut d, &mut g, PREV);
        assert_eq!(d.id(), 23);
        click(&mut d, &mut g, line_item(1));
        assert_eq!(d.id(), 24);
        click(&mut d, &mut g, BUY);
        assert_eq!(g.extraction_bank, 600);
        click(&mut d, &mut g, tab(BLADES));
        click(&mut d, &mut g, NEXT);
        assert_eq!(d.id(), SIZE);
        click(&mut d, &mut g, PREV);
        click(&mut d, &mut g, line_item(1));
        click(&mut d, &mut g, BUY);
        assert_eq!(g.store.blade, 1);
        click(&mut d, &mut g, tab(0));
        click(&mut d, &mut g, buy_item(2));
        click(&mut d, &mut g, more(2));
        assert_eq!(g.extraction_bank, 440);
        assert_eq!(g.store.bag().supplies[2], 3);
        click(&mut d, &mut g, toggle(1));
        assert_eq!(g.store.bag().guns, [Some(23), None]);
        assert!(click(&mut d, &mut g, BACK));
        g.deploy(0);
        assert_eq!(g.store.stock, [120, 40, 2]);
        assert_eq!(g.store.guns[23], 0);
        assert_eq!(g.raid.gun_id(invasion::FirearmKind::Smg), Some(23));
    }
    #[test]
    fn each_available_gun_has_one_row_and_every_knife_is_reachable() {
        assert_eq!(
            FIELD_GUNS.map(|id| GUNS[id].name),
            ["AK-47", "M4A4", "MP7", "AWP"]
        );
        let mut d = Depot::default();
        d.goto(FIREARMS);
        assert_eq!(d.len(), GUNS.len());
        let mut seen = [false; GUNS.len()];
        for row in 0..d.len() {
            d.item(row);
            assert!(!seen[d.id()]);
            seen[d.id()] = true;
        }
        assert!(seen.into_iter().all(|present| present));
        for (i, id) in FIELD_GUNS.into_iter().enumerate() {
            d.item(i);
            assert_eq!(d.id(), id);
        }
        d.goto(BLADES);
        for _ in 0..4 {
            d.page(true)
        }
        d.item(22);
        assert_eq!(d.id(), 22);
        d.page(true);
        assert_eq!(d.id(), 0);
        assert!(!EQUIP.overlaps(&BUY));
        for i in 0..3 {
            assert!(!less(i).overlaps(&more(i)));
            assert!(!more(i).overlaps(&buy_item(i)));
        }
    }

    #[test]
    fn opening_the_second_rifle_does_not_also_activate_the_sniper_slot() {
        let mut g = Game::default();
        g.store.borrow_gun(24);
        let mut d = Depot::new(true);
        d.act(&mut g, Vec2::ZERO, false, false, 0., |k| k == KeyCode::E);
        assert_eq!(d.section, FIREARMS);
        assert_eq!(d.id(), 24);
    }

    #[test]
    fn guard_can_try_every_gun_without_paying_or_granting_items_to_extraction() {
        let mut g = Game::default();
        g.store.guns.fill(0);
        g.store.stock = [0; 3];
        g.store.plan = [0; 3];
        g.store.enabled = [false; 2];
        let mut d = Depot::new(true);
        for (i, id) in FIELD_GUNS.into_iter().enumerate() {
            let k = slot(id);
            d.goto(0);
            d.act(&mut g, switch(k).center(), true, true, 0., |_| false);
            assert_eq!(d.id(), g.store.selected[k]);
            d.act(&mut g, line_item(i).center(), true, true, 0., |_| false);
            d.act(&mut g, EQUIP.center(), true, true, 0., |_| false);
            assert_eq!(g.store.selected[k], id);
            let before = g.store;
            let preview = g.store.defense_bag();
            assert_eq!(preview.guns[k], Some(id));
            assert_eq!(preview.supplies[k], [120, 20][k]);
            g.deploy_defense(0);
            let weapon = [
                invasion::FirearmKind::Smg,
                invasion::FirearmKind::SniperRifle,
            ][k];
            assert_eq!(g.raid.gun_id(weapon), Some(id));
            g.leave_extraction();
            assert_eq!(g.store.issue(), crate::armory::Bag::default());
            assert_eq!(g.store, before);
            assert_eq!(g.store.guns, [0; GUNS.len()]);
            assert_eq!(g.extraction_bank, 0);
        }
    }
}
