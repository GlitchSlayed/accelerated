//! Route and replication checks for both small-team configurations.
use accelerated::{
    arena::{Arena, Kind},
    format::{Course, Teams},
    network::{Client, Server},
    sim::{ATHLETES, Input, Match, Mode, Runner, team},
};
use bevy::prelude::*;

fn court(n: usize) -> Teams {
    Teams::new(n).unwrap().on(Course::Fusebox).unwrap()
}

#[test]
fn shutters_hide_every_opposing_pad_and_the_bridge_hides_the_core() {
    for size in [1, 2] {
        let g = Match::with_teams(Mode::Break, court(size));
        assert_eq!(g.arena.tiles.len(), Arena::new().tiles.len());
        for i in 0..g.count() {
            for j in 0..g.count() {
                if team(i) != team(j) {
                    assert!(
                        !g.arena.clear(g.runners[i].eye(), g.runners[j].eye()),
                        "open pads {i}-{j}"
                    );
                }
            }
        }
        let high = Vec3::new(0.5, 6., 0.5);
        assert!(!g.arena.clear(high, g.ball.pos));
        let (id, _) = g.arena.ray(high, Vec3::NEG_Y, 4.).unwrap();
        assert_eq!(g.arena.tiles[id].kind, Kind::Canopy);
    }
}

#[test]
fn ten_lower_loop_exits_with_the_whole_upper_grate_gone() {
    for size in [1, 2] {
        let teams = court(size);
        let mut a = Arena::field(teams);
        let plates: Vec<_> = a
            .tiles
            .iter()
            .filter(|t| t.kind == Kind::Canopy && t.at.z.abs() < 4.)
            .map(|t| t.at)
            .collect();
        assert_eq!(plates.len(), 4);
        for p in plates {
            assert_eq!(a.fracture(p, 0.3, 4., 0), 1);
        }
        for n in 0..10 {
            let mut runner = Runner::spawn(0, teams, Mode::Break);
            let d = if n % 2 == 0 { 1. } else { -1. };
            runner.p = Vec3::new((n as f32 - 4.5) * 0.64, 0.02, 0.);
            let wish = Vec3::Z * d;
            let controls = Input {
                wish,
                aim: wish,
                ..default()
            };
            for _ in 0..120 {
                runner.step(&a, controls, Mode::Break, true);
            }
            assert!(
                runner.p.z * d > 8.0 * teams.scale() && runner.p.y >= -0.01,
                "exit {n}: {:?}",
                runner.p
            );
        }
    }
}

#[test]
fn transfer_line_releases_when_the_segment_goes() {
    let teams = court(2);
    let mut a = Arena::field(teams);
    let mut runner = Runner::spawn(0, teams, Mode::Break);
    runner.p = Vec3::new(1.2, 0.02, 6.1);
    let aim = (Vec3::new(1.2, 4.0, 1.5) - runner.eye()).normalize();
    let u = Input {
        aim,
        grapple: true,
        ..default()
    };
    runner.step(&a, u, Mode::Break, false);
    let anchor = runner.hook.unwrap();
    assert_eq!(a.tiles[anchor.tile].kind, Kind::Canopy);
    assert_eq!(a.fracture(anchor.at, 0.38, 5., 0), 1);
    runner.step(&a, u, Mode::Break, false);
    assert!(runner.hook.is_none() && runner.hook_cd > 0.);
}

#[test]
fn a_point_restores_the_same_bridge_not_the_old_court() {
    let mut g = Match::with_teams(Mode::Break, court(1));
    let (id, p) = g
        .arena
        .ray(Vec3::new(0.8, 6., 0.8), Vec3::NEG_Y, 3.)
        .unwrap();
    assert_eq!(g.arena.fracture(p, 0.46, 3., 0), 1);
    assert!(!g.arena.tiles[id].active());
    g.ball.holder = Some(0);
    g.runners[0].p = g.gate(0) - Vec3::Y;
    for _ in 0..266 {
        g.tick_inputs([Some(Input::default()); ATHLETES]);
    }
    assert_eq!(g.score, [1, 0]);
    assert!(g.teams.fusebox() && g.arena.tiles[id].active());
    assert_eq!(g.arena.tiles[id].at, Arena::field(court(1)).tiles[id].at);
}

#[test]
fn room_selects_the_map_and_replicates_a_missing_bridge_segment() {
    let bind = "127.0.0.1:0".parse().unwrap();
    assert!(Teams::new(3).unwrap().on(Course::Fusebox).is_none());
    assert!(Server::with_teams(bind, Mode::Convoy, court(2)).is_err());
    let mut room = Server::with_teams(bind, Mode::Circuit, court(1)).unwrap();
    let mut clients = [0, 1].map(|_| {
        (
            Client::connect(&room.invite()).unwrap(),
            Match::new(Mode::Break),
        )
    });
    let (id, p) = room
        .game
        .arena
        .ray(Vec3::new(0.85, 6., 0.81), Vec3::NEG_Y, 4.)
        .unwrap();
    for step in 0..28 {
        for (c, g) in &mut clients {
            c.step(g, Input::default()).unwrap();
        }
        if step == 16 {
            assert_eq!(room.game.arena.fracture(p, 0.27, 4., 0), 1);
        }
        room.step().unwrap();
        for (c, g) in &mut clients {
            c.poll(g).unwrap();
        }
    }
    assert_eq!(room.players(), 2);
    for (_, g) in clients {
        assert_eq!(g.teams, court(1));
        assert_eq!(g.mode, Mode::Circuit);
        assert_eq!(g.arena.tiles[id].at, room.game.arena.tiles[id].at);
        assert!(!g.arena.tiles[id].active());
    }
}

#[test]
fn the_next_faceoff_alternates_first_resolution_even_when_the_other_side_scored() {
    for score in [[0, 0], [1, 0], [0, 1], [1, 1]] {
        let mut g = Match::with_teams(Mode::Circuit, court(1));
        g.score = score;
        let mut slots = [Some(Input::default()); ATHLETES];
        for (i, slot) in slots.iter_mut().enumerate().take(2) {
            let sign = if i == 0 { 1. } else { -1. };
            let r = &mut g.runners[i];
            r.p = Vec3::new(0., 0.02, sign * 3.);
            r.guard = 0.;
            r.health = 0.07;
            r.shield = 0.;
            *slot = Some(Input {
                aim: Vec3::NEG_Z * sign,
                strike: true,
                ..default()
            });
        }
        g.tick_inputs(slots);
        let first = usize::from((score[0] + score[1]) % 2);
        assert_eq!(g.runners[first].down, 0.);
        assert!(g.runners[1 - first].down > 0.);
    }
}
