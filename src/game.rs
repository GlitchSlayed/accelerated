//! Native desktop shell. A key press is latched until a simulation tick consumes it.
use crate::{
    Options,
    front::{Action, Front, Nav, Panel},
    hud, scene, sound,
};
use accelerated::{
    network::{Client, Invite, PORT, ServerThread},
    sim::{DT, Input, Match, Mode, team},
};
use bevy::{
    input::{keyboard::KeyboardInput, mouse::AccumulatedMouseMotion},
    prelude::*,
    render::view::screenshot::{Capturing, Screenshot, save_to_disk},
    window::{CursorGrabMode, CursorOptions, PresentMode, PrimaryWindow},
};
use std::{io, net::SocketAddr};

#[derive(Default, Clone, Copy, PartialEq, Eq, Debug)]
pub enum Screen {
    #[default]
    Menu,
    Join,
    Room,
    Playing,
    Paused,
}
#[derive(Default, Clone, Copy, PartialEq, Eq)]
pub enum View {
    #[default]
    Play,
    Arena,
    Crossing,
    Stride,
    Motor,
    Sky,
    Kit,
    Portrait,
    Frame,
    Pulse,
    Lineup,
}
impl View {
    pub fn studio(self) -> bool {
        matches!(
            self,
            Self::Kit | Self::Frame | Self::Pulse | Self::Portrait | Self::Lineup
        )
    }
}
#[derive(Resource)]
pub struct Session {
    pub screen: Screen,
    pub front: Front,
    pub selected: Mode,
    pub room: String,
    pub status: String,
    pub server: Option<ServerThread>,
    pub client: Option<Client>,
    pub local: usize,
    pub demo: bool,
    pub view: View,
    pub capture: Option<String>,
    pub strip: bool,
    pub stadium: bool,
    pub yaw: f32,
    pub pitch: f32,
    pub roll: f32,
    pub eye: f32,
    pub hud: bool,
    pub sensitivity: f32,
    pub elapsed: f32,
    pub scores: bool,
    pub hints: bool,
    pub bob: f32,
    pub motion: f32,
    pub view_offset: Vec3,
    pub fov: f32,
    pub camera: Transform,
    pub smoothing: bool,
    frame: u32,
    accumulator: f32,
    held: Input,
}
impl Session {
    fn new(selected: Mode) -> Self {
        Self {
            screen: Screen::Menu,
            front: Front::default(),
            selected,
            room: String::new(),
            status: String::new(),
            server: None,
            client: None,
            local: 0,
            demo: false,
            view: View::Play,
            capture: None,
            strip: false,
            stadium: false,
            yaw: 0.,
            pitch: 0.,
            roll: 0.,
            eye: 1.56,
            hud: true,
            sensitivity: 0.00215,
            elapsed: 0.,
            scores: false,
            hints: false,
            bob: 0.,
            motion: 0.,
            view_offset: Vec3::ZERO,
            fov: 1.295,
            camera: Transform::default(),
            smoothing: true,
            frame: 0,
            accumulator: 0.,
            held: Input::default(),
        }
    }
    pub fn subtick(&self) -> f32 {
        if self.capture.is_some() {
            0.
        } else {
            self.accumulator.clamp(0., DT)
        }
    }
    pub fn capture_size(&self) -> (u32, u32) {
        if self.strip {
            (960, 540)
        } else if self.lobby() {
            (1280, 720)
        } else {
            (1920, 1080)
        }
    }
    pub fn online(&self) -> bool {
        self.client.is_some()
    }
    pub fn lobby(&self) -> bool {
        matches!(self.screen, Screen::Menu | Screen::Join | Screen::Room)
    }
    pub fn connecting(&self) -> bool {
        self.client.as_ref().is_some_and(|c| c.slot.is_none())
    }
    fn leave(&mut self, g: &mut Match) {
        self.client = None;
        self.server = None;
        self.demo = false;
        self.screen = Screen::Menu;
        self.local = 0;
        self.room.clear();
        self.status.clear();
        self.held = Input::default();
        self.accumulator = 0.;
        *g = Match::with_teams(self.selected, self.front.teams);
    }
    fn enter(&mut self, g: &mut Match) {
        *g = Match::with_teams(self.selected, self.front.teams);
        self.screen = Screen::Playing;
        g.kits[0] = self.front.suit;
        self.local = 0;
        self.status.clear();
        self.held = Input::default();
        self.yaw = 0.;
        self.pitch = 0.;
        self.accumulator = 0.;
        self.view = View::Play;
    }
    fn host(&mut self, g: &mut Match, address: SocketAddr) -> io::Result<()> {
        let server = ServerThread::lobby_with_teams(address, self.selected, self.front.teams)?;
        let mut client = Client::connect(&server.invite.local())?;
        client.suit = self.front.suit;
        self.room = server.invite.advertised().as_text();
        println!("Join: {}", self.room);
        self.enter(g);
        self.server = Some(server);
        self.screen = Screen::Room;
        self.client = Some(client);
        Ok(())
    }
    fn join(&mut self, g: &mut Match, invite: &Invite) -> io::Result<()> {
        let mut client = Client::connect(invite)?;
        client.suit = self.front.suit;
        self.enter(g);
        self.room.clear();
        self.client = Some(client);
        Ok(())
    }
    fn poll(&mut self, g: &mut Match) -> io::Result<()> {
        if self.server.as_ref().is_some_and(|s| !s.is_running()) {
            return Err(io::Error::other("Local room has stopped."));
        }
        if let Some(c) = self.client.as_mut() {
            let new = c.slot.is_none();
            c.poll(g)?;
            if c.timed_out() {
                return Err(io::Error::new(
                    io::ErrorKind::TimedOut,
                    "Room not found, full or expired. Check the invite.",
                ));
            }
            if let Some(i) = c.slot {
                self.local = i;
                self.selected = g.mode;
                self.front.teams = g.teams;
                if new {
                    self.front.page = i / 6;
                }
                if c.waiting {
                    self.screen = Screen::Room;
                } else if self.screen == Screen::Room {
                    self.screen = Screen::Playing;
                    self.held = Input::default();
                }
                if new {
                    self.yaw = if team(i) == 0 {
                        0.
                    } else {
                        std::f32::consts::PI
                    };
                    self.pitch = 0.;
                }
            }
        }
        Ok(())
    }
    fn error(&mut self, g: &mut Match, message: String) {
        self.leave(g);
        self.status = message;
    }
    pub fn aim(&self) -> Vec3 {
        Quat::from_euler(EulerRot::YXZ, self.yaw, self.pitch, 0.) * Vec3::NEG_Z
    }
}

