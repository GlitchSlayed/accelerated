use accelerated::{
    arena::Arena,
    sim::{Input, Mode, Runner, flat},
};
use bevy::prelude::*;

// Steer with the same grounded input as a player. Release early at each
// transfer: an instantaneous stop would hide a bad handoff between slopes.
pub fn walk(r: &mut Runner, a: &Arena, goal: Vec3) {
    for _ in 0..720 {
        let to = flat(goal - r.p);
        let speed = flat(r.v).length();
        if to.length() < 0.31 && speed < 0.4 {
            return;
        }
        let wish = if to.length() < 0.2 + speed * speed / 150. {
            Vec3::ZERO
        } else {
            to.normalize_or_zero()
        };
        r.step(
            a,
            Input {
                wish,
                aim: wish,
                ..default()
            },
            Mode::Relay,
            true,
        );
        assert!(r.p.y >= -0.02);
    }
    panic!("missed {goal:?} at {:?}", r.p);
}
