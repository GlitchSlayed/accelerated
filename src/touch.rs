//! Touch controls use the HUD's logical canvas, including letterbox gutters.
//! A contact owns its original action until release, even across another button.
use crate::game::{Screen, Session};
use accelerated::sim::{Match, Mode};
use bevy::prelude::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Layer {
    Home,
    Help,
    Play,
    Pause,
    Result,
}

fn layer(s: &Session, g: &Match) -> Layer {
    if s.hints {
        return Layer::Help;
    }
    match s.screen {
        Screen::Playing if g.winner.is_some() => Layer::Result,
        Screen::Playing => Layer::Play,
        Screen::Paused => Layer::Pause,
        _ => Layer::Home,
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Control {
    Key(KeyCode),
    Trigger,
    Move,
    Aim,
    Row,
}
#[derive(Component, Clone, Copy)]
pub struct Pad {
    layer: Layer,
    control: Control,
    center: Vec2,
    size: Vec2,
    text: &'static str,
}
impl Pad {
    fn rect(self) -> Rect {
        Rect::from_center_size(self.center, self.size)
    }
    fn held(self, touches: &Touches, frame: Canvas) -> bool {
        touches
            .iter()
            .any(|t| self.rect().contains(frame.point(t.start_position())))
    }
}
const fn button(
    layer: Layer,
    control: Control,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    text: &'static str,
) -> Pad {
    Pad {
        layer,
        control,
        center: Vec2::new(x, y),
        size: Vec2::new(w, h),
        text,
    }
}
use Control::{Key, Move, Trigger};
use KeyCode::{
    ArrowLeft, ArrowRight, Enter, Escape, KeyC, KeyE, KeyF, KeyM, KeyQ, KeyZ, ShiftLeft, Space,
};
use Layer::*;
const PADS: &[Pad] = &[
    button(Play, Move, 151., 480., 154., 154., "RUN"),
    button(Play, Key(KeyE), 102., 304., 92., 72., "GRIP"),
    button(Play, Key(KeyC), 222., 340., 88., 70., "SLIDE"),
    button(Play, Key(KeyZ), 329., 488., 84., 64., "FOCUS"),
    button(Play, Key(KeyF), 1041., 317., 84., 64., "PASS"),
    button(Play, Key(KeyQ), 1178., 269., 84., 61., "RIG"),
    button(Play, Trigger, 1153., 416., 112., 112., "USE"),
    button(Play, Key(Space), 1030., 471., 92., 92., "JUMP"),
    button(Play, Key(ShiftLeft), 1172., 542., 96., 67., "DASH"),
    button(Play, Key(Escape), 1184., 61., 96., 60., "PAUSE"),
    button(Home, Key(ArrowLeft), 1069., 447., 72., 60., "<"),
    button(Home, Key(ArrowRight), 1191., 447., 72., 60., ">"),
    button(Home, Key(KeyM), 1069., 517., 110., 60., "COURT"),
    button(Home, Key(Escape), 1191., 517., 110., 60., "BACK"),
    button(
        Home,
        Key(KeyCode::PageDown),
        1130.,
        378.,
        194.,
        48.,
        "NEXT PAGE",
    ),
    button(Help, Key(Escape), 893., 527., 118., 58., "CLOSE"),
    button(Pause, Key(Enter), 564., 465., 145., 64., "RESUME"),
    button(Pause, Key(KeyM), 723., 465., 145., 64., "DISPATCH"),
    button(Result, Key(Enter), 548., 620., 156., 66., "REPLAY"),
    button(Result, Key(KeyM), 732., 620., 156., 66., "DISPATCH"),
    button(
        Result,
        Key(KeyCode::PageDown),
        1113.,
        374.,
        140.,
        60.,
        "NEXT PAGE",
    ),
];

#[derive(Clone, Copy)]
struct Canvas {
    center: Vec2,
    factor: f32,
}
impl Canvas {
    fn new(size: Vec2) -> Self {
        Self {
            center: size * 0.5,
            factor: (size.x / 1280.).min(size.y / 720.).max(0.25),
        }
    }
    fn point(self, position: Vec2) -> Vec2 {
        (position - self.center) / self.factor + Vec2::new(640., 360.)
    }
    fn offset(self) -> Vec2 {
        self.center / self.factor - Vec2::new(640., 360.)
    }
}
fn classify(layer: Layer, start: Vec2) -> Control {
    if let Some(p) = PADS
        .iter()
        .find(|p| p.layer == layer && p.rect().contains(start))
    {
        return p.control;
    }
    match layer {
        Play if start.x < 540. => Move,
        Play => Control::Aim,
        _ => Control::Row,
    }
}

#[derive(Default)]
pub struct Gestures(Vec<Finger>);
struct Finger {
    id: u64,
    layer: Layer,
    start: Vec2,
    last: Vec2,
    control: Control,
}
#[derive(Default)]
pub struct Frame {
    pub point: Option<Vec2>,
    pub aim: Vec2,
    pub movement: Vec2,
    pub fire: bool,
    pub start_fire: bool,
    down: Vec<KeyCode>,
    taps: Vec<KeyCode>,
}
impl Frame {
    pub fn hit(&self, k: KeyCode) -> bool {
        self.taps.contains(&k)
    }
    pub fn held(&self, k: KeyCode) -> bool {
        self.down.contains(&k)
    }
}
impl Gestures {
    pub fn read(&mut self, s: &Session, g: &Match, touches: &Touches, size: Vec2) -> Frame {
        let mut frame = Frame::default();
        if !s.front.touch {
            return frame;
        }
        let canvas = Canvas::new(size);
        let active = layer(s, g);
        self.0.retain(|f| touches.get_pressed(f.id).is_some());
        // A fast tap may start and end in the same render update.
        for t in touches
            .iter_just_pressed()
            .filter(|t| touches.get_pressed(t.id()).is_none())
        {
            self.input(
                &mut frame,
                active,
                t.id(),
                canvas.point(t.start_position()),
                true,
            );
        }
        for t in touches.iter() {
            self.input(
                &mut frame,
                active,
                t.id(),
                canvas.point(t.position()),
                touches.just_pressed(t.id()),
            );
        }
        frame
    }
    fn input(&mut self, out: &mut Frame, screen: Layer, id: u64, p: Vec2, first: bool) {
        if first {
            self.0.retain(|f| f.id != id);
            self.0.push(Finger {
                id,
                layer: screen,
                start: p,
                last: p,
                control: classify(screen, p),
            });
        }
        let Some(f) = self.0.iter_mut().find(|f| f.id == id) else {
            return;
        };
        if f.layer != screen {
            return;
        }
        let delta = p - f.last;
        f.last = p;
        match f.control {
            Move => {
                let movement = (p - f.start) / 56.;
                if movement.length_squared() > 0.025 {
                    out.movement = movement.clamp_length_max(1.);
                }
            }
            Control::Aim => out.aim += delta,
            Trigger => {
                out.fire = true;
                out.start_fire |= first;
                out.aim += delta;
            }
            Key(k) => {
                out.down.push(k);
                if first {
                    out.taps.push(k);
                }
                if matches!(k, KeyE | Space | KeyC) {
                    out.aim += delta;
                }
            }
            Control::Row if first => out.point = Some(p),
            Control::Row => {}
        }
    }
}
pub fn setup(mut commands: Commands, s: Res<Session>) {
    if !s.front.touch {
        return;
    }
    for pad in PADS {
        let main = matches!(pad.control, Trigger | Move);
        commands.spawn((
            *pad,
            Node {
                position_type: PositionType::Absolute,
                width: px(pad.size.x),
                height: px(pad.size.y),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                border: UiRect::all(px(if main { 2. } else { 1. })),
                ..default()
            },
            GlobalZIndex(120),
            BackgroundColor(Color::NONE),
            BorderColor::all(Color::srgba(
                0.61,
                0.91,
                0.98,
                if main { 0.71 } else { 0.47 },
            )),
            BorderRadius::all(px(if main {
                90.
            } else if pad.layer == Play {
                22.
            } else {
                8.
            })),
            children![(
                Text::new(pad.text),
                TextFont {
                    font_size: if main { 19. } else { 15. },
                    ..default()
                },
                TextColor(Color::srgb(0.89, 0.98, 1.)),
                TextShadow {
                    offset: Vec2::new(1., 1.),
                    color: Color::BLACK.with_alpha(0.65)
                },
            )],
        ));
    }
}
pub fn sync(
    s: Res<Session>,
    g: Res<Match>,
    windows: Query<&Window>,
    touches: Res<Touches>,
    mut buttons: Query<(&Pad, &mut Node, &mut BackgroundColor, &Children)>,
    mut labels: Query<&mut Text>,
) {
    if !s.front.touch {
        return;
    }
    let size = windows.iter().next().map(Window::size).unwrap_or_else(|| {
        let (width, height) = s.capture_size();
        Vec2::new(width as f32, height as f32)
    });
    let canvas = Canvas::new(size);
    let active = layer(&s, &g);
    for (p, mut node, mut background, children) in &mut buttons {
        let special = matches!(p.control, Key(KeyZ))
            && !matches!(g.mode, Mode::Convoy | Mode::Circuit | Mode::Practice);
        let hidden = p.layer != active
            || (p.layer == Play && (!s.hud || special))
            || (p.control == Key(KeyCode::PageDown) && g.count() <= 6)
            || (p.layer == Home
                && p.control == Key(KeyM)
                && (s.front.teams.alternate(s.selected).is_none()
                    || !matches!(
                        s.front.panel,
                        crate::front::Panel::Home | crate::front::Panel::Playlists
                    )));
        if hidden {
            node.display = Display::None;
            continue;
        }
        node.display = Display::Flex;
        let position = canvas.offset() + p.rect().min;
        node.left = px(position.x);
        node.top = px(position.y);
        background.0 = if p.held(&touches, canvas) {
            Color::srgba(0.04, 0.48, 0.53, 0.82)
        } else {
            Color::srgba(
                0.012,
                0.047,
                0.087,
                if active != Play {
                    0.93
                } else if p.control == Move {
                    0.22
                } else {
                    0.53
                },
            )
        };
        let text = match (p.control, g.mode) {
            (Key(KeyE), Mode::Convoy) => "BOARD",
            (Key(KeyC), Mode::Convoy) => "BRAKE",
            (Key(KeyZ), Mode::Convoy) => "SERVICE",
            (Key(ShiftLeft), Mode::Convoy) => "BOOST",
            _ => p.text,
        };
        if let Ok(mut label) = labels.get_mut(children[0])
            && label.0 != text
        {
            label.0 = text.into();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn contacts_are_owned_by_the_original_control_and_travel_only_once() {
        let mut fingers = Gestures::default();
        let mut out = Frame::default();
        fingers.input(&mut out, Play, 0, Vec2::new(152., 488.), true);
        fingers.input(&mut out, Play, 1, Vec2::new(714., 339.), true);
        fingers.input(&mut out, Play, 2, Vec2::new(1153., 416.), true);
        assert!(out.start_fire);
        let mut out = Frame::default();
        fingers.input(&mut out, Play, 0, Vec2::new(152., 368.), false);
        fingers.input(&mut out, Play, 1, Vec2::new(754., 345.), false);
        fingers.input(&mut out, Play, 2, Vec2::new(1030., 471.), false);
        assert_eq!(out.movement, Vec2::NEG_Y);
        assert_eq!(out.aim, Vec2::new(-83., 61.));
        assert!(out.fire && !out.start_fire && !out.hit(Space));
        let mut out = Frame::default();
        fingers.input(&mut out, Play, 1, Vec2::new(754., 345.), false);
        assert_eq!(out.aim, Vec2::ZERO);
    }
    #[test]
    fn taps_do_not_leak_from_the_menu_into_play() {
        let mut f = Gestures::default();
        let mut out = Frame::default();
        f.input(&mut out, Home, 1, Vec2::new(190., 243.), true);
        assert_eq!(out.point, Some(Vec2::new(190., 243.)));
        let mut out = Frame::default();
        f.input(&mut out, Play, 1, Vec2::new(1153., 416.), false);
        assert!(!out.fire && !out.start_fire && out.point.is_none());
        f.input(&mut out, Play, 1, Vec2::new(1153., 416.), true);
        assert!(out.start_fire);
    }
    #[test]
    fn aspect_ratios_preserve_targets_and_each_button_has_its_own_space() {
        for size in [
            Vec2::new(1920., 1080.),
            Vec2::new(2400., 1080.),
            Vec2::new(1024., 768.),
        ] {
            let c = Canvas::new(size);
            for (i, pad) in PADS.iter().enumerate() {
                let center = (c.offset() + pad.center) * c.factor;
                assert_eq!(classify(pad.layer, c.point(center)), pad.control);
                for other in &PADS[i + 1..] {
                    if pad.layer == other.layer {
                        assert!(
                            pad.rect().intersect(other.rect()).is_empty(),
                            "{} and {}",
                            pad.text,
                            other.text
                        );
                    }
                }
            }
        }
    }
}
