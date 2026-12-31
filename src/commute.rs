//! Suggested dormitory rides along the model's roads. These itineraries
//! describe the game, not surveyed routes. Count physical bands, not axles.
use super::*;
use zhiyuan::PLACES;
mod challenge;
mod inset;
pub(crate) use challenge::Challenge;
pub(crate) use inset::inset;

pub(super) fn starts() -> impl Iterator<Item = usize> {
    buildings::dorm_ids().chain(zhiyuan::YUE_EAST..zhiyuan::YUE_EAST + 7)
}

fn origin(p: Vec2) -> Option<usize> {
    if p.distance(pt(-395., 101.)) < 10. {
        return Some(0);
    }
    starts()
        .filter_map(|i| {
            let dist = p.distance_squared(PLACES[i].approach());
            (dist < 12. * 12.).then_some((i, dist))
        })
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .map(|v| v.0)
}

// The access lanes bend between the dorms. Join at the height of the door
// and keep every bend between the junction and the through road.
fn join_bend(out: &mut Vec<Vec2>, lane: &[(f32, f32)], z: f32) {
    let i = lane
        .windows(2)
        .position(|v| (v[0].1 - z) * (v[1].1 - z) <= 0.)
        .unwrap();
    let (a, b) = (Vec2::from(lane[i]), Vec2::from(lane[i + 1]));
    out.push(a.lerp(b, (z - a.y) / (b.y - a.y)));
    out.extend(lane[i + 1..].iter().copied().map(Vec2::from));
}

pub(super) fn ride(w: &[Block], start: Vec2, dorm: usize, dest: usize) -> Vec<Vec2> {
    let z = PLACES[dorm].approach().y;
    let library = dest == 1;
    let mut v = Vec::new();
    let yue_east = (zhiyuan::YUE_EAST..zhiyuan::YUE_EAST + 7).contains(&dorm);
    let east = matches!(dorm, 20..=31) || yue_east;
    // Join Ligong Avenue, the west loop or the east loop.
    match dorm {
        0 => v.push(pt(-395., 87.)),
        1..=5 => {
            join_bend(
                &mut v,
                &[
                    (-528., -200.),
                    (-516., -165.),
                    (-493., -119.),
                    (-479., -103.),
                    (-424., 6.),
                ],
                if dorm == 1 { -183. } else { z },
            );
            if library {
                v.extend([pt(-395., 76.), pt(-395., 87.)]);
            } else {
                v.pop();
                if dorm >= 4 {
                    v.push(pt(-479., -103.));
                }
                v.push(pt(-397., -110.));
            }
        }
        6..=7 => {
            v.push(pt(-424., 6.));
            if library {
                v.extend([pt(-395., 76.), pt(-395., 87.)]);
            } else {
                v.extend([pt(-396., -3.), pt(-397., -110.)]);
            }
        }
        8..=11 => {
            if dorm <= 9 {
                v.push(pt(-380., -208.));
            }
            if dorm == 10 {
                v.push(pt(-388.6, -157.8));
            }
            if dorm == 11 {
                v.push(pt(-472.9, -103.52));
            }
            v.push(pt(-397., -110.));
            if library {
                v.extend([pt(-395., 76.), pt(-395., 87.)]);
            }
        }
        39 | 40 => v.push(pt(-250., z)),
        42 => v.extend([
            pt(-338., -3.),
            pt(-312., -3.),
            pt(-312., if library { 52. } else { -31. }),
            pt(-250., if library { 52. } else { -31. }),
        ]),
        14..=19 => join_bend(
            &mut v,
            &[
                (-439., 374.),
                (-450., 332.),
                (-453., 295.),
                (-446., 249.),
                (-429., 194.),
                (-412., 148.),
                (-402., 87.),
            ],
            z,
        ),
        20..=26 => v.push(pt(254., z)),
        _ if yue_east => {
            join_bend(&mut v, &residence::YUE_ROAD, z);
            if library {
                v.extend([pt(380., 94.), pt(337., 87.)]);
            } else {
                // Continue north on Dachuang, then take the south arc of
                // the small roundabout rather than cutting the island.
                v.extend(campus::DACHUANG.into_iter().rev());
                v.extend(campus::dividers::westbound());
                v.push(pt(270., -205.));
            }
        }
        27..=31 => join_bend(&mut v, &[(249., 728.), (254., 412.)], z),
        _ => unreachable!(),
    }
    // Both Zhuoyuan rides share the three image anchors, then split
    // at Ligong Avenue. Yueyuan joins the eastern road north of this link.
    let axial = matches!(dorm, 27..=31);
    if axial {
        v.extend([pt(82., 412.), pt(82., 94.), pt(84., 87.)]);
    }
    if library {
        if east && !axial {
            // Pass the westbound side of the dividers, then leave via the
            // opening at the zebra, before turning in to the library.
            let z = 87. - campus::dividers::CYCLE;
            v.extend([
                pt(254., 87.),
                pt(244., z - campus::dividers::spread(244.)),
                pt(232., z - campus::dividers::spread(232.)),
                pt(196., z),
                pt(102., z),
                pt(94., 87.),
            ]);
        } else if dorm >= 39 {
            v.push(pt(-250., 87.));
        }
        v.push(pt(stop(dest).x, 87.));
    } else {
        if axial {
            v.push(pt(84., -217.));
        } else if east {
            if !yue_east {
                let x = 254. + campus::dividers::CYCLE;
                // Follow the narrow service drive to the junction before
                // moving outward to the protected track across Ligong Avenue.
                let lane = 254. + campus::LAB_DRIVE * 0.5 - 0.86;
                v.extend([pt(lane, 104.), pt(lane, 93.), pt(x, 86.), pt(x, -179.)]);
            }
            v.push(pt(254., -195.));
            v.extend([pt(241., -200.), pt(236., -213.42), pt(84., -217.)]);
        } else if matches!(dorm, 14..=19) {
            v.extend([pt(-80., 87.), pt(-80., -217.)]);
        } else {
            if dorm == 0 {
                v.extend([pt(-395., 76.), pt(-397., -110.)]);
            }
            if dorm <= 11 {
                v.push(pt(-250., -110.));
            }
            v.extend([pt(-250., -195.), pt(-235., -201.), pt(-228., -217.)]);
        }
        let s = if east { 1. } else { -1. };
        v.extend([pt(s * 15., -217.), pt(s * 15., -245.), pt(s * 10., -254.)]);
    }
    v.push(stop(dest));
    let mut path = route(w, start, v[0], 0.38);
    path.extend_from_slice(&v[1..]);
    path.dedup_by(|a, b| a.distance_squared(*b) < 0.01);
    path
}

