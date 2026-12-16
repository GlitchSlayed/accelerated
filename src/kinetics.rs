//! Cosmetic upper-body animation. Nothing here writes to an athlete or camera.
#[cfg(test)]
use crate::art;
use crate::{game::Session, geo::v};
use accelerated::{
    circuit::{PULSE_AT, PULSE_SWING},
    sim::{DT, Rig, Runner},
};
use bevy::prelude::*;

#[derive(Default)]
pub struct Animator {
    velocity: Vec3,
    grounded: bool,
    mount: Option<Rig>,
    lag: Spring,
    zoom: f32,
}

#[derive(Default, Clone, Copy)]
struct Spring {
    offset: Vec3,
    speed: Vec3,
}
impl Spring {
    // Exact critically damped solution; no Euler instability at low frame rates.
    fn follow(&mut self, target: Vec3, dt: f32) {
        let rate = 21.;
        let delta = self.offset - target;
        let k = self.speed + rate * delta;
        let e = (-rate * dt).exp();
        self.offset = target + (delta + dt * k) * e;
        self.speed = (self.speed - rate * dt * k) * e;
    }
}

fn ease(t: f32, a: f32, b: f32) -> f32 {
    let s = ((t - a) / (b - a)).clamp(0., 1.);
    s * s * (3. - 2. * s)
}

// Preload, cross, follow-through and return are overlapping visual envelopes.
// The authoritative impulse is never held up waiting for presentation.
pub(crate) fn travel(rig: Rig, time_left: f32, subtick: f32, comfort: bool) -> (f32, f32) {
    if time_left <= 0. || rig.emitter() {
        return (0., 0.);
    }
    let span = match rig {
        Rig::Pulse => PULSE_SWING,
        Rig::Nocturne => 0.31,
        _ => 0.28,
    };
    let t = (1. - (time_left - subtick) / span).clamp(0., 1.);
    if rig == Rig::Pulse {
        let contact = PULSE_AT / PULSE_SWING;
        let lift = ease(t, 0., 0.099) - ease(t, 0.115, contact);
        let sweep = ease(t, 0.109, contact) - ease(t, 0.402, 1.);
        // A negative first channel lifts the hands. The second travels down
        // late and fast, then dwells at the bottom as the suit absorbs it.
        return (if comfort { 0. } else { -lift }, sweep);
    }
    let thrust = ease(t, 0.09, 0.402) - ease(t, 0.424, 0.908);
    if comfort {
        return (thrust * 0.66, 0.);
    }
    let preload = ease(t, 0., 0.096) - ease(t, 0.096, 0.243);
    let return_lip = ease(t, 0.77, 0.9) - ease(t, 0.9, 1.);
    let carry = ease(t, 0.282, 0.561) - ease(t, 0.561, 0.952);
    (thrust - preload * 0.145 - return_lip * 0.06, carry)
}

impl Animator {
    pub fn sample(
        &mut self,
        s: &Session,
        r: Runner,
        carrying: bool,
        active: bool,
        dt: f32,
    ) -> ViewHands {
        let sub = s.subtick();
        let (swing, _) = travel(r.rig, r.swing, sub, !s.smoothing);
        let vlocal = s.camera.rotation.inverse() * r.v;
        let zoom = if r.rhythm.focus { 1. } else { 0. };
        if !active || !s.smoothing || self.mount != Some(r.rig) {
            self.mount = active.then_some(r.rig);
            self.velocity = vlocal;
            self.grounded = r.grounded;
            self.lag = Spring::default();
            self.zoom = zoom;
        }
        if active && s.smoothing {
            let impulse = (self.velocity - vlocal).clamp_length_max(23.);
            self.lag.speed += (impulse * v(0.018, 0.019, 0.024)).clamp_length_max(0.43);
            if r.grounded && !self.grounded {
                self.lag.speed.y -= (-self.velocity.y * 0.044).clamp(0., 0.88);
            }
            let goal = v(-vlocal.x * 0.0016, -vlocal.y * 0.0012, vlocal.z * 0.00071)
                + v(0., -0.011 * (s.bob * 2.).sin(), 0.004 * s.bob.cos()) * s.motion;
            self.lag.follow(goal.clamp_length_max(0.032), dt);
            self.zoom += (zoom - self.zoom) * (1. - (-32. * dt).exp());
        }
        self.grounded = r.grounded;
        self.velocity = vlocal;
        let sway = if s.smoothing {
            s.bob.cos() * s.motion * 0.016
        } else {
            0.
        };
        let kick = ((r.rhythm.flash as f32 - sub / DT) / 9.).clamp(0., 1.);
        ViewHands {
            pulse_time: if r.swing > 0. {
                (PULSE_SWING - r.swing + sub).clamp(0., PULSE_SWING)
            } else {
                0.
            },
            comfort: !s.smoothing,
            depth: ((37_f32.to_radians().tan() / (s.fov * 0.5).tan()) - 1.).clamp(0., 0.32) * 1.52,
            rig: r.rig,
            swing,
            settle: self.lag.offset.clamp_length_max(0.047),
            focus: self.zoom,
            kick,
            sway,
            carrying,
            reaching: r.hook.is_some(),
        }
    }
}

