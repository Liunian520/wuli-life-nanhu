//! Repeatable native inspection cameras, omitted from WebAssembly.
use super::*;
use std::fmt::Write;
pub fn fps_shots(g: &mut Game, scene: &Scene) -> Vec<(String, Camera3D)> {
    let Some(folder) = std::env::args().skip_while(|a| a != "--survey").nth(1) else {
        return Vec::new();
    };
    std::fs::create_dir_all(&folder).unwrap();
    if std::env::args().any(|a| a == "--grips") {
        let count = if std::env::args().any(|a| a == "--film") {
            240
        } else {
            16
        };
        return (0..count)
            .map(|i| (format!("{folder}/grip-{i:03}.png"), g.camera(&scene.walls)))
            .collect();
    }
    if std::env::args().any(|a| a == "--dive") {
        return (0..6)
            .map(|i| (format!("{folder}/dive-{i:02}.png"), g.camera(&scene.walls)))
            .collect();
    }
    if std::env::args().any(|a| a == "--spill") {
        return (0..21)
            .map(|i| (format!("{folder}/spill-{i:02}.png"), g.camera(&scene.walls)))
            .collect();
    }
    if std::env::args().any(|a| a == "--impact") {
        return (0..180)
            .map(|i| {
                (
                    format!("{folder}/impact-{i:03}.png"),
                    g.camera(&scene.walls),
                )
            })
            .collect();
    }
    if std::env::args().any(|a| a == "--fall") {
        return (0..81)
            .map(|i| (format!("{folder}/fall-{i:02}.png"), g.camera(&scene.walls)))
            .collect();
    }
    if std::env::args().any(|a| a == "--extraction") {
        g.start_extraction();
        for (arg, stem, count) in [
            (
                "--blades",
                "blade",
                if std::env::args().any(|a| a == "--rack") {
                    crate::armory::KNIVES.len()
                } else {
                    6
                },
            ),
            ("--defense", "defense", 28),
            ("--guard-reel", "guard", 420),
            ("--move-reel", "move", 180),
            ("--guard-action", "assault", 240),
            ("--student", "student", 12),
            ("--guns", "gun", crate::armory::GUNS.len()),
            ("--actions", "action", 9),
            ("--kit-reel", "kit", 234),
            ("--field-check", "field", 12),
            ("--reload-reel", "reload", 8 * 150),
            ("--dagger-reel", "dagger", 264),
            ("--butterfly", "flip", 270),
            ("--claw", "claw", 270),
            ("--style-reel", "look", 540),
            ("--knife-reel", "knife", crate::armory::KNIVES.len() * 135),
        ] {
            if std::env::args().any(|a| a == arg) {
                return (0..count)
                    .map(|i| {
                        (
                            format!("{folder}/{stem}-{i:02}.png"),
                            g.camera(&scene.walls),
                        )
                    })
                    .collect();
            }
        }
        if std::env::args().any(|a| a == "--hall") {
            return (0..6)
                .map(|i| (format!("{folder}/hall-{i}.png"), g.camera(&scene.walls)))
                .collect();
        }
        if std::env::args().any(|a| a == "--arrival") {
            let frames = if std::env::args().any(|a| a == "--film") {
                135
            } else {
                21
            };
            return (0..frames)
                .map(|n| (format!("{folder}/entry-{n:03}.png"), g.camera(&scene.walls)))
                .collect();
        }
        if std::env::args().any(|a| a == "--shot-demo") {
            return (0..54)
                .map(|n| (format!("{folder}/shot-{n:02}.png"), g.camera(&scene.walls)))
                .collect();
        }
        return [
            "sortie-entry",
            "sortie-scope",
            "sortie-loot",
            "sortie-exit",
            "sortie-bank",
            "sortie-third",
            "sortie-map",
            "sortie-trace",
            "sortie-shot",
            "sortie-lift",
            "sortie-eject",
            "sortie-lock",
            "sortie-rescope",
        ]
        .into_iter()
        .map(|name| (format!("{folder}/{name}.png"), g.camera(&scene.walls)))
        .collect();
    }
    g.start_invasion(0);
    g.bird = false;
    g.nearby_solids(scene);
    const DT: f32 = 1. / 60.;
    for _ in 0..300 {
        g.time += DT;
        g.invasion_survey_step(DT, scene, false);
    }
    g.raid.briefing_open = false;
    if std::env::args().any(|a| a == "--gait") {
        return (0..16)
            .map(|i| {
                (
                    format!("{folder}/stride-{i:02}.png"),
                    g.camera(&scene.walls),
                )
            })
            .collect();
    }
    [
        "fps-rifle-hip.png",
        "fps-rifle-ads.png",
        "fps-sniper-scope.png",
        "fps-shotgun-hip.png",
        "tp-ads-up.png",
        "fps-ir-scope.png",
        "fps-ir-3p.png",
        "invasion-battle-hud.png",
    ]
    .into_iter()
    .map(|name| (format!("{folder}/{name}"), g.camera(&scene.walls)))
    .collect()
}

// --survey <dir> --fps --impact. The car follows its regular route. Only
// starting positions and movement inputs are scripted, never the hit events.
fn impact_shot(idx: usize, g: &mut Game, scene: &Scene) -> Camera3D {
    const DT: f32 = 1. / 60.;
    let cyclist = idx >= 90;
    if idx == 0 || idx == 90 {
        *g = Game {
            mode: PlayMode::Daily,
            bike: cyclist,
            p: if cyclist {
                pt(-395.7, 47.16)
            } else {
                pt(-439., 87.)
            },
            time: if cyclist { 2.89 } else { 0. },
            face: if cyclist { 0. } else { -PI / 2. },
            velocity: if cyclist { pt(0., -10.) } else { pt(-2.8, 0.) },
            ..Default::default()
        };
        g.motion.grounded = true;
        g.nearby_solids(scene);
    }
    let before = life::traffic::Frame::capture(g);
    let old = g.p;
    g.time += DT;
    g.combat_fx.step(DT);
    g.motion.fx.tick(DT);
    g.motion.crash.step(DT);
    g.step_people(DT, scene);
    if cyclist {
        if g.pursuit.is_some() {
            g.velocity *= (-7. * DT).exp();
        }
        g.vehicle_step(DT);
        g.road_step(old, DT, &scene.walls);
    } else {
        if g.health < 100. {
            g.velocity *= (-6.2 * DT).exp();
        }
        g.foot_step_with_input(DT, false, false, Vec2::ZERO);
    }
    g.step_traffic(scene, before, DT);
    let (target, offset) = if cyclist {
        (vec3(-395.7, 0.90, 42.), vec3(5.8, 1.25, -2.3))
    } else {
        (vec3(-440.9, 0.88, 87.), vec3(2.5, 1.04, 4.5))
    };
    Camera3D {
        position: target + offset,
        target,
        up: Vec3::Y,
        z_near: 0.05,
        z_far: 1080.,
        fovy: 0.75,
        ..Default::default()
    }
}

// --survey <dir> --fps --grips [--film]. Inspect both borrowed frames
// well away from world zero, including a free look and the two personal rides.
fn grip_shot(idx: usize, g: &mut Game) -> Camera3D {
    let film = std::env::args().any(|a| a == "--film");
    let group = if film { idx / 120 } else { idx / 7 };
    let frame = if film { idx % 120 } else { idx % 7 };
    if !film || frame == 0 {
        *g = Game {
            mode: PlayMode::Daily,
            first_person: true,
            bike: true,
            scooter: !film && idx == 15,
            face: PI * 0.5,
            yaw: PI * 0.5,
            p: pt(-381., 87.),
            borrowed: (group < 2).then_some(life::parking::Bike {
                row: 2,
                slot: if group == 0 { 4 } else { 0 },
            }),
            ..Default::default()
        };
        (g.atmosphere, g.weather, g.time) = weather_case(9);
        g.h = traversal::vehicle_ground(g.p);
    }
    if film {
        let dt = 1. / 60.;
        let turn = match frame {
            25..=38 | 70..=82 => -0.62,
            42..=67 => 0.62,
            _ => 0.,
        };
        let last = g.face;
        let brake = (86..109).contains(&frame);
        g.steer_bike(pt(turn, 1.), street::Drive::Normal, brake, true, dt);
        g.suspension.bank(g.face - last, g.velocity.length(), dt);
        g.yaw = g.face;
        let old = g.p;
        g.vehicle_step(dt);
        g.suspension.step(old, g.p, g.face, dt, false, false);
        g.time += dt;
        g.head_pitch = 0.16 * traversal::ease((frame as f32 - 70.) / 18.);
    } else if group < 2 {
        match frame {
            1 | 2 => {
                let side = if frame == 1 { -1. } else { 1. };
                g.suspension.steer = side * 0.36;
                g.suspension.lean = side * 0.15;
                g.suspension.throttle = 0.9;
            }
            3 => {
                g.suspension.lever = 1.;
                g.suspension.brake = 1.;
                g.head_pitch = 0.21;
            }
            4 => g.head_pitch = 0.55,
            5 => g.yaw -= 0.73,
            6 => g.first_person = false,
            _ => {}
        }
    }
    g.camera(&[])
}

pub fn prepare_fps_shot(idx: usize, g: &mut Game, scene: &Scene) -> Camera3D {
    if std::env::args().any(|a| a == "--grips") {
        return grip_shot(idx, g);
    }
    if std::env::args().any(|a| a == "--impact") {
        return impact_shot(idx, g, scene);
    }
    // --survey <dir> --fps --dive: exhale, distress, exhaustion and recovery.
    if std::env::args().any(|a| a == "--dive") {
        *g = Game {
            mode: PlayMode::Daily,
            p: pt(104., -371.),
            first_person: idx == 1,
            yaw: if idx == 1 { 0. } else { 1.12 },
            health: if idx == 4 { 10. } else { 100. },
            ..Default::default()
        };
        (g.atmosphere, g.weather, g.time) = weather_case(9);
        g.foot_step(1. / 60., false, false);
        for i in 0..[212, 195, 948, 1235, 1320, 760][idx] {
            if !g.step_fall(1. / 60.) {
                let up = idx == 5 && i >= 600;
                g.step_dive(1. / 60., i < 150, up);
            }
        }
        return g.camera(&scene.walls);
    }
    // --survey <dir> --fps --spill: contact, separation, rest on each chassis.
    if std::env::args().any(|a| a == "--spill") {
        // Last six views cover a survivable stop on both shared bikes.
        let bracing = idx >= 15;
        let group = if bracing { idx / 3 - 5 } else { idx / 3 };
        *g = Game {
            mode: PlayMode::Daily,
            p: pt(-381., 87.),
            health: if bracing { 100. } else { 2. },
            first_person: !bracing,
            bike: group != 4,
            scooter: group == 3,
            driving: group == 4,
            borrowed: (group < 2).then_some(life::parking::Bike {
                row: 2,
                slot: if group == 0 { 4 } else { 0 },
            }),
            face: 0.,
            ..Default::default()
        };
        (g.atmosphere, g.weather, g.time) = weather_case(9);
        g.h = traversal::vehicle_ground(g.p);
        g.motion.grounded = true;
        g.nearby_solids(scene);
        if bracing {
            g.yaw = -1.08;
            g.zoom = 2.85;
            g.pitch = -0.06;
            g.receive_impact(incident::crash::Hit::seated(10., Vec2::X, false));
            g.motion.crash.step([0.06, 0.32, 0.8][idx % 3]);
            return g.camera(&scene.walls);
        }
        let away = [-Vec2::Y, Vec2::Y, Vec2::X, -Vec2::X, -Vec2::Y][group];
        g.receive_impact(incident::crash::Hit::seated(14.25, away, g.driving));
        g.step_fall([0., 0.29, 0.85][idx % 3]);
        return g.camera(&scene.walls);
    }
    // --survey <dir> --fps --fall renders two simulation ticks per 30 fps
    // capture. Use the same landing, joints and cameras as gameplay.
    if std::env::args().any(|a| a == "--fall") {
        if idx == 0 {
            g.first_person = false;
            g.p = START;
            g.h = 12.;
            g.vy = 0.;
            g.face = 0.;
            g.yaw = 1.2 - PI;
            g.pitch = 0.26;
            g.zoom = 3.18;
            g.nearby_solids(scene);
        }
        if g.fell() {
            g.step_fall(1. / 60.);
        } else {
            g.foot_step(1. / 60., false, false);
        }
        if idx == 80 {
            assert!(g.fell() && !g.fall_animating());
        }
        return g.camera(&scene.walls);
    }
    if g.raid.extracting() {
        return g.sortie_photo(idx, scene);
    }
    use invasion::FirearmKind;
    g.raid.briefing_open = false;
    g.p = invasion::CENTER + pt(0., 34.);
    g.h = campus::grade(g.p).max(boxue::grade(g.p));
    g.yaw = 0.;
    g.face = 0.;
    g.velocity = Vec2::ZERO;
    // Fixed profile camera for comparing the same eight contacts with and
    // without a rifle. Run with --survey <dir> --fps --gait.
    if std::env::args().any(|a| a == "--gait") {
        g.first_person = false;
        g.phase = (idx % 8) as f32 * TAU / 8.;
        g.velocity = dir(g.face) * 4.2;
        g.pitch = 0.;
        g.raid
            .set_fps_preview(FirearmKind::AssaultRifle, 0., 0., false, 0., false);
        if idx < 8 {
            g.raid.equipped_firearm = None;
        }
        g.raid.preview_stride(g.velocity.length(), g.phase);
        let target = xyz(g.p, g.h + street::ground(g.p) + 0.93);
        let position = target + vec3(3.65, 0.19, -1.45);
        let cf = (target - position).normalize();
        let cr = cf.cross(Vec3::Y).normalize();
        g.raid
            .sync_fps_camera_basis(position, cf, cr, cr.cross(cf), g.p, g.h);
        return Camera3D {
            position,
            target,
            up: Vec3::Y,
            fovy: 0.70,
            z_near: 0.08,
            z_far: 1080.,
            ..Default::default()
        };
    }
    let (fp, kind, ads, pitch, pump, hit, showcase_ir, ir_zoom) = match idx {
        0 => (
            true,
            FirearmKind::AssaultRifle,
            0.0,
            -0.34,
            0.0,
            false,
            None,
            2.2,
        ),
        1 => (
            true,
            FirearmKind::AssaultRifle,
            1.0,
            -0.36,
            0.0,
            true,
            None,
            2.2,
        ),
        2 => (
            true,
            FirearmKind::SniperRifle,
            1.0,
            -0.41,
            0.0,
            false,
            None,
            2.2,
        ),
        3 => (
            true,
            FirearmKind::Shotgun,
            0.0,
            -0.34,
            0.5,
            false,
            None,
            2.2,
        ),
        4 => (
            false,
            FirearmKind::AssaultRifle,
            1.0,
            -0.44,
            0.0,
            true,
            None,
            2.2,
        ),
        5 => (
            true,
            FirearmKind::AssaultRifle,
            1.0,
            -0.26,
            0.0,
            false,
            Some(true),
            1.5,
        ),
        6 => (
            false,
            FirearmKind::AssaultRifle,
            1.0,
            -0.25,
            0.0,
            false,
            Some(true),
            2.2,
        ),
        _ => (
            false,
            FirearmKind::AssaultRifle,
            0.0,
            -0.14,
            0.0,
            false,
            Some(false),
            2.2,
        ),
    };
    g.raid.clear_ads();
    if idx == 2 {
        // Step back so the 4.5x sniper optical scope frames the Milk-Frog's face & torso cleanly.
        g.p = invasion::CENTER + pt(0., 68.);
        g.h = campus::grade(g.p).max(boxue::grade(g.p));
    } else if let Some(ir) = showcase_ir {
        g.raid.setup_battle_showcase(ir);
        g.p = if ir && fp {
            invasion::CENTER + pt(-8., 84.)
        } else if ir {
            invasion::CENTER + pt(-4., 90.)
        } else {
            invasion::CENTER + pt(6., 72.)
        };
        g.h = campus::grade(g.p).max(boxue::grade(g.p));
        g.zoom = if ir { 6.2 } else { 8.4 };
        let to_frog = g.raid.frog_pos() - g.p;
        let aim_yaw = to_frog.x.atan2(-to_frog.y);
        g.yaw = aim_yaw;
        g.face = aim_yaw;
    }
    g.first_person = fp;
    if fp {
        g.head_pitch = pitch;
    } else {
        g.pitch = pitch;
    }
    g.raid.set_fps_preview(kind, ads, pitch, fp, pump, hit);
    g.raid.ads_toggled = ads > 0.5;
    if showcase_ir == Some(true) {
        g.raid.ir_scope = true;
        g.raid.ir_blend = 1.0;
        g.raid.ir_zoom = ir_zoom;
        g.raid.ads_toggled = true;
    }
    let cam = g.camera(&scene.walls);
    let cf = (cam.target - cam.position).normalize_or_zero();
    let cr = cf.cross(cam.up).try_normalize().unwrap_or(Vec3::X);
    let cu = cr.cross(cf).normalize_or_zero();
    g.raid
        .sync_fps_camera_basis(cam.position, cf, cr, cu, g.p, g.h);
    cam
}

