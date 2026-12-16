mod support;
use accelerated::{
    arena::{Arena, HEIGHT, Kind, R},
    format::{Course, Teams},
    network::{Client, Server},
    sim::{ATHLETES, Input, Match, Mode, Runner, flat, team},
};
use bevy::prelude::*;
use support::walk;

fn bell(n: usize) -> Teams {
    Teams::new(n).unwrap().on(Course::BellThroat).unwrap()
}
fn spokes(a: &Arena) -> [usize; 3] {
    a.tiles
        .iter()
        .enumerate()
        .filter(|(_, t)| t.grade != Vec3::ZERO && t.at.z.abs() < t.half.z * 3.)
        .map(|(i, _)| i)
        .collect::<Vec<_>>()
        .try_into()
        .unwrap()
}
fn fin(a: &Arena) -> usize {
    a.tiles
        .iter()
        .position(|t| t.at.y > 8. && t.kind == Kind::Cover)
        .unwrap()
}

#[test]
fn eligible_playlists_keep_separated_starts_and_all_four_return_routes() {
    for n in [1, 8, 11, 25, 64] {
        assert!(Teams::new(n).unwrap().on(Course::BellThroat).is_none());
    }
    let a = bell(12).standard();
    assert!(a.next_court(Mode::Relay).lantern());
    assert_eq!(a.next_court(Mode::Relay).next_court(Mode::Relay), bell(12));
    assert_eq!(bell(12).next_court(Mode::Relay), a);
    assert_eq!(a.next_court(Mode::Circuit), bell(12));
    for n in 12..=24 {
        for mode in [Mode::Circuit, Mode::Relay] {
            let g = Match::with_teams(mode, bell(n));
            assert_eq!(g.teams, bell(n));
            assert_eq!(g.arena.tiles.len(), 136);
            assert_eq!(
                g.arena
                    .tiles
                    .iter()
                    .filter(|t| t.grade != Vec3::ZERO)
                    .count(),
                7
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
                    let p = &g.runners[j];
                    assert!(r.p.distance(p.p) > R * 2.);
                    if team(i) != team(j) {
                        assert!(
                            !g.arena.clear(r.eye(), p.eye()),
                            "exposed starts {n} {i}:{j}"
                        );
                    }
                }
            }
        }
    }
}

#[test]
fn after_each_incline_break_both_starts_reach_center_and_two_independent_exits() {
    for n in [12, 16, 17, 24] {
        let t = bell(n);
        let k = t.scale();
        for lost in 0..3 {
            let mut a = Arena::field(t);
            let ids = spokes(&a);
            let at = a.tiles[ids[lost]].at;
            assert_eq!(a.fracture(at, 0.15, 6., 0), 1);
            for i in 0..2 {
                let mut r = Runner::spawn(i, t, Mode::Relay);
                let z = r.p.z.signum();
                walk(&mut r, &a, Vec3::new(-0.42 * z * k, 0., 21.9 * z * k));
                walk(&mut r, &a, Vec3::ZERO);
                assert!(r.p.y.abs() < 0.044);
                for (index, id) in ids.iter().enumerate() {
                    if index == lost {
                        continue;
                    }
                    let slope = a.tiles[*id];
                    let mut other = r;
                    if slope.grade.x != 0. {
                        walk(&mut other, &a, Vec3::X * 13.35 * k * slope.at.x.signum());
                    } else {
                        // Enter from the lower hall, never by jumping to the upper rim.
                        walk(&mut other, &a, Vec3::new(1.77 * k, 0., -2.22 * k));
                        walk(&mut other, &a, Vec3::new(4.5 * k, 0., -2.31 * k));
                        walk(&mut other, &a, Vec3::new(4.5 * k, 0., -13.35 * k));
                    }
                    assert!(
                        (other.p.y - 4.).abs() < 0.05,
                        "{n}/{i}/{lost} {:?}",
                        other.p
                    );
                }
            }
        }
    }
}