struct Arm {
    elbow: Vec3,
    #[cfg(test)]
    shoulder: Vec3,
    #[cfg(test)]
    hand: Vec3,
    #[cfg(test)]
    lengths: Vec2,
}
/// Two-link solution with an outward, downward pole. Limit reach to the
/// intersection of the arm lengths before evaluating the cosine rule.
fn solve_arm(hand: Vec3, sign: f32, emitter: bool) -> Arm {
    let support = emitter && sign < 0.;
    let shoulder = v(sign * 0.358, -0.202, 0.031);
    let lengths = if support {
        Vec2::new(0.649, 1.012)
    } else {
        Vec2::new(0.56, 0.867)
    };
    let span = hand - shoulder;
    let direction = span.try_normalize().unwrap_or(Vec3::NEG_Z);
    let len = span.length().clamp(
        (lengths.x - lengths.y).abs() + 0.0001,
        lengths.x + lengths.y - 0.0001,
    );
    let along = (len * len + lengths.x * lengths.x - lengths.y * lengths.y) / (2. * len);
    let lift = (lengths.x * lengths.x - along * along).max(0.).sqrt();
    // Pull the virtual elbow back as the grip passes near the face.
    // This keeps the forearm trailing the hand instead of inverting on it.
    let near = ease(hand.z, -1.12, -0.56);
    let pole = v(
        sign * (0.79 - 0.31 * near),
        if support { -1.18 } else { -0.726 },
        -0.24 + near * 1.49,
    );
    let normal = (pole - direction * pole.dot(direction))
        .try_normalize()
        .unwrap_or_else(|| direction.any_orthonormal_vector());
    Arm {
        elbow: shoulder + along * direction + lift * normal,
        #[cfg(test)]
        shoulder,
        #[cfg(test)]
        hand: shoulder + len * direction,
        #[cfg(test)]
        lengths,
    }
}

/// One root for the held artwork and two hand anchors. The view model is
/// camera-relative, so its proportions never change a world-space player.
#[derive(Clone, Copy)]
pub struct ViewHands {
    settle: Vec3,
    depth: f32,
    pulse_time: f32,
    comfort: bool,
    rig: Rig,
    swing: f32,
    focus: f32,
    kick: f32,
    sway: f32,
    carrying: bool,
    reaching: bool,
}

