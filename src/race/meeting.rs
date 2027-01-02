//! The same three rectangles drive the visual rows and mouse hit testing.
//! Touch buttons use their stage-relative equivalents in web/touch.css.
use super::*;

fn row(l: overlay::Layout, i: usize) -> Rect {
    let w = (0.84 * l.w).min(1.26 * l.h);
    l.rect(
        (l.w - w) * 0.5,
        l.h * (0.425 + 0.14 * i as f32),
        w,
        l.h * 0.12,
    )
}
pub(super) fn hit(l: overlay::Layout, cursor: Vec2) -> Option<usize> {
    (0..3).find(|&i| row(l, i).contains(cursor))
}

pub(super) fn draw(u: &overlay::Hud, q: &Quiz, clock: f32) {
    let l = u.layout;
    let (w, h) = (l.w, l.h);
    let cx = w * 0.5;
    let width = row(l, 0).w / l.k;
    let left = cx - width * 0.5;
    let unit = (width / 750.).min(h / 600.);
    let size = |z: f32| z * unit;
    let pad = size(24.);
    let mint = overlay::MINT;
    let ink = overlay::PAPER;
    let soft = overlay::MUTED;
    let gold = overlay::SUN;
    let intro = q.stage == 0;
    let outcome = q.feedback().map(|(ok, _)| ok);
    let accent = match outcome {
        Some(false) => overlay::CORAL,
        _ => mint,
    };
    let stage = q.stage.clamp(1, 3) as usize;
    u.tile(0., 0., w, h, 0., Color::new(0.01, 0.034, 0.068, 0.67));
    let card = |dy: f32, offset: f32, color: Color| {
        u.tile(
            left - pad - offset,
            h * 0.165 + dy - offset,
            width + pad * 2. + offset * 2.,
            h * 0.785 + offset * 2.,
            size(20.),
            color,
        );
    };
    card(size(7.), 0., Color::new(0., 0., 0., 0.28));
    card(0., size(1.4), c(0x42627a));
    card(0., 0., c(0x0a192a));
    u.line(
        "辅导员  /  反诈周会",
        pt(left, h * 0.241),
        size(22.),
        mint,
        width * 0.38,
        false,
    );
    u.center(
        &format!("计时中  {}", race_clock(clock)),
        left + width * 0.857,
        h * 0.241,
        size(19.),
        gold,
        width * 0.285,
    );
    for i in 0..3 {
        let done = i < q.right as usize;
        let current = !intro && i + 1 == stage;
        u.tile(
            cx + (i as f32 - 1.5) * size(55.),
            h * 0.224,
            size(47.),
            size(7.),
            size(3.5),
            c(if done {
                mint
            } else if current {
                gold
            } else {
                0x304860
            }),
        );
    }
    let action = if controls::touch_screen() {
        "点击选项作答"
    } else {
        "按 1 / 2 / 3 作答"
    };
    let y = |i| row(l, i).center().y / l.k;
    if intro {
        u.center("遇到辅导员", cx, h * 0.39, size(37.), ink, width);
        u.center(
            "车辆已停下，比赛继续计时",
            cx,
            h * 0.49,
            size(26.),
            gold,
            width,
        );
        u.center(
            "答对三道题即可继续驾驶，答错会换题。",
            cx,
            h * 0.585,
            size(23.),
            soft,
            width,
        );
        u.tile(left, h * 0.705, width, h * 0.12, size(12.), c(mint));
        let start = if controls::touch_screen() {
            "开始答题"
        } else {
            "Enter  /  空格    开始答题"
        };
        u.center(start, cx, y(2) + size(9.), size(26.), 0x062337, width);
    } else {
        let ask = if let Some((idx, _)) = q.submitted {
            &ASKS[idx]
        } else if let Some(a) = q.question() {
            a
        } else {
            return;
        };
        let lines = prompt(ask.q);
        for (i, line) in lines.iter().enumerate() {
            let base = if lines[1].is_empty() { 0.354 } else { 0.32 };
            u.line(
                line,
                pt(left, h * (base + 0.064 * i as f32)),
                size(26.),
                ink,
                width,
                false,
            );
        }
        for (i, option) in ask.opts.iter().enumerate() {
            let selected = q.submitted.is_some_and(|(_, choice)| choice as usize == i);
            let cy = y(i);
            let border = if selected { accent } else { 0x31516b };
            let fill = if selected {
                if outcome == Some(true) {
                    0x10473f
                } else {
                    0x4c2632
                }
            } else {
                0x132d43
            };
            let inset = size(if selected { 2.6 } else { 1.2 });
            for (d, color) in [(0., border), (inset, fill)] {
                u.tile(
                    left + d,
                    cy - h * 0.06 + d,
                    width - 2. * d,
                    h * 0.12 - 2. * d,
                    size(12.),
                    c(color),
                );
            }
            let badge = left + size(40.);
            u.tile(
                badge - size(20.),
                cy - size(20.),
                size(40.),
                size(40.),
                size(10.),
                c(if selected { accent } else { 0x244962 }),
            );
            u.center(
                ["1", "2", "3"][i],
                badge,
                cy + size(8.),
                size(22.),
                if selected { 0x081c2b } else { mint },
                size(32.),
            );
            u.line(
                option,
                pt(left + size(81.), cy + size(8.)),
                size(24.),
                ink,
                width - size(103.),
                false,
            );
        }
    }
    let status = match outcome {
        Some(true) if stage == 3 => "回答正确，即将继续比赛".to_string(),
        Some(true) => format!("回答正确   /   已答对 {} 题", q.right),
        Some(false) => "回答错误，即将换题重答".to_string(),
        None if intro => "三道题  /  答题时间计入圈速".to_string(),
        None => format!("第 {stage} / 3 题     {action}     答错 {} 次", q.tries),
    };
    u.center(
        &status,
        cx,
        h * 0.906,
        size(20.),
        if outcome.is_some() { accent } else { soft },
        width,
    );
}

