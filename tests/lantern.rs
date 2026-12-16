use accelerated::{
    arena::{Arena, HEIGHT, Kind, R},
    format::{Course, Teams},
    network::{Client, Server},
    sim::{ATHLETES, Input, Match, Mode, Runner, flat, team},
};
use bevy::prelude::*;

fn station(n: usize) -> Teams {
    Teams::new(n).unwrap().on(Course::LanternCut).unwrap()
}
fn boxes(a: &Arena) -> [usize; 2] {
    a.tiles
        .iter()
        .enumerate()
        .filter(|(_, t)| t.kind == Kind::Canopy && t.at.y > 8.)
        .map(|(i, _)| i)
        .collect::<Vec<_>>()
        .try_into()
        .unwrap()
}

#[test]
fn a_train_does_not_erase_ravel_and_screens_both_platforms() {
    for n in [1, 5, 13, 16, 64] {
        assert!(Teams::new(n).unwrap().on(Course::LanternCut).is_none());
    }
    let a = station(8).standard();
    let b = a.next_court(Mode::Break);
    assert!(b.ravel());
    assert!(b.next_court(Mode::Break).lantern());
    assert_eq!(station(8).next_court(Mode::Break), a);
    assert_eq!(a.next_court(Mode::Relay), station(8));
    for n in 6..=12 {
        for mode in [Mode::Relay, Mode::Break] {
            let g = Match::with_teams(mode, station(n));
            assert_eq!(g.teams, station(n));
            assert_eq!(g.arena.tiles.len(), 136);
            assert_eq!(
                g.arena
                    .tiles
                    .iter()
                    .filter(|t| t.grade != Vec3::ZERO)
                    .count(),
                6
            );
            let h = Vec3::new(R, HEIGHT * 0.5, R);
            for i in 0..g.count() {
                let r = &g.runners[i];
                assert!(
                    !g.arena
                        .tiles
                        .iter()
                        .any(|t| t.overlaps(r.p + Vec3::Y * h.y, h))
                );
                for j in i + 1..g.count() {
                    let other = &g.runners[j];
                    assert!(other.p.distance(r.p) > R * 2.);
                    if team(i) != team(j) {
                        assert!(
                            !g.arena.clear(r.eye(), other.eye()),
                            "spawn exposure {n}/{i}-{j}"
                        );
                    }
                }
            }
        }
    }
}

// Steer with the same grounded input as a player. Release early at each
// transfer: an instantaneous stop would hide a bad handoff between slopes.
fn walk(r: &mut Runner, a: &Arena, goal: Vec3) {
    for _ in 0..720 {
        let to = flat(goal - r.p);
        let speed = flat(r.v).length();
        if to.length() < 0.31 && speed < 0.4 {
            return;
        }
        let wish = if to.length() < 0.2 + speed * speed / 150. {
            Vec3::ZERO
        } else {
            to.normalize_or_zero()
        };
        r.step(
            a,
            Input {
                wish,
                aim: wish,
                ..default()
            },
            Mode::Relay,
            true,
        );
        assert!(r.p.y >= -0.02);
    }
    panic!("missed {goal:?} at {:?}", r.p);
}

#[test]
fn each_team_can_still_reach_each_pad_after_either_signal_breaks() {
    for n in [6, 8, 12] {
        let t = station(n);
        let k = t.scale();
        for signal in 0..2 {
            let mut a = Arena::field(t);
            let id = boxes(&a)[signal];
            assert_eq!(a.fracture(a.tiles[id].at, 0.25, 4., 0), 1);
            for i in 0..2 {
                for side in [-1., 1.] {
                    let mut r = Runner::spawn(i, t, Mode::Relay);
                    let z = r.p.z.signum();
                    for (x, d) in [
                        (1.8 * z, 22.25),
                        (1.8 * z, 19.12),
                        (9.8 * side, 19.12),
                        (9.8 * side, 4.5 * side * z),
                    ] {
                        walk(&mut r, &a, Vec3::new(x * k, 0., d * k * z));
                    }
                    assert!((r.p.y - 4.).abs() < 0.05, "{n}/{i}/{side} {:?}", r.p);
                }
            }
        }
    }
}

