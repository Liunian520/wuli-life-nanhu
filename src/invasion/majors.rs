//! Fictional combat abilities inspired by 80 real WHUT undergraduate majors across 10 disciplines.
use super::*;

pub(crate) struct Group {
    pub name: &'static str,
    pub tint: u32,
    pub weapon: &'static str,
    pub style: &'static str,
    pub interval: f32,
    pub power: f32,
    pub count: i32,
    pub stagger_mult: f32,
}

#[rustfmt::skip]
pub(crate) const GROUPS: [Group; 10] = [
    group("材料化工", 0x5be3b6, "晶棱双弹", "两枚晶体交叉穿刺", 0.28, 6.0, 2, 1.10),
    group("土木建筑", 0xffc465, "岩芯重炮", "重型炮弹，破招效率极高", 0.54, 24.0, 1, 1.85),
    group("汽车机电", 0xff9263, "飞轮连射", "高速连发，持续火力压制", 0.115, 4.4, 1, 1.00),
    group("船海交通", 0x63caff, "三叉浪涌", "三道水箭扇形齐射", 0.43, 5.8, 3, 1.15),
    group("计算智能", 0xb998ff, "并行脉冲", "四束脉冲从两侧合击", 0.48, 5.0, 4, 1.10),
    group("信息电气", 0x7eeaff, "电弧双轨", "双轨高压电弧快速交替", 0.21, 4.1, 2, 1.15),
    group("资环化生", 0x8be271, "元素爆弹", "爆裂弹丸，附带高额破防", 0.42, 17.5, 1, 1.55),
    group("经管物流", 0xffdf74, "星币投送", "曲线抛射，额外积攒合击能量", 0.34, 11.5, 1, 1.00),
    group("数理力学", 0x88b4ff, "轨道穿光", "高速穿透射线，蓄能破招", 0.46, 20.5, 1, 1.70),
    group("文法艺设", 0xff9ac1, "流彩画笔", "三色笔触交织追踪", 0.38, 5.0, 3, 1.05),
];

