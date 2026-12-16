use accelerated::{
    arena::{Arena, HEIGHT, Kind, R},
    format::{Course, Teams},
    network::{Client, Server},
    sim::{Input, Match, Mode, Runner, team},
};
use bevy::prelude::*;

fn pan(n: usize) -> Teams {
    Teams::new(n).unwrap().on(Course::Siltglass).unwrap()
}

#[test]
fn recycles_only_the_compatible_courses() {
    for n in [1, 5, 8, 16, 32, 64] {
        assert!(Teams::new(n).unwrap().on(Course::Siltglass).is_none());
    }
    assert!(pan(3).alternate(Mode::Break).is_none());
    assert_eq!(pan(3).standard().next_court(Mode::Slipstream), pan(3));
    let t = Teams::new(4).unwrap();
    let r = t.next_court(Mode::Slipstream);
    assert!(r.ravel());
    assert_eq!(r.next_court(Mode::Slipstream), pan(4));
    assert_eq!(pan(4).next_court(Mode::Slipstream), t);
    let lab = Match::with_teams(Mode::Practice, pan(3));
    assert_eq!(lab.count(), 1);
    assert_eq!(lab.teams, pan(3));
}

#[test]
fn dry_resets_hide_both_teams_and_leave_the_spawn_clear() {
    for n in 2..=4 {
        let g = Match::with_teams(Mode::Slipstream, pan(n));
        assert_eq!(g.arena.tiles.len(), 136);
        assert_eq!(
            g.arena
                .tiles
                .iter()
                .filter(|t| t.grade != Vec3::ZERO)
                .count(),
            20
        );
        assert_eq!(
            g.arena
                .tiles
                .iter()
                .filter(|t| t.kind == Kind::Deck)
                .count(),
            60
        );
        let (id, _) = g.arena.ray(g.ball.pos, Vec3::NEG_Y, 2.).unwrap();
        assert_eq!(g.arena.tiles[id].grade, Vec3::ZERO);
        assert_eq!(g.arena.tiles[id].kind, Kind::Deck);
        let h = Vec3::new(R, HEIGHT / 2., R);
        for i in 0..g.count() {
            let r = g.runners[i];
            assert!(
                !g.arena
                    .tiles
                    .iter()
                    .any(|t| t.overlaps(r.p + Vec3::Y * h.y, h))
            );
            for j in (i + 1)..g.count() {
                let other = g.runners[j];
                assert!(other.p.distance(r.p) > R * 2.);
                if team(j) != team(i) {
                    assert!(
                        !g.arena.clear(r.eye(), other.eye()),
                        "spawn exposure {i}-{j}"
                    );
                }
            }
        }
    }
}

#[test]
fn two_peers_read_the_same_removed_glass_fin_and_dry_ledge() {
    let bind = "127.0.0.1:0".parse().unwrap();
    assert!(Server::with_teams(bind, Mode::Circuit, pan(3)).is_err());
    let mut room = Server::with_teams(bind, Mode::Slipstream, pan(3)).unwrap();
    let mut clients = [0, 1].map(|_| {
        (
            Client::connect(&room.invite()).unwrap(),
            Match::new(Mode::Break),
        )
    });
    let (fin, _) = room
        .game
        .arena
        .ray(Vec3::new(9., 1.5, 12.), Vec3::X, 4.)
        .unwrap();
    let panel = room.game.arena.tiles[fin];
    assert_eq!(panel.kind, Kind::Pillar);
    for i in 0..32 {
        for (c, g) in &mut clients {
            c.step(g, Input::default()).unwrap();
        }
        if i == 16 {
            assert_eq!(room.game.arena.fracture(panel.at, 0.25, 4., 0), 1);
        }
        room.step().unwrap();
        for (c, g) in &mut clients {
            c.poll(g).unwrap();
        }
    }
    assert_eq!(room.players(), 2);
    for (_, g) in clients {
        assert_eq!(g.teams, pan(3));
        assert!(!g.arena.tiles[fin].active());
        assert!(
            g.arena
                .clear(Vec3::new(9., 1.5, 12.), Vec3::new(14., 1.5, 12.))
        );
        assert!(
            g.arena
                .ray(Vec3::new(14., 1.5, 12.), Vec3::NEG_Y, 2.)
                .is_some()
        );
    }
}