// Use the same timestamps for the survey cameras and the live poses.
const SONG_VIEWS: &[f32] = &[
    0.20, 1.34, 1.86, 2.62, 4.30, 5.90, 7.43, 9.28, 11.94, 13.85, 15.1, 16.98, 17.84,
];
const CLIP_FPS: f32 = 24.;
fn song_time(i: usize) -> f32 {
    if std::env::args().any(|a| a == "--clip") {
        i as f32 / CLIP_FPS
    } else {
        SONG_VIEWS[i]
    }
}

pub fn invasion_shots(g: &mut Game, scene: &Scene) -> Vec<(String, Camera3D)> {
    let Some(folder) = std::env::args().skip_while(|a| a != "--survey").nth(1) else {
        return Vec::new();
    };
    std::fs::create_dir_all(&folder).unwrap();
    g.start_invasion(0);
    g.bird = false;
    g.nearby_solids(scene);
    if std::env::args().any(|a| a == "--frog-song") {
        let frames = if std::env::args().any(|a| a == "--clip") {
            (invasion::song::DURATION * CLIP_FPS).ceil() as usize
        } else {
            SONG_VIEWS.len()
        };
        let mut preview = invasion::Raid::default();
        g.p = invasion::CENTER + pt(0., 62.);
        g.h = campus::grade(g.p).max(boxue::grade(g.p));
        g.atmosphere = 2;
        return (0..frames)
            .map(|i| {
                (
                    format!("{folder}/song-{i:04}.png"),
                    preview.song_camera(song_time(i)),
                )
            })
            .collect();
    }
    // Advance cleanly past INTRO (4.4s) into active combat, then stage whole-campus showcase!
    const DT: f32 = 1. / 60.;
    for step in 0..336 {
        g.time += DT;
        g.invasion_survey_step(DT, scene, step >= 285);
    }
    g.raid.briefing_open = false;
    g.raid.setup_battle_showcase(false);
    // Sync player body, held weapon, and plaza camera on clear open plaza framing the full leap arc.
    g.p = invasion::CENTER + pt(6., 72.);
    g.h = campus::grade(g.p).max(boxue::grade(g.p));
    g.zoom = 8.6;
    g.pitch = -0.14;
    let frog_p = g.raid.frog_pos();
    let to_frog = frog_p - g.p;
    g.yaw = to_frog.x.atan2(-to_frog.y);
    g.face = g.yaw;
    let plaza_cam = g.camera(&scene.walls);
    let cf = (plaza_cam.target - plaza_cam.position).normalize_or_zero();
    let cr = cf.cross(plaza_cam.up).try_normalize().unwrap_or(Vec3::X);
    let cu = cr.cross(cf).normalize_or_zero();
    g.raid
        .sync_fps_camera_basis(plaza_cam.position, cf, cr, cu, g.p, g.h);
    let mini = g
        .raid
        .mini_frogs()
        .get(1)
        .expect("battle showcase includes mini frogs");
    let forward = Quat::from_rotation_y(-mini.yaw) * Vec3::Z;
    let mini_target = mini.center() + Vec3::Y * 0.16;
    let mini_cam = Camera3D {
        position: mini_target + forward * 5.7 + vec3(0.6, 0.52, 0.),
        target: mini_target,
        up: Vec3::Y,
        z_near: 0.08,
        z_far: 1080.,
        fovy: 0.82,
        ..Default::default()
    };
    let close_cam = Camera3D {
        position: vec3(frog_p.x + 16.0, 23.0, frog_p.y + 44.0),
        target: vec3(frog_p.x, 28.0, frog_p.y),
        up: Vec3::Y,
        z_near: 0.25,
        z_far: 1200.,
        fovy: 0.92,
        ..Default::default()
    };
    let aerial_cam = Camera3D {
        position: vec3(62., 58., -152.),
        target: vec3(-6., 10., -256.),
        up: Vec3::Y,
        z_near: 0.5,
        z_far: 1600.,
        fovy: 0.96,
        ..Default::default()
    };
    let sonic_cam = Camera3D {
        position: vec3(-24., 18., -215.),
        target: vec3(-2., 12., -250.),
        up: Vec3::Y,
        z_near: 0.25,
        z_far: 1200.,
        fovy: 0.96,
        ..Default::default()
    };
    let model_cam = |z: f32, height: f32| Camera3D {
        position: vec3(invasion::CENTER.x + 6., 17., invasion::CENTER.y + z),
        target: vec3(invasion::CENTER.x, height, invasion::CENTER.y),
        up: Vec3::Y,
        z_near: 0.1,
        z_far: 1200.,
        fovy: 0.89,
        ..Default::default()
    };
    let portrait = |angle: f32| Camera3D {
        position: vec3(
            invasion::CENTER.x + angle.sin() * 13.,
            27.5,
            invasion::CENTER.y + angle.cos() * 13.,
        ),
        target: vec3(invasion::CENTER.x, 27.6, invasion::CENTER.y),
        up: Vec3::Y,
        z_near: 0.1,
        z_far: 1200.,
        fovy: 0.72,
        ..Default::default()
    };
    let little_cam = |mf: &invasion::MiniFrog, angle: f32, distance: f32| {
        let target = mf.center() + Vec3::Y * 0.13;
        Camera3D {
            position: target
                + (Quat::from_rotation_y(angle - mf.yaw) * Vec3::Z) * distance
                + Vec3::Y * 0.41,
            target,
            up: Vec3::Y,
            z_near: 0.08,
            z_far: 1080.,
            fovy: 0.82,
            ..Default::default()
        }
    };
    let mut landing = *mini;
    landing.y = 0.;
    landing.hop_phase = 0.;
    let mut shots = vec![
        (format!("{folder}/invasion-plaza.png"), plaza_cam),
        (format!("{folder}/invasion-close.png"), close_cam),
        (format!("{folder}/invasion-aerial.png"), aerial_cam),
        (format!("{folder}/invasion-mini.png"), mini_cam),
        (format!("{folder}/invasion-sonic-laugh.png"), sonic_cam),
        (format!("{folder}/invasion-naiwa.png"), model_cam(42., 15.)),
        (format!("{folder}/invasion-lift.png"), model_cam(49., 19.)),
        (
            format!("{folder}/invasion-credits.png"),
            model_cam(49., 19.),
        ),
        (format!("{folder}/invasion-portrait.png"), portrait(0.)),
        (format!("{folder}/invasion-profile.png"), portrait(0.85)),
        (
            format!("{folder}/little-elite.png"),
            little_cam(&g.raid.mini_frogs()[2], 0.36, 7.1),
        ),
        (
            format!("{folder}/little-profile.png"),
            little_cam(mini, 0.85, 5.7),
        ),
        (
            format!("{folder}/little-landing.png"),
            little_cam(&landing, -0.28, 5.25),
        ),
    ];
    // Keep gameplay and HUD capture at native resolution. Render these clean
    // shots to one reusable buffer even on monitors smaller than 3840x2160.
    if std::env::args().any(|s| s == "--naiwa-4k") {
        use macroquad::texture::{RenderTargetParams, render_target_ex};
        let target = render_target_ex(
            3840,
            2160,
            RenderTargetParams {
                depth: true,
                sample_count: 4,
            },
        );
        for i in [3, 5, 8, 9, 10, 11, 12] {
            shots[i].1.render_target = Some(target.clone());
            shots[i].1.aspect = Some(16. / 9.);
        }
    }
    shots
}

pub fn prepare_invasion_shot(idx: usize, g: &mut Game, scene: &Scene) {
    if std::env::args().any(|a| a == "--frog-song") {
        let t = song_time(idx);
        g.time = t + 6.;
        g.raid.song_camera(t);
        return;
    }
    if (10..=12).contains(&idx) {
        g.raid.setup_battle_showcase(false);
        if idx == 12 {
            g.raid.stage_little_landing();
        }
    } else if (5..=9).contains(&idx) {
        g.raid.setup_model_showcase(idx == 6, idx == 7);
    } else if idx == 4 {
        g.raid.setup_sonic_laugh_showcase();
        g.raid.briefing_open = false;
        g.p = pt(-56., -242.);
        g.h = campus::grade(g.p).max(boxue::grade(g.p));
        let to_frog = g.raid.frog_pos() - g.p;
        g.yaw = to_frog.x.atan2(-to_frog.y);
        g.face = g.yaw;
        g.first_person = false;
        let _ = scene;
    }
}

// Capture the same surfaces in all three atmospheres, then switch back
// to sunset in the same process to check the shadow cache.
const LIGHT_VIEWS: [(&str, Vec3, Vec3, f32); 10] = [
    ("twin", vec3(253., 2.3, 8.), vec3(201., 9.8, 8.), 0.89),
    ("screen", vec3(76., 12., 15.), vec3(38., 23., 0.), 1.02),
    ("rise", vec3(149., 1.72, 257.), vec3(159., 2.05, 257.), 0.69),
    (
        "lake",
        vec3(94., 1.73, -371.),
        vec3(132., 0.47, -353.),
        0.84,
    ),
    ("road", vec3(224., 2., -213.), vec3(204., 2., -196.), 0.83),
    ("boxue", vec3(-5.4, 1.82, -220.), vec3(0., 7.2, -252.), 0.96),
    ("steps", vec3(200., 2., -42.), vec3(173., 6., -38.), 0.92),
    (
        "stone",
        vec3(320., 2., -332.),
        vec3(312., 1.65, -326.),
        0.86,
    ),
    (
        "paving",
        vec3(268., 8.4, -349.),
        vec3(254., 1., -362.),
        1.02,
    ),
    ("walk", vec3(2., 1.74, -169.), vec3(4., 0.8, -183.), 0.72),
];
pub fn lighting_mood(index: usize) -> u8 {
    ((index / LIGHT_VIEWS.len()) % 3) as u8
}

// Three matching cameras per combination, a short repeat for rain motion,
// then a return to the initial view to catch stale roof/shadow caches.
const WEATHER_VIEWS: [usize; 3] = [5, 4, 3];
pub fn weather_case(index: usize) -> (u8, Weather, f32) {
    let case = match index {
        36..=38 => 11,
        39 => 0,
        _ => index / WEATHER_VIEWS.len(),
    };
    let hour = weather::HOURS[case / 3];
    let sky = Weather::ALL[case % 3];
    (
        hour,
        sky,
        if matches!(index, 36 | 38) { 16.12 } else { 16. },
    )
}

