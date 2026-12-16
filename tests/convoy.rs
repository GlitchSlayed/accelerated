use accelerated::{
    convoy::{Drive, FLEET},
    format::Teams,
    network::{Client, Server},
    sim::{ATHLETES, Input, Match, Mode, Rig},
};
use bevy::prelude::*;
fn yard(size: usize) -> Match {
    Match::with_teams(Mode::Convoy, Teams::new(size).unwrap())
}
fn tick(g: &mut Match, i: Input) {
    let mut controls = [Some(Input::default()); ATHLETES];
    controls[0] = Some(i);
    g.tick_inputs(controls);
}
#[test]
fn every_frame_can_be_selected_and_driven_and_only_at_a_bay() {
    for (index, f) in FLEET.iter().enumerate() {
        let mut g = yard(1);
        let p = g.runners[0].p;
        assert!(!f.maker.is_empty() && !f.story.is_empty());
        tick(
            &mut g,
            Input {
                slot: index as u8 + 1,
                ..default()
            },
        );
        assert_eq!(g.runners[0].ride.frame as usize, index);
        assert_eq!(g.runners[0].rig, f.rig);
        for _ in 0..100 {
            tick(
                &mut g,
                Input {
                    wish: Vec3::NEG_Z,
                    aim: Vec3::NEG_Z,
                    jump: f.drive == Drive::Air,
                    ..default()
                },
            );
        }
        assert!(
            g.runners[0].p.z < p.z - 6.,
            "No forward movement: {}",
            f.name
        );
        if f.drive == Drive::Air {
            assert!(g.runners[0].p.y > 4.);
        }
        tick(
            &mut g,
            Input {
                switch: true,
                ..default()
            },
        );
        assert_eq!(g.runners[0].ride.frame as usize, index);
    }
}
#[test]
fn passenger_cannot_board_opponents_and_can_leave() {
    let mut g = yard(2);
    g.runners[1].ride.frame = 1;
    g.runners[1].p = g.runners[0].p + Vec3::X;
    let board = Input {
        grapple: true,
        ..default()
    };
    tick(&mut g, board);
    assert!(g.runners[0].ride.driver.is_none());
    g.runners[2].p = g.runners[0].p + 2. * Vec3::X;
    tick(&mut g, board);
    assert_eq!(g.runners[0].ride.driver, Some(2));
    assert_eq!(g.runners[0].rig, Rig::Chorus);
    tick(&mut g, Input::default());
    assert!(g.runners[0].ride.driver.is_none());
    assert_eq!(g.runners[0].rig, Rig::Glint);
}
#[test]
fn repair_is_tied_to_service_cooldown() {
    let mut g = yard(2);
    g.runners[2].p = g.runners[0].p + Vec3::X * 2.;
    g.runners[2].shield = 0.25;
    g.runners[2].ride.detach(0.25);
    assert_eq!(g.runners[2].ride.lost, 7);
    let service = Input {
        slot: 10,
        focus: true,
        ..default()
    };
    tick(&mut g, service);
    assert_eq!(g.runners[2].ride.lost, 3);
    assert!(g.runners[2].shield > 0.5);
    tick(&mut g, service);
    assert_eq!(g.runners[2].ride.lost, 3);
}
#[test]
fn freight_has_a_larger_course_and_uses_the_relay() {
    let mut g = yard(1);
    assert!(g.field().scale() > Teams::default().scale());
    g.ball.holder = Some(0);
    g.runners[0].p = g.gate(0) - Vec3::Y;
    tick(&mut g, Input::default());
    assert_eq!(g.score, [0, 0]);
    g.runners[0].p = g.relay(1.) - 1.3 * Vec3::Y;
    tick(&mut g, Input::default());
    assert_eq!(g.ball.charged, Some(0));
    g.runners[0].p = g.gate(0) - Vec3::Y;
    tick(&mut g, Input::default());
    assert_eq!(g.score, [1, 0]);
}
#[test]
fn both_clients_receive_the_server_frame_and_damage() {
    let mut s = Server::with_teams(
        "127.0.0.1:0".parse().unwrap(),
        Mode::Convoy,
        Teams::new(2).unwrap(),
    )
    .unwrap();
    let mut a = Client::connect(&s.invite()).unwrap();
    let mut b = Client::connect(&s.invite()).unwrap();
    let mut x = Match::new(Mode::Break);
    let mut y = Match::new(Mode::Break);
    for tick in 0..24 {
        a.step(
            &mut x,
            Input {
                slot: 8,
                ..default()
            },
        )
        .unwrap();
        b.step(&mut y, Input::default()).unwrap();
        if tick == 11 {
            s.game.runners[0].ride.detach(0.19);
        }
        s.step().unwrap();
        a.poll(&mut x).unwrap();
        b.poll(&mut y).unwrap();
    }
    assert_eq!(x.runners[0].ride.frame, 7);
    assert_eq!(x.runners[0].ride.lost, 7);
    assert_eq!(x.runners[0].ride, y.runners[0].ride);
    assert_eq!(s.game.runners[0].ride, y.runners[0].ride);
}