fn crossing(n: usize, hop: bool, x: f32, dir: f32) -> (usize, u8) {
    let t = pan(n);
    let a = Arena::field(t);
    let mut r = Runner::spawn(0, t, Mode::Slipstream);
    let k = t.scale();
    let wish = Vec3::Z * dir;
    r.p = Vec3::new(x * k, 0.02, -17.2 * k * dir);
    let mut chain = 0;
    for tick in 0..900 {
        let jump = hop && r.grounded && r.v.length() > 7.;
        let old = r.p;
        r.step(
            &a,
            Input {
                wish,
                aim: wish,
                jump,
                slide: jump,
                ..default()
            },
            Mode::Slipstream,
            false,
        );
        assert!(r.p.distance(old) < 0.43, "discontinuity {old} to {}", r.p);
        assert!(r.p.y >= -0.94, "fell into the basin: {}", r.p);
        chain = chain.max(r.chain);
        if r.p.z * dir > 17.2 * k {
            return (tick + 1, chain);
        }
    }
    panic!("runner stalled at {} x={x} hop={hop} dir={dir}", r.p);
}

#[test]
fn two_pan_center_lane_beats_the_grounded_reference() {
    for n in 2..=4 {
        let mut flat = 0;
        let mut hops = 0;
        for i in 0..10 {
            let dir = if i < 5 { 1. } else { -1. };
            let x = (i % 5) as f32 * 0.42 - 0.84;
            let (ground, _) = crossing(n, false, x, dir);
            let (fast, chain) = crossing(n, true, x, dir);
            assert!(chain >= 2);
            flat += ground;
            hops += fast;
        }
        println!("PAN {n}v{n} ten runs: flat={flat} hop={hops}");
        assert!(hops * 100 < flat * 85);
    }
}

#[test]
fn a_missed_landing_can_return_to_the_dry_lip_without_an_air_jump() {
    for n in 2..=4 {
        let t = pan(n);
        let k = t.scale();
        let a = Arena::field(t);
        for sx in [-1., 1.] {
            for sz in [-1., 1.] {
                let mut r = Runner::spawn(0, t, Mode::Slipstream);
                r.p = Vec3::new(sx * 9.94 * k, 0.34, sz * 11.36 * k);
                r.v = -Vec3::Y * 4.;
                let mut bottom = 1_f32;
                for tick in 0..254 {
                    let wish = if tick < 46 {
                        Vec3::ZERO
                    } else if r.p.z.abs() > 4.9 * k {
                        -sz * Vec3::Z
                    } else {
                        sx * Vec3::X
                    };
                    r.step(
                        &a,
                        Input {
                            wish,
                            aim: wish,
                            ..default()
                        },
                        Mode::Slipstream,
                        false,
                    );
                    bottom = bottom.min(r.p.y);
                    assert!(r.p.y >= -0.91);
                    if r.p.x.abs() > 13.38 * k && r.grounded {
                        break;
                    }
                }
                assert!(bottom < -0.62, "missed landing failed to settle {bottom}");
                assert!(
                    r.p.x.abs() > 13.38 * k && r.grounded && r.p.y.abs() < 0.001,
                    "failed to exit {n}: {}",
                    r.p
                );
            }
        }
    }
}

