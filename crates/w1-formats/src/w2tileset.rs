//! Writes a Warcraft I tileset in Warcraft II's classic tileset format, so Warcraft II can draw
//! Warcraft I terrain with its own art.
//!
//! Warcraft II Remastered keeps each tileset as loose files in `x86\Data\Art\bgs\<Folder>\`.
//! Worked out from those files (see `docs/formats.md`):
//!
//! - `.vr4`: 8x8 mini tiles, 64 bytes each, one palette index per pixel (the same as Warcraft I's `.vra`).
//! - `.vx4`: one 32x32 "megatile" = sixteen u16, four rows of four mini tiles. `value >> 2` is the
//!   mini tile number; bit 1 flips it left-right, bit 0 top-bottom.
//! - `.cv4`: 158 groups of 42 bytes: sixteen u16 megatile numbers (0 = empty slot), eight bytes of
//!   terrain type, a u16 of flags. A map's tile number is `group * 16 + slot`.
//! - `.ppl`: 256 colours, 3 bytes each, 6 bits per channel. Terrain uses colours 16-95; the rest
//!   belong to units and the screen, and are the same in all four tilesets.
//!
//! A Warcraft I tile is 16x16, a Warcraft II megatile 32x32, so every pixel is doubled. Megatile
//! `n + 16` is Warcraft I tile `n`: Warcraft II's own tilesets keep megatiles 0-15 blank, and its
//! picture sheets number their frames from megatile 16 (frame `swamp_0` is megatile 16). So frame
//! `n` of a sheet made for this tileset is Warcraft I tile `n`.

use crate::terrain::Terrain;
use crate::tiletables::TileRole;
use crate::tileset::{Tileset, MINI};
use crate::winter::ClimateLook;
use crate::{Error, Result};

pub const GROUPS: usize = 158;
pub(crate) const GROUP_BYTES: usize = 42;
pub(crate) const SLOTS: usize = 16;
/// The palette entries Warcraft II's terrain uses.
pub const FIRST_COLOUR: usize = 16;
pub const LAST_COLOUR: usize = 95;
/// The palette loops Warcraft II rotates in the terrain part of the palette, for each of its four
/// tilesets in the order forest, winter, wasteland, swamp. From the table in `Warcraft II.exe`
/// at 008C4188 (four blocks of 0x88 bytes, each a list of rate, first entry, last entry). The
/// first loop of each is the water. The table also lists 240-244 for all four, 205-207 for
/// forest and 5-9 for swamp, which are outside the entries terrain may use.
///
/// The table gives the forest's water loop as 40-47, but in the game (classic graphics,
/// 2026-11-25) colours put on entries 38 and 39 travelled through the water's entries: cream
/// speckles flashed over the lake. So the forest rotates 38-47 like the other three, whatever the
/// table says, and that is what is written here.
pub const W2_LOOPS: [[std::ops::RangeInclusive<usize>; 2]; 4] =
    [[38..=47, 48..=54], [38..=47, 48..=56], [38..=47, 64..=70], [38..=47, 88..=95]];
/// Megatiles 0..16 stay blank, as in Warcraft II's own files. Which megatile a Warcraft I tile
/// becomes is in `W2Tileset::megatile_of`.
pub const FIRST_MEGATILE: usize = 16;

/// What a Warcraft I tile is. For ordinary terrain this comes from the passability value its map
/// cells carry in `.vcm`; for tiles the game puts down itself, from the tileset's tile tables
/// (`tiletables`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum TileClass {
    /// `.vcm` 0: open ground. Also rubble, tree stumps and what is left of a destroyed wall.
    Open,
    /// `.vcm` 16: walkable, nothing can be built (shore, bridge).
    NoBuild,
    /// A road tile: walkable, nothing can be built on it.
    Road,
    /// `.vcm` 64: water.
    Water,
    /// `.vcm` 128 on a tile that is not a tree: rock, cave wall.
    Blocked,
    /// A piece of forest (in the tree table and not the stumps): blocked, and can be cut.
    Tree,
    /// A standing piece of wall, or in dungeons a door (`.vcm` 12: both players' wall bits).
    Wall,
    /// `.vcm` 32: dungeon floor at the entrance. The player's units start on these cells in every
    /// dungeon mission, so it is walkable; the value marks the area, on cells that are otherwise
    /// ordinary floor.
    Entrance,
    /// Another `.vcm` value (none is left in the game's files): treated as blocked.
    Other(u16),
    /// One of the ten fog tiles: never terrain.
    Fog,
    /// In no terrain file and in no tile table: the game can never show it.
    Spare,
}