// Authored camera-space pivots. The second vector is the long axis of
// the in-game prop, not Euler angles. The palm orientation follows that
// axis and the elbow solver has a separate, stable wrist joint.
#[derive(Clone, Copy)]
struct Key {
    t: f32,
    grip: Vec3,
    shaft: Vec3,
    turn: f32,
}
impl Key {
    fn new(t: f32, grip: Vec3, axis: Vec3, turn: f32) -> Self {
        Self {
            t,
            grip,
            shaft: axis.normalize(),
            turn,
        }
    }
}
fn bell_pose(t: f32, comfort: bool) -> (Vec3, Quat) {
    let rest = Quat::from_euler(EulerRot::YXZ, 0.209, -0.219, -0.952);
    let base = v(0.209, -0.224, -0.897);
    let y0 = rest * Vec3::Y;
    let x0 = (-Vec3::Y).reject_from_normalized(y0).normalize();
    let theta = (rest * Vec3::X)
        .dot(y0.cross(x0))
        .atan2((rest * Vec3::X).dot(x0));
    // A readable raised head, a driven drop, a brief grounded beat, then
    // recovery around the outside instead of simply rewinding the strike.
    let poses = [
        Key::new(0., base, y0, theta),
        Key::new(
            0.080,
            v(0.234, 0.292, -0.954),
            v(0.618, 0.442, -0.649),
            -0.985,
        ),
        Key::new(
            0.113,
            v(0.192, 318.0 / 1000., -1.023),
            v(0.537, 0.461, -0.692),
            -1.056,
        ),
        Key::new(
            0.156,
            v(0.068, 0.118, -1.148),
            v(0.654, 0.182, -0.736),
            -0.513,
        ),
        Key::new(
            PULSE_AT,
            v(-0.063, -0.248, -1.092),
            v(0.864, -0.196, -0.464),
            0.052,
        ),
        Key::new(
            0.256,
            v(-0.082, -0.255, -1.086),
            v(0.866, -0.183, -0.464),
            0.038,
        ),
        Key::new(
            0.350,
            v(-0.071, -0.239, -1.051),
            v(0.882, -0.085, -0.452),
            0.098,
        ),
        Key::new(
            0.491,
            v(0.092, -0.273, -0.937),
            v(0.913, 0.115, -0.376),
            0.316,
        ),
        Key::new(
            0.659,
            v(0.187, -0.215, -0.887),
            v(0.809, 0.567, -0.258),
            theta - 0.109,
        ),
        Key::new(PULSE_SWING, base, y0, theta),
    ];
    let b = poses.partition_point(|k| k.t < t).clamp(1, poses.len() - 1);
    let i = b - 1;
    let lo = i.saturating_sub(1);
    let hi = (b + 1).min(poses.len() - 1);
    let range = poses[b].t - poses[i].t;
    let u = ((t - poses[i].t) / range).clamp(0., 1.);
    let cubic = |f: fn(Key) -> Vec3| {
        let a = f(poses[i]);
        let z = f(poses[b]);
        let velocity =
            |l: usize, h: usize| (f(poses[h]) - f(poses[l])) * (range / (poses[h].t - poses[l].t));
        let v0 = if i == 0 || poses[i].t == PULSE_AT {
            Vec3::ZERO
        } else {
            velocity(lo, b)
        };
        let v1 = if hi == b || poses[b].t == PULSE_AT {
            Vec3::ZERO
        } else {
            velocity(i, hi)
        };
        a.lerp(z, u * u * (3. - 2. * u)) + u * (1. - u) * ((1. - u) * v0 - u * v1)
    };
    let mut root = cubic(|k| k.grip);
    let mut axis = cubic(|k| k.shaft).normalize();
    let mut yaw = cubic(|k| Vec3::X * k.turn).x;
    if comfort {
        let u = ease(t, 0.048, PULSE_AT) - ease(t, 0.31, PULSE_SWING);
        root = base.lerp(poses[4].grip, u);
        axis = y0.lerp(poses[4].shaft, u).normalize();
        yaw = theta + (poses[4].turn - theta) * u;
    }
    let x = (-Vec3::Y).reject_from_normalized(axis).normalize();
    let rot =
        Quat::from_mat3(&Mat3::from_cols(x, axis, x.cross(axis))) * Quat::from_rotation_y(yaw);
    (root, rot)
}
impl ViewHands {
    fn root(self) -> (Vec3, Quat) {
        let Self {
            rig,
            swing,
            kick,
            focus,
            sway,
            ..
        } = self;
        let drift = v(sway, sway * 0.7, 0.) + self.settle;
        if rig == Rig::Pulse {
            let (p, q) = bell_pose(self.pulse_time, self.comfort);
            let damp = ease(self.pulse_time, 0., 0.126) - ease(self.pulse_time, 0.321, 0.619);
            return (p + drift * (1. - damp) - Vec3::Z * self.depth, q);
        }
        if rig.emitter() {
            return (
                v(
                    0.395 - focus * 0.373,
                    -0.274 - focus * 0.032 + kick * 0.017,
                    -0.934 + focus * 0.092 + kick * 0.048,
                ) + drift,
                Quat::from_euler(
                    EulerRot::YXZ,
                    0.19 * (1. - focus),
                    0.053 + focus * 0.057 + kick * 0.069,
                    -0.061 * (1. - focus),
                ),
            );
        }
        // Let each profile read against the sky in the ready pose, without
        // moving the camera, the match direction or either contact clock.
        let (dip, bank, roll) = if rig == Rig::Nocturne {
            (-0.418, -0.47, 1.54)
        } else {
            (-0.545, -0.49, 1.19)
        };
        (
            v(
                0.343 - swing * 0.32,
                -0.348 + swing * 0.12,
                -0.825 - swing * 0.19,
            ) + drift,
            Quat::from_euler(
                EulerRot::YXZ,
                0.13,
                dip - swing * 0.72,
                bank + swing * 1.125,
            ) * Quat::from_rotation_y(roll - swing * 0.77),
        )
    }
    pub fn palm(self, sign: f32) -> Transform {
        let mut wrist = self.pose(sign, false);
        let held = if sign > 0. {
            !self.rig.emitter()
        } else {
            self.rig == Rig::Pulse && !self.reaching
        };
        if held && !self.carrying {
            let axis = self.root().1 * Vec3::Y;
            let back = (wrist.rotation * Vec3::Z * 0.43 + Vec3::Z * 0.57)
                .reject_from_normalized(axis)
                .normalize();
            let held_axis = Quat::from_mat3(&Mat3::from_cols(axis.cross(back), axis, back));
            // A single hand can relax against the glove cuff at rest. Blend
            // into alignment on the crossing pose while the palm stays fixed
            // at the pivot. The Bell's two closed grips stay aligned always.
            wrist.rotation = if self.rig == Rig::Pulse {
                held_axis
            } else {
                wrist
                    .rotation
                    .slerp(held_axis, ease(self.swing, 0.02, 0.86))
            };
        }
        wrist
    }
    pub fn pose(self, sign: f32, attachment: bool) -> Transform {
        let (root, rot) = self.root();
        let scaled = |p: Vec3, q: Quat, scale: f32| {
            Transform::from_translation(p * 0.33)
                .with_rotation(q)
                .with_scale(Vec3::splat(scale * 0.33))
        };
        if attachment {
            let mut pose = scaled(root, rot, 1.);
            if self.rig == Rig::Pulse {
                pose.scale *= crate::pulse::FORM;
            }
            return pose;
        }
        let left = sign < 0.;
        let (wrist, roll) = if self.carrying {
            (v(0.213 * sign, -0.313, -0.871), -sign * 0.48)
        } else if left && self.reaching {
            (v(-0.319, -0.164, -1.05), 0.38)
        } else if self.rig == Rig::Pulse {
            let anchor = if left { -0.252 } else { 0.067 };
            (
                root + rot * Vec3::Y * anchor * crate::pulse::FORM.y,
                if left { -0.61 } else { -0.79 },
            )
        } else if self.rig.emitter() {
            (
                root + rot
                    * if left {
                        v(-0.102, 0.038, -0.251)
                    } else {
                        v(0., 0.003, 0.)
                    },
                if left { -0.64 } else { -0.13 },
            )
        } else if left {
            (
                v(
                    -0.405 - self.swing * 0.045,
                    -0.389 + self.swing * 0.056,
                    -0.853,
                ) + self.settle,
                0.32 - self.swing * 0.16,
            )
        } else {
            (root, -0.28)
        };
        let elbow = solve_arm(wrist, sign, self.rig.emitter()).elbow;
        let axis = (elbow - wrist).normalize();
        let rotation = Quat::from_rotation_arc(Vec3::Z, axis) * Quat::from_rotation_z(roll);
        scaled(wrist, rotation, if left { 1.39 } else { 1.32 })
    }
}

