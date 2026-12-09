//! One set of map tile numbers for Warcraft I's forest and swamp, so that a map made from either
//! can be drawn with the other.
//!
//! Warcraft II's own four tilesets are numbered alike: a map's tile number means the same kind of
//! ground in each, which is why the game can show any map in any of them. Warcraft I's forest and
//! swamp are not. Of the 283 tile numbers both have, only 140 are the same kind of ground, so a
//! forest map handed the swamp's pictures tile for tile would show water where land is.
//!
//! What is done here: every tile of the forest and every tile of the swamp gets a map tile number
//! of its own, in one numbering both tilesets carry. A number that belongs to a forest tile is
//! that tile in the forest's files and its **partner** in the swamp's files, and the other way
//! round. A map only ever uses the numbers of the tileset it was made from, so in its own tileset
//! it looks exactly as before; in the other one every cell shows the partner.
//!
//! Nothing a match depends on changes with the tileset. Whether a cell can be walked or built on
//! is written into the map cell by cell, and a number's group carries the same flags in both
//! files. Only the picture differs.
//!
//! The forest's numbers come first and are the ones `W2Tileset::convert` gives it alone, so a
//! forest map is the same file as before. The swamp's follow.
//!
//! Partners:
//! - fog, walls, rubble, roads and trees pair up by their place in the tile tables (the same wall
//!   piece, the same road piece, the same row of the tree table);
//! - ordinary terrain by the list in `forest_swamp_pairs.tsv`.

use crate::tiletables::TileRole;
use crate::w2tileset::{TileClass, W2Tileset, GROUPS, GROUP_BYTES, SLOTS};
use crate::{Error, Result};

pub const FOREST: usize = 0;
pub const SWAMP: usize = 1;

/// The pairs of ordinary terrain: see the head of the file itself.
const PAIRS: &str = include_str!("forest_swamp_pairs.tsv");

/// The ground most of a forest map and most of a swamp map is made of, and their open water. A
/// terrain tile the list does not name is drawn as one of these.
const USUAL_GROUND: [usize; 2] = [109, 103];
const USUAL_WATER: [usize; 2] = [164, 213];

/// The listed partner of an ordinary terrain tile of `which` (`FOREST` or `SWAMP`).
pub fn listed_partner(which: usize, tile: usize) -> Option<usize> {
    let mark = if which == FOREST { "f" } else { "s" };
    PAIRS.lines().filter(|l| !l.starts_with('#')).find_map(|l| {
        let mut parts = l.split('\t');
        (parts.next()? == mark && parts.next()?.parse::<usize>().ok()? == tile).then(|| parts.next()?.parse().ok()).flatten()
    })
}

/// What `SharedIds::build` needs to know of one tileset.
pub struct Side<'a> {
    pub classes: &'a [TileClass],
    pub roles: &'a [TileRole],
}

/// One map tile number.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Slot {
    /// `group * 16 + slot`, as a map holds it.
    pub id: u16,
    pub class: TileClass,
    /// The Warcraft I tile each tileset draws for it: `[forest's, swamp's]`.
    pub draws: [usize; 2],
}

pub struct SharedIds {
    /// For each tileset, for each of its tiles, the map tile number.
    pub ids: [Vec<u16>; 2],
    /// Every number, in order.
    pub slots: Vec<Slot>,
    pub groups_used: usize,
}

/// The tables a tile can belong to. Tiles of one table pair up by their place in it.
fn table_of(role: TileRole) -> Option<u8> {
    match role {
        TileRole::Fog => Some(0),
        TileRole::Wall { .. } => Some(1),
        TileRole::Rubble => Some(2),
        TileRole::Road => Some(3),
        TileRole::Tree { .. } => Some(4),
        TileRole::Terrain => None,
    }
}

/// Whether a cell of this class is written as rock (`TileClass::action`): the game then takes
/// its megatile for a row of the rock table.
fn rock(class: TileClass) -> bool {
    matches!(class, TileClass::Blocked | TileClass::Wall | TileClass::Other(_))
}

