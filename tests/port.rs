//! The port is a relay-specific course. Its charge height follows real fracture slots.
use accelerated::{
    arena::{Arena, HEIGHT, R},
    format::{Course, Teams},
    network::{Client, Server},
    sim::{ATHLETES, Input, Match, Mode, Runner},
};
use bevy::prelude::*;

fn port(n: usize) -> Teams {
    Teams::new(n).unwrap().on(Course::Perihelion).unwrap()
}

#[test]
fn both_playlists_have_clear_spawns_across_the_full_range() {
    assert!(Teams::new(31).unwrap().on(Course::Perihelion).is_none());
    assert!(port(32).alternate(Mode::Break).is_none());
    assert_eq!(
        Teams::new(32).unwrap().alternate(Mode::Relay),
        Some(port(32))
    );
    for n in 32..=64 {
        for mode in [Mode::Relay, Mode::Convoy] {
            let g = Match::with_teams(mode, port(n));
            assert_eq!(g.teams, port(n));
            for i in 0..g.count() {
                let r = &g.runners[i];
                let h = Vec3::new(R, HEIGHT * 0.5, R);
                assert!(
                    !g.arena
                        .tiles
                        .iter()
                        .any(|t| t.overlaps(r.p + Vec3::Y * h.y, h)),
                    "{n}/{i} spawn overlaps"
                );
                assert!(g.arena.ray(r.p + Vec3::Y, Vec3::NEG_Y, 2.).is_some());
            }
        }
    }
}
#[test]
fn only_the_active_level_charges_then_scoring_rebuilds_the_pad() {
    for side in 0..=1 {
        let mut g = Match::with_teams(Mode::Relay, port(32));
        let input = [Some(Input::default()); ATHLETES];
        let sign = if side == 0 { 1. } else { -1. };
        let pad = g.relay(sign);
        let id = g.arena.dock(sign).unwrap();
        assert!((pad.y - 6.2).abs() < 0.001);
        g.ball.holder = Some(side);
        g.runners[side].p = Vec3::new(pad.x, 0.01, 0.);
        g.tick_inputs(input);
        assert_eq!(g.ball.charged, None);
        g.runners[side].p = Vec3::new(pad.x, 4.8, 0.);
        g.tick_inputs(input);
        assert_eq!(g.ball.charged, Some(side));
        g.ball.charged = None;
        assert_eq!(g.arena.fracture(g.arena.tiles[id].at, 0.2, 4., side), 1);
        assert_eq!(g.relay(sign).y, 1.4);
        g.runners[side].p = Vec3::new(pad.x, 0.01, 0.);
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
        assert_eq!(g.relay(sign), pad);
    }
}
#[test]
fn real_peers_agree_on_lost_pad_and_the_remaining_pad_height() {
    let bind = "127.0.0.1:0".parse().unwrap();
    assert!(Server::with_teams(bind, Mode::Break, port(32)).is_err());
    let mut room = Server::with_teams(bind, Mode::Convoy, port(64)).unwrap();
    let mut clients = [0, 1].map(|_| {
        (
            Client::connect(&room.invite()).unwrap(),
            Match::new(Mode::Break),
        )
    });
    let id = room.game.arena.dock(-1.).unwrap();
    for step in 0..28 {
        for (c, g) in &mut clients {
            c.step(g, Input::default()).unwrap();
        }
        if step == 16 {
            let point = room.game.arena.tiles[id].at;
            assert_eq!(room.game.arena.fracture(point, 0.2, 4., 0), 1);
        }
        room.step().unwrap();
        for (c, g) in &mut clients {
            c.poll(g).unwrap();
        }
    }
    assert_eq!(room.players(), 2);
    for (_, g) in clients {
        assert_eq!(g.teams, port(64));
        assert_eq!(g.mode, Mode::Convoy);
        assert!(!g.arena.tiles[id].active());
        assert_eq!(g.relay(-1.).y, 1.4);
        assert_eq!(g.relay(1.), room.game.relay(1.));
    }
}
#[test]
fn a_runner_can_actually_climb_the_eight_links_on_each_scale() {
    for n in [32, 33, 64] {
        let teams = port(n);
        let a = Arena::field(teams);
        let mut count = 0;
        for t in a.tiles.iter().filter(|t| t.grade != Vec3::ZERO) {
            count += 1;
            let dir = t.grade.normalize();
            let run = t.half.dot(dir.abs());
            let mut r = Runner::spawn(0, teams, Mode::Relay);
            r.p = t.at - dir * (run + 0.7) - Vec3::Y * (t.half.y - 0.02);
            for _ in 0..1300 {
                r.step(
                    &a,
                    Input {
                        wish: dir,
                        aim: dir,
                        ..default()
                    },
                    Mode::Relay,
                    true,
                );
                if r.p.y > 2. * t.half.y - 0.02 {
                    break;
                }
            }
            assert!(r.p.y > 2. * t.half.y - 0.02, "n={n} {dir} {:?}", r.p);
        }
        assert_eq!(count, 8);
    }
}

