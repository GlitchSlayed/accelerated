//! The opt-in workload only binds ephemeral loopback sockets on this machine.
use accelerated::{
    format::{MAX_TEAM, Teams},
    network::{Client, Server},
    sim::{ATHLETES, DT, Input, Match, Mode, team},
};
use bevy::prelude::*;
use std::time::{Duration, Instant};

#[test]
fn every_size_has_balanced_unique_spawns_and_scores_at_its_actual_gate() {
    assert!(Teams::new(0).is_none() && Teams::new(65).is_none());
    for n in 1..=MAX_TEAM {
        let teams = Teams::new(n).unwrap();
        let mut g = Match::with_teams(Mode::Break, teams);
        assert_eq!(g.count(), n * 2);
        assert_eq!((0..g.count()).filter(|i| team(*i) == 0).count(), n);
        assert!(!g.active(g.count()));
        for i in 0..g.count() {
            let p = g.runners[i].p;
            assert!(!teams.outside(p));
            assert!(g.arena.ray(p + Vec3::Y, Vec3::NEG_Y, 2.).is_some());
            for (j, other) in g.runners.iter().enumerate().take(i) {
                assert!(other.p.distance(p) > 0.92, "n={n}, slots {i} and {j}");
            }
        }
        let last = g.count() - 1;
        g.ball.holder = Some(last);
        g.runners[last].p = g.gate(1) - Vec3::Y;
        g.tick_inputs([Some(Input::default()); ATHLETES]);
        assert_eq!(g.score, [0, 1], "n={n}");
    }
}

