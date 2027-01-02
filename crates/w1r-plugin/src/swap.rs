//! Handing the game Warcraft I's unit pictures on the port's maps in single player (since 0.3.0).
//!
//! Decided by Maxx444 on 2026-12-06 ("route A"): the game is handed changed copies of its own
//! sheets of units, in which Warcraft I's units sit under the Warcraft II units' frame names.
//! The copies are built ahead of time by the port's tool (`w1r-port unit-sheets`) on the
//! player's own computer, into the plugin's data folder (`data\units`), with a `built.txt` that
//! says which of the game's files they were built from. Nothing is converted while the game
//! runs: this module only decides, for each map that loads, whether the copies are handed over,
//! and tells the hooks in `reads.rs` which path to pass on in place of which.
//!
//! The copies are handed over only when everything is known to be right:
//!
//! - the plugin's switch on the options screen is on;
//! - the map that is loading is one of the port's (`W1 ....pud`), a saved game's as well (since 0.21.0);
//! - the game says no other machine is in the match;
//! - the built files are all there, and the game's own sheets still have the sizes written
//!   down in `built.txt` (a game update changes them, and then the sheets must be built again).
//!
//! Since 0.3.2 the built files come in lots (`Lot`): each side's sheets of units, and the
//! units' card pictures (the game's four `Portrait` sheets). The last point is judged lot by
//! lot, so a copy of the game whose portrait sheets were replaced by hand still gets the units.
//!
//! Since 0.3.3 a lot may be a terrain's classic sheet (`Art/hd/classic/classic_<era>.png`, with
//! its description where a frame changed size), which the game reads through `TextureFileRead`.
//! Such a lot is built from the classic sheet of one game folder, so in another whose sheet
//! differs it is left out like any lot whose sizes do not match.
//!
//! Since 0.4.0 a lot may be a terrain (`terrain` in `built.txt`): the files of one of Warcraft
//! II's four tilesets, built for one kind of map (`MapKind`). The game shows a map in the
//! tileset chosen on the setup screen, and asks for that tileset's files; the plugin hands over
//! the lot built for the kind of map that is loading. So an outdoor map shows Warcraft I's
//! forest under Forest, its swamp under Swamp, and the forest in Warcraft II's colours under
//! Winter and Wasteland, and a dungeon map shows the dungeon whatever was chosen (Maxx444,
//! 2026-12-07). The classic sheet of each tileset is part of its terrain lot now.
//!
//! The game asks for a tileset's three tables (`n?_wall.bin`, `n?_tree.bin`, `n?_rock.bin`)
//! before it begins to load the map (seen in the lists of file reads: after `upgrades.dat`,
//! before `GameMapInit`). So the terrain is decided when the wall table is asked for
//! (`terrain_begins`), from the map's path, which the game holds by then; the units are decided
//! when the map begins to load, as before.
//!
//! Since 0.21.0 a saved game is decided like a new match. The game takes the map's number and path out
//! of the saved game before anything else of it (its `004AA9F0`), so they are the saved game's own when the
//! tables are asked for, whatever was played before. Until then a saved game had the port's three tables with
//! Warcraft II's pictures: the wrong tiles everywhere (seq 495).
//!
//! Since 0.4.1 a lot's files are kept in step while a map loads (`Turns`). On 2026-12-09 the
//! game, short of memory, did not take the built big sheet of a side's units and got its own
//! picture, while the sheet's description and masks were the built ones: Warcraft I's frames
//! cut out of Warcraft II's picture. Now a lot's pictures are loaded one after another; once
//! the game has not taken one, whatever is asked for of that lot afterwards is the game's own;
//! and a picture's description always follows its picture. So a lot that fails shows Warcraft
//! II's pictures whole. What was handed over before the failing picture stays handed over.
//!
//! Anything unknown counts as a no, and then the game gets its own files as always. The game's
//! files on disk are never touched, and the next map that loads is decided afresh, so there is
//! nothing to undo.

use core::sync::atomic::{AtomicBool, AtomicU32, AtomicU8, AtomicUsize, Ordering};
use std::ffi::CString;
use std::path::Path;
use std::sync::{Arc, Condvar, Mutex};
use std::time::{Duration, Instant};

/// The file the port's tool writes last, beside the sheets it built.
pub const STAMP: &str = "built.txt";
/// Where the game keeps its sheets of units, as the end of a path in the form of `normal`.
#[cfg(test)]
const IN_GAME: &str = "art/hd/unit/";

/// The kind of map, which says whose terrain it is shown in: a forest or swamp map (the two
/// share one set of map tile numbers), or a dungeon.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MapKind {
    Outdoor,
    Dungeon,
}

impl MapKind {
    /// As `built.txt` names it.
    pub fn named(name: &str) -> Option<MapKind> {
        match name {
            "outdoor" => Some(MapKind::Outdoor),
            "dungeon" => Some(MapKind::Dungeon),
            _ => None,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            MapKind::Outdoor => "outdoor",
            MapKind::Dungeon => "dungeon",
        }
    }

    /// From the start of a map file of the port's. The converter writes the Warcraft II
    /// tileset a map was made for into its `ERA ` section: 2 (the Wasteland) for a dungeon, 0
    /// (Forest) or 3 (Swamp) for a forest or swamp level.
    pub fn of_map(start: &[u8]) -> Result<MapKind, &'static str> {
        let mut at = 0;
        while let Some(head) = start.get(at..at + 8) {
            let length = u32::from_le_bytes([head[4], head[5], head[6], head[7]]) as usize;
            if &head[..4] == b"ERA " || &head[..4] == b"ERAX" {
                return match start.get(at + 8..at + 10) {
                    Some([0, 0]) | Some([3, 0]) => Ok(MapKind::Outdoor),
                    Some([2, 0]) => Ok(MapKind::Dungeon),
                    Some(_) => Err("the map names a tileset the port does not write"),
                    None => Err("the map file ends in its tileset section"),
                };
            }
            at = length.checked_add(8).and_then(|whole| at.checked_add(whole)).ok_or("the map file's sections do not add up")?;
        }
        Err("the map file has no tileset section near its start")
    }
}

/// One file of the game's and the built file handed over in its place.
#[derive(Debug)]
pub struct File {
    /// The end of the game's path for it: `art/hd/unit/units_orc_common_sprites.json`.
    pub game: String,
    /// The built file's whole path, as the game's routines take one.
    pub ours: CString,
    /// For a terrain's file: the kind of map it is handed over on. Nothing for the sheets of
    /// units and the like, which are the same on every map of the port's.
    pub kind: Option<MapKind>,
    /// The lot it belongs to, counted along `Table::lots`.
    pub lot: usize,
    /// For a picture's description (`.json`): the picture it describes, where that is a file
    /// of the same lot, counted along `Table::files`.
    pub sheet: Option<usize>,
}

/// The built files that are ready to be handed over.
#[derive(Debug, Default)]
pub struct Table {
    pub files: Vec<File>,
    /// What was built and is ready, for the log: `orc: grunt`, `portraits: Raider`.
    pub units: Vec<String>,
    /// The lots that are built but left out, each with the reason.
    pub left: Vec<String>,
    /// The terrains that are ready: the kind of map and the Warcraft II tileset.
    pub terrain: Vec<(MapKind, String)>,
    /// The lots that are ready, each by a short name for the log: `orc`, `human forest
    /// buildings`, `terrain of dungeon maps under swamp`.
    pub lots: Vec<String>,
}

/// A path as the game asks for it, made comparable: up to its first zero byte, lower case,
/// every backslash a slash.
pub fn normal(path: &[u8]) -> String {
    path.iter().take_while(|&&b| b != 0).map(|&b| if b == b'\\' { '/' } else { b.to_ascii_lowercase() as char }).collect()
}

/// The game's folder where the game calls it one thing and it is really called another: it was
/// started through a link to the folder (since 0.3.1).
///
/// The loader gets the big sheets of units ready ahead of time and knows them by the folder's
/// real name; the game asks by the name it was started under. Where the two differ the loader
/// does not see that the game asks for what it has ready: the sheet is loaded a second time and
/// the first copy stays in memory (seen on 2026-12-06: 1610 MB of pictures in a loading that
/// takes 1157 MB otherwise). So the plugin asks by the real name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Spelling {
    /// As the game spells it, made comparable (`normal`), with no slash at its end.
    asked: String,
    /// As it is really called, with no slash at its end.
    real: Vec<u8>,
}

/// The sheets the loader gets ready ahead of a loading: it starts two pictures early (its log:
/// "starting 2 slow images early"), and at the top of its list of slow ones are the two big
/// sheets of units, about 245 MB each (seen on 2026-12-12).
const GOT_READY_EARLY: [&str; 2] = ["art/hd/unit/units_orc_common_sprites.png", "art/hd/unit/units_human_common_sprites.png"];

/// Whether the loader may have got this picture of the game's ready ahead of time. Only these
/// are worth asking for under both names of a linked folder: each asking too many loads a
/// picture for nothing.
pub fn got_ready_early(asked: &[u8]) -> bool {
    let asked = normal(asked);
    GOT_READY_EARLY.iter().any(|sheet| asked.strip_suffix(sheet).is_some_and(|folder| folder.is_empty() || folder.ends_with('/')))
}

