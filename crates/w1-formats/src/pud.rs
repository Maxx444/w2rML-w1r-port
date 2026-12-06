//! Warcraft II map files (`.pud`), as far as writing a converted Warcraft I level needs.
//!
//! Layout, checked against all 205 maps that ship with Warcraft II Remastered (`x86\Data\Maps`
//! and `Campaign`; see `docs/formats.md`): a run of sections, each a 4-letter name, a `u32`
//! length and that many bytes. Every shipped map has them in this order:
//!
//! `TYPE` 16, `VER ` 2, `DESC` 32, `OWNR` 16, `ERA ` 2 (some add `ERAX`), `DIM ` 4, `UDTA` 5696,
//! `UGRD` 782, `SIDE` 16, `SGLD` 32, `SLBR` 32, `SOIL` 32, `AIPL` 16, `MTXM`, `SQM `, `OILM`,
//! `REGM`, `UNIT`, and on most a 4-byte `SIGN`.
//!
//! A converted map borrows `TYPE`, `VER `, `UDTA` and `UGRD` (the stock unit and upgrade rules)
//! from one of the player's own maps and writes the rest. It leaves `SIGN` out, as 43 of the
//! shipped maps do.

use crate::{Error, Result};

pub struct Pud {
    pub sections: Vec<([u8; 4], Vec<u8>)>,
}

/// One entry of the `UNIT` section.
#[derive(Clone, Copy, Debug)]
pub struct PudUnit {
    pub x: u16,
    pub y: u16,
    pub kind: u8,
    pub owner: u8,
    /// Gold in a mine divided by 2500; 1 for ordinary units and 0 for start locations in the
    /// shipped maps.
    pub value: u16,
}

/// `OWNR` values seen in the shipped maps.
pub const OWNER_NEUTRAL: u8 = 2;
pub const OWNER_NOBODY: u8 = 3;
pub const OWNER_COMPUTER: u8 = 4;
pub const OWNER_PERSON: u8 = 5;
pub const OWNER_RESCUE: u8 = 6;
/// The slot neutral things (gold mines) belong to.
pub const NEUTRAL_SLOT: u8 = 15;

pub const UNIT_GOLD_MINE: u8 = 92;
pub const UNIT_START_HUMAN: u8 = 94;
pub const UNIT_START_ORC: u8 = 95;

impl Pud {
    pub fn parse(b: &[u8]) -> Result<Pud> {
        let mut sections = Vec::new();
        let mut o = 0;
        while o + 8 <= b.len() {
            let name = [b[o], b[o + 1], b[o + 2], b[o + 3]];
            let len = u32::from_le_bytes([b[o + 4], b[o + 5], b[o + 6], b[o + 7]]) as usize;
            if o + 8 + len > b.len() {
                return Err(Error::Layout(format!("map section {} runs past the end of the file", String::from_utf8_lossy(&name))));
            }
            sections.push((name, b[o + 8..o + 8 + len].to_vec()));
            o += 8 + len;
        }
        if o != b.len() || sections.first().is_none_or(|s| &s.0 != b"TYPE") {
            return Err(Error::Layout("not a Warcraft II map: it does not start with a TYPE section".into()));
        }
        Ok(Pud { sections })
    }

    pub fn get(&self, name: &[u8; 4]) -> Option<&[u8]> {
        self.sections.iter().find(|s| &s.0 == name).map(|s| s.1.as_slice())
    }

    /// Replaces a section's bytes, or adds the section at the end if the map has none.
    pub fn set(&mut self, name: &[u8; 4], data: Vec<u8>) {
        match self.sections.iter_mut().find(|s| &s.0 == name) {
            Some(s) => s.1 = data,
            None => self.sections.push((*name, data)),
        }
    }

    pub fn remove(&mut self, name: &[u8; 4]) {
        self.sections.retain(|s| &s.0 != name);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut out = Vec::new();
        for (name, data) in &self.sections {
            out.extend_from_slice(name);
            out.extend_from_slice(&(data.len() as u32).to_le_bytes());
            out.extend_from_slice(data);
        }
        out
    }
}

pub fn units_section(units: &[PudUnit]) -> Vec<u8> {
    let mut out = Vec::with_capacity(units.len() * 8);
    for u in units {
        out.extend_from_slice(&u.x.to_le_bytes());
        out.extend_from_slice(&u.y.to_le_bytes());
        out.push(u.kind);
        out.push(u.owner);
        out.extend_from_slice(&u.value.to_le_bytes());
    }
    out
}

