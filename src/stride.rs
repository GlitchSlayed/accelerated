//! Local GPU skinning for nearby on-foot runners. The simulation only
//! supplies motion and action clocks. No new state travels over the wire.
use crate::{foundry, geo::v};
use accelerated::{
    equipment::Suit,
    sim::{ATHLETES, Match, Rig, Runner, flat, team},
};
use bevy::{
    mesh::{
        VertexAttributeValues,
        skinning::{SkinnedMesh, SkinnedMeshInverseBindposes},
    },
    prelude::*,
};
use std::f32::consts::{PI, TAU};

const JOINTS: usize = 13;
const CENTRE: usize = 0;
const CHEST: usize = 1;
const CROWN: usize = 2;

#[derive(Default)]
pub struct Cuts {
    pub arms: [[usize; 3]; 2],
    pub helmet: usize,
}

fn hip(f: f32) -> Vec3 {
    v(0.094 * f, 1.064, 0.)
}
fn knee(f: f32) -> Vec3 {
    hip(f) + v(f * 0.035, -0.489, -0.071 - f * 0.067)
}
fn ankle(f: f32) -> Vec3 {
    hip(f) + v(f * 0.068, -0.946, -0.129 * f)
}
fn shoulder(f: f32) -> Vec3 {
    v(0.27 * f, 1.575, 0.)
}
fn elbow(f: f32) -> Vec3 {
    if f < 0. {
        v(-0.329, 1.28, 0.037)
    } else {
        v(0.324, 1.277, 0.036)
    }
}
fn glove(f: f32) -> Vec3 {
    if f < 0. {
        v(-0.342, 0.928, -0.058)
    } else {
        v(0.23, 1.103, -0.278)
    }
}

fn blend(t: f32, a: f32, b: f32) -> f32 {
    let u = ((t - a) / (b - a)).clamp(0., 1.);
    u * u * (3. - 2. * u)
}

pub fn mesh(side: usize, suit: Suit) -> Mesh {
    let mut cuts = Cuts::default();
    let mut body = foundry::bind_runner(side, suit, &mut cuts);
    let mut legs = [0; 2];
    for (j, f) in [-1., 1.].into_iter().enumerate() {
        legs[j] = body.points().len();
        body.add(
            foundry::stride(side, f, suit),
            hip(f),
            Quat::IDENTITY,
            Vec3::ONE,
        );
    }
    let n = body.points().len();
    let mut indices = Vec::with_capacity(n);
    let mut weights = Vec::with_capacity(n);
    for (i, p) in body.points().iter().enumerate() {
        let (a, b, w) = if i >= legs[0] {
            let base = 3 + 3 * usize::from(i >= legs[1]);
            let below = 1.064 - p[1];
            if below < 0.72 {
                (base, base + 1, blend(below, 0.435, 0.552))
            } else {
                (base + 1, base + 2, blend(below, 0.896, 0.971))
            }
        } else if i >= cuts.helmet {
            (CROWN, CROWN, 0.)
        } else if let Some((j, limb)) = cuts
            .arms
            .iter()
            .enumerate()
            .find(|(_, r)| i >= r[0] && i < r[2])
        {
            let bone = 9 + 2 * j + usize::from(i >= limb[1]);
            (bone, bone, 0.)
        } else {
            (CENTRE, CHEST, blend(p[1], 1.127, 1.34))
        };
        indices.push([a as u16, b as u16, 0, 0]);
        weights.push([1. - w, w, 0., 0.]);
    }
    body.finish()
        .with_inserted_attribute(
            Mesh::ATTRIBUTE_JOINT_INDEX,
            VertexAttributeValues::Uint16x4(indices),
        )
        .with_inserted_attribute(Mesh::ATTRIBUTE_JOINT_WEIGHT, weights)
}

