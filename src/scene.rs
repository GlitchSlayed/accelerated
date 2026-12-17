use crate::{
    art,
    game::{Session, View},
    geo::*,
};
use accelerated::{
    arena::SHARD_LIMIT,
    format::Course,
    sim::{ATHLETES, Match, Mode, Rig, flat, team},
};
use bevy::{
    camera::RenderTarget,
    core_pipeline::tonemapping::Tonemapping,
    light::{CascadeShadowConfigBuilder, DirectionalLightShadowMap, NotShadowCaster},
    post_process::bloom::Bloom,
    prelude::*,
    render::render_resource::TextureFormat,
};

#[derive(Resource, Default)]
pub struct Still(pub Option<Handle<Image>>);
#[derive(Resource)]
pub struct SuitPatina(Handle<Image>);
#[derive(Resource)]
pub struct RigProfiles {
    near: [[Handle<Mesh>; accelerated::circuit::RIGS.len()]; 2],
    far: [[Handle<Mesh>; accelerated::circuit::RIGS.len()]; 2],
}
#[derive(Component)]
pub struct Studio;
#[derive(Component)]
pub struct PilotCamera;
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Venue {
    Floodwall,
    Stadium,
    Perihelion,
    Siltglass,
    Station,
    Archive,
}
#[derive(Component, Clone, Copy)]
pub enum Part {
    Tile(usize, Course),
    Sky(Venue),
    Lamps,
    Echo(usize, usize),
    Board(usize, u8),
    Dome(Venue),
    Ocean,
    Bay,
    Goal(usize),
    Ribbon(usize, usize),
    Wind(usize),
    Body(usize),
    Vehicle(usize, usize),
    Wheel(usize),
    Leg(usize, f32),
    Rig(usize, Rig),
    Cable(usize),
    Core,
    Fragment(usize),
    Shock(usize, usize),
    Scrape(usize),
    Relay(f32),
    Hand(f32),
    Palm(f32),
    FreePalm,
    Counter(u8),
    Equipped(Rig, usize),
    Carried,
}