impl TileClass {
    pub fn from_vcm(v: u16) -> TileClass {
        match v {
            0 => TileClass::Open,
            16 => TileClass::NoBuild,
            32 => TileClass::Entrance,
            64 => TileClass::Water,
            128 => TileClass::Blocked,
            other => TileClass::Other(other),
        }
    }

    /// The terrain type byte and flags a `.cv4` group of this class gets. They copy what Warcraft
    /// II's own groups carry: grass (6, 0x01), shore (4, 0x11), water (2, 0x40), forest (7, 0x81),
    /// rock (8, 0x81). Walls are written as rock for now: Warcraft II's own wall groups (0x8D,
    /// 0x89) come with wall rules that have not been looked at. Every tile written as rock gets a
    /// row in the rock table (see `W2Tileset::rock_table`).
    pub(crate) fn cv4(self) -> (u8, u16) {
        match self {
            TileClass::Open | TileClass::Entrance => (6, 0x0001),
            TileClass::NoBuild | TileClass::Road => (4, 0x0011),
            TileClass::Water => (2, 0x0040),
            TileClass::Tree => (7, 0x0081),
            TileClass::Blocked | TileClass::Wall | TileClass::Other(_) | TileClass::Fog | TileClass::Spare => (8, 0x0081),
        }
    }

    pub fn label(self) -> String {
        match self {
            TileClass::Open => "open".into(),
            TileClass::Entrance => "open (dungeon entrance)".into(),
            TileClass::NoBuild => "no building".into(),
            TileClass::Road => "road".into(),
            TileClass::Water => "water".into(),
            TileClass::Blocked => "blocked".into(),
            TileClass::Tree => "tree".into(),
            TileClass::Wall => "wall".into(),
            TileClass::Other(v) => format!("value {v} (not understood, treated as blocked)"),
            TileClass::Fog => "fog (not terrain)".into(),
            TileClass::Spare => "spare (the game never shows it)".into(),
        }
    }

    /// Whether a map can show this tile.
    pub fn can_appear(self) -> bool {
        !matches!(self, TileClass::Fog | TileClass::Spare)
    }

    /// The value a Warcraft II map's movement section (`SQM `) holds for a cell with this tile.
    /// In all 205 shipped maps it is exactly the flags of the tile's `.cv4` group.
    pub fn movement(self) -> u16 {
        self.cv4().1
    }

    /// The value for the map's action section (`REGM`): 0x4000 land, 0 water, 0xFFFE forest,
    /// 0xFFFD rock (what the shipped maps hold for groups with these flags; their land and water
    /// values also carry a small number in the low bits, which is left at 0 here).
    pub fn action(self) -> u16 {
        match self.cv4().1 {
            0x0040 => 0x0000,
            0x0081 if self == TileClass::Tree => 0xFFFE,
            0x0081 => 0xFFFD,
            _ => 0x4000,
        }
    }

    pub fn walkable(self) -> bool {
        self.cv4().1 & 0x00C0 == 0
    }
}

