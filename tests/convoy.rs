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
