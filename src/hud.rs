use crate::{
    game::{Screen, Session, View},
    geo::*,
};
use accelerated::sim::{Match, Mode, flat, team};
use bevy::prelude::*;

#[derive(Clone, Copy, PartialEq)]
enum Page {
    Lobby,
    Party,
    Lore,
    Play,
    Pause,
    Board,
    Help,
    Message,
    Bay,
}
#[derive(Clone, Copy)]
enum Item {
    Static,
    Controls,
    BayTitle,
    BayRole,
    BayStory,
    PartySeat(usize),
    PartyHead,
    PartyStatus,
    MenuTitle,
    Maker,
    LoreText,
    Selection,
    Menu(u8),
    Rule,
    Prompt,
    Join,
    Status,
    Clock,
    Score(usize),
    Crown(bool),
    Shield,
    ShieldReadout,
    ShieldStatus,
    Badge,
    Distress,
    ArcTick(u8),
    Cell(u8),
    Health,
    ChargeGauge(bool),
    Speed,
    Gear,
    Charges,
    Objective,
    Mode,
    Network,
    Banner,
    Heading,
    Table,
    Reticle(bool),
    Pause,
    Room,
    Direction,
    State,
}
#[derive(Component, Clone, Copy)]
pub struct Hud {
    page: Page,
    item: Item,
    x: f32,
    y: f32,
    w: f32,
    col: u32,
}
fn layer(p: Page) -> i32 {
    match p {
        Page::Help => 100,
        Page::Pause | Page::Board => 70,
        Page::Message => 95,
        Page::Party => 80,
        _ => 10,
    }
}
fn rect(c: &mut Commands, page: Page, item: Item, bounds: [f32; 4], col: u32, alpha: f32) {
    let [x, y, w, h] = bounds;
    c.spawn((
        Hud {
            page,
            item,
            x,
            y,
            w,
            col,
        },
        Node {
            position_type: PositionType::Absolute,
            left: px(x),
            top: px(y),
            width: px(w),
            height: px(h),
            ..default()
        },
        GlobalZIndex(
            layer(page)
                + if matches!(
                    item,
                    Item::Selection | Item::Shield | Item::Cell(_) | Item::ChargeGauge(_)
                ) {
                    2
                } else {
                    0
                },
        ),
        BackgroundColor(rgb(col).with_alpha(alpha)),
    ));
}
#[allow(clippy::too_many_arguments)]
fn label(
    c: &mut Commands,
    page: Page,
    item: Item,
    pos: [f32; 2],
    size: f32,
    col: u32,
    text: &str,
    center: bool,
) {
    let [x, y] = pos;
    let w = if center { 540. } else { 0. };
    let x = if center { x - w / 2. } else { x };
    c.spawn((
        Hud {
            page,
            item,
            x,
            y,
            w,
            col,
        },
        GlobalZIndex(layer(page) + 4),
        Text::new(text),
        TextFont {
            font_size: size,
            ..default()
        },
        TextColor(rgb(col)),
        TextShadow {
            offset: Vec2::new(1., 1.),
            color: Color::BLACK.with_alpha(0.71),
        },
        TextLayout::new_with_justify(if center {
            Justify::Center
        } else {
            Justify::Left
        }),
        Node {
            position_type: PositionType::Absolute,
            left: px(x),
            top: px(y),
            width: if center { px(w) } else { Val::Auto },
            ..default()
        },
    ));
}

fn glass(c: &mut Commands, images: &mut Assets<Image>, item: Item, [x, y]: [f32; 2], image: Image) {
    let w = image.width() as f32 * 0.5;
    let h = image.height() as f32 * 0.5;
    c.spawn((
        Hud {
            page: Page::Play,
            item,
            x,
            y,
            w,
            col: 0xffffff,
        },
        Node {
            position_type: PositionType::Absolute,
            left: px(x),
            top: px(y),
            width: px(w),
            height: px(h),
            ..default()
        },
        GlobalZIndex(layer(Page::Play)),
        ImageNode::new(images.add(image)),
    ));
}