pub fn shots(scene: &Scene) -> Vec<(String, Camera3D)> {
    let Some(folder) = std::env::args().skip_while(|a| a != "--survey").nth(1) else {
        return Vec::new();
    };
    std::fs::create_dir_all(&folder).unwrap();
    if std::env::args().any(|a| a == "--wuli-gang") {
        use street::gang::world;
        return [
            (
                "wuli-gang",
                vec3(-0.43, 1.37, 2.50),
                vec3(-0.10, 0.71, 0.08),
                0.79,
            ),
            (
                "portrait",
                vec3(0.127, 1.305, 1.46),
                vec3(0.112, 1.134, 0.08),
                0.64,
            ),
            (
                "face",
                vec3(0.124, 1.31, 1.05),
                vec3(0.124, 1.305, 0.04),
                0.48,
            ),
            (
                "profile",
                vec3(-0.65, 1.30, 0.66),
                vec3(0.12, 1.29, 0.04),
                0.59,
            ),
            (
                "inscription",
                vec3(-0.70, 1.03, 1.15),
                vec3(-0.70, 0.9, 0.01),
                0.66,
            ),
            ("side", vec3(1.86, 1.43, 1.51), vec3(0.04, 0.82, 0.14), 0.76),
            (
                "square",
                vec3(-3.8, 1.88, 3.55),
                vec3(-0.08, 1.15, 0.1),
                0.85,
            ),
        ]
        .into_iter()
        .map(|(name, eye, target, fovy)| {
            (
                format!("{folder}/{name}.png"),
                Camera3D {
                    position: world(eye),
                    target: world(target),
                    up: Vec3::Y,
                    z_near: 0.035,
                    z_far: 1200.,
                    fovy,
                    ..Default::default()
                },
            )
        })
        .collect();
    }
    if std::env::args().any(|a| a == "--collisions") {
        return (0..6)
            .map(|index| {
                let (eye, target) = if index < 3 {
                    (vec3(-439., 6.4, 98.), vec3(-439., 0.94, 87.))
                } else {
                    (vec3(36., 5.4, 81.), vec3(42., 0.85, 77.))
                };
                (
                    format!("{folder}/contact-{index}.png"),
                    Camera3D {
                        position: eye,
                        target,
                        up: Vec3::Y,
                        z_near: 0.05,
                        z_far: 1200.,
                        fovy: 0.84,
                        ..Default::default()
                    },
                )
            })
            .collect();
    }
    if std::env::args().any(|a| a == "--weather") {
        let base = xyz(library::CENTER, library::DECK);
        return (0..40)
            .map(|i| {
                let (name, position, target, fovy) = match i {
                    36 => LIGHT_VIEWS[4],
                    37 | 38 => (
                        "reading",
                        base + vec3(17.46, 1.64, -8.6),
                        base + vec3(13.99, 1.39, -3.7),
                        1.12,
                    ),
                    39 => LIGHT_VIEWS[5],
                    _ => LIGHT_VIEWS[WEATHER_VIEWS[i % 3]],
                };
                (
                    format!("{folder}/weather-{i:02}-{name}.png"),
                    Camera3D {
                        position,
                        target,
                        fovy,
                        up: Vec3::Y,
                        z_near: 0.075,
                        z_far: 1600.,
                        ..Default::default()
                    },
                )
            })
            .collect();
    }
    if std::env::args().any(|a| a == "--lighting") {
        return LIGHT_VIEWS
            .into_iter()
            .cycle()
            .take(LIGHT_VIEWS.len() * 3 + 1)
            .enumerate()
            .map(|(i, (name, position, target, fovy))| {
                (
                    format!("{folder}/{}-{name}.png", i / LIGHT_VIEWS.len()),
                    Camera3D {
                        position,
                        target,
                        fovy,
                        up: Vec3::Y,
                        z_near: 0.075,
                        z_far: 1600.,
                        ..Default::default()
                    },
                )
            })
            .collect();
    }
    if std::env::args().any(|a| a == "--dividers") {
        return [
            (
                "overview",
                vec3(189., 75., 304.),
                vec3(169., 4., 189.),
                1.23,
            ),
            ("hall", vec3(79., 5., 100.), vec3(112., 10., 131.), 0.97),
            ("screen", vec3(90., 2., 130.), vec3(104., 9., 129.), 1.19),
            (
                "north_lab",
                vec3(161., 8., 99.),
                vec3(141., 10., 116.),
                0.93,
            ),
            (
                "courtyard",
                vec3(131., 5., 193.),
                vec3(102., 10., 195.),
                1.02,
            ),
            ("facade", vec3(77., 6., 237.), vec3(106., 10., 191.), 1.18),
            (
                "hall_roofs",
                vec3(263., 95., 265.),
                vec3(213., 5., 210.),
                1.18,
            ),
            (
                "lab_south",
                vec3(190., 4., 316.),
                vec3(211., 8., 289.),
                0.94,
            ),
            (
                "east_slots",
                vec3(251., 12., 231.),
                vec3(234., 11., 186.),
                1.06,
            ),
            (
                "east_apron",
                vec3(251., 2.1, 145.),
                vec3(236., 8.1, 156.),
                1.06,
            ),
            (
                "south_apron",
                vec3(229., 2.1, 313.),
                vec3(218., 9.6, 290.),
                1.09,
            ),
            (
                "short_east",
                vec3(252., 11., 233.),
                vec3(236., 9., 258.),
                1.1,
            ),
            (
                "rear_notch",
                vec3(177., 7., 151.),
                vec3(135., 9., 136.),
                1.04,
            ),
            (
                "rear_end",
                vec3(192., 6., 137.),
                vec3(182., 10., 125.),
                1.21,
            ),
            ("drive", vec3(252., 1.65, 200.), vec3(254., 1., 152.), 1.05),
            ("link", vec3(316., 65., -207.), vec3(298., 0., -267.), 1.07),
            ("gym_box", vec3(-7., 53., 595.), vec3(-7., 0., 562.), 1.1),
            (
                "south_arm",
                vec3(256., 14., -193.),
                vec3(254., 0., -157.),
                1.0,
            ),
            (
                "lab_verge",
                vec3(186., 1.7, 141.),
                vec3(195., 4., 142.),
                1.18,
            ),
            (
                "lab_jamb",
                vec3(188., 2., 151.),
                vec3(195., 4.2, 144.),
                1.04,
            ),
            (
                "lab_north",
                vec3(187., 2.5, 129.),
                vec3(195., 6.9, 146.),
                1.06,
            ),
            (
                "park_north",
                vec3(383., 44., -88.),
                vec3(378., 0., -105.),
                1.02,
            ),
            (
                "park_path",
                vec3(380., 37., -29.),
                vec3(382., 0., -41.),
                1.02,
            ),
            ("park_south", vec3(383., 48., 21.), vec3(377., 0., 7.), 1.03),
            (
                "park_drive",
                vec3(381.6, 1.7, 31.),
                vec3(381., 0., 0.),
                1.04,
            ),
            (
                "lab_turns",
                vec3(254., 66., -67.),
                vec3(254., 0., -87.),
                1.04,
            ),
            (
                "lab_west_turn",
                vec3(255.3, 1.64, -48.),
                vec3(251., 1., -77.),
                1.0,
            ),
            (
                "lab_east_turn",
                vec3(255.3, 1.64, -82.),
                vec3(257., 1., -112.),
                1.0,
            ),
            ("park_branch", vec3(359., 2.1, 8.), vec3(381., 1., 7.), 1.11),
            (
                "lab_cross",
                vec3(187., 1.68, 163.),
                vec3(188., 1., 138.),
                1.12,
            ),
            (
                "lab_pass",
                vec3(187., 33., 239.),
                vec3(189., 0., 231.),
                1.06,
            ),
            (
                "lab_alley",
                vec3(253., 2.8, 231.),
                vec3(225., 1.4, 231.),
                1.08,
            ),
            (
                "plaza_elbow",
                vec3(79., 49., 105.),
                vec3(84., 0., 84.),
                1.05,
            ),
            (
                "west_steps",
                vec3(189.9, 1.55, 188.5),
                vec3(195.0, 1.24, 182.8),
                1.08,
            ),
            (
                "west_platform",
                vec3(186.2, 1.69, 182.3),
                vec3(195.0, 2.1, 183.4),
                0.91,
            ),
            (
                "west_ramp",
                vec3(188.7, 1.51, 125.3),
                vec3(195.1, 1.42, 131.8),
                1.12,
            ),
            (
                "tunnel_ramp",
                vec3(188.4, 1.63, 265.1),
                vec3(195.1, 1.55, 258.8),
                1.06,
            ),
            (
                "tunnel_link",
                vec3(188.0, 2.6, 230.8),
                vec3(211.0, 1.35, 232.0),
                1.13,
            ),
            (
                "wind_south",
                vec3(233.0, 2.25, 298.0),
                vec3(223.0, 2.45, 290.2),
                1.07,
            ),
            (
                "load_east",
                vec3(244.0, 1.65, 166.0),
                vec3(237.0, 2.0, 155.0),
                1.08,
            ),
            (
                "twin_steps",
                vec3(195.0, 1.58, 231.1),
                vec3(202.0, 1.56, 224.55),
                1.12,
            ),
            (
                "west_long",
                vec3(166., 7., 148.),
                vec3(196., 10., 145.),
                1.05,
            ),
            (
                "west_slots",
                vec3(188., 3., 163.),
                vec3(196., 7., 146.),
                1.11,
            ),
            (
                "west_short",
                vec3(164., 7., 266.),
                vec3(197., 11., 263.),
                0.97,
            ),
            ("yard", vec3(145., 126., 208.), vec3(145., 0., 193.), 0.94),
            (
                "court_east",
                vec3(191., 6., 189.),
                vec3(158., 9., 193.),
                1.16,
            ),
            (
                "court_west",
                vec3(132., 2., 193.),
                vec3(111., 6., 197.),
                1.05,
            ),
            (
                "hall_lane",
                vec3(183., 22., 309.),
                vec3(190., 1., 278.),
                0.92,
            ),
            (
                "north_gate",
                vec3(390., 80., -291.),
                vec3(370., 0., -335.),
                1.05,
            ),
            (
                "west_arm",
                vec3(187., 9., -214.),
                vec3(251., 3., -213.),
                0.92,
            ),
            (
                "west_approach",
                vec3(343., 25., -389.),
                vec3(333., 1., -351.),
                1.08,
            ),
            (
                "gate_lanes",
                vec3(428., 71., -331.),
                vec3(408., 0., -381.),
                1.08,
            ),
            (
                "west_break",
                vec3(188., 36., 122.),
                vec3(188., 0., 88.),
                0.91,
            ),
            (
                "corner_grid",
                vec3(79., 8., 174.),
                vec3(119., 11., 139.),
                0.94,
            ),
            (
                "south_grid",
                vec3(148., 8., 155.),
                vec3(156., 10., 135.),
                1.04,
            ),
            ("fork", vec3(257., 48., 87.), vec3(213., 0., 87.), 0.99),
            (
                "rider_turn",
                vec3(209., 1.61, 93.81),
                vec3(229., 1.15, 96.78),
                0.97,
            ),
            (
                "eastbound",
                vec3(103., 1.68, 88.3),
                vec3(127., 1.05, 88.),
                0.83,
            ),
            ("ride", vec3(145., 1.57, 91.32), vec3(159., 1.15, 90.), 0.89),
            (
                "island",
                vec3(193., 1.51, 88.7),
                vec3(218., 0.75, 87.9),
                0.85,
            ),
            ("turn", vec3(250., 12.5, 97.), vec3(242., 0.22, 82.), 1.03),
            ("avenue", vec3(255., 1.52, 54.), vec3(254., 1., 32.), 0.89),
            ("opening", vec3(260., 5., 13.), vec3(254., 0.57, 4.), 0.98),
            (
                "post",
                vec3(258.52, 1.55, -33.),
                vec3(257., 0.64, -35.3),
                0.90,
            ),
            (
                "ramp",
                vec3(282., 1.53, -195.8),
                vec3(308., 0.82, -193.),
                0.92,
            ),
            (
                "ramp_return",
                vec3(299., 1.58, -196.65),
                vec3(278., 0.6, -199.),
                0.88,
            ),
            (
                "ramp_plan",
                vec3(307., 42., -170.),
                vec3(304., 0., -197.),
                1.08,
            ),
            ("hill", vec3(255.6, 1.6, -155.), vec3(254., 1., -179.), 0.89),
            (
                "circle",
                vec3(265., 18., -195.),
                vec3(254., 0., -174.),
                0.96,
            ),
            (
                "gate",
                vec3(427., 1.62, -410.8),
                vec3(410., 1.12, -384.),
                0.84,
            ),
            (
                "entry",
                vec3(392., 10., -350.),
                vec3(394., 0.6, -375.),
                0.99,
            ),
        ]
        .into_iter()
        .map(|(name, position, target, fovy)| {
            (
                format!("{folder}/{name}.png"),
                Camera3D {
                    position,
                    target,
                    fovy,
                    up: Vec3::Y,
                    z_near: 0.055,
                    z_far: 1350.,
                    ..Default::default()
                },
            )
        })
        .collect();
    }
    if std::env::args().any(|a| a == "--bole") {
        return [
            (
                "west_walk",
                vec3(85., 1.73, -93.),
                vec3(108., 1.3, -95.),
                0.95,
            ),
            (
                "east_walk",
                vec3(251.4, 1.7, -146.),
                vec3(236., 1.45, -150.),
                0.96,
            ),
            (
                "east_path",
                vec3(252., 1.66, -115.),
                vec3(232., 1.05, -115.),
                0.86,
            ),
            (
                "lakeside",
                vec3(189., 1.68, -397.),
                vec3(185., 0.94, -381.),
                0.94,
            ),
            (
                "grove",
                vec3(202., 1.8, -391.),
                vec3(207., 1.57, -408.),
                0.91,
            ),
            (
                "footpath",
                vec3(259., 1.8, -384.),
                vec3(255., 1.14, -364.),
                0.95,
            ),
            (
                "front",
                vec3(242., 1.78, -201.),
                vec3(230., 1.9, -189.),
                0.93,
            ),
            (
                "stone",
                vec3(236.8, 1.5, -195.8),
                vec3(232.9, 1.14, -191.9),
                0.76,
            ),
            (
                "east",
                vec3(248., 2.3, -198.),
                vec3(232., 1.78, -190.),
                0.77,
            ),
            (
                "landing",
                vec3(228., 3.42, -192.),
                vec3(222., 3.78, -178.),
                0.95,
            ),
            (
                "back",
                vec3(221., 4.48, -181.),
                vec3(246., 0.9, -206.),
                0.98,
            ),
            (
                "circle",
                vec3(249., 2.12, -231.5),
                vec3(254., 1.57, -213.),
                0.69,
            ),
            ("bank", vec3(229., 2.03, -213.), vec3(209., 2., -194.), 0.84),
            (
                "east-hall",
                vec3(149., 2., -218.),
                vec3(152., 3., -189.),
                0.92,
            ),
            ("slope", vec3(186., 2., -214.), vec3(169., 3., -185.), 0.87),
            ("plan", vec3(240., 69., -222.), vec3(205., 1., -174.), 0.97),
        ]
        .into_iter()
        .map(|(name, position, target, fovy)| {
            (
                format!("{folder}/{name}.png"),
                Camera3D {
                    position,
                    target,
                    fovy,
                    up: Vec3::Y,
                    z_near: 0.055,
                    z_far: 1350.,
                    ..Default::default()
                },
            )
        })
        .collect();
    }
    if std::env::args().any(|a| a == "--science") {
        return [
            ("link", vec3(160., 2.7, -77.), vec3(159., 1.5, -93.), 0.97),
            ("trail", vec3(160., 2., -89.), vec3(162., 2.4, -63.), 0.99),
            (
                "hillside",
                vec3(142., 2.6, -103.),
                vec3(124., 2., -80.),
                0.9,
            ),
            (
                "branches",
                vec3(212., 62., -183.),
                vec3(229., 0., -219.),
                1.12,
            ),
            (
                "access",
                vec3(221., 2.1, -204.),
                vec3(228., 2., -235.),
                1.04,
            ),
            ("sight", vec3(171., 1.9, -74.), vec3(145., 1.9, -74.), 0.96),
            ("arches", vec3(106., 1.8, -93.), vec3(137., 2.4, -84.), 0.86),
            (
                "reverse",
                vec3(152., 1.7, -74.),
                vec3(136., 2.7, -84.),
                0.96,
            ),
            (
                "landing",
                vec3(146., 1.7, -72.),
                vec3(157., 1.1, -74.),
                0.89,
            ),
            (
                "descent",
                vec3(159., 2.25, -74.),
                vec3(147., 1., -74.),
                1.04,
            ),
            (
                "clearance",
                vec3(137., 1.9, -94.),
                vec3(137., 3., -83.),
                0.96,
            ),
            ("lawn", vec3(94., 1.8, -62.), vec3(112., 2., -65.), 0.89),
            (
                "bank",
                vec3(85.0, 1.7, -43.0),
                vec3(107.0, 2.0, -36.0),
                0.91,
            ),
            (
                "turn",
                vec3(107.0, 2.7, -40.0),
                vec3(86.0, 1.2, -38.0),
                1.02,
            ),
            (
                "upper",
                vec3(107.0, 2.65, 35.0),
                vec3(107.0, 2.2, -27.0),
                0.94,
            ),
            (
                "inward",
                vec3(109.0, 2.65, 6.0),
                vec3(155.0, 3.0, 6.0),
                0.96,
            ),
            (
                "outward",
                vec3(166.0, 1.8, 6.0),
                vec3(117.0, 2.2, 6.0),
                0.92,
            ),
            (
                "southgate",
                vec3(107.0, 2.65, 51.0),
                vec3(158.0, 2.0, 52.0),
                0.94,
            ),
            (
                "corner",
                vec3(148.0, 1.8, -42.0),
                vec3(105.0, 2.7, -42.0),
                0.93,
            ),
            (
                "foot",
                vec3(85.0, 1.7, -73.0),
                vec3(121.0, 1.7, -74.0),
                0.91,
            ),
            (
                "garden",
                vec3(126.0, 83.0, -37.0),
                vec3(129.0, 0.0, -79.0),
                1.05,
            ),
            (
                "annex",
                vec3(120.0, 119.0, 42.0),
                vec3(144.0, 0.0, 1.0),
                1.07,
            ),
            ("porch", vec3(143.0, 1.7, 9.0), vec3(136.0, 3.0, -8.0), 0.98),
            (
                "fromhill",
                vec3(118.0, 4.5, -67.0),
                vec3(109.0, 2.4, -40.0),
                1.04,
            ),
            (
                "opposite",
                vec3(224., 2., -213.),
                vec3(204., 2., -196.),
                0.83,
            ),
            ("twin", vec3(253.0, 2.3, 8.0), vec3(201.0, 9.8, 8.0), 0.89),
            ("phys", vec3(227.0, 2.0, 32.0), vec3(202.0, 9.7, 32.0), 1.02),
            (
                "mech",
                vec3(218.0, 2.0, -15.0),
                vec3(202.0, 10.0, -15.0),
                1.34,
            ),
            ("cross", vec3(235.0, 2.1, 5.0), vec3(199.0, 8.0, 11.0), 0.89),
            (
                "south",
                vec3(205.0, 2.0, 54.0),
                vec3(168.0, 6.0, 43.0),
                0.85,
            ),
            ("lane", vec3(204.0, 2.0, 7.0), vec3(163.0, 5.0, 5.0), 0.88),
            (
                "bridge",
                vec3(200.0, 2.0, -42.0),
                vec3(173.0, 6.0, -38.0),
                0.92,
            ),
            (
                "under",
                vec3(168.0, 2.0, -42.0),
                vec3(184.0, 4.0, -37.0),
                1.09,
            ),
            (
                "shelter",
                vec3(173.0, 1.8, 54.0),
                vec3(146.0, 2.0, 59.0),
                0.92,
            ),
            (
                "plan",
                vec3(180.0, 127.0, 57.0),
                vec3(171.0, 0.0, -8.0),
                1.07,
            ),
            (
                "forecourt",
                vec3(120.0, 2.0, 6.0),
                vec3(145.0, 5.0, 13.0),
                0.87,
            ),
            (
                "lookback",
                vec3(153.0, 2.0, -41.0),
                vec3(174.0, 7.0, -30.0),
                0.93,
            ),
            (
                "ridge",
                vec3(306.0, 3.0, -332.0),
                vec3(276.0, 5.0, -337.0),
                0.96,
            ),
            (
                "crest",
                vec3(268.0, 8.4, -349.0),
                vec3(254.0, 1.0, -362.0),
                1.02,
            ),
            (
                "fork",
                vec3(255.0, 2.3, -378.0),
                vec3(257.0, 2.0, -362.0),
                0.99,
            ),
            (
                "path",
                vec3(252.0, 2.0, -368.0),
                vec3(262.0, 3.0, -354.0),
                1.02,
            ),
            (
                "grove",
                vec3(273.0, 8.0, -348.0),
                vec3(254.0, 3.0, -364.0),
                1.04,
            ),
            (
                "hillplan",
                vec3(272.0, 79.0, -321.0),
                vec3(270.0, 0.0, -351.0),
                0.98,
            ),
            (
                "rock",
                vec3(320.0, 2.0, -332.0),
                vec3(312.0, 1.65, -326.0),
                0.86,
            ),
            (
                "lake",
                vec3(221.0, 2.0, -366.0),
                vec3(249.0, 3.0, -366.0),
                0.95,
            ),
        ]
        .into_iter()
        .map(|(name, position, target, fovy)| {
            (
                format!("{folder}/{name}.png"),
                Camera3D {
                    position,
                    target,
                    up: Vec3::Y,
                    z_near: if position.y > 32. { 1.5 } else { 0.068 },
                    z_far: 1600.,
                    fovy,
                    ..Default::default()
                },
            )
        })
        .collect();
    }
    if std::env::args().any(|a| a == "--courts") {
        let mut views = Vec::new();
        let mut add = |name: String, position, target| {
            views.push((
                format!("{folder}/{name}.png"),
                Camera3D {
                    position,
                    target,
                    up: Vec3::Y,
                    z_near: if position.y >= 32. { 1.5 } else { 0.068 },
                    z_far: 1600.,
                    fovy: 1.05,
                    ..Default::default()
                },
            ));
        };
        for i in buildings::dorm_ids() {
            let b = zhiyuan::PLACES[i];
            let u = b.along();
            let outer = if matches!(i, 39 | 40) {
                2. * residence::court_center(i) - b.center
            } else {
                b.center
            };
            let side = if i < 20 { 1. } else { -1. };
            let eye = outer + u * side * b.width * 0.32 - u.perp() * (b.depth * 0.5 + 22.);
            add(format!("d{i:02}"), xyz(eye, 34.), xyz(outer, 6.));
        }
        for (name, eye, target) in [
            (
                "zhi-mesh",
                vec3(-336.6, 1.65, -115.9),
                vec3(-334., 1.9, -124.),
            ),
            (
                "zhi-gate",
                vec3(-346., 1.66, -172.),
                vec3(-340., 1.85, -168.),
            ),
            (
                "zhi-hoops",
                vec3(-333., 1.9, -146.),
                vec3(-335., 2.2, -126.),
            ),
            ("hui-air", vec3(-460., 168., 346.), vec3(-341., 0., 234.)),
            (
                "hui-line",
                vec3(-422.1, 1.75, 266.5),
                vec3(-410., 1.5, 264.1),
            ),
            ("hui-tennis", vec3(-382., 2.2, 247.), vec3(-407., 1.6, 279.)),
            ("hui-west", vec3(-366., 2., 235.), vec3(-370., 1.8, 214.)),
            ("hui-oval", vec3(-330., 2., 287.), vec3(-304., 1.5, 188.)),
            ("hui-net", vec3(-266., 1.7, 226.), vec3(-273., 1.6, 217.)),
            ("hui-blue", vec3(-344., 81., 413.), vec3(-344., 0., 359.)),
            ("hui-south", vec3(-308., 1.7, 386.), vec3(-316., 1.9, 393.)),
            (
                "zhi-drains",
                vec3(-313., 2.36, -161.),
                vec3(-306., 0.37, -154.),
            ),
            (
                "zhi-lights",
                vec3(-315., 6.9, -175.),
                vec3(-315., 4.6, -150.),
            ),
            ("hui-return", vec3(-392., 4.4, 392.), vec3(-373., 1.7, 380.)),
            ("hui-cross", vec3(-376., 1.72, 360.), vec3(-349., 1.7, 360.)),
            (
                "arc-trace",
                vec3(-258.9, 2.1, -178.5),
                vec3(-269., 0.5, -181.),
            ),
            (
                "hall-corner",
                vec3(-349.0, 1.8, -110.0),
                vec3(-342.7, 3.3, -102.0),
            ),
            ("hui-small", vec3(-426., 2., 340.), vec3(-395., 1.3, 354.)),
            ("zhi-air", vec3(-425., 82., -80.), vec3(-350., 0., -167.)),
            ("pocket", vec3(-385., 2., -124.), vec3(-362., 1., -160.)),
            ("rings", vec3(-357., 3., -186.), vec3(-353., 1., -163.)),
            ("grove", vec3(-378., 11., -200.), vec3(-358., 0., -177.)),
            ("arc", vec3(-251., 2., -148.), vec3(-278., 1., -168.)),
            ("arc-air", vec3(-229., 57., -127.), vec3(-267., 0., -167.)),
            ("pitch", vec3(-312., 6., -218.), vec3(-327., 2., -156.)),
            (
                "hall-nw",
                vec3(-400.0, 3.0, -119.0),
                vec3(-359.0, 4.0, -102.0),
            ),
            (
                "stair",
                vec3(-350.5, 1.8, -102.6),
                vec3(-342.0, 1.95, -102.64),
            ),
            (
                "hall-street-west",
                vec3(-401.0, 2.0, -83.0),
                vec3(-385.0, 4.3, -81.0),
            ),
            (
                "hall-riser",
                vec3(-343.5, 2.0, -102.64),
                vec3(-336.0, 3.6, -102.64),
            ),
            (
                "hall-turn",
                vec3(-335.2, 4.2, -100.5),
                vec3(-344.0, 6.0, -99.92),
            ),
            (
                "hall-glazing",
                vec3(-338.5, 1.86, -112.),
                vec3(-338.7, 3.76, -103.),
            ),
            (
                "park-crossing",
                vec3(-253., 1.84, -157.),
                vec3(-263., 0.28, -157.),
            ),
            (
                "park-benches",
                vec3(-254., 2.1, -155.),
                vec3(-264.6, 0.6, -166.),
            ),
            ("arc-east", vec3(-245., 1.8, -169.), vec3(-283., 1.5, -170.)),
            ("north-run", vec3(-362., 2., 112.), vec3(-343., 1.9, 121.)),
            ("blue-lane", vec3(-364., 2., 241.), vec3(-369., 1.9, 211.)),
            (
                "court-walk",
                vec3(-355., 1.7, -119.3),
                vec3(-341., 1.85, -123.),
            ),
            (
                "east-traces",
                vec3(-285., 57., -141.),
                vec3(-271., 0., -171.),
            ),
            (
                "east-lawn",
                vec3(-286., 1.72, -172.),
                vec3(-269., 1.1, -172.),
            ),
            ("ring-link", vec3(-379., 4., -139.), vec3(-359., 1., -138.)),
            ("hui-roof", vec3(-387., 67., 219.), vec3(-391., 0., 178.)),
            (
                "hui-piers",
                vec3(-404., 1.66, 191.37),
                vec3(-393., 1.48, 189.27),
            ),
            (
                "hui-bars",
                vec3(-388.8, 1.74, 186.5),
                vec3(-393.1, 1.17, 189.2),
            ),
            (
                "hui-drain",
                vec3(-417., 1.7, 229.0),
                vec3(-402.2, 1.55, 226.95),
            ),
            (
                "hui-north-link",
                vec3(-395., 24., 205.),
                vec3(-397., 0., 189.),
            ),
            (
                "hall-backlook",
                vec3(-339.0, 3.45, -102.64),
                vec3(-345.0, 1.9, -102.6),
            ),
            (
                "hall-entry-wall",
                vec3(-346.0, 1.78, -102.64),
                vec3(-342.0, 1.5, -102.2),
            ),
            (
                "hall-second",
                vec3(-338.0, 5.1, -99.92),
                vec3(-344.0, 6.5, -99.92),
            ),
            ("hui-lane", vec3(-411., 1.82, 193.), vec3(-384., 1.6, 187.)),
            (
                "hall-bays",
                vec3(-351.0, 1.8, -110.7),
                vec3(-360.0, 4.0, -99.0),
            ),
            (
                "hall-sill",
                vec3(-359.5, 1.39, -110.0),
                vec3(-359.5, 1.0, -98.0),
            ),
            (
                "upper",
                vec3(-344.9, 6.85, -98.26),
                vec3(-337., 6.5, -96.15),
            ),
            ("table", vec3(-374., 7., -78.), vec3(-356., 6., -81.)),
            (
                "hall-street",
                vec3(-375.0, 11.0, -123.0),
                vec3(-351.0, 4.0, -102.0),
            ),
            ("underpass", vec3(-465., 31., 119.), vec3(-457., 0., 94.)),
            ("gate-west", vec3(-524., 3., 83.), vec3(-483., 2., 89.)),
            ("rail", vec3(-485., 2., 111.), vec3(-471., 2., 85.)),
            ("ramp", vec3(-510., 3.7, 101.), vec3(-415., -3., 101.)),
            ("mouth", vec3(-401., 16., 116.), vec3(-445., 1., 95.)),
            ("mart", vec3(-418., 3., 85.), vec3(-452., 2., 60.)),
            ("wall", vec3(258., 2.1, 3.), vec3(277., 1.85, 20.)),
            ("return", vec3(260., 2., 37.), vec3(276., 2.80, 19.)),
            ("service", vec3(304., 2., 7.), vec3(316., 3.00, 22.)),
            ("corner", vec3(259., 3., 53.), vec3(278., 8.00, 40.)),
            ("f3", vec3(259., 36., -1.), vec3(290., 2.00, 21.)),
            ("link", vec3(269., 2., -52.), vec3(332., 7.00, -46.)),
            ("green", vec3(276., 24., -35.), vec3(309., 1.00, -49.)),
            ("mech", vec3(239., 2., 2.), vec3(200., 7.00, -15.)),
            ("shade", vec3(244., 2., -15.), vec3(226., 3.00, -15.)),
            ("field", vec3(253., 23., -8.), vec3(216., 1.00, 4.)),
            ("phys", vec3(236., 2., 44.), vec3(201., 6.00, 29.)),
            ("gate-y", vec3(259., 2., 132.), vec3(277., 3.00, 141.)),
            ("end-y", vec3(262., 6., 94.), vec3(276., 9.00, 118.)),
            ("y-north", vec3(293., 15., 97.), vec3(284., 11.00, 110.)),
            ("east-door", vec3(71., 2., 15.), vec3(49., 2.00, 19.)),
            ("west-door", vec3(-76., 2., -14.), vec3(-54., 2.00, -21.)),
            ("conference", vec3(32., 2., -69.), vec3(27., 1.00, -48.)),
            ("landing", vec3(-43., 9., -78.), vec3(-31., 3.00, -53.)),
            ("library-base", vec3(59., 13., 82.), vec3(32., 3.00, 52.)),
            ("school-sw", vec3(-242., 2.4, 63.), vec3(-218., 7.00, 45.)),
            ("west", vec3(-126., 40., -292.), vec3(-161., 6., -249.)),
            ("main", vec3(63., 40., -322.), vec3(8., 6., -292.)),
            ("north", vec3(33., 40., -375.), vec3(0., 6., -338.)),
            ("east", vec3(182., 40., -301.), vec3(150., 6., -259.)),
            ("library", vec3(-72., 40., -89.), vec3(-7., 6., -51.)),
            ("management", vec3(-128., 40., -66.), vec3(-174., 6., -15.)),
            ("physics", vec3(174., 40., 73.), vec3(162., 6., 32.)),
            ("mechanics", vec3(128., 40., -55.), vec3(159., 6., -17.)),
            ("math", vec3(159., 40., -86.), vec3(192., 6., -60.)),
            ("office", vec3(239., 40., -122.), vec3(211., 6., -91.)),
            ("resources", vec3(260., 40., -195.), vec3(312., 6., -146.)),
            ("chem", vec3(267., 40., -103.), vec3(320., 6., -46.)),
            ("physical", vec3(379., 40., 58.), vec3(322., 6., 33.)),
            ("lixin", vec3(430., 40., -255.), vec3(440., 6., -197.)),
            ("lide", vec3(430., 40., -99.), vec3(434., 6., -68.)),
            ("ligong", vec3(518., 40., -77.), vec3(467., 6., -88.)),
            ("liyan", vec3(511., 40., -110.), vec3(456., 6., -121.)),
            ("lixing", vec3(514., 40., -175.), vec3(462., 6., -149.)),
            ("civil", vec3(155., 40., 260.), vec3(147., 6., 212.)),
            ("longlab", vec3(264., 40., 131.), vec3(216., 6., 177.)),
            ("shortlab", vec3(261., 40., 296.), vec3(216., 6., 261.)),
            ("zhi-hall", vec3(-317., 40., -131.), vec3(-359., 6., -85.)),
            ("hui-hall", vec3(-490., 40., 96.), vec3(-460., 6., 131.)),
            ("yue-hall", vec3(386., 40., -29.), vec3(429., 6., 10.)),
            ("a1", vec3(-314., 40., -53.), vec3(-354., 6., -28.)),
            ("canteen-west", vec3(399., 2., 37.), vec3(411., 6., 13.)),
            ("canteen-north", vec3(414., 12., -56.), vec3(432., 7., -29.)),
            ("hall-z", vec3(-393., 13., -46.), vec3(-356., 4., -72.)),
            ("hall-h", vec3(-441., 12., 174.), vec3(-459., 4., 146.)),
            ("lane", vec3(-437., 2., 368.), vec3(-455., 4., 307.)),
            ("air", vec3(-462., 5., 379.), vec3(-491., 7., 386.)),
            ("trees", vec3(318., 19., 359.), vec3(366., 2., 313.)),
            ("roof", vec3(348., 53., 518.), vec3(297., 16., 502.)),
            ("z-court", vec3(-462., 21., -80.), vec3(-493., 3., -69.)),
            ("red", vec3(-409., 2.4, -210.), vec3(-436., 5., -190.)),
            ("south", vec3(-221., 2.5, 405.), vec3(-212., 5., 442.)),
            ("slope", vec3(226., 4.6, -184.), vec3(235., 0., -194.)),
            ("stairs", vec3(240., 1.8, -198.), vec3(229., 2., -188.)),
            ("beds", vec3(195., 5., 60.), vec3(129., 3., 50.)),
            ("patio", vec3(211., 14., 7.), vec3(161., 3., 9.)),
            ("east-bank", vec3(233., 2., -37.), vec3(220., 6., -49.)),
            ("back", vec3(-450., 3., 338.), vec3(-482., 6., 347.)),
            ("side", vec3(393., 4., -12.), vec3(411., 8., 14.)),
        ] {
            add(name.into(), eye, target);
        }
        return views;
    }
    if std::env::args().any(|a| a == "--terraces") {
        return [
            (
                "garden",
                vec3(379., 1.68, -126.3),
                vec3(410., 4.5, -126.3),
                0.97,
            ),
            (
                "studio",
                vec3(379., 1.68, -185.),
                vec3(402., 5., -191.),
                0.93,
            ),
            ("row", vec3(388., 2.4, -148.), vec3(438., 8., -141.), 0.79),
            (
                "approach",
                vec3(381., 1.7, -104.),
                vec3(426., 4., -94.),
                0.76,
            ),
            ("inner", vec3(433., 6., -148.), vec3(438., 7., -195.), 0.85),
            (
                "northwing",
                vec3(418., 4., -130.),
                vec3(452., 6., -133.),
                0.96,
            ),
            (
                "southwing",
                vec3(403., 2.7, -40.),
                vec3(442., 6., -68.),
                0.91,
            ),
            (
                "terraces",
                vec3(306., 100., -43.),
                vec3(424., 1., -138.),
                0.95,
            ),
            ("stad", vec3(-426., 33., 424.), vec3(-426., 0., 416.), 1.07),
            (
                "turn",
                vec3(-401., 1.72, 412.),
                vec3(-426., 0.67, 416.),
                0.74,
            ),
            (
                "lookout",
                vec3(86., 24., -399.),
                vec3(105., 0., -380.),
                0.93,
            ),
            ("tip", vec3(222., 11., -378.), vec3(232., 0., -363.), 0.94),
            ("ribbon", vec3(148., 2., 269.), vec3(159., 2., 257.), 0.87),
            ("lab", vec3(114., 56., 322.), vec3(165., 2., 241.), 0.93),
        ]
        .into_iter()
        .map(|(name, position, target, fovy)| {
            (
                format!("{folder}/{name}.png"),
                Camera3D {
                    position,
                    target,
                    up: Vec3::Y,
                    z_near: 0.07,
                    z_far: 1600.,
                    fovy,
                    ..Default::default()
                },
            )
        })
        .collect();
    }
    if std::env::args().any(|a| a == "--landscapes") {
        return [
            ("school", vec3(-172., 2.45, 92.), vec3(-172., 9., 54.), 0.84),
            ("rock", vec3(-185., 1.66, 78.), vec3(-187., 1.61, 68.), 0.66),
            ("arch", vec3(-158., 1.69, 77.), vec3(-157., 1.61, 68.), 0.69),
            ("porch", vec3(-172., 1.68, 70.), vec3(-172., 4.9, 55.), 0.91),
            (
                "island",
                vec3(383., 50., -291.),
                vec3(359., 0., -323.),
                0.95,
            ),
            ("small", vec3(242., 26., -194.), vec3(254., 0., -213.), 0.91),
            (
                "west",
                vec3(-232., 34., -193.),
                vec3(-250., 0., -217.),
                0.99,
            ),
            (
                "north",
                vec3(339., 1.72, -308.),
                vec3(359., 1.1, -323.),
                0.77,
            ),
            (
                "lake",
                vec3(232., 1.62, -372.),
                vec3(232., 1.62, -364.),
                0.77,
            ),
            (
                "shore",
                vec3(222., 11., -378.),
                vec3(232., 1.3, -366.),
                0.78,
            ),
            ("rise", vec3(149., 1.72, 257.), vec3(159., 2.05, 257.), 0.69),
            ("civil", vec3(130., 36., 290.), vec3(170., 1., 256.), 0.88),
        ]
        .into_iter()
        .map(|(name, position, target, fovy)| {
            (
                format!("{folder}/{name}.png"),
                Camera3D {
                    position,
                    target,
                    up: Vec3::Y,
                    z_near: 0.07,
                    z_far: 1600.,
                    fovy,
                    ..Default::default()
                },
            )
        })
        .collect();
    }
    if std::env::args().any(|a| a == "--architecture") {
        return [
            (
                "tower-se",
                vec3(392., 20., 823.),
                vec3(291., 51., 704.),
                0.96,
            ),
            (
                "tower-gate",
                vec3(297., 1.7, 781.),
                vec3(282., 9., 748.),
                1.05,
            ),
            (
                "tower-north",
                vec3(166., 57., 611.),
                vec3(295., 44., 681.),
                0.94,
            ),
            (
                "southeast",
                vec3(43., 156., 342.),
                vec3(221., 13., 546.),
                0.95,
            ),
            ("site", vec3(48., 44., 386.), vec3(146., 14., 493.), 0.81),
            ("zhuo", vec3(384., 86., 554.), vec3(301., 11., 537.), 1.04),
            (
                "science-pair",
                vec3(221., 65., 80.),
                vec3(164., 5., 6.),
                0.97,
            ),
            (
                "science-court",
                vec3(109., 1.7, 12.),
                vec3(161., 5., 9.),
                0.92,
            ),
            ("physics", vec3(145., 1.69, 11.), vec3(140., 3.5, 23.), 0.99),
            (
                "college-east",
                vec3(241., 151., 42.),
                vec3(321., 6., -71.),
                0.89,
            ),
            (
                "environment",
                vec3(284., 1.74, -97.),
                vec3(313., 8., -116.),
                0.85,
            ),
            (
                "chemistry",
                vec3(293., 3., -44.),
                vec3(347., 10., -44.),
                0.97,
            ),
            ("east-lab", vec3(275., 3., 74.), vec3(310., 9., 41.), 0.85),
            ("lixin", vec3(443., 38., -121.), vec3(442., 7., -200.), 0.86),
            (
                "arts-entry",
                vec3(373., 1.68, -171.),
                vec3(397., 5., -191.),
                0.97,
            ),
            (
                "management",
                vec3(-192., 2.2, 90.),
                vec3(-170., 11., 47.),
                0.87,
            ),
            ("roof", vec3(-227., 63., 93.), vec3(-173., 12., 33.), 0.95),
            ("li-gong", vec3(140., 55., 143.), vec3(157., 4., -6.), 0.90),
            ("library", vec3(51., 36., 113.), vec3(-4., 20., 1.), 0.92),
            ("market", vec3(-402., 6., 76.), vec3(-448., 4., 51.), 0.90),
        ]
        .into_iter()
        .map(|(name, position, target, fovy)| {
            (
                format!("{folder}/{name}.png"),
                Camera3D {
                    position,
                    target,
                    up: Vec3::Y,
                    z_near: 0.07,
                    z_far: 1600.,
                    fovy,
                    ..Default::default()
                },
            )
        })
        .collect();
    }
    if std::env::args().any(|a| a == "--campus-life") {
        let track = |q| life::FIELD + Vec2::from_angle(life::FIELD_ANGLE).rotate(q);
        return [
            (
                "zhiyuan",
                vec3(-330., 1.7, -116.),
                vec3(-323., 1.6, -125.),
                0.94,
            ),
            (
                "huiyuan",
                vec3(-308., 1.7, 336.),
                vec3(-316., 2., 346.),
                0.94,
            ),
            (
                "hui-track",
                xyz(track(pt(54., 10.)), 1.72),
                xyz(track(pt(46., 0.)), 1.2),
                0.89,
            ),
            (
                "stadium",
                xyz(landmarks::track(pt(42., 12.)), 1.73),
                xyz(landmarks::track(pt(49., 2.)), 1.15),
                0.89,
            ),
            ("bike", vec3(9.3, 1.45, 82.5), vec3(12.8, 0.73, 79.), 0.73),
            ("cycle", vec3(9.25, 0.93, 79.6), vec3(11.2, 0.61, 79.), 0.76),
            (
                "tower",
                vec3(-376.87, 1.23, 111.69),
                vec3(-378.99, 0.603, 113.7),
                0.76,
            ),
            (
                "tower-side",
                vec3(-442.91, 1.01, 297.94),
                vec3(-443.16, 0.608, 299.92),
                0.775,
            ),
            (
                "tower-front",
                vec3(-440.86, 1.1, 298.73),
                vec3(-443.16, 0.65, 299.92),
                0.73,
            ),
            (
                "rear",
                vec3(15.6, 1.17, 81.34),
                vec3(12.87, 0.67, 79.),
                0.69,
            ),
            (
                "fleet",
                vec3(4.2, 2.4, -220.0),
                vec3(18., 0.45, -225.2),
                0.79,
            ),
            (
                "library-bays",
                vec3(2., 3.3, 86.8),
                vec3(29., 0.73, 79.),
                0.83,
            ),
            (
                "dorm-bays",
                vec3(260., 1.85, 145.),
                vec3(266.7, 0.75, 154.),
                0.84,
            ),
            (
                "gate-bays",
                vec3(309., 1.91, -302.),
                vec3(319., 0.62, -298.),
                0.82,
            ),
            ("pool", vec3(-155., 2., 574.), vec3(-169., 5., 605.), 0.89),
            (
                "canteen",
                vec3(-367., 1.66, -49.),
                vec3(-358., 3.7, -64.),
                0.85,
            ),
            (
                "service",
                vec3(-522., 1.73, -212.),
                vec3(-498., 3., -230.),
                0.91,
            ),
            (
                "science",
                vec3(201., 1.65, -70.),
                vec3(216., 4., -81.),
                0.97,
            ),
            (
                "court",
                vec3(-313., 1.67, -195.),
                vec3(-315., 2.8, -189.),
                0.89,
            ),
            ("traffic", vec3(135., 1.51, 86.), vec3(138., 1., 83.), 0.87),
            (
                "food",
                vec3(267., 1.65, 141.2),
                vec3(270.7, 1., 137.8),
                0.89,
            ),
            ("library", vec3(22., 1.52, 76.), vec3(15., 1.15, 70.), 0.87),
        ]
        .into_iter()
        .map(|(name, position, target, fovy)| {
            (
                format!("{folder}/{name}.png"),
                Camera3D {
                    position,
                    target,
                    up: Vec3::Y,
                    z_near: 0.07,
                    z_far: 1600.,
                    fovy,
                    ..Default::default()
                },
            )
        })
        .collect();
    }
    if std::env::args().any(|a| a == "--people") {
        return [
            (
                "faculty",
                vec3(-10.94, 1.53, -111.1),
                vec3(-10.4, 1.285, -113.),
                0.61,
            ),
            (
                "square",
                vec3(-10.6, 1.42, -151.6),
                vec3(-8., 1., -151.),
                0.78,
            ),
            (
                "student",
                vec3(-11.35, 1.44, -108.72),
                xyz(START, 1.3),
                0.67,
            ),
            (
                "campus",
                vec3(-13.48, 1.48, -104.62),
                vec3(-11.82, 1.12, -107.4),
                0.89,
            ),
            ("start", vec3(-12., 1.94, -102.1), xyz(START, 1.81), 0.91),
        ]
        .into_iter()
        .map(|(name, position, target, fovy)| {
            (
                format!("{folder}/{name}.png"),
                Camera3D {
                    position,
                    target,
                    up: Vec3::Y,
                    z_near: 0.07,
                    z_far: 1600.,
                    fovy,
                    ..Default::default()
                },
            )
        })
        .collect();
    }
    if std::env::args().any(|a| a == "--park") {
        return park(&folder);
    }
    if std::env::args().any(|a| a == "--roads" || a == "--landscape") {
        return roads(&folder, scene);
    }
    if std::env::args().any(|a| a == "--zhi-courts") {
        return zhiyuan_courts(&folder);
    }
    if std::env::args().any(|a| a == "--dorm-pano") {
        return dorm_panorama(&folder);
    }
    if std::env::args().any(|a| a == "--doors") {
        return doors(&folder);
    }
    if std::env::args().any(|a| a == "--interior") {
        let base = xyz(library::CENTER, library::DECK);
        return [
            (
                "threshold",
                vec3(0., 1.64, -32.4),
                vec3(0., 2.46, -5.),
                1.03,
            ),
            ("court", vec3(0., 1.64, -15.55), vec3(0., 6.75, 2.), 1.18),
            ("light", vec3(2., 1.64, -9.), vec3(-1.4, 12., 0.3), 1.28),
            ("seats", vec3(1.6, 1.63, 11.3), vec3(-3.1, 2.55, -5.), 1.08),
            (
                "shelves",
                vec3(17.82, 1.62, -17.59),
                vec3(13.86, 1.33, -14.),
                1.09,
            ),
            (
                "reading",
                vec3(17.46, 1.64, -8.6),
                vec3(13.99, 1.39, -3.7),
                1.12,
            ),
            (
                "tower",
                vec3(10.62, 1.62, -3.1),
                vec3(14.8, 1.87, 0.45),
                1.05,
            ),
            (
                "service",
                vec3(3.76, 1.65, 31.),
                vec3(-0.6, 1.88, 25.),
                1.12,
            ),
            (
                "gallery",
                vec3(9.6, 6.74, 2.3),
                vec3(-0.6, 6.36, -10.5),
                1.27,
            ),
            (
                "mezzanine",
                vec3(15.95, 6.74, 16.8),
                vec3(7.9, 6.68, 19.6),
                1.22,
            ),
            (
                "east-wing",
                vec3(18.6, 1.64, -26.6),
                vec3(28., 2., -5.),
                1.10,
            ),
            (
                "west-wing",
                vec3(-35., 1.64, 24.),
                vec3(-25., 1.95, 3.),
                1.10,
            ),
            ("upper", vec3(-4.2, 8.15, 14.55), vec3(0., 4., -1.), 1.29),
        ]
        .into_iter()
        .map(|(name, eye, aim, fovy)| {
            (
                format!("{folder}/{name}.png"),
                Camera3D {
                    position: base + eye,
                    target: base + aim,
                    up: Vec3::Y,
                    fovy,
                    z_near: 0.047,
                    z_far: 700.,
                    ..Default::default()
                },
            )
        })
        .collect();
    }
    let library = std::env::args().any(|a| a == "--library");
    let sports = std::env::args().any(|a| a == "--sports");
    let north = std::env::args().any(|a| a == "--north");
    if north || sports || library || std::env::args().any(|a| a == "--boxue") {
        // Each group starts with a fixed viewpoint fitted to its cube face
        // in 56889. The remaining views expose occluded roof lines.
        let eye = vec3(104., 162., 303.);
        let views: &[(&str, Vec3, Vec3, f32)] = if north {
            &[
                (
                    "north-plan",
                    vec3(0., 310., -358.),
                    vec3(0., 0., -358.),
                    0.623,
                ),
                (
                    "north-lake",
                    vec3(61., 72., -475.),
                    vec3(0., 4., -360.),
                    0.775,
                ),
                (
                    "north-facade",
                    vec3(1., 5., -405.),
                    vec3(0., 12., -341.),
                    0.775,
                ),
                (
                    "north-end",
                    vec3(53., 23., -373.),
                    vec3(4., 11., -332.),
                    0.79,
                ),
                (
                    "north-garden",
                    vec3(-46., 17., -313.),
                    vec3(0., 9., -319.),
                    0.81,
                ),
                (
                    "north-bridge",
                    vec3(47., 9., -384.),
                    vec3(1., 3., -396.),
                    0.827,
                ),
                (
                    "north-deck",
                    vec3(-5., 2.6, -369.),
                    vec3(1., 2., -408.),
                    0.94,
                ),
                (
                    "north-bend",
                    vec3(98., 38., -309.),
                    vec3(37., 2., -368.),
                    0.85,
                ),
                (
                    "north-plaza",
                    vec3(0., 230., -145.),
                    vec3(0., 0., -145.),
                    0.699,
                ),
                ("north-pano", eye, vec3(48., 1., -144.), 0.144),
                ("north-roof", eye, vec3(0., 25., -335.), 0.083),
                // Looking back towards the lake elevation from Jianhu 56888/l.
                (
                    "north-jianhu",
                    vec3(822.709, 111.044, -577.534),
                    vec3(0., 13., -334.),
                    0.063,
                ),
                (
                    "north-ramp",
                    vec3(55., -1.04, -164.7),
                    vec3(78., 1.2, -163.),
                    0.88,
                ),
                (
                    "north-east",
                    vec3(90., 4.2, -158.),
                    vec3(61., 1.4, -165.),
                    0.758,
                ),
                (
                    "north-west",
                    vec3(-90., 4.7, -80.),
                    vec3(-61., 1., -74.),
                    0.81,
                ),
                (
                    "north-steps",
                    vec3(39., 3.1, -125.),
                    vec3(49., 0.45, -122.),
                    0.85,
                ),
                (
                    "north-approach",
                    vec3(75., 1.67, -163.),
                    vec3(53., 0.1, -163.),
                    0.94,
                ),
            ]
        } else if sports {
            // Fit to the west-facing cube face 56889/r. Six perspectives
            // share a lens centre so photo comparisons don't shift the scene.
            let eye = vec3(99.07044, 159.72813, 298.50662);
            &[
                ("sports-zone", eye, vec3(-266.6, -13.64, 533.56), 0.43),
                ("sports-stadium", eye, vec3(-353.34, 18.03, 557.05), 0.282),
                ("sports-east", eye, vec3(-256.07, 26.09, 500.78), 0.163),
                ("sports-gym", eye, vec3(-149.2, 14.14, 475.74), 0.282),
                ("sports-dome", eye, vec3(-152.78, 25.88, 474.24), 0.171),
                ("sports-art", eye, vec3(-355.51, 19.87, 670.81), 0.159),
                (
                    "sports-plan",
                    vec3(-296., 415., 546.),
                    vec3(-296., 0., 546.),
                    0.724,
                ),
                (
                    "sports-bowl",
                    vec3(-348., 163., 698.),
                    vec3(-374., 1., 540.),
                    0.954,
                ),
                (
                    "sports-west",
                    vec3(-334., 4.7, 532.),
                    vec3(-425., 11., 553.),
                    0.85,
                ),
                (
                    "sports-seats",
                    vec3(-399., 5., 548.),
                    vec3(-320., 8., 527.),
                    0.98,
                ),
                (
                    "sports-stairs",
                    vec3(-250., 14., 601.),
                    vec3(-297., 6., 532.),
                    0.81,
                ),
                (
                    "sports-entry",
                    vec3(-123., 8.1, 392.),
                    vec3(-175., 11., 468.),
                    0.834,
                ),
                (
                    "sports-glass",
                    vec3(-108., 10., 447.),
                    vec3(-164., 14., 499.),
                    0.81,
                ),
                (
                    "sports-bridge",
                    vec3(-75., 38., 586.),
                    vec3(-172., 9., 559.),
                    0.923,
                ),
                (
                    "sports-court",
                    vec3(-377., 11., 595.),
                    vec3(-364., 15., 666.),
                    0.922,
                ),
            ]
        } else if library {
            // Same lens centre as the Boxue survey, using the unrounded fit.
            let eye = vec3(104.03922, 162.01974, 303.20615);
            &[
                ("library-wide", eye, vec3(-3., 30., 29.), 0.417),
                ("library-south", eye, vec3(-3., 34., 27.), 0.286),
                ("library-crown", eye, vec3(-3., 55., 2.), 0.198),
                ("library-entry", eye, vec3(-3., 13., 41.), 0.149),
                ("library-houde", eye, vec3(-3., 2., 60.), 318. / 1000.),
                // Walk-up checks for the two entrances and the corner of the plinth.
                (
                    "library-walk",
                    vec3(-3.25, 1.68, 79.),
                    vec3(-3.25, 11.4, 40.),
                    0.81,
                ),
                (
                    "library-landing",
                    vec3(-9.6, 7.08, 46.4),
                    vec3(-3.25, 12.5, 34.),
                    1.1,
                ),
                (
                    "library-lanterns",
                    vec3(70.4, 1.68, 64.),
                    vec3(56., 4.8, 55.),
                    0.85,
                ),
                (
                    "library-north-walk",
                    vec3(3.5, 1.68, -78.),
                    vec3(-3.25, 10., -41.),
                    0.81,
                ),
                (
                    "library-axis",
                    vec3(-3.25, 3., 113.),
                    vec3(-3.25, 29., 35.),
                    0.87,
                ),
                (
                    "library-north",
                    vec3(-43., 29., -134.),
                    vec3(-3., 29., -10.),
                    0.76,
                ),
                // Matched views of the north entrance and Boxue Square.
                (
                    "library-north-air",
                    vec3(48., 142., -231.),
                    vec3(-3., 6., -108.),
                    1.,
                ),
                (
                    "library-north-wall",
                    vec3(-3.25, 1.68, -101.),
                    vec3(-3.25, 6.95, -53.),
                    0.71,
                ),
                (
                    "library-north-side",
                    vec3(56., 14., -89.),
                    vec3(26., 4., -57.),
                    0.86,
                ),
                (
                    "library-north-square",
                    vec3(16., 65., -45.),
                    vec3(0., 4., -144.),
                    1.14,
                ),
                (
                    "library-screen",
                    vec3(103., 26., 29.),
                    vec3(38., 31., 0.),
                    0.946,
                ),
                (
                    "library-roof",
                    vec3(28., 117., 58.),
                    vec3(-3., 44., -4.),
                    0.98,
                ),
                (
                    "library-stairs",
                    vec3(11., 2.6, 71.),
                    vec3(-5., 10., 39.),
                    1.06,
                ),
                (
                    "library-plan",
                    vec3(-3.25, 237., 21.),
                    vec3(-3.25, 0., 21.),
                    0.82,
                ),
                (
                    "library-square",
                    vec3(36., 54., 126.),
                    vec3(-3., 0., 65.),
                    1.01,
                ),
            ]
        } else if std::env::args().any(|a| a == "--gates") {
            &[
                (
                    "north-out",
                    vec3(456.0, 1.74, -426.0),
                    vec3(430.0, 1.39, -413.0),
                    0.86,
                ),
                (
                    "north-wall",
                    vec3(436.0, 1.67, -428.0),
                    vec3(424.0, 1.59, -419.0),
                    0.75,
                ),
                (
                    "north-entries",
                    vec3(455.0, 1.7, -419.0),
                    vec3(441.0, 1.67, -402.0),
                    0.83,
                ),
                (
                    "north-inside",
                    vec3(420.0, 1.79, -393.0),
                    vec3(433.0, 1.64, -411.0),
                    0.91,
                ),
                (
                    "north-aerial",
                    vec3(454.0, 39.0, -435.0),
                    vec3(433.0, 0.0, -410.0),
                    0.93,
                ),
                (
                    "north-walk",
                    vec3(450.0, 1.6, -409.0),
                    vec3(442.0, 1.6, -401.0),
                    0.94,
                ),
                (
                    "east-out",
                    vec3(442.0, 1.68, 99.0),
                    vec3(417.0, 3.68, 90.0),
                    0.92,
                ),
                (
                    "east-stone",
                    vec3(431.0, 1.66, 90.0),
                    vec3(416.0, 5.45, 84.0),
                    0.92,
                ),
                (
                    "east-lettering",
                    vec3(421., 1.7, 82.3),
                    vec3(416., 1.38, 81.7),
                    0.78,
                ),
                (
                    "east-tower",
                    vec3(422., 1.84, 101.),
                    vec3(407., 4.65, 114.),
                    0.79,
                ),
                (
                    "west-lettering",
                    vec3(-519., 1.74, 123.),
                    vec3(-509., 1.48, 125.3),
                    0.74,
                ),
                (
                    "west-junction",
                    vec3(-525., 2.15, 109.8),
                    vec3(-509., 1.5, 115.),
                    0.88,
                ),
                (
                    "east-entries",
                    vec3(430.0, 1.65, 97.0),
                    vec3(415.0, 1.4, 98.0),
                    0.85,
                ),
                (
                    "east-inside",
                    vec3(392.0, 1.8, 92.0),
                    vec3(419.0, 3.46, 92.0),
                    0.94,
                ),
                (
                    "east-aerial",
                    vec3(449.0, 37.0, 118.0),
                    vec3(415.0, 0.0, 93.0),
                    0.91,
                ),
                (
                    "east-fence",
                    vec3(423.0, 1.65, 69.0),
                    vec3(415.0, 4.22, 84.0),
                    0.99,
                ),
                (
                    "west-out",
                    vec3(-531.0, 1.73, 84.0),
                    vec3(-503.0, 1.5, 86.0),
                    0.83,
                ),
                (
                    "west-inside",
                    vec3(-476.0, 1.73, 89.0),
                    vec3(-506.0, 1.64, 86.0),
                    0.83,
                ),
                (
                    "west-walk",
                    vec3(-518.0, 1.68, 80.0),
                    vec3(-503.0, 1.63, 82.0),
                    0.89,
                ),
                (
                    "west-south",
                    vec3(-523.0, 1.76, 112.0),
                    vec3(-505.0, 1.36, 111.0),
                    0.88,
                ),
                (
                    "west-aerial",
                    vec3(-533.0, 31.0, 115.0),
                    vec3(-502.0, 0.0, 93.0),
                    0.94,
                ),
                (
                    "west-cut",
                    vec3(-535.0, 12.0, 104.0),
                    vec3(-474.0, 0.0, 98.0),
                    0.85,
                ),
            ]
        } else if std::env::args().any(|a| a == "--details") {
            &[
                (
                    "wut-front",
                    vec3(0., 1.73, -230.4),
                    vec3(0., 1.8, -240.),
                    0.68,
                ),
                (
                    "wut-square",
                    vec3(-5.4, 1.82, -220.),
                    vec3(0., 7.2, -252.),
                    0.96,
                ),
                (
                    "wut-return",
                    vec3(8.2, 2.3, -247.2),
                    vec3(0., 1.53, -240.),
                    0.78,
                ),
                (
                    "math-corner",
                    vec3(233., 2., -37.),
                    vec3(220., 7., -49.),
                    1.04,
                ),
                (
                    "math-court",
                    vec3(235., 2., -29.),
                    vec3(224., 7., -59.),
                    0.84,
                ),
                (
                    "east-gable",
                    vec3(194., 3., -257.),
                    vec3(180., 9., -257.),
                    1.14,
                ),
                (
                    "east-slot",
                    vec3(133., 2., -233.),
                    vec3(147., 8., -245.),
                    1.14,
                ),
                (
                    "west-entry",
                    vec3(-139., 2., -235.),
                    vec3(-151., 7., -246.),
                    1.15,
                ),
                (
                    "main-wing",
                    vec3(65., 2., -231.5),
                    vec3(70., 9., -241.),
                    1.32,
                ),
                (
                    "main-front",
                    vec3(0., 2., -143.),
                    vec3(0., 10., -258.),
                    0.84,
                ),
                (
                    "main-tower",
                    vec3(-22., 2., -217.),
                    vec3(-43., 13., -239.),
                    1.05,
                ),
                ("main-east", vec3(50., 2., -215.), vec3(40., 13., -244.), 1.),
                (
                    "main-arc",
                    vec3(-7., 2., -253.),
                    vec3(-27., 11., -272.),
                    1.02,
                ),
                (
                    "main-entry",
                    vec3(0., 1.7, -250.),
                    vec3(0., 6., -287.),
                    0.81,
                ),
                ("main-roof", vec3(2., 139., -176.), vec3(0., 0., -276.), 0.9),
                (
                    "north-front",
                    vec3(0., 5.8, -391.),
                    vec3(0., 11., -344.),
                    0.91,
                ),
                (
                    "north-steps",
                    vec3(-8., 1.7, -358.),
                    vec3(0., 2.2, -345.),
                    0.89,
                ),
                (
                    "north-rear",
                    vec3(-29., 2., -316.),
                    vec3(-10., 10., -324.),
                    1.15,
                ),
                (
                    "north-side",
                    vec3(49., 2., -353.),
                    vec3(25., 10., -337.),
                    1.08,
                ),
                ("bridge", vec3(23., 2., -316.), vec3(0., 6., -294.), 1.06),
                (
                    "east-front",
                    vec3(94., 1.85, -237.5),
                    vec3(107., 8., -244.5),
                    1.32,
                ),
                (
                    "east-entry",
                    vec3(101., 1.8, -231.),
                    vec3(111., 3.9, -245.),
                    0.86,
                ),
                (
                    "east-end",
                    vec3(84., 2., -247.),
                    vec3(101., 9., -257.),
                    1.06,
                ),
                (
                    "east-court",
                    vec3(111., 1.67, -255.),
                    vec3(137., 4., -259.),
                    0.94,
                ),
                (
                    "east-return",
                    vec3(183.5, 2., -233.2),
                    vec3(166., 9., -245.),
                    1.02,
                ),
                (
                    "west-front",
                    vec3(-97., 1.85, -232.),
                    vec3(-120., 9.6, -249.),
                    1.06,
                ),
                (
                    "west-end",
                    vec3(-96.8, 10.2, -265.),
                    vec3(-102., 10.2, -265.),
                    1.82,
                ),
                (
                    "west-windows",
                    vec3(-120., 1.8, -227.),
                    vec3(-122., 10., -246.),
                    1.07,
                ),
                (
                    "west-low",
                    vec3(-212., 2., -221.),
                    vec3(-204., 8., -247.),
                    0.92,
                ),
                (
                    "west-portico",
                    vec3(-235., 2., -241.),
                    vec3(-218., 6., -250.),
                    1.09,
                ),
                (
                    "west-roof",
                    vec3(-162., 98., -189.),
                    vec3(-168., 0., -261.),
                    0.87,
                ),
                (
                    "east-roof",
                    vec3(139., 94., -183.),
                    vec3(142., 0., -261.),
                    0.76,
                ),
                ("group", vec3(0., 259., -50.), vec3(0., 0., -273.), 0.87),
            ]
        } else {
            &[
                ("boxue-south", eye, vec3(-21., 11., -258.), 0.453),
                ("boxue-arc", eye, vec3(0., 14., -256.), 0.171),
                ("boxue-west-pano", eye, vec3(-166., 11., -262.), 0.142),
                ("boxue-east-pano", eye, vec3(140., 11., -264.), 0.111),
                ("boxue-plaza-pano", eye, vec3(48., 1., -144.), 0.144),
                (
                    "boxue-front",
                    vec3(0., 7., -177.),
                    vec3(0., 12., -268.),
                    1.16,
                ),
                (
                    "boxue-west",
                    vec3(-113., 40., -143.),
                    vec3(-163., 11., -260.),
                    0.74,
                ),
                (
                    "boxue-east",
                    vec3(162., 38., -172.),
                    vec3(140., 10., -266.),
                    0.66,
                ),
                (
                    "boxue-north",
                    vec3(67., 56., -411.),
                    vec3(0., 13., -308.),
                    0.72,
                ),
                (
                    "boxue-plaza",
                    vec3(2., 126., -36.),
                    vec3(0., 4., -154.),
                    0.92,
                ),
                (
                    "boxue-plan",
                    vec3(-24., 385., -272.),
                    vec3(-24., 0., -272.),
                    0.674,
                ),
                (
                    "boxue-court",
                    vec3(122., 1.7, -259.),
                    vec3(149., 8., -269.),
                    1.08,
                ),
                (
                    "boxue-passage",
                    vec3(0., 1.75, -270.),
                    vec3(0., 7., -322.),
                    0.95,
                ),
            ]
        };
        return views
            .iter()
            .copied()
            .map(|(name, position, target, fovy)| {
                (
                    format!("{folder}/{name}.png"),
                    Camera3D {
                        position,
                        target,
                        fovy,
                        up: if position.xz() == target.xz() {
                            -Vec3::Z
                        } else {
                            Vec3::Y
                        },
                        z_near: if position.y > 90. { 5. } else { 0.35 },
                        z_far: 1600.,
                        ..Default::default()
                    },
                )
            })
            .collect();
    }
    let mut poses = Vec::new();
    let mut table = String::from("name,x,z,w,d,angle,levels\n");
    for (i, b) in zhiyuan::PLACES.iter().enumerate() {
        if !b.name.ends_with('舍') || b.depth == 0. {
            continue;
        }
        writeln!(
            table,
            "{},{},{},{},{},{},{}",
            b.name,
            b.center.x,
            b.center.y,
            b.width,
            b.depth,
            b.angle,
            buildings::levels(i)
        )
        .unwrap();
        let u = dir(b.angle).perp();
        for (j, (x, z, h)) in [
            (0., 1., 0.15),
            (0., -1., 0.15),
            (0.60, 0.78, 0.88),
            (0., 0., 1.15),
        ]
        .into_iter()
        .enumerate()
        {
            let court = matches!(i, 39 | 40) && j >= 2;
            let target = xyz(
                if court {
                    residence::court_center(i)
                } else if matches!(i, 39 | 40) && j == 1 {
                    // The north view must face the outside of the other wing.
                    2. * residence::court_center(i) - b.center
                } else {
                    b.center
                },
                buildings::levels(i) as f32 * 1.84,
            );
            let scale = if court { 80. } else { b.width.max(54.) };
            poses.push((
                format!("{folder}/d{i:02}-{j}.png"),
                Camera3D {
                    target,
                    position: target + xyz(u * x + u.perp() * z, h) * scale,
                    up: if j == 3 { -xyz(u.perp(), 0.) } else { Vec3::Y },
                    fovy: if j < 2 { 0.73 } else { 0.85 },
                    z_near: if j < 2 { scale - 16. } else { 1. },
                    z_far: 800.,
                    ..Default::default()
                },
            ));
        }
    }
    std::fs::write(format!("{folder}/dorm.csv"), table).unwrap();
    let mut layout = String::new();
    for b in &scene.walls {
        if b.r.max_element() >= 4. {
            writeln!(layout, "B,{},{},{},{}", b.p.x, b.p.y, b.r.x, b.r.y).unwrap();
        }
    }
    for r in &scene.roads {
        writeln!(
            layout,
            "R,{},{},{},{},{}",
            r.a.x, r.a.y, r.b.x, r.b.y, r.width
        )
        .unwrap();
    }
    std::fs::write(format!("{folder}/layout.csv"), layout).unwrap();
    for (name, x, z, h) in [
        ("zhi", -422., -74., 410.),
        ("hui", -411., 263., 380.),
        ("yue", 260., 244., 380.),
        ("zhuo", 226., 548., 435.),
        ("sport", -260., 565., 405.),
        ("north", 0., -173., 435.),
        ("east", 295., -82., 378.),
    ] {
        poses.push((
            format!("{folder}/{name}.png"),
            Camera3D {
                target: vec3(x, 0., z),
                position: vec3(x, h * 0.74, z + h * 0.46),
                up: Vec3::Y,
                fovy: 1.04,
                z_near: 3.,
                z_far: 1600.,
                ..Default::default()
            },
        ));
    }
    let a1 = zhiyuan::A1;
    poses.push((
        format!("{folder}/a1.png"),
        Camera3D {
            position: xyz(a1.center + pt(0., 39.), 11.5),
            target: xyz(a1.center + pt(0., a1.depth * 0.5), 4.7),
            up: Vec3::Y,
            fovy: 1.23,
            z_far: 800.,
            ..Default::default()
        },
    ));
    for (prefix, j, i) in [
        ("lab", zhiyuan::LABS.as_slice()),
        ("east", zhiyuan::EAST.as_slice()),
        ("lab-south", &[zhiyuan::CIVIL_SOUTH]),
    ]
    .into_iter()
    .flat_map(|(prefix, ids)| ids.iter().enumerate().map(move |(j, &id)| (prefix, j, id)))
    {
        let p = zhiyuan::PLACES[i];
        let normal = p.along().perp();
        let front = p.center + normal * p.depth * 0.5;
        poses.push((
            format!("{folder}/{prefix}{}.png", j + 1),
            Camera3D {
                position: xyz(front + normal * 17., 3.4),
                target: xyz(front, 5.6),
                up: Vec3::Y,
                fovy: 0.91,
                z_near: if i == zhiyuan::LABS[1] {
                    11.
                } else if prefix == "east" {
                    7.
                } else {
                    1.
                },
                z_far: 800.,
                ..Default::default()
            },
        ));
    }
    for (name, position, target) in [
        ("longyun-air", vec3(51., 66., -334.), xyz(lake::CENTER, 0.)),
        (
            "zhiyuan-court",
            vec3(-196., 70., -21.),
            vec3(-284., 7., -31.),
        ),
        (
            "zhuoyuan-spine",
            vec3(388., 78., 541.),
            vec3(311., 12., 504.),
        ),
        ("arts-park", vec3(344., 83., -81.), vec3(438., 3., -140.)),
        ("science", vec3(236., 95., -17.), vec3(322., 3., -78.)),
        ("workshops", vec3(302., 84., 278.), vec3(165., 3., 204.)),
        ("mgmt-air", vec3(-118., 54., 118.), vec3(-172., 8., 31.)),
        ("eastlib-air", vec3(92., 72., 126.), vec3(166., 8., 4.)),
        ("library-air", vec3(52., 64., 122.), vec3(0., 24., 0.)),
        (
            "gym-pool-air",
            vec3(-46., 76., 522.),
            vec3(-176., 10., 555.),
        ),
        (
            "stadium-air",
            vec3(-210., 84., 490.),
            vec3(-382., 12., 560.),
        ),
    ] {
        poses.push((
            format!("{folder}/{name}.png"),
            Camera3D {
                position,
                target,
                up: Vec3::Y,
                fovy: 1.05,
                z_near: 0.35,
                z_far: 900.,
                ..Default::default()
            },
        ));
    }
    if std::env::args().any(|a| a == "--overview") {
        poses.retain(|s| {
            !["-0.png", "-1.png", "-2.png", "-3.png"]
                .iter()
                .any(|suffix| s.0.ends_with(suffix))
        });
    }
    poses
}

