//! Every swappable part has a maker, a name and a piece of league history.
//! These indices are cosmetic only and never enter movement, collision or reach.
pub const SLOTS: usize = 12;
pub const OPTIONS: usize = 3;
#[derive(Clone, Copy, Debug)]
pub struct Variant {
    pub name: &'static str,
    pub maker: &'static str,
    pub lore: &'static str,
}
const fn part(name: &'static str, maker: &'static str, lore: &'static str) -> Variant {
    assert!(!name.is_empty() && !maker.is_empty() && !lore.is_empty());
    Variant { name, maker, lore }
}
pub struct Slot {
    pub title: &'static str,
    pub variants: [Variant; OPTIONS],
}
pub const CATALOG: [Slot; SLOTS] = [
    Slot {
        title: "Helmet",
        variants: [
            part(
                "Kite",
                "Dawn Union",
                "The twin brows let rescue teams spot a face upside down.",
            ),
            part(
                "Latch",
                "Harbor Nine",
                "Its blunt crown commemorates the last terminal to reopen.",
            ),
            part(
                "Wisp",
                "Quiet Hours",
                "Night couriers wore the split crest before the league did.",
            ),
        ],
    },
    Slot {
        title: "Optics",
        variants: [
            part(
                "Crossing",
                "Dawn Union",
                "Two short lights marked a runner cleared for the crossing.",
            ),
            part(
                "Fanlight",
                "Harbor Nine",
                "One unbroken strip recalls a station window at sunrise.",
            ),
            part(
                "Triplet",
                "Quiet Hours",
                "Three lamps remember the crew that lit the dead ring.",
            ),
        ],
    },
    Slot {
        title: "Torso",
        variants: [
            part(
                "Sash",
                "Dawn Union",
                "A diagonal clasp traces the first safe route across the gap.",
            ),
            part(
                "Bellows",
                "Kiln Four",
                "Stacked ceramic scales match the vents of the old ferry.",
            ),
            part(
                "Cathedral",
                "Aster Works",
                "Tall ribs echo the arches over the east departure hall.",
            ),
        ],
    },
    Slot {
        title: "Shoulders",
        variants: [
            part(
                "Keel",
                "Harbor Nine",
                "A deckhand kept the original ridge after retiring to coaching.",
            ),
            part(
                "Crown",
                "Kiln Four",
                "Three bands were once reserved for crossing captains.",
            ),
            part(
                "Offset",
                "Dawn Union",
                "The left shell honors the crew's missing outbound platform.",
            ),
        ],
    },
    Slot {
        title: "Arms",
        variants: [
            part(
                "Switch",
                "Quiet Hours",
                "The short forearm light meant a free hand for the next core.",
            ),
            part(
                "Turnstile",
                "Harbor Nine",
                "Rounded cuffs remember the gates crews once vaulted.",
            ),
            part(
                "Folio",
                "Kiln Four",
                "Route slips used to ride under these overlapping tabs.",
            ),
        ],
    },
    Slot {
        title: "Legs",
        variants: [
            part(
                "Spring",
                "Dawn Union",
                "The long bright shin stripe tracks a landing for judges.",
            ),
            part(
                "Split rail",
                "Aster Works",
                "A double rib marks the tracks that separated during shift.",
            ),
            part(
                "Hightide",
                "Harbor Nine",
                "Flaring ankle pieces began with low-gravity dock skaters.",
            ),
        ],
    },
    Slot {
        title: "Back",
        variants: [
            part(
                "Compass",
                "Aster Works",
                "Every rescue print carries an outline of its first gyroscope.",
            ),
            part(
                "Outrigger",
                "Harbor Nine",
                "Twin raised fins let a spotter follow a runner behind cover.",
            ),
            part(
                "Perihelion",
                "Quiet Hours",
                "The tilted halo remembers a courier who looped the ring.",
            ),
        ],
    },
    Slot {
        title: "Cloth",
        variants: [
            part(
                "Short tab",
                "East Loom",
                "A clipped ribbon from the first departure board.",
            ),
            part(
                "Mantle",
                "East Loom",
                "A pleated hip flag recalls the evacuation ferry pennant.",
            ),
            part(
                "Streamer",
                "East Loom",
                "The long two-tail cut first appeared in a night relay.",
            ),
        ],
    },
    Slot {
        title: "Mark",
        variants: [
            part(
                "Threshold",
                "Sign Office",
                "A bar under the heart is the dispatch sign for home.",
            ),
            part(
                "Confluence",
                "Sign Office",
                "Two meeting lines remember the day the tracks rejoined.",
            ),
            part(
                "Zero hour",
                "Sign Office",
                "The open circle means a shift completed without a loss.",
            ),
        ],
    },
    Slot {
        title: "Palette",
        variants: [
            part(
                "Porcelain",
                "Kiln Four",
                "Pale ceramic plates first carried chalk messages to crews.",
            ),
            part(
                "Basalt",
                "Aster Works",
                "Dark shoulders match the rock where the old depot stood.",
            ),
            part(
                "Saffron",
                "East Loom",
                "Amber trim evokes warning cloth tied to the last live rail.",
            ),
        ],
    },
    Slot {
        title: "Signal",
        variants: [
            part(
                "Station",
                "Sign Office",
                "Trim follows the station color used by each team.",
            ),
            part(
                "Orchid",
                "Quiet Hours",
                "Violet was once the color of the unlisted night service.",
            ),
            part(
                "Lemon",
                "East Loom",
                "The early shuttle wore yellow to announce the end of curfew.",
            ),
        ],
    },
    Slot {
        title: "Finish",
        variants: [
            part(
                "Enamel",
                "Kiln Four",
                "Factory gloss saved from an unopened box of tram badges.",
            ),
            part(
                "Sinter",
                "Kiln Four",
                "Fine dry flecks recall the dust after eleven dark minutes.",
            ),
            part(
                "Mercury",
                "Aster Works",
                "Polished edges catch the light of the moving ring.",
            ),
        ],
    },
];
#[derive(Default, Copy, Clone, Debug, PartialEq, Eq)]
pub struct Suit([u8; SLOTS]);
impl Suit {
    pub fn preset(index: usize) -> Self {
        Self([(index % OPTIONS) as u8; SLOTS])
    }
    pub fn get(self, i: usize) -> usize {
        self.0[i] as usize
    }
    pub fn selected(self, i: usize) -> Variant {
        CATALOG[i].variants[self.get(i)]
    }
    pub fn turn(&mut self, i: usize, direction: i32) {
        self.0[i] = (i32::from(self.0[i]) + direction).rem_euclid(OPTIONS as i32) as u8;
    }
    pub fn pack(self) -> u32 {
        self.0
            .iter()
            .enumerate()
            .fold(0, |n, (i, v)| n | (u32::from(*v) << (2 * i)))
    }
    pub fn unpack(bits: u32) -> Option<Self> {
        if bits >> (2 * SLOTS) != 0 {
            return None;
        }
        let out = Self(std::array::from_fn(|i| ((bits >> (2 * i)) & 3) as u8));
        out.0.iter().all(|&v| (v as usize) < OPTIONS).then_some(out)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn each_slot_is_independent_and_has_a_story() {
        let mut a = Suit::default();
        for (i, slot) in CATALOG.iter().enumerate() {
            assert!(!slot.title.is_empty());
            for _ in 0..OPTIONS {
                let x = a.selected(i);
                assert!(x.lore.len() > 25 && !x.maker.is_empty());
                assert_eq!(Suit::unpack(a.pack()), Some(a));
                a.turn(i, 1);
            }
            assert_eq!(a, Suit::default());
        }
        assert!(Suit::unpack(3).is_none() && Suit::unpack(1 << 28).is_none());
    }
}
