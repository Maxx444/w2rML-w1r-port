//! A level file (`data/maps/*.bin`): starting resources, which terrain and tileset to use, the
//! units and buildings on the map, roads, walls and the objective text. It holds no terrain.
//!
//! The layout follows what the game's own loader does (Warcraft I Remastered `Warcraft.exe`,
//! routines at 004EB5A0 and 004EB6B0; see `docs/formats.md` for the evidence). Fields the reader
//! does not understand are kept as raw numbers rather than guessed.

use crate::{u16le, u32le, Error, Result};

/// Unit type number of a gold mine.
pub const GOLD_MINE: u8 = 50;

/// A gold mine with no amount of its own gets a random one in this range (single player)...
pub const MINE_GOLD_DEFAULT: std::ops::RangeInclusive<u32> = 26_000..=34_100;
/// ...or this fixed amount when two people play each other.
pub const MINE_GOLD_DEFAULT_TWO_PLAYER: u32 = 40_000;

/// How the game reads a level's placement entries. The file does not say which; the game decides
/// from the menu the level was started from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LevelKind {
    /// Campaign and demo levels: each entry is one block of units, roads and walls.
    Campaign,
    /// Custom-game maps (`one_*`, `two_*`): each entry names one or two blocks, the first for
    /// one side and the second for the other.
    Custom,
}

impl LevelKind {
    pub fn from_name(name: &str) -> LevelKind {
        let n = name.to_ascii_lowercase();
        if n.starts_with("one_") || n.starts_with("two_") {
            LevelKind::Custom
        } else {
            LevelKind::Campaign
        }
    }
}

#[derive(Clone, Debug)]
pub struct Unit {
    /// Position in half tiles (0..128): the tile is `x / 2`, `y / 2`.
    pub x: u8,
    pub y: u8,
    pub kind: u8,
    /// 0 and 1 are the two sides, 4 is neutral (gold mines, people to rescue).
    pub player: u8,
    /// The byte of an optional `FE nn` suffix. The game stores `nn * 256` in the unit.
    pub value: Option<u8>,
    /// Gold in a mine read from a saved game, where the amount is stored outright.
    pub exact_gold: Option<u32>,
}

impl Unit {
    /// Gold in a mine that states its amount: `nn * 256`, rounded down to a whole hundred (what
    /// the game's loader does). `None` for a mine without the suffix: see `MINE_GOLD_DEFAULT`.
    pub fn gold(&self) -> Option<u32> {
        match (self.kind, self.exact_gold, self.value) {
            (GOLD_MINE, Some(gold), _) => Some(gold),
            (GOLD_MINE, None, Some(v)) => Some(v as u32 * 256 / 100 * 100),
            _ => None,
        }
    }
}

/// A straight run of road or wall between two points, in half tiles.
#[derive(Clone, Debug)]
pub struct Segment {
    pub x1: u8,
    pub y1: u8,
    pub x2: u8,
    pub y2: u8,
    pub player: u8,
}

impl Segment {
    /// The map cells of the run, in the order the game lays them (routine 00507E80): the ends
    /// are halved to whole tiles; if the first end is above the second the run goes down, in all
    /// other cases right; and it stops once it is past the second end either way. So a run only
    /// ever goes right or down.
    pub fn cells(&self) -> Vec<(usize, usize)> {
        let (mut x, mut y) = (self.x1 as usize / 2, self.y1 as usize / 2);
        let (x2, y2) = (self.x2 as usize / 2, self.y2 as usize / 2);
        let (dx, dy) = if y < y2 { (0, 1) } else { (1, 0) };
        let mut out = Vec::new();
        loop {
            out.push((x, y));
            x += dx;
            y += dy;
            if x > x2 || y > y2 {
                return out;
            }
        }
    }
}

/// One block: units, then roads, then walls, each list ended by `FF FF`.
#[derive(Clone, Debug)]
pub struct Block {
    pub offset: usize,
    pub end: usize,
    pub units: Vec<Unit>,
    pub roads: Vec<Segment>,
    pub walls: Vec<Segment>,
}

/// One entry of a choice list: what gets placed if the game picks this entry.
#[derive(Clone, Debug)]
pub struct Entry {
    pub offset: usize,
    /// Campaign: one block. Custom: one or two; the second belongs to the other side.
    pub blocks: Vec<Block>,
}

