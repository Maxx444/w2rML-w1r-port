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
//! - the map that is loading is one of the port's (`W1 ....pud`), and not a saved game;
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
//! Anything unknown counts as a no, and then the game gets its own files as always. The game's
//! files on disk are never touched, and the next map that loads is decided afresh, so there is
//! nothing to undo.

use core::sync::atomic::{AtomicBool, AtomicU32, AtomicUsize, Ordering};
use std::ffi::CString;
use std::path::Path;
use std::sync::{Arc, Mutex};

/// The file the port's tool writes last, beside the sheets it built.
pub const STAMP: &str = "built.txt";
/// Where the game keeps its sheets of units, as the end of a path in the form of `normal`.
#[cfg(test)]
const IN_GAME: &str = "art/hd/unit/";

/// One file of the game's and the built file handed over in its place.
#[derive(Debug)]
pub struct File {
    /// The end of the game's path for it: `art/hd/unit/units_orc_common_sprites.json`.
    pub game: String,
    /// The built file's whole path, as the game's routines take one.
    pub ours: CString,
}

/// The built files that are ready to be handed over.
#[derive(Debug, Default)]
pub struct Table {
    pub files: Vec<File>,
    /// What was built and is ready, for the log: `orc: grunt`, `portraits: Raider`.
    pub units: Vec<String>,
    /// The lots that are built but left out, each with the reason.
    pub left: Vec<String>,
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
    pub fn find(&self, asked: &str) -> Option<usize> {
        self.files.iter().position(|file| {
            asked.ends_with(&file.game) && (asked.len() == file.game.len() || asked.as_bytes()[asked.len() - file.game.len() - 1] == b'/')
        })
    }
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
            _ => continue,
        };
        stamp.lots.push(Lot { label, stock: std::mem::take(&mut stock) });
    }
    if !stock.is_empty() {
        // files with no line after them that says what they are: a lot all the same
        stamp.lots.push(Lot { label: "unnamed files".to_string(), stock });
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
fn lot_files(lot: &Lot, ours: &Path, game_data: &Path) -> Result<Vec<File>, String> {
    if lot.stock.is_empty() {
        return Err(format!("{STAMP} names no file of the game's for it"));
    }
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
        files.push(File { game: parts.join("/").to_ascii_lowercase(), ours });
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
        match lot_files(lot, ours, game_data) {
            Ok(files) => {
                table.files.extend(files);
                table.units.push(lot.label.clone());
            }
            Err(why) => table.left.push(format!("{}: {why}", lot.label.split(':').next().unwrap_or("files"))),
        }
    }
    if table.files.is_empty() {
        return Err(table.left.join("; "));
    }
    Ok(table)
}

/// Whether the built files are handed over for a map, and the line that says so in the log.
/// `ready` is the table's units, or why there is no table.
pub fn decision(enabled: bool, ready: Result<&[String], &str>, map: Option<&str>, saved_game: bool, networked: Option<bool>) -> (bool, String) {
    let no = |why: &str| (false, format!("units: the game's own pictures for this map ({why})"));
    match map {
        None => return no("the map's path could not be looked at"),
        Some(path) if !crate::logic::is_w1_map(path) => return no("not one of the port's maps"),
        Some(_) => {}
    }
    if saved_game {
        return no("a saved game; this version does not act on those");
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
        Ok(units) => (true, format!("units: Warcraft I's pictures are handed over for this map ({})", units.join("; "))),
    }
}

