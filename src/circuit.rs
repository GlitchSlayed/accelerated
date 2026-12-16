//! Closed Circuit: an optional energy-tag variant. The player predicts the device
//! cadence; only Match resolves an arena contact, strip, shield break or a tag.
use crate::sim::{Burst, DT, Input, Match, Mode, Rig, Runner, team};
use bevy::prelude::*;

/// Tick offset from a committed edge. The same fixed-tick clock drives
/// the server, owner replay and the two rendered poses.
pub const PULSE_CONTACT_TICKS: u8 = 25;
pub const PULSE_AT: f32 = PULSE_CONTACT_TICKS as f32 * DT;
/// Presentation lifetime only. Recovery follows its own clock and no
/// gameplay checks rely on this countdown.
pub const PULSE_SWING: f32 = 0.793;
pub const PULSE_RADIUS: f32 = 3.65;

#[derive(Default, Copy, Clone, Debug)]
pub struct Rhythm {
    pub heat: u8,
    pub wind: u8,
    pub beats: u8,
    pub flash: u8,
    pub sequence: u8,
    pub confirm: u16,
    pub focus: bool,
}
#[derive(Copy, Clone, Debug)]
pub struct Ribbon {
    pub start: Vec3,
    pub end: Vec3,
    pub age: f32,
    pub rig: Rig,
    pub side: usize,
}