impl Spelling {
    /// From the folder as the game was started and the folder's real name. Nothing where they
    /// are the same, or where the real name could not be passed to the game as it is.
    pub fn new(started: &str, real: &str) -> Option<Spelling> {
        let (started, real) = (started.trim_end_matches(['\\', '/']), real.trim_end_matches(['\\', '/']));
        let same = normal(started.as_bytes()) == normal(real.as_bytes());
        let plain = !real.is_empty() && real.bytes().all(|b| (0x20..0x7F).contains(&b));
        (!same && plain && !started.is_empty()).then(|| Spelling { asked: normal(started.as_bytes()), real: real.as_bytes().to_vec() })
    }

    /// A path the game asks for, by the folder's real name; nothing for a path that is not in
    /// the game's folder.
    pub fn of(&self, asked: &[u8]) -> Option<CString> {
        let asked = &asked[..asked.iter().position(|&b| b == 0).unwrap_or(asked.len())];
        let n = self.asked.len();
        if asked.len() <= n || !matches!(asked[n], b'\\' | b'/') || normal(&asked[..n]) != self.asked {
            return None;
        }
        CString::new([&self.real[..], &asked[n..]].concat()).ok()
    }

    /// For the log.
    pub fn line(&self) -> String {
        format!(
            "pictures: the game was started through a link ({}); the plugin asks for the game's pictures by the folder's real name ({}), so that what the loader got ready ahead of time is used and not loaded twice",
            self.asked,
            String::from_utf8_lossy(&self.real)
        )
    }
}

impl Table {
    /// The built file for a path the game asks for, if it is one of the files in the table. The
    /// game asks for a sheet's description by the end of its path and for the picture by the
    /// whole of it, so the end is what counts, from a whole folder name on.
    ///
    /// `units`: the sheets of units are being handed over. `terrain`: the kind of map whose
    /// terrain is being handed over, if any.
    pub fn find(&self, asked: &str, units: bool, terrain: Option<MapKind>) -> Option<usize> {
        self.files.iter().position(|file| {
            let wanted = match file.kind {
                None => units,
                Some(kind) => terrain == Some(kind),
            };
            wanted && asked.ends_with(&file.game) && (asked.len() == file.game.len() || asked.as_bytes()[asked.len() - file.game.len() - 1] == b'/')
        })
    }

    /// What is ready of the terrain, for the log: `outdoor maps under forest, swamp; dungeon maps under forest`.
    pub fn terrain_line(&self) -> String {
        let of = |kind: MapKind| -> Option<String> {
            let places: Vec<&str> = self.terrain.iter().filter(|(k, _)| *k == kind).map(|(_, place)| place.as_str()).collect();
            (!places.is_empty()).then(|| format!("{} maps under {}", kind.name(), places.join(", ")))
        };
        [of(MapKind::Outdoor), of(MapKind::Dungeon)].into_iter().flatten().collect::<Vec<_>>().join("; ")
    }

    pub fn has_terrain(&self, kind: MapKind) -> bool {
        self.terrain.iter().any(|(k, _)| *k == kind)
    }

    /// Finds for each description (`.json`) the picture it describes among its lot's files.
    fn link_sheets(&mut self) {
        for index in 0..self.files.len() {
            let file = &self.files[index];
            let sheet = file.game.strip_suffix(".json").and_then(|stem| {
                let picture = format!("{stem}.png");
                self.files.iter().position(|other| other.lot == file.lot && other.game == picture)
            });
            self.files[index].sheet = sheet;
        }
    }
}

/// How the handing over went, file by file, since the terrain or the map began to load, and
/// what follows from it for the files still to come (since 0.4.1).
#[derive(Debug, Default)]
pub struct Turns {
    /// By file: 0 not handed over, `TAKEN`, `NOT_TAKEN`.
    went: Vec<u8>,
    /// By lot: the game did not take one of its files, so the rest of it is the game's own.
    spoiled: Vec<bool>,
    /// By lot: one of its pictures is being loaded.
    loading: Vec<bool>,
}

const TAKEN: u8 = 1;
const NOT_TAKEN: u8 = 2;
/// The longest a file waits for a picture of its lot that is being loaded. A big sheet takes
/// about a second and a half; a loading of 2026-12-09 that was short of memory stalled 21 s.
const MOST_WAIT: Duration = Duration::from_secs(30);

/// What to do about one file of the table that the game asks for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Turn {
    /// Hand the built file over.
    Hand,
    /// Leave the game its own.
    Keep,
    /// A picture of its lot is being loaded: wait for how that goes.
    Wait,
}

impl Turns {
    /// Begins afresh where the table is another one than last time.
    fn fit(&mut self, table: &Table) {
        if self.went.len() != table.files.len() || self.spoiled.len() != table.lots.len() {
            *self = Turns { went: vec![0; table.files.len()], spoiled: vec![false; table.lots.len()], loading: vec![false; table.lots.len()] };
        }
    }

    /// `patient`: wait for a picture of the lot that is being loaded.
    pub fn turn(&self, table: &Table, index: usize, patient: bool) -> Turn {
        let Some(file) = table.files.get(index) else { return Turn::Keep };
        if patient && self.loading.get(file.lot) == Some(&true) {
            return Turn::Wait;
        }
        // a description follows its picture; anything else follows its lot
        let keep = match file.sheet.and_then(|sheet| self.went.get(sheet)) {
            Some(&TAKEN) => false,
            Some(&NOT_TAKEN) => true,
            _ => self.spoiled.get(file.lot) != Some(&false),
        };
        if keep { Turn::Keep } else { Turn::Hand }
    }

    fn begin(&mut self, table: &Table, index: usize, picture: bool) {
        if let (true, Some(loading)) = (picture, table.files.get(index).and_then(|file| self.loading.get_mut(file.lot))) {
            *loading = true;
        }
    }

    /// `taken`: whether the game took the built file; nothing where that was never found out.
    fn end(&mut self, table: &Table, index: usize, taken: Option<bool>, picture: bool) {
        let Some(file) = table.files.get(index) else { return };
        if let (Some(taken), Some(went)) = (taken, self.went.get_mut(index)) {
            *went = if taken { TAKEN } else { NOT_TAKEN };
        }
        if let (Some(false), Some(spoiled)) = (taken, self.spoiled.get_mut(file.lot)) {
            *spoiled = true;
        }
        if let (true, Some(loading)) = (picture, self.loading.get_mut(file.lot)) {
            *loading = false;
        }
    }

    /// The lots of which the game did not take a file, by their short names.
    fn spoiled_lots(&self, table: &Table) -> Vec<String> {
        table.lots.iter().zip(&self.spoiled).filter(|(_, spoiled)| **spoiled).map(|(lot, _)| lot.clone()).collect()
    }
}

/// Decides one file's turn, waiting first for a picture of its lot that is being loaded, at
/// most `most` long (after that it goes on as if none were). Where the file is handed over and
/// is a picture, the lot counts as loading until `Turns::end`.
fn take_turn(turns: &Mutex<Turns>, turned: &Condvar, table: &Table, index: usize, picture: bool, most: Duration) -> bool {
    let began = Instant::now();
    let mut held = turns.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    loop {
        held.fit(table);
        let left = most.checked_sub(began.elapsed()).filter(|left| !left.is_zero());
        match held.turn(table, index, left.is_some()) {
            Turn::Hand => {
                held.begin(table, index, picture);
                return true;
            }
            Turn::Keep => return false,
            Turn::Wait => {
                let left = left.unwrap_or(Duration::ZERO);
                held = turned.wait_timeout(held, left).map(|(held, _)| held).unwrap_or_else(|poisoned| poisoned.into_inner().0);
            }
        }
    }
}

/// Whether a path the game asks for, made comparable (`normal`), is a tileset's wall table:
/// the first file of a tileset the game asks for when a match is about to load.
pub fn is_wall_table(asked: &str) -> bool {
    asked.ends_with("_wall.bin") && (asked.starts_with("art/bgs/") || asked.contains("/art/bgs/"))
}

/// One lot of built files that belong together: a side's sheets of units, or the units' card
/// pictures. A lot is handed over whole or not at all, since a description of one sheet with
/// the picture of another would be worse than neither.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Lot {
    /// For the log: `orc: grunt, peon`, `portraits: Raider, Spearman`.
    pub label: String,
    /// The game's files the lot was built from, each with its size in bytes.
    pub stock: Vec<(String, u64)>,
    /// For a terrain: the kind of map, the Warcraft II tileset, and the folder its built files
    /// are in, beside the other built files.
    pub terrain: Option<(MapKind, String, String)>,
}

/// What `built.txt` says: the lots, in the order they were written. A lot is its `stock` lines
/// and the line that closes it (`units` with a side and its units, or `portraits`).
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Stamp {
    pub lots: Vec<Lot>,
}

pub fn read_stamp(text: &str) -> Stamp {
    let mut stamp = Stamp::default();
    let mut stock = Vec::new();
    for line in text.lines() {
        let parts: Vec<&str> = line.split('\t').collect();
        let label = match parts.as_slice() {
            ["stock", name, bytes] => {
                if let Ok(bytes) = bytes.trim().parse() {
                    stock.push((name.to_string(), bytes));
                }
                continue;
            }
            ["units", side, keys] => format!("{side}: {}", keys.trim().replace(',', ", ")),
            ["portraits", names] => format!("portraits: {}", names.trim().replace(',', ", ")),
            ["terrain", kind, place, folder] => {
                let (place, folder) = (place.trim(), folder.trim());
                let label = format!("terrain of {kind} maps under {place}");
                // a kind this version does not know is a lot it cannot hand over: it is left out
                // by having no folder to look in (`lot_files`)
                let terrain = MapKind::named(kind).map(|kind| (kind, place.to_string(), folder.to_string()));
                stamp.lots.push(Lot { label, stock: std::mem::take(&mut stock), terrain: Some(terrain.unwrap_or((MapKind::Outdoor, String::new(), String::new()))) });
                continue;
            }
            _ => continue,
        };
        stamp.lots.push(Lot { label, stock: std::mem::take(&mut stock), terrain: None });
    }
    if !stock.is_empty() {
        // files with no line after them that says what they are: a lot all the same
        stamp.lots.push(Lot { label: "unnamed files".to_string(), stock, terrain: None });
    }
    stamp
}