/// Reproducible HUD capture, not a manually substituted gauge value. The
/// second runner issues the same input edge and cadence as a normal duel.
fn shield_study(view: &str) -> Match {
    use accelerated::{
        format::Teams,
        sim::{ATHLETES, Rig},
    };
    let mut game = Match::with_teams(Mode::Circuit, Teams::new(1).unwrap());
    for (i, runner) in game.runners.iter_mut().enumerate().take(2) {
        runner.guard = 0.;
        runner.p = Vec3::new(0., 0.02, 10. + 3. * i as f32);
        runner.rig = Rig::Glint;
    }
    let mut inputs = [Some(Input {
        aim: Vec3::NEG_Z,
        ..default()
    }); ATHLETES];
    let contacts = if view == "critical" { 9 } else { 8 };
    for _ in 0..=(contacts - 1) * 10 {
        inputs[1].as_mut().unwrap().trigger = true;
        game.tick_inputs(inputs);
    }
    inputs[1].as_mut().unwrap().trigger = false;
    for _ in 0..if view == "recovery" { 428 } else { 18 } {
        game.tick_inputs(inputs);
    }
    game
}

// A short two-skate approach. Only initial conditions are scripted; the
// simulation resolves contacts and generates any collision cues.
fn crossing_study(ticks: u32) -> Match {
    use accelerated::{format::Teams, sim::ATHLETES};
    let mut game = Match::with_teams(Mode::Convoy, Teams::new(1).unwrap());
    let mut inputs = [Some(Input::default()); ATHLETES];
    for (i, x, frame) in [(0, -1., 3), (1, 1., 9)] {
        let r = &mut game.runners[i];
        r.p = Vec3::new(x * 0.97, 0.02, -11.);
        r.aim = Vec3::new(x * 0.238, 0., 1.).normalize();
        r.v = Vec3::new(-x * 17.8, 0., 6.);
        r.ride.frame = frame;
        r.rig = r.ride.spec().rig;
        inputs[i] = Some(Input {
            aim: r.aim,
            wish: Vec3::Z,
            ..default()
        });
    }
    for _ in 0..ticks {
        game.tick_inputs(inputs);
    }
    game
}
// A single driver accelerates, cuts across the center stripe, then brakes.
// Identical input rules to a live Freight Relay match; the dolly is capture-only.
fn motor_tick(game: &mut Match) {
    let mut slots = [Some(Input::default()); accelerated::sim::ATHLETES];
    let cut = ((game.tick as f32 - 39.) * 0.043)
        .clamp(0., std::f32::consts::PI)
        .sin();
    let yaw = 0.29 * cut;
    let air = game.runners[0].ride.spec().drive == accelerated::convoy::Drive::Air;
    slots[0] = Some(Input {
        aim: Vec3::new(yaw.sin(), 0., -yaw.cos()),
        wish: if game.tick < 129 {
            Vec3::NEG_Z
        } else {
            Vec3::ZERO
        },
        // The moving preview uses the same lift input as a live passenger.
        jump: air && (22..101).contains(&game.tick),
        slide: game.tick >= 129,
        ..default()
    });
    game.tick_inputs(slots);
}
fn motor_study(ticks: u32, frame: u8) -> Match {
    let mut game = Match::new(Mode::Convoy);
    for r in &mut game.runners {
        r.down = 180.;
    }
    let r = &mut game.runners[0];
    r.p = Vec3::new(-0.76, 0., 26.);
    r.down = 0.;
    r.aim = Vec3::NEG_Z;
    r.ride.frame = frame;
    r.rig = r.ride.spec().rig;
    game.ball.pos = Vec3::new(0., 0.45, -25.);
    for _ in 0..ticks {
        motor_tick(&mut game);
    }
    game
}
// Follow slot one with a moving camera. Run normal server rules for the
// whole take. Other athletes sit out; only the input edges are scripted.
fn stride_tick(game: &mut Match) {
    let mut slots = [Some(Input::default()); accelerated::sim::ATHLETES];
    slots[1] = Some(Input {
        aim: Vec3::NEG_Z,
        wish: if game.tick < 65 || game.tick > 102 {
            Vec3::NEG_Z
        } else {
            Vec3::ZERO
        },
        strike: game.tick == 56,
        ..default()
    });
    game.tick_inputs(slots);
}
fn stride_study(ticks: u32) -> Match {
    let mut game = Match::new(Mode::Break);
    for r in &mut game.runners {
        r.down = 180.;
    }
    game.runners[0].p = Vec3::new(6., 0., 10.);
    game.runners[1].down = 0.;
    game.runners[1].p = Vec3::new(1.14, 0., 17.);
    game.runners[1].aim = Vec3::NEG_Z;
    game.ball.pos = Vec3::new(0., 0.45, -12.);
    for _ in 0..ticks {
        stride_tick(&mut game);
    }
    game
}
fn pulse_study(ticks: u32) -> Match {
    let mut game = Match::new(Mode::Break);
    for t in 0..ticks {
        game.tick_play(Some(Input {
            aim: Vec3::NEG_Z,
            strike: t == 101,
            ..default()
        }));
    }
    game
}