/// A crossing is the first time a continuous carrier crosses the boundary
/// between the center trench and one cargo court, in either direction.
/// Initial simulation clocks vary, never scores, placement or route assignment.
/// Record the first fifty crossings and the score across six matched games
/// for every condition, regardless of how early the traffic sample fills.
fn route_sample(n: usize, mode: Mode) {
    let teams = port(n);
    let k = teams.scale();
    let mut exits = [0; 3];
    let mut scoring = [0u32; 2];
    let mut attempts = 0;
    let mut arrivals = vec![];
    for epoch in [0, 113, 307, 461, 613, 997] {
        let mut g = Match::with_teams(mode, teams);
        g.tick = epoch;
        let mut carried = None;
        let mut start = 0;
        let mut crossed = false;
        let mut started = false;
        for i in 0..315 * 120 {
            g.tick_play(None);
            if g.winner.is_some() {
                break;
            }
            let Some(who) = g.ball.holder.filter(|_| g.countdown == 0.) else {
                carried = None;
                continue;
            };
            let p = g.runners[who].p;
            let outside = p.x.abs() > 3.65 * k;
            if let Some((slot, prior)) = carried
                && slot == who
            {
                if prior != outside && !crossed && arrivals.len() < 50 {
                    crossed = true;
                    let exit = if p.z < -3.5 * k {
                        0
                    } else if p.z > 3.5 * k {
                        2
                    } else {
                        1
                    };
                    exits[exit] += 1;
                    arrivals.push(i - start);
                }
            } else {
                started = true;
                start = i;
                crossed = false;
            }
            carried = Some((who, outside));
        }
        assert!(started);
        attempts += 1;
        for (scores, count) in scoring.iter_mut().zip(g.score) {
            *scores += u32::from(count);
        }
        println!(
            "{} {n}v{n} epoch={epoch} {:?} arrivals={} cumulative={exits:?}",
            mode.title(),
            g.score,
            arrivals.len()
        );
    }
    arrivals.sort_unstable();
    let median = arrivals
        .get(arrivals.len() / 2)
        .copied()
        .unwrap_or_default();
    println!(
        "DONE {} {n}v{n}: matches={attempts} score={scoring:?} exits={exits:?} median_ticks={median}",
        mode.title()
    );
    assert_eq!(arrivals.len(), 50, "not enough completed transfers");
    assert!(
        exits.iter().all(|n| (1..=30).contains(n)),
        "lopsided transfer traffic: {exits:?}"
    );
    assert!(
        scoring.iter().all(|n| *n > 0),
        "neither team should be shut out across the sample: {scoring:?}"
    );
}

#[test]
#[ignore = "Six games of bot routing and fifty transfers on Perihelion"]
fn count_transfers_phase_32() {
    route_sample(32, Mode::Relay);
}

#[test]
#[ignore = "Six games of bot routing and fifty transfers on Perihelion"]
fn count_transfers_freight_32() {
    route_sample(32, Mode::Convoy);
}

#[test]
#[ignore = "Six games of bot routing and fifty transfers on Perihelion"]
fn count_transfers_phase_64() {
    route_sample(64, Mode::Relay);
}

#[test]
#[ignore = "Six games of bot routing and fifty transfers on Perihelion"]
fn count_transfers_freight_64() {
    route_sample(64, Mode::Convoy);
}
#[test]
fn every_surface_frame_can_climb_a_real_transfer_while_carrying() {
    use accelerated::convoy::{Drive, FLEET};
    for size in [32, 64] {
        let teams = port(size);
        let a = Arena::field(teams);
        for (frame, spec) in FLEET
            .iter()
            .enumerate()
            .filter(|(_, spec)| spec.drive != Drive::Air)
        {
            for t in a.tiles.iter().filter(|t| t.grade != Vec3::ZERO) {
                let dir = t.grade.normalize();
                let run = t.half.dot(dir.abs());
                let mut r = Runner::spawn(0, teams, Mode::Convoy);
                r.ride.frame = frame as u8;
                r.p = t.at - dir * (run + 1.1) - Vec3::Y * (t.half.y - 0.02);
                r.aim = dir;
                for _ in 0..1050 {
                    r.step(
                        &a,
                        Input {
                            wish: dir,
                            aim: dir,
                            ..default()
                        },
                        Mode::Convoy,
                        true,
                    );
                    if r.p.y >= t.half.y * 2. - 0.03 {
                        break;
                    }
                }
                assert!(
                    r.p.y >= t.half.y * 2. - 0.03,
                    "{} at size {size} on {dir} at {:?}",
                    spec.name,
                    r.p
                );
            }
        }
    }
}

#[test]
fn both_roads_remain_clear_and_exits_stay_open_without_the_crossdecks() {
    for n in [32, 64] {
        let sides = port(n);
        let k = sides.scale();
        let mut a = Arena::field(sides);
        let plates: Vec<_> = a
            .tiles
            .iter()
            .filter(|t| {
                t.at.z.abs() < 7.0 * k
                    && t.at.z.abs() > 3.5 * k
                    && t.at.y > 4.4
                    && t.at.x.abs() < 7.2 * k
            })
            .map(|t| t.at)
            .collect();
        assert_eq!(plates.len(), 4);
        for plate in plates {
            assert_eq!(a.fracture(plate, 0.17, 4., 0), 1);
        }
        for x in [-16., 0., 16.] {
            assert!(
                a.clear(
                    Vec3::new(x * k, 1., -24. * k),
                    Vec3::new(x * k, 1., 24. * k)
                ),
                "blocked {x}"
            );
        }
        // Crossing over a lost roof is no longer a valid tether.
        assert!(a.ray(Vec3::new(k, 1., 5.55 * k), Vec3::Y, 7.).is_none());
    }
}