/// The class of every tile of a tileset. `roles` (from `tiletables::roles`) settles the tiles the
/// game puts down itself; the rest get the `.vcm` value of the map cells that use them. A tile
/// that carries more than one value gets the commonest (a handful do, on one or two cells each).
pub fn tile_classes(maps: &[Terrain], roles: &[TileRole]) -> Vec<TileClass> {
    let mut seen: Vec<std::collections::BTreeMap<u16, usize>> = vec![Default::default(); roles.len()];
    for m in maps {
        for (t, v) in m.tiles.iter().zip(&m.passability) {
            if let Some(s) = seen.get_mut(*t as usize) {
                *s.entry(*v).or_default() += 1;
            }
        }
    }
    roles
        .iter()
        .zip(&seen)
        .map(|(role, s)| match role {
            TileRole::Fog => TileClass::Fog,
            TileRole::Wall { standing: true } => TileClass::Wall,
            TileRole::Road => TileClass::Road,
            TileRole::Tree { stump: false } => TileClass::Tree,
            TileRole::Wall { standing: false } | TileRole::Rubble | TileRole::Tree { stump: true } => TileClass::Open,
            TileRole::Terrain => s.iter().max_by_key(|(_, n)| **n).map_or(TileClass::Spare, |(v, _)| TileClass::from_vcm(*v)),
        })
        .collect()
}

pub struct W2Tileset {
    pub vr4: Vec<u8>,
    pub vx4: Vec<u8>,
    pub cv4: Vec<u8>,
    pub ppl: Vec<u8>,
    /// For each Warcraft I tile: the tile number a Warcraft II map uses for it (`group * 16 + slot`).
    pub tile_ids: Vec<u16>,
    pub classes: Vec<TileClass>,
    /// How many palette entries the Warcraft I tiles use; how many of them hold a colour another
    /// entry also holds (sharing loses nothing); how many had to share an entry with a slightly
    /// different colour because only 80 entries are free; and the largest such difference, as a
    /// distance on the 0-255 scale (4 is the smallest step a Warcraft I palette can make).
    pub colours: usize,
    pub identical_colours: usize,
    pub merged_colours: usize,
    pub worst_merge: u32,
    /// How many of the entries are ones Warcraft I animates; they sit on Warcraft II's water loop.
    pub animated_colours: usize,
    /// How many palette entries there were for still colours.
    pub still_room: usize,
    /// Warcraft I palette index -> Warcraft II palette index.
    pub colour_map: [u8; 256],
    pub groups_used: usize,
    /// For each Warcraft I tile, the megatile it became; and the other way round, starting at
    /// megatile `FIRST_MEGATILE` (so entry `i` is also frame `i` of the picture sheets).
    pub megatile_of: Vec<usize>,
    pub tile_of_megatile: Vec<usize>,
    /// How many megatiles, from `FIRST_MEGATILE` on, are the tree table's rows, and how many
    /// after those are the rock table's rows.
    pub tree_rows: usize,
    pub rock_rows: usize,
    /// The three tables Warcraft II keeps beside a tileset (`n?_wall.bin`, `n?_tree.bin`,
    /// `n?_rock.bin`), written to match this tileset. See `convert`.
    pub wall_table: Vec<u8>,
    pub tree_table: Vec<u8>,
    pub rock_table: Vec<u8>,
    /// The winter look this was written with, if any (`convert_look`). `colour_map` is then its
    /// map for plain tiles only.
    pub look: Option<ClimateLook>,
}

/// A table file: `u16` columns, `u16` rows counting the heading row, the heading row (0, 1, 2 ...)
/// and the rows.
fn table_file(columns: usize, rows: &[Vec<u16>]) -> Vec<u8> {
    let mut out = Vec::new();
    le16(&mut out, columns as u16);
    le16(&mut out, rows.len() as u16 + 1);
    (0..columns).for_each(|c| le16(&mut out, c as u16));
    for row in rows {
        row.iter().for_each(|v| le16(&mut out, *v));
    }
    out
}