// Capture real simulation steps rather than posing separate models for previews.
pub fn lakeside(frame: usize, g: &mut Game, scene: &Scene) -> bool {
    match frame {
        0 => {
            *g = Game::default();
            g.visit(zhiyuan::BRIDGE, true);
            g.time = 8.;
            g.p = pt(9., -365.);
            g.zoom = 5.5;
            g.pitch = 0.03;
        }
        3 => {
            get_screen_data().export_png("bridge.png");
            g.p = pt(33., -381.);
            g.yaw = -1.19;
            g.zoom = 6.4;
            g.pitch = 0.087;
            g.bike = false;
        }
        6 => {
            get_screen_data().export_png("longyun.png");
            g.p = pt(29., -394.);
            g.yaw = -0.68;
            g.face = -PI * 0.5;
            g.pitch = 0.22;
            g.zoom = 2.86;
            g.nearby_solids(scene);
            for _ in 0..73 {
                g.velocity = dir(g.face) * 1.62;
                g.foot_step(1. / 60., false, false);
                g.time += 1. / 60.;
            }
        }
        9 => {
            get_screen_data().export_png("swim.png");
            g.velocity = Vec2::ZERO;
            for _ in 0..90 {
                g.foot_step(1. / 60., false, false);
                g.time += 1. / 60.;
            }
            g.yaw = 0.57;
            g.pitch = 0.19;
            g.zoom = 2.43;
        }
        12 => {
            get_screen_data().export_png("tread.png");
            *g = Game {
                p: pt(113., -347.),
                driving: true,
                velocity: pt(0., -18.),
                yaw: -1.08,
                pitch: 0.21,
                zoom: 2.5,
                ..Default::default()
            };
            for _ in 0..37 {
                g.nearby_solids(scene);
                g.wildlife
                    .step(1. / 60., g.time, g.p, g.velocity.length(), &scene.walls);
                g.vehicle_step(1. / 60.);
                g.time += 1. / 60.;
            }
        }
        15 => {
            get_screen_data().export_png("splash.png");
            *g = Game {
                p: pt(4., -367.),
                driving: true,
                velocity: pt(0., -14.),
                yaw: 0.54,
                pitch: 0.19,
                zoom: 4.,
                ..Default::default()
            };
            for _ in 0..117 {
                g.nearby_solids(scene);
                g.vehicle_step(1. / 60.);
                g.time += 1. / 60.;
            }
        }
        18 => {
            get_screen_data().export_png("crossing.png");
            *g = Game {
                p: lake::CENTER,
                driving: true,
                face: PI * 0.5,
                h: lake::deck(lake::CENTER),
                velocity: pt(17., 0.),
                yaw: 0.64,
                pitch: 0.24,
                zoom: 2.05,
                ..Default::default()
            };
            for _ in 0..48 {
                g.nearby_solids(scene);
                g.vehicle_step(1. / 60.);
                g.time += 1. / 60.;
            }
        }
        21 => {
            get_screen_data().export_png("rebound.png");
            return true;
        }
        _ => {}
    }
    false
}