/// A range of palette colours the game rotates (water, lava). The first byte is 10 in every
/// level; it is passed along with the range and is probably the speed.
#[derive(Clone, Copy, Debug)]
pub struct ColourCycle {
    pub rate: u8,
    pub first: u8,
    pub last: u8,
}

/// One of the computer's attack routes. They belong to the map, not to a side.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Route {
    /// In percent; a level's chances add up to 100.
    pub chance: u8,
    pub points: Vec<RoutePoint>,
}

/// A point of a route, in whole tiles.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RoutePoint {
    /// As the file has it; what it is used for is not known.
    pub units: i16,
    pub x: u8,
    pub y: u8,
}

/// The sizes of a computer side's attack groups, as the level header has them. What the game
/// does with them is a lead and has not been read in the program.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AttackSize {
    pub first: u16,
    pub largest: u16,
    /// Every how many attacks the group grows.
    pub growth: u16,
}

/// What a level tells its computer sides to do: its own table for each mission. What the game does
/// with each number was read in the program (`docs/w1r-port-computer-player.md`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Plan {
    /// What may be trained, one bit each: 0 Footman and Grunt, 2 catapults, 3 Knight and Raider, 4 Archer
    /// and Spearman (header 0x00).
    pub allowed: u32,
    /// How many workers a side wants (header 0x98, player 1).
    pub workers: u16,
    /// The pause between two trainings of a building, for types 34 to 49, in "thinks" of nine ticks
    /// (header 0x3A).
    pub pauses: [u16; 16],
    /// The ten things to research, and whether a side has each: 255 never, 0 not yet (header 0x04,
    /// player 1).
    pub research: [u8; 10],
}

/// Everything one start of the level puts on the map.
#[derive(Clone, Debug, Default)]
pub struct Placement {
    pub units: Vec<Unit>,
    pub roads: Vec<Segment>,
    pub walls: Vec<Segment>,
}

#[derive(Clone, Debug)]
pub struct Level {
    pub kind: LevelKind,
    /// Starting lumber and gold for players 0..5.
    pub lumber: [u32; 5],
    pub gold: [u32; 5],
    /// Race of players 0 and 1 (0 = Human, 1 = Orc). Custom maps store 0, 0: the game fills in
    /// what was picked in the menu.
    pub race: [u16; 2],
    /// Resource numbers (see `resources`).
    pub next_level: u16,
    pub terrain_vmp: u16,
    pub terrain_vcm: u16,
    pub tileset_vmx: u16,
    pub tileset_vra: u16,
    pub tileset_ppl: u16,
    /// Which colour cycles are switched on (one bit each), and the cycles.
    pub cycle_mask: u16,
    pub colour_cycles: Vec<ColourCycle>,
    /// The computer's attack routes. Empty in most levels.
    pub routes: Vec<Route>,
    /// Attack group sizes of players 1, 2 and 3 (header words from 0xA2, 0xC0 and 0xAC). That the
    /// three places are those players is a reading, not proven: in every level they are equal.
    pub attack_sizes: [AttackSize; 3],
    /// The computer's table. None in the older layout, which has it elsewhere.
    pub plan: Option<Plan>,
    /// The game walks these lists in order and places ONE entry of each, picked at random.
    pub choices: Vec<Vec<Entry>>,
    /// The mission objective, as stored (lines separated by a line feed).
    pub objective: String,
    /// What kind of goal the level has, one bit for each kind (header byte 0x8E). See `GOALS`.
    pub goal_flags: u8,
    /// How many heroes must be rescued (header word 0x92); 0 where the goal is not a rescue.
    pub rescue_count: u16,
    /// True for the older layout (only `test.bin`): the header is 20 bytes shorter and there are
    /// no number lists. Everything else is the same.
    pub old_layout: bool,
    /// Set when some bytes of the file are not accounted for.
    pub layout_warning: Option<String>,
}

