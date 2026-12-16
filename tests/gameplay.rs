use accelerated::{
    arena::{Arena, Kind, R},
    sim::{Input, Match, Mode, Runner, WIN, gate, relay_for},
};
use bevy::prelude::*;

fn still() -> Input {
    Input::default()
}
#[test]
fn core_is_pickup_not_a_thrown_goal() {
    let mut g = Match::new(Mode::Practice);
    g.runners[0].p = Vec3::ZERO;
    g.tick_play(Some(still()));
    assert_eq!(g.ball.holder, Some(0));
    g.tick_play(Some(Input {
        aim: Vec3::NEG_Z,
        pass: true,
        ..still()
    }));
    assert_eq!(g.ball.holder, None);
    assert!(g.ball.vel.z < -25.);
    g.ball.pos = gate(0);
    g.tick_play(Some(still()));
    assert_eq!(g.score, [0, 0]);
    g.runners[0].p = gate(0) - Vec3::Y;
    g.runners[0].regrab = 0.;
    g.tick_play(Some(still()));
    assert_eq!(g.score, [1, 0]);
    for _ in 0..260 {
        g.tick_play(Some(still()));
    }
    assert_eq!(g.ball.holder, None);
    assert_eq!(g.score, [1, 0]);
}
#[test]
fn side_relay_must_be_visited_before_breaching() {
    let mut g = Match::new(Mode::Relay);
    g.score[0] = WIN - 1;
    g.ball.holder = Some(0);
    g.runners[0].p = gate(0) - Vec3::Y;
    g.tick_play(Some(still()));
    assert_eq!(g.winner, None);
    g.runners[0].p = relay_for(-1.) - Vec3::Y * 1.4;
    g.tick_play(Some(still()));
    assert_eq!(g.ball.charged, Some(0));
    g.runners[0].p = gate(0) - Vec3::Y;
    g.tick_play(Some(still()));
    assert_eq!(g.winner, Some(0));
}
#[test]
fn phase_charge_is_lost_on_turnover() {
    let mut g = Match::new(Mode::Relay);
    g.ball.charged = Some(0);
    g.runners[1].p = Vec3::ZERO;
    g.tick_inputs([Some(still()); accelerated::sim::ATHLETES]);
    assert_eq!(g.ball.holder, Some(1));
    assert_eq!(g.ball.charged, None);
}
#[test]
fn wall_run_preserves_height_and_kick_pushes_off() {
    let arena = Arena::new();
    let mut r = Runner::new(0);
    r.p = Vec3::new(18. - R, 2., 9.);
    r.grounded = false;
    r.coyote = 0.;
    r.v = Vec3::NEG_Z * 10.;
    let travel = Input {
        wish: Vec3::NEG_Z,
        ..still()
    };
    for _ in 0..18 {
        r.step(&arena, travel, Mode::Break, false);
    }
    assert!(r.wall_running && r.p.y > 1.8);
    r.step(
        &arena,
        Input {
            jump: true,
            ..travel
        },
        Mode::Break,
        false,
    );
    assert!(r.v.x < -9. && r.v.y > 9.);
}
#[test]
fn grapple_releases_when_the_anchor_breaks() {
    let mut arena = Arena::new();
    let mut r = Runner::new(0);
    let pull = Input {
        aim: Vec3::X,
        grapple: true,
        ..still()
    };
    r.step(&arena, pull, Mode::Break, false);
    let hook = r.hook.expect("anchor");
    let before = r.v;
    assert!(arena.fracture(hook.at, 1.2, 5., 0) > 0);
    r.step(&arena, pull, Mode::Break, false);
    assert!(r.hook.is_none() && r.hook_cd > 0.);
    assert!(before.x > 0. && r.v.x > 0.);
}
#[test]
fn slide_hop_is_a_separate_ruleset() {
    let arena = Arena::new();
    let mut standard = Runner::new(0);
    standard.v = Vec3::NEG_Z * 11.;
    standard.last_jump = 0.4;
    let mut slip = standard;
    let input = Input {
        jump: true,
        slide: true,
        wish: Vec3::NEG_Z,
        ..still()
    };
    standard.step(&arena, input, Mode::Break, false);
    slip.step(&arena, input, Mode::Slipstream, false);
    assert_eq!(standard.chain, 0);
    assert_eq!(slip.chain, 1);
    assert!(slip.v.z < standard.v.z - 4.);
}
#[test]
fn each_structural_class_breaks_and_reprints_without_trapping_players() {
    let a = Arena::new();
    assert_eq!(a.tiles.len(), 136);
    for kind in [
        Kind::Deck,
        Kind::Cover,
        Kind::Rail,
        Kind::Pillar,
        Kind::Canopy,
    ] {
        let mut a = Arena::new();
        let i = a.tiles.iter().position(|t| t.kind == kind).unwrap();
        let p = a.tiles[i].at;
        assert!(a.fracture(p, 0.6, 5., 1) > 0);
        assert!(!a.tiles[i].active() && !a.shards.is_empty());
        let start = a.shards[0].pos;
        a.update(&[p]);
        assert_ne!(a.shards[0].pos, start);
        a.tiles[i].timer = 0.001;
        a.update(&[p]);
        assert!(!a.tiles[i].active());
        for _ in 0..36 {
            a.update(&[]);
        }
        assert!(a.tiles[i].active());
    }
}
#[test]
fn tie_goes_to_overtime() {
    let mut g = Match::new(Mode::Break);
    g.clock = 0.001;
    g.tick_play(Some(still()));
    assert!(g.sudden_death);
    g.runners[0].p = gate(0) - Vec3::Y;
    g.ball.holder = Some(0);
    g.tick_play(Some(still()));
    assert_eq!(g.winner, Some(0));
}