pub fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
    s: Res<Session>,
) {
    let metal = images.add(crate::finish::brushed());
    commands.insert_resource(SuitPatina(metal.clone()));
    let [albedo, normal, rough] = crate::finish::formwork().map(|i| images.add(i));
    let cast = materials.add(StandardMaterial {
        base_color_texture: Some(albedo),
        normal_map_texture: Some(normal),
        metallic_roughness_texture: Some(rough.clone()),
        occlusion_texture: Some(rough),
        perceptual_roughness: 1.,
        metallic: 0.,
        ..default()
    });
    let shell = materials.add(StandardMaterial {
        base_color_texture: Some(metal),
        perceptual_roughness: 0.55,
        metallic: 0.27,
        ..default()
    });
    let unlit = materials.add(StandardMaterial {
        unlit: true,
        ..default()
    });
    commands.insert_resource(AmbientLight {
        color: rgb(0xbddcfa),
        brightness: if s.stadium { 205. } else { 146. },
        ..default()
    });
    commands.insert_resource(DirectionalLightShadowMap { size: 2048 });
    commands.spawn((
        DirectionalLight {
            color: rgb(0xffcf9d),
            illuminance: if s.stadium { 5290. } else { 10500. },
            // Bevy 0.17 mobile sample disables shadows on incompatible Android adapters.
            shadows_enabled: !cfg!(target_os = "android"),
            ..default()
        },
        CascadeShadowConfigBuilder {
            num_cascades: 2,
            maximum_distance: 70.,
            first_cascade_far_bound: 17.,
            ..default()
        }
        .build(),
        Transform::from_xyz(-28., 28., -33.).looking_at(Vec3::ZERO, Vec3::Y),
    ));
    commands.spawn((
        DirectionalLight {
            color: rgb(0xb8eaff),
            illuminance: if s.stadium { 5680. } else { 2550. },
            shadows_enabled: false,
            ..default()
        },
        Transform::from_xyz(21., 37., 14.).looking_at(Vec3::ZERO, Vec3::Y),
    ));
    for (xyz, color, brightness) in [
        (v(-1.6, 2.09, -1.58), 0xffecd8, 23000.),
        (v(1.31, 1.49, 0.86), 0x29d4ff, 49500.),
        (v(-1., 1.69, 0.91), 0xff713a, 41000.),
    ] {
        commands.spawn((
            Studio,
            PointLight {
                color: rgb(color),
                intensity: brightness,
                range: 4.1,
                radius: 0.33,
                ..default()
            },
            Transform::from_translation(xyz),
        ));
    }
    let mut camera = Camera::default();
    let mut still = Still::default();
    if s.capture.is_some() {
        let (w, h) = s.capture_size();
        let image = Image::new_target_texture(w, h, TextureFormat::bevy_default());
        let h = images.add(image);
        camera.target = RenderTarget::Image(h.clone().into());
        still.0 = Some(h);
    }
    commands.insert_resource(still);
    commands.spawn((
        Camera3d::default(),
        PilotCamera,
        IsDefaultUiCamera,
        camera,
        DistanceFog {
            color: Color::srgba(0.39, 0.484, 0.562, 0.29),
            falloff: FogFalloff::Linear {
                start: 21.,
                end: 112.,
            },
            ..default()
        },
        if cfg!(any(target_os = "android", target_os = "ios")) {
            Msaa::Off
        } else {
            Msaa::Sample4
        },
        Tonemapping::TonyMcMapface,
        Bloom {
            intensity: 0.11,
            ..Bloom::NATURAL
        },
        Transform::default(),
    ));
    commands.insert_resource(crate::deck::Surfaces {
        stone: cast,
        enamel: shell.clone(),
        lamp: unlit.clone(),
    });
    commands.init_resource::<crate::deck::Desired>();
    for side in 0..2 {
        commands.spawn((
            Part::Goal(side),
            Mesh3d(meshes.add(art::goal(side).finish())),
            MeshMaterial3d(unlit.clone()),
            Transform::default(),
            NotShadowCaster,
        ));
    }
    let rigs = RigProfiles {
        near: std::array::from_fn(|side| {
            accelerated::circuit::RIGS.map(|rig| meshes.add(art::gear(rig, side).finish()))
        }),
        far: std::array::from_fn(|side| {
            accelerated::circuit::RIGS
                .map(|rig| meshes.add(crate::prism::distant(side, rig).finish()))
        }),
    };
    let mut spawn = |kind: Part, h: Handle<Mesh>, lit: bool| {
        let mut obj = commands.spawn((
            kind,
            Mesh3d(h),
            MeshMaterial3d(if lit { shell.clone() } else { unlit.clone() }),
            Transform::default(),
            Visibility::Hidden,
        ));
        // A runner can legitimately cross another at the core. Fade only
        // the pieces entering the eye instead of rendering scaled-up faces
        // through the reticle. Never apply this to the objective, local
        // hands or court. The shadow and simulation use the same entities.
        if matches!(kind, Part::Body(_) | Part::Leg(..) | Part::Rig(..)) {
            obj.insert(crate::chase::rider());
        }
        if !lit
            || matches!(
                kind,
                Part::Hand(_)
                    | Part::Palm(_)
                    | Part::FreePalm
                    | Part::Equipped(_, _)
                    | Part::Carried
            )
        {
            obj.insert(NotShadowCaster);
        }
    };
    spawn(Part::Bay, meshes.add(crate::foundry::bay().finish()), true);
    let cable = meshes.add(art::trail().finish());
    let core = meshes.add(art::core().finish());
    spawn(Part::Core, core.clone(), false);
    spawn(Part::Carried, core, false);
    for sign in [-1., 1.] {
        spawn(
            Part::Hand(sign),
            meshes.add(art::gauntlet(sign).finish()),
            true,
        );
        spawn(Part::Palm(sign), meshes.add(art::fist(sign).finish()), true);
        spawn(Part::Relay(sign), meshes.add(art::relay().finish()), false);
    }
    spawn(Part::FreePalm, meshes.add(art::free_hand().finish()), true);
    for i in 0..crate::dial::PIXELS {
        spawn(
            Part::Counter(i),
            meshes.add(crate::dial::segment(i).finish()),
            false,
        );
    }
    let scrape = meshes.add(crate::fleet::scrape().finish());
    for i in 0..10 {
        spawn(Part::Scrape(i), scrape.clone(), false);
    }
    for (side, near) in rigs.near.iter().enumerate() {
        let echo = meshes.add(crate::pulse::echo(side).finish());
        let shock = meshes.add(art::shock(side).finish());
        let shard = meshes.add(art::shard(side).finish());
        for i in 0..10 {
            spawn(Part::Echo(i, side), echo.clone(), false);
            spawn(Part::Shock(i, side), shock.clone(), false);
        }
        for i in (side..SHARD_LIMIT).step_by(2) {
            spawn(Part::Fragment(i), shard.clone(), true);
        }
        let kits = accelerated::circuit::RIGS.map(|rig| (rig, near[rig as usize].clone()));
        for (rig, h) in &kits {
            spawn(Part::Equipped(*rig, side), h.clone(), true);
        }
        let mut trace = Model::default();
        trace.glow(Vec3::ZERO, Vec3::NEG_Z, 0.025, accent(side));
        let trace = meshes.add(trace.finish());
        for k in 0..20 {
            spawn(Part::Ribbon(k, side), trace.clone(), false);
        }
        let base = accelerated::equipment::Suit::default();
        let body = meshes.add(crate::finish::distant_body(side, base).finish());
        let leg = meshes.add(crate::finish::distant_leg(side, 1., base).finish());
        for i in (side..ATHLETES).step_by(2) {
            spawn(Part::Body(i), body.clone(), true);
            spawn(Part::Cable(i), cable.clone(), false);
            for sign in [-1., 1.] {
                spawn(Part::Leg(i, sign), leg.clone(), true);
            }
            for (rig, h) in &kits {
                spawn(Part::Rig(i, *rig), h.clone(), true);
            }
            spawn(Part::Wind(i), echo.clone(), false);
        }
    }
    commands.init_resource::<crate::fleet::Library>();
    commands.insert_resource(rigs);
}

fn pose(g: &Match, s: &Session, i: usize) -> Option<Transform> {
    let r = g.runners[i];
    if s.view == View::Pulse {
        return None;
    }
    if s.view == View::Lineup {
        let (x, z, yaw) = match i {
            0 => (0., -0.083, -0.41),
            1 => (1.21, 0.126, -0.54),
            2 => (-1.21, 0.126, 0.43),
            _ => return None,
        };
        return Some(Transform::from_xyz(x, 0.019, z).with_rotation(Quat::from_rotation_y(yaw)));
    }
    if s.lobby() || s.view.studio() {
        if i != s.local {
            return None;
        }
        if s.view == View::Frame {
            return Some(
                Transform::from_xyz(0., 0.026, 0.).with_rotation(Quat::from_rotation_y(-0.087)),
            );
        }
        let a = -0.56
            + 0.065 * s.elapsed.sin()
            + if s.front.panel == crate::front::Panel::Kit {
                s.front.turn as f32 * std::f32::consts::FRAC_PI_4
            } else {
                0.
            };
        return Some(
            Transform::from_xyz(if s.lobby() { -0.598 } else { 0. }, 0.026, 0.)
                .with_rotation(Quat::from_rotation_y(a)),
        );
    }
    if !g.active(i)
        || (if g.mode == Mode::Convoy {
            r.ride.driver.is_none()
        } else {
            i == s.local && s.view == View::Play
        })
    {
        return None;
    }
    let yaw = (-r.aim.x).atan2(-r.aim.z);
    let roll = if r.wall_running {
        0.28 * r.surface.x
    } else {
        0.
    };
    Some(
        Transform::from_translation(r.p)
            .with_rotation(Quat::from_euler(EulerRot::YXZ, yaw, -0.08, roll))
            .with_scale(v(1., if r.duck { 0.62 } else { 1. }, 1.)),
    )
}