pub const FRAMES: usize = 690;
pub fn demo_dir() -> Option<std::path::PathBuf> {
    let folder = std::path::PathBuf::from(std::env::args().skip_while(|a| a != "--demo").nth(1)?);
    std::fs::create_dir_all(&folder).unwrap();
    Some(folder)
}

// Silent 30 fps inspection reel. Two fixed simulation steps per output frame.
// The cameras follow the real contact, pose and water code used during play.
pub fn demo(frame: usize, g: &mut Game, scene: &Scene) -> Camera3D {
    const DT: f32 = 1. / 60.;
    let t = frame as f32 / 30.;
    let camera = |position, target| Camera3D {
        position,
        target,
        up: Vec3::Y,
        z_near: 0.12,
        z_far: 900.,
        fovy: 0.86,
        ..Default::default()
    };
    match frame {
        0 => {
            *g = Game {
                p: pt(5., -364.),
                velocity: pt(0., -14.),
                driving: true,
                ..Default::default()
            }
        }
        120 => {
            *g = Game {
                p: pt(31., -395.),
                face: -PI * 0.5,
                ..Default::default()
            };
            for _ in 0..120 {
                g.foot_step(DT, false, false);
            }
        }
        270 => {
            *g = Game {
                p: pt(113., -341.),
                velocity: pt(0., -18.),
                driving: true,
                ..Default::default()
            }
        }
        360 => {
            *g = Game {
                p: lake::CENTER - Vec2::X * 2.,
                h: lake::deck(lake::CENTER),
                face: PI * 0.5,
                velocity: pt(17., 0.),
                driving: true,
                ..Default::default()
            }
        }
        420 => {
            *g = Game {
                p: pt(-395.7, 52.8),
                velocity: pt(0., -11.),
                bike: true,
                time: 2.4,
                ..Default::default()
            }
        }
        510 => {
            *g = Game {
                bird: true,
                ..Default::default()
            }
        }
        _ => {}
    }
    for _ in 0..2 {
        if g.step_ending(DT, false) {
            continue;
        }
        g.time += DT;
        if g.bird {
            continue;
        }
        g.wildlife
            .step(DT, g.time, g.p, g.velocity.length(), &scene.walls);
        g.nearby_solids(scene);
        g.step_people(DT, scene);
        if g.driving || g.bike {
            let old = g.p;
            g.vehicle_step(DT);
            g.road_step(old, DT, &scene.walls);
            g.pursuit_step(DT, &scene.walls);
        } else {
            let speed = if frame < 225 { 2.12 } else { 0. };
            g.velocity = g.velocity.lerp(dir(g.face) * speed, 0.19);
            g.foot_step(DT, false, false);
        }
    }
    match frame {
        0..120 => camera(
            vec3(38. - 1.7 * t, 4.45 + t * 3.6, -385. - t * 2.56),
            vec3(4., 2., -389. - t * 3.24),
        ),
        120..270 => {
            let d = dir(-1.05 + (t - 4.) * 0.56);
            camera(xyz(g.p - d * 2.95, 1.08), xyz(g.p, 0.21))
        }
        270..360 => camera(xyz(g.p + pt(6.4, 3.6), 2.54), xyz(g.p, 0.49)),
        360..420 => camera(
            xyz(g.p + pt(-3.3, 5.4), 5.26) + g.motion.fx.shake(),
            xyz(g.p + pt(0.84, 0.), 3.54),
        ),
        420..510 => camera(
            xyz(g.p + pt(5.8, 3.1), 2.46) + g.motion.fx.shake(),
            xyz(g.p + pt(0., -1.92), 0.93),
        ),
        510..570 => camera(
            vec3(-229., 48., -54. - (t - 17.) * 14.),
            vec3(-285., 10., -71.),
        ),
        570..630 => camera(
            vec3(349., 67., -60. - (t - 19.) * 15.),
            vec3(443., 5., -135.),
        ),
        _ => camera(
            vec3(258. + (t - 21.) * 16., 94., 275.),
            vec3(172., 4., 201.),
        ),
    }
}