/// The bits of a level's goal byte. Which levels carry which bit is read from the game's own
/// files, and fits the missions (the two tutorials, the two rescues, the dungeons). What the
/// game does for each bit is the War1Edit editor's description and has not been read in the
/// program by us; see `docs/references/war1edit-war1load-reference-2026-11-29.md`.
pub const GOALS: &[(u8, &str)] = &[
    (0x01, "tutorial (its own build goal)"),
    (0x02, "destroy the enemy"),
    (0x04, "rescue"),
    (0x10, "leave one enemy building"),
    (0x20, "two players"),
    (0x40, "the computer also sends single units"),
    (0x80, "reach the exit"),
];

impl Level {
    /// The level's goal kinds in words, in bit order; a bit nobody has named is given as a number.
    pub fn goal_names(&self) -> Vec<String> {
        (0..8)
            .map(|bit| 1u8 << bit)
            .filter(|bit| self.goal_flags & bit != 0)
            .map(|bit| GOALS.iter().find(|g| g.0 == bit).map_or(format!("unnamed bit {bit:02X}"), |g| g.1.to_string()))
            .collect()
    }
}

/// The older layout's header lacks 20 bytes near the start (four of the ten 5-byte per-player
/// fields at 0x04), so every later header field sits 20 bytes earlier.
const OLD_LAYOUT_SHIFT: usize = 0x14;

fn layout<T>(msg: String) -> Result<T> {
    Err(Error::Layout(msg))
}

fn need(b: &[u8], o: usize, n: usize, what: &str) -> Result<()> {
    if o + n > b.len() {
        layout(format!("{what} runs past the end of the file at offset {o}"))
    } else {
        Ok(())
    }
}

/// An offset stored in the file must point past the fixed header and inside the file.
fn pointer(b: &[u8], v: u16, what: &str) -> Result<usize> {
    let p = v as usize;
    if p < 0xDC - OLD_LAYOUT_SHIFT || p >= b.len() {
        return layout(format!("{what}: offset {p} is outside the file's data (200..{})", b.len()));
    }
    Ok(p)
}

fn segments(b: &[u8], o: &mut usize, what: &str) -> Result<Vec<Segment>> {
    let mut out = Vec::new();
    loop {
        need(b, *o, 2, what)?;
        if b[*o] == 0xFF {
            if b[*o + 1] != 0xFF {
                return layout(format!("the {what} list at offset {} ends with FF {:02X}, not FF FF", *o, b[*o + 1]));
            }
            *o += 2;
            return Ok(out);
        }
        need(b, *o, 5, what)?;
        let s = Segment { x1: b[*o], y1: b[*o + 1], x2: b[*o + 2], y2: b[*o + 3], player: b[*o + 4] };
        if s.x1 > 127 || s.y1 > 127 || s.x2 > 127 || s.y2 > 127 || s.player > 4 {
            return layout(format!("offset {} does not hold a {what} run", *o));
        }
        out.push(s);
        *o += 5;
    }
}

fn block(b: &[u8], offset: usize) -> Result<Block> {
    let mut o = offset;
    let mut units = Vec::new();
    loop {
        need(b, o, 2, "a unit list")?;
        if b[o] == 0xFF {
            if b[o + 1] != 0xFF {
                return layout(format!("the unit list at offset {o} ends with FF {:02X}, not FF FF", b[o + 1]));
            }
            o += 2;
            break;
        }
        need(b, o, 4, "a unit list")?;
        let mut u = Unit { x: b[o], y: b[o + 1], kind: b[o + 2], player: b[o + 3], value: None, exact_gold: None };
        if u.x > 127 || u.y > 127 || u.kind > 51 || u.player > 4 {
            return layout(format!(
                "offset {o} does not hold a unit (x {}, y {}, type {}, player {})",
                u.x, u.y, u.kind, u.player
            ));
        }
        o += 4;
        // Any unit may be followed by FE nn. In the files only gold mines are.
        need(b, o, 2, "a unit list")?;
        if b[o] == 0xFE {
            u.value = Some(b[o + 1]);
            o += 2;
        }
        units.push(u);
    }
    let roads = segments(b, &mut o, "road")?;
    let walls = segments(b, &mut o, "wall")?;
    Ok(Block { offset, end: o, units, roads, walls })
}