pub const RIGS: [Rig; 6] = [
    Rig::Pulse,
    Rig::Shear,
    Rig::Glint,
    Rig::Chorus,
    Rig::Aureole,
    Rig::Nocturne,
];
impl Rig {
    pub fn story(self) -> (&'static str, &'static str) {
        match self {
            Self::Pulse => (
                "Harbor Nine",
                "The two bells used to call passengers to the diving docks.",
            ),
            Self::Shear => (
                "Aster Works",
                "This light arc once drew the boundary of a closing carriage.",
            ),
            Self::Glint => (
                "Sign Office",
                "The ticket reader that sang every time it counted a survivor.",
            ),
            Self::Chorus => (
                "Dawn Union",
                "Three light pulses recall the last three trains home.",
            ),
            Self::Aureole => (
                "Kiln Four",
                "Its golden ring is a scale portrait of the first furnace.",
            ),
            Self::Nocturne => (
                "Quiet Hours",
                "A rose-colored line drawn where the night train vanished.",
            ),
        }
    }
    pub fn title(self) -> &'static str {
        match self {
            Self::Pulse => "PULSE",
            Self::Shear => "SHEAR",
            Self::Glint => "GLINT",
            Self::Chorus => "CHORUS",
            Self::Aureole => "AUREOLE",
            Self::Nocturne => "NOCTURNE",
        }
    }
    pub fn emitter(self) -> bool {
        matches!(self, Self::Glint | Self::Chorus | Self::Aureole)
    }
    pub fn from_index(n: u8) -> Option<Self> {
        RIGS.get(n as usize).copied()
    }
}
impl Mode {
    pub fn open_kit(self) -> bool {
        matches!(self, Self::Circuit | Self::Practice | Self::Convoy)
    }
}
impl Runner {
    pub fn reset_kit(&mut self, i: usize, mode: Mode) {
        if mode == Mode::Circuit {
            self.rig = RIGS[2 + (i / 2) % 4];
        }
    }
    pub fn select(&mut self, input: Input, mode: Mode, carrying: bool) {
        let n = if mode.open_kit() { RIGS.len() } else { 2 };
        if carrying || self.rhythm.wind != 0 || self.rhythm.beats != 0 {
            return;
        }
        let next = if input.slot != 0 && input.slot as usize <= n {
            RIGS[input.slot as usize - 1]
        } else if input.switch {
            RIGS[(self.rig as usize + 1) % n]
        } else {
            self.rig
        };
        if next != self.rig {
            // A post-impact change must not feed the Pulse recovery clock
            // to a different first-person animation.
            if self.rig == Rig::Pulse || next == Rig::Pulse {
                self.swing = 0.;
            }
            self.rig = next;
            self.strike_cd = self.strike_cd.max(0.19);
            self.rhythm.flash = 0;
        }
    }
    pub(crate) fn cancel_pulse(&mut self) {
        if self.rig == Rig::Pulse && self.rhythm.wind > 0 {
            self.rhythm.wind = 0;
            self.swing = 0.;
        }
    }
    /// One trigger edge starts a complete Chorus phrase or a telegraphed sword
    /// sweep. Switching cannot cancel the commitment or bypass recovery.
    pub fn cue(&mut self, input: Input, mode: Mode, carrying: bool) -> bool {
        let r = &mut self.rhythm;
        r.flash = r.flash.saturating_sub(1);
        r.focus = input.focus && self.rig.emitter() && !carrying;
        if r.flash == 0 {
            r.heat = r.heat.saturating_sub(1);
        }
        // Reserve the old input-to-input recovery on the initial edge. A
        // windup can be interrupted by a tag, possession or a round reset.
        if self.rig == Rig::Pulse {
            if carrying {
                self.cancel_pulse();
                return false;
            }
            if r.wind > 0 {
                r.wind -= 1;
                if r.wind == 0 {
                    self.swing = PULSE_SWING - PULSE_AT;
                    r.sequence = r.sequence.wrapping_add(1);
                    return true;
                }
            } else if input.strike && self.strike_cd <= 0. {
                r.wind = PULSE_CONTACT_TICKS;
                self.swing = PULSE_SWING;
                self.strike_cd = 1.02;
            }
            return false;
        }
        if carrying || !mode.open_kit() || self.rig == Rig::Shear {
            r.wind = 0;
            r.beats = 0;
            return false;
        }
        if r.wind > 0 {
            r.wind -= 1;
            if r.wind > 0 {
                return false;
            }
        } else {
            if self.strike_cd > 0. {
                return false;
            }
            if r.beats == 0 && !input.strike && !(input.trigger && self.rig == Rig::Glint) {
                return false;
            }
            match self.rig {
                Rig::Nocturne => {
                    r.wind = 32;
                    return false;
                }
                Rig::Aureole => {
                    r.wind = 22;
                    return false;
                }
                Rig::Chorus if r.beats == 0 => r.beats = 3,
                _ => {}
            }
        }
        let (ticks, cost) = match self.rig {
            Rig::Glint => (10, 16),
            Rig::Chorus => {
                r.beats -= 1;
                (if r.beats == 0 { 39 } else { 8 }, 23)
            }
            Rig::Aureole => (62, 74),
            Rig::Nocturne => (86, 0),
            _ => return false,
        };
        r.heat = r.heat.saturating_add(cost);
        r.sequence = r.sequence.wrapping_add(1);
        self.strike_cd = DT * (ticks as f32 - 0.25);
        r.flash = 9;
        self.swing = if self.rig == Rig::Nocturne {
            0.31
        } else {
            0.073
        };
        if r.heat >= 220 {
            r.beats = 0;
            self.strike_cd = 1.15;
        }
        true
    }
}
impl Match {
    pub(crate) fn play_cue(&mut self, i: usize) {
        let player = self.runners[i];
        let rig = player.rig;
        let side = team(i);
        let start = player.eye();
        if rig == Rig::Nocturne {
            self.impacts.push(Burst {
                p: player.mid() + player.aim * 1.66,
                t: 0.,
                radius: 2.24,
                side,
            });
            let mut tagged = 0;
            for j in 0..self.count() {
                if !self.active(j) || team(j) == side || self.runners[j].guard > 0. {
                    continue;
                }
                let p = self.runners[j].mid();
                let delta = p - player.mid();
                if delta.length() < 3.9
                    && delta.normalize_or_zero().dot(player.aim) > 0.42
                    && self.arena.clear(player.mid(), p)
                {
                    self.contact(
                        i,
                        j,
                        1. + crate::sim::HEALTH_CAPACITY,
                        player.aim * 4.,
                        true,
                    );
                    tagged += 1;
                    if tagged == 2 {
                        break;
                    }
                }
            }
            return;
        }
        // A visible, deterministic spiral opens up with sustained energy.
        let (range, drain, scatter) = match rig {
            Rig::Glint => (38., 0.14, 0.035),
            Rig::Chorus => (57., 0.183, 0.021),
            Rig::Aureole => (86., 0.67, 0.004),
            _ => return,
        };
        let phase = player.rhythm.sequence as f32 * 2.4;
        let width = scatter
            * (player.rhythm.heat as f32 / 220.)
            * if player.rhythm.focus { 0.34 } else { 1. };
        let aim = (player.aim
            + Vec3::Y * phase.cos() * width
            + player.aim.cross(Vec3::Y) * phase.sin() * width)
            .normalize_or_zero();
        let wall = self.arena.ray(start, aim, range).map(|(_, at)| at);
        let mut distance = wall.map_or(range, |p| p.distance(start));
        let mut contact = None;
        for j in 0..self.count() {
            let p = self.runners[j];
            if !self.active(j) || team(j) == side || p.guard > 0. {
                continue;
            }
            // The same two overlapping tag bubbles apply regardless of cosmetic silhouette.
            for point in [p.mid(), p.eye()] {
                let d = point - start;
                let along = aim.dot(d);
                if along > 0.
                    && along < distance
                    && (d - aim * along).length_squared() < 0.57 * 0.57
                {
                    distance = along;
                    contact = Some(j);
                }
            }
        }
        let end = start + aim * distance;
        if let Some(j) = contact {
            self.contact(i, j, drain, aim * 0.34, rig == Rig::Aureole);
        } else if wall.is_some() {
            self.stats[i].changes += self.arena.fracture(end, 0.91, drain * 1.16, side) as u16;
        }
        self.ribbons.push(Ribbon {
            start: start + aim * 0.49 - Vec3::Y * 0.159,
            end,
            age: 0.,
            rig,
            side,
        });
        self.impacts.push(Burst {
            p: end,
            t: 0.,
            radius: if contact.is_some() { 0.65 } else { 0.34 },
            side,
        });
    }
    pub(crate) fn contact(&mut self, i: usize, j: usize, drain: f32, kick: Vec3, strip: bool) {
        let drain = if self.mode == Mode::Convoy {
            drain * 0.48 / self.runners[j].ride.spec().capacity
        } else {
            drain
        };
        // The host consumes shield first and applies only overdraw to health.
        // A fresh shield can protect low health, but never replaces lost health.
        let target = &mut self.runners[j];
        target.v += kick;
        let spill = (drain - target.shield).max(0.);
        let broke = target.shield > 0. && drain >= target.shield;
        target.shield = (target.shield - drain).max(0.);
        target.recover = 2.4;
        let left = target.health - spill / crate::sim::HEALTH_CAPACITY;
        target.health = if left < 0.00001 { 0. } else { left };
        let tagged = target.health == 0.;
        if self.mode == Mode::Convoy {
            let before = self.runners[j].ride.lost;
            self.runners[j].ride.detach(self.runners[j].shield);
            if before != self.runners[j].ride.lost {
                self.impacts.push(Burst {
                    p: self.runners[j].mid(),
                    t: 0.,
                    radius: 1.72,
                    side: team(j),
                });
            }
        }
        self.runners[i].rhythm.confirm = self.runners[i].rhythm.confirm.wrapping_add(1);
        if i == 0 {
            self.hit_marker = 0.2;
        }
        if j == 0 {
            self.hurt_marker = 0.33;
            self.shake = 0.12;
        }
        if self.ball.holder == Some(j) && (strip || broke || tagged) {
            self.eject(j, kick * 0.44 + Vec3::Y * 3.);
            self.stats[i].takeaways += 1;
            if i == 0 {
                self.announce("STRIP  /  LOOSE CORE", 0.85);
            }
        }
        if tagged {
            self.stats[i].tags += 1;
            self.tag_out(j);
            if i == 0 {
                self.announce("TAG CONFIRMED", 0.6);
            }
        } else if broke && i == 0 {
            self.announce("SHIELD BREAK", 0.5);
        }
    }
}
