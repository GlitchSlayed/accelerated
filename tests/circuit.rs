use accelerated::{
    format::Teams,
    network::{Client, Server},
    sim::{ATHLETES, Input, Match, Mode, Rig, Runner},
};
use bevy::prelude::*;
fn duel(rig: Rig) -> Match {
    let mut g = Match::with_teams(Mode::Circuit, Teams::new(1).unwrap());
    g.runners[0].rig = rig;
    g.runners[0].p = Vec3::new(0., 0.02, 9.);
    g.runners[1].p = Vec3::new(0., 0.02, 6.);
    g.runners[1].guard = 0.;
    g
}
fn tick(g: &mut Match, input: Input) {
    let mut controls = [Some(Input::default()); ATHLETES];
    controls[0] = Some(input);
    g.tick_inputs(controls);
}
fn fire() -> Input {
    Input {
        strike: true,
        aim: Vec3::NEG_Z,
        ..default()
    }
}
#[test]
fn sporting_rules_exclude_circuit_and_possession_overrides_trigger() {
    let mut r = Runner::new(0);
    r.select(
        Input {
            slot: 6,
            ..default()
        },
        Mode::Break,
        false,
    );
    assert_eq!(r.rig, Rig::Pulse);
    let mut g = duel(Rig::Glint);
    g.ball.holder = Some(0);
    tick(&mut g, fire());
    assert_ne!(g.ball.holder, Some(0));
    assert_eq!(g.runners[0].rhythm.sequence, 0);
    assert_eq!(g.runners[1].shield, 1.);
}
#[test]
fn glint_gates_automatic_fire_and_damage_waits_before_recovering() {
    let mut g = duel(Rig::Glint);
    for _ in 0..21 {
        tick(
            &mut g,
            Input {
                trigger: true,
                ..default()
            },
        );
    }
    assert_eq!(g.runners[0].rhythm.sequence, 3);
    let depleted = g.runners[1].shield;
    assert!(depleted < 0.62 && depleted > 0.51);
    for _ in 0..230 {
        tick(&mut g, Input::default());
    }
    assert_eq!(depleted, g.runners[1].shield);
    for _ in 0..140 {
        tick(&mut g, Input::default());
    }
    assert!(g.runners[1].shield > depleted);
}
#[test]
fn chorus_commits_to_exactly_three_beats_per_edge() {
    let mut g = duel(Rig::Chorus);
    tick(&mut g, fire());
    for _ in 0..90 {
        tick(
            &mut g,
            Input {
                trigger: true,
                ..default()
            },
        );
    }
    assert_eq!(g.runners[0].rhythm.sequence, 3);
    assert_eq!(g.runners[0].rhythm.confirm, 3);
}
#[test]
fn aureole_does_not_tag_through_intact_cover() {
    let mut g = duel(Rig::Aureole);
    let x = 10. * g.teams.scale();
    let z = 12. * g.teams.scale();
    g.runners[0].p = Vec3::new(x, 0.02, z + 4.);
    g.runners[1].p = Vec3::new(x, 0.02, z - 4.);
    tick(&mut g, fire());
    for _ in 0..23 {
        tick(&mut g, Input::default());
    }
    assert_eq!(g.runners[0].rhythm.sequence, 1);
    assert_eq!(g.runners[1].shield, 1.);
    assert!(g.ribbons[0].end.z > z);
}
#[test]
fn nocturne_has_a_telegraph_escape_window_and_recovery() {
    let mut g = duel(Rig::Nocturne);
    tick(&mut g, fire());
    for _ in 0..31 {
        tick(
            &mut g,
            Input {
                switch: true,
                ..default()
            },
        );
    }
    assert_eq!(g.runners[0].rig, Rig::Nocturne);
    assert_eq!(g.runners[0].rhythm.wind, 1);
    assert_eq!(g.runners[1].shield, 1.);
    tick(&mut g, Input::default());
    assert_eq!(g.stats[0].tags, 1);
    assert!(g.runners[0].strike_cd > 0.68);
    let mut escaped = duel(Rig::Nocturne);
    tick(&mut escaped, fire());
    escaped.runners[1].p.x = 5.;
    for _ in 0..35 {
        tick(&mut escaped, Input::default());
    }
    assert_eq!(escaped.stats[0].tags, 0);
}
#[test]
fn remote_cannot_pick_a_circuit_kit_in_standard_rooms() {
    for mode in [Mode::Break, Mode::Circuit] {
        let mut s =
            Server::with_teams("127.0.0.1:0".parse().unwrap(), mode, Teams::new(1).unwrap())
                .unwrap();
        let mut a = Client::connect(&s.invite()).unwrap();
        let mut b = Client::connect(&s.invite()).unwrap();
        let mut x = Match::new(Mode::Break);
        let mut y = Match::new(Mode::Break);
        for t in 0..48 {
            a.step(
                &mut x,
                Input {
                    slot: 6,
                    strike: t == 32,
                    ..default()
                },
            )
            .unwrap();
            b.step(&mut y, Input::default()).unwrap();
            s.step().unwrap();
            a.poll(&mut x).unwrap();
            b.poll(&mut y).unwrap();
        }
        let expected = if mode == Mode::Break {
            Rig::Pulse
        } else {
            Rig::Nocturne
        };
        assert_eq!(s.game.runners[0].rig, expected);
        assert_eq!(y.runners[0].rig, expected);
        assert_eq!(s.game.runners[0].rhythm.wind, y.runners[0].rhythm.wind);
    }
}