/// The attack routes out of the lists that sit before the placement lists: a first list of pairs
/// (chance, where the route starts, in words from the start of the lists), then one list a route,
/// of points (units, x, y).
fn routes(lists: &[Vec<u16>]) -> Result<Vec<Route>> {
    let Some((head, rest)) = lists.split_first() else { return Ok(Vec::new()) };
    if head.len() != rest.len() * 2 {
        return layout(format!("{} words name the attack routes and there are {} of them", head.len(), rest.len()));
    }
    let mut start = head.len() + 1;
    let mut out = Vec::new();
    for (&[chance, at], list) in head.as_chunks::<2>().0.iter().zip(rest) {
        if at as usize != start || chance > 100 || list.len() % 3 != 0 {
            return layout(format!("the attack route at word {start} does not read (chance {chance}, said to be at {at}, {} words)", list.len()));
        }
        let mut points = Vec::new();
        for &[units, x, y] in list.as_chunks::<3>().0 {
            if x as usize >= crate::terrain::MAP_SIZE || y as usize >= crate::terrain::MAP_SIZE {
                return layout(format!("an attack route goes to {x},{y}, off the map"));
            }
            points.push(RoutePoint { units: units as i16, x: x as u8, y: y as u8 });
        }
        out.push(Route { chance: chance as u8, points });
        start += list.len() + 1;
    }
    Ok(out)
}

impl Level {
    pub fn parse(b: &[u8], kind: LevelKind) -> Result<Level> {
        const FIXED: usize = 0xDC;
        if b.len() < FIXED + 12 {
            return Err(Error::BadSize { what: "level", len: b.len(), want: "at least 232 bytes" });
        }
        // The FF FF FF FF marker tells the two layouts apart: byte 54 normally, byte 34 in the
        // older one. `at` turns a normal header offset into this file's offset.
        let old_layout = if b[0x36..0x3A] == [0xFF; 4] {
            false
        } else if b[0x36 - OLD_LAYOUT_SHIFT..0x3A - OLD_LAYOUT_SHIFT] == [0xFF; 4] {
            true
        } else {
            return layout("no FF FF FF FF at byte 54 or byte 34: not a level layout this reader knows".into());
        };
        let at = |o: usize| if old_layout { o - OLD_LAYOUT_SHIFT } else { o };
        let mut lumber = [0u32; 5];
        let mut gold = [0u32; 5];
        for i in 0..5 {
            lumber[i] = u32le(b, at(0x5C) + i * 4);
            gold[i] = u32le(b, at(0x70) + i * 4);
        }
        let text_offset = u16le(b, at(0x94)) as usize;
        if text_offset >= b.len() {
            return Err(Error::OutOfRange { what: "objective text offset", value: text_offset, limit: b.len() });
        }

        // 0xDA: which colour cycles are on. 0xDC: the cycles, three bytes each, ended by a 0.
        let mut o = at(FIXED);
        let mut colour_cycles = Vec::new();
        loop {
            need(b, o, 1, "the colour cycle list")?;
            if b[o] == 0 {
                o += 1;
                break;
            }
            need(b, o, 3, "the colour cycle list")?;
            colour_cycles.push(ColourCycle { rate: b[o], first: b[o + 1], last: b[o + 2] });
            o += 3;
        }

        // Lists of numbers, each ended by FFFF; an FFFF where the next list would start ends the set.
        // The older layout has none: its choice lists follow the colour cycles directly.
        let mut number_lists = Vec::new();
        // (the loop ends by `break`, at the FFFF that closes the set)
        #[allow(clippy::while_immutable_condition)]
        while !old_layout {
            let mut list = Vec::new();
            loop {
                need(b, o, 2, "the number lists")?;
                let v = u16le(b, o);
                o += 2;
                if v == 0xFFFF {
                    break;
                }
                list.push(v);
            }
            if !list.is_empty() {
                number_lists.push(list);
            }
            need(b, o, 2, "the number lists")?;
            if u16le(b, o) == 0xFFFF {
                o += 2;
                break;
            }
        }

        // Choice lists: offsets ended by FFFF; an empty list ends them.
        let mut choices = Vec::new();
        loop {
            let mut entries = Vec::new();
            loop {
                need(b, o, 2, "a choice list")?;
                let v = u16le(b, o);
                o += 2;
                if v == 0xFFFF {
                    break;
                }
                let offset = pointer(b, v, "choice list entry")?;
                let blocks = match kind {
                    LevelKind::Campaign => vec![block(b, offset)?],
                    LevelKind::Custom => {
                        // One or two block offsets; FFFF in the second place means "only one".
                        need(b, offset, 4, "a custom-map entry")?;
                        let mut blocks = vec![block(b, pointer(b, u16le(b, offset), "first block")?)?];
                        let second = u16le(b, offset + 2);
                        if second != 0xFFFF {
                            blocks.push(block(b, pointer(b, second, "second block")?)?);
                        }
                        blocks
                    }
                };
                entries.push(Entry { offset, blocks });
            }
            if entries.is_empty() {
                break;
            }
            choices.push(entries);
        }
        let lists_end = o;

        // Offset 0 means the level has no objective text.
        let (objective, text_end) = if text_offset == 0 {
            (String::new(), 0)
        } else {
            let end = b[text_offset..].iter().position(|&c| c == 0).map_or(b.len(), |n| text_offset + n);
            (b[text_offset..end].iter().map(|&c| c as char).collect(), (end + 1).min(b.len()))
        };

        // Every byte after the lists should belong to an entry, a block or the text.
        let mut used = vec![false; b.len()];
        used[..lists_end].fill(true);
        if text_end > text_offset {
            used[text_offset..text_end].fill(true);
        }
        for e in choices.iter().flatten() {
            if kind == LevelKind::Custom {
                let n = if e.blocks.len() == 2 { 6 } else { 4 };
                used[e.offset..(e.offset + n).min(b.len())].fill(true);
            }
            for k in &e.blocks {
                used[k.offset..k.end].fill(true);
            }
        }
        let stray = used.iter().filter(|u| !**u).count();
        let layout_warning = (stray != 0).then(|| {
            let first = used.iter().position(|u| !*u).unwrap();
            format!("{stray} bytes are not accounted for, the first at offset {first}")
        });

        Ok(Level {
            kind,
            lumber,
            gold,
            race: [u16le(b, at(0x84)), u16le(b, at(0x86))],
            next_level: u16le(b, at(0xCA)),
            terrain_vmp: u16le(b, at(0xD0)),
            terrain_vcm: u16le(b, at(0xD2)),
            tileset_vmx: u16le(b, at(0xD4)),
            tileset_vra: u16le(b, at(0xD6)),
            tileset_ppl: u16le(b, at(0xD8)),
            cycle_mask: u16le(b, at(0xDA)),
            colour_cycles,
            routes: routes(&number_lists)?,
            attack_sizes: [0, 1, 2].map(|i| AttackSize {
                first: u16le(b, at(0xA2) + i * 2),
                largest: u16le(b, at(0xC0) + i * 2),
                growth: u16le(b, at(0xAC) + i * 2),
            }),
            plan: (!old_layout).then(|| Plan {
                allowed: u32le(b, 0),
                workers: u16le(b, 0x98),
                pauses: std::array::from_fn(|i| u16le(b, 0x3A + i * 2)),
                research: std::array::from_fn(|i| b[0x04 + i * 5 + 1]),
            }),
            choices,
            objective,
            goal_flags: b[at(0x8E)],
            rescue_count: u16le(b, at(0x92)),
            old_layout,
            layout_warning,
        })
    }