#[test]
#[ignore = "Opt-in 128 client loopback load; use --profile preview --no-default-features"]
fn terminus_loopback() {
    run_loopback(Mode::Slipstream, Teams::new(64).unwrap());
}
#[test]
#[ignore = "Opt-in 128 client Freight Relay loopback"]
fn freight_loopback() {
    run_loopback(Mode::Convoy, Teams::new(64).unwrap());
}
#[test]
#[ignore = "Opt-in 128 client Perihelion loopback"]
fn port_loopback() {
    let teams = Teams::new(64)
        .unwrap()
        .on(accelerated::format::Course::Perihelion)
        .unwrap();
    run_loopback(Mode::Convoy, teams);
}
#[test]
#[ignore = "Local-only six-second samples at each named alternate court's room limit"]
fn alternate_courts_loopback() {
    use accelerated::format::Course;
    for (court, players, playlist) in [
        (Course::Fusebox, 2, Mode::Circuit),
        (Course::Siltglass, 4, Mode::Slipstream),
        (Course::Ravel, 8, Mode::Break),
        (Course::LanternCut, 12, Mode::Relay),
        (Course::BellThroat, 24, Mode::Circuit),
        (Course::Perihelion, 64, Mode::Convoy),
    ] {
        run_loopback(playlist, Teams::new(players).unwrap().on(court).unwrap());
    }
}
fn run_loopback(mode: Mode, size: Teams) {
    let mut server = Server::with_teams("127.0.0.1:0".parse().unwrap(), mode, size).unwrap();
    let invite = server.invite();
    assert!(invite.address.ip().is_loopback());
    let mut clients: Vec<_> = (0..size.slots())
        .map(|_| (Client::connect(&invite).unwrap(), Match::new(Mode::Break)))
        .collect();
    let ticks = 720u32;
    let start = Instant::now();
    let mut samples = Vec::new();
    let mut steps_over_budget = 0;
    let mut previous = [None; ATHLETES];
    let mut distances: [Vec<f32>; 2] = [Vec::new(), Vec::new()];
    let mut unavailable = 0;
    let mut measured = 0;
    for t in 1..=ticks {
        for (i, (peer, g)) in clients.iter_mut().enumerate() {
            let aim = Vec3::Z * if i % 2 == 0 { -1. } else { 1. };
            peer.step(
                g,
                Input {
                    aim,
                    wish: aim,
                    jump: (t + i as u32).is_multiple_of(157),
                    dash: t == 65,
                    strike: t == 335,
                    ..default()
                },
            )
            .unwrap();
        }
        let before = Instant::now();
        server.step().unwrap();
        let elapsed = before.elapsed();
        samples.push(elapsed.as_micros());
        steps_over_budget += usize::from(elapsed.as_secs_f32() > DT);
        for (peer, g) in &mut clients {
            peer.poll(g).unwrap();
        }
        // Observe up to eight participants at each 30 Hz boundary against
        // the host position one interpolation interval ago. Timed separately
        // from server.step(). This is presentation error, not transit time.
        if t.is_multiple_of(4) {
            if t > 64 && server.game.countdown == 0. {
                for (client, view) in clients.iter().step_by(size.slots().div_ceil(8)) {
                    let Some(me) = client.slot else { continue };
                    let Some(eye): Option<Vec3> = previous[me] else {
                        continue;
                    };
                    for (i, p) in previous.iter().copied().enumerate().take(size.slots()) {
                        let Some(at) = p else { continue };
                        if i == me || !server.game.active(i) {
                            continue;
                        }
                        measured += 1;
                        if !view.active(i) {
                            unavailable += 1;
                            continue;
                        }
                        let bucket = usize::from(eye.distance_squared(at) > 21. * 21.);
                        let error = at.distance(view.runners[i].p);
                        assert!(error.is_finite());
                        distances[bucket].push(error);
                    }
                }
            }
            previous = std::array::from_fn(|i| {
                (server.game.active(i) && server.game.countdown == 0.)
                    .then_some(server.game.runners[i].p)
            });
        }
        let deadline = start + Duration::from_secs_f64(t as f64 / 120.);
        std::thread::sleep(deadline.saturating_duration_since(Instant::now()));
    }
    let seconds = start.elapsed().as_secs_f64();
    let low = clients.iter().map(|(p, _)| p.snapshots).min().unwrap();
    let gaps: u64 = clients.iter().map(|(p, _)| p.missing).sum();
    let ack = clients.iter().map(|(p, _)| p.ack).min().unwrap();
    samples.sort_unstable();
    let pct = |x: usize| samples[(samples.len() - 1) * x / 100];
    println!(
        "course={:?} clients={} ticks={ticks} wall_s={seconds:.3} p50_us={} p95_us={} p99_us={} max_us={} over_8ms={steps_over_budget} bytes={} peer_kbps={:.1} max_packet={} min_snapshots={low} total_gaps={gaps} min_ack={ack}",
        size.course(),
        server.players(),
        pct(50),
        pct(95),
        pct(99),
        pct(100),
        server.bytes_sent,
        server.bytes_sent as f64 * 8. / seconds / (size.slots() as f64 * 1000.),
        server.peak_datagram
    );
    for (range, mut errors) in ["close", "far"].into_iter().zip(distances) {
        if errors.is_empty() {
            continue;
        }
        errors.sort_unstable_by(f32::total_cmp);
        let pct = |x: usize| errors[(errors.len() - 1) * x / 100];
        println!(
            "visual range={range} n={} median_m={:.4} p95_m={:.4} p99_m={:.4} max_m={:.4} unavailable={unavailable}/{measured}",
            errors.len(),
            pct(50),
            pct(95),
            pct(99),
            pct(100)
        );
    }
    assert_eq!(server.players(), size.slots());
    assert!(server.peak_datagram <= 1200 && low >= 170 && ack > 700);
    let mask = clients
        .iter()
        .fold(0u128, |bits, (p, _)| bits | (1u128 << p.slot.unwrap()));
    let expected = u128::MAX >> (128 - size.slots());
    assert_eq!(mask, expected);
    for (peer, g) in &clients {
        assert_eq!(peer.peers, expected);
        assert_eq!(g.count(), size.slots());
        assert_eq!(g.teams, size);
        assert_eq!(g.mode, mode);
        if mode == Mode::Convoy {
            let me = peer.slot.unwrap();
            assert_eq!(g.runners[me].ride, server.game.runners[me].ride);
        }
        assert_eq!(g.score, server.game.score);
        assert_eq!(g.arena.broken, server.game.arena.broken);
    }
}
