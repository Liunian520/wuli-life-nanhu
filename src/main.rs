#![windows_subsystem = "windows"]
mod appearance;
mod armory;
#[cfg(feature = "frame-benchmark")]
mod benchmark;
mod boxue;
mod central;
mod chase;
mod commute;
mod controls;
mod delivery;
mod ebike;
mod effects;
mod first_person;
mod frame_pacing;
mod geometry;
mod guard;
#[cfg(local_guest)]
mod guest;
mod guide;
mod identity;
mod incident;
mod invasion;
mod journal;
mod lake;
mod landmarks;
mod leaderboard;
mod library;
mod life;
mod light;
mod loading;
mod menu;
#[cfg(local_mj)]
mod mj;
mod music;
mod overlay;
mod packed;
#[cfg(not(target_arch = "wasm32"))]
mod performance;
mod persistence;
mod race;
mod wardrobe;
use persistence::SaveState;
mod residence;
mod scenery;
mod sports;
mod street;
#[cfg(not(target_arch = "wasm32"))]
mod survey;
mod traversal;
mod tutor;
mod update;
mod weather;
mod wildlife;
use weather::Weather;
mod workshop;
mod zhiyuan;
use landmarks::{GATE, STADIUM};
use macroquad::prelude::*;
use std::f32::consts::{PI, TAU};
fn c(n: u32) -> Color {
    Color::from_hex(n)
}
fn shade(n: u32, k: f32) -> Color {
    let a = c(n);
    Color::new(a.r * k, a.g * k, a.b * k, 1.)
}
fn dim_hex(n: u32, k: f32) -> u32 {
    let channel = |shift: u32| (((n >> shift) & 0xff) as f32 * k.clamp(0., 1.)) as u32;
    (channel(16) << 16) | (channel(8) << 8) | channel(0)
}
const INK: u32 = 0x203754;
const PAPER: u32 = 0xe1d9cc;
const GOLD: u32 = 0xffb332;
const STOPS: [(&str, f32, f32); 7] = [
    ("厚德广场", library::CENTER.x, library::SQUARE_Z),
    (
        "南湖图书馆",
        library::CENTER.x,
        library::CENTER.y + library::ARRIVAL,
    ),
    ("博学广场", -12., -147.),
    ("博学主楼", 0., -257.),
    ("雄楚门", GATE.x, GATE.y + 7.),
    ("南湖体育场", STADIUM.x, STADIUM.y - 13.),
    ("卓越门", -7., 721.),
];
fn pt(x: f32, z: f32) -> Vec2 {
    vec2(x, z)
}
fn xyz(p: Vec2, h: f32) -> Vec3 {
    vec3(p.x, h, p.y)
}
fn dir(a: f32) -> Vec2 {
    pt(a.sin(), -a.cos())
}
fn stop(i: usize) -> Vec2 {
    pt(STOPS[i].1, STOPS[i].2)
}
#[derive(Clone, Copy)]
struct Block {
    p: Vec2,
    r: Vec2,
}
impl Block {
    fn hit(self, p: Vec2, r: f32) -> bool {
        let d = (p - self.p).abs() - self.r;
        d.x < r && d.y < r
    }
}
#[derive(Default)]
struct Scene {
    actor_time: f32,
    render_only: bool,
    solids: Option<Vec<traversal::Solid>>,
    contacts_grid: Option<traversal::ContactGrid>,
    actor_view: Option<geometry::ActorView>,
    rotation: Option<(f32, f32, f32)>,
    parts: Vec<Mesh>,
    part_pool: Vec<Mesh>,
    bounds: Vec<(Vec3, Vec3)>,
    walls: Vec<Block>,
    trees: Vec<(Vec2, f32)>,
    roads: Vec<campus::Road>,
    boards: Vec<life::Board>,
    origin: Vec3,
    yaw: f32,
}
impl Scene {
    fn face(&mut self, v: [Vec3; 4], col: Color) {
        self.quad(v, col, 0.);
    }
    #[allow(clippy::too_many_arguments)]
    fn cube(&mut self, x: f32, y: f32, z: f32, w: f32, h: f32, d: f32, n: u32) {
        let p = vec3(x, y, z);
        self.collider(p, vec3(w, h, d));
        let a = Vec3::X * w * 0.5;
        let b = Vec3::Y * h * 0.5;
        let e = Vec3::Z * d * 0.5;
        // Leave the key direction to the current sky. Keep only the
        // distinction between the top, the four sides and the soffit.
        for (o, u, v, k) in [
            (a, e, b, 0.86),
            (-a, e, b, 0.86),
            (e, a, b, 0.86),
            (-e, a, b, 0.86),
            (b, a, e, 1.),
            (-b, a, e, 0.6),
        ] {
            let q = p + o;
            self.quad(
                [q - u - v, q + u - v, q + u + v, q - u + v],
                shade(n, k),
                geometry::surface(n),
            );
        }
    }
    fn floor(&mut self, x: f32, z: f32, w: f32, d: f32, y: f32, n: u32) {
        let p = vec3(x, y, z);
        let a = Vec3::X * w * 0.5;
        let b = Vec3::Z * d * 0.5;
        self.quad(
            [p - a - b, p + a - b, p + a + b, p - a + b],
            c(n),
            geometry::surface(n),
        );
    }
    fn oval(&mut self, x: f32, y: f32, z: f32, w: f32, d: f32, n: u32) {
        let p = vec3(x, y, z);
        // Reuse the 32-segment ring (including the original TAU endpoint)
        // for each contact patch, retaining both triangles and their order.
        let mut rim = geometry::circle(32).map(|(sin, cos)| p + vec3(w * cos, 0., d * sin));
        let mut prev = rim.next().unwrap();
        let kind = geometry::surface(n);
        while let (Some(mid), Some(end)) = (rim.next(), rim.next()) {
            self.quad([p, prev, mid, end], c(n), kind);
            prev = end;
        }
    }
    fn ball(&mut self, p: Vec3, r: Vec3, n: u32) {
        // Reuse the exact tessellation for joints, heads and shadow proxies.
        static SPHERE: std::sync::OnceLock<[[Vec3; 5]; 8]> = std::sync::OnceLock::new();
        let unit = SPHERE.get_or_init(|| {
            std::array::from_fn(|i| {
                std::array::from_fn(|j| {
                    let a = i as f32 * TAU / 7. + j as f32 * 0.35;
                    let b = j as f32 * PI / 4.;
                    vec3(a.cos() * b.sin(), b.cos(), a.sin() * b.sin())
                })
            })
        });
        let points = unit.map(|row| row.map(|q| p + r * q));
        for i in 0..7 {
            for j in 0..4 {
                let v = [
                    points[i][j],
                    points[i + 1][j],
                    points[i + 1][j + 1],
                    points[i][j + 1],
                ];
                let k = 0.77
                    + 0.23
                        * ((v[0] + v[2]) * 0.5 - p)
                            .normalize_or_zero()
                            .dot(vec3(-0.6, 0.75, 0.25));
                // At the north pole v[0] == v[1]. Only the second triangle
                // has area, so use its normal without changing the UVs.
                let color = shade(n, k);
                if j == 0 {
                    let normal = (v[2] - v[0]).cross(v[3] - v[0]).normalize_or_zero();
                    self.emit_quad(v, color, 0., [normal; 4]);
                } else {
                    self.face(v, color);
                }
            }
        }
    }
    fn wall(&mut self, x: f32, z: f32, w: f32, d: f32) {
        if self.render_only {
            return;
        }
        self.walls.push(Block {
            p: pt(x, z),
            r: pt(w, d) * 0.5,
        });
    }
    fn draw(&self) {
        for m in &self.parts {
            draw_mesh(m)
        }
    }
}
mod buildings;
mod campus;
#[cfg(test)]
use campus::world;
mod models;
use models::{Ride, person};
fn clear(w: &[Block], p: Vec2, r: f32) -> bool {
    p.x.abs() + r < 609.5 && p.y.abs() + r < 779.5 && !w.iter().any(|b| b.hit(p, r))
}
fn slide(w: &[Block], mut p: Vec2, d: Vec2, r: f32) -> Vec2 {
    let n = (d.length() / 0.25).ceil().max(1.);
    for _ in 0..n as i32 {
        let x = p + pt(d.x / n, 0.);
        if clear(w, x, r) {
            p = x
        }
        let z = p + pt(0., d.y / n);
        if clear(w, z, r) {
            p = z
        }
    }
    p
}
const START: Vec2 = Vec2::new(-12., -107.);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum VehicleKind {
    Car,
    Bike,
    Scooter,
}
#[derive(Clone, Copy, Debug)]
struct VehicleAction {
    kind: VehicleKind,
    entering: bool,
    timer: f32,
    service: Option<life::Service>,
}
const VEHICLE_ACTION_TIME: f32 = 0.36;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum PlayMode {
    Sightseeing,
    #[default]
    Daily,
    Invasion,
    Race,
}
impl PlayMode {
    fn label(self) -> &'static str {
        match self {
            Self::Sightseeing => "观赏模式",
            Self::Daily => "日常模式",
            Self::Invasion => "奶蛙入侵",
            Self::Race => "武理飞车",
        }
    }
}

struct Game {
    #[cfg(local_guest)]
    guest: Option<guest::Guest>,
    #[cfg(local_mj)]
    mj: Option<mj::Runner>,
    mode: PlayMode,
    extraction_bank: u32,
    store: armory::Armory,
    stash_warning: bool,
    guard: guard::Guard,
    raid: invasion::Raid,
    p: Vec2,
    yaw: f32,
    face: f32,
    chase: chase::Chase,
    first_person: bool,
    atmosphere: u8,
    weather: Weather,
    sky_cycle: Option<weather::Cycle>,
    lite: bool,
    fps_index: u8,
    calm: bool,
    head_pitch: f32,
    zoom: f32,
    pitch: f32,
    bike: bool,
    scooter: bool,
    suspension: street::Suspension,
    props: street::Props,
    wildlife: wildlife::Wildlife,
    motion: traversal::Motion,
    combat_fx: incident::CombatFx,
    library: library::Library,
    practice_spot: usize,
    garden_stop: usize,
    pursuit: Option<incident::Pursuit>,
    // A fresh defense or race never needs a pedestrian simulation.
    crowd: std::cell::LazyCell<incident::Crowd>,
    thrown: Option<incident::Throw>,
    attack_yaw: f32,
    attack_inset: f32,
    vehicle_action: Option<VehicleAction>,
    vehicle_pending: Option<VehicleKind>,
    traffic: life::traffic::Traffic,
    borrowed: Option<life::parking::Bike>,
    health: f32,
    damage_flash: f32,
    downed: f32,
    next_meal: f32,
    weapon: incident::Weapon,
    #[allow(dead_code)]
    stones: u8,
    attack_timer: f32,
    attack_cooldown: f32,
    attack_buffer: f32,
    dodge_timer: f32,
    dodge_cooldown: f32,
    dodge_dir: Vec2,
    driving: bool,
    race: race::Race,
    velocity: Vec2,
    h: f32,
    vy: f32,
    phase: f32,
    visited: u8,
    goal: usize,
    revisit: Option<usize>,
    dorm: Option<usize>,
    path: Vec<Vec2>,
    commuting: bool,
    challenge: Option<commute::Challenge>,
    ride_bests: std::collections::HashMap<(usize, usize), f32>,
    car_path: bool,
    toast: String,
    ttl: f32,
    map: bool,
    directory: bool,
    parcels: u8,
    journal: journal::Journal,
    stamps: u32,
    deliveries: delivery::Deliveries,
    bird: bool,
    elapsed: f32,
    best_trial: Option<f32>,
    trial: bool,
    time: f32,
    look: appearance::Look,
    pub(crate) lb: leaderboard::LeaderboardClient,
    pub(crate) lb_invasion_submitted: bool,
}
impl Default for Game {
    fn default() -> Self {
        Self {
            #[cfg(local_guest)]
            guest: None,
            #[cfg(local_mj)]
            mj: None,
            mode: PlayMode::default(),
            extraction_bank: 0,
            store: Default::default(),
            stash_warning: cfg!(target_arch = "wasm32"),
            guard: Default::default(),
            raid: Default::default(),
            p: START,
            yaw: 0.,
            face: 0.,
            chase: Default::default(),
            first_person: false,
            atmosphere: 0,
            weather: Weather::Clear,
            sky_cycle: None,
            lite: false,
            fps_index: 0,
            calm: false,
            head_pitch: 0.,
            zoom: 4.9,
            pitch: -0.038,
            bike: false,
            scooter: false,
            suspension: Default::default(),
            props: Default::default(),
            wildlife: Default::default(),
            motion: Default::default(),
            combat_fx: Default::default(),
            library: Default::default(),
            practice_spot: 0,
            garden_stop: 0,
            pursuit: None,
            crowd: Default::default(),
            thrown: None,
            attack_yaw: 0.,
            attack_inset: 0.,
            vehicle_action: None,
            vehicle_pending: None,
            traffic: Default::default(),
            borrowed: None,
            health: 100.,
            damage_flash: 0.,
            downed: 0.,
            next_meal: 0.,
            weapon: incident::Weapon::default(),
            stones: 6,
            attack_timer: 0.,
            attack_cooldown: 0.,
            attack_buffer: 0.,
            dodge_timer: 0.,
            dodge_cooldown: 0.,
            dodge_dir: Vec2::ZERO,
            driving: false,
            race: Default::default(),
            velocity: Vec2::ZERO,
            h: 0.,
            vy: 0.,
            phase: 0.,
            visited: 0,
            goal: 2,
            revisit: None,
            dorm: None,
            path: vec![],
            commuting: false,
            challenge: None,
            ride_bests: Default::default(),
            car_path: false,
            toast: String::new(),
            ttl: 0.,
            map: false,
            directory: false,
            parcels: 0,
            journal: Default::default(),
            stamps: 0,
            deliveries: Default::default(),
            bird: false,
            elapsed: 0.,
            best_trial: None,
            trial: false,
            time: 0.,
            look: Default::default(),
            lb: Default::default(),
            lb_invasion_submitted: false,
        }
    }
}
impl Game {
    fn switch_sky(&mut self, weather: bool) {
        self.change_sky(weather, false);
        let msg = if weather {
            match self.weather {
                Weather::Clear => "天气  /  晴天 (F8)",
                Weather::Overcast => "天气  /  阴天 (F8)",
                Weather::Rain => "天气  /  雨天 (F8)",
            }
        } else {
            match self.atmosphere {
                2 => "时段  /  清晨 (Shift+F4)",
                3 => "时段  /  正午 (Shift+F4)",
                1 => "时段  /  午后 (Shift+F4)",
                _ => "时段  /  黄昏 (Shift+F4)",
            }
        };
        if self.mode == PlayMode::Invasion {
            self.raid.tell(msg);
        } else {
            self.say(msg.into());
        }
    }
    fn sightseeing(&self) -> bool {
        self.mode == PlayMode::Sightseeing
    }
    fn firearms_mode(&self) -> bool {
        self.mode == PlayMode::Invasion
    }
    fn has_firearm_rig(&self) -> bool {
        self.firearms_mode() && (self.raid.has_equipped_firearm() || self.raid.blade_active())
    }

    fn event_active(&self) -> bool {
        self.downed > 0. || self.fell() || self.pursuit.as_ref().is_some_and(|p| p.caught > 0.)
    }
    // A library sortie owns its actors from insertion through the results screen.
    // defending() covers only one of the two missions in the library menu.
    // Borrowable bikes, the garrison and shuttles have their own lifetimes.
    fn campus_npcs(&self) -> bool {
        !self.race.active && !self.raid.extracting()
    }

