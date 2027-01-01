//! The map data file (`W1 <level>.w1r`): what a Warcraft I level says and a Warcraft II map has no
//! place for. The converter writes it beside each map and the port's plugin reads it. The form and
//! what each record means are in `docs/w1r-port-map-data-format.md`.
//!
//! It holds facts, not behaviour, and nothing in here reads a file: text goes in and out.

use crate::level::{AttackSize, Plan, Route, RoutePoint};
use crate::pud::{self, Pud};
use crate::{Error, Result};
use std::fmt::Write;
use std::str::FromStr;

/// The version this code writes, and the only one it reads.
pub const VERSION: u32 = 1;
/// The file's ending: `W1 human04.pud` has `W1 human04.w1r` beside it.
pub const EXTENSION: &str = "w1r";

const MAP_SIZE: u8 = crate::terrain::MAP_SIZE as u8;

/// A map cell, counted from the top left.
pub type Cell = (u8, u8);

/// Tells a map file from every other: its length and a checksum (FNV-1a, 64 bits) of its bytes.
/// Good for noticing a stale file, not for guarding against tampering.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Fingerprint {
    pub length: u64,
    pub checksum: u64,
}

impl Fingerprint {
    pub fn of(bytes: &[u8]) -> Fingerprint {
        Fingerprint { length: bytes.len() as u64, checksum: checksum(bytes.iter().copied()) }
    }
}

fn checksum(bytes: impl Iterator<Item = u8>) -> u64 {
    bytes.fold(0xCBF2_9CE4_8422_2325, |h, b| (h ^ b as u64).wrapping_mul(0x0000_0100_0000_01B3))
}