/// Puts Warcraft I's animated colours on one of Warcraft II's rotating loops (`band` entries long).
///
/// Warcraft I rotates each of its loops (in forest and swamp, entries 114-119 and 121-126) one
/// step at a time, colours moving to the next higher entry (routine at 0050C2F0). So a pixel
/// drawn with entry `first + k` shows, step after step, the colours of entries `first + k`,
/// `first + k - 1`, ... wrapping round: a ripple that repeats every 6 steps.
///
/// Warcraft II's water loop has 8 or 10 entries. It cannot repeat every 6 steps, so the ripple is
/// stretched: ring colour `j` is the Warcraft I colour at step `j * 6 / band`, blended between the
/// two nearest steps, and a pixel that is `k` steps along in Warcraft I goes to the ring entry
/// nearest to the same point of the ripple. Where two Warcraft I loops are in use they share the
/// ring, each ring colour being their average.
///
/// Returns the ring colours (6 bits per channel) and, for each animated Warcraft I entry in use,
/// its place on the ring. The ring is laid out for colours moving to the next lower entry, which
/// is how PUDForge rotates it; the game's own direction is not yet checked.
fn water_ring(w1: &Tileset, loops: &[std::ops::RangeInclusive<u8>], used: &[u8], band: usize) -> (Vec<[u8; 3]>, Vec<(u8, usize)>) {
    let in_use: Vec<&std::ops::RangeInclusive<u8>> = loops.iter().filter(|l| used.iter().any(|c| l.contains(c))).collect();
    let mut ring = vec![[0u8; 3]; band];
    for (j, colour) in ring.iter_mut().enumerate() {
        let mut sum = [0f64; 3];
        for l in &in_use {
            let n = (*l.end() - *l.start()) as usize + 1;
            // what the pixel drawn with the loop's first entry shows `at` steps on
            let step = |t: usize| w1.palette6[(*l.start() as usize) + (n - t % n) % n];
            let at = j as f64 * n as f64 / band as f64;
            let (from, part) = (at.floor() as usize, at.fract());
            let (p, q) = (step(from), step(from + 1));
            (0..3).for_each(|i| sum[i] += p[i] as f64 * (1.0 - part) + q[i] as f64 * part);
        }
        *colour = std::array::from_fn(|i| (sum[i] / in_use.len() as f64).round() as u8);
    }
    let places = used
        .iter()
        .filter_map(|&c| {
            let l = in_use.iter().find(|l| l.contains(&c))?;
            let n = (*l.end() - *l.start()) as usize + 1;
            // entry first + k shows now what the first entry shows (n - k) steps on
            let steps_on = (n - (c - l.start()) as usize) % n;
            Some((c, (steps_on as f64 * band as f64 / n as f64).round() as usize % band))
        })
        .collect();
    (ring, places)
}

fn le16(out: &mut Vec<u8>, v: u16) {
    out.extend_from_slice(&v.to_le_bytes());
}

impl W2Tileset {
    /// `base_ppl` is the palette of the Warcraft II tileset whose place this one takes: its unit
    /// and screen colours are kept, entries 16-95 are replaced. `animated` are the Warcraft I
    /// palette loops the game rotates (the colour cycles a level's header switches on), `w2_loops`
    /// the loops Warcraft II rotates in the tileset whose place is taken (`W2_LOOPS`).
    ///
    /// `trees` is Warcraft I's tree table as it is on disk and the tile its first row stands for,
    /// or `None` when the tileset has no trees (the dungeon).
    ///
    /// # Where the megatiles go, and the three tables
    ///
    /// Warcraft II finds the piece to swap in when a tree is cut or a rock blown up the way
    /// Warcraft I does: by position. Its loader (004EB120 in `Warcraft II.exe`) reads the wall,
    /// tree and rock tables and takes megatile 16 as the wall table's first row, the tree rows to
    /// follow the wall rows, and the rock rows to follow the tree rows. The cutting routine
    /// (004EB400) then reads a cell's megatile as "tree base + row - 1", looks the row up, and
    /// writes back "tree base + new row - 1"; where the new row is marked 0x1000 (the stumps) it
    /// also opens the cell. Its own forest tree table begins with Warcraft I's 25 rows unchanged,
    /// so Warcraft I's table is used as it is.
    ///
    /// So the megatiles are laid out: no wall rows (the wall table written here has only its
    /// heading; walls that can be knocked down are not built yet), then the tree table's rows in
    /// order, then one rock row for every tile written as rock, then everything else. A cell's
    /// action value says "tree" or "rock" (`TileClass::action`), and the game trusts it: a cell
    /// marked rock whose megatile is outside the rock rows would make it read past the table when
    /// a demolition unit goes off beside it. That is why every such tile gets a row. The rows only
    /// name themselves, so such rock never breaks.
    pub fn convert(
        w1: &Tileset,
        classes: &[TileClass],
        base_ppl: &[u8],
        animated: &[std::ops::RangeInclusive<u8>],
        w2_loops: &[std::ops::RangeInclusive<usize>],
        trees: Option<(&[u8], usize)>,
    ) -> Result<W2Tileset> {
        Self::convert_look(w1, classes, base_ppl, animated, w2_loops, trees, None)
    }