    /// How many different starts the level has (1 for every campaign level).
    pub fn variants(&self) -> usize {
        self.choices.iter().map(|c| c.len()).product()
    }

    /// What start number `variant` (0-based) puts on the map.
    ///
    /// Custom maps write every block as player 0 with Human units. The game gives an entry's
    /// second block to the other side, and turns a side's units into their Orc twins if that side
    /// plays Orc (`program::Numbers::other_race`). Here the second block becomes player 1 and types stay as stored.
    pub fn placement(&self, variant: usize) -> Placement {
        let mut out = Placement::default();
        let mut v = variant;
        for list in &self.choices {
            let entry = &list[v % list.len()];
            v /= list.len();
            for (i, k) in entry.blocks.iter().enumerate() {
                let side = |p: u8| if i == 1 && p < 2 { 1 - p } else { p };
                out.units.extend(k.units.iter().cloned().map(|mut u| {
                    u.player = side(u.player);
                    u
                }));
                let run = |s: &Segment| Segment { player: side(s.player), ..s.clone() };
                out.roads.extend(k.roads.iter().map(run));
                out.walls.extend(k.walls.iter().map(run));
            }
        }
        out
    }
}

/// A name for a unit type number. Evidence per group is in `docs/formats.md`.
pub fn unit_name(kind: u8) -> &'static str {
    match kind {
        0 => "Footman",
        1 => "Grunt",
        2 => "Peasant",
        3 => "Peon",
        4 => "Catapult (Human)",
        5 => "Catapult (Orc)",
        6 => "Knight",
        7 => "Raider",
        8 => "Archer",
        9 => "Spearman",
        10 => "Conjurer",
        11 => "Warlock",
        12 => "Cleric",
        13 => "Necrolyte",
        14 => "Medivh",
        15 => "Lothar",
        16 => "Wounded",
        17 => "Griselda",
        18 => "Garona",
        19 => "Ogre",
        20 => "(unused slot, named Dragon)",
        21 => "Spider",
        22 => "Slime",
        23 => "Fire Elemental",
        24 => "Scorpion",
        25 => "Brigand",
        26 => "Skeleton (raised)",
        27 => "Skeleton",
        28 => "Daemon",
        29 | 30 => "(unused slot, named Dragon)",
        31 => "Water Elemental",
        32 => "Farm (Human)",
        33 => "Farm (Orc)",
        34 => "Barracks (Human)",
        35 => "Barracks (Orc)",
        36 => "Church",
        37 => "Temple",
        38 => "Tower (Human)",
        39 => "Tower (Orc)",
        40 => "Town Hall (Human)",
        41 => "Town Hall (Orc)",
        42 => "Lumber Mill (Human)",
        43 => "Lumber Mill (Orc)",
        44 => "Stables",
        45 => "Kennel",
        46 => "Blacksmith (Human)",
        47 => "Blacksmith (Orc)",
        48 => "Stormwind Keep",
        49 => "Blackrock Spire",
        50 => "Gold Mine",
        // No level file places it: the game turns a man's record into this when he dies
        // (docs/formats.md, "The dead"). The game's own name list calls the slot "Blacksmith".
        51 => "Dead body",
        _ => "(not a unit type)",
    }
}