pub fn run(options: Options) -> io::Result<()> {
    let mut game = Match::with_teams(options.mode, options.teams);
    let mut s = Session::new(options.mode);
    s.front.teams = options.teams;
    s.front.touch = options.touch || cfg!(any(target_os = "android", target_os = "ios"));
    s.front.offline = s.front.touch || cfg!(target_arch = "wasm32");
    s.stadium = options.stadium;
    if options.capture.is_none() && !s.front.touch {
        s.front.load();
    }
    if options.host {
        s.host(&mut game, options.address())?;
    } else if let Some(invite) = options.join.as_ref() {
        s.join(&mut game, invite)?;
    } else if options.demo || options.capture.is_some() {
        if options.view == "join" {
            // Documentation-only TEST-NET-1 address. No session or socket.
            s.screen = Screen::Join;
            s.room = "192.0.2.45:38130#23456789abcdefgh".into();
            s.status = "Example invite. No connection made.".into();
        } else if matches!(options.view.as_str(), "wardrobe" | "nocturne") {
            s.front.focus(Panel::Kit, 1);
            s.front.slot = 0;
            s.front.preview = 2;
            s.front.suit = accelerated::equipment::Suit::preset(2);
            s.front.turn = 0;
            s.front.rig = accelerated::sim::Rig::Shear;
            if options.view == "nocturne" {
                s.front.focus(Panel::Kit, 3);
                s.front.suit = accelerated::equipment::Suit::preset(1);
                s.front.preview = 1;
                s.front.rig = accelerated::sim::Rig::Nocturne;
            }
        } else if options.view != "menu" {
            s.enter(&mut game);
            s.demo = options.demo;
            s.view = match options.view.as_str() {
                "kit" => View::Kit,
                "frame" => View::Frame,
                "pulse" => View::Pulse,
                "portrait" => View::Portrait,
                "lineup" => View::Lineup,
                "arena" => {
                    if (s.stadium || game.teams.course() != accelerated::format::Course::Standard)
                        && options.capture.is_some()
                    {
                        s.hud = false;
                    }
                    View::Arena
                }
                "motor" | "motor-sequence" => {
                    s.hud = false;
                    View::Motor
                }
                "stride" | "stride-sequence" => {
                    s.hud = false;
                    View::Stride
                }
                "crossing" => {
                    s.hud = false;
                    View::Crossing
                }
                "sky" => {
                    s.hud = false;
                    View::Sky
                }
                _ => View::Play,
            };
            if s.view == View::Lineup {
                game = Match::new(Mode::Break);
            }
            if options.capture.is_some() {
                if let Some(frame) = options.frame {
                    game.runners[0].ride.frame = frame;
                    game.runners[0].rig = game.runners[0].ride.spec().rig;
                }
                let tick = options
                    .tick
                    .unwrap_or(if s.view == View::Play { 97 } else { 134 });
                if !s.view.studio() {
                    if matches!(s.view, View::Stride | View::Motor) {
                        s.strip = options.view.ends_with("-sequence");
                        if s.strip
                            && let Some(dir) = &options.capture
                        {
                            std::fs::create_dir(dir)?;
                        }
                        game = if s.view == View::Motor {
                            motor_study(
                                options.tick.unwrap_or(if s.strip { 10 } else { 82 }),
                                options.frame.unwrap_or(1),
                            )
                        } else {
                            stride_study(options.tick.unwrap_or(if s.strip { 20 } else { 82 }))
                        };
                    } else if matches!(options.view.as_str(), "cadence" | "cadence-wide") {
                        if options.view == "cadence-wide" {
                            s.front.fov_steps = 5;
                            s.fov = 94_f32.to_radians();
                        }
                        s.strip = true;
                        if let Some(dir) = &options.capture {
                            std::fs::create_dir(dir)?;
                        }
                        game = pulse_study(75);
                    } else if let Some(name) = options.view.strip_prefix("field-") {
                        let rig = accelerated::circuit::RIGS
                            .into_iter()
                            .find(|r| r.title().eq_ignore_ascii_case(name))
                            .expect("validated capture variant");
                        // Hold a light stream, or send regular input edges to
                        // the phrase/charge rigs. Heat, trace and vent indicators
                        // come from the match, not a substituted display value.
                        for step in 0..tick.max(1) {
                            game.tick_play(Some(Input {
                                slot: rig as u8 + 1,
                                trigger: rig.emitter() && step > 40,
                                strike: rig.emitter() && step > 40 && (step - 41) % 66 == 0,
                                aim: game.runners[0].aim,
                                ..default()
                            }));
                        }
                    } else if s.view == View::Crossing {
                        game = crossing_study(options.tick.unwrap_or(12));
                    } else if options.view == "swing" {
                        game =
                            pulse_study(options.tick.unwrap_or(
                                102 + u32::from(accelerated::circuit::PULSE_CONTACT_TICKS),
                            ));
                    } else if matches!(options.view.as_str(), "breach" | "critical" | "recovery") {
                        game = shield_study(&options.view);
                    } else {
                        for _ in 0..tick {
                            game.tick_play(None);
                        }
                    }
                    let r = game.runners[0];
                    s.yaw = (-r.aim.x).atan2(-r.aim.z);
                    s.pitch = r.aim.y.clamp(-1., 1.).asin() - 0.065;
                }
                s.elapsed = tick as f32 * DT;
            }
        }
        s.capture = options.capture;
    }
    let offscreen = s.capture.is_some();
    let mut app = App::new();
    let plugins = DefaultPlugins.set(WindowPlugin {
        primary_window: (!offscreen).then(|| Window {
            title: "ACCELERATED   //   Orbitbreak".into(),
            canvas: cfg!(target_arch = "wasm32").then(|| "#accelerated".to_owned()),
            fit_canvas_to_parent: cfg!(target_arch = "wasm32"),
            mode: if cfg!(any(target_os = "android", target_os = "ios")) {
                bevy::window::WindowMode::BorderlessFullscreen(
                    bevy::window::MonitorSelection::Primary,
                )
            } else {
                default()
            },
            resizable: !cfg!(any(target_os = "android", target_os = "ios")),
            resolution: (1280, 720).into(),
            present_mode: PresentMode::AutoNoVsync,
            ..default()
        }),
        exit_condition: if offscreen {
            bevy::window::ExitCondition::DontExit
        } else {
            bevy::window::ExitCondition::OnAllClosed
        },
        ..default()
    });
    if offscreen {
        app.add_plugins(
            plugins
                .set(bevy::render::RenderPlugin {
                    synchronous_pipeline_compilation: true,
                    ..default()
                })
                .disable::<bevy::winit::WinitPlugin>()
                .disable::<bevy::audio::AudioPlugin>()
                .disable::<bevy::gilrs::GilrsPlugin>(),
        )
        .init_asset::<AudioSource>()
        .add_plugins(bevy::app::ScheduleRunnerPlugin::run_loop(
            std::time::Duration::from_secs_f32(DT),
        ));
    } else {
        app.add_plugins(plugins);
    }
    #[cfg(all(feature = "browser", target_arch = "wasm32"))]
    app.add_systems(Update, browser_ready);
    crate::horizon::install(&mut app);
    app.insert_resource(s)
        .insert_resource(game)
        .insert_resource(ClearColor(Color::srgb(0.024, 0.051, 0.089)))
        .add_systems(
            Startup,
            (
                scene::setup,
                hud::setup,
                sound::setup,
                crate::touch::setup,
                crate::stride::stage,
            ),
        )
        .add_systems(
            Update,
            (
                advance.run_if(interactive),
                strip_step,
                scene::refresh_kit,
                crate::deck::select,
                crate::deck::mount,
                crate::deck::mount_fleet,
                crate::deck::update_signals,
                scene::venue,
                scene::sync,
                crate::stride::joints,
                hud::sync,
                crate::touch::sync,
                sound::update,
                capture,
            )
                .chain(),
        )
        .run();
    Ok(())
}

