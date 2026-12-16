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