impl SharedIds {
    pub fn build(sides: [Side; 2]) -> Result<SharedIds> {
        for side in &sides {
            if side.classes.len() != side.roles.len() {
                return Err(Error::OutOfRange { what: "tile classes", value: side.classes.len(), limit: side.roles.len() + 1 });
            }
        }
        let mut ids = [vec![0u16; sides[FOREST].classes.len()], vec![0u16; sides[SWAMP].classes.len()]];
        let mut slots = Vec::new();
        let mut group = 1;
        for which in [FOREST, SWAMP] {
            let (own, other) = (&sides[which], &sides[1 - which]);
            // the same order `W2Tileset::convert` uses: tiles of one class together, sixteen to a group
            let mut order: Vec<usize> = (0..own.classes.len()).collect();
            order.sort_by_key(|&t| (own.classes[t], t));
            let mut i = 0;
            while i < order.len() {
                let class = own.classes[order[i]];
                let run = order[i..].iter().take_while(|&&t| own.classes[t] == class).take(SLOTS).count();
                if group >= GROUPS {
                    return Err(Error::OutOfRange { what: "tile group", value: group, limit: GROUPS });
                }
                for (slot, &t) in order[i..i + run].iter().enumerate() {
                    let id = (group * SLOTS + slot) as u16;
                    let partner = partner(which, t, own, other)?;
                    let mut draws = [t; 2];
                    draws[1 - which] = partner;
                    ids[which][t] = id;
                    slots.push(Slot { id, class, draws });
                }
                i += run;
                group += 1;
            }
        }
        Ok(SharedIds { ids, slots, groups_used: group - 1 })
    }
}

/// The tile of `other` that is drawn for tile `t` of `own`.
fn partner(which: usize, t: usize, own: &Side, other: &Side) -> Result<usize> {
    let class = own.classes[t];
    let usual = |water: bool| {
        let tile = if water { USUAL_WATER[1 - which] } else { USUAL_GROUND[1 - which] };
        if tile < other.classes.len() { tile } else { 0 }
    };
    let found = match table_of(own.roles[t]) {
        // the same place in the same table; a table that is shorter on the other side ends on its last row
        Some(table) => {
            let place = (0..t).filter(|&e| table_of(own.roles[e]) == Some(table)).count();
            let theirs: Vec<usize> = (0..other.roles.len()).filter(|&e| table_of(other.roles[e]) == Some(table)).collect();
            theirs.get(place).or(theirs.last()).copied().unwrap_or_else(|| usual(false))
        }
        None => listed_partner(which, t)
            .filter(|&p| p < other.classes.len() && table_of(other.roles[p]).is_none())
            .unwrap_or_else(|| usual(class == TileClass::Water)),
    };
    // A cell written as forest or as rock promises the game a megatile inside the tree rows or
    // the rock rows (`W2Tileset::convert`). The partner has to keep that promise in its own files.
    let keeps = |p: usize| match class {
        TileClass::Tree => other.classes[p] == TileClass::Tree,
        c if rock(c) => rock(other.classes[p]),
        _ => true,
    };
    if keeps(found) {
        return Ok(found);
    }
    (0..other.classes.len()).find(|&p| keeps(p)).ok_or_else(|| {
        Error::Layout(format!("tile {t} is {} and the other tileset has no tile of that kind to stand for it", class.label()))
    })
}