fn doors(folder: &str) -> Vec<(String, Camera3D)> {
    let mut poses = Vec::new();
    let mut add = |name: String, position: Vec3, target: Vec3, fovy: f32| {
        poses.push((
            format!("{folder}/door-{name}.png"),
            Camera3D {
                target,
                position,
                up: if position.xz() == target.xz() {
                    -Vec3::Z
                } else {
                    Vec3::Y
                },
                fovy,
                z_near: if position.y > 100. { 4. } else { 0.18 },
                z_far: 1600.,
                ..Default::default()
            },
        ));
    };
    let mut table = String::from(
        "id,name,x,z,w,d,angle,levels,gateX,gateZ,normalX,normalZ,arrivalX,arrivalZ,doorX,doorZ,doorNormalX,doorNormalZ\n",
    );
    for i in buildings::dorm_ids() {
        let b = zhiyuan::PLACES[i];
        let e = residence::entry(i);
        let n = -dir(e.yaw);
        let a = e.approach();
        let door = residence::lobby(i).unwrap_or(e);
        let inward = dir(door.yaw);
        let h = buildings::levels(i);
        writeln!(
            table,
            "{i},{},{},{},{},{},{},{h},{:.2},{:.2},{:.4},{:.4},{:.2},{:.2},{:.2},{:.2},{:.4},{:.4}",
            b.name,
            b.center.x,
            b.center.y,
            b.width,
            b.depth,
            b.angle,
            e.center.x,
            e.center.y,
            n.x,
            n.y,
            a.x,
            a.y,
            door.center.x,
            door.center.y,
            -inward.x,
            -inward.y
        )
        .unwrap();
        if residence::lobby(i).is_some() {
            add(
                format!("{i:02}-inside"),
                xyz(door.point(0., 7.), 1.78),
                xyz(door.center, 1.97),
                0.82,
            );
        }
        add(
            format!("{i:02}"),
            xyz(e.point(e.label, 11.9), 2.3),
            xyz(e.point(0., 0.), 3.65),
            0.935,
        );
        let target = if matches!(i, 39 | 40) {
            residence::court_center(i)
        } else {
            b.center
        };
        let end = if (20..=31).contains(&i) { -1. } else { 1. };
        let depth = if matches!(i, 39 | 40) {
            78.
        } else {
            b.width.max(60.)
        };
        add(
            format!("{i:02}-wing"),
            xyz(
                target + Vec2::from_angle(b.angle).rotate(pt(end * 0.78, 0.61)) * depth,
                depth * 0.8,
            ),
            // Keep the camera fixed to the pre-correction height.
            xyz(target, if (27..=31).contains(&i) { 15.03 } else { 10.02 }),
            0.79,
        );
    }
    for (name, p, h, t, fov) in [
        ("zhi", pt(-381., -54.), 151., pt(-500., -103.), 1.22),
        ("zhi-east", pt(-180., -22.), 128., pt(-316., -26.), 1.13),
        ("hui", pt(-285., 265.), 130., pt(-486., 286.), 1.23),
        ("yue", pt(144., 208.), 132., pt(316., 224.), 1.15),
        ("zhuo", pt(138., 497.), 156., pt(303., 520.), 1.08),
        ("spine", pt(432., 508.), 125., pt(300., 529.), 1.25),
    ] {
        add(name.into(), xyz(p, h), xyz(t, 6.), fov);
    }
    std::fs::write(format!("{folder}/doors.csv"), table).unwrap();
    poses
}