    /// `convert`, and with a `look` the forest in winter colours (`crate::winter`): the palette is
    /// then `base_ppl` exactly as it is, and every mini tile's pixels go through the look's map
    /// for it instead of Warcraft I's colours being fitted into the palette. Megatiles, groups and
    /// tables come out the same either way.
    pub fn convert_look(
        w1: &Tileset,
        classes: &[TileClass],
        base_ppl: &[u8],
        animated: &[std::ops::RangeInclusive<u8>],
        w2_loops: &[std::ops::RangeInclusive<usize>],
        trees: Option<(&[u8], usize)>,
        look: Option<&ClimateLook>,
    ) -> Result<W2Tileset> {
        if base_ppl.len() != 768 {
            return Err(Error::BadSize { what: "Warcraft II .ppl", len: base_ppl.len(), want: "768 bytes (256 colours)" });
        }
        let tiles = w1.tiles.len();
        let minis = w1.minis();
        let mini_count = minis.len() / (MINI * MINI);
        if classes.len() != tiles {
            return Err(Error::OutOfRange { what: "tile classes", value: classes.len(), limit: tiles + 1 });
        }

        // Palette. Warcraft II rotates some runs of entries all the time (`w2_loops`: the water,
        // and one more per tileset), so:
        //  - still colours go into the free entries outside every loop. If there are more colours
        //    than entries, the two closest share an entry until they fit; entries holding the very
        //    same colour go first (nothing is lost);
        //  - the entries Warcraft I animates go onto the first loop, the water (`water_ring`);
        //  - a loop with nothing to animate gets one colour in all its entries. Rotating equal
        //    colours changes nothing, so that loop's first entry serves as one more still entry.
        let is_animated = |c: u8| animated.iter().any(|r| r.contains(&c));
        let all_used: Vec<u8> = (0..=255u8).filter(|c| minis.contains(c)).collect();
        let colours = all_used.len();
        let animated_used: Vec<u8> = all_used.iter().copied().filter(|c| is_animated(*c)).collect();
        let mut used: Vec<u8> = all_used.iter().copied().filter(|c| !is_animated(*c)).collect();
        if !animated_used.is_empty() && w2_loops.is_empty() {
            return Err(Error::Layout("the tileset animates colours but no Warcraft II loop was given to put them on".into()));
        }
        let ring_loop = if animated_used.is_empty() { None } else { w2_loops.first() };
        let still_loops: Vec<&std::ops::RangeInclusive<usize>> = w2_loops.iter().filter(|l| Some(*l) != ring_loop).collect();
        let mut slots: Vec<usize> =
            (FIRST_COLOUR..=LAST_COLOUR).filter(|s| !w2_loops.iter().any(|l| l.contains(s))).collect();
        slots.extend(still_loops.iter().map(|l| *l.start()));
        slots.sort();
        let still_room = slots.len();
        let mut stands_for: [u8; 256] = std::array::from_fn(|i| i as u8);
        let distance = |a: u8, b: u8| -> u32 {
            let (p, q) = (w1.palette6[a as usize], w1.palette6[b as usize]);
            (0..3).map(|i| (p[i] as i32 - q[i] as i32).pow(2) as u32).sum()
        };
        let (mut identical_colours, mut merged_colours, mut worst) = (0, 0, 0u32);
        while used.len() > slots.len() {
            let mut best = (u32::MAX, 0, 1);
            for i in 0..used.len() {
                for j in i + 1..used.len() {
                    let d = distance(used[i], used[j]);
                    if d < best.0 {
                        best = (d, i, j);
                    }
                }
            }
            if best.0 == 0 {
                identical_colours += 1;
            } else {
                merged_colours += 1;
                worst = worst.max(best.0);
            }
            let (keep, drop) = (used[best.1], used[best.2]);
            for s in stands_for.iter_mut() {
                if *s == drop {
                    *s = keep;
                }
            }
            used.retain(|c| *c != drop);
        }
        // the largest difference, as a distance on the usual 0-255 scale
        let worst_merge = ((worst as f64).sqrt() * 4.0).round() as u32;
        let mut ppl = base_ppl.to_vec();
        let mut colour_map = [0u8; 256];
        for (n, &c) in used.iter().enumerate() {
            let slot = slots[n];
            ppl[slot * 3..slot * 3 + 3].copy_from_slice(&w1.palette6[c as usize]);
            for (w1_index, s) in stands_for.iter().enumerate() {
                if *s == c && !is_animated(w1_index as u8) {
                    colour_map[w1_index] = slot as u8;
                }
            }
        }
        for l in &still_loops {
            let first = *l.start();
            let colour = [ppl[first * 3], ppl[first * 3 + 1], ppl[first * 3 + 2]];
            for slot in (*l).clone() {
                ppl[slot * 3..slot * 3 + 3].copy_from_slice(&colour);
            }
        }
        if let Some(l) = ring_loop {
            let (ring, places) = water_ring(w1, animated, &animated_used, l.clone().count());
            for (j, colour) in ring.iter().enumerate() {
                let slot = l.start() + j;
                ppl[slot * 3..slot * 3 + 3].copy_from_slice(colour);
            }
            for (w1_index, j) in places {
                colour_map[w1_index as usize] = (l.start() + j) as u8;
            }
        }
        let animated_colours = animated_used.len();
        // With a look the palette is the game's own and the look says what each pixel becomes.
        let (ppl, colour_map) = match look {
            Some(look) => (base_ppl.to_vec(), look.maps[crate::winter::PLAIN as usize]),
            None => (ppl, colour_map),
        };

        // Mini tiles: number 0 is blank. Warcraft I mini tile k, doubled to 16x16, becomes the
        // four mini tiles 1 + 4k .. 1 + 4k + 3 (top-left, top-right, bottom-left, bottom-right).
        let mut vr4 = vec![0u8; MINI * MINI];
        for k in 0..mini_count {
            let src = &minis[k * MINI * MINI..(k + 1) * MINI * MINI];
            let colour_map = look.map_or(&colour_map, |l| l.map_of_mini(k));
            for quarter in 0..4 {
                let (qx, qy) = (quarter % 2 * MINI / 2, quarter / 2 * MINI / 2);
                for y in 0..MINI {
                    for x in 0..MINI {
                        vr4.push(colour_map[src[(qy + y / 2) * MINI + qx + x / 2] as usize]);
                    }
                }
            }
        }

        // Megatile order: tree rows, rock rows, then the rest (see the note above).
        let tree_tiles: Vec<usize> = match trees {
            Some((table, first)) => {
                let rows = crate::tiletables::TileTable::parse(table)?.tiles();
                (first..first + rows).collect()
            }
            None => Vec::new(),
        };
        if let Some(&t) = tree_tiles.iter().find(|&&t| t >= tiles) {
            return Err(Error::OutOfRange { what: "tree table tile", value: t, limit: tiles });
        }
        let is_rock = |t: usize| matches!(classes[t], TileClass::Blocked | TileClass::Wall | TileClass::Other(_));
        let rock_tiles: Vec<usize> = (0..tiles).filter(|t| is_rock(*t) && !tree_tiles.contains(t)).collect();
        let mut tile_of_megatile = tree_tiles.clone();
        tile_of_megatile.extend(&rock_tiles);
        let mut placed = vec![false; tiles];
        tile_of_megatile.iter().for_each(|&t| placed[t] = true);
        tile_of_megatile.extend((0..tiles).filter(|t| !placed[*t]));
        let mut megatile_of = vec![0usize; tiles];
        for (i, &t) in tile_of_megatile.iter().enumerate() {
            megatile_of[t] = i + FIRST_MEGATILE;
        }
        let wall_table = table_file(2, &[]);
        let tree_table = match trees {
            Some((table, _)) => table.to_vec(),
            None => table_file(10, &[]),
        };
        let rock_table = table_file(10, &(1..=rock_tiles.len()).map(|r| vec![r as u16; 10]).collect::<Vec<_>>());

        // Megatiles: the first sixteen are blank. Each of a tile's four mini tiles covers a 2x2
        // block of the megatile's 4x4. A flipped mini tile is built from the same four quarters in
        // mirrored order, each quarter flipped too.
        let mut vx4 = vec![0u8; 32 * FIRST_MEGATILE];
        for quad in tile_of_megatile.iter().map(|&t| &w1.tiles[t]) {
            let mut cells = [0u16; 16];
            for (q, m) in quad.iter().enumerate() {
                for cy in 0..2 {
                    for cx in 0..2 {
                        let sx = if m.flip_x { 1 - cx } else { cx };
                        let sy = if m.flip_y { 1 - cy } else { cy };
                        let mini = 1 + 4 * m.index + sy * 2 + sx;
                        let value = (mini << 2) | (m.flip_x as usize) << 1 | m.flip_y as usize;
                        if value > u16::MAX as usize {
                            return Err(Error::OutOfRange { what: "mini tile number", value: mini, limit: 1 << 14 });
                        }
                        cells[(q / 2 * 2 + cy) * 4 + q % 2 * 2 + cx] = value as u16;
                    }
                }
            }
            for c in cells {
                le16(&mut vx4, c);
            }
        }

        // Groups: tiles of one class together, sixteen to a group, group 0 left empty.
        let mut order: Vec<usize> = (0..tiles).collect();
        order.sort_by_key(|&t| (classes[t], t));
        let mut cv4 = vec![0u8; GROUP_BYTES]; // group 0
        let mut tile_ids = vec![0u16; tiles];
        let mut group = 1;
        let mut i = 0;
        while i < order.len() {
            let class = classes[order[i]];
            let run: Vec<usize> = order[i..].iter().copied().take_while(|&t| classes[t] == class).take(SLOTS).collect();
            if group >= GROUPS {
                return Err(Error::OutOfRange { what: "tile group", value: group, limit: GROUPS });
            }
            for slot in 0..SLOTS {
                match run.get(slot) {
                    Some(&t) => {
                        le16(&mut cv4, megatile_of[t] as u16);
                        tile_ids[t] = (group * SLOTS + slot) as u16;
                    }
                    None => le16(&mut cv4, 0),
                }
            }
            let (kind, flags) = class.cv4();
            cv4.extend_from_slice(&[kind; 8]);
            le16(&mut cv4, flags);
            i += run.len();
            group += 1;
        }
        let groups_used = group - 1;
        cv4.resize(GROUPS * GROUP_BYTES, 0);

        Ok(W2Tileset {
            vr4,
            vx4,
            cv4,
            ppl,
            tile_ids,
            classes: classes.to_vec(),
            colours,
            identical_colours,
            merged_colours,
            worst_merge,
            animated_colours,
            still_room,
            colour_map,
            groups_used,
            megatile_of,
            tile_of_megatile,
            tree_rows: tree_tiles.len(),
            rock_rows: rock_tiles.len(),
            wall_table,
            tree_table,
            rock_table,
            look: look.cloned(),
        })
    }

