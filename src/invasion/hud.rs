use super::*;

const CREAM: u32 = 0xffe4a0;
const RED: u32 = 0xff856e;
const MINT: u32 = 0x79f1c6;

// 4x4 HUD icon atlas indices (512x512, each cell 128x128):
// Row 0: 0=HP Heart, 1=MP Crystal, 2=Armor Shield, 3=Physical Sword
// Row 1: 4=Magic Sigil, 5=Assault Rifle, 6=Shotgun, 7=Rocket Launcher
// Row 2: 8=SMG, 9=Heavy Sniper, 10=Minigun, 11=Grenade Launcher
// Row 3: 12=Flamethrower
fn draw_icon(icons: &Texture2D, idx: usize, x: f32, y: f32, size: f32, tint: Color) {
    let col = (idx % 4) as f32;
    let row = (idx / 4) as f32;
    draw_texture_ex(
        icons,
        x,
        y,
        tint,
        DrawTextureParams {
            dest_size: Some(vec2(size, size)),
            source: Some(Rect::new(col * 128., row * 128., 128., 128.)),
            ..Default::default()
        },
    );
}

fn draw_emblem(emblems: Option<&Texture2D>, idx: usize, x: f32, y: f32, size: f32, tint: Color) {
    let Some(tex) = emblems else {
        return;
    };
    let cw = tex.width() * 0.25;
    let ch = tex.height();
    draw_texture_ex(
        tex,
        x,
        y,
        tint,
        DrawTextureParams {
            dest_size: Some(vec2(size, size)),
            source: Some(Rect::new(idx as f32 * cw, 0., cw, ch)),
            ..Default::default()
        },
    );
}

pub(super) fn project_screen(
    cam: &Camera3D,
    world: Vec3,
    w: f32,
    h: f32,
) -> Option<(f32, f32, f32)> {
    let fwd = (cam.target - cam.position).try_normalize()?;
    let right = fwd.cross(cam.up).try_normalize()?;
    let up = right.cross(fwd).normalize_or_zero();
    let rel = world - cam.position;
    let z = rel.dot(fwd);
    if z < 1.2 {
        return None;
    }
    let half_h = (cam.fovy * 0.5).tan().max(0.001);
    let half_w = half_h * (w / h.max(1.0));
    let nx = rel.dot(right) / (z * half_w);
    let ny = rel.dot(up) / (z * half_h);
    if nx.abs() > 1.05 || ny.abs() > 1.05 {
        return None;
    }
    Some(((nx * 0.5 + 0.5) * w, (0.5 - ny * 0.5) * h, z))
}

fn draw_aperture_mask(cx: f32, cy: f32, r_inner: f32, r_outer: f32, col: Color, steps: usize) {
    thread_local! {
        static MASK_MESH: std::cell::RefCell<Mesh> = std::cell::RefCell::new(Mesh {
            vertices: Vec::with_capacity(160),
            indices: Vec::with_capacity(480),
            texture: None,
        });
    }
    MASK_MESH.with(|cell| {
        let mut mesh = cell.borrow_mut();
        mesh.vertices.clear();
        mesh.indices.clear();
        for i in 0..=steps {
            let a = i as f32 * TAU / steps as f32;
            let (sa, ca) = a.sin_cos();
            mesh.vertices.push(Vertex::new2(
                vec3(cx + ca * r_inner, cy + sa * r_inner, 0.),
                Vec2::ZERO,
                col,
            ));
            mesh.vertices.push(Vertex::new2(
                vec3(cx + ca * r_outer, cy + sa * r_outer, 0.),
                Vec2::ZERO,
                col,
            ));
        }
        for i in 0..steps as u16 {
            let base = i * 2;
            mesh.indices
                .extend([base, base + 1, base + 3, base, base + 3, base + 2]);
        }
        draw_mesh(&mesh);
    });
}

fn draw_scanlines_batched(w: f32, h: f32, step_y: f32, col: Color) {
    thread_local! {
        static SCAN_MESH: std::cell::RefCell<Mesh> = std::cell::RefCell::new(Mesh {
            vertices: Vec::with_capacity(1024),
            indices: Vec::with_capacity(1536),
            texture: None,
        });
    }
    SCAN_MESH.with(|cell| {
        let mut mesh = cell.borrow_mut();
        mesh.vertices.clear();
        mesh.indices.clear();
        let mut sy = 0.0;
        while sy < h {
            let base = mesh.vertices.len() as u16;
            if base > 65000 {
                break;
            }
            mesh.vertices
                .push(Vertex::new2(vec3(0., sy, 0.), Vec2::ZERO, col));
            mesh.vertices
                .push(Vertex::new2(vec3(w, sy, 0.), Vec2::ZERO, col));
            mesh.vertices
                .push(Vertex::new2(vec3(w, sy + 1.0, 0.), Vec2::ZERO, col));
            mesh.vertices
                .push(Vertex::new2(vec3(0., sy + 1.0, 0.), Vec2::ZERO, col));
            mesh.indices
                .extend([base, base + 1, base + 2, base, base + 2, base + 3]);
            sy += step_y;
        }
        if !mesh.indices.is_empty() {
            draw_mesh(&mesh);
        }
    });
}