#[allow(clippy::too_many_arguments)]
fn advance(
    mut session: ResMut<Session>,
    mut game: ResMut<Match>,
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    motion: Res<AccumulatedMouseMotion>,
    mut typing: MessageReader<KeyboardInput>,
    mut cursor: Single<&mut CursorOptions, With<PrimaryWindow>>,
    window: Single<&Window, With<PrimaryWindow>>,
    mut exit: MessageWriter<AppExit>,
    pads: Query<&Gamepad>,
    touches: Res<Touches>,
    mut gestures: Local<crate::touch::Gestures>,
    #[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
    mut clipboard: Local<crate::invites::Bridge>,
) {
    let s = &mut *session;
    let g = &mut *game;
    let dt = time.delta_secs().min(0.12);
    if s.capture.is_some() {
        return;
    }
    s.elapsed += dt;
    let touch = gestures.read(s, g, &touches, window.size());
    let hit = |k| keys.just_pressed(k) || touch.hit(k);
    let held = |k| keys.pressed(k) || touch.held(k);
    let pad = pads.iter().next();
    s.front.pad = pad.is_some();
    let tapped = |b| pad.is_some_and(|p| p.just_pressed(b));
    let pushed = |b| pad.is_some_and(|p| p.pressed(b));
    let analog = |axis: GamepadAxis| {
        pad.and_then(|p| p.get(axis))
            .filter(|x| x.abs() > 0.18)
            .unwrap_or(0.)
    };
    use GamepadButton as G;
    let accept = hit(KeyCode::Enter) || hit(KeyCode::NumpadEnter) || tapped(G::South);
    let esc = hit(KeyCode::Escape)
        || tapped(G::Start)
        || (s.screen != Screen::Playing && tapped(G::East));
    if s.screen != Screen::Join {
        typing.clear();
    }
    if let Err(e) = s.poll(g) {
        s.error(g, e.to_string());
    }
    #[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
    let accept = {
        let handled = clipboard.update(s, &keys, window.focused);
        if handled.typing {
            typing.clear();
        }
        accept && !handled.accept && !clipboard.reading()
    };
    if hit(KeyCode::F1) || (s.lobby() && tapped(G::North)) {
        s.hints = !s.hints;
    }
    if hit(KeyCode::F2) {
        s.smoothing = !s.smoothing;
    }
    if hit(KeyCode::F3) {
        s.hud = !s.hud;
    }
    if hit(KeyCode::BracketLeft) {
        s.sensitivity = (s.sensitivity - 0.0002).max(0.00035);
    }
    if hit(KeyCode::BracketRight) {
        s.sensitivity = (s.sensitivity + 0.0002).min(0.009);
    }
    if s.screen != Screen::Join
        && (s.lobby() || s.scores || s.screen == Screen::Paused || g.winner.is_some())
    {
        let pages = g.count().div_ceil(6);
        if hit(KeyCode::PageUp) || tapped(G::LeftTrigger2) {
            s.front.page = (s.front.page + pages - 1) % pages;
        }
        if hit(KeyCode::PageDown) || tapped(G::RightTrigger2) {
            s.front.page = (s.front.page + 1) % pages;
        }
    }
    let click = mouse.just_pressed(MouseButton::Left) || touch.point.is_some() || touch.start_fire;
    let mut entered = false;
    match s.screen {
        Screen::Join => {
            for key in typing.read().filter(|e| e.state.is_pressed()) {
                let before = s.room.len();
                if let Some(text) = key.text.as_ref() {
                    for ch in text
                        .chars()
                        .filter(|c| c.is_ascii_alphanumeric() || ".:#/[]".contains(*c))
                    {
                        if s.room.len() < 90 {
                            s.room.push(ch);
                        }
                    }
                }
                if key.key_code == KeyCode::Backspace {
                    s.room.pop();
                }
                if s.room.len() != before {
                    #[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
                    clipboard.cancel();
                    s.status.clear();
                }
            }
            if esc {
                s.screen = Screen::Menu;
                s.status.clear();
                s.room.clear();
            } else if accept {
                match s.room.parse::<Invite>() {
                    Ok(invite) => match s.join(g, &invite) {
                        Ok(()) => entered = true,
                        Err(e) => s.status = e.to_string(),
                    },
                    Err(e) => s.status = e,
                }
            }
        }
        Screen::Menu => {
            let viewport = Vec2::new(window.width(), window.height());
            let factor = (viewport.x / 1280.).min(viewport.y / 720.).max(0.25);
            let cursor = window
                .cursor_position()
                .map(|p| (p - viewport * 0.5) / factor + Vec2::new(640., 360.));
            let nav = Nav {
                back: esc,
                next: hit(KeyCode::ArrowDown) || tapped(G::DPadDown),
                prev: hit(KeyCode::ArrowUp) || tapped(G::DPadUp),
                left: hit(KeyCode::ArrowLeft) || tapped(G::DPadLeft),
                right: hit(KeyCode::ArrowRight) || tapped(G::DPadRight),
                accept,
                click,
                pointer: touch.point.or(cursor),
                hotkey: [
                    KeyCode::Digit1,
                    KeyCode::Digit2,
                    KeyCode::Digit3,
                    KeyCode::Digit4,
                    KeyCode::Digit5,
                    KeyCode::Digit6,
                ]
                .into_iter()
                .position(hit),
            };
            if s.front.panel == Panel::Kit {
                let step = i32::from(hit(KeyCode::KeyD) || tapped(G::RightTrigger))
                    - i32::from(hit(KeyCode::KeyA) || tapped(G::LeftTrigger));
                s.front.turn = (s.front.turn + step).rem_euclid(8);
                if nav.next || nav.prev || nav.left || nav.right {
                    s.status.clear();
                }
            }
            let before_teams = s.front.teams;
            let old = s.selected;
            let action = if !s.front.offline && hit(KeyCode::KeyH) {
                Action::Host
            } else if !s.front.offline && hit(KeyCode::KeyJ) {
                Action::Join
            } else if s.hints {
                if esc {
                    s.hints = false;
                }
                Action::Stay
            } else {
                s.front
                    .navigate(nav, &mut s.selected, &mut s.sensitivity, &mut s.smoothing)
            };
            if !s.front.teams.course().allows(s.selected) {
                s.front.teams = s.front.teams.standard();
            }
            if (hit(KeyCode::KeyM) || tapped(G::RightTrigger))
                && !s.hints
                && matches!(s.front.panel, Panel::Home | Panel::Playlists | Panel::Host)
            {
                s.front.teams = s.front.teams.next_court(s.selected);
            }
            if old != s.selected || before_teams != s.front.teams {
                s.front.page = 0;
                s.status.clear();
                *g = Match::with_teams(s.selected, s.front.teams);
            }
            match action {
                Action::Play => {
                    s.enter(g);
                    entered = true;
                }
                Action::Help => s.hints = true,
                Action::Save => {
                    s.status = if s.front.touch {
                        "Loadout applied to this session.".into()
                    } else if s.front.save().is_ok() {
                        "Loadout saved for the next session.".into()
                    } else {
                        "Loadout storage unavailable.".into()
                    }
                }
                Action::Join => {
                    s.screen = Screen::Join;
                    s.room.clear();
                    s.status.clear();
                }
                Action::Host => match s.host(g, SocketAddr::from(([0, 0, 0, 0], PORT))) {
                    Ok(()) => entered = true,
                    Err(e) => s.status = e.to_string(),
                },
                Action::Exit => {
                    exit.write(AppExit::Success);
                    return;
                }
                Action::Stay => {}
            }
        }
        Screen::Room => {
            if esc {
                s.leave(g);
                s.front.focus(Panel::Home, 0);
            } else if (accept || click)
                && !s.connecting()
                && let Some(server) = &s.server
            {
                server.launch();
            }
        }
        Screen::Paused => {
            if hit(KeyCode::KeyM) || tapped(G::West) {
                s.leave(g);
            } else if esc || accept || click {
                s.status.clear();
                s.screen = Screen::Playing;
                entered = true;
            }
        }
        Screen::Playing => {
            if s.front.touch && g.winner.is_some() && hit(KeyCode::KeyM) {
                s.leave(g);
            } else if esc || (!window.focused && !s.demo && s.frame > 12) {
                s.screen = Screen::Paused;
                s.held = Input::default();
            } else if g.winner.is_some() && !s.online() && accept {
                s.enter(g);
                entered = true;
            }
            if s.demo && hit(KeyCode::KeyV) {
                s.view = if s.view == View::Arena {
                    View::Play
                } else {
                    View::Arena
                };
            }
        }
    }
    s.frame += 1;
    let live = s.screen == Screen::Playing && !s.demo;
    let lock = live && g.winner.is_none() && !s.front.touch;
    let desired = if lock {
        CursorGrabMode::Locked
    } else {
        CursorGrabMode::None
    };
    if cursor.grab_mode != desired {
        cursor.grab_mode = desired;
        cursor.visible = !lock;
    }
    s.scores = held(KeyCode::Tab) || pushed(G::Select);
    if (s.lobby() && s.screen != Screen::Room) || (s.screen == Screen::Paused && !s.online()) {
        return;
    }
    if live && !entered {
        let look = motion.delta + touch.aim * 2.6;
        s.yaw -= look.x * s.sensitivity + analog(GamepadAxis::RightStickX) * dt * 3.5;
        let flip = if s.front.invert { -1. } else { 1. };
        s.pitch = (s.pitch
            + flip * (analog(GamepadAxis::RightStickY) * dt * 2.6 - look.y * s.sensitivity))
            .clamp(-1.48, 1.48);
        let axis = |plus, minus| f32::from(u8::from(held(plus))) - f32::from(u8::from(held(minus)));
        let wish = Quat::from_rotation_y(s.yaw)
            * Vec3::new(
                axis(KeyCode::KeyD, KeyCode::KeyA)
                    + analog(GamepadAxis::LeftStickX)
                    + touch.movement.x,
                0.,
                axis(KeyCode::KeyS, KeyCode::KeyW) - analog(GamepadAxis::LeftStickY)
                    + touch.movement.y,
            );
        s.held.wish = wish.normalize_or_zero();
        s.held.aim = s.aim();
        s.held.jump |= hit(KeyCode::Space)
            || tapped(G::South)
            || (g.mode == Mode::Convoy && (held(KeyCode::Space) || pushed(G::South)));
        s.held.dash |= hit(KeyCode::ShiftLeft) || hit(KeyCode::ShiftRight) || tapped(G::LeftThumb);
        s.held.slide = held(KeyCode::ControlLeft) || held(KeyCode::KeyC) || pushed(G::East);
        s.held.switch |= hit(KeyCode::KeyQ) || tapped(G::West);
        s.held.grapple = mouse.pressed(MouseButton::Right)
            || held(KeyCode::KeyE)
            || pushed(G::LeftTrigger2)
            || pushed(G::LeftTrigger);
        s.held.pass |= hit(KeyCode::KeyF) || tapped(G::North);
        s.held.focus = held(KeyCode::KeyZ) || pushed(G::RightThumb);
        s.held.trigger = touch.fire || mouse.pressed(MouseButton::Left) || pushed(G::RightTrigger2);
        if let Some(k) = [
            KeyCode::Digit1,
            KeyCode::Digit2,
            KeyCode::Digit3,
            KeyCode::Digit4,
            KeyCode::Digit5,
            KeyCode::Digit6,
            KeyCode::Digit7,
            KeyCode::Digit8,
            KeyCode::Digit9,
            KeyCode::Digit0,
        ]
        .into_iter()
        .position(hit)
        {
            s.held.slot = k as u8 + 1;
        }
        s.held.strike |= click || tapped(G::RightTrigger2) || tapped(G::RightTrigger);
    }
    s.accumulator += dt;
    while s.accumulator >= DT {
        s.accumulator -= DT;
        let input = if live { s.held } else { Input::default() };
        if let Some(c) = s.client.as_mut() {
            if let Err(e) = c.step(g, input) {
                s.error(g, e.to_string());
                return;
            }
            s.view_offset = c.visual_offset();
        } else {
            s.view_offset = Vec3::ZERO;
            g.tick_play(if s.demo { None } else { Some(input) });
        }
        s.held.jump = false;
        s.held.dash = false;
        s.held.switch = false;
        s.held.slot = 0;
        s.held.pass = false;
        s.held.strike = false;
    }
    if s.demo {
        let aim = g.runners[s.local].aim;
        s.yaw = (-aim.x).atan2(-aim.z);
        s.pitch = aim.y.clamp(-1., 1.).asin() - 0.052;
        if g.winner.is_some() {
            *g = Match::with_teams(s.selected, s.front.teams);
        }
    }
    if g.winner.is_some() && !s.online() && hit(KeyCode::KeyM) {
        s.leave(g);
    }
}