pub(crate) fn track_camera(at: Vec3) -> Transform {
    Transform::from_translation(at + v(-3.096, 1.194, -2.164))
        .looking_at(at + v(0., 1.269, -0.287), Vec3::Y)
}
pub(crate) fn motor_camera(p: Vec3, tick: u64) -> Transform {
    let phase = ((tick as f32 - 10.) / 142.).clamp(0., 1.);
    let angle = 0.08 + 0.74 * phase;
    let eye = p + v(
        -3.58 * angle.cos(),
        0.71 + 0.85 * phase,
        -3.58 * angle.sin(),
    );
    Transform::from_translation(eye).looking_at(p + v(0., 0.72, -0.09), Vec3::Y)
}
pub(crate) const AIR_MOTOR_FOV: f32 = 0.81;

pub(crate) fn air_motor_camera(p: Vec3, tick: u64) -> Transform {
    let phase = ((tick as f32 - 10.) / 142.).clamp(0., 1.);
    let angle = 0.57 + 0.63 * phase;
    let eye = p + v(
        -5.34 * angle.cos(),
        2.22 + 1.22 * phase,
        -5.34 * angle.sin(),
    );
    Transform::from_translation(eye).looking_at(p + v(0., 0.66, -0.16), Vec3::Y)
}

fn viewpoint(s: &mut Session, g: &Match, dt: f32) -> Transform {
    let r = g.runners[s.local];
    if s.lobby() {
        s.fov = 0.944;
        return Transform::from_xyz(0.15, 1.08, -3.17).looking_at(v(0.08, 1.023, 0.), Vec3::Y);
    }
    if s.view == View::Motor {
        if r.ride.spec().drive == accelerated::convoy::Drive::Air {
            s.fov = AIR_MOTOR_FOV;
            return air_motor_camera(r.p, g.tick);
        }
        s.fov = 0.731;
        return motor_camera(r.p, g.tick);
    }
    if s.view == View::Stride {
        s.fov = 0.881;
        return track_camera(g.runners[1].p);
    }
    if s.view == View::Crossing {
        s.fov = 0.740;
        return Transform::from_xyz(3.712, 1.942, -5.743)
            .looking_at(v(-0.336, 0.61, -10.416), Vec3::Y);
    }
    if s.view == View::Pulse {
        s.fov = 0.586;
        return Transform::from_xyz(0., 1.294, -2.48).looking_at(v(0., 1.3, -0.129), Vec3::Y);
    }
    if s.view == View::Frame {
        s.fov = 0.493;
        return Transform::from_xyz(-0.021, 1.463, -2.46).looking_at(v(0., 1.469, -0.042), Vec3::Y);
    }
    if s.view == View::Portrait {
        s.fov = 0.488;
        return Transform::from_xyz(-0.163, 1.698, -1.37)
            .looking_at(v(0.014, 1.701, -0.051), Vec3::Y);
    }
    if s.view == View::Lineup {
        s.fov = 0.617;
        return Transform::from_xyz(0., 1.079, -3.69).looking_at(v(0., 1.013, 0.), Vec3::Y);
    }
    if s.view == View::Kit {
        s.fov = 0.695;
        return Transform::from_xyz(-0.068, 0.853, -3.18).looking_at(v(0., 1.026, 0.), Vec3::Y);
    }
    if s.view == View::Sky && g.teams.bell() {
        s.fov = 1.19;
        let at = v(3.44, 2.9, 3.73) * g.field().stretch();
        return Transform::from_translation(at).looking_at(at + v(-0.19, 1.74, -0.43), Vec3::Y);
    }
    if s.view == View::Sky {
        s.fov = 1.035;
        let at = v(1.5, 4.4, 17.) * g.field().scale().max(1.);
        return Transform::from_translation(at).looking_at(at + v(-0.18, 0.418, -1.), Vec3::Y);
    }
    if s.view == View::Arena && g.teams.fusebox() {
        s.fov = 1.091;
        return Transform::from_translation(v(12.77, 18.4, 21.84) * g.field().scale())
            .looking_at(v(-1.64, 0.65, -2.12), Vec3::Y);
    }
    if s.view == View::Arena && g.teams.bell() {
        s.fov = 1.262;
        return Transform::from_translation(v(6.63, 28.7, 20.7) * g.field().stretch())
            .looking_at(v(-1.2, 1.1, -0.62), Vec3::Y);
    }
    if s.view == View::Arena && g.teams.lantern() {
        s.fov = 1.13;
        return Transform::from_translation(v(5.82, 15.52, 24.85) * g.field().scale())
            .looking_at(v(-1.12, 2.9, -1.42), Vec3::Y);
    }
    if s.view == View::Arena && g.teams.siltglass() {
        s.fov = 1.191;
        return Transform::from_translation(v(12.84, 24.92, 24.8) * g.field().scale())
            .looking_at(v(-2.37, 0., -2.91), Vec3::Y);
    }
    if s.view == View::Arena && g.teams.perihelion() {
        s.fov = 1.19;
        return Transform::from_translation(v(7.4, 18.8, 27.2) * g.field().scale())
            .looking_at(v(-2.2, 1., -2.3), Vec3::Y);
    }
    if s.view == View::Arena && g.teams.ravel() {
        s.fov = 1.141;
        return Transform::from_translation(v(12., 23.15, 29.) * g.field().scale())
            .looking_at(v(-2., 2.2, -2.42), Vec3::Y);
    }
    if s.view == View::Arena && s.stadium {
        s.fov = 1.108;
        return Transform::from_translation(v(14., 22.5, 29.) * g.field().scale().max(1.))
            .looking_at(v(-2., 5.5, -4.), Vec3::Y);
    }
    if s.view == View::Arena {
        s.fov = 1.09;
        return Transform::from_translation(v(15., 14., 24.) * g.field().scale())
            .looking_at(v(-2., 2.5, -4.), Vec3::Y);
    }
    let speed = flat(r.v).length();
    let wall_roll = if r.wall_running {
        r.surface.dot(Quat::from_rotation_y(s.yaw) * Vec3::X) * -0.16
    } else {
        0.
    };
    let lerp = (dt * 12.).min(1.);
    s.roll += (wall_roll - s.roll) * lerp;
    s.eye += ((r.eye().y - r.p.y) - s.eye) * lerp;
    let focus = if r.rhythm.focus { 20. } else { 0. };
    s.fov += ((74. - focus + s.front.fov_steps as f32 * 4.).to_radians()
        + 0.165 * (speed / 28.).min(1.)
        - s.fov)
        * lerp;
    s.bob += dt * speed * 1.17;
    s.motion += ((if r.grounded { speed.min(16.) / 16. } else { 0. }) - s.motion) * lerp;
    let t = s.elapsed;
    let shake = if s.smoothing { g.shake * 0.068 } else { 0. };
    let up = if s.smoothing {
        s.bob.sin() * s.motion * 0.026
    } else {
        0.
    };
    let eye = r.p + Vec3::Y * (s.eye + up) + s.view_offset;
    let rot = Quat::from_euler(
        EulerRot::YXZ,
        s.yaw + shake * (t * 89.).sin(),
        s.pitch + shake * (t * 67.).cos(),
        if s.smoothing { s.roll } else { 0. },
    );
    if r.down > 0. {
        let z = if team(s.local) == 0 { 24. } else { -24. } * g.field().scale();
        return Transform::from_xyz(0., 10., z).looking_at(g.ball.pos, Vec3::Y);
    }
    if g.mode == Mode::Convoy {
        let aim = rot * Vec3::NEG_Z;
        let pivot = r.p + Vec3::Y * 1.16 + s.view_offset;
        let chase = -aim * 5.28 + Vec3::Y * 1.41;
        let dir = chase.normalize();
        let position = g
            .arena
            .ray(pivot, dir, chase.length())
            .map_or(pivot + chase, |(_, hit)| hit - dir * 0.21);
        return Transform::from_translation(position).looking_at(pivot + aim * 9.2, Vec3::Y);
    }
    Transform::from_translation(eye).with_rotation(rot)
}