/// The numbers of a Warcraft I unit type. They are read from the installed game's `Warcraft.exe`
/// when the tool runs (`program::Numbers`); see `docs/formats.md`, "Unit numbers".
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Stats {
    pub hit_points: u16,
    /// Only units (types 0..32) have these four; buildings get 0.
    pub armor: u8,
    /// The part of a blow that the target's armor is taken from (the game's files call it
    /// "random damage", but nothing about it is random) and the part armor cannot touch
    /// ("minimum damage"). A blow that lands does `piercing + max(0, basic - armor)`; one blow in
    /// five misses altogether (routine 004DA8FA).
    pub basic_damage: u8,
    pub piercing_damage: u8,
    pub range: u8,
    /// Gold and lumber, and the time to train or build, each a tenth of the real number. All
    /// three are 0 for things that cannot be made.
    pub gold: u8,
    pub lumber: u8,
    pub time: u8,
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::{Path, PathBuf};

    /// The installed game's `x86` folder, if this computer has the game (`W1R_GAME` names another
    /// place). The tests that need it pass without doing anything where there is none.
    fn installed() -> Option<PathBuf> {
        let game = std::env::var("W1R_GAME").unwrap_or_else(|_| r"C:\Program Files (x86)\Warcraft I Remastered".into());
        let root = crate::resources::data_root(Path::new(&game));
        root.join("data").join("maps").is_dir().then_some(root)
    }

    fn level(root: &Path, name: &str) -> Level {
        let bytes = crate::resources::read_path(root, &format!("data/maps/{name}.bin")).expect("the level file is there");
        Level::parse(&bytes, LevelKind::from_name(name)).expect("the level reads")
    }

    #[test]
    fn every_level_of_the_installed_game_reads_with_nothing_left_over() {
        let Some(root) = installed() else { return };
        let mut read = 0;
        for entry in std::fs::read_dir(root.join("data").join("maps")).unwrap() {
            let path = entry.unwrap().path();
            if path.extension().is_some_and(|x| x.eq_ignore_ascii_case("bin")) {
                let name = path.file_stem().unwrap().to_string_lossy().to_lowercase();
                let lv = level(&root, &name);
                assert!(lv.layout_warning.is_none(), "{name}: {:?}", lv.layout_warning);
                read += 1;
            }
        }
        assert!(read >= 71, "only {read} level files found");
    }

    #[test]
    fn goal_bytes_fit_the_missions() {
        let Some(root) = installed() else { return };
        // the two first missions are the build tutorials
        assert_eq!(level(&root, "human01").goal_flags, 0x01);
        assert_eq!(level(&root, "orc01").goal_flags, 0x01);
        // the two rescues, and only they, name someone to rescue
        let (lothar, garona) = (level(&root, "human04"), level(&root, "orc08"));
        assert_eq!((lothar.goal_flags, lothar.rescue_count), (0x04, 1));
        assert_eq!((garona.goal_flags, garona.rescue_count), (0x06, 1));
        assert_eq!(level(&root, "human05").rescue_count, 0);
        // custom maps: two-player ones carry the two-player bit, dungeons the exit bit
        assert_eq!(level(&root, "two_f01").goal_flags, 0x20);
        assert_eq!(level(&root, "one_d01").goal_flags, 0x80);
        assert_eq!(garona.goal_names(), vec!["destroy the enemy".to_string(), "rescue".to_string()]);
        assert!(!level(&root, "human01").objective.is_empty());
    }

    #[test]
    fn attack_routes_read_in_every_level_that_has_them() {
        let Some(root) = installed() else { return };
        let mut with_routes = 0;
        for side in ["human", "orc"] {
            for n in 1..=12 {
                let lv = level(&root, &format!("{side}{n:02}"));
                if !lv.routes.is_empty() {
                    with_routes += 1;
                    assert_eq!(lv.routes.iter().map(|r| r.chance as u32).sum::<u32>(), 100, "{side}{n:02}");
                    assert!(lv.routes.iter().all(|r| !r.points.is_empty()), "{side}{n:02}");
                }
            }
        }
        assert_eq!(with_routes, 20);
        let orc01 = level(&root, "orc01");
        assert_eq!(orc01.routes.iter().map(|r| (r.chance, r.points.len())).collect::<Vec<_>>(), [(70, 2), (30, 3)]);
        assert_eq!(orc01.attack_sizes, [AttackSize { first: 1, largest: 6, growth: 3 }; 3]);
        assert!(level(&root, "one_f01").routes.is_empty());
    }

    #[test]
    fn every_mission_has_its_computers_table() {
        let Some(root) = installed() else { return };
        for side in ["human", "orc"] {
            for n in 1..=12 {
                let plan = level(&root, &format!("{side}{n:02}")).plan.expect("a table");
                assert_eq!((plan.workers, plan.pauses[6], plan.pauses[8]), (4, 50, 8000), "{side}{n:02}");
                assert!(plan.pauses[0] == plan.pauses[1] && plan.pauses[2] == plan.pauses[3], "both races alike: {side}{n:02}");
            }
        }
        // the last mission lets the computer rest longest, and allows everything
        let last = level(&root, "human12").plan.unwrap();
        assert_eq!((last.allowed & 0x1D, last.pauses[0], last.pauses[4]), (0x1D, 1000, 2400));
        assert_eq!(level(&root, "human01").plan.unwrap().allowed & 0x1D, 1, "Grunts only");
    }

    #[test]
    fn lists_that_are_not_attack_routes_are_refused() {
        let good = vec![vec![70, 5, 30, 9], vec![0, 51, 9], vec![0, 1, 2, 0, 63, 63]];
        assert_eq!(routes(&good).unwrap().len(), 2);
        assert!(routes(&[]).unwrap().is_empty());
        for (list, word, value) in [(0, 1, 6), (0, 0, 101), (1, 1, 64), (2, 5, 64)] {
            let mut bad = good.clone();
            bad[list][word] = value;
            assert!(routes(&bad).is_err(), "list {list}, word {word} = {value}");
        }
        assert!(routes(&good[..2]).is_err());
        assert!(routes(&[vec![100, 3], vec![0, 1]]).is_err());
    }

    #[test]
    fn a_goal_bit_nobody_has_named_is_shown_as_a_number() {
        assert!(GOALS.iter().all(|g| g.0.count_ones() == 1));
        assert!(!GOALS.iter().any(|g| g.0 == 0x08));
    }
}
