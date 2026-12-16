//! Team sizes use contiguous, alternating Tide and Ember seats. Even on a short
//! roster the first two joins oppose each other. One side is never an array index.
use crate::sim::{HALF_X, HALF_Z, attack, team};
use bevy::prelude::*;

pub const MAX_TEAM: usize = 64;
pub const PRESETS: [usize; 8] = [1, 2, 3, 4, 8, 16, 32, 64];
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum Course {
    Standard,
    Fusebox,
    Ravel,
    Perihelion,
    Siltglass,
    LanternCut,
    BellThroat,
}
impl Course {
    pub fn allows(self, mode: crate::sim::Mode) -> bool {
        use crate::sim::Mode;
        match self {
            Self::Standard => true,
            Self::BellThroat => matches!(mode, Mode::Circuit | Mode::Relay),
            Self::LanternCut => matches!(mode, Mode::Relay | Mode::Break),
            Self::Siltglass => matches!(mode, Mode::Slipstream | Mode::Practice),
            Self::Perihelion => matches!(mode, Mode::Relay | Mode::Convoy),
            Self::Fusebox => matches!(mode, Mode::Break | Mode::Circuit),
            Self::Ravel => matches!(mode, Mode::Break | Mode::Slipstream),
        }
    }
}
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub struct Teams(u8, Course);
impl Default for Teams {
    fn default() -> Self {
        Self(3, Course::Standard)
    }
}
impl Teams {
    pub fn new(n: usize) -> Option<Self> {
        (1..=MAX_TEAM)
            .contains(&n)
            .then_some(Self(n as u8, Course::Standard))
    }
    pub fn on(self, course: Course) -> Option<Self> {
        let eligible = match course {
            Course::Standard => true,
            Course::BellThroat => (12..=24).contains(&self.size()),
            Course::LanternCut => (6..=12).contains(&self.size()),
            Course::Siltglass => (2..=4).contains(&self.size()),
            Course::Perihelion => self.size() >= 32,
            Course::Fusebox => self.size() <= 2,
            Course::Ravel => (4..=8).contains(&self.size()),
        };
        eligible.then_some(Self(self.0, course))
    }
    fn variants(self, mode: crate::sim::Mode) -> impl Iterator<Item = Self> {
        [
            Course::Fusebox,
            Course::Ravel,
            Course::Perihelion,
            Course::Siltglass,
            Course::LanternCut,
            Course::BellThroat,
        ]
        .into_iter()
        .filter(move |c| c.allows(mode))
        .filter_map(move |c| self.on(c))
    }
    pub fn alternate(self, mode: crate::sim::Mode) -> Option<Self> {
        self.variants(mode).next()
    }
    /// Slipstream at four per side has two alternatives. Finish the entire
    /// cycle instead of always returning to Standard after the first.
    pub fn next_court(self, mode: crate::sim::Mode) -> Self {
        if self.course() == Course::Standard {
            return self.alternate(mode).unwrap_or(self);
        }
        let mut choices = self.variants(mode);
        choices.find(|v| *v == self);
        choices.next().unwrap_or_else(|| self.standard())
    }
    pub fn bell(self) -> bool {
        self.1 == Course::BellThroat
    }
    pub fn lantern(self) -> bool {
        self.1 == Course::LanternCut
    }
    pub fn siltglass(self) -> bool {
        self.1 == Course::Siltglass
    }
    pub fn perihelion(self) -> bool {
        self.1 == Course::Perihelion
    }
    pub fn ravel(self) -> bool {
        self.1 == Course::Ravel
    }
    pub fn course(self) -> Course {
        self.1
    }
    pub fn fusebox(self) -> bool {
        self.1 == Course::Fusebox
    }
    pub fn standard(self) -> Self {
        Self(self.0, Course::Standard)
    }
    pub fn size(self) -> usize {
        self.0 as usize
    }
    pub fn slots(self) -> usize {
        self.size() * 2
    }
    pub fn cycle(&mut self, forward: bool) {
        self.0 = if forward {
            PRESETS
                .iter()
                .copied()
                .find(|n| *n > self.size())
                .unwrap_or(1)
        } else {
            PRESETS
                .iter()
                .copied()
                .rev()
                .find(|n| *n < self.size())
                .unwrap_or(MAX_TEAM)
        } as u8;
        if self.on(self.1).is_none() {
            self.1 = Course::Standard;
        }
    }
    pub fn scale(self) -> f32 {
        match self.0 {
            1 => 0.74,
            2 => 0.88,
            3 => 1.,
            4..=8 => 1.28,
            9..=16 => 1.76,
            17..=32 => 2.4,
            _ => 3.2,
        }
    }
    pub fn stretch(self) -> Vec3 {
        Vec3::new(self.scale(), 1., self.scale())
    }
    pub fn court(self) -> &'static str {
        if self.bell() {
            return "Bell Throat";
        }
        if self.lantern() {
            return "Lantern Cut";
        }
        if self.siltglass() {
            return "Siltglass";
        }
        if self.fusebox() {
            return "Fusebox";
        } else if self.ravel() {
            return "Ravel";
        } else if self.perihelion() {
            return "Perihelion";
        }
        match self.0 {
            1 | 2 => "Spur",
            3 => "Aerostat",
            4..=8 => "Exchange",
            9..=16 => "Viaduct",
            17..=32 => "Causeway",
            _ => "Terminus",
        }
    }
    pub fn outside(self, p: Vec3) -> bool {
        p.y < -6.5
            || p.x.abs() > HALF_X * self.scale() + 5.
            || p.z.abs() > HALF_Z * self.scale() + 5.
    }
    pub fn spawn(self, i: usize) -> Vec3 {
        let rank = i / 2;
        let (x, z) = if self.bell() {
            // A mirrored vestibule off the goal axis, with two exits around
            // the baffle. The back row stays short of the starting gate.
            (
                2.95 + 1.37 * (rank % 5) as f32,
                21.16 + 0.97 * (rank / 5) as f32,
            )
        } else if self.lantern() {
            // Twin alcoves. Leave a clear lane around each side of the concourse.
            let x = [7.1, 9.05, 11.][rank / 2 % 3];
            (
                if rank.is_multiple_of(2) { x } else { -x },
                if rank < 6 { 22.19 } else { 24.24 },
            )
        } else if self.siltglass() {
            (
                [-2.78, 2.78, -1., 1.][rank % 4],
                if rank < 2 { 21.38 } else { 23.3 },
            )
        } else if self.ravel() {
            // Two offset tunnel mouths behind the launch ramps.
            let x = if rank % 4 < 2 { 13.73 } else { 16.15 };
            (
                if rank.is_multiple_of(2) { x } else { -x },
                if rank < 4 { 25.6 } else { 28.15 },
            )
        } else if self.size() <= 3 {
            ([0., -7., 7.][rank % 3], 21. + (rank % 3) as f32 * 1.5)
        } else {
            let columns = self.size().min(11);
            let col = rank % columns;
            let row = rank / columns;
            let x = if col == 0 {
                0.
            } else {
                let offset = col.div_ceil(2) as f32 * 2.78;
                if col % 2 == 1 { -offset } else { offset }
            };
            (x, 21.17 + row as f32 * 0.691)
        };
        let sign = -attack(team(i)) * self.scale();
        Vec3::new(sign * x, 0.02, sign * z)
    }
}
