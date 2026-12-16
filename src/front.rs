//! The dispatch board. Menu state is kept outside physics and network replication.
use accelerated::sim::{Mode, Rig};
use bevy::prelude::*;

pub const MODES: [Mode; 4] = [Mode::Break, Mode::Relay, Mode::Slipstream, Mode::Practice];
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Panel {
    #[default]
    Home,
    Playlists,
    Host,
    Kit,
    Settings,
}
#[derive(Default)]
pub struct Front {
    pub panel: Panel,
    pub row: usize,
    pub pointer: Option<Vec2>,
    pub preview: usize,
    pub rig: Rig,
    pub fov_steps: i32,
    pub invert: bool,
    pub silent: bool,
    pub pad: bool,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    Stay,
    Play,
    Host,
    Join,
    Exit,
}
#[derive(Default)]
pub struct Nav {
    pub back: bool,
    pub next: bool,
    pub prev: bool,
    pub left: bool,
    pub right: bool,
    pub accept: bool,
    pub click: bool,
    pub hotkey: Option<usize>,
    pub pointer: Option<Vec2>,
}

impl Front {
    pub fn length(&self) -> usize {
        match self.panel {
            Panel::Home => 6,
            Panel::Playlists => MODES.len(),
            Panel::Host => MODES.len() - 1,
            Panel::Kit => 3,
            Panel::Settings => 6,
        }
    }
    pub fn title(&self) -> &'static str {
        match self.panel {
            Panel::Home => "DISPATCH",
            Panel::Playlists => "PLAYLISTS",
            Panel::Host => "CREATE ROOM",
            Panel::Kit => "EQUIPMENT",
            Panel::Settings => "SETTINGS",
        }
    }
    pub fn options(&self, mode: Mode, sensitivity: f32, sway: bool) -> [String; 6] {
        let mut rows: [String; 6] = Default::default();
        match self.panel {
            Panel::Home => {
                rows = [
                    "Quick play".into(),
                    "Playlists".into(),
                    "Host a room".into(),
                    "Join a room".into(),
                    "Equipment".into(),
                    "Settings".into(),
                ]
            }
            Panel::Playlists | Panel::Host => {
                for (i, m) in MODES.iter().enumerate().take(self.length()) {
                    rows[i] = format!("{}  {}", if *m == mode { "+" } else { " " }, m.title());
                }
            }
            Panel::Kit => {
                rows[0] = format!(
                    "Shell       < {} >",
                    ["Kite", "Latch", "Wisp"][self.preview]
                );
                rows[1] = format!(
                    "Rig         < {} >",
                    if self.rig == Rig::Pulse {
                        "Pulse"
                    } else {
                        "Shear"
                    }
                );
                rows[2] = "Back".into();
            }
            Panel::Settings => {
                let b = |x| if x { "ON" } else { "OFF" };
                rows[0] = format!("Mouse         < {:.2} >", sensitivity * 1000.);
                rows[1] = format!("Field of view < {} >", 74 + self.fov_steps * 4);
                rows[2] = format!("Camera sway   < {} >", b(sway));
                rows[3] = format!("Invert aim    < {} >", b(self.invert));
                rows[4] = format!("Sound cues    < {} >", b(!self.silent));
                rows[5] = "Back".into();
            }
        }
        rows
    }
    pub fn focus(&mut self, p: Panel, row: usize) {
        self.panel = p;
        self.row = row.min(self.length() - 1);
    }
    pub fn navigate(
        &mut self,
        n: Nav,
        mode: &mut Mode,
        sensitivity: &mut f32,
        sway: &mut bool,
    ) -> Action {
        if n.back {
            if self.panel == Panel::Home {
                return Action::Exit;
            }
            let index = match self.panel {
                Panel::Playlists => 1,
                Panel::Host => 2,
                Panel::Kit => 4,
                Panel::Settings => 5,
                _ => 0,
            };
            self.focus(Panel::Home, index);
            return Action::Stay;
        }
        if let Some(k) = n.hotkey {
            self.focus(Panel::Playlists, k);
            *mode = MODES[self.row];
            return Action::Stay;
        }
        if n.next {
            self.row = (self.row + 1) % self.length();
        }
        if n.prev {
            self.row = (self.row + self.length() - 1) % self.length();
        }
        let mut activate = n.accept;
        if let Some(p) = n.pointer {
            let idx = ((p.y - 223.) / 47.).floor();
            if (40.0..473.).contains(&p.x) && idx >= 0. && (idx as usize) < self.length() {
                if self.pointer != n.pointer || n.click {
                    self.row = idx as usize;
                }
                activate |= n.click;
            }
        }
        self.pointer = n.pointer;
        let change = n.left || n.right || activate;
        let dir = if n.left { -1 } else { 1 };
        match self.panel {
            Panel::Home if activate => match self.row {
                0 => return Action::Play,
                1 => self.focus(
                    Panel::Playlists,
                    MODES.iter().position(|m| m == mode).unwrap_or(0),
                ),
                2 => {
                    self.focus(
                        Panel::Host,
                        MODES.iter().position(|m| m == mode).unwrap_or(0),
                    );
                    *mode = MODES[self.row];
                }
                3 => return Action::Join,
                4 => self.focus(Panel::Kit, 0),
                _ => self.focus(Panel::Settings, 0),
            },
            Panel::Playlists | Panel::Host => {
                *mode = MODES[self.row];
                if activate {
                    return if self.panel == Panel::Host {
                        Action::Host
                    } else {
                        Action::Play
                    };
                }
            }
            Panel::Kit if change => match self.row {
                0 => self.preview = (self.preview as i32 + dir).rem_euclid(3) as usize,
                1 => {
                    self.rig = if self.rig == Rig::Pulse {
                        Rig::Shear
                    } else {
                        Rig::Pulse
                    }
                }
                _ => self.focus(Panel::Home, 4),
            },
            Panel::Settings if change => match self.row {
                0 => *sensitivity = (*sensitivity + dir as f32 * 0.0002).clamp(0.00035, 0.009),
                1 => self.fov_steps = (self.fov_steps + dir).clamp(-3, 6),
                2 => *sway = !*sway,
                3 => self.invert = !self.invert,
                4 => self.silent = !self.silent,
                _ => self.focus(Panel::Home, 5),
            },
            _ => {}
        }
        Action::Stay
    }
}