pub fn words(values: &[u16]) -> Vec<u8> {
    values.iter().flat_map(|v| v.to_le_bytes()).collect()
}

/// The stock Warcraft II unit that stands in for a Warcraft I unit type until the port has its
/// own units: its type number, its name, and whether it is the same thing (`true`) or only the
/// nearest that exists (`false`). Type numbers are Warcraft II's own, in the order of its unit
/// names (0 Footman ... 92 Gold Mine).
/// The unit data a map carries in its `UDTA` section: a 2-byte word (1 = "use the game's own
/// numbers", 0 = "use these") and then the game's unit data file, 110 unit types. Only the
/// 5696-byte kind is handled (the game's `unitdato.dat`). Layout checked against the shipped
/// maps; see `docs/formats.md`.
pub struct UnitData<'a>(pub &'a mut [u8]);

/// Where each list starts inside the section, and how many bytes one entry takes.
const UD_SIGHT: (usize, usize) = (2 + 1236, 4);
const UD_HIT_POINTS: (usize, usize) = (2 + 1676, 2);
const UD_TIME: (usize, usize) = (2 + 2006, 1);
const UD_GOLD: (usize, usize) = (2 + 2116, 1);
const UD_LUMBER: (usize, usize) = (2 + 2226, 1);
const UD_RANGE: (usize, usize) = (2 + 3326, 1);
const UD_REACT_COMPUTER: (usize, usize) = (2 + 3436, 1);
const UD_REACT_PLAYER: (usize, usize) = (2 + 3546, 1);
const UD_ARMOR: (usize, usize) = (2 + 3656, 1);
const UD_BASIC: (usize, usize) = (2 + 3986, 1);
const UD_PIERCING: (usize, usize) = (2 + 4096, 1);
/// What a unit shoots, one byte per unit (read 2026-11-29 from the game's `unitdato.dat`: 29 for
/// the close fighters, Ballista 14, Catapult 13, Archer 15, Axethrower 16).
const UD_MISSILE: (usize, usize) = (2 + 4426, 1);
/// What a right-click on a target orders, one byte for each of the first 58 unit types only
/// (read 2026-12-06 from a converted map: 1 for the fighters, 2 for the Critter, 5 for the
/// Dwarves and the Sappers).
const UD_RIGHT_CLICK: (usize, usize) = (2 + 4866, 1);
const RIGHT_CLICK_UNITS: u8 = 58;
/// What a unit may attack, one byte per unit (read the same day: 1 for the ground fighters, 7
/// for the Berserker and the Daemon, 0 for the Critter).
const UD_CAN_TARGET: (usize, usize) = (2 + 5144, 1);
/// A unit's flags, four bytes per unit. Every fighter read that day carries `FLAG_CAN_ATTACK`
/// (Grunt, Ogre, Skeleton, Attack Peon, Berserker, Uther); the Critter does not.
const UD_FLAGS: (usize, usize) = (2 + 5254, 4);
const FLAG_CAN_ATTACK: u32 = 0x0008_0000;

/// Warcraft II's Grunt and Critter.
pub const W2_GRUNT: u8 = 1;
pub const W2_CRITTER: u8 = 57;

/// Warcraft I's Human Catapult and Warcraft II's two siege engines.
pub const W1_HUMAN_CATAPULT: u8 = 4;
const W2_BALLISTA: u8 = 4;
const W2_CATAPULT: u8 = 5;

/// What the stock Catapult shoots, read from the game's own unit data file (`Rez\unitdato.dat`,
/// which is a map's `UDTA` section without its first word). For giving the Ballista the stone
/// where there is no map to do it: an extension's rules take a `missile` number per unit.
pub fn stock_catapult_shot(unit_data_file: &[u8]) -> Option<u8> {
    stock_shot(unit_data_file, W2_CATAPULT)
}

/// Warcraft I's Spearman and the Warcraft II Archer. Warcraft I has one arrow, which its Archer
/// and its Spearman both shoot; the Spearman's stand-in, the Troll Axethrower, throws an axe.
pub const W1_SPEARMAN: u8 = 9;
pub const W2_ARCHER: u8 = 8;