#[test]
fn glass_supports_wall_running_and_releases_a_live_tether_on_fracture() {
    for n in 2..=4 {
        let t = pan(n);
        let k = t.scale();
        for sx in [-1., 1.] {
            for sz in [-1., 1.] {
                let mut a = Arena::field(t);
                let mut r = Runner::spawn(0, t, Mode::Slipstream);
                r.p = Vec3::new(sx * (11.97 * k + R + 0.013), 0.61, sz * 14.1 * k);
                r.v = Vec3::NEG_Z * sz * 10.;
                let wish = Vec3::new(-0.12 * sx, 0., -sz);
                let wall_ticks = (0..19)
                    .filter(|_| {
                        r.step(
                            &a,
                            Input {
                                wish,
                                aim: wish,
                                ..default()
                            },
                            Mode::Slipstream,
                            false,
                        );
                        r.wall_running
                    })
                    .count();
                assert!(
                    wall_ticks >= 16,
                    "only {wall_ticks} wall ticks on side {sx}:{sz}"
                );
                let mut r = Runner::spawn(0, t, Mode::Slipstream);
                r.p = Vec3::new(sx * 8.45 * k, 0.11, sz * 11.12 * k);
                let pull = Input {
                    aim: Vec3::X * sx,
                    grapple: true,
                    ..default()
                };
                r.step(&a, pull, Mode::Slipstream, false);
                let id = r.hook.unwrap().tile;
                let panel = a.tiles[id];
                assert_eq!(panel.kind, Kind::Pillar);
                assert_eq!(a.fracture(panel.at, 0.33, 4., 0), 1);
                r.step(&a, pull, Mode::Slipstream, false);
                assert!(r.hook.is_none());
                assert!(a.clear(r.eye(), Vec3::new(sx * 13.78 * k, r.eye().y, r.p.z)));
            }
        }
    }
}

fn bend(n: usize, start: f32, dir: f32, hop: bool) -> Option<(usize, u8)> {
    let t = pan(n);
    let a = Arena::field(t);
    let mut r = Runner::spawn(0, t, Mode::Slipstream);
    let k = t.scale();
    r.p = Vec3::new(start * k * dir, 0.02, 17.5 * k * dir);
    let mut chain = 0;
    let mut center = 20_f32;
    for tick in 0..900 {
        let travel = r.p.z * dir / k;
        // Look further down the lane when chaining; account for sideways
        // carry in the air. These are input choices, not physics overrides.
        let look = if hop { 5.8 } else { 3.8 };
        let z = travel - look;
        // Trace an S through opposite bays, then get out through the opposite
        // shoulder. Aim ahead of the bend with ordinary movement inputs.
        let point = Vec3::new(5.34 * (z / 6.25).clamp(-1., 1.), 0., z) * k * dir;
        let velocity = Vec3::new(r.v.x, 0., r.v.z);
        let adjust = if r.grounded { 0.12 } else { 0.33 };
        let wish = point - r.p - velocity * adjust;
        let jump = hop && r.grounded && r.v.length() > 7.;
        r.step(
            &a,
            Input {
                wish,
                aim: wish,
                jump,
                slide: jump,
                ..default()
            },
            Mode::Slipstream,
            false,
        );
        center = center.min(Vec2::new(r.p.x, r.p.z).length() / k);
        chain = chain.max(r.chain);
        if r.p.z * dir < -17.5 * k && r.p.x * dir < -3.8 * k && center < 2.6 {
            return Some((tick + 1, chain));
        }
    }
    eprintln!("miss {n} {start} hop={hop} ends {} d={center}", r.p);
    None
}
#[test]
fn opposite_bays_allow_a_slide_hop_through_center() {
    for n in 2..=4 {
        let mut walk = 0;
        let mut fast = 0;
        // Five initial starts plus five unseen offsets per approach. Keep
        // the hard outside sample that used to miss the core marker.
        for i in 0..20 {
            let start = if i < 10 {
                5.04 + (i % 5) as f32 * 0.168
            } else {
                5.11 + (i % 5) as f32 * 0.125
            };
            let dir = if i % 10 < 5 { 1. } else { -1. };
            let (plain, _) = bend(n, start, dir, false).unwrap();
            let (laps, chain) = bend(n, start, dir, true).unwrap();
            assert!(chain >= 2);
            walk += plain;
            fast += laps;
        }
        println!("BEND {n} per side twenty runs: flat={walk} hop={fast}");
        assert!(fast * 100 < walk * 85);
    }
}