#[test]
fn pending_actions_cannot_cross_driver_boundaries() {
    let mut g = yard(2);
    g.runners[0].ride.frame = 4;
    g.runners[0].rig = Rig::Pulse;
    g.runners[2].p = g.runners[0].p + Vec3::X * 2.;
    tick(
        &mut g,
        Input {
            strike: true,
            ..default()
        },
    );
    assert!(g.runners[0].rhythm.wind > 0);
    tick(
        &mut g,
        Input {
            slot: 8,
            grapple: true,
            ..default()
        },
    );
    assert_eq!(g.runners[0].ride.frame, 4);
    assert_eq!(g.runners[0].ride.driver, None);
    assert!(g.runners[0].rhythm.wind > 0);
}
#[test]
fn seated_riders_follow_motion_and_block_vehicle_swaps_until_exit() {
    let mut g = yard(2);
    g.runners[2].p = g.runners[0].p + Vec3::X * 2.;
    let mut actions = [Some(Input::default()); ATHLETES];
    actions[0] = Some(Input {
        grapple: true,
        ..default()
    });
    actions[2] = Some(Input {
        slot: 1,
        aim: Vec3::NEG_Z,
        wish: Vec3::NEG_Z,
        ..default()
    });
    for _ in 0..48 {
        g.tick_inputs(actions);
        assert_eq!(g.runners[2].ride.frame, 1);
        assert_eq!(g.runners[0].ride.driver, Some(2));
        let seat = g.runners[2].p + Vec3::new(0., 0.96, 0.49);
        assert!(g.runners[0].p.distance(seat) < 0.0001);
    }
}
#[test]
#[ignore = "run explicitly for the full bot route audit"]
fn measure_freight_routes() {
    for teams in [3, 8, 16, 32, 64] {
        let mut g = yard(teams);
        let mut catches = 0;
        let mut charges = 0;
        let mut held = 0i32;
        let mut duration = 0;
        let mut runs = 0;
        let mut best = 0.;
        let mut last = 0;
        for _ in 0..315 * 120 {
            let prev = g.ball.holder;
            let ready = g.ball.charged;
            g.tick_play(None);
            if let Some(i) = g.ball.holder {
                if prev != Some(i) {
                    catches += 1;
                    duration = 0;
                }
                if ready.is_none() && g.ball.charged.is_some() {
                    charges += 1;
                }
                if g.ball.charged.is_some() {
                    let progress = g.runners[i].p.z.abs() / g.field().scale();
                    if progress > best {
                        best = progress
                    }
                    runs += 1;
                }
                held += 1;
                duration += 1;
                last = last.max(duration);
            }
            if g.winner.is_some() {
                break;
            }
        }
        println!(
            "Freight {teams}v{teams}: score={:?} catches={catches} charged={charges} held={held}/{} charged_ticks={runs} longest={last} max_z={best:.1}",
            g.score, g.tick
        );
        assert!(g.tick > 0 && held > 0);
    }
}

#[test]
fn live_contacts_detach_modules_without_converting_shield_into_health() {
    let mut g = yard(1);
    g.runners[1].p = g.runners[0].p + Vec3::NEG_Z * 6.;
    g.runners[1].guard = 0.;
    g.runners[1].shield = 0.041;
    g.runners[1].health = 0.82;
    tick(
        &mut g,
        Input {
            aim: Vec3::NEG_Z,
            strike: true,
            ..default()
        },
    );
    let r = g.runners[1];
    assert_eq!(r.shield, 0.);
    assert_eq!(r.ride.lost, 0b1111);
    assert!(r.health < 0.82 && r.health > 0.);
    for _ in 0..730 {
        tick(&mut g, Input::default());
    }
    assert_eq!(g.runners[1].shield, 1.);
    assert_eq!(g.runners[1].health, r.health);
    assert_eq!(g.runners[1].ride.lost, 0b1111);
}

#[test]
fn carrier_routes_do_not_require_a_missing_piece_of_floor() {
    let mut g = yard(3);
    let start = g.runners[0].p;
    let ahead = start + Vec3::X * 0.7 + Vec3::NEG_Z * 6.25;
    let tile = g.arena.ray(ahead + Vec3::Y, Vec3::NEG_Y, 2.).unwrap().0;
    g.arena.tiles[tile].timer = 8.;
    g.runners[0].v = Vec3::NEG_Z * 16.;
    g.ball.holder = Some(0);
    g.ball.charged = Some(0);
    let next = g.autopilot(0).wish;
    assert!(next.is_finite() && next.x.abs() > 0.1, "{next}");
}

fn crossing(g: &mut Match, height: f32) {
    for (i, x) in [(0, -1.), (1, 1.)] {
        let r = &mut g.runners[i];
        r.p = Vec3::new(x * 0.97, 0.02 + if i == 1 { height } else { 0. }, -5.);
        r.v = -Vec3::X * x * 18.;
        r.aim = -Vec3::X * x;
    }
}