#[derive(Component)]
pub struct Pin(usize, usize);
struct Figure {
    entity: Entity,
    kit: (usize, Suit),
    mesh: Handle<Mesh>,
    joints: Vec<Entity>,
    motion: Gait,
    frame: Frame,
}
#[derive(Resource)]
pub struct Cast {
    binding: Handle<SkinnedMeshInverseBindposes>,
    members: Vec<Option<Figure>>,
}
pub fn stage(mut commands: Commands, mut bind: ResMut<Assets<SkinnedMeshInverseBindposes>>) {
    commands.insert_resource(Cast {
        binding: bind.add(vec![Mat4::IDENTITY; JOINTS]),
        members: (0..ATHLETES).map(|_| None).collect(),
    });
}
impl Cast {
    // The live cast is also the cache. Never retain a mesh after its last
    // wearer leaves the high detail band, or rebuild ten identical suits.
    pub fn fit(
        &mut self,
        cmd: &mut Commands,
        assets: &mut Assets<Mesh>,
        id: usize,
        entity: Entity,
        suit: Suit,
    ) -> Handle<Mesh> {
        let kit = (team(id), suit);
        let handle = self
            .members
            .iter()
            .flatten()
            .find(|e| e.kit == kit)
            .map(|e| e.mesh.clone())
            .unwrap_or_else(|| assets.add(mesh(kit.0, suit)));
        if let Some(old) = self.members[id].as_mut() {
            old.kit = kit;
            old.mesh = handle.clone();
            return handle;
        }
        let joints: Vec<Entity> = (0..JOINTS)
            .map(|index| cmd.spawn((Transform::IDENTITY, Pin(id, index))).id())
            .collect();
        cmd.entity(entity).insert(SkinnedMesh {
            inverse_bindposes: self.binding.clone(),
            joints: joints.clone(),
        });
        self.members[id] = Some(Figure {
            entity,
            kit,
            mesh: handle.clone(),
            joints,
            motion: Gait::default(),
            frame: Frame::default(),
        });
        handle
    }
    pub fn retire(&mut self, cmd: &mut Commands, mask: u128, mut release: impl FnMut(Entity)) {
        for (i, entry) in self.members.iter_mut().enumerate() {
            if mask & (1u128 << i) != 0 {
                continue;
            }
            if let Some(old) = entry.take() {
                release(old.entity);
                cmd.entity(old.entity).remove::<SkinnedMesh>();
                for e in old.joints {
                    cmd.entity(e).despawn();
                }
            }
        }
    }
    pub fn live(&self, i: usize) -> bool {
        self.members[i].is_some()
    }
    pub fn prop(&self, i: usize) -> Option<Transform> {
        self.members[i].as_ref().map(|e| e.frame.prop)
    }
    pub fn sample(
        &mut self,
        g: &Match,
        base: &[Option<Transform>; ATHLETES],
        dt: f32,
        subtick: f32,
    ) {
        for (i, item) in self.members.iter_mut().enumerate() {
            let (Some(e), Some(root)) = (item, base[i]) else {
                continue;
            };
            e.frame = e
                .motion
                .drive(root, g.runners[i], g.ball.holder == Some(i), dt, subtick);
        }
    }
}
pub fn joints(cast: Res<Cast>, mut pins: Query<(&Pin, &mut Transform)>) {
    for (Pin(i, j), mut tf) in &mut pins {
        if let Some(actor) = &cast.members[*i] {
            *tf = actor.frame.bones[*j];
        }
    }
}

#[derive(Clone, Copy, Default)]
struct Frame {
    bones: [Transform; JOINTS],
    prop: Transform,
}
#[derive(Default)]
struct Gait {
    phase: f32,
    speed: f32,
    tuck: f32,
    air: f32,
    bank: f32,
}
fn joint(rest: Vec3, to: Vec3, q: Quat) -> Transform {
    Transform::from_translation(to - q * rest).with_rotation(q)
}
fn between(rest: Vec3, end: Vec3, to: Vec3, tip: Vec3) -> Transform {
    joint(
        rest,
        to,
        Quat::from_rotation_arc((end - rest).normalize(), (tip - to).normalize()),
    )
}