fn advance(path: &mut Vec<Vec2>, p: Vec2) -> bool {
    while path.len() > 2 {
        let b = path[1];
        let next = (path[2] - b).normalize_or_zero();
        if p.distance(b) < 3.
            || (p - b).dot(next) > 0. && (p - b).perp_dot(next).abs() < 5. && p.distance(b) < 9.
        {
            path.remove(0);
        } else {
            break;
        }
    }
    deviation(path, p) <= 9.
}

fn deviation(path: &[Vec2], p: Vec2) -> f32 {
    let d = path[1] - path[0];
    let t = (p - path[0]).dot(d) / d.length_squared();
    p.distance(path[0] + d * t.clamp(0., 1.))
}

impl Game {
    pub(super) fn follow_commute(&mut self, w: &[Block], goal: Vec2) -> bool {
        let dest = self.target_stop();
        if self.bike
            && !self.scooter
            && !self.trial
            && self.navigation_place().is_none()
            && matches!(dest, 1 | 3)
            && goal == stop(dest)
        {
            if self.commuting
                && self.path.last() == Some(&goal)
                && self.path.len() > 1
                && advance(&mut self.path, self.p)
            {
                return true;
            }
            if let Some(i) = origin(self.p) {
                self.path = ride(w, self.p, i, dest);
                self.car_path = false;
                self.commuting = true;
                return true;
            }
        }
        if self.commuting {
            self.path.clear();
            self.commuting = false;
        }
        false
    }
}

fn crossing(a: Vec2, b: Vec2, h: street::Hump) -> Option<f32> {
    let d = b - a;
    let n = dir(h.angle);
    let across = d.dot(n);
    if across.abs() < 0.0001 {
        return None;
    }
    let t = (h.p - a).dot(n) / across;
    (t > 0. && t <= 1. && (a + t * d - h.p).perp_dot(n).abs() <= h.span * 0.5).then_some(t)
}