    fn reset_round(&mut self, trial: bool) {
        let free = self.chase.free;
        let records = self.journal.records;
        let lb = std::mem::take(&mut self.lb);
        *self = Self {
            mode: self.mode,
            look: self.look,
            trial,
            atmosphere: self.atmosphere,
            weather: self.weather,
            sky_cycle: self.sky_cycle,
            bike: trial,
            extraction_bank: self.extraction_bank,
            store: self.store,
            stash_warning: self.stash_warning,
            guard: std::mem::take(&mut self.guard),
            first_person: self.roam_view(),
            lite: self.lite,
            fps_index: self.fps_index,
            calm: self.calm,
            best_trial: self.best_trial,
            ride_bests: std::mem::take(&mut self.ride_bests),
            race: self.race.between_rounds(),
            lb,

            ..Self::default()
        };
        self.chase.free = free;
        self.journal.records = records;
        if trial {
            self.pitch = 0.22;
            self.goal = self.nearest_stop();
            self.lb.begin_run(leaderboard::BoardKey::CampusTrial);
        }
    }
    fn can_travel(&self) -> bool {
        !self.raid.extracting()
            && (self.mode != PlayMode::Invasion || !self.raid.finished())
            && !self.event_active()
            && self.pursuit.is_none()
            && !self.motion.crash.knocked()
            && !self.vehicle_action_active()
            && self.attack_timer <= 0.
            && self.dodge_timer <= 0.
            && self.thrown.is_none()
    }
    fn select_stop(&mut self, i: usize) {
        self.clear_activity();
        self.deliveries.tracking = None;
        self.dorm = None;
        if self.visited & (1 << i) == 0 {
            self.goal = i;
        } else if !self.trial {
            self.revisit = Some(i);
        }
    }
    fn target_stop(&self) -> usize {
        self.journal
            .workshop
            .target()
            .unwrap_or_else(|| self.revisit.unwrap_or(self.goal))
    }
    fn nearest_stop(&self) -> usize {
        (0..STOPS.len())
            .filter(|i| self.visited & (1 << i) == 0)
            .min_by(|&a, &b| {
                self.p
                    .distance_squared(stop(a))
                    .total_cmp(&self.p.distance_squared(stop(b)))
            })
            .unwrap_or(self.goal)
    }
    fn down_reason(&self) -> &'static str {
        if self.motion.dive.drowned() {
            "溺亡，生命耗尽"
        } else if self.motion.crash.fatal {
            "碰撞，生命耗尽"
        } else if self.fell() {
            "高处落地，生命耗尽"
        } else {
            "生命耗尽"
        }
    }
    fn step_ending(&mut self, dt: f32, restart: bool) -> bool {
        let timer = if self.downed > 0. {
            &mut self.downed
        } else if let Some(p) = self.pursuit.as_mut().filter(|p| p.caught > 0.) {
            &mut p.caught
        } else {
            return false;
        };
        if *timer >= incident::AUTO_RESTART || (restart && *timer >= incident::RESTART_READY) {
            #[cfg(target_arch = "wasm32")]
            controls::nanhu_touch(0);
            self.reset_round(false);
        } else {
            *timer += dt;
        }
        true
    }
    fn say(&mut self, s: String) {
        self.toast = s;
        self.ttl = 2.6;
    }
    fn current_vehicle(&self) -> Option<VehicleKind> {
        if self.driving {
            Some(VehicleKind::Car)
        } else if self.bike {
            Some(if self.scooter {
                VehicleKind::Scooter
            } else {
                VehicleKind::Bike
            })
        } else {
            None
        }
    }
    fn vehicle_action_active(&self) -> bool {
        self.vehicle_action.is_some()
    }
    pub(crate) fn vehicle_action_pose(&self) -> Option<traversal::Pose> {
        self.vehicle_action
            .map(|a| traversal::Pose::vehicle_mount(a.timer / VEHICLE_ACTION_TIME, a.entering))
    }
    fn vehicle_action_progress(&self) -> Option<f32> {
        self.vehicle_action
            .map(|a| (a.timer / VEHICLE_ACTION_TIME).clamp(0., 1.))
    }
    fn request_vehicle(&mut self, kind: VehicleKind, scene: &Scene) {
        if self.vehicle_action_active() || self.event_active() || self.motion.crash.knocked() {
            return;
        }
        let current = self.current_vehicle();
        if self.running() {
            let msg = "约跑中请步行，F2 可结束约跑";
            self.say(msg.into());
            if self.mode == PlayMode::Invasion {
                self.raid.tell(msg);
            }
            return;
        }
        if current == Some(kind) {
            self.begin_vehicle_action(kind, false);
            self.say("正在下车".into());
            if self.mode == PlayMode::Invasion {
                self.raid.tell("正在下车");
            }
        } else if !self.vehicle_room(scene, kind == VehicleKind::Car)
            || !self.traffic_room(kind == VehicleKind::Car, None)
        {
            let msg = "请移到空旷处再召唤载具";
            self.say(msg.into());
            if self.mode == PlayMode::Invasion {
                self.raid.tell(msg);
            }
        } else if let Some(old) = current {
            self.begin_vehicle_action(old, false);
            self.vehicle_pending = Some(kind);
            self.say("正在换车".into());
            if self.mode == PlayMode::Invasion {
                self.raid.tell("正在换车");
            }
        } else {
            self.begin_vehicle_action(kind, true);
            let msg = match kind {
                VehicleKind::Car => "正在召唤汽车（C 下车）",
                VehicleKind::Bike => "正在召唤电动自行车（F 下车）",
                VehicleKind::Scooter => "正在召唤滑板车（X 下车）",
            };
            self.say(msg.into());
            if self.mode == PlayMode::Invasion {
                self.raid.tell(msg);
            }
        }
    }
    fn begin_vehicle_action(&mut self, kind: VehicleKind, entering: bool) {
        if entering && (kind == VehicleKind::Car || self.eye_view()) {
            // Use the heading checked for clearance throughout the mount.
            self.face = self.yaw;
        }
        if entering {
            self.borrowed = None;
        }
        self.vehicle_action = Some(VehicleAction {
            kind,
            entering,
            timer: 0.,
            service: None,
        });
        self.velocity = Vec2::ZERO;
        self.attack_timer = 0.;
        self.attack_buffer = 0.;
        self.thrown = None;
        self.dodge_timer = 0.;
        self.vehicle_pending = None;
    }
    #[allow(dead_code)]
    pub(crate) fn step_vehicle_action(&mut self, dt: f32) -> bool {
        self.step_vehicle_action_with_cancel(dt, false)
    }
    fn step_vehicle_action_with_cancel(&mut self, dt: f32, want_cancel: bool) -> bool {
        let Some(mut action) = self.vehicle_action else {
            return false;
        };
        action.timer += dt;
        // Allow snappy early cancel of the final settle frames once the character is aboard/alighted.
        let can_cancel = want_cancel
            && self.vehicle_pending.is_none()
            && action.service.is_none()
            && action.timer >= VEHICLE_ACTION_TIME * 0.68;
        if action.timer < VEHICLE_ACTION_TIME && !can_cancel {
            self.vehicle_action = Some(action);
            self.velocity = Vec2::ZERO;
            return true;
        }
        if action.entering {
            self.driving = action.kind == VehicleKind::Car;
            self.bike = matches!(action.kind, VehicleKind::Bike | VehicleKind::Scooter);
            self.scooter = action.kind == VehicleKind::Scooter;
            self.suspension = Default::default();
        } else {
            self.park_vehicle();
            self.h = traversal::vehicle_ground(self.p);
        }
        self.vehicle_action = None;
        if let Some(service) = action.service {
            if self.nearby() == Some(service) {
                self.interact();
            }
            return true;
        }
        if let Some(next) = self.vehicle_pending.take() {
            self.begin_vehicle_action(next, true);
            return true;
        }
        false
    }
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) fn demo_vehicle_action(&mut self, kind: VehicleKind, entering: bool) {
        self.begin_vehicle_action(kind, entering);
    }
    fn tick(&mut self, dt: f32, scene: &Scene, input: &controls::Controls) {
        // Fade once per frame, before racing can return or run multiple physics steps.
        self.damage_flash = (self.damage_flash - dt).max(0.);
        if self.race.active {
            self.tick_race(dt, scene, input);
            return;
        }
        if self.step_fall(dt) {
            return;
        }
        if self.raid.dropping() {
            let skip = is_key_pressed(KeyCode::Space)
                || crate::controls::command_pressed(KeyCode::Enter)
                || (controls::touch_screen() && input.attack_pressed());
            self.step_insertion(dt, scene, skip);
            return;
        }
        if self.mode == PlayMode::Invasion
            && self.raid.finished()
            && self.raid.restart_ready()
            && (crate::controls::command_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::R))
        {
            if self.raid.extracting() && self.guard.wallet_pending() {
                return;
            }
            if self.raid.defending() {
                self.start_guard(self.raid.drop_index(), self.guard.relaxed);
            } else if self.raid.extracting() {
                self.deploy(self.raid.drop_index());
            } else {
                self.start_invasion(self.raid.major_id());
            }
            return;
        }
        if (self.raid.extracting() || self.fell()) && self.raid.finished() {
            self.raid.step_result(dt);
            return;
        }
        self.combat_fx.step(dt);
        if self.step_ending(dt, crate::controls::command_pressed(KeyCode::Enter)) {
            return;
        }
        let start = life::traffic::Frame::capture(self);
        let prev_h = self.h;
        let grounded = self.motion.grounded;
        if self.raid.defending() && self.shuttle_input(dt, input) {
            let boarding = self.raid.shuttle_boarding();
            self.step_mode(dt, scene, input);
            // A stop may be destroyed, or planning may begin while still seated.
            if !self.raid.driving_cart() {
                self.leave_shuttle(scene, boarding);
                self.velocity = Vec2::ZERO;
                self.suspension = Default::default();
                self.race.reset_handling();
            }
            return;
        }
        self.update_player(dt, scene, input);
        self.step_dive(
            dt,
            input.down(KeyCode::J)
                || input.down(KeyCode::LeftControl)
                || input.down(KeyCode::RightControl),
            input.down(KeyCode::Space),
        );
        if self.fell() {
            return;
        }
        if !self.raid.extracting() {
            self.step_workshop(dt);
            #[cfg(local_guest)]
            self.update_guest(scene, dt);
            #[cfg(local_mj)]
            self.update_mj(scene, dt);
        }
        let step = self.h - prev_h;
        self.chase.step_height(
            step,
            grounded && self.motion.grounded && !self.bike && !self.driving,
            dt,
        );
        self.chase.boom = if self.bird || self.eye_view() || self.wildlife.watching {
            None
        } else {
            Some(self.orbit_camera(&scene.walls, dt).1)
        };
        self.step_mode(dt, scene, input);
        self.step_traffic(scene, start, dt);
    }
    fn step_mode(&mut self, dt: f32, scene: &Scene, input: &controls::Controls) {
        if self.mode == PlayMode::Invasion {
            self.step_invasion_skills(dt, scene, input);
            if self.raid.extracting() {
                self.settle_bag();
            } else if self.raid.won() && !self.lb_invasion_submitted {
                self.lb_invasion_submitted = true;
                let (grade, score, integrity_pct) = self.raid.victory_grade();
                let dur_ms = self.raid.fight_duration_ms();
                let major = invasion::majors::MAJORS[self.raid.major_id()].name;
                self.lb.submit_invasion(
                    score,
                    dur_ms,
                    grade,
                    major,
                    integrity_pct,
                    self.raid.mini_frogs_defeated(),
                    self.raid.students_rescued(),
                );
            }
        } else if !self.event_active() {
            // Mounting, dismounting and driving must never pause a live pursuit.
            self.pursuit_step(dt, &scene.walls);
        }
    }
    fn set_combat_crouch(&mut self, held: bool) {
        if held != (self.motion.stance == traversal::Stance::Squat) {
            // Reuse the usual headroom check and retry on leaving low cover.
            self.change_stance(traversal::Stance::Squat);
        }
    }
    fn update_player(&mut self, dt: f32, scene: &Scene, input: &controls::Controls) {
        let invasion = self.mode == PlayMode::Invasion;
        let w = &scene.walls;
        self.motion.crash.step(dt);
        self.props.step(dt);
        if !self.library.open && self.library.slide > 0. && self.in_doorway() {
            self.library.open = true;
        }
        self.library.step(dt);
        self.time += dt;
        self.advance_sky(dt, false);
        self.ttl -= dt;
        if self.trial && self.visited != 127 {
            self.elapsed += dt;
        }
        // Sense nearby barriers before resolving hits, including newly opened doors.
        let sensed_at = self.p;
        self.nearby_solids(scene);
        // Ordinary pedestrian routes and animal poses follow self.time.
        if invasion || !self.sightseeing() {
            self.step_people(dt, scene);
        }
        if self.downed > 0. {
            return;
        }
        if self.motion.crash.knocked() {
            // Leave gravity, wall sliding, traffic, pursuit and the raid clock active.
            self.velocity *= (-6.2 * dt).exp();
            self.foot_step_with_input(dt, false, false, Vec2::ZERO);
            return;
        }
        self.advance_attack(dt, w);
        self.attack_cooldown = (self.attack_cooldown - dt).max(0.);
        self.attack_buffer = (self.attack_buffer - dt).max(0.);
        self.dodge_cooldown = (self.dodge_cooldown
            - dt * if invasion {
                self.raid.difficulty.dodge_cd_rate()
                    * if self.raid.career_dash_active() {
                        2.
                    } else {
                        1.
                    }
            } else {
                1.
            })
        .max(0.);
        if !self.sightseeing()
            && !invasion
            && let Some((at, amount)) =
                self.wildlife
                    .step(dt, self.time, self.p, self.velocity.length(), w)
            && self.can_reach_attacker(at, w)
        {
            self.take_hit(at, amount);
            self.say("动物被激怒了，正在反击".into());
        }
        if is_key_pressed(KeyCode::F1) && !self.event_active() {
            self.toggle_view();
        }
        let lighting = is_key_pressed(KeyCode::F4)
            && (invasion || input.down(KeyCode::LeftShift) || input.down(KeyCode::RightShift));
        if lighting {
            self.switch_sky(false);
        }
        if is_key_pressed(KeyCode::F8) {
            self.switch_sky(true);
        }
        let early_cancel = input.down(KeyCode::W)
            || input.down(KeyCode::S)
            || input.down(KeyCode::A)
            || input.down(KeyCode::D)
            || is_key_pressed(KeyCode::Space)
            || is_mouse_button_down(MouseButton::Left);
        if self.downed > 0.
            || self.step_vehicle_action_with_cancel(dt, early_cancel)
            || (!self.raid.extracting() && !lighting && self.ride_shortcut(w))
            || self.observe_input(input, dt)
        {
            return;
        }
        let key = |k| input.down(k) as u8 as f32;
        if (!self.raid.extracting() || self.bike)
            && (!invasion || !self.raid.finished())
            && let Some((_, kind)) = [
                (KeyCode::C, VehicleKind::Car),
                (KeyCode::F, VehicleKind::Bike),
                (KeyCode::X, VehicleKind::Scooter),
            ]
            .into_iter()
            .find(|(k, _)| is_key_pressed(*k) && (!self.raid.extracting() || *k == KeyCode::F))
        {
            self.request_vehicle(kind, scene);
            if invasion && (self.vehicle_action_active() || self.bike || self.driving) {
                self.raid.clear_ads();
            }
            if self.vehicle_action_active() {
                return;
            }
        }
        if !self.sightseeing()
            && !invasion
            && !self.has_firearm_rig()
            && !self.bike
            && !self.driving
            && self.attack_timer <= 0.
            && is_key_pressed(KeyCode::Tab)
        {
            self.weapon = self.weapon.next();
            self.say(if self.weapon == incident::Weapon::Stone {
                "已切换到石子（无限）".into()
            } else {
                format!("已切换到{}", self.weapon.label())
            });
        }
        let allow_digit_travel = true;
        if !invasion
            && allow_digit_travel
            && self.pursuit.is_none()
            && let Some(i) = guide::shortcut()
        {
            self.visit(i, true);
        }
        if self.pursuit.is_none() && is_key_pressed(KeyCode::O) {
            self.visit_garden();
        }
        if !invasion && self.pursuit.is_none() && is_key_pressed(KeyCode::I) {
            self.practice();
        }
        if !invasion && crate::controls::command_pressed(KeyCode::Enter) {
            self.toggle_delivery();
        }
        if is_key_pressed(KeyCode::G) {
            self.campus_action(scene);
            if self.vehicle_action_active() {
                return;
            }
        }
        if self.pursuit.is_none() && is_key_pressed(KeyCode::Z) {
            self.visit_zhiyuan();
        }
        // R belongs to the active weapon throughout combat, including reload
        // and bolt animations. Keep the campus reset on a separate key.
        let reset =
            self.can_travel() && is_key_pressed(if invasion { KeyCode::Home } else { KeyCode::R });
        if reset {
            self.return_to_start();
        }
        if !invasion
            && !self.has_firearm_rig()
            && self.pursuit.is_none()
            && is_key_pressed(KeyCode::T)
        {
            let race = !self.trial;
            self.reset_round(race);
            self.say(
                if race {
                    "计时出发   /   集齐七处地标"
                } else {
                    self.mode.label()
                }
                .into(),
            );
        }
        if self.pursuit.is_none()
            && self.attack_timer <= 0.
            && self.thrown.is_none()
            && !self.raid.extracting()
            && is_key_pressed(KeyCode::B)
        {
            self.bird = !self.bird;
            if self.bird && invasion {
                self.raid.clear_ads();
            }
            self.chase.reset();
        }
        if is_key_pressed(KeyCode::Y) {
            self.chase.free = !self.chase.free;
            self.chase.reset();
            self.say(
                if self.chase.free {
                    "自由视角   /   Y"
                } else {
                    "自动视角   /   Y"
                }
                .into(),
            );
        }
        let mouse = if reset { Vec2::ZERO } else { input.mouse };
        let armed = self.has_firearm_rig()
            && !self.bird
            && !self.driving
            && !self.bike
            && !self.vehicle_action_active();
        let peek_ads = armed && self.raid.ads_toggled && (!invasion || self.raid.extracting());
        if armed && is_key_pressed(KeyCode::F5) {
            self.raid.laser = !self.raid.laser;
        }
        let lean = if armed {
            let right = input.down(KeyCode::Period) || (peek_ads && input.down(KeyCode::E));
            let left = input.down(KeyCode::Comma) || (peek_ads && input.down(KeyCode::Q));
            right as u8 as f32 - left as u8 as f32
        } else {
            0.
        };
        self.update_lean(lean, dt, w);
        let eq = if invasion || peek_ads {
            0.
        } else {
            key(KeyCode::E) - key(KeyCode::Q)
        };
        let first = self.eye_view();
        let sens_scale = if self.firearms_mode() {
            self.raid.ads_sensitivity_scale(first)
        } else {
            1.
        };
        let look = ((key(KeyCode::Right) - key(KeyCode::Left) + eq) * dt * 2.2 + mouse.x * 0.00198)
            * sens_scale;
        self.yaw += look;
        self.chase.step_turn(
            if first && !self.bike && !self.driving {
                look
            } else {
                0.
            },
            dt,
        );
        let keys = pt(
            key(KeyCode::D) - key(KeyCode::A),
            key(KeyCode::W) - key(KeyCode::S),
        );
        if !invasion && !self.has_firearm_rig() && !self.motion.dive.submerged() {
            if input.attack_pressed() {
                self.attack_buffer = 0.16;
            }
            if self.attack_buffer > 0. && self.attack_cooldown <= 0. && self.dodge_timer <= 0. {
                self.attack_buffer = 0.;
                self.start_attack();
            }
        }
        let space = !self.can_dive() && is_key_pressed(KeyCode::Space);
        let can_dodge_cancel =
            self.attack_timer <= incident::SWING_TIME * (1. - self.weapon.impact());
        let dodge = !self.raid.extracting()
            && (self.pursuit.is_some() || invasion)
            && keys.x != 0.
            && !self.bike
            && !self.driving
            && can_dodge_cancel;
        let jump = space && !dodge && self.dodge_timer <= 0. && self.attack_timer <= 0.;
        if space && dodge {
            self.attack_timer = 0.;
            self.start_dodge(keys.x);
        }
        let tactical_guns = self.mode == PlayMode::Invasion;
        let on_foot_invasion = tactical_guns
            && !self.bike
            && !self.driving
            && !self.bird
            && !self.motion.dive.submerged()
            && !self.raid.finished();
        let wheel_y = mouse_wheel().1.clamp(-1., 1.);
        if !on_foot_invasion && tactical_guns {
            self.raid.clear_ads();
        }
        if on_foot_invasion {
            if self.raid.blade_active() {
                self.raid.clear_ads();
            } else if self.raid.extracting() && !controls::touch_screen() {
                self.raid.ads_toggled = is_mouse_button_down(MouseButton::Right);
            } else if is_mouse_button_pressed(MouseButton::Right) {
                self.raid.toggle_ads();
            }
            if !self.raid.extracting()
                && !self.raid.blade_active()
                && (is_key_pressed(KeyCode::T) || is_mouse_button_pressed(MouseButton::Middle))
            {
                self.raid.toggle_ir_scope();
            }
            if self.raid.ir_active() && wheel_y.abs() > 0.05 {
                self.raid.adjust_ir_zoom(wheel_y);
            }
        }
        let aiming_ads = on_foot_invasion
            && self.raid.ads_toggled
            && (!self.raid.extracting() || self.raid.aim_available());
        let freelook = is_mouse_button_down(MouseButton::Right) && !on_foot_invasion;
        let manual = freelook
            || aiming_ads
            || mouse.length_squared() > 0.04
            || look.abs() > 0.0002
            || input.down(KeyCode::Up)
            || input.down(KeyCode::Down);
        let camera_relative =
            (first || self.has_firearm_rig() || aiming_ads || self.raid.extracting())
                && !self.bike
                && !self.driving;
        let d = if self.bird || camera_relative {
            dir(self.yaw) * keys.y + dir(self.yaw).perp() * keys.x
        } else {
            self.chase
                .direction(keys, self.yaw, if freelook { 0. } else { look }, manual, dt)
        };
        let tilt =
            ((key(KeyCode::Down) - key(KeyCode::Up)) * dt * 1.65 + mouse.y * 0.00198) * sens_scale;
        if first {
            self.head_pitch = (self.head_pitch + tilt).clamp(-1.35, 1.18);
        } else {
            self.pitch =
                (self.pitch + tilt).clamp(if self.firearms_mode() { -0.82 } else { -0.57 }, 1.24);
            if !(self.raid.extracting() || on_foot_invasion && self.raid.field_weapons()) {
                self.zoom = (self.zoom - wheel_y * 0.55).clamp(3., 14.);
            }
        }
        if self.p != sensed_at
            || self.motion.solids.is_empty() && (reset || is_key_pressed(KeyCode::T))
        {
            self.nearby_solids(scene);
        }
        if !self.can_dive() && self.raid.extracting() && !self.bike {
            // Ctrl+W is reserved by desktop browsers. C is free on foot in
            // library combat, where car shortcuts are disabled.
            self.set_combat_crouch(input.down(KeyCode::C) || input.combat_crouch());
        } else if !self.can_dive() && !self.bike && !self.driving {
            for (k, pose) in [
                (KeyCode::J, traversal::Stance::Squat),
                (KeyCode::N, traversal::Stance::Crawl),
            ] {
                if is_key_pressed(k) {
                    self.change_stance(pose);
                }
            }
        }
        let last_face = self.face;
        self.suspension.drive = Vec2::ZERO;
        if self.driving {
            self.suspension.cabin_steer +=
                (keys.x - self.suspension.cabin_steer) * (1. - (-10. * dt).exp());
            let gas = keys.y;
            let brake = input.down(KeyCode::Space);
            let v = self.velocity.dot(dir(self.face));
            let turn = keys.x * if invasion { 2.25 } else { 1.95 } * (v / 4.).clamp(-1., 1.) * dt;
            self.face += turn;
            let target = if brake {
                0.
            } else if gas < 0. {
                if invasion { -12. } else { -8. }
            } else {
                gas * if invasion { 36. } else { 23. }
            };
            let accel = if brake {
                if invasion { 44. } else { 33. }
            } else if v * gas < 0. {
                if invasion { 30. } else { 21. }
            } else if gas == 0. {
                if invasion { 6. } else { 5. }
            } else if invasion {
                18.5
            } else {
                10.
            };
            let traction = (1. - self.motion.water / 0.72).clamp(0., 1.);
            let next = v + (target - v).clamp(-accel * dt, accel * dt) * traction;
            self.velocity = dir(self.face) * next;
            if !brake && gas * next > 0. {
                self.suspension.drive = dir(self.face) * (gas * accel * traction);
            }
        } else if self.bike {
            let brake = input.down(KeyCode::Space) || (first && keys.y < 0.);
            let drive = if !self.scooter && input.down(KeyCode::J) {
                street::Drive::Slow
            } else if input.down(KeyCode::LeftShift) {
                street::Drive::Boost
            } else {
                street::Drive::Normal
            };
            let road = campus::on_road(scene, self.p);
            if self.motion.water < 0.72 {
                if first {
                    self.steer_bike(keys, drive, brake, road, dt);
                } else {
                    self.ride(d, drive, brake, road, dt);
                }
            } else {
                self.suspension
                    .rider_input(0., brake, self.velocity.length(), dt);
            }
        } else {
            // Ease out of a run while planting the leading foot for a strike.
            let boost = if invasion {
                1.0 + (self.raid.style_rank_mult() - 1.0) * 0.6
            } else {
                1.0
            };
            let ads_move = if self.firearms_mode() {
                self.raid.ads_move_scale()
            } else {
                1.0
            };
            let terrain_speed = if invasion {
                self.raid.terrain_speed_mult()
            } else {
                1.0
            };
            let combat_pace = if invasion { 1.24 } else { 1.0 };
            let sprint = input.down(KeyCode::LeftShift) && !(self.raid.extracting() && aiming_ads);
            let speed = self.motion.speed(sprint)
                * self.raid.carry_pace()
                * boost
                * combat_pace
                * terrain_speed
                * ads_move
                * if invasion {
                    1.0
                } else {
                    1. - 0.84 * self.attack_weight()
                };
            self.velocity = if self.raid.extracting() {
                chase::fps_velocity(self.velocity, d, speed, self.motion.grounded, dt)
            } else {
                chase::walk_velocity(self.velocity, d, speed, dt)
            };
        }
        if first && !self.bike && !self.driving {
            self.face = self.yaw;
        } else if !first
            && !self.bike
            && !self.driving
            && self.firearms_mode()
            && (aiming_ads
                || self.raid.has_equipped_firearm()
                || (invasion && self.raid.wants_face_boss(input.firing() && !self.bird)))
            && self.dodge_timer <= 0.
        {
            if aiming_ads || self.raid.has_equipped_firearm() {
                // Aim freely along camera heading when aiming down sights or holding firearms.
                let angle = self.yaw - self.face;
                self.face += angle.sin().atan2(angle.cos()) * (1. - (-18. * dt).exp());
            } else if invasion && self.p.distance(self.raid.frog_pos()) < 130.0 {
                let to_boss = self.raid.frog_pos() - self.p;
                if to_boss.length_squared() > 0.1 {
                    let angle = to_boss.x.atan2(-to_boss.y) - self.face;
                    self.face += angle.sin().atan2(angle.cos()) * (1. - (-13. * dt).exp());
                }
            }
        } else if !(self.driving || first && self.bike)
            && self.velocity.length() > 0.2
            && self.dodge_timer <= 0.
            && self.attack_timer <= 0.
        {
            let angle = self.velocity.x.atan2(-self.velocity.y) - self.face;
            // Let the shoulders and planted foot catch up over a few
            // frames instead of snapping the whole body to the new run
            // direction.
            self.face += angle.sin().atan2(angle.cos()) * (1. - (-11. * dt).exp());
        }
        if self.bike || self.driving {
            self.limit_vehicle_turn(last_face);
            let turn = self.face - last_face;
            if self.bike {
                self.suspension.bank(turn, self.velocity.length(), dt);
            }
            if first {
                self.yaw += turn;
            }
        }
        if !self.bird && !camera_relative && self.attack_timer <= 0. {
            self.chase
                .follow(&mut self.yaw, self.face, self.velocity.length(), dt);
        }
        if !self.bike && !self.driving {
            self.check_turn(last_face);
            self.foot_step_with_input(
                dt,
                jump,
                !dodge
                    && self.dodge_timer <= 0.
                    && self.attack_timer <= 0.
                    && input.down(KeyCode::Space),
                d,
            );
            if !self.fell() {
                self.check_in();
            }
            return;
        }
        let old = self.p;
        self.vehicle_step(dt);
        if self.p.abs().max_element() > 1599. {
            self.p = START;
            self.reset_motion();
            self.suspension = Default::default();
            return;
        }
        self.road_step(old, dt, w);
        self.score_ride(old, dt);
        self.phase += self.p.distance(old)
            * if self.velocity.length() < 5. {
                3.
            } else {
                1.85
            };
        self.check_in();
    }
    fn preview_chase_step(&mut self, scene: &Scene) {
        let dt = 1. / 60.;
        if !self.step_ending(dt, false) {
            self.time += dt;
            self.motion.fx.tick(dt);
            self.step_people(dt, scene);
            self.pursuit_step(dt, &scene.walls);
        }
    }
    fn road_step(&mut self, old: Vec2, dt: f32, w: &[Block]) {
        if self.bike || self.driving {
            // Vehicle movement already swept buildings and kerbs in vehicle_step.
            // Only movable fixtures and actors are permeable in sightseeing.
            if !self.sightseeing()
                && self.velocity.length_squared() < 6.25
                && self
                    .props
                    .blocks(old, self.p, self.face, self.driving, self.bike)
            {
                self.p = old;
                self.h = traversal::vehicle_ground(old);
                self.velocity = Vec2::ZERO;
            }
            self.velocity *=
                self.suspension
                    .step(old, self.p, self.face, dt, self.driving, self.scooter);
            self.contacts(old, dt, w);
            self.suspension.follow_grade(
                [old, self.p],
                dir(self.face),
                self.h,
                self.driving,
                self.scooter,
                dt,
            );
        }
    }
    // A reset ends the commute. Leave regular vehicles alone, but return
    // the temporary challenge bike and retire the old destination message.
    fn return_to_start(&mut self) {
        let ride = self.challenge.is_some();
        if ride {
            self.park_vehicle();
        }
        self.clear_activity();
        self.reset_motion();
        self.dorm = None;
        self.p = START;
        self.suspension = Default::default();
        self.yaw = 0.;
        self.face = 0.;
        self.pitch = if self.trial { 0.22 } else { -0.038 };
        self.bird = false;
        self.zoom = 4.9;
        self.path.clear();
        if self.mode != PlayMode::Invasion {
            self.say(
                if ride {
                    "通学挑战已结束  /  已回到起点"
                } else {
                    "已回到起点"
                }
                .into(),
            );
        }
    }
    // Only for an intentional dismount. Fatal crashes keep their loan for
    // the fallen-bike pose until the round resets.
    fn park_vehicle(&mut self) {
        self.bike = false;
        self.scooter = false;
        self.driving = false;
        self.borrowed = None;
        self.suspension = Default::default();
    }
    fn visit_zhiyuan(&mut self) {
        if !self.can_travel() {
            return;
        }
        if self.trial {
            self.dorm = Some(0);
            self.say("已导航至智园入口".into());
            return;
        }
        self.suspension = Default::default();
        self.clear_activity();
        self.p = pt(-395., 101.);
        self.reset_motion();
        self.yaw = 0.;
        self.face = 0.;
        self.velocity = Vec2::ZERO;
        self.h = 0.;
        self.vy = 0.;
        self.zoom = 4.9;
        self.pitch = 0.03;
        self.bird = false;
        self.dorm = None;
        self.say("智园宿舍   /   M 选择楼号".into());
    }
    fn check_in(&mut self) {
        if self.raid.extracting() {
            return;
        }
        self.lap_step();
        if (self.h - traversal::vehicle_ground(self.p)).abs() > 1.6 || self.event_active() {
            return;
        }
        if let Some(i) = self.revisit
            && self.p.distance(stop(i)) < 4.5
        {
            self.revisit = None;
            if self.challenge.is_none() {
                self.say(format!("已到达   /   {}", STOPS[i].0));
            }
        }
        if self.deliveries.tracking.is_none()
            && let Some(i) = self.dorm
        {
            let place = zhiyuan::PLACES[i];
            if self.p.distance(place.approach()) < 4.5 {
                self.dorm = None;
                self.say(format!("已到达   /   {}", place.name));
            }
        }
        for (i, (name, _, _)) in STOPS.iter().enumerate() {
            if self.visited & (1 << i) == 0 && self.p.distance(stop(i)) < 4.5 {
                self.visited |= 1 << i;
                if self.challenge.is_none() {
                    self.say(format!("已打卡   /   {name}"));
                }
                if self.visited == 127 {
                    let message = if self.trial {
                        let record = self.best_trial.is_none_or(|t| self.elapsed < t);
                        if record {
                            self.best_trial = Some(self.elapsed);
                        }
                        let vehicle = if self.driving {
                            "汽车"
                        } else if self.scooter {
                            "电动车"
                        } else if self.bike {
                            "自行车"
                        } else {
                            "步行"
                        };
                        self.lb.submit_trial(self.elapsed, vehicle);
                        format!(
                            "环校完成   /   {:.2} 秒{}",
                            self.elapsed,
                            if record { "   本次最佳" } else { "" }
                        )
                    } else {
                        "七处地标已集齐   /   南湖探索家".into()
                    };
                    self.say(message);
                } else if self.goal == i {
                    self.goal = self.nearest_stop();
                }
            }
        }
    }
    // Anchor the arrows to distance from the next turn so they stay on
    // the pavement as the rider approaches instead of sliding with the camera.
    fn course_marks(&self, mut emit: impl FnMut(Vec2, Vec2)) {
        let mut a = self.p;
        let mut remaining: f32 = if self.driving { 42. } else { 27. };
        for &b in self.path.iter().skip(1) {
            let distance = a.distance(b);
            let forward = (b - a).normalize_or_zero();
            let mut along = (distance - 2.).rem_euclid(6.);
            while along < remaining.min(distance) {
                let p = a + forward * along;
                if p.distance(self.p) > 3. && self.path.last().is_some_and(|q| p.distance(*q) > 5.)
                {
                    emit(p, forward);
                }
                along += 6.;
            }
            remaining -= distance;
            if remaining <= 0. {
                break;
            }
            a = b;
        }
    }
    fn draw_course(&self, s: &mut Scene) {
        self.course_marks(|p, forward| {
            if self.commuting && (self.path[1].distance(p) > 15. || street::ground(p) > 0.) {
                return;
            }
            if self
                .motion
                .solids
                .iter()
                .any(|b| b.between(self.p, p, self.h))
            {
                return;
            }
            let y = traversal::vehicle_ground(p) + street::ground(p);
            s.origin = xyz(p, y + 0.105);
            s.yaw = forward.x.atan2(-forward.y);
            for sign in [-1., 1.] {
                let x = 0.68 * sign;
                let points = [
                    vec3(0., 0., -0.58),
                    vec3(x, 0., 0.10),
                    vec3(x, 0., 0.44),
                    vec3(0., 0., -0.24),
                ];
                s.face(
                    points,
                    c(if self.deliveries.tracking.is_some() || self.commuting {
                        delivery::MINT
                    } else {
                        0xffc643
                    }),
                );
            }
        });
    }
    fn path_length(&self) -> f32 {
        let mut last = self.p;
        self.path
            .iter()
            .skip(1)
            .map(|p| {
                let segment = last.distance(*p);
                last = *p;
                segment
            })
            .sum()
    }
    fn navigate(&mut self, w: &[Block]) {
        // Race guidance comes from the circuit. Don't plan a walking route
        // to a daily objective every time the car moves.
        if self.race.active {
            return;
        }
        if self.ride_navigation() {
            return;
        }
        if self.raid.extracting() || self.wildlife.watching || self.pursuit.is_some() {
            self.commuting = false;
            self.path.clear();
            return;
        }
        if self.lap_route() {
            self.commuting = false;
            return;
        }
        if self.journal.active.is_some()
            || self.navigation_place().is_none()
                && self.revisit.is_none()
                && self.journal.workshop.target().is_none()
                && self.visited == 127
        {
            self.commuting = false;
            self.path.clear();
            return;
        }
        let goal = self.delivery_goal().unwrap_or_else(|| {
            self.dorm.map_or_else(
                || stop(self.target_stop()),
                |i| zhiyuan::PLACES[i].approach(),
            )
        });
        if self.follow_commute(w, goal) {
            return;
        }
        let q = self.p - library::CENTER;
        if q.x.abs() <= library::BASE_X + 0.4 && q.y.abs() <= library::STAIR_END + 0.4 {
            let in_hall = library::inside(q);
            let side = if in_hall {
                (goal.y - library::CENTER.y).signum()
            } else {
                q.y.signum()
            };
            let point = |x, z| library::CENTER + pt(x, z);
            let north_lane = library::NORTH_STAIR_X * q.x.signum();
            let north_stair =
                q.y <= -library::APRON && (q.x - north_lane).abs() <= library::NORTH_STAIR_HALF;
            // The low terrace in front of the inscription is separate from
            // the upper landing. Its two short flights flank a central hedge.
            let north_terrace =
                q.y <= -library::APRON && !north_stair && self.h < library::DECK - 0.5;
            let north_bay = north_terrace
                && (library::NORTH_WALL_HALF..library::NORTH_STAIR_X).contains(&q.x.abs())
                && q.y > -library::STAIR_END;
            // The recessed lower doors lead back out to ground level. Their
            // paths must clear the full podium before joining the street grid.
            let ground_exit = if north_terrace {
                let x = if north_bay {
                    q.x.signum() * (library::NORTH_STAIR_X - library::NORTH_STAIR_HALF - 1.)
                } else if q.y > -library::STAIR_END && q.x.abs() < 14. {
                    q.x.signum() * 14.
                } else {
                    q.x
                };
                Some(point(x, -library::ARRIVAL))
            } else if self.h < 0.35 && q.x.abs() > library::STAIR_X {
                if q.x.abs() > library::BASE_X - 14. && (q.y.abs() - 20.).abs() <= 2.5 {
                    Some(point(q.x.signum() * (library::BASE_X + 1.4), q.y))
                } else if q.y >= library::APRON {
                    Some(point(q.x, library::STAIR_END + 1.4))
                } else {
                    None
                }
            } else {
                None
            };
            let exit_x = if side < 0. { north_lane } else { 0. };
            let exit = ground_exit.unwrap_or_else(|| point(exit_x, side * library::ARRIVAL));
            if self.path.last() != Some(&goal)
                || self.path.first().is_none_or(|p| p.distance(self.p) > 2.)
                || !self.path.contains(&exit)
            {
                self.path = vec![self.p];
                let south_stair = q.x.abs() <= library::STAIR_X && q.y >= library::APRON;
                // Leave enough room around the bottom corners before cutting
                // diagonally back to the centre of the square.
                let past_stone = q.y >= library::NAME_END + 0.5
                    || (q.y >= library::NAME_END && q.x.abs() < library::NAME_HALF);
                if north_bay && q.y > -53.5 {
                    // Cross behind the planter to the pavement alongside the stair.
                    self.path.push(point(q.x, -53.5));
                    self.path.push(pt(exit.x, library::CENTER.y - 53.5));
                } else if north_terrace && (exit.x - self.p.x).abs() > 0.4 {
                    self.path.push(pt(exit.x, self.p.y));
                }
                if ground_exit.is_some() || north_stair || (south_stair && past_stone) {
                    self.path.extend(route(w, exit, goal, 0.38));
                    return;
                }
                if in_hall && q.x.abs() > 11. && self.h < library::DECK + 1. {
                    library::wing_exit(&mut self.path, q, side);
                } else if in_hall {
                    // Pass the checkout desk on the way to either door.
                    if side > 0. && q.y < 27.5 {
                        let x = if q.x < 0. { -3.85 } else { 3.85 };
                        self.path.extend([point(x, q.y), point(x, 28.)]);
                    } else if side < 0. && q.y > 24.5 {
                        let x = q.x.signum() * 3.85;
                        self.path.extend([point(x, q.y), point(x, 24.)]);
                    }
                    if side * q.y < 32. || q.x.abs() > 2. {
                        self.path.push(point(0., 32. * side));
                    }
                } else if side > 0. && q.x.abs() > library::HALF_WIDTH {
                    self.path.push(point(50. * q.x.signum(), side * 46.));
                }
                if side > 0. {
                    // Clear the door before turning onto the nearer flight. Stay
                    // on that side until past the stone inscription on the stairs.
                    if in_hall || (q.x.abs() < 2.5 && q.y < 37.) {
                        self.path.push(point(0., 37.));
                    }
                    let lane = q.x.signum() * (library::NAME_HALF + 1.55);
                    if !south_stair && (q.y < library::APRON - 1. || (q.x - lane).abs() > 0.5) {
                        self.path.push(point(lane, library::APRON - 1.));
                    }
                    self.path.push(point(lane, library::NAME_END + 1.));
                } else {
                    // Follow the upper landing to a side stair. A diagonal
                    // descent across the centre would go through the wall.
                    let z = library::NORTH_LANDING_Z;
                    if in_hall {
                        self.path.push(point(0., z));
                    } else if q.x.abs() > library::HALF_WIDTH && q.y > -library::HALF_DEPTH {
                        self.path.push(point(50. * q.x.signum(), z));
                    } else if (q.y - z).abs() > 1.5 && (q.x - north_lane).abs() > 0.5 {
                        self.path.push(point(q.x, z));
                    }
                    if (q.x - north_lane).abs() > 0.5 || q.y > z {
                        self.path.push(point(north_lane, z));
                    }
                }
                self.path.extend(route(w, exit, goal, 0.38));
            }
            // A turn can be closer than the two-metre route refresh interval.
            while self.path.len() > 2 && self.path[1].distance(self.p) < 0.4 {
                self.path.remove(1);
            }
            return;
        }
        if self.path.last() != Some(&goal)
            || self.path[0].distance(self.p) > 6.
            || self.path.len() > 2 && self.path[1].distance(self.p) < 2.
            || self.car_path != self.driving
        {
            self.path = route(w, self.p, goal, if self.driving { 2.2 } else { 0.38 });
            self.car_path = self.driving;
        }
    }
    fn update_lean(&mut self, target: f32, dt: f32, walls: &[Block]) {
        let mut lean = self.raid.lean + (target - self.raid.lean) * (1. - (-16. * dt).exp());
        if !self.has_firearm_rig() || lean.abs() < 0.001 {
            self.raid.lean = 0.;
            return;
        }
        let level = self.h + street::ground(self.p) + self.motion.head_height();
        let offset = dir(self.yaw).perp() * (0.44 * lean);
        for step in 1..=6 {
            let pt = self.p + offset * (step as f32 / 6.);
            if self.motion.camera_hit(pt, level)
                || (clear(walls, self.p, 0.13) && !clear(walls, pt, 0.13))
            {
                lean *= (step - 1) as f32 / 6.;
                break;
            }
        }
        self.raid.lean = lean;
    }
    fn camera(&self, w: &[Block]) -> Camera3D {
        if self.raid.driving_cart() {
            return self.eye_camera();
        }
        if self.motion.dive.submerged() {
            return self.dive_camera();
        }
        if self.fell() || self.motion.crash.knocked() {
            return self.fall_camera(w);
        }
        if let Some(camera) = self.insertion_camera() {
            return camera;
        }
        if self.wildlife.watching {
            return self.wildlife.camera(self.time);
        }
        let d = dir(self.yaw);
        let zoom = self.orbit_zoom();
        if self.bird {
            let height = zoom * 40.;
            let target = xyz(self.p, 0.);
            return Camera3D {
                position: target + xyz(-d * height * (0.82 - self.pitch * 0.52), height),
                target,
                up: Vec3::Y,
                z_near: height * 0.32,
                z_far: 2200.,
                fovy: 1.09,
                ..Default::default()
            };
        }
        let mut cam = if self.eye_view() {
            self.eye_camera()
        } else {
            self.orbit_camera(w, 0.).0
        };
        if self.has_firearm_rig() && !self.bike && !self.driving && self.raid.lean != 0. {
            let forward = (cam.target - cam.position).normalize_or_zero();
            let shift = xyz(
                dir(self.yaw).perp() * (self.raid.lean * 0.44),
                -0.055 * self.raid.lean.abs(),
            );
            let pos = cam.position + shift;
            if !self.motion.camera_hit(pos.xz(), pos.y)
                && (self.eye_view() || clear_segment(w, cam.position.xz(), pos.xz(), 0.12))
            {
                cam.position = pos;
                cam.target += shift;
                cam.up = Quat::from_axis_angle(
                    forward,
                    self.raid.lean * if self.calm { 0.035 } else { 0.14 },
                ) * cam.up;
            }
        }
        self.raid.build_camera(cam)
    }
    fn orbit_zoom(&self) -> f32 {
        self.zoom
            + if self.driving {
                3.35
            } else if self.bike {
                0.8
            } else {
                0.
            }
    }
    fn orbit_camera(&self, w: &[Block], dt: f32) -> (Camera3D, f32) {
        let d = dir(self.yaw);
        let zoom = self.orbit_zoom();
        let ceiling = life::ceiling(self.p);
        let foot = !self.driving && !self.bike;
        let eye = if foot {
            self.motion.eye()
        } else {
            1.02 - 0.74 * self.motion.fx.sink
        };
        let extension = if foot {
            self.motion.camera_scale()
        } else {
            1. - 0.48 * self.motion.water
        };
        let optics_mode = self.firearms_mode();
        let ads_k = if optics_mode && foot {
            traversal::ease(self.raid.ads)
        } else {
            0.
        };
        let ir_k = if optics_mode && foot {
            traversal::ease(self.raid.ir_blend())
        } else {
            0.
        };
        let mut dist = if ceiling && self.pitch > 0.1 {
            zoom.min(2.1 / (self.pitch.sin() + 0.19))
        } else {
            zoom
        };
        if ads_k > 0.001 {
            dist += (2.55 - dist) * ads_k;
        }
        if ir_k > 0.001 {
            // Pull 3P camera cleanly forward to eye-level optical sightline so IR scope has zero occlusion.
            dist += (0.05 - dist) * ir_k;
        }
        let motion = if self.calm { 0.22 } else { 1. };
        let pitch = self.pitch
            - (self.suspension.pitch * 0.28
                + self.suspension.head_pitch * 0.48
                + self.suspension.bump.y * 0.58)
                * motion;
        let sight = xyz(d * pitch.cos(), -pitch.sin());
        let lift = if self.bike {
            self.suspension.rider_lift + self.suspension.seat_lift
        } else {
            self.suspension.lift * 0.83
        };
        let shoulder = ads_k * (1. - ir_k);
        let base = xyz(
            self.p,
            self.h
                + eye
                + self.suspension.road_lift
                + (lift + self.suspension.bump.x * 0.8) * motion
                + self.chase.height_offset,
        );
        // Sweep the actual shoulder offset and changing pivot height, so
        // that backing up against a wall doesn't push the sight through it.
        let at = |r: f32| {
            let side = shoulder * traversal::ease(r / 1.2);
            let rise = (0.19 * r + 0.54 * (1. - r).max(0.)) * extension;
            base + xyz(d.perp() * (0.72 * side), rise + 0.14 * side) - sight * r
        };
        let blocked = |r: f32| {
            let pos = at(r);
            if self.motion.solids.is_empty() {
                pos.y < boxue::grade(pos.xz()) + 0.18 || !clear(w, pos.xz(), 0.18)
            } else {
                self.motion.camera_hit(pos.xz(), pos.y)
            }
        };
        // Retract immediately. Only damp recovery, once per simulation tick;
        // rendering and hit tests can read this camera multiple times.
        let mut radius = self.chase.boom.map_or(dist, |old| {
            dist.min(old + (dist - old) * (1. - (-dt * 10.).exp()))
        });
        if dt > 0. || self.chase.boom.is_none() {
            let steps = (radius / 0.18).ceil() as usize;
            for i in 1..=steps {
                let mut hi = radius * i as f32 / steps as f32;
                if blocked(hi) {
                    let mut lo = radius * (i - 1) as f32 / steps as f32;
                    for _ in 0..5 {
                        let mid = (lo + hi) * 0.5;
                        if blocked(mid) {
                            hi = mid;
                        } else {
                            lo = mid;
                        }
                    }
                    radius = (lo - 0.08).max(0.04);
                    break;
                }
            }
        }
        let ads_stab = (1. - 0.88 * ads_k) * (1. - 0.72 * ir_k);
        let invasion_shake = if optics_mode {
            self.raid.camera_shake(self.calm)
        } else {
            Vec3::ZERO
        };
        let fovy = if optics_mode && foot {
            self.raid.view_fov(false)
        } else {
            0.98
        };
        // Translation only: view shake must never steer the reticle, especially
        // with the 5 cm thermal-camera boom.
        let shake = (self.motion.fx.shake() * motion + invasion_shake)
            * ads_stab
            * 0.52
            * traversal::ease(radius / 1.2);
        let position = at(radius) + shake;
        // Stay conservative close to walls. Avoid switching the depth grid
        // of the entire scene in a single frame as the boom swings past one.
        let clearance = self.motion.solids.iter().fold(1.0_f32, |limit, b| {
            let dy = (position.y - b.top).max(b.base - position.y);
            if dy >= limit {
                limit
            } else {
                limit.min(dy.max(b.gap(position.xz())))
            }
        });
        let near = 0.05
            + 0.11 * traversal::ease(radius - 1.)
            + 0.29 * traversal::ease((clearance - 0.65) / 0.35) * traversal::ease(radius - 2.);
        (
            Camera3D {
                position,
                target: position + sight * radius,
                up: Vec3::Y,
                z_near: near,
                z_far: 1080.,
                fovy,
                ..Default::default()
            },
            radius,
        )
    }
}
// The HUD uses one dynamic font. A new glyph can grow its atlas, which
// invalidates the texture and UVs referenced by earlier batched labels.
fn text_width(font: &Font, text: &str, size: u16) -> f32 {
    thread_local! {
        static SEEN: std::cell::RefCell<std::collections::HashSet<(char, u16)>> = Default::default();
    }
    let px = (size as f32 * screen_dpi_scale()).ceil() as u16;
    let changed = SEEN.with_borrow_mut(|set| {
        let count = set.len();
        set.extend(text.chars().map(|ch| (ch, px)));
        set.len() != count
    });
    if changed {
        // Finish on the permanent white texture. Otherwise miniquad restores
        // the previous atlas binding after Macroquad has deleted it on growth.
        draw_rectangle(0., 0., 0., 0., BLANK);
        // SAFETY: on the main render thread, with no active backend borrow.
        unsafe {
            macroquad::window::get_internal_gl().flush();
        }
    }
    measure_text(text, Some(font), size, 1.).width
}
fn fitted_size(font: &Font, text: &str, max: u16, width: f32) -> u16 {
    (11..=max)
        .rev()
        .find(|&size| text_width(font, text, size) <= width)
        .unwrap_or(11)
}
fn label(font: &Font, t: &str, x: f32, y: f32, size: u16, col: Color, center: bool) {
    // Measuring also rasterizes every new character before drawing the line,
    // so a new name needs a single texture upload, not one per character.
    let width = text_width(font, t, size);
    let dx = if center { width * 0.5 } else { 0. };
    draw_text_ex(
        t,
        x - dx,
        y,
        TextParams {
            font: Some(font),
            font_size: size,
            color: col,
            ..Default::default()
        },
    );
}
fn sign(font: &Font, t: &str, z: f32, y: f32, w: f32, h: f32) -> (Mesh, RenderTarget) {
    let rt = render_target(1024, 96);
    set_camera(&Camera2D {
        render_target: Some(rt.clone()),
        ..Camera2D::from_display_rect(Rect::new(0., 0., 1024., 96.))
    });
    clear_background(c(0x3c4447));
    label(font, t, 512., 73., 70, c(0xe1d1aa), true);
    set_default_camera();
    let mut m = Mesh {
        vertices: vec![],
        indices: vec![],
        texture: Some(rt.texture.clone()),
    };
    for side in [-1., 1.] {
        for (u, v) in [(0., 0.), (1., 0.), (1., 1.), (0., 1.)] {
            m.vertices.push(Vertex::new(
                (u - 0.5) * side * w,
                y + (v - 0.5) * h,
                z * side,
                u,
                v,
                WHITE,
            ));
        }
        let i = m.vertices.len() as u16 - 4;
        m.indices.extend([i, i + 1, i + 2, i, i + 2, i + 3]);
    }
    (m, rt)
}
fn actors_into(s: &mut Scene, g: &Game, cam: &Camera3D) {
    // The vestibule glazing is part of the facade even in aerial views.
    g.library.draw(s, cam.target.xz());
    if g.raid.dropping() {
        g.draw_insertion(s);
        return;
    }
    if g.mode == PlayMode::Invasion {
        g.raid.draw(s, g.lite, g.eye_view());
        if g.raid.planning() {
            return;
        }
    }
    let in_sight = |p: Vec2| {
        let diff = p - cam.target.xz();
        diff.length_squared() < 53. * 53.
            && diff.dot((cam.target - cam.position).xz().normalize_or_zero()) > -17.
    };
    let clearance = g.actor_clearance_squared();
    g.draw_people(s, cam.position.xz(), |p| {
        in_sight(p) && p.distance_squared(cam.position.xz()) > clearance
    });
    life::draw_traffic(s, g, cam.target.xz(), cam.position.xz(), clearance);
    if g.bird {
        return;
    }
    g.props.draw(s, cam.target.xz());
    if g.race.active {
        g.draw_race(s);
    }
    if g.campus_npcs() {
        life::staff(s, cam, clearance);
        #[cfg(local_guest)]
        if let Some(visitor) = &g.guest {
            visitor.draw(s, cam, g.time);
        }
        #[cfg(local_mj)]
        if let Some(mj) = &g.mj {
            mj.draw(s, cam);
        }
        wildlife::draw(s, g, cam);
    }
    g.combat_fx.draw_world(s);
    if g.wildlife.watching {
        return;
    }
    if g.campus_npcs() {
        g.draw_deliveries(s, cam);
    }
    g.activity_props(s);
    let delivery = g.deliveries.tracking.is_some();
    if (g.trial || delivery || g.running() || g.commuting) && !g.map && !g.event_active() {
        g.draw_course(s);
    }
    if let Some(dest) = g
        .path
        .last()
        .copied()
        .filter(|p| !g.running() && in_sight(*p))
    {
        s.origin = xyz(dest, traversal::vehicle_ground(dest) + street::ground(dest));
        s.yaw = g.time * 1.4;
        let n = if delivery { delivery::MINT } else { GOLD };
        let radius = if delivery { 1.4 } else { 4.4 };
        for j in 0..36 {
            let a = j as f32 * TAU / 36.;
            s.cube(
                a.sin() * radius,
                0.09,
                a.cos() * radius,
                radius * 0.078,
                0.028,
                radius * 0.042,
                n,
            );
        }
        let y = (if delivery { 2.35 } else { 1.7 }) + (g.time * 2.).sin() * 0.1;
        let scale = if delivery { 0.55 } else { 1. };
        for j in 0..8 {
            let a = j as f32 * TAU / 8.;
            let b = a + TAU / 8.;
            let p = vec3(0., y, 0.);
            let q = p + xyz(dir(a) * (scale * 0.28), 0.);
            let r = p + xyz(dir(b) * (scale * 0.28), 0.);
            for k in [-1., 1.] {
                let v = p + Vec3::Y * k * (0.45 * scale);
                s.face([v, q, r, v], shade(n, 0.78 + 0.14 * k + 0.08 * a.sin()));
            }
        }
    }
    if g.raid.driving_cart() {
        return;
    }
    g.motion.fx.draw(s, g);
    let hide_player_for_ir = g.firearms_mode() && g.raid.ir_blend() > 0.35;
    if g.eye_view() {
        let start = street::mark(s);
        let kind = g.view_vehicle();
        if matches!(kind, Some(VehicleKind::Bike | VehicleKind::Scooter)) {
            models::handlebars(s, g);
            g.suspension.pose(s, start, g.p, g.face);
            g.motion.fx.vehicle_pose(s, start, g);
        } else if kind.is_none() && !hide_player_for_ir {
            models::first_person_limbs(s, g);
        }
        return;
    }
    if hide_player_for_ir {
        return;
    }
    let distance = cam.position.distance(cam.target);
    if distance < if g.driving { 2.34 } else { 0.82 } {
        return;
    }
    if g.draw_spill(s) {
        return;
    }
    let action = g.vehicle_action_active();
    let actor_start = street::mark(s);
    if g.driving && !action {
        car(
            s,
            g.p,
            g.face,
            0x39646e,
            is_key_down(KeyCode::Space) || is_key_down(KeyCode::S),
            g.suspension.spin,
        );
    } else {
        if let Some(vehicle_action) = g.vehicle_action {
            // Keep the vehicle in the scene while the character mounts or
            // dismounts. This gives the hands and feet a visible target and
            // avoids a pop-in at the end of the transition.
            if vehicle_action.kind == VehicleKind::Car {
                let phase = g.vehicle_action_progress().unwrap_or(0.);
                let reveal = if vehicle_action.entering {
                    ((phase - 0.10) / 0.58).clamp(0., 1.)
                } else {
                    ((0.92 - phase) / 0.58).clamp(0., 1.)
                };
                car(
                    s,
                    g.p,
                    g.face,
                    dim_hex(0x39646e, 0.56 + 0.44 * reveal),
                    is_key_down(KeyCode::Space) || is_key_down(KeyCode::S),
                    g.suspension.spin,
                );
            }
        }
        let pose = if action {
            let pose = g.body_pose();
            match g.vehicle_action.map(|a| a.kind) {
                Some(VehicleKind::Bike) => Ride::EBike(g.vehicle_action_pose(), Default::default()),
                Some(VehicleKind::Scooter) => Ride::ScooterAction(match pose {
                    Ride::Action(pose) => pose,
                    _ => traversal::Pose::default(),
                }),
                _ => pose,
            }
        } else if g.bike {
            if g.scooter {
                Ride::Scooter
            } else {
                Ride::EBike(None, ebike::Rider::for_game(g))
            }
        } else {
            g.body_pose()
        };
        let person_pos = match g.vehicle_action {
            Some(va) if va.kind == VehicleKind::Car => {
                let phase = g.vehicle_action_progress().unwrap_or(0.);
                let q = if va.entering { phase } else { 1. - phase };
                // Step smoothly from beside the driver door into the cabin (and back out on exit).
                g.p - dir(g.face).perp() * (0.92 * (1. - traversal::ease(q)))
            }
            _ => g.p,
        };
        models::player_body(
            s,
            g,
            person_pos,
            if g.bike && !action {
                0.
            } else {
                g.h + street::ground(g.p) - g.motion.immersion()
            },
            pose,
            false,
        );
        g.draw_cargo(s, pose);
        if matches!(pose, Ride::EBike(..)) {
            ebike::draw(s, g, false);
        }
    }
    if !action && (g.bike || g.driving) {
        g.suspension.pose(s, actor_start, g.p, g.face);
        g.motion.fx.vehicle_pose(s, actor_start, g);
    }
}
fn panel(x: f32, y: f32, w: f32, h: f32, color: Color) {
    draw_rectangle(x, y, w, h, color);
}
fn map_rect() -> (Vec2, f32) {
    (pt(screen_width(), screen_height()) * 0.5, {
        let k = (screen_height() - 136.).min(screen_width() - 64.).max(120.) / 1560.;
        if screen_width() >= 820. {
            k.min((screen_width() * 0.5 - 289.) / 610.)
        } else {
            k
        }
    })
}
fn marker(i: usize, mid: Vec2, k: f32) -> Vec2 {
    let offset = match i {
        0 => 13.,
        1 => -13.,
        _ => 0.,
    };
    mid + stop(i) * k + pt(offset, 0.)
}
fn left_label(i: usize) -> bool {
    matches!(i, 1 | 3 | 4)
}
fn map(g: &Game, scene: &Scene, font: &Font) {
    if g.commuting && !g.map && screen_height() >= 390. {
        commute::inset(g, scene, font);
        return;
    }
    let (mid, k) = if g.map && g.raid.defending() {
        let (w, h) = (screen_width(), screen_height());
        let center = pt(0., -150.);
        let span = (g.p - center).abs();
        let k = (h / (2.55 * span.y.max(180.))).min(w / (2.3 * span.x.max(105.)));
        (pt(w * 0.5, h * 0.5) - center * k, k)
    } else if g.map && g.raid.extracting() {
        let (w, h) = (screen_width(), screen_height());
        let extent = (g.p - pt(0., -136.)).abs().max_element();
        let k = (h / (236. + extent * 1.5)).min(w / (115. + extent * 1.35));
        (pt(w * 0.5, h * 0.5) - g.p.lerp(pt(0., -136.), 0.5) * k, k)
    } else if g.map {
        map_rect()
    } else {
        {
            let scale = overlay::Layout::screen().k;
            (
                pt(104. * scale, screen_height() - 126. * scale),
                0.118 * scale,
            )
        }
    };
    let left = mid.x - 610. * k;
    let top = mid.y - 780. * k;
    if !g.map {
        let ui = overlay::Hud::new(font);
        ui.surface(22., ui.layout.h - 228., 164., 206.);
    } else {
        panel(
            left - 6.,
            top - 6.,
            1220. * k + 12.,
            1560. * k + 12.,
            c(INK),
        );
    }
    draw_rectangle(left, top, 1220. * k, 1560. * k, c(0x99b189));
    lake::map(mid, k);
    draw_rectangle(
        mid.x - 73. * k,
        mid.y - 210. * k,
        146. * k,
        292. * k,
        c(0xe2dacf),
    );
    campus::planting_map(scene, mid, k, g.map);
    for road in &scene.roads {
        let (p, q) = (mid + road.a * k, mid + road.b * k);
        draw_line(p.x, p.y, q.x, q.y, (road.width * k).max(0.65), c(0xf6f0df));
    }
    for b in &scene.walls {
        if b.r.max_element() < 4. || (b.p == library::CENTER && b.r.x == library::BASE_X) {
            continue;
        }
        let p = mid + (b.p - b.r) * k;
        draw_rectangle(
            p.x,
            p.y,
            b.r.x * 2. * k,
            b.r.y * 2. * k,
            c(if b.p.y < -338. && b.r.x < 2.2 && b.r.y > 4. {
                0x559699
            } else {
                0x586c76
            }),
        );
    }
    campus::islands(mid, k);
    let forecourt = mid + pt(0., boxue::COURT) * k;
    let rim = |i: i32| forecourt + dir(i as f32 * PI / 24.) * 35.8 * k;
    for i in -12..12 {
        draw_triangle(forecourt, rim(i), rim(i + 1), c(0xe2dacf));
    }
    draw_rectangle(
        forecourt.x - 35.8 * k,
        forecourt.y,
        71.6 * k,
        20.5 * k,
        c(0xe2dacf),
    );
    draw_circle(forecourt.x, forecourt.y, 10.1 * k, c(0x79965a));
    guide::draw_academic(mid, k, g);
    for b in buildings::hongshan::footprint() {
        let corner = mid + (b.center - b.size * 0.5) * k;
        let color = if b.floors == 4 { 0x929d9e } else { 0x607780 };
        draw_rectangle(corner.x, corner.y, b.size.x * k, b.size.y * k, c(color));
    }
    for b in buildings::SITE {
        let corner = mid + (b.center - b.size * 0.5) * k;
        draw_rectangle(corner.x, corner.y, b.size.x * k, b.size.y * k, c(0xb67945));
    }
    // The pathfinder blocks the raised base. Show the smaller building,
    // planted podium, central roof void and entrance stairs separately.
    library::map_footprint(mid, k);
    sports::map(mid, k);
    sports::enclosures::map(mid, k);
    campus::wenxi::map(mid, k, false);
    if g.map {
        if !g.race.active {
            life::parking::map(mid, k, false);
        }
        let a = mid + pt(-532., 726.) * k;
        draw_line(a.x, a.y, a.x + 100. * k, a.y, 3., c(INK));
        label(font, "100 米", a.x, a.y - 6., 13, c(INK), false);
    }
    let mut from = mid + g.p * k;
    for pos in g.path.iter().skip(1) {
        let to = mid + *pos * k;
        draw_line(
            from.x,
            from.y,
            to.x,
            to.y,
            if g.map { 5. } else { 2.5 },
            c(0xb53a59),
        );
        from = to;
    }
    if g.map && !g.raid.extracting() {
        street::draw_symbols(mid, k, |_| true);
        if let Some(ride) = &g.challenge {
            ride.map(mid, k);
        } else if g.commuting {
            for (i, _) in commute::crossings(g.p, &g.path) {
                let q = mid + street::HUMPS[i].p * k;
                draw_circle_lines(q.x, q.y, 5., 1.6, c(0xb53a59));
            }
        }
    }
    if !g.raid.extracting() {
        for (i, (name, _, _)) in STOPS.iter().enumerate() {
            let origin = mid + stop(i) * k;
            let p = if g.map { marker(i, mid, k) } else { origin };
            if p != origin {
                draw_line(origin.x, origin.y, p.x, p.y, 1.75, c(INK));
            }
            let done = g.visited & (1 << i) != 0;
            let r = if g.map { 7. } else { 2.6 };
            let n = if g.revisit == Some(i) {
                GOLD
            } else if done {
                0x16946f
            } else if g.navigation_place().is_none() && g.goal == i {
                GOLD
            } else {
                0xfffaf1
            };
            draw_circle(p.x, p.y, r + 1.4, c(INK));
            draw_circle(p.x, p.y, r, c(n));
            if g.map {
                let w = text_width(font, name, 15) + 16.;
                let tx = if left_label(i) {
                    p.x - w - 12.
                } else {
                    p.x + 12.
                };
                panel(tx, p.y - 13., w, 26., c(INK));
                label(font, name, tx + 8., p.y + 5., 15, c(n), false);
            }
        }
        guide::markers(mid, k, g, font);
        zhiyuan::draw_map(g, scene, font, mid, k);
    }
    for chase in g.pursuit.iter().flat_map(incident::Pursuit::team) {
        let threat = mid + chase.guard * k;
        draw_circle(threat.x, threat.y, 6., c(INK));
        draw_circle(threat.x, threat.y, 4., c(0xff7f65));
    }
    if g.map && g.raid.extracting() {
        g.raid.sortie_map(mid, k);
    }
    let p = mid + g.p * k;
    let d = dir(g.yaw);
    let a = dir(g.yaw + PI * 0.5);
    for (r, col) in [(11., WHITE), (8., c(0xec4827))] {
        draw_triangle(
            p + d * r * 1.35,
            p - (d + a) * r * 0.72,
            p - (d - a) * r * 0.72,
            col,
        );
    }
    label(font, "北", left + 9., top + 18., 14, c(INK), false);
    draw_line(left + 17., top + 35., left + 14., top + 21., 2., c(INK));
}
fn direction_arrow(d: Vec2, yaw: f32, p: Vec2, color: Color) {
    let a = d.x.atan2(-d.y) - yaw;
    draw_triangle(
        p + dir(a) * 10.,
        p + dir(a + 2.44) * 8.,
        p + dir(a - 2.44) * 8.,
        color,
    );
}