static TABLE: Mutex<Option<Arc<Table>>> = Mutex::new(None);
static WHY_NOT: Mutex<String> = Mutex::new(String::new());
static LAST: Mutex<Option<String>> = Mutex::new(None);
static ENABLED: AtomicBool = AtomicBool::new(false);
static ACTIVE: AtomicBool = AtomicBool::new(false);
/// Where the game keeps whether other machines are in the match; 0 while not known.
static NETWORKED_AT: AtomicUsize = AtomicUsize::new(0);
static HANDED: AtomicU32 = AtomicU32::new(0);
static REFUSED: AtomicU32 = AtomicU32::new(0);
/// How many of the game's own pictures were taken and freed before a built one was loaded.
static GIVEN_BACK: AtomicU32 = AtomicU32::new(0);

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
            let line = format!("units: built sheets are ready, {} files ({}){left}{}", table.files.len(), table.units.join("; "), if enabled { "" } else { "; the plugin's switch is off" });
            *lock(&TABLE) = Some(Arc::new(table));
            lock(&WHY_NOT).clear();
            line
        }
        Err(why) => {
            *lock(&TABLE) = None;
            ACTIVE.store(false, Ordering::Release);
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

/// Whether files are being handed over for the map that is loaded or loading.
pub fn active() -> bool {
    ACTIVE.load(Ordering::Acquire)
}

/// Decides for the map that begins to load. Called by the map-init hook, on the game's thread:
/// it calls nothing of the loader's and reads one byte of the game's. Returns the line that
/// says what was decided.
pub fn map_begins(map: Option<&[u8]>, saved_game: bool) -> String {
    let at = NETWORKED_AT.load(Ordering::Acquire);
    // one byte is the answer, as at the start of a match (`look` in lib.rs)
    let networked = (at != 0).then(|| unsafe { core::ptr::read_volatile(at as *const u8) } != 0);
    let map = map.map(crate::record::path_text);
    let table = lock(&TABLE).clone();
    let why_not = lock(&WHY_NOT).clone();
    let ready = match &table {
        Some(table) => Ok(&table.units[..]),
        None => Err(why_not.as_str()),
    };
    let (yes, line) = decision(ENABLED.load(Ordering::Acquire), ready, map.as_deref(), saved_game, networked);
    ACTIVE.store(yes, Ordering::Release);
    HANDED.store(0, Ordering::Release);
    REFUSED.store(0, Ordering::Release);
    GIVEN_BACK.store(0, Ordering::Release);
    *lock(&LAST) = Some(line.clone());
    line
}

/// A built file to pass on in place of what the game asked for. It keeps the table alive while
/// the game's routine reads the path.
pub struct Ours {
    table: Arc<Table>,
    index: usize,
}

impl Ours {
    pub fn path(&self) -> *const core::ffi::c_char {
        self.table.files[self.index].ours.as_ptr()
    }
}

/// The built file for a path the game asks for, while files are handed over.
pub fn ours(asked: &[u8]) -> Option<Ours> {
    if !active() {
        return None;
    }
    let table = lock(&TABLE).clone()?;
    let index = table.find(&normal(asked))?;
    Some(Ours { table, index })
}

/// Counts one request by how it went: the game took the built file, or it did not and got its
/// own after all.
pub fn went(taken: bool) {
    if taken { &HANDED } else { &REFUSED }.fetch_add(1, Ordering::AcqRel);
}

/// Counts one of the game's own pictures that was taken and freed before the built one was
/// loaded in its place (`give_back` in reads.rs).
pub fn gave_back() {
    GIVEN_BACK.fetch_add(1, Ordering::AcqRel);
}

/// How the handing over went, after the line that says what was decided.
pub fn outcome(line: &str, handed: u32, refused: u32, given_back: u32) -> String {
    let mut text = format!("{line}; {handed} files handed over");
    if refused > 0 {
        text.push_str(&format!(", and {refused} the game did not take and got its own instead"));
    }
    if given_back > 0 {
        text.push_str(&format!("; {given_back} of the game's own pictures were taken first and freed, so that no second copy stays in memory"));
    }
    text
}

/// What was decided for the last map that began to load, with how the handing over went so
/// far. For the log at the start of a match; main thread.
pub fn report() -> Option<String> {
    let line = lock(&LAST).clone()?;
    if !active() {
        return Some(line);
    }
    Some(outcome(&line, HANDED.load(Ordering::Acquire), REFUSED.load(Ordering::Acquire), GIVEN_BACK.load(Ordering::Acquire)))
}

/// Whether the game refused a built file for the map that is loaded.
pub fn refused() -> u32 {
    REFUSED.load(Ordering::Acquire)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn table(names: &[&str]) -> Table {
        Table {
            files: names.iter().map(|n| File { game: format!("{IN_GAME}{n}"), ours: CString::new(format!("C:\\built\\{n}")).unwrap() }).collect(),
            units: vec!["orc: grunt".to_string()],
            left: Vec::new(),
        }
    }

    #[test]
    fn a_request_is_matched_by_the_end_of_its_path_however_it_is_written() {
        let t = table(&["units_orc_common_sprites.json", "units_orc_common_sprites.png"]);
        // the description, as the game asks for it
        assert_eq!(t.find(&normal(b"Art/hd/unit/units_orc_common_sprites.json\0rest")), Some(0));
        // the picture, by its whole path with both kinds of stroke
        assert_eq!(t.find(&normal(b"C:\\Games\\W2\\x86\\data\\Art/hd/unit/units_orc_common_sprites.png")), Some(1));
        assert_eq!(t.find(&normal(b"ART\\HD\\UNIT\\UNITS_ORC_COMMON_SPRITES.PNG")), Some(1));
        // not another side's, not the masks, not a file that only ends alike
        assert_eq!(t.find(&normal(b"Art/hd/unit/units_human_common_sprites.json")), None);
        assert_eq!(t.find(&normal(b"Art/hd/unit/units_orc_common_masks.png")), None);
        assert_eq!(t.find(&normal(b"C:\\x\\smart/hd/unit/units_orc_common_sprites.png")), None);
        // and never the built file itself
        assert_eq!(t.find(&normal(b"C:\\Users\\me\\Saved Games\\Warcraft2Remastered\\w2r\\plugins\\w1r-port\\data\\units\\units_orc_common_sprites.png")), None);
        assert_eq!(t.find(""), None);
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
    fn a_game_started_from_its_own_folder_is_asked_as_it_asks() {
        assert_eq!(Spelling::new(r"C:\Games\W2R\x86", r"c:/games/w2r/x86/"), None);
        // a real name the game could not be passed as it is: left alone
        assert_eq!(Spelling::new(r"C:\link\x86", "C:\\Jeux\\Rem\u{e9}\\x86"), None);
        assert_eq!(Spelling::new(r"C:\link\x86", ""), None);
        assert_eq!(Spelling::new("", r"C:\real\x86"), None);
    }

    #[test]
    fn the_outcome_says_what_was_handed_over_and_what_was_freed_first() {
        assert_eq!(outcome("units: yes", 4, 0, 0), "units: yes; 4 files handed over");
        assert_eq!(outcome("units: yes", 3, 1, 0), "units: yes; 3 files handed over, and 1 the game did not take and got its own instead");
        assert!(outcome("units: yes", 4, 0, 2).ends_with("; 2 of the game's own pictures were taken first and freed, so that no second copy stays in memory"));
    }

    #[test]
    fn the_stamp_is_read_and_anything_else_in_it_is_passed_over() {
        let stamp = read_stamp("Built by the tool.\nNot to be passed on.\nstock\tunits_orc_common_sprites.json\t150640\nstock\tunits_orc_common_sprites.png\t54728408\nstock\tbroken\tmany\nunits\torc\tgrunt,peon\n");
        assert_eq!(
            stamp.lots,
            vec![Lot { label: "orc: grunt, peon".to_string(), stock: vec![("units_orc_common_sprites.json".to_string(), 150640), ("units_orc_common_sprites.png".to_string(), 54728408)] }]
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
        assert_eq!(table.find(&normal(b"C:\\Games\\W2\\x86\\data\\Art\\hd\\HUD\\Portrait-face.png")), Some(1));
        assert_eq!(table.find(&normal(b"Art\\hd\\HUD\\Portrait-face.json")), None);
        assert_eq!(table.find(&normal(b"C:\\Games\\W2\\x86\\data\\Art\\classic\\HUD\\Portrait-face.png")), None);
        // and never the built file itself
        assert_eq!(table.find(&normal(table.files[1].ours.to_bytes())), None);
        // a copy of the game whose portrait sheet was replaced: the units are still handed over
        std::fs::write(hud.join("Portrait-face.png"), b"12345").unwrap();
        let table = prepare(&ours, &game).expect("the units' lot is in place");
        assert_eq!(table.units, vec!["orc: grunt".to_string()]);
        assert_eq!(table.files.len(), 1);
        assert!(table.left.len() == 1 && table.left[0].starts_with("portraits: the game's Art/hd/HUD/Portrait-face.png is not the file it was built from"), "{:?}", table.left);
        let line = set(Ok(table), true, 0);
        assert!(line.contains("ready, 1 files (orc: grunt); left out, so the game's own are used there: portraits:"), "{line}");
        set(Err("the test is over".to_string()), false, 0);
        let _ = std::fs::remove_dir_all(&ours);
        let _ = std::fs::remove_dir_all(&game);
    }

    #[test]
    fn files_are_handed_over_only_when_everything_is_known_to_be_right() {
        let units = ["orc: grunt".to_string()];
        let ours = Some("C:\\Games\\x86\\Maps\\0 Warcraft I port\\W1 orc01.pud");
        let (yes, line) = decision(true, Ok(&units), ours, false, Some(false));
        assert!(yes && line.contains("handed over for this map (orc: grunt)"), "{line}");
        for (enabled, ready, map, saved, networked, why) in [
            (false, Ok(&units[..]), ours, false, Some(false), "switch is off"),
            (true, Ok(&units[..]), Some("C:\\Games\\x86\\Maps\\Garden of war.pud"), false, Some(false), "not one of the port's maps"),
            (true, Ok(&units[..]), None, false, Some(false), "could not be looked at"),
            (true, Ok(&units[..]), ours, true, Some(false), "a saved game"),
            (true, Ok(&units[..]), ours, false, Some(true), "multiplayer"),
            (true, Ok(&units[..]), ours, false, None, "could not tell"),
            (true, Err("no sheets have been built yet"), ours, false, Some(false), "no sheets have been built yet"),
        ] {
            let (yes, line) = decision(enabled, ready, map, saved, networked);
            assert!(!yes && line.contains(why) && line.starts_with("units: the game's own pictures"), "{line}");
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
}