/// Whether a name from `built.txt` is a plain file name and nothing that leads elsewhere.
fn plain_name(name: &str) -> bool {
    !name.is_empty() && name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'.' || b == b'-') && !name.contains("..")
}

/// A file of the game's as `built.txt` names it: a plain name is a sheet of units
/// (`Art\hd\unit`); a path with forward strokes is a file under the game's data folder
/// (`Art/hd/HUD/Portrait-face.png`). Gives the file's path under the data folder, in parts, or
/// nothing for a name that could lead anywhere else.
fn in_data(name: &str) -> Option<Vec<&str>> {
    let parts: Vec<&str> = if name.contains('/') { name.split('/').collect() } else { vec!["Art", "hd", "unit", name] };
    (parts.len() <= 6 && parts.iter().all(|part| plain_name(part))).then_some(parts)
}

/// The name a built file has in the folder of built files: the game's name for it with every
/// stroke an underline, so that all built files lie side by side, and so that a built file's
/// own path never ends the way the game's does. The port's tool names them the same way.
fn built_name(name: &str) -> String {
    name.replace('/', "_")
}

/// One lot's files, checked: the game's own are the ones the lot was built from, and the built
/// ones are there. Gives the files to hand over, or why the lot is left out.
fn lot_files(lot: &Lot, ours: &Path, game_data: &Path, number: usize) -> Result<Vec<File>, String> {
    if lot.stock.is_empty() {
        return Err(format!("{STAMP} names no file of the game's for it"));
    }
    // a terrain's files are in a folder of their own, since every tileset is built more than once
    let (kind, ours) = match &lot.terrain {
        None => (None, ours.to_path_buf()),
        Some((kind, _, folder)) if plain_name(folder) => (Some(*kind), ours.join(folder)),
        Some(_) => return Err(format!("{STAMP} describes a terrain this version does not take")),
    };
    let ours = ours.as_path();
    let mut files = Vec::new();
    for (name, bytes) in &lot.stock {
        let parts = in_data(name).ok_or_else(|| format!("{STAMP} names a file this version does not take: {name}"))?;
        let game = parts.iter().fold(game_data.to_path_buf(), |path, part| path.join(part));
        match std::fs::metadata(&game) {
            Ok(found) if found.len() == *bytes => {}
            Ok(_) => return Err(format!("the game's {name} is not the file it was built from (the game has changed, or the file was replaced): build the sheets again from this game")),
            Err(_) => return Err(format!("the game's {name} was not found beside the game")),
        }
        let built = ours.join(built_name(name));
        if !std::fs::metadata(&built).is_ok_and(|found| found.is_file() && found.len() > 0) {
            return Err(format!("the built {name} is missing: build the sheets again"));
        }
        // the game's routines take a path in the computer's own 8-bit letters; plain ones are
        // the same in every such set, and anything else is not risked
        let path = built.to_str().filter(|path| path.is_ascii()).ok_or_else(|| "the plugin's folder has letters in its path that this version cannot hand to the game".to_string())?;
        let ours = CString::new(path).map_err(|_| "the plugin's folder has a path that cannot be handed to the game".to_string())?;
        files.push(File { game: parts.join("/").to_ascii_lowercase(), ours, kind, lot: number, sheet: None });
    }
    Ok(files)
}

/// Looks at the built files in `ours` and at the game's own files under its data folder, and
/// gives the table of what can be handed over, or the reason nothing can. Each lot is taken or
/// left out by itself (`Table::left` says which were left out, and why).
pub fn prepare(ours: &Path, game_data: &Path) -> Result<Table, String> {
    let text = std::fs::read_to_string(ours.join(STAMP)).map_err(|_| "no sheets have been built yet (w1r-port unit-sheets builds them)".to_string())?;
    let stamp = read_stamp(&text);
    if stamp.lots.is_empty() {
        return Err(format!("{STAMP} names no file of the game's"));
    }
    let mut table = Table::default();
    for lot in &stamp.lots {
        match lot_files(lot, ours, game_data, table.lots.len()) {
            Ok(files) => {
                table.files.extend(files);
                table.lots.push(lot.label.split(':').next().unwrap_or("files").to_string());
                match &lot.terrain {
                    Some((kind, place, _)) => table.terrain.push((*kind, place.clone())),
                    None => table.units.push(lot.label.clone()),
                }
            }
            Err(why) => table.left.push(format!("{}: {why}", lot.label.split(':').next().unwrap_or("files"))),
        }
    }
    if table.files.is_empty() {
        return Err(table.left.join("; "));
    }
    table.link_sheets();
    Ok(table)
}

/// Whether the built files are handed over for a map, and the line that says so in the log.
/// `ready` is the table's units, or why there is no table.
pub fn decision(enabled: bool, ready: Result<&[String], &str>, map: Option<&str>, networked: Option<bool>) -> (bool, String) {
    let no = |why: &str| (false, format!("units: the game's own pictures for this map ({why})"));
    match map {
        None => return no("the map's path could not be looked at"),
        Some(path) if !crate::logic::is_w1_map(path) => return no("not one of the port's maps"),
        Some(_) => {}
    }
    if !enabled {
        return no("the plugin's switch is off");
    }
    match networked {
        None => return no("could not tell whether other machines are in the match"),
        Some(true) => return no("multiplayer: there the art follows the loader's extensions"),
        Some(false) => {}
    }
    match ready {
        Err(why) => no(why),
        // the lots are named once, when the plugin looks at what is built (`set`)
        Ok(units) => (true, format!("units: Warcraft I's pictures are handed over for this map (built lots: {})", units.len())),
    }
}

/// Whether a map's terrain is handed over, and the line that says so in the log. `kind` is the
/// kind of map, or why it could not be told; `ready` says whether a terrain is built for a kind.
pub fn terrain_decision(enabled: bool, ready: Option<&dyn Fn(MapKind) -> bool>, map: Option<&str>, networked: Option<bool>, kind: Result<MapKind, &str>) -> (Option<MapKind>, String) {
    let no = |why: &str| (None, format!("terrain: the game's own for this map ({why})"));
    match map {
        None => return no("the map's path could not be looked at"),
        Some(path) if !crate::logic::is_w1_map(path) => return no("not one of the port's maps"),
        Some(_) => {}
    }
    if !enabled {
        return no("the plugin's switch is off");
    }
    match networked {
        None => return no("could not tell whether other machines are in the match"),
        Some(true) => return no("multiplayer: there the art follows the loader's extensions"),
        Some(false) => {}
    }
    let Some(ready) = ready else { return no("no terrain has been built (w1r-port unit-sheets builds it)") };
    match kind {
        Err(why) => no(why),
        Ok(kind) if !ready(kind) => no(&format!("no terrain is ready for {} maps", kind.name())),
        Ok(MapKind::Dungeon) => (Some(MapKind::Dungeon), "terrain: Warcraft I's dungeon is handed over, whatever tileset was chosen (a dungeon map)".to_string()),
        Ok(MapKind::Outdoor) => (
            Some(MapKind::Outdoor),
            "terrain: Warcraft I's is handed over for the tileset chosen: forest under Forest, swamp under Swamp, the forest in Warcraft II's colours under Winter and Wasteland (a forest or swamp map)".to_string(),
        ),
    }
}

/// The kind of a map of the port's, from the start of its file. A path with letters the
/// plugin cannot be sure of is not opened.
fn kind_of_file(path: &str) -> Result<MapKind, &'static str> {
    use std::io::Read;
    if !path.is_ascii() || path.contains('?') {
        return Err("the map's path has letters the plugin cannot follow");
    }
    let mut start = [0u8; 1024];
    let mut file = std::fs::File::open(path).map_err(|_| "the map file could not be opened")?;
    let mut filled = 0;
    while filled < start.len() {
        match file.read(&mut start[filled..]) {
            Ok(0) => break,
            Ok(read) => filled += read,
            Err(_) => return Err("the map file could not be read"),
        }
    }
    MapKind::of_map(&start[..filled])
}