#[allow(clippy::too_many_arguments)]
fn draw_heat_bracket(
    font: &Font,
    cx: f32,
    cy: f32,
    half_w: f32,
    half_h: f32,
    corner: f32,
    lw: f32,
    col: Color,
    tag: &str,
    sub: &str,
    k: f32,
) {
    let (x0, x1) = (cx - half_w, cx + half_w);
    let (y0, y1) = (cy - half_h, cy + half_h);
    let cw = corner.min(half_w * 0.85);
    let ch = corner.min(half_h * 0.85);
    // Crisp dark backing outline for legibility over white-hot blooms.
    let shadow = Color::new(0.02, 0.04, 0.10, col.a * 0.78);
    for (ox, oy, c_draw, w_draw) in [(0., 0., shadow, lw + 1.8 * k), (0., 0., col, lw)] {
        draw_line(x0 + ox, y0 + oy, x0 + cw + ox, y0 + oy, w_draw, c_draw);
        draw_line(x0 + ox, y0 + oy, x0 + ox, y0 + ch + oy, w_draw, c_draw);
        draw_line(x1 + ox, y0 + oy, x1 - cw + ox, y0 + oy, w_draw, c_draw);
        draw_line(x1 + ox, y0 + oy, x1 + ox, y0 + ch + oy, w_draw, c_draw);
        draw_line(x0 + ox, y1 + oy, x0 + cw + ox, y1 + oy, w_draw, c_draw);
        draw_line(x0 + ox, y1 + oy, x0 + ox, y1 - ch + oy, w_draw, c_draw);
        draw_line(x1 + ox, y1 + oy, x1 - cw + ox, y1 + oy, w_draw, c_draw);
        draw_line(x1 + ox, y1 + oy, x1 + ox, y1 - ch + oy, w_draw, c_draw);
    }
    if !tag.is_empty() {
        let fs_tag = (11.5 * k).round().max(9.) as u16;
        let pill_w = (tag.chars().count() as f32 * 9.5 + 14.) * k;
        let pill_y = y0 - 19. * k;
        panel(
            cx - pill_w * 0.5,
            pill_y,
            pill_w,
            16. * k,
            Color::new(0.02, 0.05, 0.14, 0.84 * col.a),
        );
        label(font, tag, cx, pill_y + 12. * k, fs_tag, col, true);
    }
    if !sub.is_empty() {
        let fs_sub = (10. * k).round().max(8.) as u16;
        let sub_w = (sub.chars().count() as f32 * 6.8 + 10.) * k;
        let sub_y = y1 + 3. * k;
        panel(
            cx - sub_w * 0.5,
            sub_y,
            sub_w,
            13.5 * k,
            Color::new(0.02, 0.05, 0.14, 0.78 * col.a),
        );
        label(
            font,
            sub,
            cx,
            sub_y + 10.5 * k,
            fs_sub,
            Color::new(0.94, 0.97, 1.0, col.a),
            true,
        );
    }
}

impl Raid {
    fn draw_report(&self, font: &Font) {
        let touch = controls::touch_screen();
        let win = self.outcome == Result::Won;
        let (title, accent) = if win {
            ("防卫胜利", overlay::SUN)
        } else if self.fatal_dive {
            ("溺亡，生命耗尽", overlay::CORAL)
        } else if self.fatal_crash {
            ("碰撞，生命耗尽", overlay::CORAL)
        } else if self.fatal_fall {
            ("高处落地，生命耗尽", overlay::CORAL)
        } else if self.life <= 0. {
            ("生命耗尽", overlay::CORAL)
        } else {
            ("南湖校区沦陷", overlay::CORAL)
        };
        let report = overlay::report::Report::new(
            font,
            660.,
            if touch { 316. } else { 360. },
            touch,
            accent,
        );
        let (ui, x, y) = (&report.ui, report.x, report.y);
        let mode = if win {
            "奶蛙入侵  /  守住南湖"
        } else {
            "奶蛙入侵  /  防卫失败"
        };
        report.heading(
            mode,
            title,
            &format!("{}    ·    {}", self.major().name, self.group().weapon),
        );

        let (grade, score, integrity) = self.victory_grade();
        let (label, value) = if win {
            ("本局评分", format!("{grade}  {score} 分"))
        } else {
            (
                "奶蛙剩余血量",
                format!("{:.0}%", self.boss_hp_ratio() * 100.),
            )
        };
        let seconds = self.fight_duration_ms().saturating_add(500) / 1000;
        ui.tile(
            x - 306.,
            y + 129.,
            612.,
            72.,
            9.,
            overlay::tint(accent, 0.08),
        );
        for (offset, name, value, color) in [
            (
                -204.,
                "战斗时长",
                format!("{:02}:{:02}", seconds / 60, seconds % 60),
                overlay::PAPER,
            ),
            (0., label, value, accent),
            (204., "全校完整度", format!("{integrity}%"), MINT),
        ] {
            ui.center(name, x + offset, y + 153., 16., overlay::MUTED, 188.);
            ui.center(&value, x + offset, y + 187., 27., color, 188.);
        }
        for dx in [-102., 102.] {
            ui.tile(
                x + dx,
                y + 144.,
                1.5,
                42.,
                0.,
                overlay::tint(overlay::PAPER, 0.2),
            );
        }
        let (intact, total) = self.intact_buildings_count();
        let collapsed = self.collapsed_buildings_count();
        let (frogs, students) = (self.mini_frogs_defeated(), self.students_rescued());
        ui.center(
            &format!("完好 {intact}/{total}    ·    坍塌 {collapsed} 处    ·    击败小奶蛙 {frogs} 只    ·    解救同学 {students} 人"),
            x, y + 230., 17., overlay::PAPER, 610.,
        );
        ui.center(
            &format!(
                "破招 {} 次    ·    弱点暴击 {} 次    ·    拾取结晶 {} 枚    ·    最终战斗评级 {}",
                self.breaks,
                self.crits,
                self.crystals_collected,
                self.style_rank().0
            ),
            x,
            y + 257.,
            17.,
            overlay::PAPER,
            610.,
        );
        ui.tile(
            x - 294.,
            y + 274.,
            588.,
            1.,
            0.,
            overlay::tint(overlay::PAPER, 0.18),
        );
        if !touch {
            let retry = if self.restart_ready() {
                "Enter / R  再战"
            } else {
                "准备中…"
            };
            for (dx, action, color) in [
                (-194., retry, overlay::SUN),
                (0., "M / Tab  切换专业", overlay::PAPER),
                (194., "Esc  暂停菜单", overlay::PAPER),
            ] {
                ui.center(action, x + dx, y + 307., 18., color, 186.);
            }
        }
        ui.center(
            "大小奶蛙模型来源  ·  Naiwa Hub  /  naiwahub.com/zh/assets/3d-models",
            x,
            y + if touch { 299. } else { 340. },
            14.,
            overlay::MUTED,
            602.,
        );
    }

    #[allow(dead_code)]
    pub(crate) fn hud(&self, font: &Font, first_person: bool, icons: &Texture2D) {
        self.hud_with_traits(font, first_person, icons, None, None, None, None);
    }

    #[allow(dead_code)]
    pub(crate) fn hud_optics(
        &self,
        font: &Font,
        first_person: bool,
        icons: &Texture2D,
        ir_overlay: Option<&Texture2D>,
        emblems: Option<&Texture2D>,
        cam: Option<&Camera3D>,
    ) {
        self.hud_with_traits(font, first_person, icons, ir_overlay, emblems, None, cam);
    }

