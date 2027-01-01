//! Deterministic views for verifying the playable scene. Use --survey DIR
//! --extraction --defense. Advance normal lane motion and tower shots; no
//! input polling or persistent inventory is involved.
use super::*;

impl Game {
    pub(in crate::invasion::extraction) fn defense_photo(
        &mut self,
        idx: usize,
        scene: &Scene,
        time: Option<f32>,
    ) -> Camera3D {
        self.deploy_defense(if idx == 11 { 0 } else { 2 });
        self.step_insertion(0., scene, true);
        self.map = idx == 7;
        let center = library::CENTER;
        let (p, yaw, pitch) = match idx {
            0 => (self.p, self.yaw, -0.033),
            1 => (center + pt(0.5, -32.), PI, 0.034),
            2 => (center + pt(2.3, -24.), PI + 0.24, 0.023),
            3 => (pt(0., -253.), 0., -0.023),
            4 | 7 => (pt(24., -123.), -0.10, 0.072),
            5 => (center + pt(42., -48.), 0.12, 0.245),
            6 => (center + pt(-2., -21.), 0.17, 0.025),
            8 => (pt(19., -126.), 0.58, 0.1),
            11 => (
                pt(
                    -3. + 3. * time.unwrap_or(0.),
                    -153. + 2. * time.unwrap_or(0.),
                ),
                PI,
                0.066,
            ),
            12 => (pt(23., -137.), 0., 0.145),
            19 => (pt(0., -128.), 0., 0.18),
            20 => (pt(-21., -117.), -0.05, 0.07),
            21 => (
                center + pt(-library::NORTH_STAIR_X, library::NORTH_LANDING_Z),
                0.,
                0.34,
            ),
            _ => (center + pt(-2., -21.), 0.21, 0.025),
        };
        self.p = p;
        self.h = floor(p);
        self.yaw = yaw;
        self.face = yaw;
        self.head_pitch = pitch - 0.06;
        self.pitch = pitch;
        let r = &mut self.raid;
        r.player = p;
        r.player_h = self.h;
        r.player_eye_h = self.h + 1.64;
        let s = r.sortie.as_mut().unwrap();
        s.notice_time = 0.;
        let d = s.defense.as_mut().unwrap();
        if idx == 1 {
            r.mini_frogs.retain(|f| hall::inside(f.pos));
            d.visited = true;
        }
        if matches!(idx, 20 | 21) {
            r.mini_frogs.clear();
            d.visited = true;
            d.relaxed = true;
            s.value = 2000;
            d.cash = s.bank + s.value;
            d.launch();
            let frames = if idx == 20 { 12 * 60 } else { 21 * 60 };
            for _ in 0..frames {
                r.advance_defense(1. / 60., None, 80);
                r.time += 1. / 60.;
            }
        } else if idx == 19 {
            r.mini_frogs.clear();
            d.visited = true;
            d.wave = 3;
            r.mini_frogs_defeated = 37;
            s.value = 5500;
            d.cash = s.bank + s.value;
            s.drop_pack(p + pt(-2., -6.), true);
            s.drop_pack(p + pt(3., -11.), false);
            s.drop_pack(p + pt(-7., -16.), false);
            s.notice_time = 0.;
            r.defense_progress(0., false);
            r.defense_progress(4.5, false);
        } else if idx == 17 || idx == 18 {
            self.p = pt(0., -129.);
            self.h = floor(self.p);
            self.yaw = 0.;
            self.face = 0.;
            self.head_pitch = 0.035;
            r.mini_frogs.clear();
            d.wave = 4;
            d.begin();
            d.spawn(16., &mut r.mini_frogs, &mut r.next_entity_id);
            let captain = d
                .runners
                .iter_mut()
                .find(|rr| rr.troop == Troop::Boss)
                .unwrap();
            let id = captain.id;
            r.mini_frogs.retain(|f| f.id == id);
            let f = &mut r.mini_frogs[0];
            f.pos = self.p - pt(0.55, 4.2);
            f.yaw = -0.15;
            f.hop_phase = 0.95;
            if idx == 18 {
                captain.windup = 0.26;
                captain.aim = self.p;
            }
        } else if idx >= 13 {
            r.mini_frogs.clear();
            d.visited = true;
            d.wave = 9;
            d.reward(123);
            d.plan.choices = Some([3, 8, 6]);
            d.pick(0);
            d.plan.lift = 1.;
            s.value = 6500;
            d.cash = s.bank + s.value;
            d.plan.timer = 0.;
            for (kind, x, z) in [
                (0, -22., -130.),
                (2, -23., -118.),
                (1, 24., -127.),
                (4, 20., -116.),
                (3, -32., -132.),
                (9, 20., -140.),
            ] {
                d.place(kind, pt(x, z), PI);
            }
            d.plan.timer = 0.;
            if idx == 13 {
                d.plan.selected = Some(1);
                d.plan.kind = 2;
            }
            if idx == 14 {
                d.command(plan::Action::Focus(2));
                d.plan.ghost = Some((center + pt(0., -28.), true));
            }
            if idx == 16 {
                d.command(plan::Action::Focus(1));
            }
            if idx == 15 {
                d.launch();
                self.p = pt(-24., -110.);
                self.h = floor(self.p);
                self.yaw = 0.;
                self.face = 0.;
                self.head_pitch = 0.01;
                for _ in 0..960 {
                    r.advance_defense(1. / 60., None, 80);
                    r.time += 1. / 60.;
                }
            }
        } else if idx == 12 {
            // Show one mixed patrol at inspection distance, using live
            // poses, equipment and the same heal cycle as a normal wave.
            d.wave = 2;
            d.begin();
            r.mini_frogs.clear();
            d.spawn(6., &mut r.mini_frogs, &mut r.next_entity_id);
            r.mini_frogs
                .retain(|f| d.runners.iter().skip(1).step_by(2).any(|rr| rr.id == f.id));
            for (i, f) in r.mini_frogs.iter_mut().enumerate() {
                f.pos = pt(19.6 + i as f32 * 2.2, -149.);
                f.hp -= 12.;
                let runner = d.runners.iter_mut().find(|rr| rr.id == f.id).unwrap();
                runner.step = 8;
                runner.heal_cd = 1.12;
            }
            for _ in 0..(time.unwrap_or(1.26) * 60.).round() as usize {
                // A slow, side-by-side pass for viewing all four outfits.
                for rr in &mut r.sortie.as_mut().unwrap().defense.as_mut().unwrap().runners {
                    rr.slow = 1.;
                }
                r.advance_defense(1. / 60., None, 80);
                r.time += 1. / 60.;
            }
        } else if idx >= 2 && idx != 11 {
            r.mini_frogs.clear();
            d.visited = true;
            r.mini_frogs_defeated = 6;
            if idx == 2 {
                r.defense_progress(0., false);
                let d = r.sortie.as_mut().unwrap().defense.as_mut().unwrap();
                d.plan.lift = 1.;
                d.plan.choices = Some([3, 8, 6]);
                if let Some(time) = time
                    && time > 1.
                {
                    d.pick(2);
                    d.quick(0);
                }
            } else {
                d.wave = 3;
                d.cleared = 3;
                d.flawless = 1;
                d.kills_at_clear = r.mini_frogs_defeated;
                d.begin();
                s.value = 3000;
                d.cash = s.bank + s.value;
                for n in 0..3 {
                    d.quick(n);
                }
                let seconds = match idx {
                    3 => 1.85,
                    4 | 7 => 15.05,
                    5 => 26.4,
                    6 => 35.,
                    8 => 15.6,
                    _ => 58.,
                };
                for _ in 0..(time.unwrap_or(seconds) * 60.).round() as i32 {
                    if r.finished() {
                        break;
                    }
                    r.advance_defense(1. / 60., None, 80);
                    r.defense_progress(1. / 60., false);
                    r.time += 1. / 60.;
                }
                if idx == 9 && !r.finished() {
                    r.finish_defense(false);
                }
                if idx == 10 {
                    r.outcome = Result::Fighting;
                    let s = r.sortie.as_mut().unwrap();
                    s.bank = self.extraction_bank;
                    let d = s.defense.as_mut().unwrap();
                    d.hp = 38.;
                    d.wave = 10;
                    d.cleared = 10;
                    d.flawless = 7;
                    d.pending = 0;
                    s.value = 5000;
                    d.cash = (i64::from(s.bank) + d.net(s.value)).max(0) as u32;
                    r.mini_frogs.clear();
                    r.finish_defense(true);
                }
            }
        }
        self.sortie_camera(scene)
    }
}