/// What a stock unit shoots, read from the same file.
pub fn stock_shot(unit_data_file: &[u8], unit: u8) -> Option<u8> {
    if unit_data_file.len() != UnitData::LEN - 2 {
        return None;
    }
    unit_data_file.get(UD_MISSILE.0 - 2 + unit as usize).copied()
}

impl UnitData<'_> {
    pub const LEN: usize = 5696;

    fn get(&self, (start, size): (usize, usize), unit: u8) -> u32 {
        let o = start + unit as usize * size;
        (0..size).fold(0, |v, i| v | (self.0[o + i] as u32) << (8 * i))
    }

    fn put(&mut self, (start, size): (usize, usize), unit: u8, value: u32) {
        let o = start + unit as usize * size;
        (0..size).for_each(|i| self.0[o + i] = (value >> (8 * i)) as u8);
    }

    /// How many cells a unit covers, across and down (the list of pairs at 2446: two `u16` per
    /// unit). Checked on the stock data: Town Hall 4 x 4, Farm 2 x 2, Barracks 3 x 3, Footman 1 x 1.
    pub fn size(&self, unit: u8) -> (usize, usize) {
        let o = 2 + 2446 + unit as usize * 4;
        let word = |o: usize| u16::from_le_bytes([self.0[o], self.0[o + 1]]) as usize;
        (word(o), word(o + 2))
    }

    /// Gives a unit another ground: how many cells it covers, and the box drawn round it when it
    /// is picked (the list of pairs right after the sizes, in classic pixels: the stock ones
    /// are a cell's 32 times the cells, less one). Marks the section "use these". Returns the
    /// size it had.
    pub fn set_size(&mut self, unit: u8, (w, h): (usize, usize)) -> (usize, usize) {
        let before = self.size(unit);
        self.0[0] = 0;
        self.0[1] = 0;
        let o = 2 + 2446 + unit as usize * 4;
        let b = 2 + 2886 + unit as usize * 4;
        for (at, value) in [(o, w), (o + 2, h), (b, w * 32 - 1), (b + 2, h * 32 - 1)] {
            self.0[at..at + 2].copy_from_slice(&(value as u16).to_le_bytes());
        }
        before
    }

    /// The box drawn round a picked unit, in classic pixels.
    pub fn box_size(&self, unit: u8) -> (usize, usize) {
        let o = 2 + 2886 + unit as usize * 4;
        let word = |o: usize| u16::from_le_bytes([self.0[o], self.0[o + 1]]) as usize;
        (word(o), word(o + 2))
    }

    /// Makes sure the section is the kind this code knows, by reading numbers everyone knows
    /// (the stock Footman: 60 hit points, 600 gold, armor 2, damage 6 and 3, sight 4).
    pub fn check_stock(&self) -> Result<()> {
        // the length first: the readers below take it for granted
        if self.0.len() != Self::LEN {
            return Err(Error::Layout(format!(
                "the borrowed unit data is {} bytes long, not the {} this tool knows",
                self.0.len(),
                Self::LEN
            )));
        }
        let footman = (
            self.0.len(),
            self.get(UD_HIT_POINTS, 0),
            self.get(UD_GOLD, 0),
            self.get(UD_ARMOR, 0),
            self.get(UD_BASIC, 0),
            self.get(UD_PIERCING, 0),
            self.get(UD_SIGHT, 0),
        );
        if footman != (Self::LEN, 60, 60, 2, 6, 3, 4) {
            return Err(Error::Layout(format!(
                "the borrowed unit data is not laid out as expected (length, Footman hit points, gold, armor, damage, sight: {footman:?})"
            )));
        }
        Ok(())
    }

    /// Gives Warcraft II unit `unit` the numbers of a Warcraft I unit type and marks the section
    /// as "use these". Returns what the hit points, armor, damage (basic, piercing) and range
    /// were before.
    ///
    /// Hit points, armor and both damage parts carry over as they are: Warcraft II works a blow
    /// out the same way (`piercing + max(0, basic - armor)`), then takes a random 50 to 100% of
    /// it, where Warcraft I lands the whole blow four times in five. Range, cost and build time
    /// use the same scales in both games. The two reaction ranges and sight are raised to the
    /// range where they were shorter, and otherwise left. Cost and time are only written for
    /// things that can be made; armor, damage and range only for units (Warcraft I's buildings
    /// have none).
    ///
    /// The shot: Warcraft I's two catapults throw the same stone (its table of shots at
    /// `00708788` has 1 for both), but Warcraft II's Ballista shoots a bolt. So the Ballista,
    /// standing for the Human Catapult, is given whatever the stock Catapult shoots.
    pub fn set_from_w1(&mut self, unit: u8, w1_kind: u8, s: &crate::level::Stats) -> (u32, u32, u32, u32, u32) {
        let before = (
            self.get(UD_HIT_POINTS, unit),
            self.get(UD_ARMOR, unit),
            self.get(UD_BASIC, unit),
            self.get(UD_PIERCING, unit),
            self.get(UD_RANGE, unit),
        );
        self.0[0] = 0;
        self.0[1] = 0;
        self.put(UD_HIT_POINTS, unit, s.hit_points as u32);
        if w1_kind < 32 {
            self.put(UD_ARMOR, unit, s.armor as u32);
            self.put(UD_BASIC, unit, s.basic_damage as u32);
            self.put(UD_PIERCING, unit, s.piercing_damage as u32);
            self.put(UD_RANGE, unit, s.range as u32);
            for field in [UD_REACT_COMPUTER, UD_REACT_PLAYER, UD_SIGHT] {
                if self.get(field, unit) < s.range as u32 {
                    self.put(field, unit, s.range as u32);
                }
            }
            if w1_kind == W1_HUMAN_CATAPULT && unit == W2_BALLISTA {
                let stone = self.get(UD_MISSILE, W2_CATAPULT);
                self.put(UD_MISSILE, unit, stone);
            }
        }
        if s.time > 0 {
            self.put(UD_TIME, unit, s.time as u32);
            self.put(UD_GOLD, unit, s.gold as u32);
            self.put(UD_LUMBER, unit, s.lumber as u32);
        }
        before
    }

    /// A trial (2026-12-06). Gives `unit` what the fighter `like` has and a Critter lacks: what
    /// it may attack, what a right-click orders, the two reaction ranges, the "can attack"
    /// flag, and sight where it was shorter. Its hit points, armor and damage are not touched.
    /// Returns what "can target", the right-click order and the flags were before, or `None`
    /// (and changes nothing) for a unit past the right-click list.
    ///
    /// Whether the game then lets a Critter fight, or goes on treating it as an animal that
    /// wanders, is what the trial is for.
    pub fn make_fighter(&mut self, unit: u8, like: u8) -> Option<(u32, u32, u32)> {
        if unit >= RIGHT_CLICK_UNITS || like >= RIGHT_CLICK_UNITS {
            return None;
        }
        let before = (self.get(UD_CAN_TARGET, unit), self.get(UD_RIGHT_CLICK, unit), self.get(UD_FLAGS, unit));
        self.0[0] = 0;
        self.0[1] = 0;
        for field in [UD_CAN_TARGET, UD_RIGHT_CLICK, UD_REACT_COMPUTER, UD_REACT_PLAYER] {
            let value = self.get(field, like);
            self.put(field, unit, value);
        }
        let sight = self.get(UD_SIGHT, like);
        if self.get(UD_SIGHT, unit) < sight {
            self.put(UD_SIGHT, unit, sight);
        }
        let flags = before.2 | (self.get(UD_FLAGS, like) & FLAG_CAN_ATTACK);
        self.put(UD_FLAGS, unit, flags);
        Some(before)
    }

    /// What `unit` may attack, what a right-click orders (0 past that list), its two reaction
    /// ranges (computer's, player's) and whether it has the "can attack" flag.
    pub fn fighting(&self, unit: u8) -> (u32, u32, u32, u32, bool) {
        (
            self.get(UD_CAN_TARGET, unit),
            if unit < RIGHT_CLICK_UNITS { self.get(UD_RIGHT_CLICK, unit) } else { 0 },
            self.get(UD_REACT_COMPUTER, unit),
            self.get(UD_REACT_PLAYER, unit),
            self.get(UD_FLAGS, unit) & FLAG_CAN_ATTACK != 0,
        )
    }
}