#[test]
fn a_broken_quarter_drops_its_ring_and_a_goal_reseals_it() {
    for side in 0..2 {
        let mut g = Match::with_teams(Mode::Relay, bell(16));
        let sign = if side == 0 { 1. } else { -1. };
        let pad = g.relay(sign);
        assert_eq!(pad.y, 5.4);
        let id = g.arena.dock(sign).unwrap();
        let input = [Some(Input::default()); ATHLETES];
        g.ball.holder = Some(side);
        g.runners[side].p = flat(pad);
        g.tick_inputs(input);
        assert_eq!(g.ball.charged, None);
        assert_eq!(g.arena.fracture(g.arena.tiles[id].at, 0.25, 4., side), 1);
        assert_eq!(g.relay(sign).y, 1.4);
        g.tick_inputs(input);
        assert_eq!(g.ball.charged, Some(side));
        g.runners[side].p = g.gate(side) - Vec3::Y;
        g.tick_inputs(input);
        assert_eq!(g.score[side], 1);
        for _ in 0..264 {
            if g.countdown == 0. {
                break;
            }
            g.tick_inputs(input);
        }
        assert_eq!(g.countdown, 0.);
        assert_eq!(g.ball.charged, None);
        assert!(g.arena.tiles[id].active());
        assert_eq!(g.relay(sign), pad);
    }
}

#[test]
fn clock_hand_loses_its_tether_when_the_central_resonator_breaks() {
    let t = bell(16);
    let mut a = Arena::field(t);
    let at = a.tiles[fin(&a)].at;
    let mut r = Runner::spawn(0, t, Mode::Circuit);
    r.p = Vec3::new(5.2, 4.1, 1.14);
    let pull = Input {
        aim: (at - r.eye()).normalize(),
        grapple: true,
        ..default()
    };
    r.step(&a, pull, Mode::Circuit, false);
    assert!(r.hook.is_some());
    assert_eq!(a.fracture(at, 0.15, 6., 0), 1);
    r.step(&a, pull, Mode::Circuit, false);
    assert!(r.hook.is_none());
}

#[test]
fn two_opposing_clients_track_lost_spoke_and_shared_fin() {
    let bind = "127.0.0.1:0".parse().unwrap();
    assert!(Server::with_teams(bind, Mode::Break, bell(16)).is_err());
    let mut s = Server::with_teams(bind, Mode::Relay, bell(24)).unwrap();
    let mut peers = [0, 1].map(|_| {
        (
            Client::connect(&s.invite()).unwrap(),
            Match::new(Mode::Break),
        )
    });
    let ids = [spokes(&s.game.arena)[1], fin(&s.game.arena)];
    for step in 0..36 {
        for (c, g) in &mut peers {
            c.step(g, Input::default()).unwrap();
        }
        if step == 16 {
            for id in ids {
                assert_eq!(
                    s.game
                        .arena
                        .fracture(s.game.arena.tiles[id].at, 0.16, 6., 0),
                    1
                );
            }
        }
        s.step().unwrap();
        for (c, g) in &mut peers {
            c.poll(g).unwrap();
        }
    }
    assert_eq!(s.players(), 2);
    for (_, g) in peers {
        assert_eq!(g.teams, bell(24));
        assert_eq!(g.relay(-1.), s.game.relay(-1.));
        for id in ids {
            assert!(!g.arena.tiles[id].active());
        }
    }
}

#[test]
#[ignore = "Opt-in coverage run for the largest archive room"]
fn both_modes_clear_the_starting_gallery_in_the_first_rotation() {
    for mode in [Mode::Relay, Mode::Circuit] {
        let mut g = Match::with_teams(mode, bell(24));
        let mut through = [false; 48];
        let mut high = [false; 48];
        let mut middle = [false; 48];
        for _ in 0..(13 * 120) {
            g.tick_play(None);
            if g.countdown > 0. {
                break;
            }
            for (i, r) in g.runners.iter().take(48).enumerate() {
                let z = r.p.z.abs() / g.teams.scale();
                through[i] |= z < 18.;
                high[i] |= r.grounded && r.p.y > 3.9;
                middle[i] |= z < 3.;
            }
        }
        let count = |xs: [bool; 48]| xs.into_iter().filter(|v| *v).count();
        println!(
            "{mode:?} | through={} rim={} equator={}",
            count(through),
            count(high),
            count(middle)
        );
        assert_eq!(count(through), 48);
        assert!(count(high) > 12);
        assert!(count(middle) > 12);
    }
}
