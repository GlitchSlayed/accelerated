//! The dispatch board. Menu state is kept outside physics and network replication.
use accelerated::equipment::{CATALOG, SLOTS, Suit};
use accelerated::sim::{Mode, Rig};
use bevy::prelude::*;

pub const MODES: [Mode; 6] = [
    Mode::Break,
    Mode::Relay,
    Mode::Slipstream,
    Mode::Circuit,
    Mode::Convoy,
    Mode::Practice,
];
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
    pub offline: bool,
    pub touch: bool,
    pub teams: accelerated::format::Teams,
    pub page: usize,
    pub panel: Panel,
    pub row: usize,
    pub pointer: Option<Vec2>,
    pub preview: usize,
    pub suit: Suit,
    pub slot: usize,
    pub turn: i32,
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
    Save,
    Help,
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
            Panel::Kit => 6,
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
                    if self.offline {
                        "Free Run"
                    } else {
                        "Host a room"
                    }
                    .into(),
                    if self.offline {
                        "Controls"
                    } else {
                        "Join a room"
                    }
                    .into(),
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
                rows[0] = format!("Category   < {} >", CATALOG[self.slot].title);
                rows[1] = format!("Part       < {} >", self.suit.selected(self.slot).name);
                rows[2] = format!("Preset     < {} >", ["Kite", "Latch", "Wisp"][self.preview]);
                rows[3] = format!("Inspect    < {} >", self.rig.title());
                rows[4] = if self.touch {
                    "Use for this session"
                } else {
                    "Save loadout"
                }
                .into();
                rows[5] = "Back".into();
            }
            Panel::Settings => {
                let b = |x| if x { "ON" } else { "OFF" };
                rows[0] = format!(
                    "{:<14}< {:.2} >",
                    if self.touch { "Touch aim" } else { "Mouse" },
                    sensitivity * 1000.
                );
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
                return if self.offline {
                    Action::Stay
                } else {
                    Action::Exit
                };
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
        if (n.right || n.left) && matches!(self.panel, Panel::Home | Panel::Playlists | Panel::Host)
        {
            self.teams.cycle(n.right);
            self.page = 0;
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
                2 if self.offline => {
                    *mode = Mode::Practice;
                    return Action::Play;
                }
                3 if self.offline => return Action::Help,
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
                0 => self.slot = (self.slot as i32 + dir).rem_euclid(SLOTS as i32) as usize,
                1 => self.suit.turn(self.slot, dir),
                2 => {
                    self.preview = (self.preview as i32 + dir).rem_euclid(3) as usize;
                    self.suit = Suit::preset(self.preview);
                }
                3 => {
                    self.rig =
                        accelerated::circuit::RIGS[(self.rig as i32 + dir).rem_euclid(6) as usize]
                }
                4 => {
                    if activate {
                        return Action::Save;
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

const PROFILE: &str = "accelerated-loadout.txt";
impl Front {
    pub fn load(&mut self) {
        #[cfg(all(target_arch = "wasm32", feature = "browser"))]
        let Ok(Some(data)) = Self::storage().and_then(|s| {
            s.get_item(PROFILE)
                .map_err(|_| std::io::Error::other("Reading browser storage failed"))
        }) else {
            return;
        };
        #[cfg(not(all(target_arch = "wasm32", feature = "browser")))]
        let Ok(data) = std::fs::read_to_string(PROFILE) else {
            return;
        };
        if let Some(suit) = Self::decode(&data) {
            self.suit = suit;
            self.preview = self.suit.get(0);
        }
    }
    fn decode(data: &str) -> Option<Suit> {
        let value = data.trim().strip_prefix("ACCELERATED-01:")?;
        if value.len() != 6 {
            return None;
        }
        Suit::unpack(u32::from_str_radix(value, 16).ok()?)
    }
    fn encode(&self) -> String {
        format!("ACCELERATED-01:{:06x}", self.suit.pack())
    }
    #[cfg(all(target_arch = "wasm32", feature = "browser"))]
    fn storage() -> std::io::Result<web_sys::Storage> {
        web_sys::window()
            .and_then(|w| w.local_storage().ok().flatten())
            .ok_or_else(|| std::io::Error::other("No local storage"))
    }
    #[cfg(all(target_arch = "wasm32", feature = "browser"))]
    pub fn save(&self) -> std::io::Result<()> {
        Self::storage()?
            .set_item(PROFILE, &self.encode())
            .map_err(|_| std::io::Error::other("Saving browser loadout failed"))
    }
    #[cfg(not(all(target_arch = "wasm32", feature = "browser")))]
    pub fn save(&self) -> std::io::Result<()> {
        use std::io::{self, Write};
        if let Ok(meta) = std::fs::symlink_metadata(PROFILE)
            && (!meta.file_type().is_file()
                || !std::fs::read_to_string(PROFILE)?.starts_with("ACCELERATED-01:"))
        {
            return Err(io::Error::other("Not an Accelerated profile"));
        }
        let tmp = "accelerated-loadout.txt.new";
        let mut file = std::fs::File::create_new(tmp)?;
        writeln!(file, "{}", self.encode())?;
        file.sync_all()?;
        drop(file);
        std::fs::rename(tmp, PROFILE)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn edit_rotate_categories_and_round_trip_without_touching_other_slots() {
        let mut f = Front::default();
        f.focus(Panel::Kit, 0);
        let (mut mode, mut sensitivity, mut sway) = (Mode::Relay, 0.001, true);
        f.navigate(
            Nav {
                left: true,
                ..default()
            },
            &mut mode,
            &mut sensitivity,
            &mut sway,
        );
        assert_eq!(f.slot, SLOTS - 1);
        f.navigate(
            Nav {
                next: true,
                right: true,
                ..default()
            },
            &mut mode,
            &mut sensitivity,
            &mut sway,
        );
        assert_eq!(f.suit.get(SLOTS - 1), 1);
        assert_eq!(f.suit.get(0), 0);
        assert_eq!(Front::decode(&f.encode()), Some(f.suit));
        assert_eq!(Front::decode("ACCELERATED-01:FFFFFF"), None);
        assert_eq!(Front::decode("ACCELERATED-02:000000"), None);
        assert_eq!(mode, Mode::Relay);
        f.focus(Panel::Kit, 4);
        assert_eq!(
            f.navigate(
                Nav {
                    accept: true,
                    ..default()
                },
                &mut mode,
                &mut sensitivity,
                &mut sway
            ),
            Action::Save
        );
    }
}
#[cfg(test)]
mod web_tests {
    use super::*;
    #[test]
    fn offline_dispatch_cannot_open_a_native_room() {
        for row in 0..6 {
            let mut f = Front {
                offline: true,
                row,
                ..default()
            };
            let mut selected = Mode::Break;
            let act = f.navigate(
                Nav {
                    accept: true,
                    ..default()
                },
                &mut selected,
                &mut 0.003,
                &mut true,
            );
            assert!(!matches!(act, Action::Join | Action::Host));
            assert_ne!(f.panel, Panel::Host);
            if row == 2 {
                assert_eq!(selected, Mode::Practice);
                assert_eq!(act, Action::Play);
            }
            if row == 3 {
                assert_eq!(act, Action::Help);
            }
        }
    }
}