#[test]
fn freight_contacts_separate_without_taking_health_or_detaching_modules() {
    let mut g = yard(1);
    crossing(&mut g, 0.);
    tick(&mut g, Input::default());
    let a = g.runners[0];
    let b = g.runners[1];
    assert!(b.p.x - a.p.x >= 1.759, "{} vs {}", a.p, b.p);
    assert!(a.v.x < 0. && b.v.x > 0.);
    assert!((a.v.x + b.v.x).abs() < 0.001);
    for r in [a, b] {
        assert_eq!(r.ride.lost, 0);
        assert_eq!(r.health, 1.);
        assert_eq!(r.shield, 1.);
    }
    assert!(
        g.impacts
            .iter()
            .any(|b| b.radius == accelerated::convoy::SCRAPE_RADIUS)
    );
}

#[test]
fn a_heavier_frame_gives_less_ground_and_an_overflight_stays_free() {
    let mut g = yard(1);
    crossing(&mut g, 0.);
    g.runners[0].ride.frame = 4;
    tick(&mut g, Input::default());
    assert!(g.runners[0].v.x > 0. && g.runners[1].v.x > g.runners[0].v.x);
    let mut g = yard(1);
    crossing(&mut g, 3.);
    g.runners[1].ride.frame = 6;
    for _ in 0..10 {
        tick(&mut g, Input::default());
    }
    assert!(g.runners[1].p.x < 0. && g.runners[0].p.x > 0.);
    assert!(g.runners[1].p.y > 2.);
}

#[test]
fn no_spawn_row_needs_an_initial_contact_correction() {
    for n in 1..=64 {
        let mut g = yard(n);
        let before = g.runners;
        tick(&mut g, Input::default());
        for (i, r) in before.iter().take(g.count()).enumerate() {
            let d = g.runners[i].p - r.p;
            assert!(d.x.abs() + d.z.abs() < 0.0001, "size {n} seat {i}: {d}");
        }
    }
}

#[test]
fn a_wall_side_passenger_gets_a_clear_exit_not_a_second_overlapping_hull() {
    let mut g = yard(2);
    let boundary = g.field().scale() * accelerated::sim::HALF_X;
    let dock = Vec3::new(boundary - 1., 0.02, 8.);
    g.runners[0].p = dock - Vec3::X * 2.;
    g.runners[2].p = dock;
    g.runners[2].aim = Vec3::NEG_Z;
    tick(
        &mut g,
        Input {
            grapple: true,
            ..default()
        },
    );
    assert_eq!(g.runners[0].ride.driver, Some(2));
    tick(&mut g, Input::default());
    assert_eq!(g.runners[0].ride.driver, None);
    assert!(g.runners[0].p.x < boundary - 2.7);
    assert!(g.runners[0].p.distance(g.runners[2].p) > 2.);
    let h = Vec3::new(0.88, 0.60, 0.97);
    assert!(
        !g.arena
            .tiles
            .iter()
            .any(|t| t.active() && t.overlaps(g.runners[0].p + Vec3::Y * h.y, h))
    );
}

#[test]
fn two_clients_converge_on_the_authoritative_crossing() {
    let mut server = Server::with_teams(
        "127.0.0.1:0".parse().unwrap(),
        Mode::Convoy,
        Teams::new(1).unwrap(),
    )
    .unwrap();
    let mut clients = [0, 1].map(|_| {
        (
            Client::connect(&server.invite()).unwrap(),
            Match::new(Mode::Break),
        )
    });
    for step in 0..60 {
        for (c, g) in &mut clients {
            c.step(g, Input::default()).unwrap();
        }
        if step == 19 {
            crossing(&mut server.game, 0.);
        }
        server.step().unwrap();
        for (c, g) in &mut clients {
            c.poll(g).unwrap();
        }
    }
    assert!(server.game.runners[0].p.x < -0.87 && server.game.runners[1].p.x > 0.87);
    for (_, g) in clients {
        for j in 0..2 {
            assert!(g.runners[j].p.distance(server.game.runners[j].p) < 0.12);
            assert_eq!(g.runners[j].ride, server.game.runners[j].ride);
        }
    }
}

#[test]
fn a_boxed_in_rider_leaves_only_when_a_real_exit_opens() {
    let mut g = yard(3);
    let p = Vec3::new(0., 0.02, 9.);
    g.runners[2].p = p;
    g.runners[2].aim = Vec3::NEG_Z;
    g.runners[0].p = p + Vec3::X * 2.19;
    for (j, dir) in [
        (1, Vec3::X),
        (3, Vec3::NEG_X),
        (4, Vec3::Z),
        (5, Vec3::NEG_Z),
    ] {
        g.runners[j].p = p + dir * 2.19;
    }
    tick(
        &mut g,
        Input {
            grapple: true,
            ..default()
        },
    );
    assert_eq!(g.runners[0].ride.driver, Some(2));
    tick(&mut g, Input::default());
    assert_eq!(g.runners[0].ride.driver, Some(2));
    g.runners[1].p = p + Vec3::X * 7.;
    tick(&mut g, Input::default());
    assert_eq!(g.runners[0].ride.driver, None);
    assert!(g.runners[0].p.x > 2.);
}