type Visual<'w> = (
    &'w Part,
    &'w mut Transform,
    &'w mut Visibility,
    &'w mut Mesh3d,
    Option<&'w mut bevy::camera::visibility::VisibilityRange>,
);
type OrbitCamera<'w> = (&'w mut Transform, &'w mut Projection);
/// A joining client, local preview, and host all see the same bank stadium.
/// Keep an explicit stadium venue override for standard and duel layouts.
pub fn venue(
    s: Res<Session>,
    g: Res<Match>,
    mut ambient: ResMut<AmbientLight>,
    mut lamps: Query<&mut DirectionalLight>,
    mut last: Local<Option<Venue>>,
) {
    let site = crate::deck::Layout::new(g.teams.course(), s.stadium).site;
    let stadium = site == Venue::Stadium;
    let salt = site == Venue::Siltglass;
    let archive = site == Venue::Archive;
    let rain = site == Venue::Station;
    if *last == Some(site) {
        return;
    }
    *last = Some(site);
    ambient.brightness = if archive {
        183.
    } else if rain {
        174.
    } else if salt {
        256.
    } else if stadium {
        205.
    } else {
        146.
    };
    for mut light in &mut lamps {
        light.illuminance = match (stadium, light.color == rgb(0xffcf9d)) {
            (true, true) => 5290.,
            (true, false) => 5680.,
            (false, true) if archive => 4580.,
            (false, false) if archive => 3220.,
            (false, true) if rain => 2260.,
            (false, false) if rain => 4730.,
            (false, true) if salt => 9700.,
            (false, false) if salt => 4350.,
            (false, true) => 10500.,
            (false, false) => 2550.,
        }
    }
}

#[derive(Default)]
pub struct MotionLayers {
    animation: crate::kinetics::Animator,
    springs: crate::fleet::Springs,
    detail: crate::gear::Detail,
    cut: crate::chase::Cutaway,
}