// Half-open segments (a,b] count a crest on a waypoint only once.
// Measure progress along the route, independent of array or world order.
pub(super) fn crossings(start: Vec2, path: &[Vec2]) -> Vec<(usize, f32)> {
    let mut hits = Vec::new();
    let mut a = start;
    let mut travelled = 0.;
    for &b in path.iter().skip(1) {
        let d = b - a;
        let len = d.length();
        for (id, h) in street::HUMPS.iter().enumerate() {
            if let Some(t) = crossing(a, b, *h) {
                hits.push((id, travelled + t * len));
            }
        }
        a = b;
        travelled += len;
    }
    hits.sort_by(|a, b| a.1.total_cmp(&b.1));
    hits
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn all_commutes() {
        let s = world();
        let mut count = 0;
        for i in starts() {
            let d = PLACES[i];
            for dest in [1, 3] {
                let start = d.approach();
                let mut g = Game {
                    p: start,
                    bike: true,
                    ..Default::default()
                };
                g.select_stop(dest);
                g.navigate(&s.walls);
                assert!(g.commuting && g.path.last() == Some(&stop(dest)));
                let path = g.path.clone();
                let bands = crossings(start, &path);
                assert!(!bands.is_empty());
                let dachuang: Vec<_> = bands
                    .iter()
                    .map(|&(id, _)| id)
                    .filter(|&id| (67..=72).contains(&id))
                    .collect();
                if i >= zhiyuan::YUE_EAST && dest == 3 {
                    assert_eq!(dachuang, [72, 71, 70, 69, 68, 67]);
                } else {
                    assert!(dachuang.is_empty());
                }
                if matches!(d.residence, Some(27..=31)) {
                    assert_eq!(
                        bands
                            .iter()
                            .map(|b| b.0)
                            .filter(|i| (2..=4).contains(i))
                            .collect::<Vec<_>>(),
                        [4, 3, 2]
                    );
                }
                // From Zhuoyuan, only the northbound ride to the main
                // building crosses the band beyond Ligong Avenue.
                let east_library = bands.iter().find(|hit| hit.0 == 9);
                let from_zhuoyuan = matches!(d.residence, Some(27..=31));
                assert_eq!(east_library.is_some(), from_zhuoyuan && dest == 3);
                if let Some(&(_, distance)) = east_library {
                    let junction = path.iter().position(|&p| p == pt(84., 87.)).unwrap();
                    let approach: f32 = path[..=junction]
                        .windows(2)
                        .map(|v| v[0].distance(v[1]))
                        .sum();
                    assert!((distance - approach - 24.).abs() < 0.01);
                    assert!(street::ground(pt(84., 63.)) > 0.05);
                    assert_eq!(street::ground(pt(84., 68.)), 0.);
                }
                for pair in path.windows(2) {
                    let (a, b) = (pair[0], pair[1]);
                    let u = (b - a).normalize();
                    g.face = u.x.atan2(-u.y);
                    assert!(
                        clear_segment(&s.walls, a, b, 0.38),
                        "{} {dest} wall {a:?} -> {b:?}",
                        d.name
                    );
                    let steps = (a.distance(b) / 2.).ceil() as usize;
                    for j in 1..=steps {
                        let expected = a.lerp(b, j as f32 / steps as f32);
                        g.nearby_solids(&s);
                        g.velocity = expected - g.p;
                        g.vehicle_step(1.);
                        assert!(
                            g.p.distance(expected) < 0.005,
                            "{} {dest} blocked at {:?}",
                            d.name,
                            g.p
                        );
                        g.navigate(&s.walls);
                        assert!(g.commuting, "{} {dest} lost path at {:?}", d.name, g.p);
                    }
                }
                assert!(crossings(g.p, &g.path).is_empty());
                count += 1;
            }
        }
        assert_eq!(count, 78);
    }

    #[test]
    fn finite_crest_and_navigation_changes() {
        let p = street::HUMPS[2].p;
        let end = p + Vec2::Y;
        assert_eq!(crossings(p - Vec2::Y, &[p - Vec2::Y, p, end]), [(2, 1.)]);
        assert!(crossings(p, &[p, end]).is_empty());
        assert!(crossings(p + Vec2::X * 8. - Vec2::Y, &[p, end + Vec2::X * 8.]).is_empty());
        let mut g = Game {
            p: PLACES[27].approach(),
            bike: true,
            ..Default::default()
        };
        g.select_stop(1);
        g.navigate(&[]);
        assert!(g.commuting);
        g.select_stop(3);
        g.navigate(&[]);
        assert_eq!(g.path.last(), Some(&stop(3)));
        g.bike = false;
        g.navigate(&[]);
        assert!(!g.commuting);
        assert_eq!(g.path, [g.p, stop(3)]);
    }
}