pub fn stand_in(w1_kind: u8) -> Option<(u8, &'static str, bool)> {
    Some(match w1_kind {
        0 => (0, "Footman", true),
        1 => (1, "Grunt", true),
        2 => (2, "Peasant", true),
        3 => (3, "Peon", true),
        // the same siege engine under another name; its shot is changed in `set_from_w1`
        4 => (4, "Ballista", true),
        5 => (5, "Catapult", true),
        6 => (6, "Knight", true),
        7 => (7, "Ogre", false),
        8 => (8, "Elven Archer", true),
        9 => (9, "Troll Axethrower", false),
        10 => (10, "Mage", false),
        11 => (11, "Death Knight", false),
        12 => (12, "Paladin", false),
        13 => (13, "Ogre-Mage", false),
        14 => (24, "Khadgar", false),
        15 => (50, "Lothar", true),
        16 => (2, "Peasant", false),
        17 | 18 => (1, "Grunt", false),
        19 => (7, "Ogre", true),
        21 | 22 | 24 => (57, "Critter", false),
        23 | 28 | 31 => (56, "Daemon", w1_kind == 28),
        25 => (16, "Attack Peasant", false),
        26 | 27 => (55, "Skeleton", true),
        32 => (58, "Farm", true),
        33 => (59, "Pig Farm", true),
        34 => (60, "Human Barracks", true),
        35 => (61, "Orc Barracks", true),
        36 => (62, "Church", true),
        37 => (63, "Altar of Storms", false),
        38 => (64, "Scout Tower", true),
        39 => (65, "Watch Tower", true),
        40 => (74, "Town Hall", true),
        41 => (75, "Great Hall", true),
        42 => (76, "Elven Lumber Mill", true),
        43 => (77, "Troll Lumber Mill", true),
        44 => (66, "Stables", true),
        45 => (67, "Ogre Mound", false),
        46 => (82, "Human Blacksmith", true),
        47 => (83, "Orc Blacksmith", true),
        48 => (90, "Castle", false),
        49 => (91, "Fortress", false),
        50 => (UNIT_GOLD_MINE, "Gold Mine", true),
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::level::Stats;

    #[test]
    fn a_building_gets_another_ground_and_the_box_that_goes_with_it() {
        let mut bytes = section();
        let mut data = UnitData(&mut bytes);
        // the stock Town Hall: 4 x 4 cells
        data.0[2 + 2446 + 74 * 4] = 4;
        data.0[2 + 2446 + 74 * 4 + 2] = 4;
        data.0[0] = 1;
        assert_eq!(data.set_size(74, (3, 3)), (4, 4));
        assert_eq!((data.size(74), data.box_size(74)), ((3, 3), (95, 95)));
        // the neighbours in both lists are left alone, and the section says "use these"
        assert_eq!((data.size(73), data.size(75), data.box_size(73), data.box_size(75)), ((0, 0), (0, 0), (0, 0), (0, 0)));
        assert_eq!(&data.0[..2], &[0, 0]);
    }

    /// A unit data section with nothing in it but the stock Footman's numbers that `check_stock`
    /// looks for, and the two siege engines' shots.
    fn section() -> Vec<u8> {
        let mut bytes = vec![0u8; UnitData::LEN];
        bytes[0] = 1;
        let mut data = UnitData(&mut bytes);
        data.put(UD_HIT_POINTS, 0, 60);
        data.put(UD_GOLD, 0, 60);
        data.put(UD_ARMOR, 0, 2);
        data.put(UD_BASIC, 0, 6);
        data.put(UD_PIERCING, 0, 3);
        data.put(UD_SIGHT, 0, 4);
        data.put(UD_MISSILE, W2_BALLISTA, 14);
        data.put(UD_MISSILE, W2_CATAPULT, 13);
        bytes
    }

    const CATAPULT: Stats = Stats { hit_points: 120, armor: 0, basic_damage: 255, piercing_damage: 0, range: 8, gold: 90, lumber: 20, time: 100 };

    #[test]
    fn the_stock_check_knows_the_footman() {
        let mut bytes = section();
        assert!(UnitData(&mut bytes).check_stock().is_ok());
        bytes[UD_HIT_POINTS.0] = 61;
        assert!(UnitData(&mut bytes).check_stock().is_err());
        assert!(UnitData(&mut [0u8; 100]).check_stock().is_err());
    }

    #[test]
    fn warcraft_1_numbers_go_in_and_the_section_is_marked_use_these() {
        let mut bytes = section();
        let mut data = UnitData(&mut bytes);
        let before = data.set_from_w1(W2_BALLISTA, W1_HUMAN_CATAPULT, &CATAPULT);
        assert_eq!(before, (0, 0, 0, 0, 0));
        assert_eq!((data.get(UD_HIT_POINTS, 4), data.get(UD_BASIC, 4), data.get(UD_RANGE, 4)), (120, 255, 8));
        assert_eq!((data.get(UD_GOLD, 4), data.get(UD_LUMBER, 4), data.get(UD_TIME, 4)), (90, 20, 100));
        // sight and the two reaction ranges are raised to the range where they were shorter
        assert_eq!((data.get(UD_SIGHT, 4), data.get(UD_REACT_COMPUTER, 4), data.get(UD_REACT_PLAYER, 4)), (8, 8, 8));
        assert_eq!(&bytes[..2], &[0, 0]);
    }

    #[test]
    fn the_human_catapult_throws_the_catapults_stone() {
        let mut bytes = section();
        let mut data = UnitData(&mut bytes);
        data.set_from_w1(W2_BALLISTA, W1_HUMAN_CATAPULT, &CATAPULT);
        assert_eq!(data.get(UD_MISSILE, W2_BALLISTA), 13);
        // nothing else changes what it shoots
        data.put(UD_MISSILE, 8, 15);
        data.set_from_w1(8, 8, &CATAPULT);
        assert_eq!(data.get(UD_MISSILE, 8), 15);
        assert_eq!(stock_catapult_shot(&section()[2..]), Some(13));
        assert_eq!(stock_catapult_shot(&[0u8; 10]), None);
    }

    #[test]
    fn a_critter_gets_what_a_fighter_has_and_keeps_its_own_numbers() {
        let mut bytes = section();
        let mut data = UnitData(&mut bytes);
        // the stock Grunt and Critter, as read from a converted map
        for (field, grunt, critter) in [
            (UD_CAN_TARGET, 1, 0),
            (UD_RIGHT_CLICK, 1, 2),
            (UD_REACT_COMPUTER, 6, 20),
            (UD_REACT_PLAYER, 4, 10),
            (UD_SIGHT, 4, 2),
            (UD_FLAGS, 0x0808_0001, 0x0800_0011),
            (UD_HIT_POINTS, 60, 150),
        ] {
            data.put(field, W2_GRUNT, grunt);
            data.put(field, W2_CRITTER, critter);
        }
        data.0[0] = 1;
        assert_eq!(data.fighting(W2_CRITTER), (0, 2, 20, 10, false));
        assert_eq!(data.make_fighter(W2_CRITTER, W2_GRUNT), Some((0, 2, 0x0800_0011)));
        assert_eq!(data.fighting(W2_CRITTER), (1, 1, 6, 4, true));
        // its other flags stay, and so do its hit points; sight is raised
        assert_eq!(data.get(UD_FLAGS, W2_CRITTER), 0x0808_0011);
        assert_eq!((data.get(UD_HIT_POINTS, W2_CRITTER), data.get(UD_SIGHT, W2_CRITTER)), (150, 4));
        // the Grunt is as it was, and the section says "use these"
        assert_eq!(data.fighting(W2_GRUNT), (1, 1, 6, 4, true));
        assert_eq!(&bytes[..2], &[0, 0]);
        // a unit past the right-click list is refused and left alone
        let mut data = UnitData(&mut bytes);
        assert_eq!(data.make_fighter(74, W2_GRUNT), None);
        assert_eq!(data.fighting(74), (0, 0, 0, 0, false));
    }

    #[test]
    fn a_building_gets_hit_points_and_price_only() {
        let mut bytes = section();
        let mut data = UnitData(&mut bytes);
        let hall = Stats { hit_points: 2500, armor: 9, basic_damage: 9, piercing_damage: 9, range: 9, gold: 40, lumber: 40, time: 100 };
        data.set_from_w1(74, 40, &hall);
        assert_eq!((data.get(UD_HIT_POINTS, 74), data.get(UD_ARMOR, 74), data.get(UD_RANGE, 74)), (2500, 0, 0));
        assert_eq!(data.get(UD_GOLD, 74), 40);
    }

    #[test]
    fn every_stand_in_is_a_warcraft_2_unit_number() {
        for kind in 0..52u8 {
            if let Some((unit, name, _)) = stand_in(kind) {
                assert!(unit < 110 && !name.is_empty(), "type {kind}");
            }
        }
        // the port's nine built units are true counterparts
        for kind in [0u8, 1, 2, 3, 4, 5, 6, 8, 15] {
            assert!(stand_in(kind).unwrap().2, "type {kind}");
        }
    }
}