    pub fn megatiles(&self) -> usize {
        self.vx4.len() / 32
    }

    /// One megatile as 32 x 32 palette indexes, read from the written files.
    pub fn megatile(&self, mega: usize) -> Vec<u8> {
        let mut out = vec![0u8; 32 * 32];
        for cell in 0..16 {
            let v = u16::from_le_bytes([self.vx4[mega * 32 + cell * 2], self.vx4[mega * 32 + cell * 2 + 1]]) as usize;
            let (mini, flip_x, flip_y) = (v >> 2, v & 2 != 0, v & 1 != 0);
            let src = &self.vr4[mini * MINI * MINI..(mini + 1) * MINI * MINI];
            for y in 0..MINI {
                for x in 0..MINI {
                    let sx = if flip_x { MINI - 1 - x } else { x };
                    let sy = if flip_y { MINI - 1 - y } else { y };
                    out[(cell / 4 * MINI + y) * 32 + cell % 4 * MINI + x] = src[sy * MINI + sx];
                }
            }
        }
        out
    }

    /// The minimap colours file (`<name>_mapColors.bin`): 16 bytes for every megatile from
    /// number 16 on, one palette index per mini tile. In all four stock tilesets the byte is the
    /// mini tile's pixel at column 7, row 6, taken before any flip (22,104 of 22,104 match).
    pub fn map_colours(&self) -> Vec<u8> {
        let mut out = Vec::new();
        for mega in FIRST_MEGATILE..self.megatiles() {
            for cell in 0..16 {
                let v = u16::from_le_bytes([self.vx4[mega * 32 + cell * 2], self.vx4[mega * 32 + cell * 2 + 1]]) as usize;
                out.push(self.vr4[(v >> 2) * MINI * MINI + 6 * MINI + 7]);
            }
        }
        out
    }