#[test]
fn a_broken_shield_leaves_health_then_recharges_without_healing() {
    let mut g = duel(Rig::Glint);
    for _ in 0..72 {
        tick(
            &mut g,
            Input {
                trigger: true,
                ..default()
            },
        );
    }
    let p = g.runners[1];
    assert_eq!(p.shield, 0.);
    assert!(
        (p.health - 0.6).abs() < 0.002,
        "eight hits leave 18 of 30 health: {p:?}"
    );
    assert_eq!(g.stats[0].tags, 0);
    assert!(g.active(1));
    for _ in 0..720 {
        tick(&mut g, Input::default());
    }
    assert_eq!(g.runners[1].shield, 1.);
    assert_eq!(g.runners[1].health, p.health);
}
#[test]
fn shears_keep_the_two_contact_tag_and_reprinting_restores_both_layers() {
    for mode in [Mode::Break, Mode::Relay, Mode::Slipstream, Mode::Circuit] {
        let mut g = duel(Rig::Shear);
        g.mode = mode;
        for _ in 0..2 {
            g.runners[0].p = Vec3::new(0., 0.02, 9.);
            g.runners[1].p = Vec3::new(0., 0.02, 6.);
            g.runners[0].strike_cd = 0.;
            tick(&mut g, fire());
        }
        assert_eq!(g.stats[0].tags, 1, "{mode:?}");
        assert_eq!(g.runners[1].health, 0.);
        assert!(g.runners[1].down > 0.);
        for _ in 0..290 {
            tick(&mut g, Input::default());
        }
        assert!(g.active(1));
        assert_eq!(g.runners[1].health, 1.);
        assert_eq!(g.runners[1].shield, 1.);
    }
    let mut solo = Match::new(Mode::Practice);
    solo.runners[0].p.y = -100.;
    tick(&mut solo, Input::default());
    assert_eq!(solo.runners[0].health, 0.);
    for _ in 0..64 {
        tick(&mut solo, Input::default());
    }
    assert_eq!(solo.runners[0].shield, 1.);
    assert_eq!(solo.runners[0].health, 1.);
}
#[test]
fn two_clients_reconcile_both_layers_from_the_host() {
    let mut s = Server::with_teams(
        "127.0.0.1:0".parse().unwrap(),
        Mode::Circuit,
        Teams::new(1).unwrap(),
    )
    .unwrap();
    let mut a = Client::connect(&s.invite()).unwrap();
    let mut b = Client::connect(&s.invite()).unwrap();
    let mut x = Match::new(Mode::Break);
    let mut y = Match::new(Mode::Break);
    for t in 0..64 {
        if t == 28 {
            s.game.runners[0].shield = 0.;
            s.game.runners[0].recover = 2.;
            s.game.runners[0].health = 0.6;
            s.game.runners[1].shield = 0.4;
            s.game.runners[1].recover = 1.9;
            s.game.runners[1].health = 0.2;
        }
        a.step(&mut x, Input::default()).unwrap();
        b.step(&mut y, Input::default()).unwrap();
        s.step().unwrap();
        a.poll(&mut x).unwrap();
        b.poll(&mut y).unwrap();
    }
    for g in [&x, &y] {
        for i in 0..2 {
            let host = s.game.runners[i];
            let client = g.runners[i];
            assert!((host.shield - client.shield).abs() < 0.003);
            assert!((host.health - client.health).abs() < 0.003);
            assert!(client.health < 0.65);
        }
    }
}

