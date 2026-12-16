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
}
#[derive(Clone, Copy)]
enum Item {
    Static,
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
    Shield,
    Speed,
    Gear,
    Charges,
    Objective,
    Mode,
    Network,
    Banner,
    Heading,
    Table,
    Reticle,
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
                + if matches!(item, Item::Selection | Item::Shield) {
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

pub fn setup(mut c: Commands, mut images: ResMut<Assets<Image>>) {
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
    rect(&mut c, Play, Static, [456., 23., 368., 56.], dark, 0.86);
    for side in 0..2 {
        rect(
            &mut c,
            Play,
            Static,
            [456. + side as f32 * 254., 23., 114., 4.],
            accent(side),
            1.,
        );
        label(
            &mut c,
            Play,
            Score(side),
            [515. + side as f32 * 250., 35.],
            21.,
            accent(side),
            "",
            true,
        );
    }
    label(&mut c, Play, Clock, [640., 35.], 22., white, "", true);
    rect(&mut c, Play, Static, [512., 87., 256., 5.], INK, 0.92);
    rect(&mut c, Play, Shield, [512., 87., 256., 5.], TIDE, 1.);
    label(&mut c, Play, Objective, [640., 106.], 15., GOLD, "", true);
    label(&mut c, Play, Direction, [640., 129.], 14., white, "", true);
    label(&mut c, Play, Reticle, [640., 341.], 30., white, "+", true);
    label(&mut c, Play, Banner, [640., 439.], 19., GOLD, "", true);
    rect(&mut c, Play, Static, [37., 597., 267., 86.], dark, 0.77);
    rect(&mut c, Play, Static, [37., 597., 4., 86.], TIDE, 1.);
    label(&mut c, Play, Speed, [58., 604.], 28., white, "", false);
    label(&mut c, Play, State, [58., 647.], 15., TIDE, "", false);
    rect(&mut c, Play, Static, [939., 597., 304., 86.], dark, 0.77);
    rect(&mut c, Play, Static, [1239., 597., 4., 86.], GOLD, 1.);
    label(&mut c, Play, Gear, [960., 612.], 20., white, "", false);
    label(&mut c, Play, Charges, [960., 649.], 14., GOLD, "", false);
    label(&mut c, Play, Mode, [36., 29.], 15., white, "", false);
    label(&mut c, Play, Network, [36., 54.], 13., grey, "", false);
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
        "ESC  RESUME    M  LEAVE    F1  CONTROLS",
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
    label(
        &mut c,
        Help,
        Static,
        [306., 213.],
        17.,
        white,
        "WASD          Move, steer, run along a wall in the air\nSPACE         Jump, air jump or kick off a wall\nSHIFT         Burst in your movement direction\nRMB / E       Hold to grapple; release to sling\nCTRL / C      Slide. Jump while sliding in Slipstream\nLMB           Strike, or throw a held core\nQ / F         Cycle rig / pass core. 1-6 choose a rig\nZ             Focus in Closed Circuit or Free Run\nTAB / ESC     Scoreboard / pause and room details\nPGUP / PGDN   Turn roster or scoreboard pages\n[ ]           Mouse sensitivity\nF2 / F3       Camera movement / HUD\nF9            Save a screenshot",
        false,
    );
    label(
        &mut c,
        Help,
        Static,
        [640., 542.],
        15.,
        GOLD,
        "F1   CLOSE CONTROLS",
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
        .unwrap_or(Vec2::new(1280., 720.));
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
    let charge = g.mode == Mode::Relay && g.ball.charged != Some(side);
    let rows = s.front.options(s.selected, s.sensitivity, s.smoothing);
    let waiting = s.screen == Screen::Room;
    let mask = s.client.as_ref().map_or(1, |c| c.peers);
    let pages = g.count().div_ceil(6);
    let page = s.front.page % pages;
    let page_start = page * 6;
    let board = playing && (s.scores || g.winner.is_some());
    let active = s.hud && s.view != View::Kit && !s.connecting();
    for (h, mut node, text, color, bg) in &mut widgets {
        let visible = match h.page {
            Page::Lobby => s.lobby(),
            Page::Lore => s.screen == Screen::Menu && s.front.panel == crate::front::Panel::Kit,
            Page::Party => s.lobby() || (s.screen == Screen::Paused && s.online()),
            Page::Play => playing && active && !board,
            Page::Pause => s.screen == Screen::Paused,
            Page::Board => board,
            Page::Help => s.hints,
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
        let value = match h.item {
            Static => None,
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
                    Some(match i {
                        0 => "Enter the room invite".into(),
                        1 => "Address:port#roomcode".into(),
                        3 => format!("{}_", s.room),
                        _ => String::new(),
                    })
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
                        4 => s.room.clone(),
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
Port 38130 is optional."
                    .into()
            } else if waiting {
                "Empty seats fill with bots at launch.
Friends can join a match in progress."
                    .into()
            } else if s.front.panel == crate::front::Panel::Kit {
                "Left / right changes the selected item.
A / D rotates the preview."
                    .into()
            } else if s.front.panel == crate::front::Panel::Settings {
                "Use left and right to adjust.
Settings apply for this session."
                    .into()
            } else {
                wrap(s.selected.rule(), 43)
            }),
            Prompt => Some(
                if waiting && s.server.is_some() {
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
                if waiting {
                    "Online  /  Rooms are invite-only"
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
            Score(i) => Some(if i == 0 {
                format!("TIDE {}", g.score[i])
            } else {
                format!("{} EMBER", g.score[i])
            }),
            Shield => {
                let w = px(h.w * me.shield.clamp(0., 1.));
                if node.width != w {
                    node.width = w;
                }
                if let Some(mut b) = bg {
                    let c = rgb(if me.shield < 0.42 { GOLD } else { accent(side) });
                    if b.0 != c {
                        b.0 = c;
                    }
                }
                None
            }
            Speed => Some(format!("{:04.1} m/s", flat(me.v).length())),
            State => {
                col = accent(side);
                Some(if me.down > 0. {
                    format!("REPRINT   {:.1}", me.down)
                } else if me.wall_running {
                    "WALL RUN".into()
                } else if me.hook.is_some() {
                    "TETHERED".into()
                } else if me.chain > 0 {
                    format!("SLIP CHAIN   x{}", me.chain)
                } else if me.duck {
                    "SLIDING".into()
                } else if me.grounded {
                    "GROUND".into()
                } else {
                    "AIRBORNE".into()
                })
            }
            Gear => Some(if carrying {
                "CORE   /   LMB PASS".into()
            } else if me.rhythm.wind > 0 {
                format!("{} / WINDUP", me.rig.title())
            } else if me.rig.emitter() {
                format!(
                    "{} / {}% HEAT",
                    me.rig.title(),
                    me.rhythm.heat as u16 * 100 / 255
                )
            } else {
                format!("{}  /  Q SWAP", me.rig.title())
            }),
            Charges => {
                let state = |t: f32| {
                    if t > 0. {
                        format!("{t:.1}s")
                    } else {
                        "READY".to_owned()
                    }
                };
                Some(format!(
                    "HOOK {}    BURST {}",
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
                "F1  CONTROLS    TAB  STATS".into()
            }),
            Reticle => {
                col = if g.hurt_marker > 0. {
                    EMBER
                } else if g.hit_marker > 0. {
                    GOLD
                } else if g.arena.ray(me.eye(), s.aim(), 32.).is_some() && me.hook_cd <= 0. {
                    TIDE
                } else {
                    BONE
                };
                Some(
                    if s.view == View::Arena {
                        ""
                    } else if g.hit_marker > 0. {
                        "x"
                    } else {
                        "+"
                    }
                    .into(),
                )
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
                    "."
                };
                if s.view == View::Play && !behind {
                    let focal = 360. / (s.fov * 0.5).tan();
                    x += (focal * d.x / (-d.z).max(0.3)).clamp(-527., 527.);
                    y = (pad.y + 312. - focal * d.y / (-d.z).max(0.3))
                        .clamp(pad.y + 149., pad.y + 537.);
                }
                col = if attacking { accent(side) } else { GOLD };
                Some(format!("{}  {:.0}m", bearing, d.length()))
            }
            Banner if me.down <= 0. && me.rhythm.heat >= 215 => Some("VENTING".into()),
            Banner if me.down <= 0. && me.shield < 0.21 && me.recover > 0. => {
                Some("LOW SHIELD".into())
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
                format!("Invite: {}", s.room)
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
                        "\nPGUP / PGDN  {}/{}     {}",
                        page + 1,
                        pages,
                        g.teams.court()
                    ));
                }
                lines.push_str(if s.online() {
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