pub fn setup(mut c: Commands, mut images: ResMut<Assets<Image>>, s: Res<Session>) {
    use Item::*;
    use Page::{Board, Help, Lobby, Play};
    let dark = 0x061322;
    let white = 0xeef9ff;
    let grey = 0x9eb9c8;
    rect(&mut c, Lobby, Static, [0., 0., 1280., 720.], 0x06142a, 0.21);
    rect(&mut c, Lobby, Static, [0., 0., 495., 720.], dark, 0.965);
    rect(&mut c, Lobby, Static, [0., 0., 1280., 6.], TIDE, 0.94);
    rect(&mut c, Lobby, Static, [46., 54., 18., 4.], TIDE, 1.);
    label(
        &mut c,
        Lobby,
        Static,
        [77., 45.],
        14.,
        TIDE,
        "AEROSTAT   /   TRANSIT LEAGUE    +    2041",
        false,
    );
    c.spawn((
        Hud {
            page: Lobby,
            item: Static,
            x: 42.,
            y: 81.,
            w: 423.,
            col: white,
        },
        Node {
            position_type: PositionType::Absolute,
            left: px(42.),
            top: px(81.),
            width: px(423.),
            height: px(47.),
            ..default()
        },
        GlobalZIndex(18),
        ImageNode::new(images.add(crate::brand::wordmark())),
    ));
    label(&mut c, Lobby, MenuTitle, [47., 166.], 16., grey, "", false);
    rect(&mut c, Lobby, Static, [47., 201., 399., 1.], STEEL, 0.7);
    rect(
        &mut c,
        Lobby,
        Selection,
        [42., 222., 402., 43.],
        0x11606d,
        0.88,
    );
    rect(&mut c, Lobby, Selection, [42., 222., 5., 43.], TIDE, 1.);
    for i in 0..6u8 {
        label(
            &mut c,
            Lobby,
            Menu(i),
            [60., 231. + 47. * i as f32],
            20.,
            white,
            "",
            false,
        );
    }
    rect(&mut c, Lobby, Static, [47., 527., 399., 1.], STEEL, 0.65);
    label(&mut c, Lobby, Rule, [47., 544.], 14., white, "", false);
    label(&mut c, Lobby, Status, [47., 588.], 13., GOLD, "", false);
    label(&mut c, Lobby, Prompt, [47., 629.], 15., TIDE, "", false);
    label(&mut c, Lobby, Join, [47., 666.], 13., grey, "", false);
    rect(
        &mut c,
        Page::Party,
        Static,
        [1024., 59., 226., 303.],
        dark,
        0.907,
    );
    rect(
        &mut c,
        Page::Party,
        Static,
        [1024., 59., 226., 3.],
        GOLD,
        0.92,
    );
    label(
        &mut c,
        Page::Party,
        PartyHead,
        [1043., 81.],
        14.,
        white,
        "",
        false,
    );
    for i in 0..6 {
        label(
            &mut c,
            Page::Party,
            PartySeat(i),
            [1043., 123. + i as f32 * 31.],
            15.,
            grey,
            "",
            false,
        );
    }
    label(
        &mut c,
        Page::Party,
        PartyStatus,
        [1043., 326.],
        13.,
        GOLD,
        "",
        false,
    );
    rect(
        &mut c,
        Page::Lore,
        Static,
        [523., 564., 708., 116.],
        dark,
        0.95,
    );
    label(
        &mut c,
        Page::Lore,
        Maker,
        [548., 584.],
        16.,
        TIDE,
        "",
        false,
    );
    label(
        &mut c,
        Page::Lore,
        LoreText,
        [548., 620.],
        15.,
        white,
        "",
        false,
    );
    rect(
        &mut c,
        Page::Bay,
        Static,
        [37., 364., 397., 191.],
        dark,
        0.92,
    );
    rect(&mut c, Page::Bay, Static, [37., 364., 397., 3.], TIDE, 1.);
    label(
        &mut c,
        Page::Bay,
        BayTitle,
        [55., 381.],
        22.,
        white,
        "",
        false,
    );
    label(
        &mut c,
        Page::Bay,
        BayRole,
        [55., 418.],
        15.,
        TIDE,
        "",
        false,
    );
    label(
        &mut c,
        Page::Bay,
        BayStory,
        [55., 450.],
        15.,
        grey,
        "",
        false,
    );
    label(
        &mut c,
        Page::Bay,
        Static,
        [55., 513.],
        14.,
        GOLD,
        "1-0  FRAME    Q  NEXT    W  DEPART",
        false,
    );
    use crate::visor;
    glass(&mut c, &mut images, Distress, [0., 0.], visor::distress());
    glass(&mut c, &mut images, Badge, [539., 68.], visor::badge());
    for damaged in [false, true] {
        glass(
            &mut c,
            &mut images,
            Crown(damaged),
            [423., 15.],
            visor::crown(true, damaged),
        );
        glass(
            &mut c,
            &mut images,
            Reticle(damaged),
            [608., 328.],
            visor::aim(damaged),
        );
    }
    let ice = 0xbfefff;
    let cyan = 0x6fdcff;
    rect(&mut c, Play, Static, [483., 26., 314., 13.], 0x102b48, 0.95);
    rect(&mut c, Play, Shield, [483., 26., 314., 13.], cyan, 1.);
    label(&mut c, Play, ShieldReadout, [813., 23.], 14., ice, "", true);
    for i in 0..10 {
        let bounds = [531. + i as f32 * 22., 51., 20., 6.];
        rect(&mut c, Play, Static, bounds, 0x203d55, 0.94);
        rect(&mut c, Play, Cell(i), bounds, white, 1.);
    }
    label(&mut c, Play, Health, [761., 46.], 12., white, "", true);
    label(&mut c, Play, ShieldStatus, [640., 72.], 14., ice, "", true);
    glass(
        &mut c,
        &mut images,
        Static,
        [500., 631.],
        visor::standings(),
    );
    for side in 0..2 {
        label(
            &mut c,
            Play,
            Score(side),
            [566. + side as f32 * 148., 638.],
            24.,
            white,
            "",
            true,
        );
    }
    label(&mut c, Play, Clock, [640., 643.], 18., white, "", true);
    label(&mut c, Play, Objective, [640., 605.], 15., white, "", true);
    label(&mut c, Play, Direction, [640., 129.], 14., white, "", true);
    label(&mut c, Play, Banner, [640., 501.], 17., ice, "", true);
    glass(&mut c, &mut images, Static, [35., 592.], visor::kinetic());
    for i in 0..24 {
        glass(
            &mut c,
            &mut images,
            ArcTick(i),
            [35., 592.],
            visor::arc_tick(i),
        );
    }
    label(&mut c, Play, Speed, [80., 618.], 24., white, "", true);
    label(&mut c, Play, Static, [80., 644.], 11., ice, "m/s", true);
    label(&mut c, Play, State, [143., 615.], 14., white, "", false);
    glass(&mut c, &mut images, Static, [985., 592.], visor::kit());
    label(&mut c, Play, Gear, [1037., 611.], 17., white, "", false);
    label(&mut c, Play, Charges, [1040., 646.], 12., ice, "", false);
    for dash in [true, false] {
        let bounds = [1041. + f32::from(dash as u8) * 94., 664., 83., 3.];
        rect(&mut c, Play, Static, bounds, 0x253b54, 1.);
        rect(&mut c, Play, ChargeGauge(dash), bounds, cyan, 1.);
    }
    label(&mut c, Play, Mode, [41., 36.], 13., white, "", false);
    label(&mut c, Play, Network, [41., 55.], 12., ice, "", false);
    rect(
        &mut c,
        Page::Pause,
        Static,
        [266., 226., 748., 266.],
        dark,
        0.96,
    );
    label(
        &mut c,
        Page::Pause,
        Pause,
        [640., 259.],
        27.,
        white,
        "",
        true,
    );
    label(&mut c, Page::Pause, Room, [640., 324.], 16., TIDE, "", true);
    label(
        &mut c,
        Page::Pause,
        Static,
        [640., 401.],
        16.,
        white,
        if s.front.touch {
            "RETURN TO THE COURT OR LEAVE THE MATCH"
        } else {
            "ESC  RESUME    M  LEAVE    F1  CONTROLS"
        },
        true,
    );
    rect(&mut c, Board, Static, [293., 163., 694., 400.], dark, 0.94);
    label(&mut c, Board, Heading, [640., 190.], 24., TIDE, "", true);
    label(&mut c, Board, Table, [385., 249.], 17., white, "", false);
    rect(&mut c, Help, Static, [230., 110., 820., 500.], dark, 0.98);
    label(
        &mut c,
        Help,
        Static,
        [640., 148.],
        24.,
        TIDE,
        "ACCELERATED   /   CONSOLE",
        true,
    );
    label(&mut c, Help, Controls, [286., 213.], 17., white, "", false);
    label(
        &mut c,
        Help,
        Static,
        [640., 542.],
        15.,
        GOLD,
        if s.front.touch {
            "LANDSCAPE   /   OFFLINE"
        } else {
            "F1   CLOSE CONTROLS"
        },
        true,
    );
    label(
        &mut c,
        Page::Message,
        Static,
        [640., 487.],
        18.,
        GOLD,
        "CONNECTING...",
        true,
    );
}