#[test]
fn pulse_resolves_once_at_floor_contact_in_every_team_playlist() {
    use accelerated::circuit::{PULSE_AT, PULSE_CONTACT_TICKS, PULSE_RADIUS, PULSE_SWING};
    for mode in [Mode::Break, Mode::Relay, Mode::Slipstream, Mode::Circuit] {
        let mut g = duel(Rig::Pulse);
        g.mode = mode;
        tick(&mut g, fire());
        assert_eq!(g.runners[0].rhythm.wind, PULSE_CONTACT_TICKS);
        assert_eq!(g.runners[0].swing, PULSE_SWING);
        for t in 1..PULSE_CONTACT_TICKS {
            tick(
                &mut g,
                Input {
                    switch: true,
                    ..default()
                },
            );
            assert_eq!(g.runners[0].rig, Rig::Pulse);
            assert_eq!(g.runners[0].rhythm.wind, PULSE_CONTACT_TICKS - t);
            assert_eq!(g.runners[1].shield, 1.);
            assert!(g.impacts.is_empty());
            assert_eq!(g.shake, 0.);
            assert_eq!(g.runners[1].v.z, 0.);
        }
        tick(&mut g, Input::default());
        assert_eq!(g.runners[0].rhythm.wind, 0);
        assert_eq!(g.runners[0].swing, PULSE_SWING - PULSE_AT);
        assert!((g.runners[0].strike_cd - (1.02 - PULSE_AT)).abs() < 1e-5);
        assert_eq!(g.runners[1].shield, 0.25);
        assert!(g.runners[1].v.z < -10.);
        assert_eq!(g.impacts.len(), 1);
        assert_eq!(g.impacts[0].radius, PULSE_RADIUS);
        assert_eq!(g.impacts[0].t, 0.);
        for _ in 0..20 {
            tick(&mut g, fire());
        }
        assert_eq!(g.runners[0].rhythm.sequence, 1);
        assert_eq!(g.impacts.len(), 1);
    }
}

#[test]
fn unfinished_slam_is_canceled_by_tag_possession_or_round_reset() {
    use accelerated::sim::DT;
    for cause in 0..3 {
        let mut g = duel(Rig::Pulse);
        tick(&mut g, fire());
        assert!(g.runners[0].rhythm.wind > 0);
        match cause {
            0 => g.runners[0].p.y = -10.,
            1 => g.ball.holder = Some(0),
            _ => g.countdown = DT,
        }
        for _ in 0..34 {
            tick(&mut g, Input::default());
            assert_eq!(g.runners[0].rhythm.wind, 0);
            assert_eq!(g.runners[0].swing, 0.);
            assert!(g.impacts.is_empty());
        }
        assert_eq!(g.runners[1].shield, 1.);
        assert_eq!(g.runners[0].rhythm.sequence, 0);
    }
}

#[test]
fn two_clients_receive_wind_then_one_authoritative_deck_burst() {
    use accelerated::circuit::{PULSE_CONTACT_TICKS, PULSE_RADIUS};
    let mut s = Server::with_teams(
        "127.0.0.1:0".parse().unwrap(),
        Mode::Break,
        Teams::new(1).unwrap(),
    )
    .unwrap();
    let mut a = Client::connect(&s.invite()).unwrap();
    let mut b = Client::connect(&s.invite()).unwrap();
    let mut x = Match::new(Mode::Break);
    let mut y = Match::new(Mode::Break);
    let mut first = None;
    let mut seen = [false; 2];
    let mut got = [false; 2];
    let mut hit_count = 0;
    for t in 0..96 {
        if t == 24 {
            s.game.runners[0].p = Vec3::new(0., 0.02, 9.);
            s.game.runners[1].p = Vec3::new(0., 0.02, 6.);
            s.game.runners[1].guard = 0.;
        }
        a.step(&mut x, if t == 32 { fire() } else { Input::default() })
            .unwrap();
        b.step(&mut y, Input::default()).unwrap();
        s.step().unwrap();
        a.poll(&mut x).unwrap();
        b.poll(&mut y).unwrap();
        if s.game.runners[0].rhythm.wind == PULSE_CONTACT_TICKS {
            first = Some(s.game.tick);
        }
        if s.game
            .impacts
            .iter()
            .any(|p| p.t == 0. && p.radius == PULSE_RADIUS)
        {
            hit_count += 1;
            assert_eq!(s.game.tick - first.unwrap(), PULSE_CONTACT_TICKS as u64);
        }
        for (j, frame) in [&x, &y].iter().enumerate() {
            seen[j] |= frame.runners[0].rhythm.wind > 0;
            if frame
                .impacts
                .iter()
                .any(|b| (b.radius - PULSE_RADIUS).abs() < 0.001)
            {
                assert!(seen[j]);
                assert_eq!(hit_count, 1);
                assert!((frame.runners[1].shield - 0.25).abs() < 0.003);
                got[j] = true;
            }
        }
    }
    assert_eq!(hit_count, 1);
    assert_eq!(got, [true, true]);
    assert_eq!(x.runners[0].rhythm.sequence, 1);
}

#[test]
fn switching_after_contact_drops_the_old_visual_clock_only() {
    use accelerated::circuit::PULSE_CONTACT_TICKS;
    let mut g = duel(Rig::Pulse);
    tick(&mut g, fire());
    for _ in 0..PULSE_CONTACT_TICKS {
        tick(&mut g, Input::default());
    }
    assert!(g.runners[0].swing > 0.);
    let cooldown = g.runners[0].strike_cd;
    tick(
        &mut g,
        Input {
            switch: true,
            ..default()
        },
    );
    assert_eq!(g.runners[0].swing, 0.);
    assert_eq!(g.runners[0].rig, Rig::Shear);
    assert!((g.runners[0].strike_cd - (cooldown - accelerated::sim::DT)).abs() < 0.00001);
    assert_eq!(g.impacts.len(), 1);
}