const STRIP_FRAMES: u32 = 72;
pub const STRIP_JUMP: u32 = 2;
fn strip_step(mut session: ResMut<Session>, mut game: ResMut<Match>, mut frame: Local<u32>) {
    if !session.strip {
        return;
    }
    *frame += 1;
    if !(10..9 + STRIP_FRAMES).contains(&*frame) {
        return;
    }
    for _ in 0..STRIP_JUMP {
        if session.view == View::Motor {
            motor_tick(&mut game);
            continue;
        }
        if session.view == View::Stride {
            stride_tick(&mut game);
            continue;
        }
        let strike = game.tick == 101;
        game.tick_play(Some(Input {
            aim: Vec3::NEG_Z,
            strike,
            ..default()
        }));
    }
    session.elapsed = game.tick as f32 * DT;
}

fn capture(
    mut commands: Commands,
    session: Res<Session>,
    keys: Res<ButtonInput<KeyCode>>,
    target: Res<scene::Still>,
    active: Query<(), With<Capturing>>,
    mut frame: Local<u32>,
    mut exit: MessageWriter<AppExit>,
) {
    *frame += 1;
    if let Some(path) = &session.capture {
        let count = if session.strip { STRIP_FRAMES } else { 1 };
        if (9..9 + count).contains(&*frame) {
            let file = if session.strip {
                format!("{path}/{:03}.png", *frame - 9)
            } else {
                path.clone()
            };
            commands
                .spawn(Screenshot::image(target.0.clone().expect("capture target")))
                .observe(save_to_disk(file));
        } else if *frame > 10 + count && active.is_empty() {
            exit.write(AppExit::Success);
        }
    } else if !cfg!(target_arch = "wasm32") && keys.just_pressed(KeyCode::F9) {
        let path = format!("orbitbreak-{}.png", *frame);
        commands
            .spawn(Screenshot::primary_window())
            .observe(save_to_disk(path));
    }
}