// Balance the two lines around a phrase boundary. No byte slicing inside
// a Chinese character. Hud::line can also fit unusually wide future text.
fn prompt(s: &str) -> [&str; 2] {
    let len = s.chars().count();
    if len <= 22 {
        return [s, ""];
    }
    let (cut, _) = s
        .char_indices()
        .enumerate()
        .skip(1)
        .min_by_key(|(i, (b, _))| {
            let (before, after) = s.split_at(*b);
            // Never orphan an opening quote or start a line with punctuation.
            let cost = if before.ends_with('“') || after.starts_with(['，', '、', '？', '”', '。'])
            {
                40
            } else if before.ends_with(['，', '？', '”', '。']) {
                0
            } else {
                8
            };
            i.abs_diff(len / 2) + cost
        })
        .unwrap()
        .1;
    [&s[..cut], &s[cut..]]
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn layouts_cover_the_question_bank_and_hit_only_the_three_rows() {
        for (w, h) in [
            (480., 270.),
            (568., 320.),
            (844., 390.),
            (1024., 768.),
            (1280., 720.),
            (2560., 1080.),
        ] {
            let l = overlay::Layout::new(w, h);
            for i in 0..3 {
                let r = row(l, i);
                assert!(r.x > 0. && r.right() <= w && r.y >= h * 0.42 && r.bottom() < h * 0.83);
                for x in [r.x + 2., w * 0.5, r.right() - 2.] {
                    assert_eq!(hit(l, pt(x, r.center().y)), Some(i));
                }
                assert_eq!(hit(l, pt(w * 0.5, r.bottom() + 2.)), None);
            }
        }
        for a in &ASKS {
            let lines = prompt(a.q);
            assert_eq!(lines.concat(), a.q);
            assert!(!lines[0].ends_with('“') && !lines[1].starts_with(['，', '”', '、']));
            assert!(lines.iter().all(|s| s.chars().count() <= 22));
            assert!(a.opts.iter().all(|s| s.chars().count() <= 26));
        }
    }
}