type Widget<'a> = (
    &'a Hud,
    &'a mut Node,
    Option<&'a mut Text>,
    Option<&'a mut TextColor>,
    Option<&'a mut BackgroundColor>,
);

pub fn sync(
    g: Res<Match>,
    s: Res<Session>,
    windows: Query<&Window>,
    mut scale: ResMut<UiScale>,
    mut widgets: Query<Widget<'_>>,
) {
    let size = windows
        .iter()
        .next()
        .map(|w| Vec2::new(w.width(), w.height()))
        .unwrap_or_else(|| {
            let (w, h) = s.capture_size();
            Vec2::new(w as f32, h as f32)
        });
    let factor = (size.x / 1280.).min(size.y / 720.).max(0.25);
    if scale.0 != factor {
        scale.0 = factor;
    }
    let pad = (size / factor - Vec2::new(1280., 720.)) * 0.5;
    let me = g.runners[s.local];
    let side = team(s.local);
    let playing = s.screen == Screen::Playing;
    let joining = s.screen == Screen::Join;
    let carrier = g.ball.holder;
    let carrying = carrier == Some(s.local);
    let attacking = carrier.is_some_and(|j| team(j) == side);
    let driving = g.mode == Mode::Convoy;
    let bay = driving
        && me.bay(s.local, g.teams)
        && me.ride.driver.is_none()
        && !carrying
        && me.ride.lost == 0;
    let charge = g.mode.relay() && g.ball.charged != Some(side);
    let rows = s.front.options(s.selected, s.sensitivity, s.smoothing);
    let waiting = s.screen == Screen::Room;
    let mask = s.client.as_ref().map_or(1, |c| c.peers);
    let pages = g.count().div_ceil(6);
    let page = s.front.page % pages;
    let page_start = page * 6;
    let board = playing && (s.scores || g.winner.is_some());
    let active = s.hud && !s.view.studio() && !s.connecting();
    for (h, mut node, text, color, bg) in &mut widgets {
        let visible = match h.page {
            Page::Lobby => s.lobby(),
            Page::Lore => s.screen == Screen::Menu && s.front.panel == crate::front::Panel::Kit,
            Page::Party => s.lobby() || (s.screen == Screen::Paused && s.online()),
            Page::Play => playing && active && !board,
            Page::Pause => s.screen == Screen::Paused,
            Page::Board => board,
            Page::Help => s.hints,
            Page::Bay => playing && active && !board && bay && me.down <= 0. && !s.hints,
            Page::Message => s.connecting() && playing,
        };
        let display = if visible {
            Display::Flex
        } else {
            Display::None
        };
        if node.display != display {
            node.display = display;
        }
        if !visible {
            continue;
        }
        let mut x = h.x + pad.x;
        let mut y = h.y + pad.y;
        let mut col = h.col;
        use Item::*;
        let capture_help = if s.front.offline {
            "Web preview  Offline play only"
        } else {
            "F9           Save a screenshot"
        };
        let value = match h.item {
            Static => None,
            BayTitle => Some(format!(
                "{:02}   /   {}",
                me.ride.frame + 1,
                me.ride.spec().name
            )),
            BayRole => Some(format!(
                "{}    /    {}",
                me.ride.spec().maker,
                me.ride.spec().role
            )),
            BayStory => Some(wrap(me.ride.spec().story, 37)),
            Controls if s.front.touch => Some(
                "Drag left half      Move. Drag near a wall in the air to run it.
Drag right half    Look. Drag USE while held to turn, too.
JUMP                  Air jump, wall kick or lift
GRIP                   Grapple. Release to sling.
SLIDE                 Slide. Tap JUMP during a slide in Slipstream.
DASH                 Burst in the direction of movement
USE                    Strike, fire or throw a held core
RIG / PASS         Cycle equipment / pass the core
FOCUS               Alternate stance in Circuit or Free Run
Freight Relay     BOARD for crew, BRAKE to stop, BOOST to surge
                             SERVICE for support frames
PAUSE               Resume or return to Dispatch"
                    .into(),
            ),
            Controls if driving => Some(format!(
                "WASD         Steer         SHIFT   Boost\nSPACE        Jump or lift in an air frame\nCTRL / C     Brake on wheels, descend in air\nE / RMB      Hold near a crew vehicle to board, release to leave\n1-0 / Q      Choose a frame when stopped in the home bay\nLMB          Use frame rig, or throw your core\nF            Pass core\nZ            Vesper: relay pulse    Weaver: repair pulse\nTAB / ESC    Scoreboard / pause and room details\nPGUP / PGDN  Turn roster or scoreboard pages\n[ ]          Mouse sensitivity\nF2 / F3      Camera movement / HUD\n{capture_help}"
            )),
            Controls => Some(format!(
                "WASD          Move, steer, run along a wall in the air\nSPACE         Jump, air jump or kick off a wall\nSHIFT         Burst in your movement direction\nRMB / E       Hold to grapple; release to sling\nCTRL / C      Slide. Jump while sliding in Slipstream\nLMB           Strike, or throw a held core\nQ / F         Cycle rig / pass core. 1-6 choose a rig\nZ             Focus in Closed Circuit or Free Run\nTAB / ESC     Scoreboard / pause and room details\nPGUP / PGDN   Turn roster or scoreboard pages\n[ ]           Mouse sensitivity\nF2 / F3       Camera movement / HUD\n{capture_help}"
            )),
            Maker if s.front.row == 3 => Some(format!(
                "{}   /   {}    RIG {:02} OF 06",
                s.front.rig.title(),
                s.front.rig.story().0,
                s.front.rig as usize + 1
            )),
            LoreText if s.front.row == 3 => Some(wrap(s.front.rig.story().1, 67)),
            Maker => {
                let e = s.front.suit.selected(s.front.slot);
                Some(format!(
                    "{}   /   {}     {:02} OF 12",
                    e.name,
                    e.maker,
                    s.front.slot + 1
                ))
            }
            LoreText => Some(wrap(s.front.suit.selected(s.front.slot).lore, 67)),
            Selection => {
                if waiting || joining {
                    node.display = Display::None;
                }
                y += s.front.row as f32 * 47.;
                None
            }
            MenuTitle => Some(if joining {
                "JOIN ROOM".into()
            } else if waiting {
                "ROOM  /  ASSEMBLING".into()
            } else {
                if s.selected == accelerated::sim::Mode::Practice {
                    format!("{}  /  FREE RUN", s.front.title())
                } else {
                    format!(
                        "{} / {} / {}v{}",
                        s.front.title(),
                        s.selected.title(),
                        g.teams.size(),
                        g.teams.size()
                    )
                }
            }),
            Menu(i) => {
                let k = i as usize;
                if joining {
                    col = if matches!(i, 0 | 3) { 0x95afc4 } else { TIDE };
                    Some(join_row(&s.room, i))
                } else if waiting {
                    Some(match i {
                        0 => s.selected.title().into(),
                        1 => {
                            if s.server.is_some() {
                                "Host console".into()
                            } else {
                                "Waiting for host".into()
                            }
                        }
                        3 => {
                            if s.server.is_some() {
                                "Share this room invite:".into()
                            } else {
                                "Connected".into()
                            }
                        }
                        4 => s.room.chars().take(32).collect(),
                        5 => s.room.chars().skip(32).collect(),
                        _ => String::new(),
                    })
                } else {
                    let selected = k == s.front.row;
                    col = if selected { 0xf5ffff } else { 0xb2c7d4 };
                    Some(if !rows[k].is_empty() {
                        format!("{}  {}", if selected { ">" } else { " " }, rows[k])
                    } else {
                        String::new()
                    })
                }
            }
            PartyHead => Some(format!("ROSTER   {} / {}", mask.count_ones(), g.count())),
            PartySeat(i) => {
                let i = i + page_start;
                if i >= g.count() {
                    node.display = Display::None;
                    continue;
                }
                let human = mask & (1 << i) != 0;
                col = if human { accent(team(i)) } else { 0x96a9bb };
                let occupant = if human && i == s.local {
                    "YOU"
                } else if human {
                    "RUNNER"
                } else if !s.online() || waiting {
                    "OPEN"
                } else {
                    "BOT"
                };
                Some(format!(
                    "{:<6}{}  {}",
                    if team(i) == 0 { "TIDE" } else { "EMBER" },
                    i / 2 + 1,
                    occupant
                ))
            }
            PartyStatus if pages > 1 && s.front.touch => {
                Some(format!("PAGE   {}/{}", page + 1, pages))
            }
            PartyStatus if pages > 1 => Some(format!("PGUP/DN   {}/{}", page + 1, pages)),
            PartyStatus => Some(
                s.client
                    .as_ref()
                    .map_or("LOCAL   /   BOT FILL".into(), |c| {
                        format!("ROOM   /   {:.0} ms", c.rtt_ms)
                    }),
            ),
            Rule => Some(if joining {
                "Use # or / before the code.
IPv4 uses port 38130 if omitted."
                    .into()
            } else if waiting {
                if g.teams.bell() {
                    "Bell Throat  /  archive drum and a lower ring. Empty seats fill with bots."
                        .into()
                } else if g.teams.lantern() {
                    "Lantern Cut  /  transfer platforms and a low concourse. Bots fill gaps.".into()
                } else if g.teams.siltglass() {
                    "Siltglass  /  dry ledges and tidal pans. Empty seats fill with bots.".into()
                } else if g.teams.perihelion() {
                    "Perihelion  /  arc, trench and port roads. Empty seats fill with bots.".into()
                } else if g.teams.ravel() {
                    "Ravel  /  high banks and low cut.\nEmpty seats fill with bots at launch."
                        .into()
                } else if g.teams.fusebox() {
                    "Fusebox  /  upper grate and lower loops.\nEmpty seats fill with bots at launch.".into()
                } else {
                    "Empty seats fill with bots at launch.\nFriends can join a match in progress."
                        .into()
                }
            } else if s.front.panel == crate::front::Panel::Kit {
                if s.front.touch {
                    "Tap a row to cycle an item.
Use the arrows to fine-tune."
                } else {
                    "Left / right changes the selected item.
A / D rotates the preview."
                }
                .into()
            } else if s.front.panel == crate::front::Panel::Settings {
                "Use left and right to adjust.
Settings apply for this session."
                    .into()
            } else {
                wrap(s.selected.rule(), 43)
            }),
            Prompt => Some(
                if s.front.touch {
                    "TAP A ROW TO SELECT"
                } else if waiting && s.server.is_some() {
                    "ENTER  LAUNCH       ESC  LEAVE"
                } else if waiting {
                    "ESC  LEAVE ROOM"
                } else if joining {
                    "ENTER  CONNECT      ESC  BACK"
                } else if s.front.pad {
                    "A  SELECT    B  BACK    Y  CONTROLS"
                } else {
                    "ENTER  SELECT     ESC  BACK     F1  HELP"
                }
                .into(),
            ),
            Join => Some(
                if s.front.touch {
                    if s.front.teams.bell() {
                        "BELL THROAT   /   OFFLINE"
                    } else if s.front.teams.lantern() {
                        "LANTERN CUT   /   OFFLINE"
                    } else if s.front.teams.siltglass() {
                        "SILTGLASS   /   OFFLINE"
                    } else if s.front.teams.ravel() {
                        "RAVEL   /   OFFLINE"
                    } else if s.front.teams.perihelion() {
                        "PORT   /   OFFLINE"
                    } else if s.front.teams.fusebox() {
                        "FUSEBOX   /   OFFLINE"
                    } else {
                        "TOUCH   /   OFFLINE"
                    }
                } else if s.front.offline && s.front.teams.alternate(s.selected).is_none() {
                    "WEB  /  OFFLINE       LEFT/RIGHT  SIZE"
                } else if joining {
                    if cfg!(target_os = "macos") {
                        "CMD+V  PASTE INVITE"
                    } else {
                        "CTRL+V  PASTE INVITE"
                    }
                } else if waiting && s.server.is_some() {
                    if cfg!(target_os = "macos") {
                        "CMD+C  COPY INVITE"
                    } else {
                        "CTRL+C  COPY INVITE"
                    }
                } else if waiting {
                    "Online  /  Rooms are invite-only"
                } else if s.front.teams.alternate(s.selected).is_some()
                    && matches!(
                        s.front.panel,
                        crate::front::Panel::Home
                            | crate::front::Panel::Host
                            | crate::front::Panel::Playlists
                    )
                {
                    if s.front.teams.bell() {
                        "M / RB   BELL THROAT  LEFT/RIGHT  SIZE"
                    } else if s.front.teams.lantern() {
                        "M / RB   LANTERN CUT  LEFT/RIGHT  SIZE"
                    } else if s.front.teams.siltglass() {
                        "M / RB   SILTGLASS    LEFT/RIGHT  SIZE"
                    } else if s.front.teams.ravel() {
                        "M / RB   RAVEL        LEFT/RIGHT  SIZE"
                    } else if s.front.teams.perihelion() {
                        "M / RB   PERIHELION   LEFT/RIGHT  SIZE"
                    } else if s.front.teams.fusebox() {
                        "M / RB   FUSEBOX      LEFT/RIGHT  SIZE"
                    } else {
                        "M / RB   STANDARD     LEFT/RIGHT  SIZE"
                    }
                } else {
                    "H HOST   J JOIN   LEFT/RIGHT TEAM SIZE"
                }
                .into(),
            ),
            Status => Some(wrap(&s.status, 47)),
            Clock => Some(if g.mode == accelerated::sim::Mode::Practice {
                "LAB".into()
            } else if g.sudden_death {
                "OT".into()
            } else {
                let left = g.clock.ceil() as u32;
                format!("{:02}:{:02}", left / 60, left % 60)
            }),
            Score(i) => Some(g.score[i].to_string()),
            Distress => {
                if me.shield > 0. || me.down > 0. || s.view != View::Play {
                    node.display = Display::None;
                } else {
                    x = 0.;
                    y = 0.;
                    node.width = px(1280. + pad.x * 2.);
                    node.height = px(720. + pad.y * 2.);
                }
                None
            }
            ArcTick(i) => {
                if flat(me.v).length() <= i as f32 {
                    node.display = Display::None;
                }
                None
            }
            Badge => {
                if me.down > 0.
                    || (me.shield >= 0.25
                        && (me.shield >= 1. || me.recover > 0.)
                        && me.health > 0.3)
                {
                    node.display = Display::None;
                }
                None
            }
            Crown(broken) => {
                if broken != (me.shield <= 0.) {
                    node.display = Display::None;
                }
                None
            }
            ShieldReadout => {
                if me.shield <= 0. {
                    col = 0xff8160;
                }
                Some(format!("{:.0}", (me.shield * 100.).ceil()))
            }
            Health => {
                if me.health <= 0.3 {
                    col = 0xff765d;
                }
                Some(format!(
                    "{:.0}",
                    (me.health * accelerated::sim::HEALTH_CAPACITY * 100.).round()
                ))
            }
            ShieldStatus => {
                let text = if me.down > 0. {
                    ""
                } else if me.shield <= 0. && me.health <= 0.3 {
                    col = 0xff8664;
                    "!  CRITICAL HEALTH"
                } else if me.shield <= 0. {
                    col = 0xff8664;
                    "!  SHIELD BROKEN"
                } else if me.shield < 1. && me.recover == 0. {
                    "RECHARGING"
                } else if me.shield < 0.25 {
                    col = GOLD;
                    "LOW SHIELD"
                } else if me.health <= 0.3 {
                    col = 0xff8664;
                    "!  LOW HEALTH"
                } else {
                    ""
                };
                Some(text.into())
            }
            Shield | Cell(_) | ChargeGauge(_) => {
                let (fraction, tint) = match h.item {
                    Cell(i) => (
                        (me.health * 10. - i as f32).clamp(0., 1.),
                        if me.health <= 0.3 {
                            0xff6949
                        } else if me.health < 1. {
                            0xffc66b
                        } else {
                            h.col
                        },
                    ),
                    ChargeGauge(dash) => {
                        let value = if dash {
                            me.dash_cd / 2.1
                        } else {
                            me.hook_cd / 1.35
                        };
                        (1. - value, if value > 0. { 0xffca6e } else { h.col })
                    }
                    _ => (me.shield, if me.shield < 0.25 { GOLD } else { h.col }),
                };
                let width = px(h.w * fraction.clamp(0., 1.));
                if node.width != width {
                    node.width = width;
                }
                if let Some(mut bg) = bg
                    && bg.0 != rgb(tint)
                {
                    bg.0 = rgb(tint);
                }
                None
            }
            Speed => Some(format!("{:.0}", flat(me.v).length())),
            State => Some(if me.down > 0. {
                format!("OUT  {:.1}", me.down)
            } else if driving && me.ride.driver.is_some() {
                "CREW".into()
            } else if driving {
                format!("PODS   {}/4", 4 - me.ride.lost.count_ones())
            } else if me.wall_running {
                "WALL RUN".into()
            } else if me.hook.is_some() {
                "TETHERED".into()
            } else if me.chain > 0 {
                format!("CHAIN x{}", me.chain)
            } else if me.duck {
                "SLIDING".into()
            } else if me.grounded {
                "ON DECK".into()
            } else {
                "AIRBORNE".into()
            }),
            Gear => Some(if carrying {
                if s.front.touch {
                    "CORE   /   USE"
                } else {
                    "CORE   /   LMB PASS"
                }
                .into()
            } else if driving {
                me.ride.spec().name.into()
            } else if me.rhythm.wind > 0 {
                format!("{}  WIND", me.rig.title())
            } else if me.rig.emitter() {
                format!(
                    "{}  {}% HEAT",
                    me.rig.title(),
                    me.rhythm.heat as u16 * 100 / 255
                )
            } else {
                if s.front.touch {
                    me.rig.title().to_owned()
                } else {
                    format!("{}   [Q]", me.rig.title())
                }
            }),
            Charges if bay => Some("BAY   /   1-0 OR Q    SELECT".into()),
            Charges if driving => Some(if me.ride.driver.is_some() {
                "RELEASE E TO DISEMBARK".into()
            } else if me.dash_cd > 0. {
                format!("BOOST   {:.1}s", me.dash_cd)
            } else if matches!(me.ride.frame, 5 | 9) {
                if s.front.touch {
                    "BOOST   /   SERVICE"
                } else {
                    "SHIFT BOOST    Z SERVICE"
                }
                .into()
            } else {
                if s.front.touch {
                    "BOOST   /   BOARD"
                } else {
                    "SHIFT BOOST    E BOARD"
                }
                .into()
            }),
            Charges => {
                let state = |t: f32| {
                    if t > 0. {
                        format!("{t:.1}s")
                    } else {
                        "RDY".to_owned()
                    }
                };
                Some(format!(
                    "HOOK {:<5}   BURST {}",
                    state(me.hook_cd),
                    state(me.dash_cd)
                ))
            }
            Objective => Some(
                if carrying && charge {
                    "CHARGE AT SIDE RELAY"
                } else if carrying {
                    "BREACH THE FAR GATE"
                } else if attacking {
                    "ESCORT THE CARRIER"
                } else if carrier.is_some() {
                    "STOP THE CARRIER"
                } else {
                    "CLAIM THE CORE"
                }
                .into(),
            ),
            Mode => Some(format!(
                "{}  /  {}",
                g.mode.title(),
                if side == 0 { "TIDE" } else { "EMBER" }
            )),
            Network => Some(if let Some(c) = &s.client {
                format!(
                    "{} / {}   {:03.0} ms    TAB  STATS",
                    c.peers.count_ones(),
                    g.count(),
                    c.rtt_ms
                )
            } else if s.demo {
                "SPECTATING    V  VIEW".into()
            } else {
                String::new()
            }),
            Reticle(hit) => {
                if s.view != View::Play || me.down > 0. || hit != (g.hit_marker > 0.) {
                    node.display = Display::None;
                }
                None
            }
            Direction => {
                let target = g.marker(s.local);
                let d = s.camera.rotation.inverse() * (target - s.camera.translation);
                let behind = d.z > 0.;
                let bearing = if behind {
                    if d.x < 0. { "<<  TURN" } else { "TURN  >>" }
                } else if d.x.abs() > -d.z * 0.1 {
                    if d.x < 0. { "<" } else { ">" }
                } else {
                    ""
                };
                if s.view == View::Play && !behind {
                    let focal = 360. / (s.fov * 0.5).tan();
                    x += (focal * d.x / (-d.z).max(0.3)).clamp(-527., 527.);
                    y = (pad.y + 288. - focal * d.y / (-d.z).max(0.3))
                        .clamp(pad.y + 149., pad.y + 537.);
                    if (x - h.x - pad.x).abs() < 61. && (y - pad.y - 355.).abs() < 34. {
                        y = pad.y + 319.;
                    }
                }
                col = if attacking { accent(side) } else { GOLD };
                Some(format!("{}  {:.0}m", bearing, d.length()))
            }
            Banner if me.down <= 0. && me.rhythm.heat >= crate::dial::WARNING => {
                Some("VENTING".into())
            }
            Banner => Some(if me.down > 0. {
                format!("REPRINT IN  {:.1}", me.down)
            } else if g.announcement_left > 0. {
                g.announcement.into()
            } else {
                String::new()
            }),
            Pause => Some(
                if s.online() {
                    "ROOM STILL LIVE"
                } else {
                    "PAUSED"
                }
                .into(),
            ),
            Room => Some(if s.server.is_some() {
                let key = if cfg!(target_os = "macos") {
                    "CMD+C"
                } else {
                    "CTRL+C"
                };
                let note = if s.status.is_empty() {
                    format!("{key}   COPY INVITE")
                } else {
                    s.status.clone()
                };
                format!("Invite: {}\n{}", s.room, note)
            } else {
                format!(
                    "Mouse {:.2}    Camera sway {}",
                    s.sensitivity * 1000.,
                    if s.smoothing { "ON" } else { "OFF" }
                )
            }),
            Heading => Some(
                match g.winner {
                    None => "MATCH STATS",
                    Some(0) => "TIDE WINS",
                    Some(_) => "EMBER WINS",
                }
                .into(),
            ),
            Table => {
                let mut lines = String::from("    RUNNER        GATE  TAG  STRIP  PASS  BREAK\n\n");
                for (i, st) in g
                    .stats
                    .iter()
                    .enumerate()
                    .take(g.count())
                    .skip(page_start)
                    .take(6)
                {
                    lines.push_str(&format!(
                        "{}   {:<8} {:>2}    {:>3}   {:>3}   {:>3}   {:>3}   {:>3}\n",
                        if i == s.local { ">" } else { " " },
                        if team(i) == 0 { "TIDE" } else { "EMBER" },
                        i / 2 + 1,
                        st.scores,
                        st.tags,
                        st.takeaways,
                        st.passes,
                        st.changes
                    ));
                }
                if pages > 1 {
                    lines.push_str(&format!(
                        "\n{}  {}/{}     {}",
                        if s.front.touch { "PAGE" } else { "PGUP / PGDN" },
                        page + 1,
                        pages,
                        g.field().court()
                    ));
                }
                lines.push_str(if s.front.touch {
                    ""
                } else if s.online() {
                    "\nAutomatic rematch   /   ESC for room"
                } else if g.winner.is_some() {
                    "\nENTER  Replay       M  Menu"
                } else {
                    "\nRelease TAB to return"
                });
                Some(lines)
            }
        };
        if let (Some(mut label), Some(value)) = (text, value)
            && label.0 != value
        {
            label.0 = value;
        }
        if let Some(mut c) = color
            && c.0 != rgb(col)
        {
            c.0 = rgb(col);
        }
        if node.left != px(x) {
            node.left = px(x);
        }
        if node.top != px(y) {
            node.top = px(y);
        }
    }
}