/// The checksum of a file's first `lines` lines, each taken as ending in a line feed alone.
fn seal(text: &str, lines: usize) -> u64 {
    checksum(text.lines().take(lines).flat_map(|l| l.bytes().chain(*b"\n")))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Control {
    Person,
    Computer,
    Rescue,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Race {
    Human,
    Orc,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Side {
    /// The player's number in the Warcraft II map.
    pub slot: u8,
    pub control: Control,
    pub race: Race,
    pub gold: u32,
    pub lumber: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Goal {
    /// One bit for each kind of goal (`level::GOALS`).
    pub flags: u8,
    pub rescue_count: u16,
}

/// A unit or building the map holds.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Placed {
    /// Its place in the map's `UNIT` section, start locations counted.
    pub index: u16,
    pub slot: u8,
    pub w1_kind: u8,
    pub w2_kind: u8,
    /// Where the converter put it, and where Warcraft I has it.
    pub at: Cell,
    pub w1_at: Cell,
    /// Warcraft I's computer replaces this one when it is lost.
    pub keep: bool,
    /// The game may leave it out when the map loads.
    pub doubtful: bool,
}

/// A unit of the level that the map does not hold.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LeftOut {
    pub slot: u8,
    pub w1_kind: u8,
    pub at: Cell,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MapData {
    /// The map's file name without `W1 ` and the ending.
    pub level: String,
    /// The map this was made for. With any other, nothing in here may be used.
    pub pud: Fingerprint,
    pub sides: Vec<Side>,
    /// `None` means "not known" (a fan level), not "no goal".
    pub goal: Option<Goal>,
    /// Slot and group sizes, one for each computer side.
    pub attacks: Vec<(u8, AttackSize)>,
    /// The computer's table of this level. None in a file from before 2026-12-31, and where the goal is unknown.
    pub plan: Option<Plan>,
    pub routes: Vec<Route>,
    pub units: Vec<Placed>,
    pub left_out: Vec<LeftOut>,
    pub exits: Vec<Cell>,
    pub doors: Vec<Cell>,
}

/// True if Warcraft I's computer replaces a lost one of this type: everything but Peasants, Peons
/// and the two castles (`docs/formats.md`, "Reminders of the lost"), and a gold mine is nobody's.
pub fn computer_keeps(w1_kind: u8) -> bool {
    !matches!(w1_kind, 2 | 3 | 48 | 49 | crate::level::GOLD_MINE)
}

impl MapData {
    pub fn to_text(&self) -> String {
        let mut s = format!("w1r-map {VERSION}\nlevel {}\npud {} {:016x}\n", self.level, self.pud.length, self.pud.checksum);
        // writing into a String cannot fail
        macro_rules! line { ($($a:tt)*) => { writeln!(s, $($a)*).unwrap_or_default() } }
        for p in &self.sides {
            let control = match p.control {
                Control::Person => "person",
                Control::Computer => "computer",
                Control::Rescue => "rescue",
            };
            let race = match p.race {
                Race::Human => "human",
                Race::Orc => "orc",
            };
            line!("side {} {control} {race} {} {}", p.slot, p.gold, p.lumber);
        }
        match &self.goal {
            Some(g) => line!("goal {:02x} {}", g.flags, g.rescue_count),
            None => line!("goal unknown"),
        }
        for (slot, a) in &self.attacks {
            line!("attack {slot} {} {} {}", a.first, a.largest, a.growth);
        }
        if let Some(p) = &self.plan {
            let list = |numbers: &mut dyn Iterator<Item = u32>| numbers.map(|n| n.to_string()).collect::<Vec<_>>().join(" ");
            line!("plan {:x} {} {} {}", p.allowed, p.workers, list(&mut p.pauses.iter().map(|n| *n as u32)), list(&mut p.research.iter().map(|n| *n as u32)));
        }
        for r in &self.routes {
            line!("route {} {}", r.chance, r.points.len());
            for p in &r.points {
                line!("point {} {} {}", p.units, p.x, p.y);
            }
        }
        for u in &self.units {
            let marks = format!("{}{}", if u.keep { " keep" } else { "" }, if u.doubtful { " doubtful" } else { "" });
            line!("unit {} {} {} {} {} {} {} {}{marks}", u.index, u.slot, u.w1_kind, u.w2_kind, u.at.0, u.at.1, u.w1_at.0, u.w1_at.1);
        }
        for u in &self.left_out {
            line!("left-out {} {} {} {}", u.slot, u.w1_kind, u.at.0, u.at.1);
        }
        for (x, y) in &self.exits {
            line!("exit {x} {y}");
        }
        for (x, y) in &self.doors {
            line!("door {x} {y}");
        }
        let sum = checksum(s.bytes());
        line!("end {sum:016x}");
        s
    }

    /// Reads a file's text. Any fault in a record this version knows, and any line changed or lost
    /// since the file was written (the checksum on the end line), makes the whole file unusable; a
    /// record it does not know, and extra words at a line's end, are passed over.
    ///
    /// This does not look at the map. To use the data in a match, take `parse_for`.
    pub fn parse(text: &str) -> Result<MapData> {
        let text_of_file = text;
        let mut lines = text.lines().enumerate().map(|(n, l)| (n + 1, l));
        let mut words = Words::new(1, lines.next().map_or("", |l| l.1));
        if words.next_word() != Some("w1r-map") {
            return fault(1, "this is not a map data file");
        }
        let version: u32 = words.number("the version")?;
        if version != VERSION {
            return fault(1, &format!("version {version}, and this reader knows {VERSION}"));
        }

        let (mut level, mut pud, mut goal, mut ended) = (None, None, None, false);
        let mut plan = None;
        let (mut sides, mut attacks, mut routes) = (Vec::<Side>::new(), Vec::<(u8, AttackSize)>::new(), Vec::new());
        let (mut units, mut left_out, mut exits, mut doors) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
        while let Some((n, text)) = lines.next() {
            if ended {
                return fault(n, "there is more after the end line");
            }
            let mut w = Words::new(n, text);
            match w.next_word().unwrap_or("") {
                "level" => once(n, "level", &mut level, text.strip_prefix("level ").unwrap_or("").to_string())?,
                "pud" => {
                    let length = w.number("the map's length")?;
                    once(n, "pud", &mut pud, Fingerprint { length, checksum: w.checksum()? })?;
                }
                "side" => {
                    let slot = w.slot()?;
                    let control = match w.word("who plays the side")? {
                        "person" => Control::Person,
                        "computer" => Control::Computer,
                        "rescue" => Control::Rescue,
                        other => return fault(n, &format!("'{other}' is not a kind of player")),
                    };
                    let race = match w.word("the race")? {
                        "human" => Race::Human,
                        "orc" => Race::Orc,
                        other => return fault(n, &format!("'{other}' is not a race")),
                    };
                    if sides.iter().any(|s| s.slot == slot) {
                        return fault(n, &format!("slot {slot} has a side already"));
                    }
                    sides.push(Side { slot, control, race, gold: w.number("the gold")?, lumber: w.number("the lumber")? });
                }
                "goal" => {
                    let word = w.word("the goal byte")?;
                    let found = if word == "unknown" {
                        None
                    } else {
                        let flags = u8::try_from(hex(n, word)?).or_else(|_| fault(n, "the goal is more than one byte"))?;
                        Some(Goal { flags, rescue_count: w.number("the rescue count")? })
                    };
                    once(n, "goal", &mut goal, found)?;
                }
                "attack" => {
                    let slot = w.slot()?;
                    if attacks.iter().any(|a| a.0 == slot) {
                        return fault(n, &format!("slot {slot} has its group sizes already"));
                    }
                    let (first, largest, growth) = (w.number("the first group")?, w.number("the largest group")?, w.number("the growth")?);
                    attacks.push((slot, AttackSize { first, largest, growth }));
                }
                "plan" => {
                    let allowed = hex(n, w.word("what may be trained")?)?;
                    let allowed = u32::try_from(allowed).or_else(|_| fault(n, "what may be trained is more than four bytes"))?;
                    let workers = w.number("the workers wanted")?;
                    let (mut pauses, mut research) = ([0; 16], [0; 10]);
                    for pause in &mut pauses {
                        *pause = w.number("a pause")?;
                    }
                    for had in &mut research {
                        *had = w.number("a research")?;
                    }
                    once(n, "plan", &mut plan, Plan { allowed, workers, pauses, research })?;
                }
                "route" => {
                    let chance = w.number("the chance")?;
                    if chance > 100 {
                        return fault(n, &format!("a chance of {chance} percent"));
                    }
                    let count: usize = w.number("the number of points")?;
                    let mut points = Vec::new();
                    for _ in 0..count {
                        let Some((n, text)) = lines.next() else { return fault(n, "the route's points are missing") };
                        let mut w = Words::new(n, text);
                        if w.next_word() != Some("point") {
                            return fault(n, "a point of the route above should be here");
                        }
                        let units = w.number("the units")?;
                        let (x, y) = w.cell()?;
                        points.push(RoutePoint { units, x, y });
                    }
                    routes.push(Route { chance, points });
                }
                "point" => return fault(n, "a point that belongs to no route"),
                "unit" => {
                    let index = w.number("the index")?;
                    let slot = w.slot()?;
                    let (w1_kind, w2_kind) = (w.number("the Warcraft I type")?, w.number("the Warcraft II type")?);
                    let (at, w1_at) = (w.cell()?, w.cell()?);
                    let (mut keep, mut doubtful) = (false, false);
                    while let Some(mark) = w.next_word() {
                        keep |= mark == "keep";
                        doubtful |= mark == "doubtful";
                    }
                    units.push(Placed { index, slot, w1_kind, w2_kind, at, w1_at, keep, doubtful });
                }
                "left-out" => left_out.push(LeftOut { slot: w.slot()?, w1_kind: w.number("the Warcraft I type")?, at: w.cell()? }),
                "exit" => exits.push(w.cell()?),
                "door" => doors.push(w.cell()?),
                "end" => {
                    let (said, found) = (w.checksum()?, seal(text_of_file, n - 1));
                    if said != found {
                        return fault(n, &format!("the lines above have checksum {found:016x} and not {said:016x}: the file was changed or lost a line"));
                    }
                    ended = true;
                }
                _ => {}
            }
        }
        if !ended {
            return fault(text.lines().count(), "the end line is missing: the file was cut short");
        }
        let missing = |name: &str| Error::Layout(format!("map data: no {name} line"));
        let (level, pud, goal) = (level.ok_or(missing("level"))?, pud.ok_or(missing("pud"))?, goal.ok_or(missing("goal"))?);
        // a level file gives the goal, the routes and every computer side's group sizes; a saved
        // game gives none of them
        let computers: Vec<u8> = sides.iter().filter(|s| s.control == Control::Computer && goal.is_some()).map(|s| s.slot).collect();
        if attacks.iter().map(|a| a.0).ne(computers) {
            return wrong("the attack lines are not one for each computer side");
        }
        if !routes.is_empty() && (goal.is_none() || routes.iter().map(|r: &Route| r.chance as u32).sum::<u32>() != 100) {
            return wrong("the routes' chances do not add up to 100, or the goal is unknown and there are routes");
        }
        Ok(MapData { level, pud, sides, goal, attacks, plan, routes, units, left_out, exits, doors })
    }

    /// Reads a file's text for the map with these bytes. It refuses one made for another map, and
    /// one whose sides and units are not exactly the map's: none missing, none twice, none that
    /// the map does not have.
    pub fn parse_for(text: &str, pud: &[u8]) -> Result<MapData> {
        let data = MapData::parse(text)?;
        let found = Fingerprint::of(pud);
        if data.pud != found {
            return Err(Error::Layout(format!(
                "map data: made for a map of {} bytes with checksum {:016x}, and this one has {} and {:016x}",
                data.pud.length, data.pud.checksum, found.length, found.checksum
            )));
        }
        data.check_against(&Pud::parse(pud)?)?;
        Ok(data)
    }

    /// The sides and units as the map itself has them, line by line against this file's.
    fn check_against(&self, map: &Pud) -> Result<()> {
        let section = |name: &[u8; 4], least: usize| match map.get(name) {
            Some(b) if b.len() >= least => Ok(b),
            _ => wrong(&format!("the map has no whole {} section", String::from_utf8_lossy(name))),
        };
        let (owners, races, gold, lumber) = (section(b"OWNR", 16)?, section(b"SIDE", 16)?, section(b"SGLD", 32)?, section(b"SLBR", 32)?);
        let mut sides = Vec::new();
        for slot in 0..16 {
            let control = match owners[slot] {
                pud::OWNER_PERSON => Control::Person,
                pud::OWNER_COMPUTER => Control::Computer,
                pud::OWNER_RESCUE => Control::Rescue,
                _ => continue,
            };
            let race = if races[slot] == 1 { Race::Orc } else { Race::Human };
            let word = |b: &[u8]| crate::u16le(b, slot * 2) as u32;
            sides.push(Side { slot: slot as u8, control, race, gold: word(gold), lumber: word(lumber) });
        }
        if self.sides != sides {
            return wrong(&format!("the sides are {:?} and the map's are {sides:?}", self.sides));
        }

        let units = section(b"UNIT", 0)?;
        if units.len() % 8 != 0 {
            return wrong("the map's UNIT section ends inside a unit");
        }
        // what the map has at each place in its list, the start locations left out
        let in_map = units.as_chunks::<8>().0.iter().enumerate().filter(|(_, u)| !matches!(u[4], pud::UNIT_START_HUMAN | pud::UNIT_START_ORC));
        let mut listed = self.units.iter();
        for (index, u) in in_map {
            let (x, y, kind, slot) = (crate::u16le(u, 0), crate::u16le(u, 2), u[4], u[5]);
            let Some(p) = listed.next() else { return wrong(&format!("the map's unit {index} is missing, and every one after it")) };
            if (p.index as usize, p.at.0 as u16, p.at.1 as u16, p.w2_kind, p.slot) != (index, x, y, kind, slot) {
                return wrong(&format!(
                    "the map's unit {index} is type {kind} of slot {slot} at {x},{y}, and the file has unit {} there, type {} of slot {} at {},{}",
                    p.index, p.w2_kind, p.slot, p.at.0, p.at.1
                ));
            }
        }
        match listed.next() {
            Some(p) => wrong(&format!("unit {} is not in the map", p.index)),
            None => Ok(()),
        }
    }
}

/// A fault that belongs to the file as a whole and not to one line.
fn wrong<T>(what: &str) -> Result<T> {
    Err(Error::Layout(format!("map data: {what}")))
}

fn fault<T>(line: usize, what: &str) -> Result<T> {
    Err(Error::Layout(format!("map data, line {line}: {what}")))
}

fn once<T>(line: usize, name: &str, place: &mut Option<T>, value: T) -> Result<()> {
    if place.replace(value).is_some() {
        return fault(line, &format!("a second {name} line"));
    }
    Ok(())
}

fn hex(line: usize, word: &str) -> Result<u64> {
    // from_str_radix alone would also take a sign
    if !word.bytes().all(|b| b.is_ascii_hexdigit()) {
        return fault(line, &format!("'{word}' is not a hex number"));
    }
    u64::from_str_radix(word, 16).or_else(|_| fault(line, &format!("'{word}' is not a hex number")))
}

/// The words of one line, taken one after the other.
struct Words<'a> {
    line: usize,
    words: std::str::SplitAsciiWhitespace<'a>,
}

impl<'a> Words<'a> {
    fn new(line: usize, text: &'a str) -> Words<'a> {
        Words { line, words: text.split_ascii_whitespace() }
    }

    fn next_word(&mut self) -> Option<&'a str> {
        self.words.next()
    }

    fn word(&mut self, what: &str) -> Result<&'a str> {
        self.next_word().map_or_else(|| fault(self.line, &format!("{what} is missing")), Ok)
    }

    fn number<T: FromStr>(&mut self, what: &str) -> Result<T> {
        let word = self.word(what)?;
        word.parse().or_else(|_| fault(self.line, &format!("{what}: '{word}' is not a number that fits")))
    }

    fn checksum(&mut self) -> Result<u64> {
        let sum = self.word("the checksum")?;
        if sum.len() != 16 {
            return fault(self.line, "the checksum is not 16 digits");
        }
        hex(self.line, sum)
    }

    fn slot(&mut self) -> Result<u8> {
        let slot = self.number("the slot")?;
        if slot > 15 {
            return fault(self.line, &format!("slot {slot} is outside 0..16"));
        }
        Ok(slot)
    }

    fn cell(&mut self) -> Result<Cell> {
        let cell = (self.number("x")?, self.number("y")?);
        if cell.0 >= MAP_SIZE || cell.1 >= MAP_SIZE {
            return fault(self.line, &format!("cell {},{} is off the map", cell.0, cell.1));
        }
        Ok(cell)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The example of `docs/w1r-port-map-data-format.md`.
    const EXAMPLE: &str = "w1r-map 1
level example
pud 34567 0123456789abcdef
side 0 person human 1000 400
side 1 computer orc 1000 1000
side 2 rescue human 0 0
goal 06 1
attack 1 1 6 3
route 70 2
point 0 51 9
point 0 29 7
route 30 1
point 0 12 40
unit 3 0 0 0 10 12 10 12
unit 4 1 1 1 50 8 50 8 keep
unit 5 1 41 75 44 5 44 5 keep
unit 6 1 3 3 46 9 45 9
unit 7 2 15 50 30 31 30 31
unit 8 15 50 92 20 20 20 20
exit 54 2
exit 55 2
end 8cba270e91a86ab1
";

    /// The text with a right checksum on its end line, so that a test meets the check it is for
    /// and not the checksum.
    fn resealed(text: &str) -> String {
        let body = &text[..text.rfind("end ").expect("an end line")];
        format!("{body}end {:016x}\n", checksum(body.bytes()))
    }

    /// The example with one thing changed, sealed again.
    fn changed(from: &str, to: &str) -> String {
        assert!(EXAMPLE.contains(from), "{from}");
        resealed(&EXAMPLE.replacen(from, to, 1))
    }

    #[test]
    fn the_documents_example_reads_and_is_written_the_same() {
        let data = MapData::parse(EXAMPLE).expect("the example reads");
        assert_eq!(data.goal, Some(Goal { flags: 6, rescue_count: 1 }));
        assert_eq!(data.attacks, vec![(1, AttackSize { first: 1, largest: 6, growth: 3 })]);
        assert_eq!(data.routes.iter().map(|r| (r.chance, r.points.len())).collect::<Vec<_>>(), [(70, 2), (30, 1)]);
        assert!(data.units[1].keep && !data.units[3].keep);
        assert_eq!((data.units[3].at, data.units[3].w1_at), ((46, 9), (45, 9)));
        assert_eq!(data.to_text(), EXAMPLE);
        let document = include_str!("../../../docs/w1r-port-map-data-format.md").replace("\r\n", "\n");
        assert!(document.contains(EXAMPLE), "the document's example and this one differ");
    }

    #[test]
    fn every_record_comes_back_as_it_was() {
        let mut data = MapData::parse(EXAMPLE).unwrap();
        data.level = "fan Lands End 3f2a".into();
        data.units[0].doubtful = true;
        data.units[1].doubtful = true;
        data.left_out.push(LeftOut { slot: 1, w1_kind: 20, at: (63, 0) });
        data.doors.push((0, 63));
        data.routes[0].points[0].units = -1;
        data.plan = Some(Plan { allowed: 0x21_FBDB, workers: 4, pauses: std::array::from_fn(|i| i as u16 * 500), research: [0, 1, 2, 255, 0, 0, 0, 0, 0, 1] });
        assert_eq!(MapData::parse(&data.to_text()).unwrap(), data);
        // a fan level: nothing known of its goal or its attacks
        (data.goal, data.attacks, data.routes) = (None, Vec::new(), Vec::new());
        assert!(data.to_text().contains("\ngoal unknown\n"));
        assert_eq!(MapData::parse(&data.to_text()).unwrap(), data);
    }

    #[test]
    fn what_a_later_converter_adds_is_passed_over() {
        let data = MapData::parse(EXAMPLE).unwrap();
        let later = resealed(&EXAMPLE.replace("goal 06 1\n", "goal 06 1 more words\nweather rain 7\n\n").replace("50 8 keep\n", "50 8 keep shiny\n"));
        assert_eq!(MapData::parse(&later).unwrap(), data);
        assert_eq!(MapData::parse(&later.replace('\n', "\r\n")).unwrap(), data);
    }

    #[test]
    fn a_damaged_file_is_refused_whole() {
        let bad = [
            ("w1r-map 1", "w1r-map 2"),
            ("w1r-map 1", "something else"),
            ("level example\n", ""),
            ("pud 34567 0123456789abcdef\n", ""),
            ("0123456789abcdef", "0123456789abcde"),
            ("0123456789abcdef", "+123456789abcdef"),
            ("side 1 computer", "side 0 computer"),
            ("side 1 computer", "side 16 computer"),
            ("computer orc", "computer elf"),
            ("goal 06 1", "goal 06"),
            ("goal 06 1", "goal 106 1"),
            ("goal 06 1\n", "goal 06 1\ngoal 06 1\n"),
            ("route 70 2", "route 70 3"),
            ("route 70 2", "route 70 1"),
            ("route 70 2", "route 101 2"),
            ("point 0 51 9", "point 0 64 9"),
            ("unit 3 0 0 0 10 12 10 12", "unit 3 0 0 0 10 12 10"),
            ("unit 3 0 0 0 10 12", "unit 3 0 0 0 -1 12"),
            ("exit 54 2", "exit 54"),
            // records that have to be there, and to fit each other
            ("goal 06 1\n", ""),
            ("goal 06 1", "goal unknown"),
            ("attack 1 1 6 3\n", ""),
            ("attack 1 1 6 3", "attack 2 1 6 3"),
            ("route 30 1\npoint 0 12 40\n", ""),
        ];
        assert_eq!(resealed(EXAMPLE), EXAMPLE);
        for (from, to) in bad {
            assert!(MapData::parse(&changed(from, to)).is_err(), "{from:?} -> {to:?} was taken");
        }
        assert!(MapData::parse("").is_err());
        assert!(MapData::parse(&format!("{EXAMPLE}exit 1 1\n")).is_err());
        assert!(MapData::parse(&resealed(EXAMPLE).replace("end ", "end")).is_err());
        // cut off anywhere before its last line's end, it is never taken
        for cut in 0..EXAMPLE.len() - 1 {
            assert!(MapData::parse(&EXAMPLE[..cut]).is_err(), "cut at {cut}");
        }
    }

    #[test]
    fn a_file_that_lost_or_changed_any_line_is_refused() {
        let lines: Vec<&str> = EXAMPLE.split_inclusive('\n').collect();
        for n in 0..lines.len() {
            let without: String = lines.iter().enumerate().filter(|(i, _)| *i != n).map(|(_, l)| *l).collect();
            assert!(MapData::parse(&without).is_err(), "without {:?}", lines[n]);
            let twice: String = lines.iter().enumerate().flat_map(|(i, l)| std::iter::repeat_n(*l, 1 + (i == n) as usize)).collect();
            assert!(MapData::parse(&twice).is_err(), "twice {:?}", lines[n]);
        }
        assert!(MapData::parse(&EXAMPLE.replace("exit 55 2", "exit 56 2")).is_err());
    }

    /// A map that fits the example: its sides and its list of units, three start locations first.
    fn map_of(data: &MapData) -> Vec<u8> {
        let mut owners = [pud::OWNER_NOBODY; 16];
        (owners[0], owners[1], owners[2], owners[15]) = (pud::OWNER_PERSON, pud::OWNER_COMPUTER, pud::OWNER_RESCUE, pud::OWNER_NEUTRAL);
        let (mut races, mut gold, mut lumber) = ([0u8; 16], [0u16; 16], [0u16; 16]);
        for s in &data.sides {
            let p = s.slot as usize;
            (races[p], gold[p], lumber[p]) = ((s.race == Race::Orc) as u8, s.gold as u16, s.lumber as u16);
        }
        let start = |owner: u8, kind: u8| pud::PudUnit { x: 1, y: 1, kind, owner, value: 0 };
        let mut units = vec![start(0, pud::UNIT_START_HUMAN), start(1, pud::UNIT_START_ORC), start(2, pud::UNIT_START_HUMAN)];
        units.extend(data.units.iter().map(|u| pud::PudUnit { x: u.at.0 as u16, y: u.at.1 as u16, kind: u.w2_kind, owner: u.slot, value: 1 }));
        let mut map = Pud { sections: vec![(*b"TYPE", vec![0; 16])] };
        map.set(b"OWNR", owners.to_vec());
        map.set(b"SIDE", races.to_vec());
        map.set(b"SGLD", pud::words(&gold));
        map.set(b"SLBR", pud::words(&lumber));
        map.set(b"UNIT", pud::units_section(&units));
        map.to_bytes()
    }

    /// Every file here has a right checksum and names the right map. Only the comparison with
    /// the map's own contents can tell.
    #[test]
    fn a_file_that_does_not_hold_all_of_its_map_is_refused() {
        let mut whole = MapData::parse(EXAMPLE).unwrap();
        let map = map_of(&whole);
        whole.pud = Fingerprint::of(&map);
        assert_eq!(MapData::parse_for(&whole.to_text(), &map).unwrap(), whole);
        let refused = |what: &str, change: &dyn Fn(&mut MapData)| {
            let mut data = whole.clone();
            change(&mut data);
            let text = data.to_text();
            assert!(MapData::parse(&text).is_ok(), "{what}: this is for the map to tell");
            assert!(MapData::parse_for(&text, &map).is_err(), "{what} was taken");
        };
        for n in 0..whole.units.len() {
            refused("a unit missing", &|d| _ = d.units.remove(n));
            refused("a unit twice", &|d| d.units.insert(n, d.units[n].clone()));
            refused("a unit elsewhere", &|d| d.units[n].at.0 += 1);
            refused("a unit of another type", &|d| d.units[n].w2_kind += 1);
            refused("a unit of another slot", &|d| d.units[n].slot ^= 1);
            refused("a unit with another index", &|d| d.units[n].index += 1);
        }
        refused("a start location as a unit", &|d| d.units.insert(0, Placed { index: 0, slot: 0, w1_kind: 0, w2_kind: 94, at: (1, 1), w1_at: (1, 1), keep: false, doubtful: false }));
        refused("no units at all", &|d| d.units.clear());
        refused("a side missing", &|d| _ = d.sides.remove(2));
        refused("a side too many", &|d| d.sides.push(Side { slot: 5, ..d.sides[0].clone() }));
        refused("a side of another race", &|d| d.sides[1].race = Race::Human);
        refused("a side with other gold", &|d| d.sides[0].gold += 1);
        refused("a side played by another", &|d| d.sides[2].control = Control::Person);
    }

    #[test]
    fn a_file_for_another_map_is_refused() {
        // the published test values of the checksum
        assert_eq!(Fingerprint::of(b"").checksum, 0xCBF2_9CE4_8422_2325);
        assert_eq!(Fingerprint::of(b"a").checksum, 0xAF63_DC4C_8601_EC8C);
        assert_eq!(Fingerprint::of(b"foobar").checksum, 0x8594_4171_F739_67E8);
        let mut data = MapData::parse(EXAMPLE).unwrap();
        let map = map_of(&data);
        data.pud = Fingerprint::of(&map);
        assert_eq!(MapData::parse_for(&data.to_text(), &map).unwrap(), data);
        let mut other = map.clone();
        other[8] ^= 1;
        assert!(MapData::parse_for(&data.to_text(), &other).is_err());
        assert!(MapData::parse_for(&data.to_text(), &map[..map.len() - 1]).is_err());
        // something that is no map at all, with its own right fingerprint
        data.pud = Fingerprint::of(b"a map");
        assert!(MapData::parse_for(&data.to_text(), b"a map").is_err());
    }

    #[test]
    fn workers_castles_and_mines_are_not_kept() {
        let not_kept: Vec<u8> = (0..52).filter(|k| !computer_keeps(*k)).collect();
        assert_eq!(not_kept, [2, 3, 48, 49, 50]);
    }
}
