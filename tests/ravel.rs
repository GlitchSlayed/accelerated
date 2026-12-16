//! The stadium must actually change the route, not just the paint.
use accelerated::{
    arena::{Arena, HEIGHT, R},
    format::{Course, Teams},
    network::{Client, Server},
    sim::{ATHLETES, Input, Match, Mode, Runner, team},
};
use bevy::prelude::*;
fn court(n: usize) -> Teams {
    Teams::new(n).unwrap().on(Course::Ravel).unwrap()
}

#[test]
fn room_selects_the_stadium_and_replicates_a_missing_ramp() {
    let bind = "127.0.0.1:0".parse().unwrap();
    for n in [1, 2, 3, 9, 64] {
        assert!(Teams::new(n).unwrap().on(Course::Ravel).is_none());
    }
    assert!(Server::with_teams(bind, Mode::Circuit, court(4)).is_err());
    let mut room = Server::with_teams(bind, Mode::Slipstream, court(8)).unwrap();
    let mut clients = [0, 1].map(|_| {
        (
            Client::connect(&room.invite()).unwrap(),
            Match::new(Mode::Break),
        )
    });
    let id = room
        .game
        .arena
        .tiles
        .iter()
        .position(|t| t.grade != Vec3::ZERO)
        .unwrap();
    let tile = room.game.arena.tiles[id];
    for step in 0..28 {
        for (c, g) in &mut clients {
            c.step(g, Input::default()).unwrap();
        }
        if step == 16 {
            assert_eq!(room.game.arena.fracture(tile.at, 0.28, 4., 0), 1);
        }
        room.step().unwrap();
        for (c, g) in &mut clients {
            c.poll(g).unwrap();
        }
    }
    assert_eq!(room.players(), 2);
    for (_, g) in clients {
        assert_eq!(g.teams, court(8));
        assert_eq!(g.mode, Mode::Slipstream);
        assert_eq!(g.arena.tiles[id].grade, tile.grade);
        assert!(!g.arena.tiles[id].active());
    }
}

#[test]
fn both_sizes_hide_every_opposing_pad() {
    for n in 4..=8 {
        let g = Match::with_teams(Mode::Break, court(n));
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
    }
}

#[test]
fn grapple_rays_find_the_real_incline_not_an_invisible_box() {
    let a = Arena::field(court(8));
    let slopes: Vec<_> = a
        .tiles
        .iter()
        .enumerate()
        .filter(|(_, t)| t.grade != Vec3::ZERO)
        .collect();
    assert_eq!(slopes.len(), 8);
    for (id, t) in slopes {
        let cross = t.grade.normalize();
        for u in [-0.94, -0.48, 0.0, 0.44, 0.96] {
            let point = t.at + cross * t.half * u + Vec3::Y * t.half.y * u;
            let (j, hit) = a.ray(point + Vec3::Y * 3.1, Vec3::NEG_Y, 4.).unwrap();
            assert_eq!(j, id);
            assert!(point.distance(hit) < 0.0001);
            assert!(a.clear(point + Vec3::Y * 0.05, point + Vec3::Y * 1.1));
            assert!(a.clear(
                point + Vec3::Y * 0.05,
                point + Vec3::Y * 0.05 - cross * 0.12
            ));
        }
    }
}

#[test]
fn unassisted_runners_can_climb_and_reverse_all_eight_transfers() {
    let teams = court(8);
    let a = Arena::field(teams);
    for (i, t) in a
        .tiles
        .iter()
        .enumerate()
        .filter(|(_, t)| t.grade != Vec3::ZERO)
    {
        let dir = t.grade.normalize();
        let run = t.half.dot(dir.abs());
        for sign in [-1., 1.] {
            let mut p = t.at - dir * sign * (run + 1.0) + Vec3::Y * (HEIGHT / 2. - sign * t.half.y);
            let h = Vec3::new(R, HEIGHT / 2., R);
            let mut landed = 0;
            for tick in 0..200 {
                let mut v = dir * sign * 12. - Vec3::Y * 0.21;
                let c = a.motion(&mut p, &mut v, h, 0.);
                assert_eq!(
                    c.wall,
                    Vec3::ZERO,
                    "tile {i} sign {sign} at tick {tick} pos {p}"
                );
                if c.ground {
                    landed += 1;
                }
                if (p - t.at).dot(dir) * sign > run + 0.8 {
                    assert!(
                        (p.y - HEIGHT / 2. - if sign > 0. { 3. } else { 0. }).abs() < 0.001,
                        "at {i} sign={sign} tick {tick} p={p}, t={t:?}"
                    );
                    assert!(landed >= tick - 1);
                    break;
                }
                assert!(tick < 199, "stuck {i} at {p}");
            }
        }
    }
}