#[allow(clippy::too_many_arguments)]
pub fn sync(
    mut cast: ResMut<crate::stride::Cast>,
    mut s: ResMut<Session>,
    g: Res<Match>,
    time: Res<Time>,
    mut layers: Local<MotionLayers>,
    mut lights: Query<&mut Visibility, (With<Studio>, Without<Part>)>,
    mut cameras: Query<OrbitCamera<'_>, (With<PilotCamera>, Without<Part>)>,
    fleet: Res<crate::fleet::Library>,
    mut pieces: Query<Visual<'_>, Without<PilotCamera>>,
) {
    let MotionLayers {
        animation,
        springs,
        detail,
        cut,
    } = &mut *layers;
    let dt = if s.strip {
        crate::game::STRIP_JUMP as f32 * accelerated::sim::DT
    } else if s.capture.is_some() {
        1. / 60.
    } else {
        time.delta_secs().min(0.08)
    };
    let studio = s.lobby() || s.view.studio();
    let site = crate::deck::Layout::new(g.teams.course(), s.stadium).site;
    let stadium = site == Venue::Stadium;
    for mut vis in &mut lights {
        let next = if studio {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
        if *vis != next {
            *vis = next;
        }
    }
    s.camera = viewpoint(&mut s, &g, dt);
    for (mut tf, mut proj) in &mut cameras {
        *tf = s.camera;
        if let Projection::Perspective(p) = &mut *proj {
            p.fov = s.fov;
            p.near = 0.032;
            p.far = 285. * g.field().scale().max(1.);
        }
    }
    let local = s.local;
    let me = g.runners[local];
    let carrying = g.ball.holder == Some(local);
    let hands = g.mode != Mode::Convoy
        && !s.lobby()
        && s.view == View::Play
        && me.down <= 0.
        && !s.connecting();
    let t = s.elapsed;
    let poses: [Option<Transform>; ATHLETES] = std::array::from_fn(|i| pose(&g, &s, i));
    let frozen = (s.screen == crate::game::Screen::Paused && !s.online())
        || g.winner.is_some()
        || g.countdown > 0.;
    cast.sample(&g, &poses, if frozen { 0. } else { dt }, s.subtick());
    let motion = animation.sample(&s, me, carrying, hands, dt);
    let open_left =
        !carrying && (matches!(me.rig, Rig::Nocturne | Rig::Shear) || me.hook.is_some());
    let tilts = springs.sample(&g, dt, s.smoothing && !studio);
    let mut vehicles = [None; ATHLETES];
    if g.mode == Mode::Convoy && !studio {
        for (i, body) in vehicles.iter_mut().enumerate().take(g.count()) {
            let rider = g.runners[i];
            if !g.active(i) || rider.ride.driver.is_some() {
                continue;
            }
            let mut p = rider.p;
            if i == local && s.view == View::Play {
                p += s.view_offset;
            }
            let yaw = (-rider.aim.x).atan2(-rider.aim.z);
            let tilt = tilts[i];
            *body =
                Some(
                    Transform::from_translation(p + Vec3::Y * tilt.y)
                        .with_rotation(Quat::from_euler(EulerRot::YXZ, yaw, tilt.x, tilt.z)),
                );
        }
    }
    detail.sample(
        &g,
        &vehicles,
        &tilts,
        s.camera.translation,
        if frozen { 0. } else { dt },
    );
    let grip = |sign: f32, attachment: bool| s.camera * motion.pose(sign, attachment);
    let levels = cut.sample(
        &g,
        local,
        s.camera.translation,
        me.p + s.view_offset + Vec3::Y * 0.8,
        dt,
        s.view == View::Play && !studio,
    );
    for (part, mut tf, mut vis, mut mesh, range) in &mut pieces {
        let next = match *part {
            // A visual response to a replicated burst, never a local hit guess.
            // Airborne strikes and shattered floors use the free-space shock.
            Part::Echo(i, side) => g
                .impacts
                .get(i)
                .filter(|b| {
                    !studio
                        && b.side == side
                        && (b.radius - accelerated::circuit::PULSE_RADIUS).abs() < 0.02
                        && b.t < 0.161
                })
                .and_then(|b| {
                    let (owner, floor) = g.arena.ray(b.p + Vec3::Y * 0.25, Vec3::NEG_Y, 2.7)?;
                    let normal = (Vec3::Y - g.arena.tiles[owner].grade).normalize();
                    let u = ((b.t + s.subtick()) / 0.161).clamp(0., 1.);
                    let radius = 1.315 + 1.47 * (1. - (1. - u) * (1. - u));
                    Some(
                        Transform::from_translation(floor + normal * 0.083)
                            .with_rotation(Quat::from_rotation_arc(Vec3::Y, normal))
                            .with_scale(v(radius, (1. - u) * 1.23, radius)),
                    )
                }),
            Part::Ocean => (!studio && site == Venue::Siltglass)
                .then(|| Transform::from_xyz(0., -7.12 * g.field().scale().max(1.), 0.)),
            Part::Dome(which) => (!studio && which == site).then(|| {
                Transform::from_translation(s.camera.translation)
                    .with_scale(Vec3::splat(g.field().scale().max(1.)))
            }),
            Part::Bay => studio.then(Transform::default),
            Part::Tile(..) | Part::Goal(_) | Part::Sky(_) | Part::Relay(_) if studio => None,
            Part::Rig(_, _) if s.view.studio() => None,
            Part::Goal(side) => Some(
                Transform::from_translation(flat(g.gate(1 - side))).with_scale(g.field().stretch()),
            ),
            Part::Lamps if studio || !stadium => None,
            Part::Sky(which) if which != site => None,
            Part::Board(i, n) => (stadium && !studio && g.score[i] == n)
                .then(|| Transform::from_scale(Vec3::splat(g.field().scale().max(1.)))),
            Part::Sky(Venue::Archive) => Some(Transform::from_scale(g.field().stretch())),
            Part::Lamps | Part::Sky(_) => Some(Transform::from_scale(Vec3::splat(
                g.field().scale().max(1.),
            ))),
            Part::Tile(_, course) if course != g.teams.course() => None,
            Part::Tile(i, _) => {
                let tile = g.arena.tiles[i];
                tile.active().then(|| {
                    Transform::from_translation(tile.at).with_scale(
                        g.field().stretch()
                            * Vec3::splat(0.979 + 0.021 * (tile.hp / tile.hp_max()).clamp(0., 1.)),
                    )
                })
            }
            Part::Wheel(w) => detail.wheels.get(w).map(|wheel| {
                let h = fleet.wheel(wheel.paint, wheel.frame);
                if mesh.0 != *h {
                    mesh.0 = h.clone();
                }
                wheel.tf
            }),
            Part::Vehicle(i, module) => {
                let rider = g.runners[i];
                vehicles[i]
                    .filter(|_| module == 0 || rider.ride.lost & (1u8 << (module - 1)) == 0)
                    .inspect(|_| {
                        let h = if matches!(module, 1 | 2) && detail.live(i) {
                            fleet.rail(team(i), rider.ride.frame as usize, module)
                        } else {
                            fleet.get(
                                team(i),
                                rider.ride.frame,
                                module,
                                s.camera.translation.distance_squared(rider.p) > 28. * 28.,
                            )
                        };
                        if mesh.0 != *h {
                            mesh.0 = h.clone();
                        }
                    })
            }
            Part::Body(i) => poses[i],
            Part::Leg(i, _) if cast.live(i) => None,
            Part::Leg(i, sign) => poses[i].map(|base| {
                let r = g.runners[i];
                let stride = if studio {
                    0.
                } else if r.grounded {
                    (t * 13. + i as f32).sin() * (flat(r.v).length() / 14.).min(1.) * 0.59
                } else {
                    0.48
                };
                base * Transform::from_xyz(sign * 0.094, 1.064, 0.)
                    .with_rotation(Quat::from_rotation_x(stride * sign))
            }),
            Part::Rig(i, rig) => poses[i]
                .filter(|_| {
                    if s.lobby() {
                        s.front.rig == rig
                    } else {
                        g.runners[i].rig == rig && g.ball.holder != Some(i)
                    }
                })
                .map(|base| {
                    if let Some(tf) = cast.prop(i) {
                        return tf;
                    }
                    if rig == Rig::Nocturne && s.lobby() {
                        return base
                            * Transform::from_xyz(0.231, 1.103, -0.278)
                                .with_rotation(Quat::from_euler(EulerRot::YXZ, 0.41, 0.51, -2.37))
                                .with_scale(Vec3::splat(0.76));
                    }
                    if rig.emitter() {
                        return base
                            * Transform::from_xyz(0.231, 1.103, -0.278)
                                .with_rotation(Quat::from_euler(
                                    EulerRot::YXZ,
                                    if s.lobby() { -1.09 } else { -0.115 },
                                    -0.032,
                                    -0.03,
                                ))
                                .with_scale(Vec3::splat(0.78));
                    }
                    if s.lobby() && rig == Rig::Shear {
                        return base
                            * Transform::from_xyz(0.231, 1.103, -0.278)
                                .with_rotation(
                                    Quat::from_euler(EulerRot::YXZ, 0.16, -0.12, -2.41)
                                        * Quat::from_rotation_y(1.26),
                                )
                                .with_scale(Vec3::splat(0.83));
                    }
                    if s.lobby() || s.view.studio() {
                        return base
                            * Transform::from_xyz(0.231, 1.103, -0.278)
                                .with_rotation(Quat::from_euler(EulerRot::YXZ, 0.16, -0.12, -2.41))
                                .with_scale(Vec3::splat(0.83));
                    }
                    if rig == Rig::Pulse {
                        let (lift, drop) =
                            crate::kinetics::travel(rig, g.runners[i].swing, s.subtick(), false);
                        let up = -lift;
                        return base
                            * Transform::from_xyz(0.231, 1.103, -0.278)
                                .with_rotation(Quat::from_euler(
                                    EulerRot::YXZ,
                                    -0.12,
                                    -0.59 + up * 0.473 - 2.21 * drop,
                                    -0.49 + 0.41 * drop,
                                ))
                                .with_scale(crate::pulse::FORM * 0.825);
                    }
                    let a = g.runners[i].swing * 2.8;
                    base * Transform::from_xyz(0.231, 1.103, -0.278)
                        .with_rotation(Quat::from_euler(EulerRot::YXZ, -0.21, -0.64 - a, -0.49))
                        .with_scale(Vec3::splat(0.825))
                }),
            Part::Ribbon(k, side) => g
                .ribbons
                .get(k)
                .filter(|r| !s.lobby() && r.side == side)
                .and_then(|r| {
                    let eye = s.camera.translation;
                    let delta = r.end - r.start;
                    let dir = delta.try_normalize()?;
                    let len = delta.length();
                    // Trim either end inside the near-camera bubble so a narrow
                    // light strip never fills the screen on an incoming tag.
                    let start = r.start + dir * (1. - eye.distance(r.start)).max(0.);
                    let end = r.end - dir * (1. - eye.distance(r.end)).max(0.);
                    let closest = r.start + dir * dir.dot(eye - r.start).clamp(0., len);
                    if (end - start).dot(dir) < 0.01
                        || (eye.distance(closest) < 0.22
                            && eye.distance(r.start) > 1.
                            && eye.distance(r.end) > 1.)
                    {
                        return None;
                    }
                    let w = (1. - r.age * 10.).max(0.03)
                        * if r.rig == Rig::Aureole { 1.3 } else { 0.68 };
                    Some(
                        Transform::from_translation(start)
                            .looking_at(end, Vec3::Y)
                            .with_scale(v(w, w, start.distance(end))),
                    )
                }),
            Part::Wind(i) => poses[i].and_then(|base| {
                let r = g.runners[i];
                if studio || g.ball.holder == Some(i) {
                    return None;
                }
                if r.rhythm.wind > 0 {
                    if r.rig == Rig::Pulse
                        && let Some(prop) = cast.prop(i)
                    {
                        let u = 1.
                            - f32::from(r.rhythm.wind)
                                / f32::from(accelerated::circuit::PULSE_CONTACT_TICKS);
                        let radius = 0.155 + u * 0.125;
                        return Some(
                            Transform::from_translation(prop.transform_point(v(0., 0.546, -0.015)))
                                .with_rotation(prop.rotation * Quat::from_rotation_y(u * 1.9))
                                .with_scale(v(radius, 0.64, radius)),
                        );
                    }
                    return Some(
                        Transform::from_translation(base.translation + Vec3::Y * 1.1)
                            .with_scale(Vec3::splat(0.45 + 0.05 * (t * 49.).sin())),
                    );
                }
                if r.rig != Rig::Pulse {
                    return None;
                }
                // Highlight the physical contact under a nearby runner only on
                // a confirmed matching burst. Keep the projected scoring radius
                // at its original authority-defined center, further downcourt.
                let prop = cast.prop(i)?;
                let age =
                    accelerated::circuit::PULSE_SWING - accelerated::circuit::PULSE_AT - r.swing
                        + s.subtick();
                if !r.grounded
                    || !(-0.0021..0.093).contains(&age)
                    || !g.impacts.iter().any(|b| {
                        b.side == team(i)
                            && (b.radius - accelerated::circuit::PULSE_RADIUS).abs() < 0.02
                            && (b.t - age).abs() < 0.041
                            && b.p.distance_squared(r.mid()) < 11.56
                    })
                {
                    return None;
                }
                let (tile, floor) = g.arena.ray(
                    prop.transform_point(v(0., 0.754, -0.03)) + Vec3::Y * 0.23,
                    Vec3::NEG_Y,
                    0.69,
                )?;
                let normal = (Vec3::Y - g.arena.tiles[tile].grade).normalize();
                let u = age.max(0.) / 0.093;
                let radius = 0.24 + 0.56 * u;
                Some(
                    Transform::from_translation(floor + normal * 0.045)
                        .with_rotation(Quat::from_rotation_arc(Vec3::Y, normal))
                        .with_scale(v(radius, 0.94 * (1. - u), radius)),
                )
            }),
            Part::Cable(i) => g.runners[i]
                .hook
                .filter(|_| g.active(i) && !s.lobby())
                .map(|hook| {
                    let origin = if i == local && hands {
                        grip(-1., false).translation
                    } else {
                        g.runners[i].mid()
                    };
                    Transform::from_translation(origin)
                        .looking_at(hook.at, Vec3::Y)
                        .with_scale(v(1., 1., origin.distance(hook.at)))
                }),
            Part::Core => (!s.lobby() && !s.view.studio() && !(carrying && hands)).then(|| {
                let p = if let Some(i) = g.ball.holder {
                    g.runners[i].mid()
                        + g.runners[i].aim * 0.47
                        + Vec3::Y * if g.mode == Mode::Convoy { 1.16 } else { 0.21 }
                } else {
                    g.ball.pos
                };
                Transform::from_translation(p).with_rotation(Quat::from_euler(
                    EulerRot::YXZ,
                    t * 1.48,
                    0.4,
                    t,
                ))
            }),
            Part::Fragment(i) => g.arena.shards.get(i).map(|shard| {
                Transform::from_translation(shard.pos)
                    .with_rotation(Quat::from_scaled_axis(shard.spin * shard.age))
                    .with_scale(Vec3::splat(shard.size * ((2.6 - shard.age) * 2.65).min(1.)))
            }),
            Part::Scrape(i) => g
                .impacts
                .get(i)
                .filter(|b| {
                    g.mode == Mode::Convoy
                        && !studio
                        && (b.radius - accelerated::convoy::SCRAPE_RADIUS).abs() < 0.005
                        && b.t < 0.25
                })
                .map(|b| {
                    let u = ((b.t + s.subtick()) / 0.25).clamp(0., 1.);
                    let radius = 0.38 + 1.36 * (1. - (1. - u).powi(3));
                    let height = 1. + 0.31 * u;
                    Transform::from_translation(b.p + Vec3::Y * (0.11 + 0.37 * u - 0.53 * u * u))
                        .with_rotation(Quat::from_rotation_y(b.p.x + b.p.z))
                        .with_scale(v(radius, height, radius))
                }),
            Part::Shock(i, side) => g
                .impacts
                .get(i)
                .filter(|b| {
                    side == b.side
                        && !(g.mode == Mode::Convoy
                            && (b.radius - accelerated::convoy::SCRAPE_RADIUS).abs() < 0.005)
                        && s.camera.translation.distance(b.p) > b.radius * 1.02 + 0.15
                })
                .map(|b| {
                    let r = b.radius * (b.t / 0.36).clamp(0.03, 1.).sqrt();
                    Transform::from_translation(b.p).with_scale(v(r, r * 0.55, r))
                }),
            Part::Relay(sign) => (g.mode.relay() && !s.lobby()).then(|| {
                Transform::from_translation(g.relay(sign) - Vec3::Y * 1.34)
                    .with_rotation(Quat::from_rotation_y(t * 0.71))
            }),
            Part::FreePalm => (hands && open_left).then(|| s.camera * motion.palm(-1.)),
            Part::Palm(sign) => {
                (hands && (sign > 0. || !open_left)).then(|| s.camera * motion.palm(sign))
            }
            Part::Hand(sign) => hands.then(|| grip(sign, false)),
            Part::Equipped(Rig::Pulse, 0) if s.view == View::Pulse => {
                let rot = Quat::from_rotation_z(-0.921)
                    * Quat::from_rotation_y(std::f32::consts::PI + 0.83)
                    * Quat::from_rotation_x(-0.172);
                Some(
                    Transform::from_translation(
                        v(0., 1.30, -0.13) - rot * Vec3::Y * 0.341 * crate::pulse::FORM.y,
                    )
                    .with_rotation(rot)
                    .with_scale(crate::pulse::FORM),
                )
            }
            Part::Counter(i) => {
                (hands && !carrying && me.rig.emitter() && crate::dial::lit(me.rhythm, i))
                    .then(|| grip(1., true))
            }
            Part::Equipped(rig, side) => {
                (hands && me.rig == rig && !carrying && side == team(local)).then(|| grip(1., true))
            }
            Part::Carried => (hands && carrying).then(|| {
                s.camera
                    * Transform::from_xyz(0., -0.125, -0.29)
                        .with_scale(Vec3::splat(0.207))
                        .with_rotation(Quat::from_rotation_y(t * 0.94))
            }),
        };
        let desired = if let Some(new) = next {
            if let Some(mut fade) = range {
                let target = match *part {
                    Part::Wheel(w) => crate::chase::range(levels[detail.wheels[w].owner]),
                    Part::Vehicle(i, _) => crate::chase::range(levels[i]),
                    Part::Body(i) | Part::Leg(i, _) | Part::Rig(i, _) if levels[i] > 0 => {
                        crate::chase::range(levels[i])
                    }
                    _ => crate::chase::rider(),
                };
                if *fade != target {
                    *fade = target;
                }
            }
            if *tf != new {
                *tf = new;
            }
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
        if *vis != desired {
            *vis = desired;
        }
    }
}

type Outfit = (accelerated::equipment::Suit, bool, bool);

/// Rebuild only components whose twelve cosmetic indices changed. Materials are shared
/// across a runner's pieces; replacing a handle releases the previous cached asset.
#[allow(clippy::too_many_arguments)]
pub fn refresh_kit(
    mut commands: Commands,
    mut cast: ResMut<crate::stride::Cast>,
    g: Res<Match>,
    s: Res<Session>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut parts: Query<(
        Entity,
        &Part,
        &mut Mesh3d,
        &mut MeshMaterial3d<StandardMaterial>,
    )>,
    patina: Res<SuitPatina>,
    rigs: Res<RigProfiles>,
    mut known: Local<Vec<Option<Outfit>>>,
    mut last_local: Local<Option<usize>>,
) {
    known.resize(g.count(), None);
    let eye = g.runners[s.local].p;
    let mut selected = Vec::new();
    if !s.lobby() {
        for (i, slot) in known.iter().enumerate() {
            let d = eye.distance_squared(g.runners[i].p);
            let was_close = slot.is_some_and(|(_, high, _)| high);
            let limit = if was_close { 26.0 } else { 21.0 };
            if i != s.local && d < limit * limit && g.active(i) {
                selected.push((i, d * if was_close { 0.77 } else { 1. }));
            }
        }
        selected.sort_unstable_by(|a, b| a.1.total_cmp(&b.1));
    }
    let close = selected
        .iter()
        .take(10)
        .fold(1u128 << s.local, |bits, (i, _)| bits | (1u128 << i));
    let active = if !s.lobby() && !s.view.studio() && g.mode != Mode::Convoy {
        close & !(1u128 << s.local)
    } else {
        0
    };
    cast.retire(&mut commands, active, |entity| {
        if let Ok((_, _, mut mesh, _)) = parts.get_mut(entity) {
            mesh.0 = default();
        }
    });
    for (i, slot) in known.iter_mut().enumerate() {
        let animate = active & (1u128 << i) != 0;
        if s.lobby() && i != s.local {
            continue;
        }
        let high = close & (1u128 << i) != 0 || (s.view == View::Lineup && i < 3);
        let suit = if i == s.local && s.lobby() {
            s.front.suit
        } else {
            g.kits[i]
        };
        if *slot == Some((suit, high, animate))
            && animate == cast.live(i)
            && (i != s.local || *last_local == Some(i))
        {
            continue;
        }
        *slot = Some((suit, high, animate));
        let finish = suit.get(11);
        // At arm's length the sleeve should read as woven, not polished.
        let cuff = (i == s.local).then(|| {
            materials.add(StandardMaterial {
                base_color_texture: Some(patina.0.clone()),
                uv_transform: bevy::math::Affine2::from_scale(Vec2::splat(4.3)),
                metallic: [0.08, 0.03, 0.18][finish],
                perceptual_roughness: [0.74, 0.86, 0.64][finish],
                ..default()
            })
        });
        let finish = materials.add(StandardMaterial {
            base_color_texture: Some(patina.0.clone()),
            metallic: [0.29, 0.1, 0.68][finish],
            perceptual_roughness: [0.41, 0.84, 0.22][finish],
            ..default()
        });
        for (entity, part, mut mesh, mut mat) in &mut parts {
            let model = match *part {
                Part::Rig(j, rig) if i == j => {
                    mesh.0 =
                        if high { &rigs.near } else { &rigs.far }[team(i)][rig as usize].clone();
                    continue;
                }
                Part::Body(j) if i == j && animate => {
                    mesh.0 = cast.fit(&mut commands, &mut meshes, i, entity, suit);
                    mat.0 = finish.clone();
                    continue;
                }
                Part::Leg(j, _) if i == j && animate => continue,
                Part::Body(j) if i == j => {
                    if high {
                        art::suit(team(i), suit)
                    } else {
                        crate::finish::distant_body(team(i), suit)
                    }
                }
                Part::Leg(j, sign) if i == j => {
                    if high {
                        art::leg(team(i), sign, suit)
                    } else {
                        crate::finish::distant_leg(team(i), sign, suit)
                    }
                }
                Part::Palm(_) | Part::FreePalm if i == s.local => {
                    mat.0 = cuff.clone().expect("local glove liner");
                    continue;
                }
                Part::Hand(sign) if i == s.local => art::glove(sign, team(i), suit),
                _ => continue,
            };
            mesh.0 = meshes.add(model.finish());
            mat.0 = if matches!(*part, Part::Hand(_)) {
                cuff.clone().expect("only local hands have a liner")
            } else {
                finish.clone()
            };
        }
    }
    *last_local = Some(s.local);
}