// Presentation only. Do not add spaces to the original invite sent to the parser.
fn join_row(raw: &str, row: u8) -> String {
    let parts = raw.split_once(['#', '/']);
    let (addr, code) = parts.unwrap_or((raw, ""));
    let cursor = if parts.is_none() { "_" } else { "" };
    match row {
        0 => "HOST ADDRESS".into(),
        1 | 2 if addr.len() > 53 => {
            if row == 1 {
                "Address too long".into()
            } else {
                String::new()
            }
        }
        1 | 2 => format!("{addr}{cursor}")
            .chars()
            .skip((row as usize - 1) * 27)
            .take(27)
            .collect(),
        3 => format!("ROOM CODE     {} / 16", code.len()),
        4 if code.len() > 16 => "Code too long".into(),
        4 => {
            let mut out = String::new();
            for (n, c) in code.chars().enumerate() {
                if n > 0 && n % 4 == 0 {
                    out.push_str("  ");
                }
                out.push(c);
            }
            if parts.is_some() && code.len() < 16 {
                out.push('_');
            }
            out
        }
        _ => String::new(),
    }
}

#[test]
fn join_address_and_grouped_code_remain_legible_for_ipv6() {
    let addr = "[2001:db8:1111:2222:3333:4444:5555:6666]:38130";
    let raw = format!("{addr}#23456789abcdefgh");
    assert_eq!(join_row(&raw, 1) + &join_row(&raw, 2), addr);
    assert_eq!(join_row(&raw, 4), "2345  6789  abcd  efgh");
    assert_eq!(join_row("127.0.0.1/2345", 4), "2345_");
    assert_eq!(join_row("127.", 1), "127._");
    assert_eq!(join_row("127.0.0.1/23456789abcdefghj", 4), "Code too long");
}

fn wrap(text: &str, limit: usize) -> String {
    if text.len() <= limit {
        return text.to_owned();
    }
    let cut = text
        .char_indices()
        .take(limit + 1)
        .filter(|(_, c)| c.is_whitespace())
        .map(|(i, _)| i)
        .last()
        .unwrap_or(text.len());
    format!("{}\n{}", &text[..cut], text[cut..].trim())
}