static TABLE: Mutex<Option<Arc<Table>>> = Mutex::new(None);
static WHY_NOT: Mutex<String> = Mutex::new(String::new());
static LAST: Mutex<Option<String>> = Mutex::new(None);
/// What was decided about the terrain when a tileset's wall table was last asked for, and the
/// map it was decided for.
static LAST_TERRAIN: Mutex<Option<String>> = Mutex::new(None);
static TERRAIN_MAP: Mutex<Option<String>> = Mutex::new(None);
static ENABLED: AtomicBool = AtomicBool::new(false);
static ACTIVE: AtomicBool = AtomicBool::new(false);
/// A match on one of the port's maps is loading or played, in single player, with the plugin on.
static PORT_MATCH: AtomicBool = AtomicBool::new(false);
/// The kind of map whose terrain is being handed over: 0 none, 1 outdoor, 2 dungeon.
static TERRAIN: AtomicU8 = AtomicU8::new(0);
/// The map that began to load last is a saved game's.
static SAVED: AtomicBool = AtomicBool::new(false);
/// The terrain was decided since a map last began to load.
static TERRAIN_FRESH: AtomicBool = AtomicBool::new(false);
/// Where the game keeps whether other machines are in the match; 0 while not known.
static NETWORKED_AT: AtomicUsize = AtomicUsize::new(0);
static HANDED: AtomicU32 = AtomicU32::new(0);
static REFUSED: AtomicU32 = AtomicU32::new(0);
/// How many of the game's own pictures were taken and freed before a built one was loaded.
static GIVEN_BACK: AtomicU32 = AtomicU32::new(0);
/// How many of the game's own big sheets were taken under the link's name and freed, where the
/// game's own were wanted (since 0.4.3).
static SPARES: AtomicU32 = AtomicU32::new(0);
/// How many files were left as the game's own because the game had not taken a picture of
/// their lot (since 0.4.1).
static KEPT: AtomicU32 = AtomicU32::new(0);
static TURNS: Mutex<Turns> = Mutex::new(Turns { went: Vec::new(), spoiled: Vec::new(), loading: Vec::new() });
static TURNED: Condvar = Condvar::new();

/// Begins the counting and the lots' turns afresh, for a new loading.
fn afresh() {
    HANDED.store(0, Ordering::Release);
    REFUSED.store(0, Ordering::Release);
    GIVEN_BACK.store(0, Ordering::Release);
    SPARES.store(0, Ordering::Release);
    KEPT.store(0, Ordering::Release);
    *lock(&TURNS) = Turns::default();
    // nothing is being loaded any more that a file could be waiting for
    TURNED.notify_all();
}