#[cfg(test)]
mod view_tests {
    use super::*;

    fn sample(rig: Rig, x: f32) -> ViewHands {
        ViewHands {
            settle: Vec3::ZERO,
            depth: 0.,
            pulse_time: 0.,
            comfort: false,
            rig,
            swing: x,
            focus: 0.,
            kick: 0.,
            sway: (x - 0.5) * 0.032,
            carrying: false,
            reaching: false,
        }
    }

    fn check_hands(motion: ViewHands, left: Vec3, right: Vec3) {
        let held = motion.pose(1., true);
        for (sign, contact) in [(-1., left), (1., right)] {
            let hand = motion.pose(sign, false);
            let fingers = motion.palm(sign);
            if motion.rig == Rig::Pulse {
                assert!((fingers.rotation * Vec3::Y).dot(held.rotation * Vec3::Y) > 0.9999);
            }
            let expected = held.transform_point(contact);
            assert!(
                fingers.translation.distance(expected) < 1e-5,
                "hand detached on {:?}",
                motion.rig
            );
            let cuff = hand.transform_point(v(0., -0.106, 0.27));
            assert!(
                cuff.y < expected.y && cuff.z > expected.z,
                "{cuff:?} vs {expected:?} at {sign} side / {:?} {:?} ",
                motion.swing,
                motion.pulse_time
            );
            // The base of the sleeve should leave through the screen edge or
            // lie behind the near plane, never terminate in midair.
            let [h, rx, rz, dz] = art::SLEEVE_END;
            let rot = Quat::from_rotation_x(art::SLEEVE_ROT);
            // Check all corners of the bound, not just the center line.
            for x in [-rx, rx] {
                for z in [dz - rz, dz + rz] {
                    let tail = hand.transform_point(rot * v(x, h, z));
                    let edge = (98_f32.to_radians() * 0.5 + 0.165 * 0.5).tan();
                    assert!(
                        tail.y < edge * tail.z || tail.z > -0.032,
                        "visible sleeve end: {tail:?} / {:?} side {sign} focus {} kick {}",
                        motion.rig,
                        motion.focus,
                        motion.kick
                    );
                }
            }
        }
    }