#[test]
fn lower_cut_survives_every_transfer_break_and_scoring_restores_them() {
    let mut g = Match::with_teams(Mode::Break, court(4));
    let ramps: Vec<_> = g
        .arena
        .tiles
        .iter()
        .filter(|t| t.grade != Vec3::ZERO)
        .map(|t| t.at)
        .collect();
    for p in ramps {
        assert_eq!(g.arena.fracture(p, 0.3, 4., 0), 1);
    }
    for sign in [-1., 1.] {
        let mut runner = Runner::spawn(0, court(4), Mode::Break);
        runner.p = Vec3::new(0., 0.02, 0.);
        let wish = Vec3::Z * sign;
        for _ in 0..420 {
            runner.step(
                &g.arena,
                Input {
                    aim: wish,
                    wish,
                    ..default()
                },
                Mode::Break,
                true,
            );
        }
        assert!(runner.p.z * sign > 26. * g.teams.scale() && runner.p.y >= -0.02);
    }
    g.ball.holder = Some(0);
    g.runners[0].p = g.gate(0) - Vec3::Y;
    for _ in 0..266 {
        g.tick_inputs([Some(Input::default()); ATHLETES]);
    }
    assert_eq!(g.score, [1, 0]);
    assert_eq!(
        g.arena
            .tiles
            .iter()
            .filter(|t| t.grade != Vec3::ZERO && t.active())
            .count(),
        8
    );
}

#[test]
fn loose_core_bounces_downhill_on_every_transfer() {
    let a = Arena::field(court(6));
    for t in a.tiles.iter().filter(|t| t.grade != Vec3::ZERO) {
        let h = Vec3::splat(0.415);
        let mut p = t.at;
        p.y = t.support(p, h) + h.y + 0.035;
        let mut vel = Vec3::NEG_Y * 8.;
        let contact = a.motion(&mut p, &mut vel, h, 0.58);
        assert!(contact.ground && vel.y > 0. && vel.dot(t.grade) < 0.);
        assert!(!t.overlaps(p, h));
        assert!(vel.length() < 8.);
        assert!(vel.dot(contact.normal) > 0.);
    }
}

#[test]
fn all_presets_keep_their_course_only_when_compatible() {
    let mut t = court(4);
    assert_eq!(t.alternate(Mode::Slipstream), Some(t));
    assert!(t.alternate(Mode::Circuit).is_none());
    t.cycle(true);
    assert_eq!(t, court(8));
    t.cycle(true);
    assert_eq!(t, Teams::new(16).unwrap());
    let mut t = court(4);
    t.cycle(false);
    assert_eq!(t, Teams::new(3).unwrap());
    let t = Teams::new(2).unwrap();
    assert!(t.alternate(Mode::Circuit).unwrap().fusebox());
    assert!(t.alternate(Mode::Convoy).is_none());
}

#[test]
fn uphill_jumps_and_slipstream_hops_never_snap_back_to_the_ramp_foot() {
    let teams = court(4);
    let a = Arena::field(teams);
    for t in a.tiles.iter().filter(|t| t.grade != Vec3::ZERO) {
        let dir = t.grade.normalize();
        for slide in [false, true] {
            let mut runner = Runner::spawn(0, teams, Mode::Slipstream);
            let h = Vec3::new(R, HEIGHT / 2., R);
            runner.p = t.at;
            runner.p.y = t.support(runner.p, h);
            runner.v = dir * 10.;
            let mut prev = runner.p;
            for tick in 0..15 {
                runner.step(
                    &a,
                    Input {
                        wish: dir,
                        aim: dir,
                        jump: tick == 1,
                        slide,
                        ..default()
                    },
                    Mode::Slipstream,
                    false,
                );
                assert!(
                    runner.p.distance(prev) < 0.4,
                    "snap {tick} on {dir}: {prev} to {}",
                    runner.p
                );
                assert!(
                    (runner.p - prev).dot(dir) > 0.02,
                    "stuck at {tick} with velocity {}",
                    runner.v
                );
                prev = runner.p;
            }
            if slide {
                assert_eq!(runner.chain, 1);
            }
            assert!(!runner.grounded && runner.v.y > 0.);
        }
    }
}