#[test]
fn charge_requires_the_platform_then_score_restores_the_junction() {
    for i in 0..2 {
        let mut g = Match::with_teams(Mode::Relay, station(8));
        let sign = if i == 0 { 1. } else { -1. };
        let pad = g.relay(sign);
        assert_eq!(pad.y, 5.4);
        let id = boxes(&g.arena)[i];
        let p = g.arena.tiles[id].at;
        assert_eq!(g.arena.fracture(p, 0.25, 4., i), 1);
        g.ball.holder = Some(i);
        g.runners[i].p = flat(pad);
        let input = [Some(Input::default()); ATHLETES];
        g.tick_inputs(input);
        assert_eq!(g.ball.charged, None);
        g.runners[i].p = flat(pad) + Vec3::Y * 4.;
        g.tick_inputs(input);
        assert_eq!(g.ball.charged, Some(i));
        g.runners[i].p = g.gate(i) - Vec3::Y;
        g.tick_inputs(input);
        assert_eq!(g.score[i], 1);
        for _ in 0..264 {
            if g.countdown == 0. {
                break;
            }
            g.tick_inputs(input);
        }
        assert_eq!(g.countdown, 0.);
        assert_eq!(g.ball.charged, None);
        assert!(g.arena.tiles[id].active());
        assert_eq!(flat(g.ball.pos), Vec3::ZERO);
    }
}

#[test]
fn signal_grapple_releases_and_the_junction_has_a_half_second_of_clear_transfer() {
    for n in [6, 8, 12] {
        let t = station(n);
        let k = t.scale();
        let mut a = Arena::field(t);
        for signal in boxes(&a) {
            let p = a.tiles[signal].at;
            let x = p.x.signum();
            let mut r = Runner::spawn(0, t, Mode::Relay);
            r.p = Vec3::new(9.8 * k * x, 4.01, 4.5 * k * x);
            let pull = Input {
                aim: (p - r.eye()).normalize(),
                grapple: true,
                ..default()
            };
            r.step(&a, pull, Mode::Relay, false);
            assert!(r.hook.is_some());
            assert_eq!(a.fracture(p, 0.25, 4., 0), 1);
            r.step(&a, pull, Mode::Relay, false);
            assert!(r.hook.is_none());
            // A receiver walks down the unbroken opposite bridge as a teammate
            // crosses the exposed lip of this platform for 60 production ticks.
            let mut receiver = Runner::spawn(1, t, Mode::Relay);
            receiver.p = Vec3::new(-4.9 * k * x, 4.01, -8.7 * k * x);
            r.p = Vec3::new(8.75 * k * x, 4.01, 7.3 * k * x);
            r.v = Vec3::ZERO;
            for _ in 0..60 {
                let wish = Vec3::X * x;
                r.step(
                    &a,
                    Input {
                        wish: -wish,
                        ..default()
                    },
                    Mode::Relay,
                    true,
                );
                receiver.step(&a, Input { wish, ..default() }, Mode::Relay, false);
                assert!(a.clear(receiver.eye(), r.mid()));
            }
        }
    }
}

#[test]
fn opposing_peers_agree_on_signal_break_and_raised_charge_location() {
    let bind = "127.0.0.1:0".parse().unwrap();
    assert!(Server::with_teams(bind, Mode::Convoy, station(8)).is_err());
    let mut s = Server::with_teams(bind, Mode::Relay, station(12)).unwrap();
    let mut peers = [0, 1].map(|_| {
        (
            Client::connect(&s.invite()).unwrap(),
            Match::new(Mode::Break),
        )
    });
    let id = boxes(&s.game.arena)[1];
    for step in 0..32 {
        for (c, g) in &mut peers {
            c.step(g, Input::default()).unwrap();
        }
        if step == 16 {
            assert_eq!(
                s.game
                    .arena
                    .fracture(s.game.arena.tiles[id].at, 0.25, 4., 0),
                1
            );
        }
        s.step().unwrap();
        for (c, g) in &mut peers {
            c.poll(g).unwrap();
        }
    }
    assert_eq!(s.players(), 2);
    for (_, g) in peers {
        assert_eq!(g.teams, station(12));
        assert_eq!(g.relay(-1.), s.game.relay(-1.));
        assert_eq!(g.relay(1.), s.game.relay(1.));
        assert!(!g.arena.tiles[id].active());
    }
}