impl Game {
    // The first clip uses the real rope approach. The second starts at
    // the lobby doors and sends ordinary aim, fire and reload inputs.
    pub(in crate::invasion::extraction) fn assault_photo(
        &mut self,
        idx: usize,
        scene: &Scene,
    ) -> Camera3D {
        if idx < 135 {
            self.deploy_defense(0);
            self.step_insertion(idx as f32 / 30., scene, false);
        } else {
            self.defense_photo(1, scene, None);
            let eye = xyz(self.p, self.raid.player_eye_h);
            let delta = self.raid.mini_frogs[0].center() - eye;
            self.yaw = delta.x.atan2(-delta.z);
            self.face = self.yaw;
            self.head_pitch = -delta.y.atan2(delta.xz().length()) - 0.06;
            for step in 0..(idx - 135) * 2 {
                self.raid.ads_toggled = (24..91).contains(&step);
                self.photo_step(
                    scene,
                    1. / 60.,
                    Input {
                        fire: (45..73).contains(&step),
                        reload: step == 112,
                        ..Default::default()
                    },
                );
            }
        }
        self.camera(&scene.walls)
    }
}

#[test]
fn scripted_lobby_burst_hits_the_garrison_without_touching_the_save() {
    let scene = campus::world();
    let mut game = Game::default();
    let stock = game.store;
    game.assault_photo(12, &scene);
    assert!(game.raid.dropping() && game.raid.defending());
    game.assault_photo(202, &scene);
    assert!(game.raid.defending() && !game.raid.dropping());
    assert!(!game.campus_npcs());
    assert!((0..street::POSTS.len()).all(|i| game.raid.responder(i).is_none()));
    let mut actors = Scene::stage();
    game.draw_people(&mut actors, game.p, |_| {
        panic!("ambient NPC during defense")
    });
    assert!(game.raid.mini_frogs_defeated > 0);
    assert!(game.raid.magazine.reloading());
    assert_eq!(game.store, stock);
}