// Inspection cameras for the 4470 px L/R faces of 720yun Nanhu 56889.
// Fix them independently of PLACES so revisions can be compared directly.
fn dorm_panorama(folder: &str) -> Vec<(String, Camera3D)> {
    let right = vec3(106.63442, 161.44444, 305.18683);
    let left = vec3(104.03922, 162.01974, 303.20615);
    [
        (
            "zhi-eight",
            right,
            vec3(-267.98514, 68.99853, -12.79735),
            0.083,
        ),
        ("zhi", right, vec3(-310.28317, 58.75148, 48.99573), 0.186),
        ("hui", right, vec3(-377.3496, 37.20968, 287.15384), 0.279),
        ("yue", left, vec3(437.65018, -87.14252, 26.39952), 0.386),
    ]
    .into_iter()
    .map(|(name, position, target, fovy)| {
        (
            format!("{folder}/{name}.png"),
            Camera3D {
                position,
                target,
                up: Vec3::Y,
                fovy,
                z_near: 3.,
                z_far: 1600.,
                ..Default::default()
            },
        )
    })
    .collect()
}

fn zhiyuan_courts(folder: &str) -> Vec<(String, Camera3D)> {
    let mut out = Vec::new();
    let mut shot = |name: &str, position: Vec3, target: Vec3, fovy: f32| {
        out.push((
            format!("{folder}/{name}.png"),
            Camera3D {
                position,
                target,
                fovy,
                up: if position.xz() == target.xz() {
                    -Vec3::Z
                } else {
                    Vec3::Y
                },
                z_near: 0.24,
                z_far: 1600.,
                ..Default::default()
            },
        ));
    };
    // The B/R seam crosses the parcel. Reuse the exact west camera
    // rather than inventing new roof correspondences for the empty plot.
    shot(
        "site",
        vec3(106.63442, 161.44444, 305.18683),
        vec3(-284., 10.5, -31.),
        0.18,
    );
    shot("pair", vec3(-174., 65., -24.), vec3(-284., 9., -31.), 0.902);
    for i in [39, 40] {
        let c = residence::court_center(i);
        let e = residence::entry(i);
        let n = i - 27;
        shot(&format!("top-{n}"), xyz(c, 98.), xyz(c, 0.), 0.91);
        shot(
            &format!("approach-{n}"),
            xyz(e.point(0., 23.), 5.7),
            xyz(e.center, 7.2),
            1.04,
        );
        shot(
            &format!("court-{n}"),
            xyz(e.point(6.4, -7.7), 2.8),
            xyz(c - pt(8., 3.), 8.6),
            0.91,
        );
    }
    out
}