fn lock<T>(mutex: &'static Mutex<T>) -> std::sync::MutexGuard<'static, T> {
    mutex.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
}

/// Takes in what `prepare` found. Main thread, at loading and when the settings change.
/// Returns the line for the log.
pub fn set(found: Result<Table, String>, enabled: bool, networked_at: usize) -> String {
    ENABLED.store(enabled, Ordering::Release);
    NETWORKED_AT.store(networked_at, Ordering::Release);
    match found {
        Ok(table) => {
            let left = if table.left.is_empty() { String::new() } else { format!("; left out, so the game's own are used there: {}", table.left.join("; ")) };
            let terrain = if table.terrain.is_empty() { "; no terrain is built or ready, so the game's own is used".to_string() } else { format!("; terrain: {}", table.terrain_line()) };
            // what matters most first: a log line is cut off past a length, and the lots are many
            let line = format!(
                "units: built sheets are ready, {} files in {} lots{terrain}{left}{}; the lots of units: {}",
                table.files.len(),
                table.lots.len(),
                if enabled { "" } else { "; the plugin's switch is off" },
                table.units.join("; ")
            );
            *lock(&TABLE) = Some(Arc::new(table));
            afresh();
            lock(&WHY_NOT).clear();
            line
        }
        Err(why) => {
            *lock(&TABLE) = None;
            ACTIVE.store(false, Ordering::Release);
            TERRAIN.store(0, Ordering::Release);
            afresh();
            let line = format!("units: nothing to hand over: {why}");
            *lock(&WHY_NOT) = why;
            line
        }
    }
}

/// Whether the hooks are needed for handing files over at all.
pub fn wanted() -> bool {
    ENABLED.load(Ordering::Acquire) && lock(&TABLE).is_some()
}

/// Whether the sheets of units are being handed over for the map that is loaded or loading.
pub fn active() -> bool {
    ACTIVE.load(Ordering::Acquire)
}

/// Whether a match on one of the port's maps is loading or played, in single player: that is
/// where Warcraft I's sounds and names are (since 0.13.0). They need no built sheets.
pub fn port_match() -> bool {
    PORT_MATCH.load(Ordering::Acquire)
}

/// Whether this is a map of the port's with the switch on, in single player; a saved game's as well.
pub fn ours_to_rule(map: Option<&str>) -> bool {
    decision(ENABLED.load(Ordering::Acquire), Ok(&[]), map, networked_now()).0
}

/// Whether the match that is loading or played was loaded from a saved game.
pub fn saved_game() -> bool {
    SAVED.load(Ordering::Acquire)
}

pub fn single_player() -> bool {
    networked_now() == Some(false)
}

/// No match is played any more.
pub fn match_ends() {
    PORT_MATCH.store(false, Ordering::Release);
}

/// The kind of map whose terrain is being handed over, if any.
pub fn terrain() -> Option<MapKind> {
    match TERRAIN.load(Ordering::Acquire) {
        1 => Some(MapKind::Outdoor),
        2 => Some(MapKind::Dungeon),
        _ => None,
    }
}

/// Whether anything is being handed over.
pub fn any() -> bool {
    active() || terrain().is_some()
}

fn networked_now() -> Option<bool> {
    let at = NETWORKED_AT.load(Ordering::Acquire);
    // one byte is the answer, as at the start of a match (`look` in lib.rs)
    (at != 0).then(|| unsafe { core::ptr::read_volatile(at as *const u8) } != 0)
}

/// Decides the terrain for the match that is about to load. Called by the hook on the game's
/// file opening when a tileset's wall table is asked for, which is before the map begins to
/// load, on the game's thread: it calls nothing of the loader's, reads one byte of the game's
/// and the first kilobyte of the map file. Returns the line that says what was decided.
pub fn terrain_begins(map: Option<&[u8]>) -> String {
    let map = map.map(crate::record::path_text);
    let table = lock(&TABLE).clone();
    let ready = table.as_ref().filter(|table| !table.terrain.is_empty()).map(|table| {
        let table = table.clone();
        move |kind: MapKind| table.has_terrain(kind)
    });
    // the file is looked at only for a map of the port's
    let kind = match map.as_deref() {
        Some(path) if crate::logic::is_w1_map(path) => kind_of_file(path),
        _ => Err("not looked at"),
    };
    let (kind, line) = terrain_decision(ENABLED.load(Ordering::Acquire), ready.as_ref().map(|ready| ready as &dyn Fn(MapKind) -> bool), map.as_deref(), networked_now(), kind);
    TERRAIN.store(
        match kind {
            None => 0,
            Some(MapKind::Outdoor) => 1,
            Some(MapKind::Dungeon) => 2,
        },
        Ordering::Release,
    );
    TERRAIN_FRESH.store(true, Ordering::Release);
    afresh();
    *lock(&TERRAIN_MAP) = map;
    *lock(&LAST_TERRAIN) = Some(line.clone());
    line
}

/// What becomes of the terrain decided earlier when the map begins to load, and a line about
/// it where it changes: a map whose tables were asked for under another map's name gets the game's own
/// from here on.
fn terrain_at_map(map: Option<&str>) -> Option<String> {
    let fresh = TERRAIN_FRESH.swap(false, Ordering::AcqRel);
    let decided = terrain()?;
    let same_map = map.is_some() && lock(&TERRAIN_MAP).as_deref() == map;
    if same_map {
        return None;
    }
    TERRAIN.store(0, Ordering::Release);
    let line = format!(
        "terrain: the game's own from here on (its tables were asked for under another map's name){}",
        if fresh { format!("; the three tables of the tileset may already have been handed over as for {} maps", decided.name()) } else { String::new() }
    );
    *lock(&LAST_TERRAIN) = Some(line.clone());
    Some(line)
}

/// Decides for the map that begins to load. Called by the map-init hook, on the game's thread:
/// it calls nothing of the loader's and reads one byte of the game's. Returns the line that
/// says what was decided.
pub fn map_begins(map: Option<&[u8]>, saved_game: bool) -> String {
    SAVED.store(saved_game, Ordering::Release);
    let networked = networked_now();
    let map = map.map(crate::record::path_text);
    // the counts run from the wall table's asking where the terrain was decided then
    let counted = TERRAIN_FRESH.load(Ordering::Acquire);
    let terrain_changed = terrain_at_map(map.as_deref());
    let table = lock(&TABLE).clone();
    let why_not = lock(&WHY_NOT).clone();
    let ready = match &table {
        Some(table) => Ok(&table.units[..]),
        None => Err(why_not.as_str()),
    };
    let (yes, line) = decision(ENABLED.load(Ordering::Acquire), ready, map.as_deref(), networked);
    ACTIVE.store(yes, Ordering::Release);
    // the same questions, but for what is built
    PORT_MATCH.store(decision(ENABLED.load(Ordering::Acquire), Ok(&[]), map.as_deref(), networked).0, Ordering::Release);
    if !counted {
        afresh();
    }
    *lock(&LAST) = Some(line.clone());
    let terrain = terrain_changed.or_else(|| lock(&LAST_TERRAIN).clone()).unwrap_or_else(|| "terrain: the game's own for this map (no tileset's tables were asked for since the plugin began)".to_string());
    format!("{}{line}; {terrain}", if saved_game { "a saved game; " } else { "" })
}

/// A built file to pass on in place of what the game asked for. It keeps the table alive while
/// the game's routine reads the path, and its lot's other files waiting while it is a picture
/// being loaded: `went` says how it turned out, and lets them go on.
pub struct Ours {
    table: Arc<Table>,
    index: usize,
    picture: bool,
    told: bool,
}

impl Ours {
    pub fn path(&self) -> *const core::ffi::c_char {
        self.table.files[self.index].ours.as_ptr()
    }

    /// Counts the request by how it went: the game took the built file, or it did not and got
    /// its own after all. From then on the lot's other files follow (`Turns`).
    pub fn went(mut self, taken: bool) {
        self.told = true;
        if taken { &HANDED } else { &REFUSED }.fetch_add(1, Ordering::AcqRel);
        lock(&TURNS).end(&self.table, self.index, Some(taken), self.picture);
        TURNED.notify_all();
    }
}

impl Drop for Ours {
    fn drop(&mut self) {
        if !self.told {
            // never found out how it went: at least nothing waits for it any longer
            lock(&TURNS).end(&self.table, self.index, None, self.picture);
            TURNED.notify_all();
        }
    }
}

/// The built file for a path the game asks for, while files are handed over. `picture`: the
/// request is for a picture's pixels or bytes. Waits for a picture of the same lot that is
/// being loaded, and gives nothing where the lot's files are to stay the game's own.
pub fn ours(asked: &[u8], picture: bool) -> Option<Ours> {
    let (units, terrain) = (active(), terrain());
    if !units && terrain.is_none() {
        return None;
    }
    let table = lock(&TABLE).clone()?;
    let index = table.find(&normal(asked), units, terrain)?;
    if !take_turn(&TURNS, &TURNED, &table, index, picture, MOST_WAIT) {
        KEPT.fetch_add(1, Ordering::AcqRel);
        return None;
    }
    Some(Ours { table, index, picture, told: false })
}

/// Counts one of the game's own pictures that was taken and freed before the built one was
/// loaded in its place (`give_back` in reads.rs).
pub fn gave_back() {
    GIVEN_BACK.fetch_add(1, Ordering::AcqRel);
}

/// Counts one of the game's own big sheets that was taken under the link's name and freed,
/// before the same sheet was loaded under the folder's real name (`picture_hook` in reads.rs).
pub fn freed_spare() {
    SPARES.fetch_add(1, Ordering::AcqRel);
}

/// For the log, where spare sheets were freed; it goes before the rest of the line.
pub fn spares_line(spares: u32) -> String {
    if spares == 0 {
        return String::new();
    }
    format!("{spares} of the game's own big sheets were also taken under the link's name and freed, so that no copy got ready early stays in memory; ")
}

/// How the handing over went. It goes before the line that says what was decided, since a log
/// line is cut off past a length. `spoiled`: the lots of which the game did not take a file.
pub fn outcome(handed: u32, refused: u32, kept: u32, given_back: u32, spoiled: &[String]) -> String {
    let mut text = format!("handed over: {handed} files");
    if refused > 0 {
        text.push_str(&format!("; NOT taken by the game, which got its own instead: {refused} ({})", if spoiled.is_empty() { "lot not known".to_string() } else { spoiled.join("; ") }));
    }
    if kept > 0 {
        text.push_str(&format!("; {kept} more of the same lots left as the game's own, so that picture and description stay in step"));
    }
    if given_back > 0 {
        text.push_str(&format!("; {given_back} of the game's own pictures were taken first and freed, so that no second copy stays in memory"));
    }
    text
}

fn spoiled_now() -> Vec<String> {
    let table = lock(&TABLE).clone();
    table.map(|table| lock(&TURNS).spoiled_lots(&table)).unwrap_or_default()
}

/// What was decided for the last map that began to load, with how the handing over went so
/// far. For the log at the start of a match; main thread.
pub fn report() -> Option<String> {
    let line = lock(&LAST).clone()?;
    let line = match lock(&LAST_TERRAIN).clone() {
        Some(terrain) => format!("{line}; {terrain}"),
        None => line,
    };
    let line = format!("{}{line}", spares_line(SPARES.load(Ordering::Acquire)));
    if !any() {
        return Some(line);
    }
    let went = outcome(HANDED.load(Ordering::Acquire), REFUSED.load(Ordering::Acquire), KEPT.load(Ordering::Acquire), GIVEN_BACK.load(Ordering::Acquire), &spoiled_now());
    Some(format!("{went}; {line}"))
}

/// Whether the game refused a built file for the map that is loaded.
pub fn refused() -> u32 {
    REFUSED.load(Ordering::Acquire)
}

/// The warning for the loader's log where the game did not take a built file: short, since
/// that log cuts a line off too, and with what the player can do.
pub fn refused_line() -> Option<String> {
    let refused = refused();
    (refused > 0).then(|| refused_text(refused, &spoiled_now()))
}

fn refused_text(refused: u32, spoiled: &[String]) -> String {
    format!(
        "units: the game did not take {refused} built file(s) ({}) and shows its own pictures for those lots on this map. After several maps in one launch this means the game is short of memory: closing the game and starting it again brings Warcraft I's pictures back",
        if spoiled.is_empty() { "lot not known".to_string() } else { spoiled.join("; ") }
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    impl Table {
        /// As the sheets of units are found: handed over, and no terrain.
        fn find1(&self, asked: &str) -> Option<usize> {
            self.find(asked, true, None)
        }
    }

    fn table(names: &[&str]) -> Table {
        Table {
            files: names.iter().map(|n| File { game: format!("{IN_GAME}{n}"), ours: CString::new(format!("C:\\built\\{n}")).unwrap(), kind: None, lot: 0, sheet: None }).collect(),
            units: vec!["orc: grunt".to_string()],
            left: Vec::new(),
            terrain: Vec::new(),
            lots: vec!["orc".to_string()],
        }
    }

    /// Two lots as the tool builds them: a side's sheets of units, and a side's buildings with
    /// a file that is no picture. Files 0 to 3 are the first lot's, 4 to 6 the second's.
    fn two_lots() -> Table {
        let mut t = table(&["units_orc_common_sprites.png", "units_orc_common_sprites.json", "units_orc_common_masks.png", "units_orc_common_masks.json", "units_orc_forest_sprites.png", "units_orc_forest_sprites.json", "farm.grp"]);
        for file in &mut t.files[4..] {
            file.lot = 1;
        }
        t.lots.push("orc forest buildings".to_string());
        t.link_sheets();
        t
    }

    #[test]
    fn a_description_is_tied_to_the_picture_of_its_own_lot() {
        let t = two_lots();
        let sheets: Vec<Option<usize>> = t.files.iter().map(|file| file.sheet).collect();
        assert_eq!(sheets, [None, Some(0), None, Some(2), None, Some(4), None]);
        // the same file of the game's in two lots (a tileset built for two kinds of map): each
        // description goes with its own lot's picture
        let mut twice = table(&["bgs.png", "bgs.json", "bgs.png", "bgs.json"]);
        twice.files[2].lot = 1;
        twice.files[3].lot = 1;
        twice.lots.push("other".to_string());
        twice.link_sheets();
        assert_eq!(twice.files[1].sheet, Some(0));
        assert_eq!(twice.files[3].sheet, Some(2));
    }

    #[test]
    fn once_the_game_has_not_taken_a_picture_the_rest_of_its_lot_stays_the_games_own() {
        let t = two_lots();
        let mut turns = Turns::default();
        turns.fit(&t);
        // the loading of 2026-12-09: the big sheet is asked for first, and the game does not take it
        assert_eq!(turns.turn(&t, 0, true), Turn::Hand);
        turns.begin(&t, 0, true);
        // while it is being loaded, the lot's other files wait; another lot's do not
        assert_eq!(turns.turn(&t, 2, true), Turn::Wait);
        assert_eq!(turns.turn(&t, 1, true), Turn::Wait);
        assert_eq!(turns.turn(&t, 4, true), Turn::Hand);
        // one that has waited long enough goes on by what is known
        assert_eq!(turns.turn(&t, 2, false), Turn::Hand);
        turns.end(&t, 0, Some(false), true);
        // masks, both descriptions: all the game's own, so the units are Warcraft II's whole
        for index in 1..4 {
            assert_eq!(turns.turn(&t, index, true), Turn::Keep, "file {index}");
        }
        assert_eq!(turns.spoiled_lots(&t), ["orc"]);
        // the buildings' lot is untouched, its file that is no picture too
        turns.begin(&t, 4, true);
        turns.end(&t, 4, Some(true), true);
        for index in 5..7 {
            assert_eq!(turns.turn(&t, index, true), Turn::Hand, "file {index}");
        }
        // a new loading begins afresh
        turns = Turns::default();
        turns.fit(&t);
        assert_eq!(turns.turn(&t, 2, true), Turn::Hand);
        assert!(turns.spoiled_lots(&t).is_empty());
    }

    #[test]
    fn a_description_follows_its_own_picture_whatever_became_of_the_lot_later() {
        let t = two_lots();
        let mut turns = Turns::default();
        turns.fit(&t);
        // the masks came first and were taken; then the big sheet was not
        turns.begin(&t, 2, true);
        turns.end(&t, 2, Some(true), true);
        turns.begin(&t, 0, true);
        turns.end(&t, 0, Some(false), true);
        // the built masks keep their built description; the sheet the game kept keeps the game's
        assert_eq!(turns.turn(&t, 3, true), Turn::Hand);
        assert_eq!(turns.turn(&t, 1, true), Turn::Keep);
        // a picture whose outcome was never told holds nothing up and spoils nothing
        turns.begin(&t, 4, true);
        assert_eq!(turns.turn(&t, 6, true), Turn::Wait);
        turns.end(&t, 4, None, true);
        assert_eq!(turns.turn(&t, 6, true), Turn::Hand);
        // a file the table does not have: the game's own
        assert_eq!(turns.turn(&t, 99, true), Turn::Keep);
        turns.end(&t, 99, Some(false), true);
    }

    #[test]
    fn a_lots_other_files_wait_for_its_picture_and_not_for_ever() {
        let t = Arc::new(two_lots());
        let turns = Arc::new(Mutex::new(Turns::default()));
        let turned = Arc::new(Condvar::new());
        let long = Duration::from_secs(20);
        // the big sheet is being loaded on one thread
        assert!(take_turn(&turns, &turned, &t, 0, true, long));
        let waiting = {
            let (t, turns, turned) = (t.clone(), turns.clone(), turned.clone());
            std::thread::spawn(move || take_turn(&turns, &turned, &t, 2, true, long))
        };
        // the masks' thread is still waiting a moment later; then the game does not take the sheet
        std::thread::sleep(Duration::from_millis(100));
        assert!(!waiting.is_finished());
        turns.lock().unwrap().end(&t, 0, Some(false), true);
        turned.notify_all();
        assert!(!waiting.join().unwrap(), "the masks stay the game's own");
        // a picture that never tells how it went: the next file goes on after the longest wait
        assert!(take_turn(&turns, &turned, &t, 4, true, long));
        let began = Instant::now();
        assert!(take_turn(&turns, &turned, &t, 6, false, Duration::from_millis(150)));
        assert!(began.elapsed() >= Duration::from_millis(140) && began.elapsed() < Duration::from_secs(10));
    }

    #[test]
    fn a_request_is_matched_by_the_end_of_its_path_however_it_is_written() {
        let t = table(&["units_orc_common_sprites.json", "units_orc_common_sprites.png"]);
        // the description, as the game asks for it
        assert_eq!(t.find1(&normal(b"Art/hd/unit/units_orc_common_sprites.json\0rest")), Some(0));
        // the picture, by its whole path with both kinds of stroke
        assert_eq!(t.find1(&normal(b"C:\\Games\\W2\\x86\\data\\Art/hd/unit/units_orc_common_sprites.png")), Some(1));
        assert_eq!(t.find1(&normal(b"ART\\HD\\UNIT\\UNITS_ORC_COMMON_SPRITES.PNG")), Some(1));
        // not another side's, not the masks, not a file that only ends alike
        assert_eq!(t.find1(&normal(b"Art/hd/unit/units_human_common_sprites.json")), None);
        assert_eq!(t.find1(&normal(b"Art/hd/unit/units_orc_common_masks.png")), None);
        assert_eq!(t.find1(&normal(b"C:\\x\\smart/hd/unit/units_orc_common_sprites.png")), None);
        // and never the built file itself
        assert_eq!(t.find1(&normal(b"C:\\Users\\me\\Saved Games\\Warcraft2Remastered\\w2r\\plugins\\w1r-port\\data\\units\\units_orc_common_sprites.png")), None);
        assert_eq!(t.find1(""), None);
    }

    #[test]
    fn a_game_started_through_a_link_is_asked_by_its_folders_real_name() {
        let spelling = Spelling::new(r"C:\Users\someone\W2R-in-use\x86", r"C:\Users\someone\W2R-test-copy\x86\").unwrap();
        // the game's own mix of slashes after the folder stays as it came
        let real = spelling.of(b"c:\\users\\someone\\w2r-IN-use\\x86\\data\\Art/hd/unit/units_orc_common_sprites.png\0left over").unwrap();
        assert_eq!(real.to_str().unwrap(), r"C:\Users\someone\W2R-test-copy\x86\data\Art/hd/unit/units_orc_common_sprites.png");
        // not in the game's folder: a folder whose name only begins the same, another place, the folder itself
        assert_eq!(spelling.of(br"C:\Users\someone\W2R-in-use\x86-other\data\a.png"), None);
        assert_eq!(spelling.of(br"C:\Users\someone\Saved Games\Warcraft2Remastered\w2r\art\slot20.png"), None);
        assert_eq!(spelling.of(br"C:\Users\someone\W2R-in-use\x86"), None);
        assert_eq!(spelling.of(b"Art/hd/unit/units_orc_common_sprites.json"), None);
        assert!(spelling.line().contains("W2R-test-copy"));
    }

    #[test]
    fn only_the_two_big_sheets_are_asked_for_under_both_names() {
        assert!(got_ready_early(b"C:\\link\\x86\\data\\Art/hd/unit/units_orc_common_sprites.png\0left over"));
        assert!(got_ready_early(b"c:/link/x86/data/ART\\HD\\unit\\Units_Human_Common_Sprites.PNG"));
        assert!(got_ready_early(b"Art/hd/unit/units_orc_common_sprites.png"));
        // every other picture would be loaded a second time for nothing
        for other in ["units_orc_common_masks.png", "units_orc_common_sprites.json", "units_common_xswamp_sprites.png", "units_human_swamp_sprites.png"] {
            assert!(!got_ready_early(format!("C:/link/x86/data/Art/hd/unit/{other}").as_bytes()), "{other}");
        }
        // a folder that only ends alike, and the port's own built sheet
        assert!(!got_ready_early(b"C:/link/smart/hd/unit/units_orc_common_sprites.png"));
        assert!(!got_ready_early(b"C:/Saved Games/w2r/plugins/w1r-port/data/units/units_orc_common_sprites.png"));
        assert!(!got_ready_early(b""));
    }

    #[test]
    fn the_log_tells_of_spare_sheets_only_where_some_were_freed() {
        assert_eq!(spares_line(0), "");
        assert!(spares_line(2).starts_with("2 of the game's own big sheets"));
    }

    #[test]
    fn a_game_started_from_its_own_folder_is_asked_as_it_asks() {
        assert_eq!(Spelling::new(r"C:\Games\W2R\x86", r"c:/games/w2r/x86/"), None);
        // a real name the game could not be passed as it is: left alone
        assert_eq!(Spelling::new(r"C:\link\x86", "C:\\Jeux\\Rem\u{e9}\\x86"), None);
        assert_eq!(Spelling::new(r"C:\link\x86", ""), None);
        assert_eq!(Spelling::new("", r"C:\real\x86"), None);
    }

    #[test]
    fn the_outcome_says_what_was_handed_over_and_what_was_freed_first() {
        assert_eq!(outcome(4, 0, 0, 0, &[]), "handed over: 4 files");
        let lots = ["human".to_string(), "orc".to_string()];
        assert_eq!(
            outcome(3, 2, 5, 0, &lots),
            "handed over: 3 files; NOT taken by the game, which got its own instead: 2 (human; orc); 5 more of the same lots left as the game's own, so that picture and description stay in step"
        );
        assert!(outcome(4, 0, 0, 2, &[]).ends_with("; 2 of the game's own pictures were taken first and freed, so that no second copy stays in memory"));
        // the loader's log gets a short line that fits it whole, with what to do
        let warning = refused_text(2, &lots);
        assert!(warning.starts_with("units: the game did not take 2 built file(s) (human; orc)") && warning.contains("starting it again"), "{warning}");
        assert!(warning.len() < 400, "{}", warning.len());
        // however many lots are built, what was decided for a map fits a log line
        let many: Vec<String> = (0..40).map(|n| format!("lot {n}: a, b, c, d, e, f, g, h")).collect();
        let (_, line) = decision(true, Ok(&many), Some("C:\\Maps\\W1 orc01.pud"), Some(false));
        assert!(line.len() < 200 && line.ends_with("(built lots: 40)"), "{line}");
    }

    #[test]
    fn the_stamp_is_read_and_anything_else_in_it_is_passed_over() {
        let stamp = read_stamp("Built by the tool.\nNot to be passed on.\nstock\tunits_orc_common_sprites.json\t150640\nstock\tunits_orc_common_sprites.png\t54728408\nstock\tbroken\tmany\nunits\torc\tgrunt,peon\n");
        assert_eq!(
            stamp.lots,
            vec![Lot { label: "orc: grunt, peon".to_string(), stock: vec![("units_orc_common_sprites.json".to_string(), 150640), ("units_orc_common_sprites.png".to_string(), 54728408)], terrain: None }]
        );
        assert_eq!(read_stamp(""), Stamp::default());
        // each closing line ends a lot; files after the last one are a lot all the same
        let stamp = read_stamp("stock\ta.png\t1\nunits\thuman\tfootman\nstock\tArt/hd/HUD/Portrait-face.png\t2\nportraits\tRaider,Spearman\nstock\tb.png\t3\n");
        let labels: Vec<&str> = stamp.lots.iter().map(|lot| lot.label.as_str()).collect();
        assert_eq!(labels, ["human: footman", "portraits: Raider, Spearman", "unnamed files"]);
        assert_eq!(stamp.lots[1].stock, vec![("Art/hd/HUD/Portrait-face.png".to_string(), 2)]);
    }

    #[test]
    fn a_name_in_the_stamp_leads_into_the_games_data_folder_and_nowhere_else() {
        assert_eq!(in_data("units_orc_common_sprites.png"), Some(vec!["Art", "hd", "unit", "units_orc_common_sprites.png"]));
        assert_eq!(in_data("Art/hd/HUD/Portrait-face.png"), Some(vec!["Art", "hd", "HUD", "Portrait-face.png"]));
        for bad in ["", "../x.png", "Art/../../x.png", "/Art/x.png", "Art//x.png", "C:/x.png", "Art\\hd\\x.png", "a/b/c/d/e/f/g.png", "Art/hd/HUD/"] {
            assert_eq!(in_data(bad), None, "{bad}");
        }
        assert_eq!(built_name("Art/hd/HUD/Portrait-face.png"), "Art_hd_HUD_Portrait-face.png");
    }

    #[test]
    fn the_units_card_pictures_are_a_lot_of_their_own_and_are_left_out_alone_when_the_games_differ() {
        let (ours, game) = (folder("ours-portraits"), folder("game-portraits"));
        let (units, hud) = (game.join("Art").join("hd").join("unit"), game.join("Art").join("hd").join("HUD"));
        std::fs::create_dir_all(&units).unwrap();
        std::fs::create_dir_all(&hud).unwrap();
        std::fs::write(units.join("units_orc_common_sprites.png"), b"1234567").unwrap();
        std::fs::write(hud.join("Portrait-face.png"), b"123").unwrap();
        std::fs::write(ours.join("units_orc_common_sprites.png"), b"png").unwrap();
        std::fs::write(ours.join("Art_hd_HUD_Portrait-face.png"), b"png").unwrap();
        std::fs::write(ours.join(STAMP), "stock\tunits_orc_common_sprites.png\t7\nunits\torc\tgrunt\nstock\tArt/hd/HUD/Portrait-face.png\t3\nportraits\tGrunt\n").unwrap();
        let table = prepare(&ours, &game).expect("both lots are in place");
        assert_eq!(table.units, vec!["orc: grunt".to_string(), "portraits: Grunt".to_string()]);
        assert!(table.left.is_empty());
        assert_eq!(table.files[1].game, "art/hd/hud/portrait-face.png");
        assert_eq!(table.files[1].ours.to_str().unwrap(), ours.join("Art_hd_HUD_Portrait-face.png").to_str().unwrap());
        // the game asks for it by its whole path, with back strokes; the description stays the game's
        assert_eq!(table.find1(&normal(b"C:\\Games\\W2\\x86\\data\\Art\\hd\\HUD\\Portrait-face.png")), Some(1));
        assert_eq!(table.find1(&normal(b"Art\\hd\\HUD\\Portrait-face.json")), None);
        assert_eq!(table.find1(&normal(b"C:\\Games\\W2\\x86\\data\\Art\\classic\\HUD\\Portrait-face.png")), None);
        // and never the built file itself
        assert_eq!(table.find1(&normal(table.files[1].ours.to_bytes())), None);
        // a copy of the game whose portrait sheet was replaced: the units are still handed over
        std::fs::write(hud.join("Portrait-face.png"), b"12345").unwrap();
        let table = prepare(&ours, &game).expect("the units' lot is in place");
        assert_eq!(table.units, vec!["orc: grunt".to_string()]);
        assert_eq!(table.files.len(), 1);
        assert!(table.left.len() == 1 && table.left[0].starts_with("portraits: the game's Art/hd/HUD/Portrait-face.png is not the file it was built from"), "{:?}", table.left);
        let line = set(Ok(table), true, 0);
        assert!(line.contains("ready, 1 files in 1 lots; no terrain is built or ready, so the game's own is used; left out, so the game's own are used there: portraits:"), "{line}");
        assert!(line.ends_with("; the lots of units: orc: grunt"), "{line}");
        set(Err("the test is over".to_string()), false, 0);
        let _ = std::fs::remove_dir_all(&ours);
        let _ = std::fs::remove_dir_all(&game);
    }

    #[test]
    fn files_are_handed_over_only_when_everything_is_known_to_be_right() {
        let units = ["orc: grunt".to_string()];
        let ours = Some("C:\\Games\\x86\\Maps\\0 Warcraft I port\\W1 orc01.pud");
        let (yes, line) = decision(true, Ok(&units), ours, Some(false));
        assert!(yes && line.contains("handed over for this map (built lots: 1)"), "{line}");
        for (enabled, ready, map, networked, why) in [
            (false, Ok(&units[..]), ours, Some(false), "switch is off"),
            (true, Ok(&units[..]), Some("C:\\Games\\x86\\Maps\\Garden of war.pud"), Some(false), "not one of the port's maps"),
            (true, Ok(&units[..]), None, Some(false), "could not be looked at"),
            (true, Ok(&units[..]), ours, Some(true), "multiplayer"),
            (true, Ok(&units[..]), ours, None, "could not tell"),
            (true, Err("no sheets have been built yet"), ours, Some(false), "no sheets have been built yet"),
        ] {
            let (yes, line) = decision(enabled, ready, map, networked);
            assert!(!yes && line.contains(why) && line.starts_with("units: the game's own pictures"), "{line}");
        }
    }

    /// The pictures belong to the tables that were handed over, in a saved game as in a new match.
    #[test]
    fn the_terrain_stays_what_its_tables_were_decided_as() {
        let (ours, other) = ("C:\\Maps\\W1 orc03.pud", "C:\\Maps\\W1 orc04.pud");
        let decide = |map: &str| {
            *lock(&TERRAIN_MAP) = Some(map.to_string());
            TERRAIN_FRESH.store(true, Ordering::Release);
            TERRAIN.store(1, Ordering::Release);
        };
        decide(ours);
        assert_eq!(terrain_at_map(Some(ours)), None);
        assert_eq!(terrain(), Some(MapKind::Outdoor));
        for map in [Some(other), None] {
            decide(ours);
            let line = terrain_at_map(map).unwrap();
            assert!(line.contains("under another map's name") && line.contains("for outdoor maps"), "{line}");
            assert_eq!(terrain(), None);
        }
    }

    /// A folder of its own under the computer's temporary one, emptied first.
    fn folder(name: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!("w1r-plugin-swap-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn built_files_are_taken_only_while_the_games_own_are_the_ones_they_were_built_from() {
        let (ours, data) = (folder("ours"), folder("game"));
        // the game's sheets of units are in Art\hd\unit under its data folder
        let game = data.join("Art").join("hd").join("unit");
        std::fs::create_dir_all(&game).unwrap();
        let prepare = |ours: &Path, _: &Path| prepare(ours, &data);
        assert!(prepare(&ours, &game).unwrap_err().contains("no sheets have been built yet"));
        std::fs::write(game.join("units_orc_common_sprites.json"), b"12345").unwrap();
        std::fs::write(game.join("units_orc_common_sprites.png"), b"1234567").unwrap();
        std::fs::write(ours.join(STAMP), "stock\tunits_orc_common_sprites.json\t5\nstock\tunits_orc_common_sprites.png\t7\nunits\torc\tgrunt\n").unwrap();
        assert!(prepare(&ours, &game).unwrap_err().contains("the built units_orc_common_sprites.json is missing"));
        std::fs::write(ours.join("units_orc_common_sprites.json"), b"{}").unwrap();
        std::fs::write(ours.join("units_orc_common_sprites.png"), b"").unwrap();
        // an empty file is as good as none
        assert!(prepare(&ours, &game).unwrap_err().contains("the built units_orc_common_sprites.png is missing"));
        std::fs::write(ours.join("units_orc_common_sprites.png"), b"png").unwrap();
        let table = prepare(&ours, &game).expect("everything is in place");
        assert_eq!(table.files.len(), 2);
        assert_eq!(table.files[1].game, "art/hd/unit/units_orc_common_sprites.png");
        // one lot, and the description knows its picture
        assert_eq!(table.lots, ["orc"]);
        assert_eq!((table.files[0].sheet, table.files[1].sheet), (Some(1), None));
        assert_eq!(table.files[1].ours.to_str().unwrap(), ours.join("units_orc_common_sprites.png").to_str().unwrap());
        assert_eq!(table.units, vec!["orc: grunt".to_string()]);
        // the game is updated: its sheet is another file now
        std::fs::write(game.join("units_orc_common_sprites.png"), b"12345678").unwrap();
        assert!(prepare(&ours, &game).unwrap_err().contains("the game has changed"));
        std::fs::remove_file(game.join("units_orc_common_sprites.png")).unwrap();
        assert!(prepare(&ours, &game).unwrap_err().contains("was not found beside the game"));
        // a stamp that names a file elsewhere is not followed
        std::fs::write(ours.join(STAMP), "stock\t..\\..\\secret.txt\t5\n").unwrap();
        assert!(prepare(&ours, &game).unwrap_err().contains("does not take"));
        std::fs::write(ours.join(STAMP), "nothing of use\n").unwrap();
        assert!(prepare(&ours, &game).unwrap_err().contains("names no file"));
        let _ = std::fs::remove_dir_all(&ours);
        let _ = std::fs::remove_dir_all(&data);
    }

    /// The start of a map file as the converter writes one, with `era` in its tileset section.
    fn map_start(era: Option<u16>) -> Vec<u8> {
        let mut bytes = Vec::new();
        let mut section = |name: &[u8; 4], body: &[u8]| {
            bytes.extend_from_slice(name);
            bytes.extend_from_slice(&(body.len() as u32).to_le_bytes());
            bytes.extend_from_slice(body);
        };
        section(b"TYPE", b"WAR2 MAP\0\0\x0a\xff\0\0\0\0");
        section(b"VER ", &[0x13, 0]);
        section(b"DESC", &[0; 32]);
        section(b"OWNR", &[4; 16]);
        if let Some(era) = era {
            section(b"ERA ", &era.to_le_bytes());
        }
        section(b"DIM ", &[64, 0, 64, 0]);
        bytes
    }

    #[test]
    fn the_kind_of_map_is_read_from_the_tileset_the_converter_wrote_into_it() {
        assert_eq!(MapKind::of_map(&map_start(Some(0))), Ok(MapKind::Outdoor));
        assert_eq!(MapKind::of_map(&map_start(Some(3))), Ok(MapKind::Outdoor));
        assert_eq!(MapKind::of_map(&map_start(Some(2))), Ok(MapKind::Dungeon));
        // winter is a tileset the converter never writes: such a map is left alone
        assert!(MapKind::of_map(&map_start(Some(1))).unwrap_err().contains("does not write"));
        assert!(MapKind::of_map(&map_start(None)).unwrap_err().contains("no tileset section"));
        // a file cut short in the section, in a heading, and one that is no map at all
        let whole = map_start(Some(2));
        let era_at = whole.windows(4).position(|w| w == b"ERA ").unwrap();
        assert!(MapKind::of_map(&whole[..era_at + 9]).unwrap_err().contains("ends in its tileset section"));
        assert!(MapKind::of_map(&whole[..era_at + 5]).is_err());
        assert!(MapKind::of_map(b"").is_err());
        assert!(MapKind::of_map(&[0xFF; 64]).is_err());
        // a length that comes round to nothing in the 32-bit game must not be read for ever
        assert!(MapKind::of_map(&[b"VER ".as_slice(), &0xFFFF_FFF8_u32.to_le_bytes(), &[0; 64]].concat()).is_err());
        for kind in [MapKind::Outdoor, MapKind::Dungeon] {
            assert_eq!(MapKind::named(kind.name()), Some(kind));
        }
        assert_eq!(MapKind::named("cave"), None);
    }

    #[test]
    fn a_tilesets_wall_table_is_known_however_the_game_asks_for_it() {
        assert!(is_wall_table(&normal(b"Art\\bgs\\Forest\\nf_wall.bin")));
        assert!(is_wall_table(&normal(b"C:\\Games\\W2\\x86\\data\\Art/bgs/XSwamp/NX_WALL.BIN\0left over")));
        assert!(!is_wall_table(&normal(b"Art\\bgs\\Forest\\nf_tree.bin")));
        assert!(!is_wall_table(&normal(b"Art\\bgs\\Forest\\forest.vr4")));
        assert!(!is_wall_table(&normal(b"C:\\elsewhere\\smart\\bgs\\x_wall.bin")));
        assert!(!is_wall_table(&normal(b"Art\\hd\\unit\\units_wall.bin")));
        assert!(!is_wall_table(""));
    }

    #[test]
    fn terrain_is_handed_over_only_when_everything_is_known_to_be_right() {
        let ours = Some("C:\\Games\\x86\\Maps\\0 Warcraft I port\\W1 orc01.pud");
        let all = |_: MapKind| true;
        let outdoor_only = |kind: MapKind| kind == MapKind::Outdoor;
        let (kind, line) = terrain_decision(true, Some(&all), ours, Some(false), Ok(MapKind::Outdoor));
        assert!(kind == Some(MapKind::Outdoor) && line.contains("for the tileset chosen"), "{line}");
        let (kind, line) = terrain_decision(true, Some(&all), ours, Some(false), Ok(MapKind::Dungeon));
        assert!(kind == Some(MapKind::Dungeon) && line.contains("whatever tileset was chosen"), "{line}");
        let ready: Option<&dyn Fn(MapKind) -> bool> = Some(&all);
        for (enabled, ready, map, networked, kind, why) in [
            (false, ready, ours, Some(false), Ok(MapKind::Outdoor), "switch is off"),
            (true, ready, Some("C:\\Games\\x86\\Maps\\Garden of war.pud"), Some(false), Ok(MapKind::Outdoor), "not one of the port's maps"),
            (true, ready, None, Some(false), Ok(MapKind::Outdoor), "could not be looked at"),
            (true, ready, ours, Some(true), Ok(MapKind::Outdoor), "multiplayer"),
            (true, ready, ours, None, Ok(MapKind::Outdoor), "could not tell"),
            (true, None, ours, Some(false), Ok(MapKind::Outdoor), "no terrain has been built"),
            (true, ready, ours, Some(false), Err("the map file could not be opened"), "could not be opened"),
            (true, Some(&outdoor_only as &dyn Fn(MapKind) -> bool), ours, Some(false), Ok(MapKind::Dungeon), "no terrain is ready for dungeon maps"),
        ] {
            let (kind, line) = terrain_decision(enabled, ready, map, networked, kind);
            assert!(kind.is_none() && line.contains(why) && line.starts_with("terrain: the game's own for this map"), "{line}");
        }
    }

    #[test]
    fn a_terrain_is_a_lot_in_a_folder_of_its_own_and_is_found_by_the_kind_of_map() {
        let stamp = read_stamp("stock\tArt/bgs/Forest/nf_wall.bin\t3\nterrain\toutdoor\tforest\tterrain-outdoor-forest\nstock\tArt/bgs/Forest/nf_wall.bin\t3\nterrain\tcave\tforest\tterrain-cave-forest\n");
        assert_eq!(stamp.lots[0].terrain, Some((MapKind::Outdoor, "forest".to_string(), "terrain-outdoor-forest".to_string())));
        assert_eq!(stamp.lots[0].label, "terrain of outdoor maps under forest");
        // a kind of map this version does not know: a lot with nowhere to look
        assert_eq!(stamp.lots[1].terrain.as_ref().map(|(_, _, folder)| folder.as_str()), Some(""));

        let (ours, game) = (folder("ours-terrain"), folder("game-terrain"));
        let (units, forest) = (game.join("Art").join("hd").join("unit"), game.join("Art").join("bgs").join("Forest"));
        std::fs::create_dir_all(&units).unwrap();
        std::fs::create_dir_all(&forest).unwrap();
        std::fs::write(units.join("units_orc_common_sprites.png"), b"1234567").unwrap();
        std::fs::write(forest.join("nf_wall.bin"), b"123").unwrap();
        std::fs::write(forest.join("forest.vr4"), b"12345").unwrap();
        std::fs::write(ours.join("units_orc_common_sprites.png"), b"png").unwrap();
        for kind in ["outdoor", "dungeon"] {
            let built = ours.join(format!("terrain-{kind}-forest"));
            std::fs::create_dir_all(&built).unwrap();
            std::fs::write(built.join("Art_bgs_Forest_nf_wall.bin"), kind).unwrap();
            std::fs::write(built.join("Art_bgs_Forest_forest.vr4"), kind).unwrap();
        }
        let lot = |kind: &str, folder: &str| format!("stock\tArt/bgs/Forest/nf_wall.bin\t3\nstock\tArt/bgs/Forest/forest.vr4\t5\nterrain\t{kind}\tforest\t{folder}\n");
        let text = format!(
            "stock\tunits_orc_common_sprites.png\t7\nunits\torc\tgrunt\n{}{}{}{}",
            lot("outdoor", "terrain-outdoor-forest"),
            lot("dungeon", "terrain-dungeon-forest"),
            lot("cave", "terrain-cave-forest"),
            lot("outdoor", "..")
        );
        std::fs::write(ours.join(STAMP), text).unwrap();
        let table = prepare(&ours, &game).expect("the units and two terrains are in place");
        assert_eq!(table.units, vec!["orc: grunt".to_string()]);
        assert_eq!(table.terrain, vec![(MapKind::Outdoor, "forest".to_string()), (MapKind::Dungeon, "forest".to_string())]);
        assert_eq!(table.terrain_line(), "outdoor maps under forest; dungeon maps under forest");
        assert!(table.has_terrain(MapKind::Dungeon));
        assert_eq!(table.files.len(), 5);
        assert!(table.left.len() == 2 && table.left.iter().all(|left| left.contains("a terrain this version does not take")), "{:?}", table.left);
        // each lot that is ready has its number, and its files carry it
        assert_eq!(table.lots, ["orc", "terrain of outdoor maps under forest", "terrain of dungeon maps under forest"]);
        assert_eq!(table.files.iter().map(|file| file.lot).collect::<Vec<_>>(), [0, 1, 1, 2, 2]);
        // one file of the game's, two built ones: the kind of map says which
        let wall = normal(b"Art\\bgs\\Forest\\nf_wall.bin");
        let built = |index: Option<usize>| index.map(|i| table.files[i].ours.to_str().unwrap().to_string());
        assert_eq!(built(table.find(&wall, true, Some(MapKind::Outdoor))), Some(ours.join("terrain-outdoor-forest").join("Art_bgs_Forest_nf_wall.bin").to_str().unwrap().to_string()));
        assert_eq!(built(table.find(&wall, false, Some(MapKind::Dungeon))), Some(ours.join("terrain-dungeon-forest").join("Art_bgs_Forest_nf_wall.bin").to_str().unwrap().to_string()));
        assert_eq!(table.find(&wall, true, None), None);
        // the units' sheets go by their own switch, whatever the terrain
        let sheet = normal(b"C:\\Games\\W2\\x86\\data\\Art\\hd\\unit\\units_orc_common_sprites.png");
        assert_eq!(table.find(&sheet, true, None), Some(0));
        assert_eq!(table.find(&sheet, false, Some(MapKind::Outdoor)), None);
        // and never a built file itself
        assert_eq!(table.find(&normal(table.files[1].ours.to_bytes()), true, Some(MapKind::Outdoor)), None);
        // a copy of the game whose forest was replaced: its terrains are left out, the units stay
        std::fs::write(forest.join("forest.vr4"), b"1").unwrap();
        let table = prepare(&ours, &game).expect("the units' lot is in place");
        assert!(table.terrain.is_empty() && table.files.len() == 1 && table.left.len() == 4, "{:?}", table.left);
        assert!(table.left[0].starts_with("terrain of outdoor maps under forest: the game's Art/bgs/Forest/forest.vr4 is not the file it was built from"), "{:?}", table.left);
        let _ = std::fs::remove_dir_all(&ours);
        let _ = std::fs::remove_dir_all(&game);
    }
}