/// Solve in model space. The bend pole is fixed laterally, even at zero
/// speed, so the elbow cannot choose the opposite side on a near-straight arm.
fn ik(start: Vec3, target: Vec3, pole: Vec3, a: f32, b: f32) -> (Vec3, Vec3) {
    let d = target - start;
    let axis = d.try_normalize().unwrap_or(Vec3::NEG_Y);
    let reach = d.length().clamp((a - b).abs() + 0.009, a + b - 0.003);
    let along = (a * a - b * b + reach * reach) / (2. * reach);
    let bend = pole
        .reject_from_normalized(axis)
        .try_normalize()
        .unwrap_or_else(|| axis.any_orthonormal_vector());
    let mid = start + axis * along + bend * (a * a - along * along).max(0.).sqrt();
    (mid, start + axis * reach)
}
impl Gait {
    fn drive(&mut self, base: Transform, r: Runner, carrying: bool, dt: f32, sub: f32) -> Frame {
        let mut out = Frame::default();
        let root = Transform::from_translation(base.translation)
            .with_rotation(Quat::from_rotation_y((-r.aim.x).atan2(-r.aim.z)));
        let speed = flat(r.v).length();
        let smooth = 1. - (-19. * dt).exp();
        let ease = |x: &mut f32, y: f32| *x += (y - *x) * smooth;
        ease(&mut self.speed, (speed / 11.4).min(1.));
        ease(&mut self.tuck, if r.duck { 1. } else { 0. });
        ease(
            &mut self.air,
            if !r.grounded && !r.wall_running {
                1.
            } else {
                0.
            },
        );
        ease(
            &mut self.bank,
            if r.wall_running {
                (root.rotation.inverse() * r.surface).x * 0.31
            } else {
                0.
            },
        );
        let (up, down) = crate::kinetics::travel(r.rig, r.swing, sub, false);
        let pulse = r.rig == Rig::Pulse;
        let fold = if pulse && !carrying { down } else { 0. };
        let run = self.speed * (1. - self.air * 0.63) * (1. - self.tuck);
        self.phase = (self.phase + dt * (speed * 1.34).min(19.)).rem_euclid(TAU);
        let swing = self.phase.cos() * run * (1. - fold);
        let pelvis = v(
            self.bank * 0.24 * (1. - fold),
            (1.058
                - 0.097 * run
                - 0.033 * run * (self.phase * 2.).cos()
                - self.tuck * 0.34
                - self.air * 0.079)
                .lerp(0.748, fold),
            0.,
        );
        let base_hip = v(0., 1.064, 0.);
        let hip_tf = joint(base_hip, pelvis, Quat::from_rotation_y(swing * 0.11));
        let spine = Quat::from_euler(
            EulerRot::YXZ,
            -swing * 0.19,
            (-0.057 - 0.14 * run - 0.39 * self.tuck).lerp(-0.653, fold),
            self.bank * (1. - fold),
        );
        let chest = joint(base_hip, pelvis, spine);
        let neck = v(0., 1.693, 0.);
        let air_aim = r.aim.y.clamp(-0.76, 0.76).asin();
        let head = joint(
            neck,
            chest.transform_point(neck),
            Quat::from_euler(
                EulerRot::YXZ,
                -0.206,
                air_aim * 0.84 + 0.072,
                self.bank * 0.39,
            ),
        );
        out.bones[CENTRE] = root * hip_tf;
        out.bones[CHEST] = root * chest;
        out.bones[CROWN] = root * head;
        let dir = (root.rotation.inverse() * flat(r.v))
            .try_normalize()
            .unwrap_or(Vec3::NEG_Z);
        for (i, f) in [-1., 1.].into_iter().enumerate() {
            let phase = self.phase + if f > 0. { PI } else { 0. };
            let lift = (-phase.sin()).max(0.);
            let foot = v(
                f * 0.138,
                0.12 + run * lift * 0.322 + self.air * (0.31 + 0.15 * f),
                0.,
            ) + dir
                * (phase.cos() * 0.34 * run + self.air * f * 0.28 + self.tuck * (0.39 + 0.19 * f));
            let h = hip(f);
            let k = knee(f);
            let a = ankle(f);
            let p = hip_tf.transform_point(h);
            let (kneecap, ank) = ik(p, foot, v(f * 0.24, 0., -1.), h.distance(k), k.distance(a));
            let j = 3 + 3 * i;
            out.bones[j] = root * between(h, k, p, kneecap);
            out.bones[j + 1] = root * between(k, a, kneecap, ank);
            out.bones[j + 2] = root
                * joint(
                    a,
                    ank,
                    Quat::from_rotation_x(-0.57 * lift * run + self.air * 0.32),
                );
        }
        let flash = (r.rhythm.flash as f32 / 9.).min(1.).powi(2);
        let gear = if pulse {
            chest
                .transform_point(v(0.125, 1.271, -0.393))
                .lerp(v(0.084, 1.758, -0.409), -up)
                .lerp(v(0.03, 0.892, -0.542), down)
        } else if r.rig.emitter() {
            chest.transform_point(v(0.174, 1.381 + flash * 0.012, -0.268 + flash * 0.052))
        } else {
            chest.transform_point(v(0.266 - 0.23 * up, 1.222 + 0.22 * up, -0.314 - 0.166 * up))
        };
        let turn = if pulse {
            Quat::from_euler(
                EulerRot::YXZ,
                -0.12,
                -0.61 - up * 0.85 - 2.19 * down,
                0.37 + 0.14 * up - 0.33 * down,
            )
        } else if r.rig.emitter() {
            Quat::from_rotation_x(air_aim * 0.85 - 0.027 + flash * 0.074)
        } else {
            Quat::from_euler(EulerRot::YXZ, -0.21, -0.64 - up * 1.4, -0.49 + up * 0.91)
        };
        let scale = if pulse {
            crate::pulse::FORM * 0.825
        } else {
            Vec3::splat(0.79)
        };
        let mut prop = Transform::from_translation(gear)
            .with_rotation(turn)
            .with_scale(scale);
        // Solve the shared prop first. Intersect the reach volumes for its
        // two authored palm sockets rather than stretching the support arm.
        let support = if !carrying && r.hook.is_none() {
            if pulse {
                Some(v(0., 0.226, 0.))
            } else if r.rig.emitter() {
                Some(v(-0.079, 0.105, -0.225))
            } else {
                None
            }
        } else {
            None
        };
        if let Some(socket) = support {
            let offset = turn * (scale * socket);
            for _ in 0..6 {
                let previous = prop.translation;
                for (f, shift) in [(-1., offset), (1., Vec3::ZERO)] {
                    let a = shoulder(f);
                    let b = elbow(f);
                    let c = glove(f);
                    let anchor = chest.transform_point(a) - shift;
                    let reach = a.distance(b) + b.distance(c) - 0.012;
                    prop.translation = anchor + (prop.translation - anchor).clamp_length_max(reach);
                }
                if previous.distance_squared(prop.translation) < 1e-11 {
                    break;
                }
            }
        }
        for f in [1., -1.] {
            let target = if carrying {
                v(f * 0.209, 1.185 - self.tuck * 0.32, -0.431)
            } else if f > 0. {
                prop.translation
            } else if r.hook.is_some() {
                v(-0.272, 1.572 + air_aim * 0.23, -0.56)
            } else if let Some(socket) = support {
                prop.transform_point(socket)
            } else {
                chest.transform_point(v(-0.334, 1.064 + 0.149 * run, -0.14 + 0.324 * swing))
            };
            let a = shoulder(f);
            let b = elbow(f);
            let c = glove(f);
            let p = chest.transform_point(a);
            let (mid, end) = ik(
                p,
                target,
                v(f * 0.73, -0.72, 0.84),
                a.distance(b),
                b.distance(c),
            );
            if f > 0. {
                prop.translation = end;
            }
            let j = if f < 0. { 9 } else { 11 };
            out.bones[j] = root * between(a, b, p, mid);
            out.bones[j + 1] = root * between(b, c, mid, end);
        }
        out.prop = root * prop;
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use accelerated::{circuit::RIGS, format::Teams, sim::Mode};
    #[test]
    fn same_kit_reuses_geometry_not_joints_and_retires_on_last_exit() {
        let mut world = World::new();
        let mut meshes = Assets::<Mesh>::default();
        let mut cast = Cast {
            binding: Handle::default(),
            members: (0..ATHLETES).map(|_| None).collect(),
        };
        let first = world.spawn_empty().id();
        let second = world.spawn_empty().id();
        let kit = Suit::preset(0);
        let a = cast.fit(&mut world.commands(), &mut meshes, 1, first, kit);
        let b = cast.fit(&mut world.commands(), &mut meshes, 3, second, kit);
        assert_eq!(a, b);
        assert_eq!(meshes.len(), 1);
        world.flush();
        let pins = |w: &mut World| w.query::<&Pin>().iter(w).count();
        assert_eq!(pins(&mut world), JOINTS * 2);
        let c = cast.fit(
            &mut world.commands(),
            &mut meshes,
            3,
            second,
            Suit::preset(2),
        );
        assert_ne!(a, c);
        assert_eq!(pins(&mut world), JOINTS * 2);
        let mut released = vec![];
        cast.retire(&mut world.commands(), 1 << 1, |e| released.push(e));
        world.flush();
        assert_eq!(released, [second]);
        assert_eq!(pins(&mut world), JOINTS);
        assert!(world.get::<SkinnedMesh>(second).is_none());
        cast.retire(&mut world.commands(), 0, |e| released.push(e));
        world.flush();
        assert_eq!(pins(&mut world), 0);
        assert!(cast.members.iter().all(Option::is_none));
    }
    #[test]
    fn two_hands_lock_and_the_lowest_pulse_vertex_reaches_the_court_on_contact() {
        let bell = crate::pulse::bell(1);
        for pace in [0., 12.] {
            let mut r = Runner::spawn(1, Teams::default(), Mode::Break);
            let mut gait = Gait::default();
            r.v = Vec3::NEG_Z * pace;
            r.aim = Vec3::NEG_Z;
            for i in 0..=134 {
                let step = i - 36;
                r.swing = if step < 0 {
                    0.
                } else {
                    (accelerated::circuit::PULSE_SWING - step as f32 / 120.).max(0.)
                };
                let frame = gait.drive(Transform::IDENTITY, r, false, 1. / 120., 0.);
                let dist = frame.bones[10]
                    .transform_point(glove(-1.))
                    .distance(frame.prop.transform_point(v(0., 0.226, 0.)));
                assert!(dist < 0.0001, "support drifts {dist} at {step}");
                let contact = i32::from(accelerated::circuit::PULSE_CONTACT_TICKS);
                if [
                    0,
                    10,
                    contact - 1,
                    contact,
                    contact + 1,
                    contact + 8,
                    60,
                    96,
                ]
                .contains(&step)
                {
                    let low = bell
                        .points()
                        .iter()
                        .map(|v| frame.prop.transform_point(Vec3::from_array(*v)).y)
                        .fold(f32::MAX, f32::min);
                    if step < contact {
                        assert!(low > 0.004, "premature at {step}: {low}");
                    } else if step <= contact + 8 {
                        assert!(low.abs() < 0.001, "hover at {step}: {low}");
                    } else {
                        assert!(low > 0.04, "failed release at {step}: {low}");
                    }
                }
            }
        }
    }
    #[test]
    fn three_suits_on_both_teams_have_normalized_weights_and_thirteen_bound_joints() {
        for side in 0..2 {
            for preset in 0..3 {
                let skin = mesh(side, Suit::preset(preset));
                let Some(VertexAttributeValues::Uint16x4(ids)) =
                    skin.attribute(Mesh::ATTRIBUTE_JOINT_INDEX)
                else {
                    panic!()
                };
                let Some(VertexAttributeValues::Float32x4(w)) =
                    skin.attribute(Mesh::ATTRIBUTE_JOINT_WEIGHT)
                else {
                    panic!()
                };
                assert_eq!(ids.len(), w.len());
                assert_eq!(ids.len(), skin.count_vertices());
                let mut used = [false; JOINTS];
                for (id, weight) in ids.iter().zip(w) {
                    assert!((weight.iter().sum::<f32>() - 1.).abs() < 0.0001);
                    for (j, u) in id.iter().zip(weight) {
                        assert!(*u >= 0. && *u <= 1.);
                        if *u > 0. {
                            used[*j as usize] = true;
                        }
                    }
                }
                assert!(used.iter().all(|b| *b));
                println!("bound suit {side}/{preset}: {} triangles", ids.len() / 3);
            }
        }
    }
    #[test]
    fn nested_joints_never_separate_and_the_grip_tracks_all_six_rigs() {
        let mut r = Runner::spawn(0, Teams::default(), Mode::Circuit);
        let mut gait = Gait::default();
        for rig in RIGS {
            for step in 0..=240 {
                let t = step as f32 / 240.;
                r.rig = rig;
                r.v = v((t * TAU).cos() * 13., 0., -(t * TAU).sin() * 8.);
                r.grounded = !(90..=181).contains(&step);
                r.duck = (42..79).contains(&step);
                r.swing = 0.61 * (1. - t);
                let frame = gait.drive(Transform::IDENTITY, r, false, 1. / 120., 0.);
                let at = |i: usize, p: Vec3| frame.bones[i].transform_point(p);
                for (i, f) in [-1., 1.].into_iter().enumerate() {
                    let leg = 3 + i * 3;
                    let arm = 9 + i * 2;
                    for (a, b, p) in [
                        (CENTRE, leg, hip(f)),
                        (leg, leg + 1, knee(f)),
                        (leg + 1, leg + 2, ankle(f)),
                        (CHEST, arm, shoulder(f)),
                        (arm, arm + 1, elbow(f)),
                    ] {
                        assert!(
                            at(a, p).distance(at(b, p)) < 0.0001,
                            "gap at {a}/{b} step {step}"
                        );
                    }
                }
                assert!(at(12, glove(1.)).distance(frame.prop.translation) < 0.0001);
                if rig.emitter() || rig == Rig::Pulse {
                    let socket = if rig.emitter() {
                        v(-0.079, 0.105, -0.225)
                    } else {
                        v(0., 0.226, 0.)
                    };
                    assert!(
                        at(10, glove(-1.)).distance(frame.prop.transform_point(socket)) < 0.0001,
                        "offhand {rig:?} step {step}"
                    );
                }
            }
        }
    }
}