impl W2Tileset {
    /// Gives this tileset the shared numbers: `which` says whether it is the forest or the swamp.
    /// Its group file is written anew (every number of both tilesets, each leading to the megatile
    /// of the tile this tileset draws for it) and `tile_ids` become the shared ones. Megatiles,
    /// mini tiles, palette and tables stay as `convert` made them, so the picture sheets, whose
    /// frames go by megatile, are not touched.
    pub fn share(&mut self, shared: &SharedIds, which: usize) -> Result<()> {
        if shared.ids[which].len() != self.megatile_of.len() {
            return Err(Error::OutOfRange { what: "shared tile numbers", value: shared.ids[which].len(), limit: self.megatile_of.len() + 1 });
        }
        let mut cv4 = vec![0u8; GROUPS * GROUP_BYTES];
        for slot in &shared.slots {
            let (group, place) = (slot.id as usize / SLOTS, slot.id as usize % SLOTS);
            let tile = slot.draws[which];
            let mega = *self.megatile_of.get(tile).ok_or(Error::OutOfRange { what: "shared tile", value: tile, limit: self.megatile_of.len() })?;
            let at = group * GROUP_BYTES;
            cv4[at + place * 2..at + place * 2 + 2].copy_from_slice(&(mega as u16).to_le_bytes());
            let (kind, flags) = slot.class.cv4();
            cv4[at + SLOTS * 2..at + SLOTS * 2 + 8].fill(kind);
            cv4[at + SLOTS * 2 + 8..at + GROUP_BYTES].copy_from_slice(&flags.to_le_bytes());
        }
        self.cv4 = cv4;
        self.tile_ids = shared.ids[which].clone();
        self.groups_used = shared.groups_used;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A small tileset: ten fog tiles, `walls` standing walls, `rubble` rubble tiles, two roads,
    /// three trees and a stump, then the terrain classes given.
    fn side(walls: usize, rubble: usize, terrain: &[TileClass]) -> (Vec<TileClass>, Vec<TileRole>) {
        let mut roles = vec![TileRole::Fog; 10];
        roles.extend(vec![TileRole::Wall { standing: true }; walls]);
        roles.extend(vec![TileRole::Rubble; rubble]);
        roles.extend(vec![TileRole::Road; 2]);
        roles.extend(vec![TileRole::Tree { stump: false }; 3]);
        roles.push(TileRole::Tree { stump: true });
        let mut classes: Vec<TileClass> = roles
            .iter()
            .map(|r| match r {
                TileRole::Fog => TileClass::Fog,
                TileRole::Wall { .. } => TileClass::Wall,
                TileRole::Road => TileClass::Road,
                TileRole::Tree { stump: false } => TileClass::Tree,
                _ => TileClass::Open,
            })
            .collect();
        roles.extend(vec![TileRole::Terrain; terrain.len()]);
        classes.extend_from_slice(terrain);
        (classes, roles)
    }

    fn built() -> (SharedIds, [Vec<TileClass>; 2], [Vec<TileRole>; 2]) {
        let (fc, fr) = side(2, 1, &[TileClass::Open, TileClass::Water, TileClass::NoBuild]);
        let (sc, sr) = side(2, 2, &[TileClass::Water, TileClass::Open]);
        let shared = SharedIds::build([Side { classes: &fc, roles: &fr }, Side { classes: &sc, roles: &sr }]).unwrap();
        (shared, [fc, sc], [fr, sr])
    }

    #[test]
    fn every_tile_of_both_gets_a_number_of_its_own() {
        let (shared, classes, _) = built();
        let mut all: Vec<u16> = shared.ids.iter().flatten().copied().collect();
        assert_eq!(all.len(), classes[0].len() + classes[1].len());
        all.sort();
        all.dedup();
        assert_eq!(all.len(), classes[0].len() + classes[1].len(), "no number twice");
        assert!(all.iter().all(|id| *id >= SLOTS as u16), "group 0 stays empty");
        // a slot draws its own tile in its own tileset and keeps that tile's class
        for which in [FOREST, SWAMP] {
            for (t, id) in shared.ids[which].iter().enumerate() {
                let slot = shared.slots.iter().find(|s| s.id == *id).unwrap();
                assert_eq!((slot.draws[which], slot.class), (t, classes[which][t]));
            }
        }
    }

    #[test]
    fn the_forest_keeps_the_numbers_it_has_alone() {
        let (shared, classes, _) = built();
        // what `W2Tileset::convert` does: classes in order, sixteen to a group, from group 1
        let mut order: Vec<usize> = (0..classes[0].len()).collect();
        order.sort_by_key(|&t| (classes[0][t], t));
        let (mut group, mut place, mut last) = (1, 0, classes[0][order[0]]);
        for t in order {
            if classes[0][t] != last || place == SLOTS {
                (group, place, last) = (group + 1, 0, classes[0][t]);
            }
            assert_eq!(shared.ids[FOREST][t] as usize, group * SLOTS + place, "tile {t}");
            place += 1;
        }
        assert!(shared.ids[SWAMP].iter().all(|id| *id as usize >= (group + 1) * SLOTS), "the swamp's follow");
    }

    #[test]
    fn table_tiles_pair_by_their_place() {
        let (shared, _, roles) = built();
        let draws = |which: usize, t: usize| shared.slots.iter().find(|s| s.id == shared.ids[which][t]).unwrap().draws[1 - which];
        // the swamp has one rubble tile more, so its roads and trees sit one higher
        let first = |which: usize, role: TileRole| roles[which].iter().position(|r| *r == role).unwrap();
        for role in [TileRole::Road, TileRole::Tree { stump: false }, TileRole::Tree { stump: true }, TileRole::Wall { standing: true }] {
            assert_eq!(draws(FOREST, first(FOREST, role)), first(SWAMP, role));
            assert_eq!(draws(SWAMP, first(SWAMP, role)), first(FOREST, role));
        }
        // the swamp's second rubble tile has no place in the forest's table: its last row stands in
        let rubble: Vec<usize> = (0..roles[SWAMP].len()).filter(|&t| roles[SWAMP][t] == TileRole::Rubble).collect();
        assert_eq!(draws(SWAMP, rubble[1]), first(FOREST, TileRole::Rubble));
    }

    #[test]
    fn a_tree_is_a_tree_and_rock_is_rock_on_both_sides() {
        let (fc, fr) = side(2, 1, &[TileClass::Blocked, TileClass::Open]);
        let (sc, sr) = side(2, 1, &[TileClass::Open]);
        let shared = SharedIds::build([Side { classes: &fc, roles: &fr }, Side { classes: &sc, roles: &sr }]).unwrap();
        for slot in &shared.slots {
            let (f, s) = (fc[slot.draws[FOREST]], sc[slot.draws[SWAMP]]);
            assert_eq!(f == TileClass::Tree, s == TileClass::Tree, "{slot:?}");
            if rock(slot.class) {
                assert!(rock(f) && rock(s), "{slot:?}");
            }
        }
    }

    #[test]
    fn the_list_names_real_pairs() {
        let lines: Vec<Vec<&str>> = PAIRS.lines().filter(|l| !l.starts_with('#')).map(|l| l.split('\t').collect()).collect();
        assert!(lines.len() > 300);
        for l in &lines {
            assert_eq!(l.len(), 4, "{l:?}");
            assert!(l[0] == "f" || l[0] == "s", "{l:?}");
            assert!(l[1].parse::<usize>().is_ok() && l[2].parse::<usize>().is_ok(), "{l:?}");
            assert!(["plain", "shape", "bridge"].contains(&l[3]), "{l:?}");
        }
        // the usual ground of each is the other's, and open water is open water
        assert_eq!(listed_partner(FOREST, USUAL_GROUND[FOREST]), Some(USUAL_GROUND[SWAMP]));
        assert_eq!(listed_partner(SWAMP, USUAL_GROUND[SWAMP]), Some(USUAL_GROUND[FOREST]));
        assert_eq!(listed_partner(FOREST, USUAL_WATER[FOREST]), Some(USUAL_WATER[SWAMP]));
        assert_eq!(listed_partner(SWAMP, USUAL_WATER[SWAMP]), Some(USUAL_WATER[FOREST]));
        assert_eq!(listed_partner(FOREST, 5), None, "table tiles are not listed");
    }

    #[test]
    fn a_tileset_too_large_for_the_groups_is_refused() {
        let terrain = vec![TileClass::Open; GROUPS * SLOTS];
        let (fc, fr) = side(2, 1, &terrain);
        let (sc, sr) = side(2, 1, &[TileClass::Open]);
        assert!(SharedIds::build([Side { classes: &fc, roles: &fr }, Side { classes: &sc, roles: &sr }]).is_err());
    }
}