fn park(folder: &str) -> Vec<(String, Camera3D)> {
    let mut out = Vec::new();
    let mut shot = |key: &str, eye: Vec3, look: Vec3, fovy: f32| {
        out.push((
            format!("{folder}/{key}.png"),
            Camera3D {
                position: eye,
                target: look,
                fovy,
                up: if eye.xz() == look.xz() {
                    -Vec3::Z
                } else {
                    Vec3::Y
                },
                z_near: 0.12,
                z_far: 2100.,
                ..Default::default()
            },
        ));
    };

    shot(
        "east-garden",
        vec3(132., 78., -55.),
        vec3(156., 1., -173.),
        0.87,
    );
    shot(
        "meadow",
        vec3(130., 2.3, -209.),
        vec3(148., 5., -164.),
        0.71,
    );
    shot("path", vec3(149., 4.5, -126.), vec3(166., 4., -163.), 0.79);
    shot(
        "statue",
        vec3(157., 7.6, -161.),
        vec3(151., 7., -166.),
        0.72,
    );
    shot(
        "grove",
        vec3(176., 4.7, -142.),
        vec3(182., 4.65, -152.),
        0.74,
    );
    shot("court", vec3(-15., 32., -215.), vec3(0., 0., -255.), 0.9);
    shot(
        "terrace",
        vec3(-10., 1.85, -254.),
        vec3(-6., 1.4, -277.),
        0.72,
    );
    shot("lawn", vec3(15., 1.6, -233.), vec3(1., 0.9, -249.), 0.74);
    shot(
        "meiling",
        vec3(324., 74., -257.),
        vec3(267., 1., -331.),
        0.89,
    );
    shot(
        "stone",
        vec3(319., 1.93, -325.),
        vec3(311., 1.42, -327.6),
        0.73,
    );
    shot(
        "plums",
        vec3(298., boxue::grade(pt(298., -335.)) + 1.72, -335.),
        vec3(279., 6.88, -349.),
        0.88,
    );
    shot(
        "hill",
        vec3(134., 1.97, -201.),
        vec3(143., 4.6, -163.),
        0.75,
    );
    out
}

// Keep crossings in riding order with distances from each individual door.
fn commute_routes(folder: &str, scene: &Scene) {
    let mut csv = String::from("dorm,goal,kind,x,z,metres,band_id\n");
    for id in commute::starts() {
        let d = zhiyuan::PLACES[id];
        for dest in [3, 1] {
            let start = d.approach();
            let path = commute::ride(&scene.walls, start, id, dest);
            let goal = STOPS[dest].0;
            let mut last = start;
            let mut metres = 0.;
            for p in &path {
                metres += p.distance(last);
                writeln!(
                    csv,
                    "{},{goal},P,{:.3},{:.3},{metres:.2},",
                    d.name, p.x, p.y
                )
                .unwrap();
                last = *p;
            }
            for (id, dist) in commute::crossings(start, &path) {
                let p = street::HUMPS[id].p;
                writeln!(
                    csv,
                    "{},{goal},H,{:.3},{:.3},{dist:.2},{}",
                    d.name,
                    p.x,
                    p.y,
                    id + 1
                )
                .unwrap();
            }
        }
    }
    std::fs::write(format!("{folder}/commutes.csv"), csv).unwrap();
}

fn roads(folder: &str, scene: &Scene) -> Vec<(String, Camera3D)> {
    commute_routes(folder, scene);
    let mut csv = String::from("kind,x,z,end_x,end_z,width\n");
    for r in &scene.roads {
        // Preserve the six-column format. A narrow asphalt drive is not a path.
        let kind = if r.carriageway && r.width < 7. {
            "S"
        } else {
            "R"
        };
        writeln!(
            csv,
            "{kind},{},{},{},{},{}",
            r.a.x, r.a.y, r.b.x, r.b.y, r.width
        )
        .unwrap();
    }
    for h in street::HUMPS {
        let half = dir(h.angle).perp() * h.span * 0.5;
        let (a, b) = (h.p - half, h.p + half);
        writeln!(csv, "H,{},{},{},{},0.53", a.x, a.y, b.x, b.y).unwrap();
    }
    campus::export_markings(&mut csv);
    std::fs::write(format!("{folder}/roads.csv"), csv).unwrap();
    let mut out = Vec::new();
    let mut shot = |key: &str, eye: Vec3, look: Vec3, fovy: f32| {
        out.push((
            format!("{folder}/{key}.png"),
            Camera3D {
                position: eye,
                target: look,
                fovy,
                up: if eye.xz() == look.xz() {
                    -Vec3::Z
                } else {
                    Vec3::Y
                },
                z_near: if eye.y > 80. { 4. } else { 0.12 },
                z_far: 2100.,
                ..Default::default()
            },
        ));
    };
    if std::env::args().any(|a| a == "--landscape") {
        let mut trees = String::from("x,z,ground,crown_radius\n");
        for &(p, r) in &scene.trees {
            writeln!(
                trees,
                "{:.2},{:.2},{:.3},{r:.2}",
                p.x,
                p.y,
                traversal::surface_height(p, 99.)
            )
            .unwrap();
        }
        std::fs::write(format!("{folder}/trees.csv"), trees).unwrap();
        campus::export_verges(folder);
        campus::export_beds(folder);
        shot("lawn-plan", vec3(-2., 282., 286.), vec3(-2., 0., 286.), 1.3);
        shot("lawn-ring", vec3(-23., 23., 469.), vec3(1., 0., 389.), 0.85);
        shot(
            "lawn-walk",
            vec3(19., 2.05, 279.),
            vec3(36., 0.85, 252.),
            0.82,
        );
        shot(
            "west-lawn",
            vec3(-165., 142., -122.),
            vec3(-165., 0., -122.),
            1.24,
        );
        shot(
            "ligong",
            vec3(126., 1.24, 89.),
            vec3(137., 0.43, 95.5),
            0.81,
        );
        shot(
            "kerb",
            vec3(-201., 0.69, 82.8),
            vec3(-193., 0.4, 78.65),
            0.74,
        );
        shot("ramp", vec3(183., 1.14, 92.4), vec3(177., 0.23, 94.2), 0.82);
        shot("axial", vec3(78., 2.25, 226.), vec3(73., 1.1, 243.), 0.87);
        shot(
            "zhiyuan",
            vec3(-252., 1.64, -61.),
            vec3(-259., 1.22, -72.),
            0.91,
        );
        shot(
            "yueyuan",
            vec3(258., 1.6, 257.),
            vec3(263., 0.9, 282.),
            0.88,
        );
        shot("plaza", vec3(42., 1.5, -142.), vec3(54., 0.78, -137.), 0.93);
        shot("houde", vec3(-19., 1.25, 76.9), vec3(-39., 1.1, 70.5), 0.91);
        shot("sports", vec3(-82., 90., 575.), vec3(-108., 0., 481.), 1.12);
        shot("south", vec3(6., 145., 624.), vec3(-3., 0., 477.), 0.96);
        shot("avenue", vec3(55., 47., 148.), vec3(84., 0., 86.), 0.91);
        shot("hui", vec3(-444., 1.56, 253.), vec3(-450., 1.02, 279.), 0.9);
        shot("zhi", vec3(-384., 145., 85.), vec3(-375., 0., -65.), 0.98);
        return out;
    }
    shot(
        "dachuang",
        vec3(380., 1.85, -121.),
        vec3(379.3, 0.44, -134.),
        0.79,
    );
    shot(
        "yue-east",
        vec3(373., 2.12, 173.),
        vec3(351., 3.6, 165.),
        0.86,
    );
    shot("science", vec3(163., 2.1, 6.), vec3(140., 4.32, 6.), 0.83);
    shot("math", vec3(202., 2.1, -41.), vec3(195., 3.3, -48.), 0.92);
    for i in [39, 40] {
        let e = residence::entry(i);
        let l = residence::lobby(i).unwrap();
        shot(
            &format!("gate-{}", i - 27),
            xyz(e.point(-3.6, 12.2), 2.1),
            xyz(e.point(0., 0.6), 2.25),
            0.81,
        );
        shot(
            &format!("door-{}", i - 27),
            xyz(l.point(2.05, 8.3), 1.98),
            xyz(l.point(0., 1.25), 1.77),
            0.83,
        );
    }
    shot(
        "dachuang-sign",
        vec3(382., 1.68, -103.),
        vec3(382., 1.65, -119.),
        0.8,
    );
    shot("avenue", vec3(55., 47., 148.), vec3(84., 0., 86.), 0.91);
    shot("east", vec3(79., 2.3, 390.), vec3(82., 0.38, 405.), 0.78);
    shot("ridge", vec3(86.1, 1.89, 157.), vec3(80., 0.26, 172.), 0.86);
    shot("south", vec3(6., 145., 624.), vec3(-3., 0., 477.), 0.96);
    shot("median", vec3(-58., 30., 583.), vec3(-7., 0., 565.), 0.85);
    shot(
        "west",
        vec3(-305., 68., -163.),
        vec3(-245., 0., -222.),
        0.84,
    );
    shot("hui", vec3(-381., 125., 395.), vec3(-423., 2., 255.), 0.94);
    shot("gym", vec3(-175., 150., 657.), vec3(-174., 0., 563.), 0.92);
    shot(
        "north",
        vec3(278., 172., -115.),
        vec3(298., 0., -276.),
        0.89,
    );
    shot("labs", vec3(305., 114., -15.), vec3(314., 1., -88.), 0.94);
    shot(
        "south-east",
        vec3(250., 221., 565.),
        vec3(250., 0., 410.),
        1.0,
    );
    shot("zhi", vec3(-384., 145., 85.), vec3(-375., 0., -65.), 0.98);
    out
}

// Fixed camera, real simulation steps. No contact positions are scripted.
pub fn prepare_contact(index: usize, g: &mut Game, scene: &Scene) {
    let car = index < 3;
    let start = if car { pt(-433., 87.) } else { pt(42.4, 83.2) };
    let heading = if car { -PI * 0.5 } else { 0. };
    *g = Game {
        driving: car,
        bike: !car,
        face: heading,
        yaw: heading,
        p: start,
        h: traversal::vehicle_ground(start),
        velocity: dir(heading) * if car { 16. } else { 9. },
        ..Default::default()
    };
    let dt = 1. / 60.;
    for _ in 0..[0, 23, 44, 0, 27, 56][index] {
        let before = life::traffic::Frame::capture(g);
        g.time += dt;
        g.nearby_solids(scene);
        g.vehicle_step(dt);
        g.step_traffic(scene, before, dt);
        if !car && index == 5 && g.time > 0.49 {
            g.velocity *= 0.85;
        }
    }
}