#[cfg(all(feature = "browser", target_arch = "wasm32"))]
fn browser_ready(mut frames: Local<u8>) {
    if *frames >= 10 {
        return;
    }
    *frames += 1;
    if *frames == 10
        && let Some(canvas) = web_sys::window()
            .and_then(|w| w.document())
            .and_then(|d| d.get_element_by_id("accelerated"))
    {
        let _ = canvas.set_attribute("data-ready", "true");
    }
}

fn interactive(session: Res<Session>) -> bool {
    session.capture.is_none()
}

#[cfg(test)]
mod tests {
    #[test]
    fn airborne_motor_study_lifts_each_craft_and_frames_its_envelope() {
        use bevy::prelude::{Quat, Vec3};
        let slope = (crate::scene::AIR_MOTOR_FOV * 0.5).tan();
        for frame in [6, 7, 8] {
            let g = super::motor_study(82, frame);
            let r = g.runners[0];
            assert!(r.p.y > 2.0, "frame {frame}: the script did not lift");
            let eye = crate::scene::air_motor_camera(r.p, g.tick)
                .compute_affine()
                .inverse();
            let yaw = (-r.aim.x).atan2(-r.aim.z);
            let spin = Quat::from_rotation_y(yaw);
            // Use every generated vertex so a nacelle or tail clipping the
            // preview fails this test rather than hiding behind a centre point.
            for part in 0..crate::fleet::PARTS {
                let model = crate::fleet::build(0, frame as usize, part);
                for &point in model.points() {
                    let v = eye.transform_point3(r.p + spin * Vec3::from(point));
                    assert!(
                        v.z < -0.03
                            && v.x.abs() <= -v.z * slope * 16. / 9. * 0.94
                            && v.y.abs() <= -v.z * slope * 0.94,
                        "frame {frame}, part {part}: {v:?}"
                    );
                }
            }
        }
    }