#[allow(clippy::too_many_arguments)]
const fn group(
    name: &'static str,
    tint: u32,
    weapon: &'static str,
    style: &'static str,
    interval: f32,
    power: f32,
    count: i32,
    stagger_mult: f32,
) -> Group {
    Group {
        name,
        tint,
        weapon,
        style,
        interval,
        power,
        count,
        stagger_mult,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Effect {
    Guard,
    Repair,
    Shield,
    Counter,
    Heal,
    Charge,
    Freeze,
    Slow,
    Scan,
    Race,
    Clones,
    Hit,
    Volley,
    Rally,
    Cool,
    Dash,
    Rapid,
    Disrupt,
    Beam,
    Quake,
    Overdrive,
}
use Effect::*;
impl Effect {
    fn label(self) -> &'static str {
        match self {
            Guard => "抵挡下一次楼体破坏",
            Repair => "修复一处楼体，完好时加盾",
            Shield => "免疫伤害 5 秒",
            Counter => "6 秒内受击免伤并反击",
            Heal => "恢复 45 点体力",
            Charge => "获得 40 点合击能量",
            Freeze => "暂停奶蛙动作 2 秒",
            Slow => "减慢奶蛙动作 6 秒",
            Scan => "全队增伤 75% 持续 4 秒",
            Race => "召唤赛车撞击奶蛙",
            Clones => "两个分身协同开火 4 秒",
            Hit => "瞬间造成 135 点伤害",
            Volley => "释放十二枚追踪弹",
            Rally => "学生支援频率提升至三倍 7 秒",
            Cool => "六队支援冷却缩短 7 秒",
            Dash => "6 秒内闪避冷却减至半秒",
            Rapid => "普攻射速翻倍 5 秒",
            Disrupt => "打断蓄力，未蓄力时造成重击",
            Beam => "穿透光束造成 155 点高破招伤害",
            Quake => "震荡冲击直接削减 55% 破招条并造成 95 伤害",
            Overdrive => "5 秒内普攻伤害提升 50%",
        }
    }
}

pub(crate) struct Major {
    pub name: &'static str,
    pub skill: &'static str,
    pub cd: u8,
    effects: [Effect; 2],
}
impl Major {
    pub fn lines(&self) -> [&'static str; 2] {
        self.effects.map(Effect::label)
    }
}
const fn job(name: &'static str, skill: &'static str, cd: u8, a: Effect, b: Effect) -> Major {
    Major {
        name,
        skill,
        cd,
        effects: [a, b],
    }
}

pub(crate) const PER_GROUP: usize = 8;
#[rustfmt::skip]
pub(crate) const MAJORS: [Major; GROUPS.len() * PER_GROUP] = [
    // 0: 材料化工
    job("材料科学与工程", "晶格壁垒", 18, Guard, Counter),
    job("材料物理", "相变冻结", 13, Freeze, Volley),
    job("材料化学", "催化连锁", 16, Scan, Rapid),
    job("无机非金属材料工程", "陶瓷护甲", 17, Shield, Guard),
    job("高分子材料与工程", "弹性回路", 12, Counter, Dash),
    job("复合材料与工程", "自愈纤维", 21, Repair, Shield),
    job("新能源材料与器件", "储能薄膜", 15, Charge, Overdrive),
    job("纳米材料与技术", "微粒风暴", 14, Volley, Overdrive),

    // 1: 土木建筑
    job("土木工程", "逆向重建", 21, Repair, Hit),
    job("建筑学", "空间折叠", 18, Guard, Freeze),
    job("城乡规划", "紧急疏散", 15, Rally, Dash),
    job("道路桥梁与渡河工程", "飞架长桥", 16, Guard, Race),
    job("给排水科学与工程", "高压水幕", 13, Slow, Volley),
    job("工程管理", "工期压缩", 21, Repair, Cool),
    job("智能建造", "模块拼装", 19, Repair, Overdrive),
    job("建筑环境与能源应用工程", "热流屏障", 15, Shield, Quake),

    // 2: 汽车机电
    job("车辆工程", "双擎超车", 13, Race, Rapid),
    job("机械工程", "重锤过载", 14, Disrupt, Quake),
    job("智能制造工程", "柔性产线", 15, Clones, Rally),
    job("机器人工程", "机群出击", 15, Clones, Volley),
    job("能源与动力工程", "涡轮增压", 12, Rapid, Overdrive),
    job("汽车服务工程", "闪电进站", 13, Race, Heal),
    job("工业工程", "精益协作", 14, Cool, Volley),
    job("测控技术与仪器", "精准校准", 14, Scan, Beam),

    // 3: 船海交通
    job("船舶与海洋工程", "深海涡旋", 16, Slow, Disrupt),
    job("轮机工程", "全速推进", 14, Overdrive, Rapid),
    job("航海技术", "破浪领航", 12, Dash, Volley),
    job("港口航道与海岸工程", "防波堤", 18, Guard, Slow),
    job("海事管理", "封航令", 15, Freeze, Rally),
    job("导航工程", "北斗引航", 13, Scan, Dash),
    job("交通运输", "全线驰援", 13, Race, Rally),
    job("交通工程", "信号优先", 15, Race, Freeze),

    // 4: 计算智能
    job("计算机科学与技术", "多核并发", 17, Clones, Rapid),
    job("软件工程", "版本回滚", 21, Repair, Charge),
    job("人工智能", "预测干扰", 16, Scan, Disrupt),
    job("数据科学与大数据技术", "聚类追踪", 14, Scan, Volley),
    job("物联网工程", "全网感知", 15, Scan, Beam),
    job("信息安全", "防火墙", 16, Guard, Counter),
    job("信息管理与信息系统", "资源调度", 16, Cool, Rally),
    job("地理信息科学", "地形扫描", 15, Quake, Slow),

    // 5: 信息电气
    job("电子信息工程", "脉冲阵列", 13, Hit, Volley),
    job("通信工程", "全频广播", 14, Rally, Charge),
    job("电气工程及其自动化", "雷霆反击", 14, Counter, Beam),
    job("自动化", "闭环控制", 15, Freeze, Rapid),
    job("微电子科学与工程", "芯片超频", 15, Cool, Overdrive),
    job("集成电路设计与集成系统", "逻辑门阵列", 16, Clones, Shield),
    job("光电信息科学与工程", "聚焦激光", 14, Beam, Overdrive),
    job("信息工程", "信道增益", 13, Charge, Scan),

    // 6: 资环化生
    job("化学工程与工艺", "链式反应", 14, Overdrive, Volley),
    job("制药工程", "高效制剂", 14, Heal, Shield),
    job("应用化学", "试剂中和", 15, Disrupt, Slow),
    job("生物技术", "细胞再生", 18, Repair, Heal),
    job("矿物加工工程", "磁选震荡", 14, Quake, Hit),
    job("采矿工程", "定向爆破", 15, Quake, Beam),
    job("环境工程", "生态净化", 16, Heal, Slow),
    job("安全工程", "应急防线", 16, Guard, Shield),

    // 7: 经管物流
    job("物流工程", "应急空投", 13, Heal, Charge),
    job("物流管理", "同城速递", 14, Heal, Cool),
    job("金融学", "风险对冲", 15, Counter, Charge),
    job("经济学", "宏观调控", 15, Rally, Overdrive),
    job("国际经济与贸易", "跨境补给", 14, Charge, Shield),
    job("电子商务", "秒杀连击", 13, Rapid, Charge),
    job("工商管理", "统筹调度", 15, Cool, Rally),
    job("会计学", "精准核算", 14, Beam, Charge),

    // 8: 数理力学
    job("数学与应用数学", "概率坍缩", 15, Beam, Scan),
    job("信息与计算科学", "矩阵求解", 14, Volley, Cool),
    job("统计学", "显著暴击", 14, Overdrive, Hit),
    job("应用物理学", "量子隧穿", 13, Dash, Beam),
    job("工程力学", "应力集中", 14, Quake, Disrupt),
    job("理论与应用力学", "动量反冲", 15, Counter, Quake),
    job("电子科学与技术", "高频谐振", 13, Rapid, Beam),
    job("储能科学与工程", "超容爆发", 16, Charge, Overdrive),

    // 9: 文法艺设
    job("动画", "逐帧定格", 16, Clones, Freeze),
    job("工业设计", "原型迭代", 16, Guard, Volley),
    job("产品设计", "应急套件", 15, Shield, Heal),
    job("视觉传达设计", "高光聚焦", 14, Scan, Overdrive),
    job("环境设计", "景观重塑", 20, Repair, Slow),
    job("网络与新媒体", "全校直播", 15, Scan, Rally),
    job("法学", "临时禁令", 16, Disrupt, Shield),
    job("汉语言文学", "笔墨生风", 13, Volley, Dash),
];

#[derive(Default)]
pub(super) struct Career {
    pub id: usize,
    pub cooldown: f32,
    pub freeze: f32,
    pub counter: f32,
    pub dash: f32,
    pub rally: f32,
    pub rapid: f32,
    pub overdrive: f32,
    pub beam_fx: f32,
    pub flare: f32,
}
impl Career {
    pub fn tick(&mut self, dt: f32) {
        for t in [
            &mut self.cooldown,
            &mut self.freeze,
            &mut self.counter,
            &mut self.dash,
            &mut self.rally,
            &mut self.rapid,
            &mut self.overdrive,
            &mut self.beam_fx,
            &mut self.flare,
        ] {
            *t = (*t - dt).max(0.);
        }
    }
}

impl Raid {
    pub(crate) fn major(&self) -> &'static Major {
        &MAJORS[self.career.id % MAJORS.len()]
    }
    pub(super) fn group(&self) -> &'static Group {
        &GROUPS[(self.career.id % MAJORS.len()) / PER_GROUP]
    }

    pub(super) fn professional(&mut self) {
        if self.career.cooldown > 0. {
            return;
        }
        let major = self.major();
        let tint = self.group().tint;
        let mp_cost = 22.;
        if self.mana < mp_cost {
            self.tell("蓝量不足（专业技能需 22 MP）");
            return;
        }
        self.mana = (self.mana - mp_cost).max(0.);
        self.career.cooldown = major.cd as f32;
        self.career.flare = 1.05;
        self.skill_fx_kind = match major.effects[0] {
            Guard | Shield | Counter => SkillFxKind::ShieldDome,
            Beam | Scan | Disrupt => SkillFxKind::PlasmaCannon,
            Quake | Slow | Freeze => SkillFxKind::VortexQuake,
            Repair | Heal | Charge => SkillFxKind::RestoreSigil,
            _ => SkillFxKind::BladeBarrage,
        };
        self.add_style(12.);
        self.start_cast(traversal::CastKind::Skill, 0.65, tint);
        self.tell(major.skill);
        self.spawn_skill_burst(xyz(self.player, self.player_h + 1.4), tint);
        for fx in major.effects {
            match fx {
                Guard => {
                    self.guard = true;
                    self.armor = (self.armor + 25.).min(MAX_ARMOR);
                }
                Repair => {
                    if let Some(i) = self.broken.iter().position(|&b| b) {
                        self.broken[i] = false;
                        self.section_hp[i] = 100.;
                        self.spawn_repair_burst(section(i));
                    } else {
                        self.guard = true;
                    }
                }
                Shield => {
                    self.active[0] = self.active[0].max(5.);
                    self.armor = (self.armor + 30.).min(MAX_ARMOR);
                }
                Counter => self.career.counter = 6.,
                Heal => {
                    self.life = (self.life + 45.).min(100.);
                    self.mana = (self.mana + 25.).min(MAX_MANA);
                }
                Charge => {
                    self.charge = (self.charge + 40.).min(100.);
                    self.mana = (self.mana + 30.).min(MAX_MANA);
                }
                Freeze => self.career.freeze = 2.,
                Slow => self.active[2] = 6.,
                Scan => self.active[4] = self.active[4].max(4.),
                Race => {
                    if self.active[1] > 0.25 {
                        self.damage_typed(142., 1.6, DamageType::Physical, false);
                        self.spawn_hit_sparks(xyz(self.frog_pos, 10.), COLORS[1], 16);
                    }
                    self.launch = self.player;
                    self.active[1] = 1.;
                }
                Clones => self.active[5] = self.active[5].max(4.),
                Hit => {
                    let crit = self.try_crit_hit(true);
                    let cm = if crit { 2.0 } else { 1.0 };
                    self.damage_typed(135. * cm, 1.4, DamageType::Physical, crit);
                    self.push_burst(
                        xyz(self.frog_pos, 14.5),
                        0.45,
                        7.2,
                        tint,
                        BurstKind::Starburst,
                    );
                    self.spawn_hit_sparks(xyz(self.frog_pos, 14.), tint, 18);
                }
                Volley => {
                    for k in 0..12 {
                        self.fire_world_typed(
                            xyz(
                                self.player + dir(k as f32 * TAU / 12.) * 4.,
                                ground(self.player) + 2.5 + (k % 3) as f32,
                            ),
                            tint,
                            10.,
                            1.15,
                            ShotStyle::Blade,
                            DamageType::Magic,
                        );
                    }
                }
                Rally => self.career.rally = 7.,
                Cool => {
                    for t in &mut self.casts {
                        *t = (*t - 7.).max(0.);
                    }
                }
                Dash => {
                    self.dodge = 0.;
                    self.career.dash = 6.;
                }
                Rapid => self.career.rapid = 5.,
                Disrupt => {
                    let crit = self.try_crit_hit(true);
                    if self.charging() {
                        self.interrupt();
                    } else {
                        self.damage_typed(115., 1.6, DamageType::Physical, crit);
                        self.push_burst(
                            xyz(self.frog_pos, 15.),
                            0.45,
                            7.5,
                            tint,
                            BurstKind::Starburst,
                        );
                        self.spawn_hit_sparks(xyz(self.frog_pos, 15.), tint, 16);
                    }
                }
                Beam => {
                    self.career.beam_fx = 0.72;
                    let crit = self.try_crit_hit(true);
                    let cm = if crit { 2.0 } else { 1.0 };
                    self.damage_typed(155. * cm, 2.2 * cm, DamageType::Magic, crit);
                    self.push_burst(
                        xyz(self.frog_pos, 14.5),
                        0.55,
                        11.,
                        tint,
                        BurstKind::Starburst,
                    );
                    self.spawn_hit_sparks(xyz(self.frog_pos, 14.5), tint, 26);
                    self.sound = self.sound.max(0.55);
                }
                Quake => {
                    self.damage_typed(95., 1.8, DamageType::Physical, false);
                    self.add_stagger(BREAK * 0.55);
                    self.push_burst(xyz(self.frog_pos, 2.5), 0.65, 18., tint, BurstKind::Vortex);
                    self.spawn_landing_burst(self.frog_pos);
                    self.sound = self.sound.max(0.62);
                }
                Overdrive => {
                    self.career.overdrive = 5.;
                }
            }
        }
    }

    pub(super) fn shoot(&mut self, forward: Vec2) {
        let group_idx = (self.career.id % MAJORS.len()) / PER_GROUP;
        let style = match group_idx {
            0 | 3 | 9 => ShotStyle::Blade,
            1 | 6 => ShotStyle::Comet,
            5 | 8 => ShotStyle::Arc,
            _ => ShotStyle::Orb,
        };
        // Civil/Mechanical/Auto/Logistics use physical kinetic weapons; Science/CS/EE/Marine/Arts use magic energy.
        let dmg_type = match group_idx {
            1 | 2 | 7 => DamageType::Physical,
            _ => DamageType::Magic,
        };
        let g = self.group();
        self.shot = g.interval;
        self.start_cast(traversal::CastKind::Fire, 0.24, g.tint);
        let gain = if group_idx == 7 { 10.5 } else { 7. };
        self.charge = (self.charge + g.interval * gain).min(100.);
        self.mana = (self.mana + g.interval * 5.0).min(MAX_MANA);
        let power = g.power * if self.career.overdrive > 0. { 1.5 } else { 1. };
        let hand_base = self.player + forward * 0.55;
        let hand_y = self.player_h + 1.38;
        for copy in -1..=1 {
            if copy != 0 && self.active[5] <= 0. {
                continue;
            }
            for k in 0..g.count {
                let d = k as f32 - (g.count - 1) as f32 / 2.;
                let p = hand_base + forward.perp() * (copy as f32 * 2.4 + d * 0.74);
                let color = if copy != 0 {
                    COLORS[5]
                } else if group_idx == 9 {
                    COLORS[k as usize % COLORS.len()]
                } else {
                    g.tint
                };
                self.fire_world_typed(
                    xyz(p, hand_y),
                    color,
                    power,
                    g.stagger_mult,
                    style,
                    dmg_type,
                );
                self.shots.last_mut().unwrap().curve = d * 2.8;
            }
        }
    }
}