    #[test]
    fn both_grips_follow_the_same_transform_across_the_whole_arc() {
        for comfort in [false, true] {
            let mut last: Option<ViewHands> = None;
            for i in 0..=400 {
                let phase = i as f32 / 400.;
                let m = ViewHands {
                    pulse_time: phase * PULSE_SWING,
                    comfort,
                    ..sample(Rig::Pulse, phase)
                };
                check_hands(m, v(0., -0.252, 0.), v(0., 0.067, 0.));
                if let Some(prev) = last {
                    for sign in [-1., 1.] {
                        assert!(
                            m.palm(sign)
                                .rotation
                                .angle_between(prev.palm(sign).rotation)
                                < 0.19,
                            "glove jump at {phase} {sign}"
                        );
                    }
                }
                last = Some(m);
            }
        }
    }

    #[test]
    fn bell_rims_stay_in_the_frame_and_contact_clears_the_score() {
        // Sample the two rim circles in normalized viewport coordinates.
        // The display test guards against a mathematically attached but
        // offscreen assembly. It does not replace checking rendered clips.
        for fov in [62_f32, 74., 94., 98.] {
            let projection = (0.5 * fov).to_radians().tan();
            let depth = ((37_f32.to_radians().tan() / projection) - 1.).clamp(0., 0.32) * 1.52;
            for i in 0..=96 {
                let t = i as f32 * DT;
                let m = ViewHands {
                    pulse_time: t,
                    depth,
                    ..sample(Rig::Pulse, 0.)
                };
                let bell = m.pose(1., true);
                for sign in [-1., 1.] {
                    for j in 0..16 {
                        let a = j as f32 * std::f32::consts::TAU / 16.;
                        let radius = if sign < 0. { 0.182 } else { 0.152 };
                        let p = bell.transform_point(v(
                            sign * 0.278,
                            0.754 + a.cos() * radius,
                            -0.03 + a.sin() * radius * 0.92,
                        ));
                        let y = p.y / (-p.z * projection);
                        let x = p.x / (-p.z * projection * 16. / 9.);
                        assert!(
                            y.abs() < 1.001 && x.abs() < 1.001,
                            "clipped rim: {fov}° at {t}, ({x},{y})"
                        );
                        if i == accelerated::circuit::PULSE_CONTACT_TICKS as i32 && sign > 0. {
                            assert!(
                                x > 0.207 || y > -0.644,
                                "rim obscured by score: {fov}° at {t}, ({x},{y})"
                            );
                        }
                    }
                }
            }
        }
    }
    #[test]
    fn light_gear_stays_gripped_and_far_from_the_free_hand() {
        for rig in [Rig::Nocturne, Rig::Shear] {
            let mut last = sample(rig, 0.).palm(1.).rotation;
            for step in 0..=160 {
                let hands = sample(rig, step as f32 / 160.);
                let palm = hands.palm(1.);
                let grip = hands.pose(1., true);
                assert!(palm.translation.distance(grip.translation) < 1e-6);
                if hands.swing >= 0.86 {
                    assert!((palm.rotation * Vec3::Y).dot(grip.rotation * Vec3::Y) > 0.999);
                }
                if step == 0 {
                    assert!(palm.rotation.dot(hands.pose(1., false).rotation).abs() > 0.999);
                }
                assert!(palm.rotation.dot(last).abs() > 0.996);
                assert!(hands.palm(-1.).translation.distance(grip.translation) > 0.093);
                last = palm.rotation;
            }
        }
    }
    #[test]
    fn view_hands_follow_the_emitter_in_and_out_of_focus() {
        for focus in [0., 1.] {
            for kick in [0., 0.5, 1.] {
                let m = ViewHands {
                    focus,
                    kick,
                    ..sample(Rig::Glint, kick)
                };
                check_hands(m, v(-0.102, 0.038, -0.251), v(0., 0.003, 0.));
            }
        }
    }
}