    #[test]
    fn drive_take_follows_the_whole_wheelbase_across_the_cut() {
        for frame in [0, 1, 2, 4] {
            let mut g = super::motor_study(10, frame);
            let mut peak = 0f32;
            for _ in 0..super::STRIP_FRAMES {
                let r = g.runners[0];
                peak = peak.max(r.v.length());
                let eye = crate::scene::motor_camera(r.p, g.tick).translation;
                for (x, y, z) in [
                    (0., 0.71, 0.),
                    (-0.79, 0.14, 1.),
                    (-0.79, 0.15, -1.),
                    (0., 1.25, 0.),
                ] {
                    assert!(
                        g.arena.clear(eye, r.p + bevy::prelude::Vec3::new(x, y, z)),
                        "frame {frame}: camera blocked tick {}, p={:?}",
                        g.tick,
                        r.p
                    );
                }
                assert!(
                    r.grounded,
                    "frame {frame} off ground tick {}, p={:?}",
                    g.tick, r.p
                );
                for _ in 0..super::STRIP_JUMP {
                    super::motor_tick(&mut g);
                }
            }
            assert!(
                peak > 14. && g.runners[0].v.length() < 0.57 * peak,
                "frame {frame} failed to brake"
            );
        }
    }
    #[test]
    fn stride_take_keeps_the_runner_clear_of_foreground_cover() {
        let mut g = super::stride_study(20);
        for _ in 0..super::STRIP_FRAMES {
            let p = g.runners[1].p;
            let eye = crate::scene::track_camera(p).translation;
            for height in [0.08, 0.97, 1.87] {
                assert!(
                    g.arena.clear(eye, p + bevy::prelude::Vec3::Y * height),
                    "camera blocked, tick {}",
                    g.tick
                );
            }
            for _ in 0..super::STRIP_JUMP {
                super::stride_tick(&mut g);
            }
        }
    }
    #[test]
    fn stride_capture_observes_an_actual_sprint_and_contact_tick() {
        let mut g = super::stride_study(56);
        assert!(g.runners[1].v.length() > 8.);
        for _ in 0..26 {
            assert_eq!(g.runners[1].rhythm.sequence, 0);
            super::stride_tick(&mut g);
        }
        assert_eq!(g.tick, 82);
        assert_eq!(g.runners[1].rhythm.sequence, 1);
        assert!(g.runners[1].grounded);
        assert!(g.runners[1].swing > 0.);
        for _ in 0..80 {
            super::stride_tick(&mut g);
        }
        assert_eq!(g.runners[1].rhythm.sequence, 1);
        assert!(g.runners[1].v.length() > 8.);
    }
    #[test]
    fn crossing_capture_uses_an_actual_side_contact() {
        use super::{Mode, crossing_study};
        assert!(crossing_study(0).impacts.is_empty());
        let take = crossing_study(12);
        assert_eq!(take.mode, Mode::Convoy);
        assert_eq!(
            take.impacts
                .iter()
                .filter(|b| b.radius == accelerated::convoy::SCRAPE_RADIUS)
                .count(),
            1
        );
        assert!(take.runners[0].p.x < -0.88 && take.runners[1].p.x > 0.88);
    }
    #[test]
    fn swing_capture_uses_a_live_pulse_animation() {
        let game = super::pulse_study(102 + u32::from(accelerated::circuit::PULSE_CONTACT_TICKS));
        let runner = game.runners[0];
        assert!(
            game.impacts.iter().any(|b| b.side == 0
                && b.t == 0.
                && b.radius == accelerated::circuit::PULSE_RADIUS)
        );
        assert_eq!(runner.rhythm.wind, 0);
        assert_eq!(runner.rhythm.sequence, 1);
        assert_eq!(runner.rig, accelerated::sim::Rig::Pulse);
        assert!(
            (runner.swing - (accelerated::circuit::PULSE_SWING - accelerated::circuit::PULSE_AT))
                .abs()
                < 1e-6,
            "swing: {}",
            runner.swing
        );
    }
    #[test]
    fn capture_studies_exercise_real_contacts_and_recovery() {
        let study = |view| super::shield_study(view).runners[0];
        let partial = study("breach");
        let critical = study("critical");
        let returning = study("recovery");
        assert_eq!(partial.shield, 0.);
        assert_eq!(critical.shield, 0.);
        assert!((partial.health - 0.60).abs() < 0.002);
        assert!((critical.health - 0.13333).abs() < 0.002);
        assert!(critical.down <= 0.);
        assert!(returning.shield > 0. && returning.shield < 1.);
        assert_eq!(partial.health, returning.health);
    }
}