fn trial_clock(seconds: f32) -> String {
    let ticks = (seconds * 100.).round() as u32;
    format!(
        "{:02} : {:02}.{:02}",
        ticks / 6000,
        ticks / 100 % 60,
        ticks % 100
    )
}

fn hud(g: &Game, s: &Scene, font: &Font) {
    if g.wildlife.watching {
        g.wildlife.overlay(font, &g.journal);
        return;
    }
    let (w, h) = (screen_width(), screen_height());
    if g.map {
        draw_rectangle(0., 0., w, h, Color::new(0.04, 0.1, 0.15, 0.77));
        if g.raid.extracting() {
            map(g, s, font);
            let ui = overlay::Hud::new(font);
            let mid = ui.layout.w * 0.5;
            ui.surface(mid - 164., 18., 328., 46.);
            ui.center(
                if g.raid.defending() {
                    "图书馆攻防   /   战况     北 ↑"
                } else {
                    "博学广场   /   物资地图     北 ↑"
                },
                mid,
                49.,
                20.,
                overlay::PAPER,
                300.,
            );
            let y = ui.layout.h - 64.;
            ui.surface(mid - 288., y, 576., 46.);
            for (i, (name, col)) in [
                (
                    if g.raid.defending() {
                        "设施"
                    } else {
                        "补给箱"
                    },
                    overlay::SKY,
                ),
                ("物资", overlay::SUN),
                ("稀有物资", 0xd5aaff),
                (
                    if g.raid.defending() {
                        "馆藏"
                    } else {
                        "撤离区"
                    },
                    overlay::MINT,
                ),
                ("M  返回", overlay::PAPER),
            ]
            .into_iter()
            .enumerate()
            {
                ui.center(name, mid + (i as f32 - 2.) * 112., y + 30., 17., col, 104.);
            }
            return;
        }
        label(
            font,
            "南湖校区   /   漫游地图",
            w / 2.,
            42.,
            24,
            WHITE,
            true,
        );
        let controls = if controls::touch_screen() {
            "点击地点导航"
        } else if g.trial {
            "计时挑战    ·    点击或按数字键导航    ·    M 返回"
        } else {
            "点击导航   ·   数字键直达   ·   L 生活   ·   F3 骑去图书馆   ·   F4 骑去博学楼   ·   M 返回"
        };
        label(
            font,
            controls,
            w / 2.,
            h - 39.,
            fitted_size(font, controls, 17, w - 28.),
            WHITE,
            true,
        );
        map(g, s, font);
        guide::overlay(g, font);
    } else {
        overlay::campus(g, s, font);
    }
}
fn config() -> macroquad::conf::Conf {
    macroquad::conf::Conf {
        draw_call_index_capacity: 15000,
        miniquad_conf: Conf {
            window_title: "武理人生-南湖 · 武汉理工大学南湖校区".into(),
            window_width: 1280,
            window_height: 720,
            // Miniquad's WGL chooser treats *any* positive sample request
            // as requiring a multisample buffer. Zero selects single sampling.
            sample_count: if !lite_session() {
                4
            } else if cfg!(target_os = "windows") {
                0
            } else {
                1
            },
            #[cfg(target_os = "windows")]
            platform: macroquad::miniquad::conf::Platform {
                swap_interval: (!cfg!(feature = "frame-benchmark")
                    || std::env::args()
                        .any(|a| matches!(a.as_str(), "--uncapped" | "--caps" | "--sortie-bench")))
                .then_some(0),
                ..Default::default()
            },
            ..Default::default()
        },
        ..Default::default()
    }
}
fn lite_session() -> bool {
    !cfg!(target_arch = "wasm32") && std::env::args().any(|a| a == "--lite")
}
#[macroquad::main(config)]
async fn main() {
    let lite = lite_session();
    #[cfg(not(target_arch = "wasm32"))]
    let Some(mut perf) = performance::Meter::start(lite) else {
        return;
    };
    #[cfg(not(target_arch = "wasm32"))]
    let mut sortie = performance::SortieBench::requested(&perf);
    #[cfg(not(target_arch = "wasm32"))]
    let sortie_bench = sortie.is_some();
    #[cfg(target_arch = "wasm32")]
    let sortie_bench = false;
    let font = load_ttf_font_from_bytes(include_bytes!("../assets/campus.ttf")).unwrap();
    #[cfg(not(target_arch = "wasm32"))]
    let loading_preview = std::env::args().any(|a| a == "--loading-preview");
    #[cfg(not(target_arch = "wasm32"))]
    let invasion_loading_preview = std::env::args().any(|a| a == "--invasion-loading-preview");
    #[cfg(target_arch = "wasm32")]
    let bench_startup = false;
    #[cfg(not(target_arch = "wasm32"))]
    let bench_startup = std::env::args().any(|a| a == "--bench-startup");
    #[cfg(target_arch = "wasm32")]
    let preview = false;
    #[cfg(not(target_arch = "wasm32"))]
    let preview =
        !sortie_bench && std::env::args().any(|a| matches!(a.as_str(), "--preview" | "--lake"));
    #[cfg(not(target_arch = "wasm32"))]
    let fps_survey = std::env::args().any(|a| a == "--fps" || a == "--extraction");
    #[cfg(target_arch = "wasm32")]
    let fps_survey = false;
    #[cfg(not(target_arch = "wasm32"))]
    let has_survey = std::env::args().any(|a| a == "--survey");
    #[cfg(target_arch = "wasm32")]
    let has_survey = false;
    #[cfg(not(target_arch = "wasm32"))]
    let demo = if sortie_bench {
        None
    } else {
        survey::demo_dir()
    };
    #[cfg(target_arch = "wasm32")]
    let recording = false;
    #[cfg(not(target_arch = "wasm32"))]
    let recording = demo.is_some();
    #[cfg(not(target_arch = "wasm32"))]
    let menu_preview = std::env::args().any(|a| a == "--menu-preview");
    #[cfg(target_arch = "wasm32")]
    let menu_preview = false;
    let stage_plan: &[(&str, f32)] = &[
        ("正在铺设南湖地形与路网…", 1.2),
        ("正在构建主楼与地标建筑…", 1.4),
        ("正在布置校园绿化与设施…", 1.4),
        ("正在优化场景空间分块…", 0.9),
        ("正在烘焙光影与天气…", 2.0),
        ("正在布置路牌与导览…", 0.8),
        ("正在唤醒四季景致与飞鸟…", 0.8),
    ];
    #[cfg(not(target_arch = "wasm32"))]
    if loading_preview || invasion_loading_preview {
        let folder = std::env::args()
            .skip_while(|a| a != "--survey")
            .nth(1)
            .unwrap_or_else(|| ".".to_string());
        let _ = std::fs::create_dir_all(&folder);
        let (theme, stages, label, out_name): (loading::LoadTheme, &[(&str, f32)], &str, &str) =
            if invasion_loading_preview {
                (
                    loading::LoadTheme::Invasion,
                    &[
                        ("正在同步南湖校区场景…", 1.0),
                        ("正在预热热成像着色器与特效贴图…", 1.6),
                        ("正在部署物资和奶蛙…", 1.0),
                    ],
                    "正在预热热成像着色器与特效贴图…",
                    "invasion-loading-screen.png",
                )
            } else {
                (
                    loading::LoadTheme::Campus,
                    stage_plan,
                    "正在构建主楼与地标建筑…",
                    "loading-screen.png",
                )
            };
        let mut loader =
            loading::Loader::new(font.clone(), theme, false, false).with_stages(stages);
        if !invasion_loading_preview {
            loader.register_stage("正在准备主界面与音效…", 0.8);
        }
        for f in 0..2 {
            loader.render_preview(0.68, label, 1.65 + f as f32 * 0.02);
            if f == 1 {
                get_screen_data().export_png(&format!("{folder}/{out_name}"));
            }
            next_frame().await;
        }
        return;
    }
    let scripted_early = sortie_bench
        || recording
        || has_survey
        || preview
        || menu_preview
        || cfg!(feature = "frame-benchmark");
    let mut loader = loading::Loader::new(
        font.clone(),
        loading::LoadTheme::Campus,
        !scripted_early,
        bench_startup,
    )
    .with_stages(stage_plan);
    if !scripted_early {
        loader.register_stage("正在准备主界面与音效…", 0.8);
    }
    loader.show_initial().await;
    #[cfg(target_os = "windows")]
    let finish_notice_font = loading::start_notice_font();
    let mut scene = loader
        .run("正在铺设南湖地形与路网…", 1.2, campus::world_stage_terrain)
        .await;
    loader
        .run("正在构建主楼与地标建筑…", 1.4, || {
            campus::world_stage_landmarks(&mut scene);
        })
        .await;
    loader
        .run("正在布置校园绿化与设施…", 1.4, || {
            campus::world_stage_details(&mut scene);
        })
        .await;
    loader
        .run("正在优化场景空间分块…", 0.9, || {
            campus::world_stage_cluster(&mut scene);
        })
        .await;
    let (atmosphere, weather, sky_cycle) = weather::startup(scripted_early);
    let light = loader
        .run("正在烘焙光影与天气…", 2.0, || {
            light::Light::bake(&scene, atmosphere, weather)
        })
        .await;
    let (
        (life_signs, _life_atlas),
        mut campus_signs,
        (post_signs, _post_atlas),
        (dorm_signs, _dorm_atlas),
    ) = loader
        .run("正在布置路牌与导览…", 0.8, || {
            let (life_signs, life_atlas) = life::signs(&font, &scene.boards);
            identity::finish_texture(&life_atlas);
            let campus_signs = identity::Signs::bake();
            let (post_signs, post_atlas) = street::signs(&font);
            let (dorm_signs, dorm_atlas) = zhiyuan::signs(&font);
            identity::finish_texture(&dorm_atlas);
            (
                (life_signs, life_atlas),
                campus_signs,
                (post_signs, post_atlas),
                (dorm_signs, dorm_atlas),
            )
        })
        .await;
    // Lazy-loaded only when entering Milk-Frog Invasion Mode (or Invasion/FPS survey shots).
    let mut invasion_vfx: Option<invasion::vfx::VfxAssets> = None;
    let campus_scenery = loader
        .run("正在唤醒四季景致与飞鸟…", 0.8, || {
            scenery::SceneryAssets::new(light.cloud_noise())
        })
        .await;
    #[cfg(target_os = "windows")]
    let notice_font = finish_notice_font();
    #[cfg(not(target_os = "windows"))]
    let notice_font: Option<Font> = None;
    let mut g = Game {
        atmosphere,
        weather,
        sky_cycle,
        ..Game::default()
    };
    let mut frame = 0usize;
    #[cfg(not(target_arch = "wasm32"))]
    let weather_survey = has_survey && std::env::args().any(|a| a == "--weather");
    #[cfg(not(target_arch = "wasm32"))]
    let light_survey = has_survey && std::env::args().any(|a| a == "--lighting");
    #[cfg(not(target_arch = "wasm32"))]
    let contact_survey = std::env::args().any(|a| a == "--collisions");
    #[cfg(not(target_arch = "wasm32"))]
    let shots = if sortie_bench {
        Vec::new()
    } else if fps_survey {
        survey::fps_shots(&mut g, &scene)
    } else if std::env::args().any(|a| a == "--invasion") {
        survey::invasion_shots(&mut g, &scene)
    } else {
        if std::env::args().any(|a| a == "--campus-life") {
            g.time = 16.;
        }
        survey::shots(&scene)
    };
    #[cfg(not(target_arch = "wasm32"))]
    if !shots.is_empty() && (fps_survey || std::env::args().any(|a| a == "--invasion")) {
        invasion_vfx = Some(invasion::vfx::VfxAssets::new());
    }
    #[cfg(not(target_arch = "wasm32"))]
    if !shots.is_empty()
        && !std::env::args().any(|a| a == "--invasion")
        && !fps_survey
        && std::env::args().any(|a| {
            matches!(
                a.as_str(),
                "--boxue"
                    | "--library"
                    | "--sports"
                    | "--north"
                    | "--doors"
                    | "--dorm-pano"
                    | "--zhi-courts"
                    | "--roads"
                    | "--landscape"
                    | "--park"
            )
        })
    {
        // No player or route marker in the architectural views.
        g.bird = true;
    }
    #[cfg(target_arch = "wasm32")]
    let shots: Vec<(String, Camera3D)> = Vec::new();
    #[cfg(not(target_arch = "wasm32"))]
    let combat = recording && std::env::args().any(|a| a == "--combat");
    #[cfg(not(target_arch = "wasm32"))]
    let vehicle = recording && std::env::args().any(|a| a == "--vehicle");
    let scripted = sortie_bench
        || recording
        || !shots.is_empty()
        || preview
        || cfg!(feature = "frame-benchmark");
    g.extraction_bank = 3000;
    #[cfg(target_arch = "wasm32")]
    let mut web_bank = if scripted { None } else { g.load_web_bank() };
    #[cfg(not(target_arch = "wasm32"))]
    let mut bank_file = if scripted || menu_preview {
        None
    } else {
        let state = g.load_bank();
        g.stash_warning = state.is_none();
        state
    };
    if !scripted && !menu_preview {
        g.load_guard();
    }
    let mut saved = SaveState::new(if scripted { [0; 3] } else { g.load_records() });
    #[cfg(feature = "frame-benchmark")]
    let (mut bench, mut sample) = (benchmark::Benchmark::new(), 0);
    let mut hide = false;
    #[cfg(not(target_arch = "wasm32"))]
    if preview && std::env::args().any(|a| a == "--lake") {
        frame = 183;
        hide = true;
    }
    #[cfg(target_os = "windows")]
    let mut fullscreen = false;
    #[cfg(not(target_arch = "wasm32"))]
    let mut controls = controls::Controls::new(scripted);
    #[cfg(target_os = "windows")]
    let mut keyboard_ready = false;
    let mut music = music::Music::new(scripted);
    let mut menu = if !scripted {
        Some(
            loader
                .run("正在准备主界面与音效…", 0.8, menu::Menu::new)
                .await,
        )
    } else {
        None
    };
    loader.finish().await;
    // Controls::new publishes the initial browser mode and dismisses the loader.
    #[cfg(target_arch = "wasm32")]
    let mut controls = controls::Controls::new(scripted);
    if !menu_preview && let Some(menu) = &mut menu {
        menu.load_preferences(&mut g, &mut controls, &mut music);
        menu.start_update_check();
    }
    #[cfg(not(target_arch = "wasm32"))]
    let mut pacer = frame_pacing::Pacer::default();
    loop {
        #[cfg(not(target_arch = "wasm32"))]
        if let Some(run) = &mut sortie {
            run.prepare(&mut g, &scene);
        }
        #[cfg(feature = "frame-benchmark")]
        if !sortie_bench && !preview && benchmark::Benchmark::starts_scene(sample) {
            let Some(pose) = bench.pose(sample) else {
                bench.finish();
                break;
            };
            g = pose;
        }
        #[cfg(feature = "frame-benchmark")]
        let t0 = get_time();
        #[cfg(feature = "frame-benchmark")]
        if !sortie_bench && !preview {
            bench.animate(sample, &mut g);
        }
        if !scripted {
            #[cfg(not(target_arch = "wasm32"))]
            if is_key_pressed(KeyCode::F7) {
                perf.toggle();
            }
            // A background launch can have no active window until the first focus.
            #[cfg(target_os = "windows")]
            if !keyboard_ready {
                keyboard_ready = controls::windows_keys::attach();
            }
            g.lb.poll();
            if let Some(msg) = g.lb.take_toast() {
                g.say(msg);
            }
            #[cfg(target_os = "windows")]
            if is_key_pressed(KeyCode::F11) {
                fullscreen = !fullscreen;
                set_fullscreen(fullscreen);
            }
            let menu = menu.as_mut().unwrap();
            #[cfg(target_arch = "wasm32")]
            menu.sync_tabs(&mut g, &mut controls, &mut music, &mut saved);
            #[cfg(not(target_arch = "wasm32"))]
            if menu_preview {
                let Some(file) = menu.preview(frame / 2, &mut g) else {
                    break;
                };
                menu.draw(&font, notice_font.as_ref(), &g, &controls, &music);
                if frame % 2 == 1 {
                    get_screen_data().export_png(file);
                }
                frame += 1;
                next_frame().await;
                continue;
            }
            if controls.paused() {
                if g.mode == PlayMode::Invasion {
                    g.raid.clear_ads();
                }
                match menu.update(&mut g, &mut controls, &mut music, &scene, &mut hide) {
                    menu::Action::Stay => {}
                    menu::Action::Play => controls.resume(),
                    menu::Action::PlayInvasion => {
                        let mut inv_loader = loading::Loader::new(
                            font.clone(),
                            if g.raid.extracting() {
                                loading::LoadTheme::Extraction
                            } else {
                                loading::LoadTheme::Invasion
                            },
                            true,
                            false,
                        )
                        .with_stages(&[
                            ("正在同步南湖校区场景…", 1.0),
                            ("正在预热热成像着色器与特效贴图…", 1.6),
                            ("正在部署物资和奶蛙…", 1.0),
                        ]);
                        inv_loader.show_initial().await;
                        #[cfg(target_arch = "wasm32")]
                        {
                            invasion::web_pack::RAID.ready().await;
                            if g.raid.field_weapons() {
                                invasion::web_pack::FIELD.ready().await;
                            }
                        }
                        let finish_equipped = invasion::vfx::prepare_equipped(&g.raid);
                        inv_loader
                            .pause_step("正在同步南湖校区场景…", 1.0, 0.28)
                            .await;
                        if invasion_vfx.is_none() {
                            let assets = inv_loader
                                .run(
                                    "正在预热热成像着色器与特效贴图…",
                                    1.6,
                                    invasion::vfx::VfxAssets::new,
                                )
                                .await;
                            invasion_vfx = Some(assets);
                        } else {
                            inv_loader
                                .pause_step("正在预热热成像着色器与特效贴图…", 1.6, 0.26)
                                .await;
                        }
                        if let Some(vfx) = &invasion_vfx {
                            vfx.warm_invasion();
                        }
                        finish_equipped();
                        inv_loader
                            .pause_step("正在部署物资和奶蛙…", 1.0, 0.28)
                            .await;
                        inv_loader.finish().await;
                        controls.resume_mission(g.raid.planning());
                    }
                    menu::Action::Quit => break,
                }
            } else {
                if g.mode == PlayMode::Invasion
                    && g.raid.finished()
                    && !g.fall_animating()
                    && (is_key_pressed(KeyCode::M)
                        || is_key_pressed(KeyCode::Tab)
                        || (g.raid.extracting() && is_key_pressed(KeyCode::B)))
                {
                    controls.pause_now();
                    if g.raid.extracting() {
                        g.leave_extraction();
                        menu.open_extraction();
                        if is_key_pressed(KeyCode::B) {
                            menu.open_armory();
                        }
                    } else {
                        menu.open_majors(g.raid.major_id());
                    }
                } else {
                    controls.update(&mut g, &mut hide, &scene);
                    if controls.paused() {
                        menu.pause();
                    }
                }
            }
            g.sync_guard(get_time());
            let silent = controls.suspended() || g.raid.planning();
            music.update(&mut g, &scene, silent);
            menu.sync(&g, &controls, &music);
            let committed = g.guard.committed.take();
            #[cfg(target_arch = "wasm32")]
            {
                if committed.is_some() {
                    web_bank = committed;
                }
                g.sync_web_bank(&mut web_bank);
            }
            #[cfg(not(target_arch = "wasm32"))]
            if let Some((path, saved)) = &mut bank_file {
                saved.sync((g.extraction_bank, g.store), get_time(), |v| {
                    Some(v) == committed || Game::write_bank(path, v)
                });
                g.stash_warning = saved.pending();
            }
            if controls.paused() {
                if saved.pending() {
                    g.save_records(&mut saved);
                }
                // Opening the armory can precede the first combat round.
                #[cfg(target_arch = "wasm32")]
                if menu.showing_guns() {
                    invasion::web_pack::FIELD.ready().await;
                }
                menu.draw(&font, notice_font.as_ref(), &g, &controls, &music);
                #[cfg(not(target_arch = "wasm32"))]
                perf.draw(&font, g.fps_index);
                #[cfg(not(target_arch = "wasm32"))]
                pacer.wait(g.fps_index);
                next_frame().await;
                continue;
            }
        }
        if g.raid.defending() {
            g.refresh_shuttle_controls();
        }
        #[cfg(target_arch = "wasm32")]
        if g.mode == PlayMode::Invasion
            && !g.map
            && !controls.journal()
            && controls.lesson().is_none()
        {
            // The raid flag word already carries all weapon/ammunition bits.
            controls::nanhu_touch(if g.shared_pickup_available() {
                -10
            } else {
                -11
            });
            controls::nanhu_touch(
                g.raid.touch_flags()
                    | i32::from(g.bike)
                    | (i32::from(g.scooter) << 1)
                    | (i32::from(g.driving) << 2)
                    | (i32::from(g.bird) << 3),
            );
        }
        #[cfg(target_arch = "wasm32")]
        controls::nanhu_touch(g.race.touch_state());
        #[cfg(target_arch = "wasm32")]
        controls::nanhu_touch(
            if g.can_dive() && !g.map && !controls.journal() && controls.lesson().is_none() {
                -13
            } else {
                -14
            },
        );
        if !recording {
            g.navigate(&scene.walls);
        }
        #[cfg(not(target_arch = "wasm32"))]
        if light_survey && !shots.is_empty() {
            g.atmosphere = survey::lighting_mood(frame / 2);
        }
        #[cfg(not(target_arch = "wasm32"))]
        if weather_survey && !shots.is_empty() {
            (g.atmosphere, g.weather, g.time) = survey::weather_case(frame / 2);
        }
        let horizon = light::horizon(g.atmosphere, g.weather_level());
        clear_background(horizon);
        #[cfg(not(target_arch = "wasm32"))]
        let player_cam = if contact_survey && !shots.is_empty() {
            if frame.is_multiple_of(2) {
                survey::prepare_contact(frame / 2, &mut g, &scene);
            }
            g.camera(&scene.walls)
        } else if let Some(run) = &sortie {
            run.camera(&g, &scene)
        } else if fps_survey && !shots.is_empty() {
            survey::prepare_fps_shot(frame / 2, &mut g, &scene)
        } else if combat {
            incident::combat_demo(frame, &mut g, &scene)
        } else if vehicle {
            incident::vehicle_demo(frame, &mut g, &scene)
        } else if recording {
            survey::demo(frame, &mut g, &scene)
        } else {
            if !shots.is_empty() && g.mode == PlayMode::Invasion {
                survey::prepare_invasion_shot(frame / 2, &mut g, &scene);
            }
            g.camera(&scene.walls)
        };
        #[cfg(target_arch = "wasm32")]
        let player_cam = g.camera(&scene.walls);
        let cam = if fps_survey {
            &player_cam
        } else {
            shots.get(frame / 2).map_or(&player_cam, |shot| &shot.1)
        };
        set_camera(cam);
        if cam.render_target.is_some() {
            clear_background(horizon);
        }
        let thermal = if g.mode == PlayMode::Invasion {
            g.raid.ir_blend()
        } else {
            0.0
        };
        let underwater = g.motion.dive.submerged() && cam.position.y < 0.;
        if underwater {
            clear_background(Color::new(0.045, 0.206, 0.236, 1.));
        } else {
            campus_scenery.draw_sky(cam, &g, thermal);
        }
        // Limit the command-line quality override to rendering. The menu
        // and preference writer always see the player's actual selection.
        let saved_lite = g.lite;
        g.lite |= lite;
        #[cfg(feature = "frame-benchmark")]
        let light_start = get_time();
        light.render(cam, &g, &scene);
        #[cfg(feature = "frame-benchmark")]
        let light_cpu = get_time() - light_start;
        if !underwater {
            campus_signs.draw(g.time, cam.position.z);
            draw_mesh(&dorm_signs);
            draw_mesh(&post_signs);
            draw_mesh(&life_signs);
            campus_scenery.draw_campus(cam, &g, thermal);
        }
        if !underwater && g.mode == PlayMode::Invasion && !g.raid.planning() {
            let vfx = invasion_vfx.get_or_insert_with(invasion::vfx::VfxAssets::new);
            vfx.draw_invasion(
                &g.raid,
                cam,
                g.lite,
                g.eye_view(),
                light::sun(g.atmosphere),
                g.weather_level(),
            );
        }
        if !underwater {
            light.draw_rain(cam, &g, thermal);
        }
        g.lite = saved_lite;
        set_default_camera();
        #[cfg(not(target_arch = "wasm32"))]
        if let Some(run) = &sortie {
            run.present();
        }
        if !scripted && g.mode != PlayMode::Invasion {
            g.capture_photo();
            g.update_awards();
            g.save_records(&mut saved);
        }
        if !hide && !g.map && g.mode != PlayMode::Invasion && (scripted || !controls.paused()) {
            if !underwater
                && !controls.journal()
                && controls.lesson().is_none()
                && shots.is_empty()
                && !recording
            {
                g.teacher_labels(&font, cam, &scene);
            }
            g.combat_fx.draw_ui(&font, cam);
        }
        #[cfg(not(target_arch = "wasm32"))]
        if let Some(path) = &demo {
            get_screen_data()
                .export_png(path.join(format!("frame{frame:04}.png")).to_str().unwrap());
            frame += 1;
            let frames = if combat {
                incident::DEMO_FRAMES
            } else if vehicle {
                incident::VEHICLE_DEMO_FRAMES
            } else {
                survey::FRAMES
            };
            if frame == frames {
                break;
            }
            next_frame().await;
            continue;
        }
        if g.raid.driving_cart() && !g.map && (!hide || !shots.is_empty()) && !g.raid.finished() {
            race::cockpit::draw(&overlay::Hud::new(&font), &g, g.velocity.length() * 3.6);
        }
        if !shots.is_empty() {
            if g.raid.extracting() && g.map {
                hud(&g, &scene, &font);
            } else if g.mode == PlayMode::Invasion
                && (fps_survey || matches!(frame / 2, 0 | 4 | 7))
                && !std::env::args().any(|a| {
                    matches!(
                        a.as_str(),
                        "--gait" | "--student" | "--frog-song" | "--roof-reel"
                    )
                })
            {
                let vfx = invasion_vfx.get_or_insert_with(invasion::vfx::VfxAssets::new);
                g.raid.hud_with_traits(
                    &font,
                    g.eye_view(),
                    &vfx.icons,
                    Some(&vfx.ir_overlay),
                    Some(&vfx.emblems),
                    Some(&vfx.terrain_icons),
                    Some(cam),
                );
            }
            if fps_survey && std::env::args().any(|a| a == "--dive") {
                g.breath_hud(&font);
            }
            if frame % 2 == 1 {
                if let Some(target) = &cam.render_target {
                    target
                        .texture
                        .get_texture_data()
                        .export_png(&shots[frame / 2].0);
                } else {
                    get_screen_data().export_png(&shots[frame / 2].0);
                }
            }
            frame += 1;
            if frame == shots.len() * 2 {
                break;
            }
        } else if let Some(lesson) = controls.lesson() {
            tutor::draw(&font, lesson);
        } else if g.fall_animating() {
            // Let the body settle before any opaque result panel or restart input.
            #[cfg(target_arch = "wasm32")]
            controls::nanhu_touch(0);
        } else if g.mode == PlayMode::Invasion {
            if controls.journal() {
                g.journal_panel(&font);
            } else if g.map {
                hud(&g, &scene, &font);
            } else if !hide || g.raid.finished() {
                let vfx = invasion_vfx.get_or_insert_with(invasion::vfx::VfxAssets::new);
                g.raid.hud_with_traits(
                    &font,
                    g.eye_view(),
                    &vfx.icons,
                    Some(&vfx.ir_overlay),
                    Some(&vfx.emblems),
                    Some(&vfx.terrain_icons),
                    Some(cam),
                );
                if g.raid.defending()
                    && (g.raid.planning() || g.raid.finished())
                    && (g.guard.warning() || g.stash_warning)
                {
                    let ui = overlay::Hud::new(&font);
                    let mid = ui.layout.w * 0.5;
                    let msg = if g.guard.unavailable {
                        "守馆存档不可用或已在其他窗口更新，请重新打开"
                    } else {
                        "进度或仓库尚未保存，请暂时不要退出"
                    };
                    ui.surface(mid - 222., 76., 444., 36.);
                    ui.center(msg, mid, 100., 16., overlay::SUN, 422.);
                }
                if g.shared_pickup_available() {
                    g.prompt(&font);
                }
            }
        } else if g.race.active {
            // H hides driving instruments, never a blocking question or the result.
            if !hide || g.race.quiz_active() || g.race.ended() {
                race::hud(&g, &font);
            }
        } else {
            if controls.journal() || preview && (223..227).contains(&frame) {
                g.journal_panel(&font);
            } else if g.downed > 0. {
                incident::end_screen(&font, g.downed, true, g.down_reason());
            } else if let Some(pursuit) = &g.pursuit {
                if pursuit.caught > 0. {
                    pursuit.draw_ui(&font, g.health, g.weapon);
                } else if !hide {
                    hud(&g, &scene, &font);
                }
            } else if !hide {
                hud(&g, &scene, &font);
            }
        }
        if !hide && !g.map && !controls.journal() && g.downed <= 0. {
            let timer = if g.mode == PlayMode::Invasion {
                g.raid.damage_flash()
            } else {
                g.damage_flash
            };
            overlay::damage_edges(timer, g.calm);
            if controls.lesson().is_none() {
                g.breath_hud(&font);
            }
            #[cfg(local_guest)]
            if !scripted
                && !controls.paused()
                && controls.lesson().is_none()
                && !g.event_active()
                && !g.raid.extracting()
                && let Some(visitor) = &g.guest
            {
                visitor.caption(&font, cam, &g, &scene);
            }
        }
        if preview {
            frame += 1;
            match frame {
                5 => {
                    get_screen_data().export_png("preview.png");
                    g.p = library::CENTER + pt(0., 134.);
                    g.bike = true;
                    g.pitch = -0.28;
                    g.goal = 1;
                }
                9 => {
                    get_screen_data().export_png("library.png");
                    g.map = true;
                    g.dorm = Some(7);
                }
                12 => {
                    get_screen_data().export_png("map.png");
                    g = Game::default();
                    g.driving = true;
                    g.p = pt(-19., 663.);
                    g.pitch = 0.067;
                    g.yaw = 0.042;
                }
                16 => {
                    get_screen_data().export_png("drive.png");
                    g = Game::default();
                    g.p = pt(-18., 703.);
                    g.yaw = PI - 0.32;
                    g.face = g.yaw;
                    g.pitch = -0.078;
                    g.goal = 6;
                }
                20 => {
                    get_screen_data().export_png("gate.png");
                    g = Game::default();
                    g.p = STADIUM + pt(-29., 5.);
                    g.yaw = 1.46;
                    g.face = g.yaw;
                    g.pitch = 0.06;
                }
                24 => {
                    get_screen_data().export_png("stadium.png");
                    g = Game::default();
                    g.bird = true;
                    g.p = pt(4., -169.);
                    g.zoom = 3.52;
                    g.yaw = -0.12;
                    hide = true;
                }
                28 => {
                    get_screen_data().export_png("boxue.png");
                    g.zoom = 14.;
                    g.yaw = 0.;
                    g.pitch = 0.95;
                    g.p = pt(0., 223.);
                }
                32 => {
                    get_screen_data().export_png("aerial.png");
                    g = Game::default();
                    g.p = pt(-33.2, -115.);
                    g.yaw = 0.126;
                    g.zoom = 3.95;
                    g.face = 1.04;
                    g.pitch = 0.061;
                    g.phase = 1.73;
                    g.velocity = dir(g.face) * 4.01;
                }
                36 => {
                    get_screen_data().export_png("walk.png");
                    g = Game::default();
                    g.visit_zhiyuan();
                    g.yaw = 0.22;
                    g.pitch = -0.06;
                }
                40 => {
                    get_screen_data().export_png("zhiyuan.png");
                    g.p = residence::entry(5).point(-1.2, 10.);
                    g.yaw = residence::entry(5).yaw + 0.07;
                    g.pitch = -0.21;
                    g.zoom = 5.;
                }
                44 => {
                    get_screen_data().export_png("dorms.png");
                    g = Game::default();
                    g.visit_zhiyuan();
                    g.bike = true;
                    g.ttl = 0.;
                    g.p = pt(-395.3, 71.2);
                    g.yaw = -0.54;
                    g.pitch = 0.23;
                    g.zoom = 3.45;
                    g.velocity = pt(0., -9.);
                    hide = true;
                }
                48 => {
                    get_screen_data().export_png("speedbump.png");
                    for _ in 0..18 {
                        let old = g.p;
                        g.p.y -= 0.15;
                        g.road_step(old, 1. / 60., &scene.walls);
                    }
                    g.yaw = -1.12;
                    g.pitch = 0.15;
                    g.zoom = 3.34;
                }
                52 => {
                    get_screen_data().export_png("cycle.png");
                    g = Game::default();
                    g.bike = true;
                    g.p = pt(-392.6, 63.38);
                    g.velocity = pt(0., -10.);
                    g.road_step(g.p + pt(0., 0.5), 0.05, &scene.walls);
                    for _ in 0..15 {
                        g.props.step(1. / 60.);
                    }
                    g.yaw = -0.74;
                    g.pitch = 0.23;
                    g.zoom = 4.3;
                }
                56 => {
                    get_screen_data().export_png("debris.png");
                    g = Game::default();
                    g.bike = true;
                    g.p = pt(-395.7, 44.);
                    g.time = 3.2;
                    g.velocity = pt(0., -11.);
                    g.road_step(g.p + pt(0., 0.55), 0.05, &scene.walls);
                    assert!(g.pursuit.is_some(), "missing pedestrian contact in preview");
                    // For the capture sequence only, park and wait for the guard.
                    g.velocity = Vec2::ZERO;
                    g.yaw = 0.69;
                    g.pitch = 0.14;
                    g.zoom = 5.6;
                    for _ in 0..39 {
                        g.preview_chase_step(&scene);
                    }
                }
                60 => {
                    get_screen_data().export_png("impact.png");
                    for _ in 0..65 {
                        g.preview_chase_step(&scene);
                    }
                }
                61 => {
                    get_screen_data().export_png("landing.png");
                    for _ in 0..43 {
                        g.preview_chase_step(&scene);
                    }
                }
                62 => {
                    get_screen_data().export_png("post.png");
                    for _ in 0..192 {
                        g.preview_chase_step(&scene);
                    }
                }
                64 => {
                    get_screen_data().export_png("guard.png");
                    for _ in 0..900 {
                        if g.event_active() {
                            break;
                        }
                        g.preview_chase_step(&scene);
                    }
                    for _ in 0..42 {
                        g.preview_chase_step(&scene);
                    }
                }
                68 => {
                    assert!(g.pursuit.as_ref().is_some_and(|e| e.caught > 0.64));
                    get_screen_data().export_png("restart.png");
                    hide = true;
                    g = Game::default();
                    g.p = residence::entry(16).point(1., 9.);
                    g.yaw = residence::entry(16).yaw - 0.06;
                    g.pitch = -0.17;
                    g.zoom = 9.;
                }
                72 => {
                    get_screen_data().export_png("huiyuan.png");
                    g.p = residence::entry(20).point(-2., 10.5);
                    g.yaw = residence::entry(20).yaw + 0.1;
                    g.pitch = -0.14;
                    g.zoom = 9.;
                }
                76 => {
                    get_screen_data().export_png("yueyuan.png");
                    g.p = zhiyuan::PLACES[33].approach() + pt(-3., 10.);
                    g.yaw = 0.07;
                    g.pitch = -0.12;
                    g.zoom = 8.;
                }
                80 => {
                    get_screen_data().export_png("canteen.png");
                    g.p = zhiyuan::PLACES[32].center + pt(0., 9.);
                    g.time = 4.9;
                    g.yaw = -0.09;
                    g.pitch = 0.04;
                    g.zoom = 4.;
                }
                84 => {
                    get_screen_data().export_png("dining.png");
                    g.p = zhiyuan::PLACES[34].center;
                    g.time = 0.;
                    g.yaw = 0.07;
                    g.pitch = 0.041;
                    g.zoom = 4.;
                }
                88 => {
                    get_screen_data().export_png("parcels.png");
                    g.p = zhiyuan::PLACES[35].approach() + pt(0., 8.);
                    g.yaw = 0.07;
                    g.yaw = 0.31;
                    g.pitch = 0.048;
                    g.zoom = 4.;
                }
                92 => {
                    get_screen_data().export_png("pickup.png");
                    g.p = pt(472., 95.);
                    g.yaw = 1.12;
                    g.face = 1.49;
                    g.pitch = -0.12;
                    g.zoom = 5.6;
                }
                96 => {
                    get_screen_data().export_png("shops.png");
                    g.p = pt(397., 94.);
                    g.yaw = 1.57;
                    g.pitch = -0.03;
                    g.zoom = 4.5;
                }
                100 => {
                    get_screen_data().export_png("eastgate.png");
                    g.visit(34, true);
                    g.p.y += 3.;
                    g.pitch = -0.15;
                }
                104 => {
                    get_screen_data().export_png("cainiao.png");
                    g = Game::default();
                    g.p = pt(495.8, 78.);
                    g.yaw = -0.18;
                    g.pitch = 0.047;
                    g.zoom = 3.25;
                }
                108 => {
                    get_screen_data().export_png("store.png");
                    g = Game::default();
                    g.p = pt(-3., -229.);
                    g.yaw = -0.036;
                    g.pitch = -0.245;
                }
                112 => {
                    get_screen_data().export_png("screen.png");
                    g.p = pt(-14.5, -119.);
                    g.pitch = -0.02;
                    g.yaw = -0.115;
                    g.zoom = 2.84;
                    g.face = g.yaw;
                }
                116 => {
                    get_screen_data().export_png("wayfinding.png");
                    g.p = library::CENTER + pt(-1.9, 75.);
                    g.yaw = 0.055;
                    g.pitch = -0.326;
                    g.face = g.yaw;
                    g.zoom = 4.5;
                }
                120 => {
                    get_screen_data().export_png("reading.png");
                    g.zoom = 4.3;
                    g.p = pt(-32.3, -151.);
                    g.yaw = -0.22;
                    g.face = g.yaw;
                    g.pitch = -0.195;
                }
                124 => {
                    get_screen_data().export_png("banners.png");
                    g = Game::default();
                    g.time = 2.14;
                    g.watch_next();
                }
                128 => {
                    get_screen_data().export_png("cats.png");
                    g.watch_next();
                    g.time = 1.92;
                }
                132 => {
                    get_screen_data().export_png("mallards.png");
                    g.time = 4.1;
                    g.wildlife.aim(-0.67, 0.085, 1.);
                }
                136 => {
                    get_screen_data().export_png("pond.png");
                    g.watch_next();
                    g.time = 1.8;
                }
                140 => {
                    get_screen_data().export_png("sparrows.png");
                    g = Game::default();
                    g.practice();
                    g.nearby_solids(&scene);
                    g.foot_step(0.016, true, false);
                    for _ in 0..18 {
                        g.foot_step(0.016, false, false);
                    }
                    g.yaw = 1.17;
                    g.pitch = 0.05;
                    g.zoom = 3.23;
                }
                144 => {
                    get_screen_data().export_png("mantle.png");
                    for _ in 0..41 {
                        g.foot_step(0.016, false, false);
                    }
                    g.yaw = 0.;
                    for _ in 0..38 {
                        g.velocity = pt(0., -4.);
                        g.foot_step(0.016, false, false);
                    }
                    g.foot_step(0.016, true, false);
                    for _ in 0..22 {
                        g.foot_step(0.016, false, false);
                    }
                    g.yaw = 0.97;
                    g.pitch = 0.04;
                    g.zoom = 3.46;
                }
                148 => {
                    get_screen_data().export_png("climb.png");
                    g.practice();
                    g.p = library::CENTER + pt(10., 44.11);
                    g.nearby_solids(&scene);
                    g.change_stance(traversal::Stance::Squat);
                    for _ in 0..21 {
                        g.foot_step(0.016, false, false);
                    }
                    g.yaw = 1.26;
                    g.pitch = -0.02;
                    g.zoom = 3.26;
                }
                152 => {
                    get_screen_data().export_png("squat.png");
                    g.p = library::CENTER + pt(10., 40.84);
                    g.change_stance(traversal::Stance::Crawl);
                    for _ in 0..21 {
                        g.foot_step(0.016, false, false);
                    }
                    g.yaw = 0.82;
                    g.pitch = 0.063;
                    g.zoom = 3.3;
                }
                156 => {
                    get_screen_data().export_png("crawl.png");
                    g.practice();
                    g.library_action();
                    g.library.step(1.);
                    g.p = library::CENTER + pt(-2.65, 29.8);
                    g.nearby_solids(&scene);
                    g.yaw = 0.31;
                    g.pitch = 0.048;
                    g.zoom = 3.8;
                }
                160 => {
                    get_screen_data().export_png("lobby.png");
                    g = Game::default();
                    g.bird = true;
                    g.p = library::CENTER;
                    g.pitch = 0.25;
                    g.zoom = 3.23;
                    g.yaw = -0.46;
                }
                164 => {
                    get_screen_data().export_png("atrium.png");
                    g.p = pt(-18., -255.);
                    g.yaw = 0.;
                    g.pitch = 1.21;
                    g.zoom = 6.12;
                }
                168 => {
                    get_screen_data().export_png("courts.png");
                    g = Game::default();
                    g.p = library::CENTER + pt(0., 113.);
                    g.face = 0.;
                    g.yaw = 0.;
                    g.pitch = -0.31;
                    g.zoom = 5.;
                }
                172 => {
                    get_screen_data().export_png("facade.png");
                    hide = false;
                    g = Game::default();
                    g.p = street::door(1) + pt(0., 5.);
                    g.yaw = 0.;
                    g.pitch = 0.12;
                    g.zoom = 4.25;
                    g.weapon = incident::Weapon::Stone;
                    g.nearby_solids(&scene);
                    g.foot_step(1. / 60., false, false);
                    g.start_attack();
                    for _ in 0..35 {
                        g.advance_attack(1. / 60., &scene.walls);
                        g.pursuit_step(1. / 60., &scene.walls);
                    }
                    g.yaw = -0.55;
                }
                175 => {
                    get_screen_data().export_png("pursuit.png");
                    g.ttl = 0.;
                    for _ in 0..84 {
                        g.pursuit_step(1. / 60., &scene.walls);
                    }
                    g.start_dodge(-1.);
                    for _ in 0..10 {
                        g.foot_step(1. / 60., false, false);
                        g.pursuit_step(1. / 60., &scene.walls);
                    }
                }
                178 => {
                    get_screen_data().export_png("dodge.png");
                    g = Game::default();
                    g.weapon = incident::Weapon::Stick;
                    g.p = street::door(1) + pt(0., 1.52);
                    g.yaw = 0.;
                    g.pitch = 0.12;
                    g.zoom = 4.05;
                    g.nearby_solids(&scene);
                    g.foot_step(1. / 60., false, false);
                    g.start_attack();
                    for _ in 0..18 {
                        g.advance_attack(1. / 60., &scene.walls);
                        g.pursuit_step(1. / 60., &scene.walls);
                    }
                    g.yaw = 1.05;
                }
                181 => {
                    get_screen_data().export_png("swing.png");
                    for _ in 0..240 {
                        g.pursuit_step(1. / 60., &scene.walls);
                    }
                }
                184 => {
                    #[cfg(not(target_arch = "wasm32"))]
                    if !std::env::args().any(|a| a == "--lake") {
                        get_screen_data().export_png("caught.png");
                    }
                    hide = true;
                    #[cfg(not(target_arch = "wasm32"))]
                    survey::lakeside(0, &mut g, &scene);
                }
                #[cfg(not(target_arch = "wasm32"))]
                185..=205 if survey::lakeside(frame - 184, &mut g, &scene) => {
                    if std::env::args().any(|a| a == "--lake") {
                        break;
                    }
                    hide = false;
                    g.reset_round(true);
                }
                #[cfg(not(target_arch = "wasm32"))]
                208 => {
                    get_screen_data().export_png("trial.png");
                    g.reset_round(false);
                    g.p = street::door(0) + Vec2::Y * 21.;
                    g.pitch = 0.11;
                    g.yaw = 0.12;
                    g.zoom = 3.6;
                    g.nearby_solids(&scene);
                    g.demo_police(&scene);
                }
                211 => {
                    get_screen_data().export_png("police.png");
                    g.reset_round(false);
                    g.visit(zhiyuan::CAINIAO, true);
                    g.p = zhiyuan::PLACES[zhiyuan::CAINIAO].center - Vec2::Y * 1.2;
                    g.nearby_solids(&scene);
                    g.foot_step(0.016, false, false);
                    g.pitch = 0.12;
                    g.yaw = -0.38;
                    g.zoom = 3.4;
                    g.ttl = 0.;
                }
                214 => {
                    get_screen_data().export_png("courier-desk.png");
                    g.request_interaction();
                    g.visit(39, true);
                    g.p -= dir(g.yaw) * 1.2;
                    g.nearby_solids(&scene);
                    g.foot_step(0.016, false, false);
                    g.time = 1.;
                    g.pitch = 0.11;
                    g.zoom = 3.8;
                    g.yaw -= 0.42;
                    g.ttl = 0.;
                }
                217 => {
                    get_screen_data().export_png("courier.png");
                    g.request_interaction();
                    g.time += 0.49;
                }
                220 => {
                    get_screen_data().export_png("courier-done.png");
                    g.reset_round(false);
                    g.p = pt(495.8, 78.);
                    g.pitch = 0.05;
                    g.zoom = 3.25;
                    g.yaw = -0.24;
                    g.request_interaction();
                }
                223 => {
                    get_screen_data().export_png("shop-stamp.png");
                    g = Game::default();
                }
                227 => {
                    get_screen_data().export_png("journal.png");
                    g.begin_activity(journal::Topic::Run);
                    g.request_interaction();
                    g.ttl = 0.;
                }
                231 => {
                    get_screen_data().export_png("track-run.png");
                    g.begin_activity(journal::Topic::Taste);
                    g.p =
                        zhiyuan::PLACES[12].center + pt(0., zhiyuan::PLACES[12].depth * 0.5 - 14.5);
                    g.pitch = 0.15;
                    g.zoom = 3.4;
                    g.ttl = 0.;
                }
                235 => {
                    get_screen_data().export_png("signature.png");
                    g.begin_activity(journal::Topic::Photos);
                    g.journal.focus = 1.;
                }
                239 => {
                    get_screen_data().export_png("camera.png");
                    g = Game::default();
                    g.start_ride(&scene.walls, 1);
                    g.first_person = true;
                    g.ttl = 0.;
                }
                242 => {
                    get_screen_data().export_png("commute-start.png");
                    #[cfg(not(target_arch = "wasm32"))]
                    g.preview_ride(&scene.walls);
                }
                245 => {
                    get_screen_data().export_png("commute-turn.png");
                    g.map = true;
                }
                248 => {
                    get_screen_data().export_png("commute-map.png");
                    break;
                }
                _ => {}
            }
        }
        #[cfg(feature = "frame-benchmark")]
        let cpu = get_time() - t0;
        #[cfg(all(feature = "frame-benchmark", not(target_arch = "wasm32")))]
        if !sortie_bench && !preview {
            bench.capture(sample);
        }
        #[cfg(not(target_arch = "wasm32"))]
        if !scripted {
            perf.draw(&font, g.fps_index);
            pacer.wait(g.fps_index);
        }
        #[cfg(all(feature = "frame-benchmark", target_os = "windows"))]
        if !sortie_bench && bench.caps {
            pacer.wait(g.fps_index);
        }
        next_frame().await;
        #[cfg(not(target_arch = "wasm32"))]
        if let Some(run) = &mut sortie
            && run.record()
        {
            break;
        }
        #[cfg(feature = "frame-benchmark")]
        if !sortie_bench && !preview {
            bench.record(sample, get_time() - t0, cpu, light_cpu);
            sample += 1;
        }
    }
}
mod vehicle;
use vehicle::car;
// Find a path over a four-metre grid, then remove redundant bends using
// the same clearance checks as movement. A direct line is the fallback
// indicator when the player is in a pocket narrower than one grid cell.
fn open_line(w: &[Block], p: Vec2, q: Vec2, r: f32) -> bool {
    let padding = if clear(w, p, r + 0.28) && clear(w, q, r + 0.28) {
        0.28
    } else {
        0.
    };
    clear_segment(w, p, q, r + padding)
}
fn clear_segment(w: &[Block], p: Vec2, q: Vec2, r: f32) -> bool {
    let delta = q - p;
    // Separating axes of the segment and each expanded building footprint.
    let normal = pt(-delta.y, delta.x);
    !w.iter().any(|b| {
        let extent = b.r + Vec2::splat(r);
        let diff = (p + q) * 0.5 - b.p;
        diff.abs().cmple(extent + delta.abs() * 0.5).all()
            && diff.dot(normal).abs() <= extent.dot(normal.abs())
    })
}
fn route(w: &[Block], start: Vec2, end: Vec2, r: f32) -> Vec<Vec2> {
    if open_line(w, start, end, r) {
        return vec![start, end];
    }
    // A four-metre cell plus car clearance is wider than a track gate.
    // Link the inner oval to the concourse at a real gate, checking both
    // parts against the same expanded footprints as ordinary routes.
    let inside = |p: Vec2| {
        let local = Vec2::from_angle(-landmarks::TRACK_ANGLE).rotate(p - STADIUM);
        pt(local.x, (local.y.abs() - sports::field::END).max(0.)).length() < sports::field::RAIL
    };
    if inside(start) != inside(end) {
        let (inner, outer) = if inside(start) {
            (start, end)
        } else {
            (end, start)
        };
        let side = if outer.y < STADIUM.y { -1. } else { 1. };
        for sign in [side, -side] {
            let gate = landmarks::track(pt(
                0.,
                sign * (sports::field::END + sports::field::RAIL + 7.),
            ));
            let mut path = grid_route(w, outer, gate, r);
            let tail = grid_route(w, gate, inner, r);
            path.extend_from_slice(&tail[1..]);
            if path
                .windows(2)
                .all(|pair| clear_segment(w, pair[0], pair[1], r))
            {
                if inside(start) {
                    path.reverse();
                }
                return path;
            }
        }
    }
    grid_route(w, start, end, r)
}
fn grid_route(w: &[Block], start: Vec2, end: Vec2, r: f32) -> Vec<Vec2> {
    use std::cmp::Reverse;
    use std::collections::BinaryHeap;
    if open_line(w, start, end, r) {
        return vec![start, end];
    }
    const WIDTH: usize = 306;
    const COUNT: usize = WIDTH * 391;
    fn pos(i: usize) -> Vec2 {
        pt(
            (i % WIDTH) as f32 * 4. - 610.,
            (i / WIDTH) as f32 * 4. - 780.,
        )
    }
    let mut costs = vec![i32::MAX; COUNT];
    let mut prev = vec![usize::MAX; COUNT];
    let mut heap = BinaryHeap::new();
    let mut free = vec![true; COUNT];
    for b in w {
        let min = ((b.p - b.r - Vec2::splat(r + 2.05) + pt(610., 780.)) * 0.25)
            .ceil()
            .max(Vec2::ZERO);
        let max = ((b.p + b.r + Vec2::splat(r + 2.05) + pt(610., 780.)) * 0.25)
            .floor()
            .min(pt(305., 390.));
        for y in min.y as usize..=max.y as usize {
            for x in min.x as usize..=max.x as usize {
                free[y * WIDTH + x] = false;
            }
        }
    }
    // Cover a complete dormitory frontage when the courtyard lane is too
    // narrow for the conservative grid. Each shortcut still needs clear sight.
    const REACH: f32 = 60.;
    let estimate = |p: Vec2| (p.distance(end) * 2.5) as i32;
    // Every connector lies inside the endpoint's 60 m square. Avoid
    // scanning the entire campus for each candidate on every replan.
    let near = |point| {
        w.iter()
            .copied()
            .filter(|b| b.hit(point, REACH + r + 0.29))
            .collect::<Vec<_>>()
    };
    let start_blocks = near(start);
    let end_blocks = near(end);
    for i in 0..COUNT {
        let p = pos(i);
        if free[i]
            && p.distance_squared(start) < REACH * REACH
            && p.x.abs() + r < 609.5
            && p.y.abs() + r < 779.5
            && open_line(&start_blocks, start, p, r)
        {
            costs[i] = (p.distance(start) * 2.5) as i32;
            heap.push(Reverse((costs[i] + estimate(p), i)));
        }
    }
    while let Some(Reverse((score, i))) = heap.pop() {
        let p = pos(i);
        if costs[i] + estimate(p) != score {
            continue;
        }
        if p.distance_squared(end) < REACH * REACH && open_line(&end_blocks, p, end, r) {
            let mut way = vec![end];
            let mut j = i;
            while j != usize::MAX {
                way.push(pos(j));
                j = prev[j];
            }
            way.reverse();
            let mut path = vec![start];
            let mut last = start;
            for pair in way.windows(2) {
                if !open_line(w, last, pair[1], r) {
                    last = pair[0];
                    path.push(last);
                }
            }
            path.push(end);
            return path;
        }
        for dy in [-1, 0, 1] {
            for dx in [-1, 0, 1] {
                let q = p + pt(dx as f32, dy as f32) * 4.;
                if q.x.abs() + r >= 609.5 || q.y.abs() + r >= 779.5 {
                    continue;
                }
                let j = (i as i32 + dy * WIDTH as i32 + dx) as usize;
                let diagonal = dx != 0 && dy != 0;
                let cost = costs[i] + if diagonal { 14 } else { 10 };
                if cost >= costs[j] || !free[j] {
                    continue;
                }
                if diagonal
                    && (!free[(i as i32 + dx) as usize]
                        || !free[(i as i32 + dy * WIDTH as i32) as usize])
                {
                    continue;
                }
                prev[j] = i;
                costs[j] = cost;
                heap.push(Reverse((cost + estimate(q), j)));
            }
        }
    }
    vec![start, end]
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn round_restart_matches_the_report_countdown() {
        let mut g = Game {
            downed: incident::RESTART_READY - 0.01,
            ..Game::default()
        };
        assert!(g.step_ending(0., true) && g.event_active());
        g.downed = incident::RESTART_READY;
        assert!(g.step_ending(0., true) && !g.event_active());
        g.downed = incident::AUTO_RESTART - 0.01;
        assert!(g.step_ending(0., false) && g.event_active());
        g.downed = incident::AUTO_RESTART;
        assert!(g.step_ending(0., false) && !g.event_active());
    }
    #[test]
    fn fast_travel_respects_busy_states() {
        let mut g = Game::default();
        g.begin_vehicle_action(VehicleKind::Car, true);
        g.visit(34, true);
        assert_eq!(g.p, START);
        assert!(g.vehicle_action_active());
        g.step_vehicle_action(1.);
        g.downed = 1.;
        g.visit(35, true);
        assert_eq!(g.p, START);
    }
    #[test]
    fn library_desk_requires_stable_footing_and_no_pursuit() {
        let mut g = Game {
            p: library::CENTER + pt(0., 27.65),
            h: library::DECK,
            vy: 1.,
            ..Default::default()
        };
        g.request_interaction();
        assert!(!g.library.checked_out);
        g.vy = 0.;
        g.pursuit = Some(incident::Pursuit::new(g.p, &[]));
        g.request_interaction();
        assert!(!g.library.checked_out);
        g.pursuit = None;
        g.request_interaction();
        assert!(g.library.checked_out);
    }
    #[test]
    fn selected_landmark_remains_reachable_after_all_seven_stamps() {
        let mut g = Game {
            goal: 2,
            visited: 127,
            ..Default::default()
        };
        g.navigate(&[]);
        assert!(g.path.is_empty());
        g.select_stop(1);
        g.navigate(&[]);
        assert_eq!(g.path.last(), Some(&stop(1)));
        g.p = stop(1);
        g.check_in();
        g.navigate(&[]);
        assert!(g.path.is_empty());
        assert_eq!(g.visited, 127);
    }
    #[test]
    fn checkpoint_requires_a_real_arrival() {
        let mut g = Game {
            p: stop(2),
            h: 24.,
            ..Default::default()
        };
        g.check_in();
        assert_eq!(g.visited, 0);
        g.h = traversal::vehicle_ground(g.p);
        g.check_in();
        assert_eq!(g.visited, 4);
    }
    #[test]
    fn every_fast_arrival_has_the_right_floor_and_vehicle_clearance() {
        let scene = world();
        let mut blocked = Vec::new();
        for i in 0..zhiyuan::PLACES.len() {
            let mut g = Game {
                driving: true,
                ..Default::default()
            };
            g.visit(i, true);
            if (g.h - traversal::vehicle_ground(g.p)).abs() > 0.01
                || (g.driving && !g.vehicle_room(&scene, true))
            {
                blocked.push((i, g.h, traversal::vehicle_ground(g.p)));
            }
        }
        assert!(blocked.is_empty(), "{blocked:?}");
    }
    #[test]
    fn field_notes_require_the_book_and_two_distinct_places() {
        let mut g = Game::default();
        g.visit_garden();
        g.request_interaction();
        assert!(g.toast.contains("借阅"), "{}", g.toast);
        g.p = library::CENTER + pt(0., 27.6);
        g.h = library::DECK;
        g.request_interaction();
        for (site, progress) in [(0, "1 / 2"), (0, "1 / 2"), (2, "2 / 2")] {
            g.garden_stop = site;
            g.visit_garden();
            g.request_interaction();
            assert!(g.toast.contains(progress), "{}", g.toast);
        }
        g.p = library::CENTER + pt(0., 27.6);
        g.h = library::DECK;
        g.request_interaction();
        assert!(!g.library.checked_out && g.toast.contains("植物观察员"));
    }
    #[test]
    fn four_signature_dishes_are_collectible_even_during_heal_cooldown() {
        let mut g = Game {
            health: 10.,
            ..Default::default()
        };
        for (num, (hall, window)) in [(12, 2), (12, 2), (32, 0), (33, 0), (41, 2)]
            .into_iter()
            .enumerate()
        {
            let place = zhiyuan::PLACES[hall];
            g.p = place.center + pt((window as f32 - 2.) * 5.9, place.depth * 0.5 - 15.);
            g.h = traversal::vehicle_ground(g.p);
            g.request_interaction();
            assert!(
                g.toast.contains(&format!("{} / 4", num.max(1))),
                "{}",
                g.toast
            );
            assert_eq!(g.health, 45.);
        }
        assert!(g.toast.contains("南湖食客"));
    }
    #[test]
    fn lap_starts_on_foot_and_requires_the_whole_track() {
        let mut g = Game {
            p: sports::runner(0.).0,
            ..Default::default()
        };
        g.request_interaction();
        assert!(g.toast.contains("起跑"), "{}", g.toast);
        for i in 1..=800 {
            g.p = sports::runner(i as f32 * TAU / 800.).0;
            g.time += 0.1;
            g.check_in();
        }
        assert!(g.toast.contains("完赛"), "{}", g.toast);
        g.request_interaction();
        g.p = STADIUM;
        g.check_in();
        assert!(g.toast.contains("离开跑道"));
    }
    #[test]
    fn all_routes_fit_on_foot_and_by_car() {
        let s = world();
        for r in [0.38, 2.2] {
            for a in 0..=7 {
                for b in 0..7 {
                    let start = if a == 7 { START } else { stop(a) };
                    let path = route(&s.walls, start, stop(b), r);
                    assert_eq!(path.first(), Some(&start));
                    assert_eq!(path.last(), Some(&stop(b)));
                    for pair in path.windows(2) {
                        let arrived = slide(&s.walls, pair[0], pair[1] - pair[0], r);
                        assert!(
                            arrived.distance(pair[1]) < 0.05,
                            "{a} to {b} for {r} failed at {arrived:?} via {path:?}"
                        );
                    }
                }
            }
        }
    }
    #[test]
    fn route_planner_avoids_the_raised_library_and_boundary() {
        let s = world();
        let p = slide(&s.walls, pt(0., 80.), pt(0., -140.), 0.38);
        let foot = library::CENTER.y + library::STAIR_END;
        assert!((0.25..0.6).contains(&(p.y - foot)));
        assert!(slide(&s.walls, pt(0., 755.), pt(0., 200.), 2.2).y < 780.);
    }
    #[test]
    fn lower_library_approaches_navigate_out_to_the_pavement() {
        let s = world();
        for side in [-1., 1.] {
            for p in [
                pt(side * 17., 50.),
                pt(side * 54., 20.),
                pt(side * 54., -20.),
            ] {
                let mut g = Game {
                    p: library::CENTER + p,
                    goal: 0,
                    ..Default::default()
                };
                g.navigate(&s.walls);
                let exit = g.path[1] - library::CENTER;
                if p.y > library::APRON {
                    assert!(exit.y > library::STAIR_END && exit.x == p.x);
                } else {
                    assert!(exit.x.abs() > library::BASE_X && exit.y == p.y);
                }
                assert_eq!(g.path.last(), Some(&stop(0)));
            }
        }
    }
    #[test]
    fn south_library_exit_routes_keep_to_the_nearest_clear_flight() {
        let s = world();
        let stone = Block {
            p: library::CENTER + pt(0., (library::APRON + library::NAME_END) * 0.5),
            r: pt(
                library::NAME_HALF,
                (library::NAME_END - library::APRON) * 0.5,
            ),
        };
        for side in [-1., 1.] {
            for start in [
                pt(side, 30.),
                pt(side * 2., 47.5),
                pt(side * 6.2, 50.),
                pt(side * (library::NAME_HALF + 0.32), library::NAME_END + 0.01),
                pt(side * 2., 55.),
            ] {
                let mut g = Game {
                    p: library::CENTER + start,
                    h: library::DECK,
                    goal: 0,
                    ..Default::default()
                };
                g.navigate(&s.walls);
                assert_eq!(g.path.last(), Some(&stop(0)));
                let exit = library::CENTER + pt(0., library::ARRIVAL);
                if start.y >= library::NAME_END + 1. {
                    assert_eq!(g.path[1], exit);
                } else {
                    assert!(g.path.iter().any(|p| {
                        let q = *p - library::CENTER;
                        q.x * side > library::NAME_HALF && q.y > library::NAME_END
                    }));
                }
                for pair in g.path.windows(2) {
                    assert!(
                        clear_segment(&[stone], pair[0], pair[1], 0.29),
                        "{start:?} via {:?}",
                        g.path
                    );
                }
            }
        }
    }
    #[test]
    fn landmarks_match_relative_positions() {
        let library = stop(1);
        assert!(stop(0).y > library.y && stop(2).y < library.y);
        assert!(stop(3).y < stop(2).y);
        assert!(stop(4).x > library.x && stop(4).y < stop(3).y);
        assert!(stop(5).x < library.x && stop(5).y > stop(0).y);
        assert!(stop(6).y > stop(5).y);
    }
    #[test]
    fn trial_accepts_any_order_and_ignores_repeat_visits() {
        let mut game = Game {
            trial: true,
            elapsed: 62.75,
            ..Game::default()
        };
        for i in [2, 2, 4, 6, 0, 5, 1, 3] {
            game.p = stop(i);
            game.check_in();
            if game.visited != 127 {
                assert_eq!(game.visited & (1 << game.goal), 0);
            }
        }
        assert_eq!(game.visited, 127);
        assert!(game.toast.contains("62.75"));
        game.navigate(&[]);
        assert!(game.path.is_empty());
    }
    #[test]
    fn return_from_commute_clears_the_loan_and_obsolete_start_prompt() {
        let mut g = Game::default();
        g.start_ride(&[], 1);
        assert!(g.bike && g.challenge.is_some() && g.commuting);
        g.return_to_start();
        assert_eq!(g.p, START);
        assert!(!g.bike && g.challenge.is_none() && !g.commuting);
        assert!(g.path.is_empty() && g.toast.contains("挑战已结束"));
        g.driving = true;
        g.return_to_start();
        assert!(g.driving && !g.toast.contains("通学"));
    }

    #[test]
    fn vehicle_mount_and_dismount_actions_finish_in_order() {
        let mut g = Game::default();
        g.begin_vehicle_action(VehicleKind::Bike, true);
        assert!(g.vehicle_action_active() && g.vehicle_action_pose().is_some());
        for _ in 0..100 {
            if !g.step_vehicle_action(0.01) {
                break;
            }
        }
        assert!(g.bike && !g.driving && g.vehicle_action.is_none());
        g.vehicle_pending = Some(VehicleKind::Scooter);
        g.vehicle_action = Some(VehicleAction {
            kind: VehicleKind::Bike,
            entering: false,
            timer: 0.,
            service: None,
        });
        for _ in 0..200 {
            if !g.step_vehicle_action(0.01) {
                break;
            }
        }
        assert!(g.scooter && g.bike && !g.driving && g.vehicle_action.is_none());
    }
    #[test]
    fn mount_action_is_snappy_supports_early_cancel_and_invasion_vehicles_are_faster() {
        const { assert!(VEHICLE_ACTION_TIME <= 0.40) };
        let mut g = Game::default();
        g.begin_vehicle_action(VehicleKind::Car, true);
        assert!(g.step_vehicle_action_with_cancel(VEHICLE_ACTION_TIME * 0.5, true));
        assert!(!g.driving && g.vehicle_action_active());
        // After 68% of the transition, movement input cancels the settle tail immediately.
        assert!(!g.step_vehicle_action_with_cancel(VEHICLE_ACTION_TIME * 0.25, true));
        assert!(g.driving && !g.vehicle_action_active());

        // Invasion mode bikes reach significantly higher top speed than Daily mode.
        let mut daily = Game {
            bike: true,
            mode: PlayMode::Daily,
            ..Default::default()
        };
        let mut raid = Game {
            bike: true,
            mode: PlayMode::Invasion,
            ..Default::default()
        };
        for _ in 0..240 {
            daily.ride(-Vec2::Y, street::Drive::Boost, false, true, 1. / 60.);
            raid.ride(-Vec2::Y, street::Drive::Boost, false, true, 1. / 60.);
        }
        assert!(
            raid.velocity.length() > daily.velocity.length() * 1.4,
            "invasion bike should be much faster: daily={} raid={}",
            daily.velocity.length(),
            raid.velocity.length()
        );
    }
    #[test]
    fn every_vehicle_can_switch_to_both_others_without_double_mounts() {
        use VehicleKind::*;
        let scene = world();
        for first in [Car, Bike, Scooter] {
            for second in [Car, Bike, Scooter] {
                let mut game = Game::default();
                game.request_vehicle(first, &scene);
                assert!(game.vehicle_action_active(), "{first:?}");
                game.step_vehicle_action(1.);
                assert_eq!(game.current_vehicle(), Some(first));
                game.request_vehicle(second, &scene);
                game.request_vehicle(first, &scene);
                assert!(game.vehicle_action_active());
                assert_eq!(game.step_vehicle_action(1.), first != second);
                assert_eq!(game.current_vehicle(), None);
                game.step_vehicle_action(1.);
                assert_eq!(game.current_vehicle(), (first != second).then_some(second));
                assert!(game.vehicle_pending.is_none());
            }
        }
    }
    #[test]
    fn switching_during_a_pursuit_still_checks_room_and_keeps_the_chase() {
        let mut g = Game {
            bike: true,
            ..Default::default()
        };
        let mut scene = Scene::stage();
        scene.cube(START.x, 1., START.y - 1.9, 2., 2., 0.1, 0xffffff);
        g.request_vehicle(VehicleKind::Car, &scene);
        assert!(g.bike && !g.vehicle_action_active());
        g.bike = false;
        g.pursuit = Some(incident::Pursuit::new(g.p, &[]));
        g.request_vehicle(VehicleKind::Car, &scene);
        assert!(!g.vehicle_action_active());
        let open = Scene::default();
        for kind in [
            VehicleKind::Car,
            VehicleKind::Bike,
            VehicleKind::Scooter,
            VehicleKind::Car,
        ] {
            g.request_vehicle(kind, &open);
            assert!(g.vehicle_action_active());
            while g.step_vehicle_action(0.1) {}
            assert_eq!(g.current_vehicle(), Some(kind));
            assert!(g.pursuit.is_some() && !g.can_travel());
        }
        g.request_vehicle(VehicleKind::Car, &open);
        g.step_vehicle_action(1.);
        assert!(g.current_vehicle().is_none() && g.pursuit.is_some());
    }
    #[test]
    fn trial_marks_point_forward_on_both_sides_of_a_turn() {
        let mut g = Game::default();
        g.path = vec![g.p, g.p + pt(0., -11.), g.p + pt(30., -11.)];
        let mut marks = vec![];
        g.course_marks(|p, d| marks.push((p - g.p, d)));
        assert!(marks.iter().any(|&(p, d)| p.x == 0. && d == -Vec2::Y));
        assert!(marks.iter().any(|&(p, d)| p.x > 0. && d == Vec2::X));
        assert!(
            marks
                .iter()
                .all(|(p, _)| p.length() <= 27. && p.length() >= 3.)
        );
    }
    #[test]
    fn best_time_and_camera_survive_restarts_but_checkpoints_reset() {
        let mut g = Game::default();
        g.chase.free = true;
        for seconds in [85., 95., 81.] {
            g.reset_round(true);
            assert_eq!(g.visited, 0);
            assert_eq!(g.goal, 2);
            assert!(g.chase.free);
            g.elapsed = seconds;
            for _ in 0..7 {
                g.p = stop(g.goal);
                g.check_in();
            }
            assert_eq!(g.visited, 127);
            assert_eq!(g.best_trial, Some(seconds.min(85.)));
        }
        g.reset_round(false);
        assert_eq!(g.best_trial, Some(81.));
        assert_eq!(trial_clock(59.999), "01 : 00.00");
    }
    #[test]
    fn scale_and_map_selection() {
        assert!((715. ..750.).contains(&landmarks::SOUTH.length()));
        assert!((590. ..645.).contains(&GATE.length()));
        assert!((635. ..680.).contains(&STADIUM.length()));
        for k in [0.19, 0.37, 0.63] {
            assert!(marker(0, Vec2::ZERO, k).distance(marker(1, Vec2::ZERO, k)) > 24.);
        }
    }
    #[test]
    fn all_destination_routes_and_free_travel() {
        let scene = world();
        let mut g = Game::default();
        g.visit_zhiyuan();
        let entrance = g.p;
        assert!(clear(&scene.walls, entrance, 2.2));
        assert!(entrance.x < stop(1).x && entrance.y > zhiyuan::PLACES[7].approach().y);
        for (i, place) in zhiyuan::PLACES.iter().enumerate() {
            let to = place.approach();
            for radius in [0.38, 2.2] {
                assert!(
                    clear(&scene.walls, to, radius),
                    "{} blocked at {to:?}",
                    place.name
                );
                for (from, to) in [(entrance, to), (START, to), (to, entrance)] {
                    let path = route(&scene.walls, from, to, radius);
                    for pair in path.windows(2) {
                        let end = slide(&scene.walls, pair[0], pair[1] - pair[0], radius);
                        assert!(
                            end.distance(pair[1]) < 0.05,
                            "{} via {path:?} blocked at {end:?} for {radius}",
                            place.name
                        );
                    }
                }
            }
            g.p = to;
            g.h = traversal::vehicle_ground(to);
            g.dorm = Some(i);
            g.check_in();
            assert_eq!(g.dorm, None);
            assert_eq!(g.visited, 0);
        }
        g.trial = true;
        g.p = START;
        g.visit_zhiyuan();
        assert_eq!(g.p, START);
        assert_eq!(g.dorm, Some(0));
    }
    #[test]
    fn meshes_fit_renderer() {
        let scene = world();
        assert!(!scene.bounds.is_empty());
        assert_eq!(scene.parts.len(), scene.bounds.len());
        for m in scene.parts {
            assert!(m.indices.len() < 5000);
            assert!(m.indices.iter().all(|&i| (i as usize) < m.vertices.len()));
        }
    }
}