#[cfg(test)]
mod dynamics_tests {
    use super::*;
    #[test]
    fn elbow_lengths_are_preserved_even_at_a_pole_or_unreachable_target() {
        for sign in [-1., 1.] {
            for hand in [
                Vec3::ZERO,
                v(18., -0.1, -5.),
                v(sign * 0.358, -0.202, 0.031),
                v(0.3, -0.154, -0.722),
            ] {
                let a = solve_arm(hand, sign, true);
                assert!((a.elbow.distance(a.shoulder) - a.lengths.x).abs() < 0.00001);
                assert!((a.elbow.distance(a.hand) - a.lengths.y).abs() < 0.00001);
            }
        }
    }
    #[test]
    fn landing_spring_is_stable_across_frame_rates() {
        let mut one = Spring {
            offset: Vec3::ZERO,
            speed: v(0., -0.68, 0.),
        };
        let mut many = one;
        one.follow(Vec3::ZERO, 0.16);
        for _ in 0..16 {
            many.follow(Vec3::ZERO, 0.01);
        }
        assert!(many.offset.distance(one.offset) < 1e-6);
        one.follow(Vec3::ZERO, 0.48);
        assert!(one.offset.length() < 0.00001);
    }
    #[test]
    fn comfort_skips_anticipation_but_preserves_the_contact_tick() {
        let at = |t: f32, easy| travel(Rig::Pulse, PULSE_SWING * (1. - t), 0., easy);
        assert!(at(0.095, false).0 < 0. && at(0.095, true).0 >= 0.);
        assert!(at(0.102, false).0 < -0.97);
        let t = PULSE_AT / PULSE_SWING;
        assert!(at(t, false).1 > 0.98 && at(t, true).1 > 0.98);
        let (p, q) = bell_pose(PULSE_AT, false);
        let (u, w) = bell_pose(PULSE_AT, true);
        assert!(u.distance(p) < 1e-5 && q.angle_between(w) < 1e-4);
        assert_eq!(at(1., false), (0., 0.));
    }
}