    pub(super) fn reticle(&self, font: &Font, first_person: bool) {
        let group = self.group();
        let ir_a = self.ir_blend().clamp(0., 1.);
        let (w, h) = (screen_width(), screen_height());
        let k = (w / 1160.).min(h / 710.).clamp(0.35, 1.45);
        let text = |msg: &str, x: f32, y: f32, size: f32, n: u32| {
            label(
                font,
                msg,
                x,
                y,
                (size * k).round().max(9.) as u16,
                c(n),
                true,
            );
        };
        // Dynamic weapon-specific crosshair, hitmarkers & 4.5x Sniper Optical Scope.
        let show_reticle = (first_person || self.ads > 0.12 || self.equipped_firearm.is_some())
            && !self.finished()
            && self.time >= INTRO
            && !self.player_in_vehicle;
        if show_reticle {
            let (cx, cy) = (w * 0.5, h * 0.5);
            let ads_k = ease(self.ads);
            let outline = Color::new(0.03, 0.06, 0.10, 0.78);
            let r_hex = if self.hit_flash > 0.03 {
                0xfff6cf
            } else if let Some(fk) = self.equipped_firearm {
                fk.color()
            } else {
                group.tint
            };
            let draw_bar = |x: f32, y: f32, bw: f32, bh: f32, col: Color| {
                panel(
                    x - 1.,
                    y - 1.,
                    bw + 2.,
                    bh + 2.,
                    Color::new(outline.r, outline.g, outline.b, outline.a * col.a),
                );
                panel(x, y, bw, bh, col);
            };

            if self.is_scoped_view(first_person) && ir_a <= 0.05 {
                let sa = ((self.ads - 0.72) / 0.28).clamp(0.0, 1.0);
                let dark = Color::new(0.012, 0.020, 0.032, 0.99 * sa);
                let cy_sc = h * 0.50;
                let r_lens = h * 0.315;
                // Seamless batched opaque circular 4.5x optical aperture mask (1 draw_mesh call).
                draw_aperture_mask(cx, cy_sc, r_lens, w.max(h) * 1.15, dark, 72);
                draw_circle_lines(
                    cx,
                    cy_sc,
                    r_lens,
                    3.5 * k,
                    Color::new(0.45, 0.90, 1.0, 0.78 * sa),
                );
                draw_circle_lines(
                    cx,
                    cy_sc,
                    r_lens - 6. * k,
                    1.5 * k,
                    Color::new(0.10, 0.16, 0.22, 0.95 * sa),
                );
                // Fine tactical reticle + mil-dot stadia ticks + center glowing dot
                let line_c = Color::new(0.05, 0.12, 0.16, 0.9 * sa);
                panel(cx - r_lens, cy_sc - 0.8 * k, r_lens * 2.0, 1.6 * k, line_c);
                panel(cx - 0.8 * k, cy_sc - r_lens, 1.6 * k, r_lens * 2.0, line_c);
                for m in 1..=5 {
                    let off = m as f32 * r_lens * 0.13;
                    let tw = if m % 2 == 0 { 9. * k } else { 5. * k };
                    panel(cx + off - 0.8 * k, cy_sc - tw * 0.5, 1.6 * k, tw, line_c);
                    panel(cx - off - 0.8 * k, cy_sc - tw * 0.5, 1.6 * k, tw, line_c);
                    panel(cx - tw * 0.5, cy_sc + off - 0.8 * k, tw, 1.6 * k, line_c);
                    panel(cx - tw * 0.5, cy_sc - off - 0.8 * k, tw, 1.6 * k, line_c);
                }
                draw_circle(cx, cy_sc, 3.0 * k, Color::new(0.45, 0.95, 1.0, sa));
                draw_circle(cx, cy_sc, 1.4 * k, Color::new(1.0, 1.0, 1.0, sa));
                let scope_text = format!(
                    "4.5×  狙击镜  ·  测距 {:.0}m",
                    self.aim_range.clamp(0., 999.)
                );
                let pill_w = 212. * k;
                let pill_y = cy_sc + r_lens * 0.72 - 17. * k;
                panel(
                    cx - pill_w * 0.5,
                    pill_y,
                    pill_w,
                    24. * k,
                    Color::new(0.02, 0.05, 0.12, 0.80 * sa),
                );
                text(&scope_text, cx, cy_sc + r_lens * 0.72, 13.5, 0x7ee8ff);
            } else {
                let speed_spread = (self.speed / 8.0).clamp(0., 1.) * 6.0;
                let rec_spread = self.recoil_norm() * 11.0;
                let base_gap = match self.equipped_firearm {
                    Some(FirearmKind::Shotgun) => 12.0,
                    Some(FirearmKind::Flamethrower) => 11.0,
                    Some(FirearmKind::Minigun) => 9.0,
                    _ => 6.0,
                };
                let gap =
                    ((base_gap + speed_spread + rec_spread) * (1.0 - 0.62 * ads_k)).max(2.5) * k;
                let tick_a = if first_person && self.equipped_firearm.is_some() {
                    (1.0 - (self.ads - 0.45) / 0.40).clamp(0.18, 1.0)
                } else {
                    1.0
                };
                let bc = c(r_hex);
                let col = Color::new(bc.r, bc.g, bc.b, tick_a);
                let thick = 2.0 * k;
                match self.equipped_firearm {
                    Some(FirearmKind::Shotgun) => {
                        let span = 8. * k;
                        let len = 5. * k;
                        // 4 corner spread brackets
                        for sx in [-1.0f32, 1.0f32] {
                            for sy in [-1.0f32, 1.0f32] {
                                let bx = cx + sx * (gap + len * 0.5);
                                let by = cy + sy * (gap + len * 0.5);
                                draw_bar(bx - if sx > 0. { len } else { 0. }, by, len, thick, col);
                                draw_bar(
                                    bx,
                                    by - if sy > 0. { span * 0.5 } else { 0. },
                                    thick,
                                    span * 0.5,
                                    col,
                                );
                            }
                        }
                    }
                    Some(FirearmKind::RocketLauncher | FirearmKind::GrenadeLauncher) => {
                        let len = 8. * k;
                        draw_bar(cx - gap - len, cy - thick * 0.5, len, thick, col);
                        draw_bar(cx + gap, cy - thick * 0.5, len, thick, col);
                        draw_bar(cx - thick * 0.5, cy - gap - len, thick, len, col);
                        // 3 vertical ballistic drop stadia ticks below center
                        for st in 1..=3 {
                            let sy = cy + gap + st as f32 * 9. * k;
                            let sw = (12. - st as f32 * 2.) * k;
                            draw_bar(cx - sw * 0.5, sy, sw, 1.8 * k, col);
                        }
                    }
                    _ => {
                        let len = 8. * k;
                        draw_bar(cx - gap - len, cy - thick * 0.5, len, thick, col);
                        draw_bar(cx + gap, cy - thick * 0.5, len, thick, col);
                        draw_bar(cx - thick * 0.5, cy - gap - len, thick, len, col);
                        draw_bar(cx - thick * 0.5, cy + gap, thick, len, col);
                    }
                }
                draw_bar(
                    cx - 1.5 * k,
                    cy - 1.5 * k,
                    3.0 * k,
                    3.0 * k,
                    Color::new(1., 1., 1., 0.95),
                );
            }

            // Crisp diagonal X hitmarker flash (white normal hit / gold-red double-tick crit)
            if self.hitmarker_timer > 0. {
                let ha = (self.hitmarker_timer / 0.16).clamp(0., 1.);
                let hm_col = if self.hitmarker_crit {
                    Color::new(1.0, 0.78, 0.24, ha)
                } else {
                    Color::new(1.0, 1.0, 1.0, ha)
                };
                let inner = 5. * k;
                let outer = if self.hitmarker_crit {
                    14. * k
                } else {
                    11. * k
                };
                let lw = if self.hitmarker_crit {
                    3.0 * k
                } else {
                    2.2 * k
                };
                for sx in [-1.0f32, 1.0f32] {
                    for sy in [-1.0f32, 1.0f32] {
                        draw_line(
                            cx + sx * inner,
                            cy + sy * inner,
                            cx + sx * outer,
                            cy + sy * outer,
                            lw,
                            hm_col,
                        );
                    }
                }
                if self.hitmarker_crit {
                    let red_c = Color::new(1.0, 0.28, 0.18, ha);
                    for sx in [-1.0f32, 1.0f32] {
                        for sy in [-1.0f32, 1.0f32] {
                            draw_line(
                                cx + sx * (outer + 2. * k),
                                cy + sy * (outer + 2. * k),
                                cx + sx * (outer + 6. * k),
                                cy + sy * (outer + 6. * k),
                                2.2 * k,
                                red_c,
                            );
                        }
                    }
                }
            }
        }
    }
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn hud_with_traits(
        &self,
        font: &Font,
        first_person: bool,
        icons: &Texture2D,
        ir_overlay: Option<&Texture2D>,
        emblems: Option<&Texture2D>,
        terrain_icons: Option<&Texture2D>,
        cam: Option<&Camera3D>,
    ) {
        if self.extracting() {
            self.sortie_hud(font, first_person, cam);
            return;
        }
        if self.finished() {
            self.draw_report(font);
            return;
        }
        let (w, h) = (screen_width(), screen_height());
        let k = (w / 1160.).min(h / 710.).clamp(0.35, 1.45);
        let mid = w * 0.5;
        let ui = overlay::Hud::new(font);
        let l = ui.layout;
        let card = |x: f32, y: f32, width: f32, height: f32| {
            ui.surface(
                (x - width * k * 0.5) / l.k,
                y / l.k,
                width * k / l.k,
                height * k / l.k,
            );
        };
        let bar = |x: f32, y: f32, width: f32, value: f32, n: u32| {
            ui.meter(x / l.k, y / l.k, width / l.k, 7. * k / l.k, value, n);
        };
        let major = self.major();
        let group = self.group();
        let ir_a = self.ir_blend().clamp(0.0, 1.0);

        // Tactical FLIR Infrared Thermal Scope full-screen lens, scanlines, heat-lock brackets & scale bar.
        if ir_a > 0.05 && !self.player_in_vehicle {
            let cx = w * 0.5;
            let cy = h * 0.525;
            // Batched horizontal cool-indigo scanlines (1 draw_mesh call).
            let scan_c = Color::new(0.03, 0.06, 0.18, 0.14 * ir_a);
            draw_scanlines_batched(w, h, (4.0 * k).max(3.0), scan_c);
            // Size the circular optical aperture cleanly between top HP/telemetry strip and bottom skill row.
            let side = (h * 0.64).min(w * 0.64);
            let ox = cx - side * 0.5;
            let oy = cy - side * 0.5;
            let r_outer_mask = side * 0.478;
            let r_lens_clip = side * 0.435;
            let matte = Color::new(0.010, 0.016, 0.048, 0.97 * ir_a);
            draw_aperture_mask(cx, cy, r_outer_mask, w.max(h) * 1.18, matte, 72);
            if let Some(tex) = ir_overlay {
                draw_texture_ex(
                    tex,
                    ox,
                    oy,
                    Color::new(1., 1., 1., ir_a),
                    DrawTextureParams {
                        dest_size: Some(vec2(side, side)),
                        ..Default::default()
                    },
                );
            } else {
                draw_circle_lines(
                    cx,
                    cy,
                    r_lens_clip,
                    3.0 * k,
                    Color::new(0.32, 0.86, 1.0, 0.8 * ir_a),
                );
                let lc = Color::new(0.36, 0.94, 1.0, 0.72 * ir_a);
                panel(
                    cx - r_lens_clip * 0.65,
                    cy - 0.8 * k,
                    r_lens_clip * 1.3,
                    1.6 * k,
                    lc,
                );
                panel(
                    cx - 0.8 * k,
                    cy - r_lens_clip * 0.65,
                    1.6 * k,
                    r_lens_clip * 1.3,
                    lc,
                );
            }

            // Draw Heat-Lock Brackets AFTER the aperture matte so matte never dims/hides brackets!
            let in_lens = |x: f32, y: f32| vec2(x - cx, y - cy).length() <= r_lens_clip;
            // Prevent adjacent bracket text pills from stacking on top of each other (brackets always draw).
            let mut label_slots: Vec<(f32, f32)> = Vec::with_capacity(16);
            let mut can_place_label = |x: f32, y: f32, dx: f32, dy: f32| -> bool {
                if label_slots
                    .iter()
                    .any(|&(lx, ly)| (lx - x).abs() < dx && (ly - y).abs() < dy)
                {
                    false
                } else {
                    label_slots.push((x, y));
                    true
                }
            };
            if let Some(c3d) = cam {
                let rig = self.frog_rig();
                let boss_center = rig.upper_point(vec3(0., 16.5, 0.5));
                if let Some((bx, by, dist)) = project_screen(c3d, boss_center, w, h)
                    && in_lens(bx, by)
                {
                    let b_half = (980.0 / dist.max(14.0)).clamp(26., 118.) * k;
                    let temp = if self.enraged() { 96 } else { 88 };
                    let show_txt = can_place_label(bx, by - b_half * 0.98, 56. * k, 20. * k);
                    let tag_s = if show_txt {
                        format!("奶蛙 {temp}°C")
                    } else {
                        String::new()
                    };
                    let sub_s = if show_txt {
                        format!("{dist:.0}m · HP {:.0}%", self.boss_hp_ratio() * 100.)
                    } else {
                        String::new()
                    };
                    draw_heat_bracket(
                        font,
                        bx,
                        by,
                        b_half * 0.82,
                        b_half * 0.98,
                        15. * k,
                        2.3 * k,
                        Color::new(1.0, 0.34, 0.72, 0.96 * ir_a),
                        &tag_s,
                        &sub_s,
                        k,
                    );
                }
                if let Some(ws_pos) = self.weak_spot_world()
                    && let Some((wx, wy, dist)) = project_screen(c3d, ws_pos, w, h)
                    && in_lens(wx, wy)
                {
                    let wh = (280.0 / dist.max(12.0)).clamp(15., 36.) * k;
                    let show_txt = can_place_label(wx, wy - wh, 54. * k, 18. * k);
                    draw_heat_bracket(
                        font,
                        wx,
                        wy,
                        wh,
                        wh,
                        9. * k,
                        2.5 * k,
                        Color::new(1.0, 0.98, 0.65, 0.98 * ir_a),
                        if show_txt { "弱点 98°C" } else { "" },
                        "",
                        k,
                    );
                }
                // Assimilated Classmates first (highest rescue priority for label clarity).
                for st in self.assimilated_students() {
                    let p = xyz(st.pos, ground(st.pos) + 1.25);
                    if let Some((sx, sy_p, dist)) = project_screen(c3d, p, w, h)
                        && in_lens(sx, sy_p)
                    {
                        let sh = (220.0 / dist.max(10.0)).clamp(14., 34.) * k;
                        let show_txt = can_place_label(sx, sy_p - sh * 1.15, 62. * k, 22. * k);
                        let sub_s = if show_txt {
                            format!("{dist:.0}m")
                        } else {
                            String::new()
                        };
                        draw_heat_bracket(
                            font,
                            sx,
                            sy_p,
                            sh * 0.72,
                            sh * 1.15,
                            8. * k,
                            2.2 * k,
                            Color::new(0.22, 1.0, 0.92, 0.98 * ir_a),
                            if show_txt { "同化同学" } else { "" },
                            &sub_s,
                            k,
                        );
                    }
                }
                // Mini Milk-Frogs (nearest 6 inside the optical lens, non-overlapping labels).
                let mut mf_list: Vec<_> = self
                    .mini_frogs()
                    .iter()
                    .filter_map(|mf| {
                        let p = mf.center();
                        project_screen(c3d, p, w, h)
                            .filter(|&(x, y, _)| in_lens(x, y))
                            .map(|proj| (mf, proj))
                    })
                    .collect();
                mf_list.sort_by(|a, b| a.1.2.total_cmp(&b.1.2));
                for (mf, (mx, my, dist)) in mf_list.into_iter().take(6) {
                    let mh = (210.0 / dist.max(12.0)).clamp(13., 30.) * k;
                    let temp = if mf.elite { 84 } else { 72 };
                    let show_txt = can_place_label(mx, my - mh * 0.92, 58. * k, 22. * k);
                    let sub_s = if show_txt {
                        format!("{temp}°C · {dist:.0}m")
                    } else {
                        String::new()
                    };
                    draw_heat_bracket(
                        font,
                        mx,
                        my,
                        mh,
                        mh * 0.92,
                        7. * k,
                        2.0 * k,
                        Color::new(1.0, if mf.elite { 0.56 } else { 0.80 }, 0.18, 0.96 * ir_a),
                        if show_txt {
                            if mf.elite { "精英蛙" } else { "小蛙" }
                        } else {
                            ""
                        },
                        &sub_s,
                        k,
                    );
                }
            }

            // Right-side thermal color-scale bar (22°C -> 98°C).
            let scale_x = w - 46. * k;
            let scale_h = (220. * k).min(h * 0.36);
            let scale_y = cy - scale_h * 0.5;
            panel(
                scale_x - 8. * k,
                scale_y - 24. * k,
                40. * k,
                scale_h + 48. * k,
                Color::new(0.02, 0.04, 0.12, 0.84 * ir_a),
            );
            let bands = 18usize;
            let bh = scale_h / bands as f32;
            for bi in 0..bands {
                let u = 1.0 - (bi as f32 + 0.5) / bands as f32; // top = hot 98°C
                let col = if u > 0.82 {
                    Color::new(1.0, 0.99, 0.86, ir_a)
                } else if u > 0.55 {
                    let t = (u - 0.55) / 0.27;
                    Color::new(1.0, 0.28 + 0.52 * t, 0.12 + 0.04 * t, ir_a)
                } else if u > 0.25 {
                    let t = (u - 0.25) / 0.30;
                    Color::new(0.50 + 0.46 * t, 0.08 + 0.16 * t, 0.56 - 0.42 * t, ir_a)
                } else {
                    let t = u / 0.25;
                    Color::new(0.06 + 0.44 * t, 0.04 + 0.04 * t, 0.22 + 0.34 * t, ir_a)
                };
                panel(scale_x, scale_y + bi as f32 * bh, 12. * k, bh + 0.8, col);
            }
            label(
                font,
                "98°C",
                scale_x + 2. * k,
                scale_y - 8. * k,
                (10.5 * k).round().max(9.) as u16,
                Color::new(1.0, 0.98, 0.72, ir_a),
                true,
            );
            label(
                font,
                "60°C",
                scale_x - 24. * k,
                cy + 4. * k,
                (9.5 * k).round().max(8.) as u16,
                Color::new(1.0, 0.65, 0.32, ir_a),
                true,
            );
            label(
                font,
                "22°C",
                scale_x + 2. * k,
                scale_y + scale_h + 15. * k,
                (10.5 * k).round().max(9.) as u16,
                Color::new(0.50, 0.78, 1.0, ir_a),
                true,
            );

            // Sleek top telemetry strip cleanly seated between Boss HP card and top scope bezel.
            let tel_y = 114. * k;
            card(mid, tel_y, 526., 25.);
            draw_emblem(
                emblems,
                3,
                mid - 255. * k,
                tel_y + 1.5 * k,
                22. * k,
                Color::new(1., 1., 1., ir_a),
            );
            label(
                font,
                &format!(
                    "FLIR-IR {:.1}× 热成像 | 测距 {:.0}m | 滚轮缩放 | [T/中键] 切换 | [右键] 退镜",
                    self.ir_zoom,
                    self.aim_range.clamp(0., 999.)
                ),
                mid + 10. * k,
                tel_y + 17. * k,
                (11.4 * k).round().max(9.) as u16,
                Color::new(0.45, 0.96, 1.0, ir_a),
                true,
            );
        }

        // Subtle magenta-amber screen-edge acoustic pulse during Sonic Wave impacts.
        let sonic_fx = self.sonic_screen_fx();
        if sonic_fx > 0.02 {
            let a = (sonic_fx * 0.65).clamp(0., 0.65);
            let mag = Color::new(0.98, 0.24, 0.72, a);
            let amb = Color::new(1.0, 0.68, 0.18, a * 0.7);
            panel(0., 0., 18. * k, h, mag);
            panel(w - 18. * k, 0., 18. * k, h, mag);
            panel(0., 0., w, 10. * k, amb);
            panel(0., h - 10. * k, w, 10. * k, amb);
        }

        self.reticle(font, first_person);
        let top = 16. * k;
        let phase_text = if self.stagger_timer > 0. {
            "破招虚弱"
        } else if self.armor_broken_timer > 0. {
            "已破甲易伤"
        } else if self.enraged() {
            "狂暴"
        } else {
            "入侵"
        };
        let hp_col = if self.stagger_timer > 0. {
            0x7eeaff
        } else if self.enraged() {
            RED
        } else {
            0xffbc4e
        };
        let bw = (l.w - 526.).min(465.);
        let bx = (l.w - bw) * 0.5;
        ui.surface(bx, 22., bw, 83.);
        let title_width = (bw * 0.41).min(104.);
        ui.line(
            "巨型奶蛙",
            pt(bx + 14., 50.),
            18.,
            overlay::PAPER,
            title_width,
            false,
        );
        ui.center(
            &format!(
                "{}   {:.0}%",
                phase_text,
                (self.boss_hp_ratio() * 100.).ceil()
            ),
            bx + bw - 14. - (bw - title_width - 32.).min(136.) * 0.5,
            50.,
            16.,
            hp_col,
            (bw - title_width - 32.).min(136.),
        );
        ui.meter(bx + 16., 59., bw - 32., 10., self.boss_hp_ratio(), hp_col);
        let broken = self.armor_broken_timer > 0.;
        let armor = if broken {
            format!("易伤 {:.1}s", self.armor_broken_timer)
        } else {
            format!("护甲 {:.0}", self.boss_armor.ceil())
        };
        ui.text(&armor, bx + 16., 91., 14., overlay::MUTED);
        ui.meter(
            bx + 100.,
            82.,
            bw - 116.,
            5.,
            if broken {
                self.armor_broken_timer / 10.
            } else {
                self.boss_armor / BOSS_MAX_ARMOR
            },
            if broken { MINT } else { overlay::SKY },
        );

        // Live floating combat damage numbers with Physical Sword / Magic Sigil icons.
        for dp in &self.dmg_popups {
            let u = (dp.age / dp.life).clamp(0., 1.);
            let alpha = (1. - u * u).clamp(0., 1.);
            let rise = u * 54. * k;
            let (px, py) = if dp.on_player {
                (260. * k + dp.x_jitter * 0.45 * k, h - 225. * k - rise)
            } else {
                (mid + dp.x_jitter * k, top + 195. * k - rise * 0.45)
            };
            let msg = if dp.on_player {
                if dp.tag.is_empty() {
                    format!("{} -{:.0}", dp.kind.label(), dp.amount)
                } else {
                    format!("{} {} -{:.0}", dp.tag, dp.kind.label(), dp.amount)
                }
            } else if dp.crit {
                format!("暴击 {} -{:.0}!", dp.kind.label(), dp.amount)
            } else {
                format!("{} -{:.0}", dp.kind.label(), dp.amount)
            };
            let base_c = if dp.on_player {
                c(if dp.kind == DamageType::Physical {
                    0xff624a
                } else {
                    0xd17bff
                })
            } else if dp.crit {
                c(0xffe45e)
            } else {
                c(dp.kind.color())
            };
            let col = Color::new(base_c.r, base_c.g, base_c.b, alpha);
            let sz = if dp.crit || dp.on_player { 19. } else { 15. };
            let ico = if dp.kind == DamageType::Physical {
                3
            } else {
                4
            };
            let ico_sz = (sz + 3.) * k;
            draw_icon(
                icons,
                ico,
                px - 58. * k - ico_sz * 0.5,
                py - ico_sz * 0.82,
                ico_sz,
                Color::new(1., 1., 1., alpha),
            );
            label(
                font,
                &msg,
                px,
                py,
                (sz * k).round().max(10.) as u16,
                col,
                true,
            );
        }

        ui.identity(
            "奶蛙入侵",
            major.name,
            &[
                (
                    "生命",
                    self.life / 100.,
                    if self.life <= 30. { RED } else { MINT },
                ),
                ("蓝量", self.mana / MAX_MANA, overlay::SKY),
                ("护甲", self.armor / MAX_ARMOR, overlay::SUN),
            ],
        );
        let rx = l.w - 248.;
        let (intact, total) = self.intact_buildings_count();
        ui.surface(rx, 22., 226., 121.);
        ui.text(
            &format!("校园防卫   {intact}/{total}"),
            rx + 14.,
            49.,
            17.,
            overlay::PAPER,
        );
        let integrity = self.campus_integrity();
        ui.center(
            &format!("{:.0}%", integrity * 100.),
            rx + 186.,
            49.,
            17.,
            if integrity > 0.3 { MINT } else { RED },
            59.,
        );
        for (i, b) in self.campus_buildings().iter().enumerate() {
            let color = if b.broken {
                0x435868
            } else if b.under_attack > 0.05 || self.charging() && self.section_id == i {
                RED
            } else if b.hp < b.max_hp * 0.99 {
                overlay::SUN
            } else {
                MINT
            };
            ui.tile(rx + 15. + i as f32 * 14., 60., 11., 7., 2., c(color));
        }
        for (i, name, num) in [
            (1, "小奶蛙", self.mini_frogs().len()),
            (2, "待解救", self.assimilated_students().len()),
        ] {
            let tx = rx + 12. + (i - 1) as f32 * 101.;
            draw_emblem(emblems, i, tx * l.k, 76. * l.k, 23. * l.k, WHITE);
            ui.text(&format!("{name} {num}"), tx + 25., 94., 14., overlay::PAPER);
        }
        let (rank, color, mult) = self.style_rank();
        ui.text(
            &format!("{rank}  +{:.0}%", (mult - 1.) * 100.),
            rx + 14.,
            126.,
            15.,
            color,
        );
        let healing = self.heal_flash > 0.;
        let health = if healing {
            format!("生命 +{}", self.healed)
        } else {
            format!("治疗 {:.0}s", self.heal.ceil())
        };
        ui.center(
            &health,
            rx + 163.,
            126.,
            15.,
            if healing { MINT } else { overlay::MUTED },
            98.,
        );
        let status = if self.guard {
            "晶盾护楼"
        } else if self.active[4] > 0. {
            "锁定增伤 +75%"
        } else if self.career.overdrive > 0. {
            "过载增伤 +50%"
        } else if self.career.counter > 0. {
            "反击就绪"
        } else if self.stagger_timer > 0. {
            "奶蛙易伤 +60%"
        } else {
            ""
        };
        let alert = self
            .campus_buildings()
            .iter()
            .find(|b| b.under_attack > 0.05 && !b.broken)
            .map(|b| format!("受袭  {}  {:.0}%", b.name, 100. * b.hp / b.max_hp.max(1.)));
        let tag = alert.as_deref().unwrap_or(status);
        if !tag.is_empty() {
            ui.surface(rx, 151., 226., 34.);
            ui.center(
                tag,
                rx + 113.,
                174.,
                15.,
                if alert.is_some() { RED } else { MINT },
                206.,
            );
        }
        let traits = self.scene_traits_mask();
        let mut y = 170.;
        for (bit, i, name) in [
            (TRAIT_COVER, 0, "掩体   音波伤害 -80%"),
            (TRAIT_LAKE, 2, "水域   法术减伤与回蓝"),
            (TRAIT_ACADEMIC, 3, "学术区   冷却加快"),
            (TRAIT_STADIUM, 3, "体育场   移速提升"),
            (TRAIT_HIGHGROUND, 3, "制高点   枪伤 +20%"),
        ] {
            if traits & bit != 0 && y + 32. < l.h - 117. {
                ui.surface(22., y, 226., 32.);
                draw_emblem(
                    terrain_icons,
                    i,
                    32. * l.k,
                    (y + 5.) * l.k,
                    22. * l.k,
                    WHITE,
                );
                ui.text(name, 62., y + 22., 14., MINT);
                y += 38.;
            }
        }
        if self.time < INTRO {
            ui.toast(
                &format!("守住校园  ·  {}  /  E {}", major.name, major.skill),
                l.h - 173.,
                overlay::SUN,
            );
        }
        if self.briefing_open && !self.ir_active() && l.h > 520. && !controls::touch_screen() {
            ui.surface(rx, 195., 226., 122.);
            ui.text("防卫提示", rx + 14., 222., 17., overlay::SUN);
            ui.text("K 收起", rx + 155., 222., 14., overlay::MUTED);
            ui.text(
                "右键开镜  [,] [.] 探头  F5 激光",
                rx + 14.,
                249.,
                15.,
                overlay::PAPER,
            );
            ui.text(
                "红圈外躲避，音波找掩体",
                rx + 14.,
                274.,
                15.,
                overlay::PAPER,
            );
            ui.text("F6  暂停查看详细玩法", rx + 14., 300., 15., MINT);
        }
        if self.time < INTRO {
            return;
        }
        // Center warning & live Stagger/Break / Sonic Laugh Bar during Boss mechanics.
        // Keep the warning between the two sidebars even at high DPI.
        let wide = self.sonic_laugh_active() || self.singing();
        let max_width = if wide {
            504.
        } else if self.charging() {
            410.
        } else {
            360.
        };
        let k = k.min((l.w - 510.) * l.k / max_width);
        let warn_y = if ir_a > 0.05 { 148. * l.k } else { 112. * l.k };
        let card = |x: f32, y: f32, width: f32, height: f32| {
            ui.surface(
                (x - width * k * 0.5) / l.k,
                y / l.k,
                width * k / l.k,
                height * k / l.k,
            );
        };
        let text = |msg: &str, x: f32, y: f32, size: f32, n: u32| {
            let width = if wide {
                442.
            } else if self.charging() {
                386.
            } else {
                300.
            };
            ui.center(msg, x / l.k, y / l.k, size * k / l.k, n, width * k / l.k);
        };
        if let Some(t) = self.song.elapsed.filter(|_| self.singing()) {
            card(mid, warn_y, 504., 56.);
            text(
                "奶蛙放屁 · 远离黄绿色气团，躲到建筑物后",
                mid,
                warn_y + 25. * k,
                15.,
                0xe0ec73,
            );
            bar(
                mid - 216. * k,
                warn_y + 39. * k,
                432. * k,
                t / song::DURATION,
                0xc6d752,
            );
        } else if wide {
            let u = self.sonic_laugh_progress().clamp(0., 1.);
            let covered = self.in_building_cover();
            card(mid, warn_y, 504., 56.);
            panel(
                mid - 252. * k,
                warn_y,
                504. * k,
                4. * k,
                c(if covered { MINT } else { 0xff46a8 }),
            );
            draw_emblem(
                terrain_icons,
                1,
                mid - 242. * k,
                warn_y + 7. * k,
                28. * k,
                WHITE,
            );
            text(
                if covered {
                    "捧腹魔笑 · 毁灭音波（掩体生效 -80%！）"
                } else {
                    "捧腹魔笑 · 毁灭音波！快躲到完好建筑物后（减伤 80%）"
                },
                mid + 12. * k,
                warn_y + 26. * k,
                14.5,
                if covered { MINT } else { 0xff7ce0 },
            );
            bar(
                mid - 204. * k,
                warn_y + 39. * k,
                434. * k,
                u,
                if covered { MINT } else { 0xff52b8 },
            );
        } else if self.charging() {
            let pct = (self.stagger / BREAK * 100.).clamp(0., 100.);
            card(mid, warn_y, 410., 56.);
            text(
                &format!(
                    "蓄力轰击：{}  ·  破招 {:.0}%",
                    self.target_building_name(),
                    pct
                ),
                mid,
                warn_y + 26. * k,
                17.,
                if self.guard { MINT } else { RED },
            );
            bar(
                mid - 190. * k,
                warn_y + 37. * k,
                380. * k,
                self.stagger / BREAK,
                0xffdf5a,
            );
        } else if self.beam_stage() && (0.65..BEAM_END).contains(&self.cycle) {
            card(mid, warn_y, 360., 43.);
            text(
                if self.beam_firing() {
                    "扫射奶油光束（法术穿甲） 横向闪避"
                } else {
                    "奶油光束蓄能（法术伤害） 准备躲避"
                },
                mid,
                warn_y + 27. * k,
                17.,
                RED,
            );
        } else if self.stomp() && (0.65..1.55).contains(&self.cycle) {
            card(mid, warn_y, 350., 43.);
            text(
                "震地重踩（物理巨伤） 远离脚下并跳避",
                mid,
                warn_y + 27. * k,
                17.,
                RED,
            );
        } else if self.stage == 0 && (0.65..0.65 + HIT).contains(&self.cycle) {
            card(mid, warn_y, 320., 43.);
            text(
                "奶油弹落点（法术伤害） 离开红圈",
                mid,
                warn_y + 27. * k,
                17.,
                RED,
            );
            bar(
                mid - 140. * k,
                warn_y + 37. * k,
                280. * k,
                1. - (self.cycle - 0.65) / HIT,
                RED,
            );
        } else if self.blast && !self.wave_hit && self.impact > 0. {
            card(mid, warn_y, 306., 43.);
            text("物理冲击波   空格闪避", mid, warn_y + 27. * k, 17., RED);
        } else if self.weak_spot.is_some() && ir_a <= 0.05 {
            card(mid, warn_y, 310., 38.);
            text(
                "弱点光核已出现！瞄准暴击",
                mid,
                warn_y + 25. * k,
                16.,
                CREAM,
            );
        }

        if self.message > 0. {
            let width = (l.w - 438.).min(528.);
            ui.surface((l.w - width) * 0.5, l.h - 140., width, 34.);
            ui.center(self.banner, l.w * 0.5, l.h - 117., 15., MINT, width - 16.);
        }
        if controls::touch_screen() {
            return;
        }
        use overlay::{Mark, Slot};
        let keys = ["E", "4", "5", "6", "7", "8", "9"];
        let art = [
            Mark::Star,
            Mark::Shield,
            Mark::Bolt,
            Mark::Wave,
            Mark::Plus,
            Mark::Target,
            Mark::Twin,
        ];
        let cooldown = |i: usize| {
            if i == 0 {
                self.career.cooldown
            } else {
                self.casts[i - 1]
            }
        };
        let slots: [Slot; 7] = std::array::from_fn(|i| {
            let (name, duration, cost) = if i == 0 {
                (major.skill, major.cd as f32, 22.)
            } else {
                (
                    SKILLS[i - 1],
                    SUPPORT_CD[i - 1],
                    if i == 4 { 0. } else { 15. },
                )
            };
            let cd = cooldown(i);
            let ready = cd <= 0. && self.mana >= cost;
            Slot {
                key: keys[i],
                art: art[i],
                name,
                ready,
                active: i == 0 && ready,
                fill: if cd > 0. { 1. - cd / duration } else { 0. },
            }
        });
        ui.dock_with(&slots, |i, x, y, color| {
            if slots[i].ready {
                ui.icon(art[i], x, y, 26., color);
            } else if cooldown(i) > 0. {
                ui.center(
                    &format!("{:.0}s", cooldown(i).ceil()),
                    x + 13.,
                    y + 21.,
                    18.,
                    overlay::SUN,
                    40.,
                );
            } else {
                ui.center("缺蓝", x + 13., y + 21., 15., overlay::SKY, 40.);
            }
        });
        let bottom = l.h - 98.;
        ui.surface(22., bottom, 185., 76.);
        if let Some(fk) = self.equipped_firearm_info() {
            let (cur, max) = self.firearm_ammo(fk);
            let label = self
                .gun_id(fk)
                .map_or_else(|| fk.label(), |id| crate::armory::GUNS[id].name);
            let rounds = if self.magazine.reloading() {
                "换弹中".into()
            } else if self.field_weapons() {
                let (loaded, reserve) = self.round_counts(fk);
                format!("{loaded} / {reserve}")
            } else {
                format!("{cur} / {max}")
            };
            draw_icon(
                icons,
                overlay::weapon_icon(fk),
                31. * l.k,
                (bottom + 13.) * l.k,
                47. * l.k,
                WHITE,
            );
            ui.center(label, 138., bottom + 30., 16., overlay::PAPER, 118.);
            ui.text(
                &rounds,
                85.,
                bottom + 57.,
                19.,
                if cur * 10 <= max { RED } else { MINT },
            );
        } else {
            let name = self
                .blade_pose()
                .map_or(group.weapon, |b| crate::armory::KNIVES[usize::from(b.kind)]);
            ui.center(name, 115., bottom + 31., 17., overlay::PAPER, 165.);
            let hint = if self.major_selected() {
                "专业普攻 · 无限"
            } else {
                "Tab  切换武器"
            };
            ui.center(hint, 115., bottom + 57., 14., MINT, 165.);
        }
        let (left, count) = self.remaining_crates();
        let hint = match self.player_vehicle {
            Some(VehicleKind::Car) => "C  下车".into(),
            Some(VehicleKind::Bike) => "F  下车".into(),
            Some(VehicleKind::Scooter) => "X  下车".into(),
            None if self.dodging() => "侧闪中".into(),
            None => self.supply_hint().unwrap_or_else(|| {
                if self.field_weapons() {
                    "1/2 切枪  3 切刀  R 换弹".into()
                } else {
                    format!("Tab 切枪  F6 讲解  {left}/{count}箱")
                }
            }),
        };
        ui.surface(22., bottom - 42., 185., 34.);
        ui.center(&hint, 114., bottom - 19., 14., overlay::MUTED, 173.);
        let qx = l.w - 207.;
        ui.surface(qx, bottom, 185., 76.);
        ui.key("Q", qx + 15., bottom + 13., 24., self.charge >= 100.);
        ui.text("全校合击", qx + 49., bottom + 30., 16., overlay::PAPER);
        ui.center(
            &format!("{}%", self.charge as i32),
            qx + 146.,
            bottom + 30.,
            15.,
            overlay::SUN,
            51.,
        );
        ui.meter(
            qx + 16.,
            bottom + 49.,
            153.,
            8.,
            self.charge / 100.,
            overlay::SUN,
        );
        ui.surface(qx, bottom - 42., 185., 34.);
        ui.center(
            &format!(
                "F3 {}   U 辅瞄{}",
                self.difficulty.label(),
                if self.aim_assist { "开" } else { "关" }
            ),
            qx + 92.,
            bottom - 19.,
            14.,
            overlay::MUTED,
            175.,
        );
    }
}