    /// Reads the written files back the way Warcraft II would and compares every tile with the
    /// Warcraft I original, pixel by pixel. Returns how many tiles were compared.
    pub fn verify(&self, w1: &Tileset) -> Result<usize> {
        let minis = w1.minis();
        for (t, quad) in w1.tiles.iter().enumerate() {
            // the Warcraft I tile, as the palette entries its pixels were to become
            let mut want = [0u8; 16 * 16];
            for (q, m) in quad.iter().enumerate() {
                let src = &minis[m.index * MINI * MINI..(m.index + 1) * MINI * MINI];
                let map = self.look.as_ref().map_or(&self.colour_map, |l| l.map_of_mini(m.index));
                for y in 0..MINI {
                    for x in 0..MINI {
                        let sx = if m.flip_x { MINI - 1 - x } else { x };
                        let sy = if m.flip_y { MINI - 1 - y } else { y };
                        want[(q / 2 * MINI + y) * 16 + q % 2 * MINI + x] = map[src[sy * MINI + sx] as usize];
                    }
                }
            }
            // the megatile the map's tile number leads to
            let id = self.tile_ids[t] as usize;
            let entry = (id / SLOTS) * GROUP_BYTES + (id % SLOTS) * 2;
            let mega = u16::from_le_bytes([self.cv4[entry], self.cv4[entry + 1]]) as usize;
            for cell in 0..16 {
                let v = u16::from_le_bytes([self.vx4[mega * 32 + cell * 2], self.vx4[mega * 32 + cell * 2 + 1]]) as usize;
                let (mini, flip_x, flip_y) = (v >> 2, v & 2 != 0, v & 1 != 0);
                let src = &self.vr4[mini * MINI * MINI..(mini + 1) * MINI * MINI];
                for y in 0..MINI {
                    for x in 0..MINI {
                        let sx = if flip_x { MINI - 1 - x } else { x };
                        let sy = if flip_y { MINI - 1 - y } else { y };
                        let (px, py) = (cell % 4 * MINI + x, cell / 4 * MINI + y);
                        let expected = want[(py / 2) * 16 + px / 2];
                        if src[sy * MINI + sx] != expected {
                            return Err(Error::Layout(format!(
                                "tile {t} reads back differently at pixel {px},{py}: this is a mistake in the converter"
                            )));
                        }
                    }
                }
            }
        }
        Ok(w1.tiles.len())
    }
}
