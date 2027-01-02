//! The Warcraft I port's own plugin for the W2R Mod Loader.
//!
//! Decided on 2026-11-29: rules that a map cannot carry are worked round in a plugin of our own
//! until the loader's author has answered, and each is then moved to wherever suits it best.
//! The terms are in `docs/w1r-port-broader-plan-vs-odinwar1.md`: rules and not art, Warcraft I
//! maps only, single player first, a switch on the options screen, every change undone when the
//! match ends.
//!
//! **Since 0.3.0 the plugin changes what the game draws, and nothing else:** on the port's maps
//! in single player it hands the game built copies of its own sheets of units with Warcraft I's
//! units in them (`swap.rs`; Maxx444's decision of 2026-12-06). No rule is changed yet, and no
//! file of the game's is touched. **Since 0.3.1** the game's own sheet is taken and freed before
//! a built one is loaded in its place, pictures are asked for by the game folder's real name
//! where the game was started through a link, and the log says how full the game's memory is
//! when a map begins to load (`memory.rs`): a loading failed for want of room on 2026-12-06. At the start of a match it reads which map is played and whether other machines are in the
//! match, and logs whether it would act. With its probe switched on it also writes what it can
//! read of the game's named tables into the match's file in its log folder, which is how the
//! tables the next versions need are learned. It also logs, at the start of a match and again
//! on the first frame drawn, what a Town Hall's full hit points are in the game's table and what
//! a hall standing on the map has: that is the check of how early a plugin gets its turn.
//!
//! Since 0.2.1 the probe reads the unit data to its end and follows every command card to its
//! buttons. The building cards lie outside the game's program, where the loader's read does not
//! go, so the buttons are read through Windows (`read_at`). That only reads.
//!
//! Since 0.2.2 the probe also writes down the game's looks: which sprite each unit type and each
//! worker with a load is drawn from (`probe_looks`). Those tables have no name with the loader,
//! so they too are read through Windows, at places traced in the game's program. That only reads.
//!
//! Since 0.2.0 it can also watch the game's file reads (`reads.rs`), which is the first step of
//! handing the game Warcraft I's files in memory (decided on 2026-12-02). That needs the
//! `hooks.raw` permission. The watcher looks only: every request is passed on as it came. It is
//! off until its switch is turned on.
//!
//! Since 0.2.3 everything the plugin writes down goes into a folder of its own in the loader's
//! `logs` folder, `logs\w1r-port\` (`journal.rs`, by Maxx444's rules of 2026-12-06): a log for
//! each launch of the game, named by its time, with the launch's list of file reads beside it,
//! and a file for each match with the match's lines and the game's tables. The loader's log
//! gets one line that says where the launch's log is, and warnings; nothing else. The writing
//! has one switch, "Debug Log", on the plugin's card in the plugin manager (`on_ui`), and not
//! on the game's options screen: while it is off the plugin writes nothing down and does not
//! watch file reads. The card also has a "Clean up match logs" button, which asks before it
//! deletes anything. The three older switches stay on the options screen for the time being,
//! and count while the debug log is on.
//!
//! Since 0.2.4 the watcher also sees the HD pictures the game loads, the sheets of units among
//! them (`StbiLoad`, see `reads.rs`). It is the look before a version that hands the game
//! Warcraft I's units on the port's maps in single player (Maxx444, 2026-12-06: units first).
//! That only looks too.
//!
//! **Since 0.4.0 the terrain is handed over too**, by the kind of map (`swap.rs`; Maxx444,
//! 2026-12-07): a forest or swamp map follows the tileset chosen on the setup screen (Warcraft
//! I's forest and swamp, and the forest in Warcraft II's colours for Winter and Wasteland), and
//! a dungeon map is the dungeon whatever was chosen. With that the port needs no changed file
//! of the game's.
//!
//! 0.4.1 is for what Maxx444's first matches with 0.4.0 showed (2026-12-09: from the fourth map
//! loaded in one launch the units were pieces of other pictures). The game was short of memory
//! because sheets the loader had got ready under the game folder's other name were never taken
//! (`reads.rs`), and a built sheet the game then did not take left its description behind
//! (`swap.rs`, `Turns`). Both are answered, and the report of a match's handing over now
//! begins with its counts, which a long line used to lose.
//!
//! 0.4.2 is for the game's build 1.0.2.3110 (2026-12-09): the loading of a picture is at
//! another place in that program, and `plugin.json` names both builds. Nothing else changed.
//!
//! 0.4.3 is for the memory that filled on Warcraft II's own maps in a game started through a
//! link (2026-12-12): there too a big sheet is now taken under both of the folder's names.
//!
//! 0.5.0 can write down how the game decides that a match is over (`mission_log.rs`), behind a
//! switch on the plugin's card that is off. It changes nothing. 0.5.1 adds the check of the map's
//! goal that the game has chosen, which is what ends a match in single player.
//!
//! **0.6.0 is the first that changes a rule** (`goals.rs`): on the port's maps in single player a
//! match is won and lost by Warcraft I's rules, where the map's data file (`.w1r`) is beside it.
//!
//! **0.13.0 brings Warcraft I's own pictures to the port's menu screens** (`art.rs`), its sounds and its
//! names of units and buttons to the port's maps (`hearing.rs`, `naming.rs`), and reads a briefing
//! aloud. All are read from the player's own Warcraft I Remastered while the game runs, no file of
//! either game's is changed, and each has a switch on the plugin's card. 0.14.0 lays the menu screens
//! out after Warcraft I's own, and lights up what the mouse is on.

pub mod art;
pub mod briefing;
pub mod campaign;
pub mod enemy;
pub mod goals;
pub mod hearing;
mod hudlines;
pub mod journal;
pub mod loadscreen;
pub mod logic;
pub mod memory;
pub mod menu;
#[cfg(target_arch = "x86")]
mod room;
pub mod mind;
pub mod mission_log;
pub mod names;
pub mod music;
mod musicrow;
pub mod naming;
pub mod objectives;
pub mod reads;
pub mod record;
mod savelist;
pub mod sounds;
pub mod swap;
#[cfg(target_arch = "x86")]
pub mod w2back;

use core::ffi::c_void;
use core::sync::atomic::{AtomicBool, AtomicPtr, Ordering};
use journal::Area;
use std::sync::Mutex;
use std::time::{Duration, Instant};
use logic::{Hall, Seen};
use w2r_abi::*;

static HOST: AtomicPtr<W2rHost> = AtomicPtr::new(core::ptr::null_mut());
/// Set at the start of a match; the first frame drawn after it takes it back.
static FIRST_FRAME_DUE: AtomicBool = AtomicBool::new(false);

/// Warcraft II's unit types for the two halls, and the loader's name for the table of full hit
/// points. The table is taken to hold two bytes for each unit type, as the game's unit data
/// does; the probe file shows whether that is right.
const HALLS: [u32; 2] = [74, 75];
const FULL_HIT_POINTS: &str = "UnitTypeMaxHp";

/// The settings' keys.
const ENABLED: &str = "enabled";
const PROBE: &str = "probe";
const WATCH_READS: &str = "watch_reads";
/// The debug log's switch. It is stored like the others but not declared, so it is on the
/// plugin's card in the plugin manager only and never on the game's options screen.
const DEBUG_LOG: &str = "debug_log";
/// The switch of `mission_log`, on the plugin's card only, as the debug log's is.
const LOG_MATCH_END: &str = "log_match_end";
/// What of Warcraft I's is shown and heard besides units and terrain, each with its box on the
/// plugin's card only, as the debug log's: key, label. All are on at first.
const DRESS: [(&str, &str); 5] = [
    ("menu_pictures", "Warcraft I's pictures in its menu"),
    ("briefings_aloud", "Read Warcraft I's briefings aloud"),
    ("w1_sounds", "Warcraft I's sounds on its maps"),
    // Warcraft I has none for these three (Maxx444, 2026-12-30: the player decides)
    ("w2_farm_mill_mine", "Farms, lumber mills and gold mines keep Warcraft II's sounds"),
    ("w1_names", "Warcraft I's names of units and buttons on its maps"),
];
/// Warcraft I's computer player: key, label, and whether it is on at first. On the card only as well.
const COMPUTER: [(&str, &str, bool); 2] = [
    ("w1_computer", "Warcraft I's computer player on its maps", true),
    ("w1_computer_still", "Test: that computer player gives no orders", false),
];
const DRESS_HINT: &str = "These need Warcraft I Remastered on this computer. Nothing of it is copied or changed.";

/// The rows on the plugin's card. The loader takes 128 bytes a text at most.
const DEBUG_BOX: &str = "Debug Log";
const DEBUG_HINT: &str = "Writes what the plugin sees into w2r\\logs\\w1r-port";
const MATCH_END_BOX: &str = "Log Match End (research)";
const MATCH_END_HINT: &str = "Counts how the game checks who has won, on the port's maps. Needs Debug Log on. Changes nothing.";
const CLEAN_BUTTON: &str = "Clean up match logs";
const CLEAN_NO: &str = "No, keep them";
const CLEAN_YES: &str = "Yes, delete them";
const CLEAN_NONE: &str = "There are no match logs to delete.";
const CLEAN_KEPT: &str = "Nothing was deleted.";
/// How long the card's question stands before it is taken back unanswered, and how long after
/// it is put that an answer is first taken: a click that is still held from the button that
/// put the question must never answer it.
const CLEAN_ASKS_FOR: Duration = Duration::from_secs(30);
const CLEAN_ANSWER_AFTER: Duration = Duration::from_millis(600);

/// The campaigns' rows on the card.
const IMPORT_BUTTON: &str = "Import Warcraft I progress";
const RESET_BUTTON: &str = "Reset campaign progress";
const RESET_QUESTION: &str = "Are you sure? Both campaigns start over, and every mission counts as not won again.";
const RESET_NO: &str = "No, keep my progress";
const RESET_YES: &str = "Yes, reset it";
const RESET_NONE: &str = "No mission has been won or lost yet.";
const RESET_KEPT: &str = "The progress was kept.";
const RESET_DONE: &str = "Both campaigns start over.";

enum Reset {
    Idle,
    Asking(Instant),
    Said(String),
}

static RESET: Mutex<Reset> = Mutex::new(Reset::Idle);
/// Which side's missions are open on the card.
static CAMPAIGN_OPEN: [AtomicBool; 2] = [const { AtomicBool::new(false) }; 2];

/// What the card says when the progress cannot be read or reset, cut to what a row takes.
fn campaign_trouble(why: &str) -> String {
    format!("Campaign progress: {why}").chars().filter(char::is_ascii).take(128).collect()
}

/// Where the clean-up of match logs on the plugin's card stands.
enum CleanUp {
    Idle,
    /// The question is on the card: delete this many files of this many bytes?
    Asking { files: usize, bytes: u64, since: Instant },
    /// The last answer's outcome, shown above the button.
    Said(String),
}

static CLEAN_UP: Mutex<CleanUp> = Mutex::new(CleanUp::Idle);

/// A count of bytes as a person reads it.
fn size_text(bytes: u64) -> String {
    if bytes >= 1024 * 1024 {
        format!("{:.1} MB", bytes as f64 / (1024.0 * 1024.0))
    } else {
        format!("{} KB", bytes.div_ceil(1024))
    }
}

/// The question the card puts before anything is deleted.
fn clean_question(files: usize, bytes: u64) -> String {
    format!("Delete {files} match log file{} ({})? They cannot be brought back.", if files == 1 { "" } else { "s" }, size_text(bytes))
}

/// What the card says after a clean-up.
fn clean_answer(gone: usize, left: usize) -> String {
    match left {
        0 => format!("Deleted {gone} match log file{}.", if gone == 1 { "" } else { "s" }),
        _ => format!("Deleted {gone} match log file{}; {left} could not be deleted.", if gone == 1 { "" } else { "s" }),
    }
}

/// The names the loader gives the two things the frame reads at the start of a match.
const MAP_PATH: &str = "SelectedMapPath";
/// Says whether the path counts (`logic::held`).
const MAP_ID: &str = "SelectedMapId";
const NETWORKED: &str = "NetworkedMatch";

/// The game's tables the probe writes down, by the names the loader publishes. Reading is the
/// loader's safe call: a read that goes wrong reports so and never harms the game.
const PROBED: &[&str] = &[
    MAP_PATH,
    NETWORKED,
    "ProductionRequirements",
    "ProductionChecks",
    "CommandCardTable",
    "CardTable",
    "AllowedUnits",
    "AllowedUpgrades",
    "AllowedSpells",
    "UnitTypeFlags",
    "UnitTypeMaxHp",
    "UnitTypeFootprint",
    "UnitIconTable",
    "HudPortraitByType",
    "UnitVoiceTable",
    "SpellManaCost",
    "UpgradeGold",
    "UpgradeTimes",
    "UpgradeLevels",
    "PlayerRaces",
    "MapTileset",
    "GameSettingsFlags",
];
const PROBE_BYTES: usize = 512;
const CARD_TABLE: &str = "CardTable";

/// How much of a table the probe writes down. The lengths come from the probe files of
/// 2026-12-03 and 2026-12-05 (`docs/formats.md`, "The game's tables at the start of a match"):
/// each runs to where the next thing begins.
fn probe_bytes(name: &str) -> usize {
    match name {
        // the unit data from the hit points to its end: cost, size, range, armor, damage,
        // missile, flags and what follows them, up to where the upgrade times begin
        "UnitTypeMaxHp" => 4328,
        // the times of the 52 upgrades and, after them, their cost, picture, group and flags
        "UpgradeTimes" => 836,
        // not understood yet: everything up to the next named table
        "UpgradeLevels" => 1476,
        // the card pictures of the 110 unit types, up to where the cards' buttons begin
        "UnitIconTable" => 1768,
        CARD_TABLE | "ProductionRequirements" | "ProductionChecks" => 4096,
        // the same place as CardTable: enough to show that it is
        "CommandCardTable" => 64,
        _ => PROBE_BYTES,
    }
}

/// The game's routine that frees memory, by the name the loader publishes: `void(__cdecl*)(void* p)`.
/// A picture of the game's is freed with it before a built one is loaded in its place (`reads.rs`).
const FREE: &str = "CrtFree";

/// Routines of the game whose names the probe only looks up, to learn whether the loader gives
/// them to a plugin by name. Nothing is read from them and the probe hooks nothing. The first
/// three are the ones the loader itself hooks to serve extension art (its log says so) and the
/// ones the watcher in `reads.rs` hooks; the next four are other routines of a map load; the
/// rest belong to the plugin's later jobs.
const LOOKED_UP: &[&str] = &[
    "SFileOpen",
    "TextureFileRead",
    "GameMapInit",
    "ScenarioLoad",
    "LoadMapFile",
    "GrpLoad",
    "LoadAtlas",
    "StbiLoad",
    FREE,
    "TrainRequirement",
    "MissionWon",
    "MissionLost",
    "CheckMatchEnd",
];

fn s(text: &str) -> W2rStr {
    W2rStr { ptr: text.as_ptr().cast(), len: text.len() as u32 }
}

fn host() -> Option<&'static W2rHost> {
    unsafe { HOST.load(Ordering::Acquire).as_ref() }
}

/// Says something in the loader's log, and in the plugin's own as well. Only for the one line
/// that says the plugin is loaded and where its debug log is, and for warnings.
fn log(h: &W2rHost, level: u32, text: &str) {
    // the loader takes 512 bytes a line at most
    let mut end = text.len().min(500);
    while !text.is_char_boundary(end) {
        end -= 1;
    }
    unsafe { (h.log)(h.token, level, s(&text[..end])) };
    if level >= W2R_LOG_WARN {
        journal::note(Area::Plugin, &format!("warning: {text}"));
    } else {
        journal::note(Area::Plugin, text);
    }
}

/// Says something in the launch's debug log only (in the plugin's folder in the loader's
/// `logs`), which is where everything but warnings goes. While that log is switched off, or
/// cannot be written, it is not said anywhere: it never goes to the loader's log instead.
fn note(area: Area, text: &str) {
    journal::note(area, text);
}

/// Says something in the file of the match that is being played, under the same terms.
fn match_note(area: Area, text: &str) {
    journal::match_note(area, text);
}

/// A switch of the plugin's own, as stored; `default` where it was never stored or cannot be read.
fn setting(h: &W2rHost, key: &str, default: bool) -> bool {
    let mut value: i64 = 0;
    match unsafe { (h.settings_get_i64)(h.token, s(key), &mut value) } {
        W2R_OK => value != 0,
        _ => default,
    }
}

/// Whether the loader knows a name, without reading anything at it.
fn known(h: &W2rHost, name: &str) -> &'static str {
    let mut handle: W2rHandle = 0;
    match unsafe { (h.symbol_lookup)(h.token, s(name), &mut handle) } {
        W2R_OK => "the loader knows this name",
        W2R_E_NOT_FOUND => "the loader has no such name",
        W2R_E_DENIED => "not allowed (the game.read permission was not given)",
        _ => "the name could not be looked up",
    }
}

/// The loader's handle for one of the game's names, or why there is none.
fn lookup(h: &W2rHost, name: &str) -> Result<W2rHandle, &'static str> {
    let mut handle: W2rHandle = 0;
    match unsafe { (h.symbol_lookup)(h.token, s(name), &mut handle) } {
        W2R_OK => Ok(handle),
        W2R_E_DENIED => Err("not allowed (the game.read permission was not given)"),
        W2R_E_NOT_FOUND => Err("the loader has no such name"),
        _ => Err("the name could not be looked up"),
    }
}

/// One read of the loader's, `at` bytes into a named table. 4096 bytes at most.
fn read_part(h: &W2rHost, handle: W2rHandle, at: usize, len: usize) -> Result<Vec<u8>, &'static str> {
    let mut bytes = vec![0u8; len.min(W2R_MAX_READ_BYTES as usize)];
    match unsafe { (h.symbol_read)(h.token, handle, at as u32, bytes.as_mut_ptr().cast::<c_void>(), bytes.len() as u32) } {
        W2R_OK => Ok(bytes),
        W2R_E_INVALID => Err("the read was refused (not readable memory, or not a table)"),
        _ => Err("the read failed"),
    }
}

/// Up to `len` bytes of one of the game's named tables (4096 at most), or how the read failed.
fn read(h: &W2rHost, name: &str, len: usize) -> Result<Vec<u8>, &'static str> {
    read_part(h, lookup(h, name)?, 0, len)
}

/// `len` bytes of a named table, in as many of the loader's reads as that takes. The second value
/// is false when a later read was refused: the bytes then stop where the last good read ended.
fn read_long(h: &W2rHost, name: &str, len: usize) -> Result<(Vec<u8>, bool), &'static str> {
    let handle = lookup(h, name)?;
    let step = W2R_MAX_READ_BYTES as usize;
    let mut bytes = read_part(h, handle, 0, len.min(step))?;
    while bytes.len() < len {
        match read_part(h, handle, bytes.len(), (len - bytes.len()).min(step)) {
            Ok(more) => bytes.extend_from_slice(&more),
            Err(_) => return Ok((bytes, false)),
        }
    }
    Ok((bytes, true))
}

/// Where one of the game's names is in this run of the game. The loader gives it under the
/// `hooks.raw` permission. The probe only writes it down, so that a place a card points at can
/// be told from one in the game's own program.
fn address(h: &W2rHost, name: &str) -> Option<usize> {
    let handle = lookup(h, name).ok()?;
    let mut at: usize = 0;
    (unsafe { (h.symbol_address)(h.token, handle, &mut at) } == W2R_OK).then_some(at)
}

/// `len` bytes at a place in the game's memory, or nothing if they cannot be read. The loader's
/// own read stays inside the game's program, and the building cards are not there: they are
/// built somewhere else while the game runs. So this asks Windows for the copy
/// (`ReadProcessMemory` on the game itself), which answers no for memory that cannot be read
/// where a plain read would bring the game down. Nothing is written anywhere.
fn read_at(at: usize, len: usize) -> Option<Vec<u8>> {
    #[link(name = "kernel32")]
    extern "system" {
        fn GetCurrentProcess() -> *mut c_void;
        fn ReadProcessMemory(process: *mut c_void, base: *const c_void, buffer: *mut c_void, size: usize, read: *mut usize) -> i32;
    }
    if at == 0 || len == 0 {
        return None;
    }
    let mut bytes = vec![0u8; len];
    let mut got: usize = 0;
    let ok = unsafe { ReadProcessMemory(GetCurrentProcess(), at as *const c_void, bytes.as_mut_ptr().cast::<c_void>(), len, &mut got) };
    (ok != 0 && got == len).then_some(bytes)
}

fn declare(h: &W2rHost, key: &str, default: bool, label: &str, description: &str) {
    if h.struct_size < W2R_HOST_SETTINGS_DECLARE_SIZE {
        return; // an older loader: the switches keep their defaults
    }
    let def = W2rSettingDef {
        struct_size: W2R_SETTING_DEF_V1_SIZE,
        kind: W2R_SETTING_BOOL,
        default_int: default as i64,
        min: 0,
        max: 0,
        flags: 0,
        choice_count: 0,
        choices: core::ptr::null(),
        reserved: 0,
        key: s(key),
        label: s(label),
        description: s(description),
        category: s("Warcraft I Port"),
        subcategory: s(""),
        default_str: s(""),
        active_when: s(""),
    };
    if unsafe { (h.settings_declare)(h.token, &def) } != W2R_OK {
        log(h, W2R_LOG_WARN, &format!("the setting '{key}' could not be put on the options screen"));
    }
}

/// A hall's full hit points as the game's table has them now.
fn hall_full(h: &W2rHost) -> Option<u16> {
    let at = HALLS[0] as usize * 2;
    read(h, FULL_HIT_POINTS, at + 2).ok().map(|bytes| u16::from_le_bytes([bytes[at], bytes[at + 1]]))
}

/// A hall standing on the map, among the units the local player may know about.
fn hall_placed(h: &W2rHost) -> Hall {
    if h.struct_size < W2R_HOST_UNITS_SIZE {
        return Hall::Unlisted("this loader cannot list units");
    }
    for type_id in HALLS {
        let query = W2rUnitQuery { struct_size: core::mem::size_of::<W2rUnitQuery>() as u32, owners: 0, type_id, flags_all: 0, flags_none: 0 };
        let mut found = [W2rUnit::default(); 4];
        let mut total: u32 = 0;
        match unsafe { (h.units_query)(h.token, &query, found.as_mut_ptr(), found.len() as u32, &mut total) } {
            W2R_OK if total > 0 => return Hall::Found { type_id, owner: found[0].owner, hit_points: found[0].hp },
            W2R_OK => {}
            W2R_E_STATE => return Hall::Unlisted("the game says no match is running"),
            W2R_E_DENIED => return Hall::Unlisted("the game.read permission was not given"),
            _ => return Hall::Unlisted("the list could not be had"),
        }
    }
    Hall::Missing
}

/// Called by the loader for every frame of a match. Nothing is drawn: the first frame after a
/// match starts is only the second moment at which the hall is looked at.
unsafe extern "C" fn on_frame(overlay: *const W2rOverlay) {
    if FIRST_FRAME_DUE.swap(false, Ordering::AcqRel) {
        if let Some(h) = host() {
            match_note(Area::Match, &logic::hall_line("the first frame", hall_full(h), &hall_placed(h)));
            reads::mark("the first frame of the match is drawn");
            write_reads(h);
        }
    }
    if let Some(h) = host() {
        mission_log::frame(h);
        count_mission(h);
        music::tick(h);
    }
    if let Some(overlay) = unsafe { overlay.as_ref() } {
        briefing::draw(overlay);
    }
}

/// What the plugin can tell about the match that is starting.
fn look(h: &W2rHost) -> Seen {
    Seen {
        map: read(h, MAP_ID, 2).ok().and_then(|id| {
            let path = read(h, MAP_PATH, 512).ok()?;
            Some(logic::held(u16::from_le_bytes([id[0], id[1]]), || logic::text(&path)))
        }),
        // One byte is taken as the answer. How wide the game's flag really is will show in the
        // probe file; until that is read, "not single player" is the safe way to be wrong.
        networked: read(h, NETWORKED, 4).ok().map(|bytes| bytes[0] != 0),
        enabled: setting(h, ENABLED, true),
    }
}

/// Writes what can be read of each probed table into the match's file, one after another.
fn probe(h: &W2rHost, seen: &Seen) {
    if !journal::in_match() {
        return; // no match file: the debug log is off, or the file could not be made
    }
    let put = |text: &str| -> bool { journal::match_put(text) };
    let mut written = put(&format!(
        "\nWarcraft I Port plugin {}: what it can read at the start of a match.\n{}\n{}\n\n",
        env!("CARGO_PKG_VERSION"),
        seen.line(),
        logic::hall_line("match start", hall_full(h), &hall_placed(h))
    ));
    let mut found = 0;
    for name in PROBED {
        let text = match read_long(h, name, probe_bytes(name)) {
            Ok((bytes, whole)) => {
                found += 1;
                logic::dump(name, if whole { "read" } else { "read in part (a later read was refused)" }, &bytes)
            }
            Err(why) => logic::dump(name, why, &[]),
        };
        written &= put(&text) && put("\n");
    }
    written &= probe_cards(h, &put);
    written &= probe_looks(&put);
    written &= put("Routines, looked up by name only (nothing is read, and the probe hooks nothing):\n");
    for name in LOOKED_UP {
        written &= put(&format!("  {name}: {}\n", known(h, name)));
    }
    written &= put("\n");
    let outcome = if written { "written" } else { "only partly written" };
    match_note(Area::Probe, &format!("{found} of {} tables read; they are {outcome} above this line", PROBED.len()));
}

/// Writes every card's buttons into the probe file: the card table says for each unit type how
/// many buttons its card has and where they are, and each different card is read from there.
/// False if something could not be written.
fn probe_cards(h: &W2rHost, put: &dyn Fn(&str) -> bool) -> bool {
    let table = match read(h, CARD_TABLE, logic::CARDS * logic::CARD_ENTRY_BYTES) {
        Ok(bytes) => bytes,
        Err(why) => return put(&format!("Cards: the card table could not be read ({why})\n\n")),
    };
    let cards = logic::cards(&table);
    let place = match address(h, CARD_TABLE) {
        Some(at) => format!("at 0x{at:08X}"),
        None => "at a place the loader did not give".to_string(),
    };
    let mut written = put(&format!(
        "Cards: {CARD_TABLE} is {place} in this run of the game. Its {} entries name {} different cards; each card's buttons follow, read from where its entry points, {} bytes a button.\n",
        table.len() / logic::CARD_ENTRY_BYTES,
        cards.iter().filter(|c| c.followed()).count(),
        logic::BUTTON_BYTES
    ));
    let mut bare: Vec<String> = Vec::new();
    for card in &cards {
        let text = if card.followed() {
            match read_at(card.at as usize, card.bytes()) {
                Some(bytes) => {
                    let (name, outcome) = card.head("read");
                    logic::dump(&name, &outcome, &bytes)
                }
                None => {
                    let (name, outcome) = card.head("not readable");
                    logic::dump(&name, &outcome, &[])
                }
            }
        } else if card.buttons == 0 {
            bare.extend(card.entries.iter().map(|n| n.to_string()));
            continue;
        } else {
            let (name, outcome) = card.head("not followed (these cannot be a card's numbers)");
            logic::dump(&name, &outcome, &[])
        };
        written &= put(&text);
    }
    written & put(&format!("Entries without buttons: {}\n\n", if bare.is_empty() { "none".to_string() } else { bare.join(" ") }))
}

/// Where the game's program is loaded in this run: Windows' answer for the program the plugin
/// runs inside. The places in `logic` are counted from here.
fn game_base() -> usize {
    #[link(name = "kernel32")]
    extern "system" {
        fn GetModuleHandleW(name: *const u16) -> *mut c_void;
    }
    unsafe { GetModuleHandleW(core::ptr::null()) as usize }
}

/// Writes the game's looks into the probe file: the table of the looks' sprites, the two lists
/// that say which file each look is, and one line for every look that has a sprite. These have
/// no name with the loader, so they are read through Windows at the places the trace of the
/// program gave (`read_at`, which answers no where there is nothing to read). That only reads.
/// False if something could not be written.
fn probe_looks(put: &dyn Fn(&str) -> bool) -> bool {
    let base = game_base();
    let Some(table) = read_at(base + logic::LOOK_TABLE_AT, logic::LOOKS * 4) else {
        return put(&format!("Looks: the look table could not be read (the game's program is at 0x{base:08X})\n\n"));
    };
    let common = read_at(base + logic::COMMON_LOOKS_AT, logic::LOOKS * 2);
    let loaded = read_at(base + logic::LOOKS_LOADED_AT, 1).map(|b| b[0]);
    let tileset_at = read_at(base + logic::TILESET_LOOKS_AT, 4).and_then(|b| logic::pointer(&b, 0)).unwrap_or(0);
    let tileset = read_at(tileset_at as usize, logic::LOOKS * 2);
    let mut written = put(&format!(
        "Looks: the game's program is at 0x{base:08X}; the looks that do not change with the tileset are {}; the tileset's list is {}.\n",
        match loaded {
            Some(0) => "not loaded yet in this run".to_string(),
            Some(n) => format!("loaded (the game's mark is {n})"),
            None => "of unknown state (the mark could not be read)".to_string(),
        },
        if tileset_at == 0 { "not set".to_string() } else { format!("at 0x{tileset_at:08X}") }
    ));
    written &= put(&logic::loaded_workers_line(common.as_deref()));
    written &= put(&logic::dump("LookTable", "read", &table));
    for (name, list) in [("CommonLooks", &common), ("TilesetLooks", &tileset)] {
        written &= match list {
            Some(bytes) => put(&logic::dump(name, "read", bytes)),
            None => put(&logic::dump(name, "not readable", &[])),
        };
    }
    let mut with_sprite = 0;
    for look in 0..logic::LOOKS {
        let at = logic::pointer(&table, look).unwrap_or(0);
        if at != 0 {
            with_sprite += 1;
            let head = read_at(at as usize, logic::SPRITE_HEAD_BYTES);
            written &= put(&logic::look_line(look, at, common.as_deref(), tileset.as_deref(), head.as_deref()));
        }
    }
    written & put(&format!("Looks with a sprite: {with_sprite} of {}.\n\n", logic::LOOKS))
}

/// Writes the list of file reads out, if any were ever watched, and says so in the log. While
/// the debug log is switched off nothing is written.
fn write_reads(h: &W2rHost) {
    if journal::on() {
        write_reads_now(h);
    }
}

/// The same, whatever the debug log's switch says: for the list's last state when the watching
/// stops.
fn write_reads_now(h: &W2rHost) {
    match reads::write() {
        Some(Ok(line)) => note(Area::Reads, &line),
        // with the debug log off there is no file to write to, and that is no fault
        Some(Err(line)) if journal::on() => log(h, W2R_LOG_WARN, &line),
        _ => {}
    }
}

/// The folder the game's program is in (`...\x86`).
fn game_folder() -> Option<std::path::PathBuf> {
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetModuleFileNameW(module: *mut c_void, buffer: *mut u16, size: u32) -> u32;
    }
    let mut buffer = [0u16; 1024];
    let length = unsafe { GetModuleFileNameW(core::ptr::null_mut(), buffer.as_mut_ptr(), buffer.len() as u32) } as usize;
    let file = (length > 0 && length < buffer.len()).then(|| std::path::PathBuf::from(String::from_utf16_lossy(&buffer[..length])))?;
    Some(file.parent()?.to_path_buf())
}

/// The game folder's two names, where the game was started through a link to its folder
/// (`swap::Spelling`); nothing where it was started from the folder itself.
fn link_spelling() -> Option<swap::Spelling> {
    let started = game_folder()?;
    let real = std::fs::canonicalize(&started).ok()?;
    let real = real.to_str()?;
    // Windows answers with a marker in front of the drive; a folder on another machine is left alone
    let real = real.strip_prefix(concat!(r"\\", "?", r"\")).unwrap_or(real);
    if real.starts_with(r"\\") {
        return None;
    }
    swap::Spelling::new(started.to_str()?, real)
}

/// What there is to hand the game in place of its own sheets of units: the files the port's
/// tool built into the plugin's data folder, checked against the game's own (`swap::prepare`).
fn built_units() -> Result<swap::Table, String> {
    let own = journal::own_file().ok_or("the plugin's own folder could not be found")?;
    let ours = own.parent().ok_or("the plugin's own folder could not be found")?.join("data").join("units");
    let game = game_folder().ok_or("the game's folder could not be found")?.join("data");
    swap::prepare(&ours, &game)
}

/// Puts the hooks in or takes them out, as the two things that use them say: the watcher
/// ("Watch File Reads", under the debug log's switch: while that is off the plugin writes
/// nothing down, so it does not watch either) and the handing over of built sheets of units
/// ("Warcraft I Rules" on, and sheets built). Looks afresh at what is built each time.
fn set_hooks(h: &W2rHost) {
    // sounds and names go by which map is loading, whether pictures are built or not
    let hear = hearing::wanted() || naming::on();
    let plays = set_enemy(h);
    let watch = setting(h, WATCH_READS, false) && journal::on();
    let enabled = setting(h, ENABLED, true);
    let networked_at = address(h, NETWORKED).unwrap_or(0);
    let mut units = swap::set(built_units(), enabled, networked_at);
    reads::set_free(address(h, FREE).unwrap_or(0));
    if swap::wanted() && !reads::can_free() {
        // without it the game's own sheet would stay in memory beside the built one
        units = swap::set(Err("the loader does not give the game's routine that frees a picture (CrtFree)".to_string()), enabled, networked_at);
        log(h, W2R_LOG_WARN, &units);
    }
    if swap::wanted() {
        note(Area::Plugin, &loadscreen::look());
    }
    let spelling = link_spelling();
    if let Some(spelling) = &spelling {
        note(Area::Plugin, &spelling.line());
    }
    reads::set_spelling(spelling);
    if (watch || hear || plays || swap::wanted()) && !reads::hooked() {
        for line in reads::hooks_in(h) {
            match line {
                Ok(line) => note(Area::Plugin, &line),
                Err(line) => log(h, W2R_LOG_WARN, &line),
            }
        }
    }
    if swap::wanted() && !reads::all_in() {
        // a description of one sheet with the picture of another would be worse than neither
        units = swap::set(Err("a routine the handing over needs could not be hooked".to_string()), enabled, networked_at);
        log(h, W2R_LOG_WARN, &units);
    }
    note(Area::Plugin, &units);
    if watch != reads::watching() {
        reads::watch(watch);
        if watch {
            note(Area::Reads, "watching file reads: on");
        } else {
            write_reads_now(h);
            note(Area::Reads, "watching file reads: switched off");
        }
    }
    if !(watch || hear || plays || swap::wanted()) && reads::hooked() {
        let removed = reads::hooks_out(h);
        note(Area::Plugin, &format!("hooks: {removed} taken out (nothing needs them)"));
    }
}

/// Warcraft I's computer player, as its boxes on the card say. Whether it needs to hear of each map that loads.
fn set_enemy(h: &W2rHost) -> bool {
    let [plays, still] = COMPUTER.map(|(key, _, default)| setting(h, key, default));
    match enemy::set(h, setting(h, ENABLED, true) && plays, still) {
        Some(Ok(line)) => note(Area::Plugin, &line),
        Some(Err(line)) => log(h, W2R_LOG_WARN, &line),
        None => {}
    }
    enemy::wanted()
}

/// Counts the match for the campaign once the plugin has judged it. Not done in the check itself,
/// which the game calls in the middle of its own work: a file is written here.
fn count_mission(h: &W2rHost) {
    match goals::outcome().and_then(campaign::judged) {
        Some(Ok(line)) => {
            note(Area::Match, &line);
            match_note(Area::Match, &line);
        }
        Some(Err(why)) => log(h, W2R_LOG_WARN, &format!("campaign: {why}; this match is not kept")),
        None => {}
    }
}

/// Warcraft I's goals and the Objectives box that tells them, as the switch "Warcraft I Rules" says.
fn set_goals(h: &W2rHost) {
    let wanted = setting(h, ENABLED, true);
    match objectives::set(h, wanted) {
        Some(Ok(line)) => note(Area::Plugin, &line),
        Some(Err(line)) => log(h, W2R_LOG_WARN, &line),
        None => {}
    }
    match hudlines::set(h, wanted) {
        Some(Ok(line)) => note(Area::Plugin, &line),
        Some(Err(line)) => log(h, W2R_LOG_WARN, &line),
        None => {}
    }
    goals::set(wanted);
    match menu::set(h, wanted) {
        Some(Ok(line)) => note(Area::Plugin, &line),
        Some(Err(line)) => log(h, W2R_LOG_WARN, &line),
        None => {}
    }
}

/// Warcraft I's pictures in the menu, its sounds and its names, as their boxes on the card say, all
/// of them under the switch "Warcraft I Rules". Before `set_hooks`, which goes by it.
fn set_dress(h: &W2rHost) {
    let on = setting(h, ENABLED, true);
    let [pictures, aloud, sounds, keep, names] = DRESS.map(|(key, _)| setting(h, key, true));
    art::set(on && pictures);
    hearing::set_aloud(on && aloud);
    note(Area::Plugin, &hearing::set(on && sounds, if keep { sounds::NoWarcraftISound::KeepWarcraftII } else { sounds::NoWarcraftISound::Quiet }));
    match naming::set(h, on && names) {
        Some(Ok(line)) => note(Area::Plugin, &line),
        Some(Err(line)) => log(h, W2R_LOG_WARN, &line),
        None => {}
    }
}

/// Their boxes on the card.
fn dress_rows(h: &W2rHost, ui: &W2rUi) {
    let mut changed = false;
    for (key, label, default) in COMPUTER.into_iter().chain(DRESS.map(|(key, label)| (key, label, true))) {
        let mut value = i32::from(setting(h, key, default));
        if unsafe { (ui.checkbox)(ui.ctx, s(label), &mut value) } == 1 {
            changed = true;
            if unsafe { (h.settings_set_i64)(h.token, s(key), i64::from(value != 0)) } != W2R_OK {
                log(h, W2R_LOG_WARN, &format!("the switch '{key}' could not be stored"));
            }
        }
    }
    unsafe { (ui.label)(ui.ctx, s(DRESS_HINT)) };
    if changed {
        set_dress(h);
        set_hooks(h);
    }
}

/// Puts the hook of `mission_log` in or takes it out, as its switch and the debug log's say.
fn set_mission_log(h: &W2rHost) {
    match mission_log::set(h, setting(h, LOG_MATCH_END, false) && journal::on()) {
        Some(Ok(line)) => note(Area::Plugin, &line),
        Some(Err(line)) => log(h, W2R_LOG_WARN, &line),
        None => {}
    }
}

unsafe extern "C" fn on_load(host: *const W2rHost) -> W2rStatus {
    HOST.store(host.cast_mut(), Ordering::Release);
    let Some(h) = (unsafe { host.as_ref() }) else { return W2R_E_STATE };
    reads::note_main_thread();
    // first, so that everything said from here on has its place
    let own_log = journal::begin(setting(h, DEBUG_LOG, true));
    declare(
        h,
        ENABLED,
        true,
        "Warcraft I Rules",
        "On maps made by the Warcraft I port, in single player: win and lose by Warcraft I's goals (needs the .w1r file beside the map), and draw units and terrain with Warcraft I's pictures where they have been built. Uses hooks.",
    );
    declare(
        h,
        PROBE,
        true,
        "Write Probe File",
        "Research. At the start of each match, write what the plugin can read of the game's tables into the match's file in its log folder (logs\\w1r-port). Needs Debug Log on. Nothing is sent anywhere.",
    );
    declare(
        h,
        WATCH_READS,
        false,
        "Watch File Reads",
        "Research. Lists the files the game asks for, most of all while a map loads, in a file in its log folder (logs\\w1r-port). Every request is passed on unchanged. Needs Debug Log on. Uses hooks; turn off when not needed.",
    );
    let in_list = musicrow::begins(h);
    music::declare(h, in_list.is_ok());
    if let Err(why) = in_list {
        note(Area::Plugin, &format!("music: the choice has rows of its own on the Sound page: {why}"));
    }
    if unsafe { (h.subscribe)(h.token, music::ASK) } != W2R_OK {
        note(Area::Plugin, "music: this loader does not say when the game picks a song, so Warcraft II's is heard");
    }
    for (event, name) in [
        (W2R_EVT_MATCH_START, "match start"),
        (W2R_EVT_MATCH_END, "match end"),
        (W2R_EVT_SETTINGS_CHANGED, "change of its settings"),
        (W2R_EVT_SHUTDOWN, "closing of the game"),
    ] {
        if unsafe { (h.subscribe)(h.token, event) } != W2R_OK {
            log(h, W2R_LOG_WARN, &format!("the plugin will not hear of a {name}"));
        }
    }
    if h.struct_size >= W2R_HOST_OVERLAY_DRAW_SIZE && unsafe { (h.overlay_draw_register)(h.token, Some(on_frame)) } != W2R_OK {
        log(h, W2R_LOG_WARN, "the plugin will not see the first frame of a match");
    }
    // the one line of the plugin's in the loader's log: that it is there, and where its own log
    // is. With the debug log switched off there is no such line.
    let loaded = format!("Warcraft I Port {} loaded: on its own maps in single player it hands the game built pictures of units and terrain, and ends a match by Warcraft I's goals where the map's data file is there", env!("CARGO_PKG_VERSION"));
    match own_log {
        Ok(Some(file)) => log(h, W2R_LOG_INFO, &format!("{loaded}; its debug log is logs\\w1r-port\\{file}")),
        Ok(None) => {}
        Err(reason) => log(h, W2R_LOG_WARN, &format!("{loaded}; it has no debug log ({reason})")),
    }
    // last, so that a game start with the hooks in has everything else in place first
    set_dress(h);
    set_hooks(h);
    set_mission_log(h);
    set_goals(h);
    music::set(h, setting(h, ENABLED, true));
    note(Area::Plugin, &briefing::ask_for_keys(h));
    W2R_OK
}

unsafe extern "C" fn on_event(event: *const W2rEvent) {
    let (Some(h), Some(e)) = (host(), unsafe { event.as_ref() }) else { return };
    match e.id {
        W2R_EVT_MATCH_START => {
            let seen = look(h);
            if let Some(line) = naming::ready(h) {
                note(Area::Plugin, &line);
            }
            // the match gets a file of its own; the launch's log only says which
            match journal::match_begin(seen.map.as_deref().unwrap_or("")) {
                Some(file) => note(Area::Match, &format!("{}; its data is in {file}", seen.line())),
                None => {
                    note(Area::Match, &seen.line());
                    if journal::on() {
                        log(h, W2R_LOG_WARN, "the match's file could not be made in the plugin's log folder");
                    }
                }
            }
            match_note(Area::Match, &seen.line());
            match_note(Area::Match, &logic::hall_line("match start", hall_full(h), &hall_placed(h)));
            // what was decided for this map when it began to load, and how it went
            if let Some(units) = swap::report() {
                note(Area::Match, &units);
                match_note(Area::Match, &units);
                if swap::any() && seen.networked != Some(false) {
                    log(h, W2R_LOG_WARN, "units: built pictures were handed over, and the match turns out not to be single player");
                }
                if let Some(refused) = swap::refused_line() {
                    log(h, W2R_LOG_WARN, &refused);
                }
            }
            // how full the game is once the map is loaded (`memory.rs`)
            if journal::on() {
                let memory = memory::now();
                note(Area::Match, &format!("match start: {memory}"));
                match_note(Area::Match, &memory);
            }
            count_mission(h);
            let mission = seen.map.as_deref().filter(|_| seen.would_act()).and_then(campaign::Mission::of_map);
            let counts = menu::from_menu(mission);
            if let Some(line) = campaign::match_begins(mission, counts) {
                note(Area::Match, &line);
            }
            if let Some(line) = goals::match_begins(h, seen.would_act(), seen.map.as_deref()) {
                note(Area::Match, &format!("goals: {line}"));
            }
            // not for a saved game: its briefing is long read; nor where the plugin does not judge, or
            // where it was read in the menu just now
            if let Some(line) = briefing::match_begins(h, mission, !menu::started_here(mission) && !swap::saved_game() && goals::judges(), counts) {
                note(Area::Match, &line);
            }
            mission_log::match_begins(h, seen.w1_map() && seen.networked == Some(false));
            FIRST_FRAME_DUE.store(true, Ordering::Release);
            // the debug log's switch is over the probe's: while it is off nothing is written down
            if setting(h, PROBE, true) && journal::on() {
                probe(h, &seen);
            }
            reads::mark(&seen.line());
            write_reads(h);
        }
        W2R_EVT_MATCH_END => {
            count_mission(h);
            mission_log::match_ends(h);
            enemy::match_ends();
            goals::match_ends();
            briefing::match_ends();
            for line in [hearing::match_ends(), naming::match_ends()].into_iter().flatten() {
                note(Area::Match, &line);
                match_note(Area::Match, &line);
            }
            match_note(Area::Match, "match end (the next map that loads is decided afresh)");
            journal::match_end();
            note(Area::Match, &if journal::on() { format!("match end; {}", memory::now()) } else { "match end".to_string() });
            reads::mark("match end");
            write_reads(h);
        }
        music::ASK => unsafe { music::asked(h, e.payload, || look(h)) },
        W2R_EVT_HOTKEY => {
            let keys = unsafe { e.payload.cast::<W2rEvtHotkey>().as_ref() };
            if keys.is_some_and(|keys| keys.id == briefing::HOTKEY) {
                briefing::turn(h);
            }
        }
        W2R_EVT_SETTINGS_CHANGED => {
            set_dress(h);
            set_hooks(h);
            set_mission_log(h);
            set_goals(h);
            music::set(h, setting(h, ENABLED, true));
        }
        W2R_EVT_SHUTDOWN => {
            reads::mark("the game is closing");
            write_reads(h);
            note(Area::Plugin, "the game is closing");
            journal::close();
        }
        _ => {}
    }
}

/// Called by the loader while the plugin manager shows the plugin's card: a checkbox for the
/// debug log, a line that says where the plugin writes, and the button that cleans up the match
/// logs. The switch takes effect at once; the button asks first.
unsafe extern "C" fn on_ui(ui: *const W2rUi) {
    let (Some(h), Some(ui)) = (host(), unsafe { ui.as_ref() }) else { return };
    let mut value = i32::from(journal::on());
    if unsafe { (ui.checkbox)(ui.ctx, s(DEBUG_BOX), &mut value) } == 1 {
        let on = value != 0;
        if unsafe { (h.settings_set_i64)(h.token, s(DEBUG_LOG), i64::from(on)) } != W2R_OK {
            log(h, W2R_LOG_WARN, "the debug log's switch could not be stored, so it holds for this run of the game only");
        }
        if on {
            match journal::switch(true) {
                // on: the one line in the loader's log that says where the debug log is
                Ok(Some(file)) => log(h, W2R_LOG_INFO, &format!("Warcraft I Port {}: debug log switched on; it is logs\\w1r-port\\{file}", env!("CARGO_PKG_VERSION"))),
                Ok(None) => {}
                Err(reason) => log(h, W2R_LOG_WARN, &format!("the debug log could not be switched on ({reason})")),
            }
            set_hooks(h);
        } else {
            // the watcher first, so that its last list and its last line are still written
            if reads::watching() {
                reads::watch(false);
                write_reads_now(h);
                note(Area::Reads, "watching file reads: stopped with the debug log");
            }
            let _ = journal::switch(false);
            // the hooks stay only if built pictures of units may still be handed over
            set_hooks(h);
        }
    }
    unsafe { (ui.label)(ui.ctx, s(DEBUG_HINT)) };
    let mut value = i32::from(setting(h, LOG_MATCH_END, false));
    if unsafe { (ui.checkbox)(ui.ctx, s(MATCH_END_BOX), &mut value) } == 1 && unsafe { (h.settings_set_i64)(h.token, s(LOG_MATCH_END), i64::from(value != 0)) } != W2R_OK {
        log(h, W2R_LOG_WARN, "the switch for logging the match's end could not be stored");
    }
    unsafe { (ui.label)(ui.ctx, s(MATCH_END_HINT)) };
    // after both switches: this one needs the debug log's
    set_mission_log(h);
    dress_rows(h, ui);
    campaign_rows(h, ui);
    clean_up_rows(ui);
}

/// The briefing that is open on the card, in rows.
static CARD_BRIEFING: Mutex<Option<(campaign::Mission, Vec<String>)>> = Mutex::new(None);

/// The button that opens the next mission's briefing on the card, and the briefing.
fn next_briefing(h: &W2rHost, ui: &W2rUi, next: campaign::Mission) {
    let mut held = CARD_BRIEFING.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    let open = held.as_ref().is_some_and(|(of, _)| *of == next);
    if unsafe { (ui.button)(ui.ctx, s(&format!("Briefing of {} ({})", next.name(), if open { "hide" } else { "show" }))) } == 1 {
        *held = (!open).then(|| {
            let rows = match briefing::of(h, next) {
                Ok(briefing) => briefing::card_rows(&briefing),
                Err(why) => vec![why.to_string()],
            };
            (next, rows)
        });
    }
    if let Some((_, rows)) = held.as_ref().filter(|(of, _)| *of == next) {
        rows.iter().for_each(|row| unsafe { (ui.label)(ui.ctx, s(row)) });
    }
}

/// The campaigns on the plugin's card: a button for each side that opens its missions, one that brings in
/// what was won in Warcraft I Remastered (it only adds, so it does not ask), and the reset, which asks first in the same way as the clean-up below.
fn campaign_rows(h: &W2rHost, ui: &W2rUi) {
    let label = |text: &str| unsafe { (ui.label)(ui.ctx, s(text)) };
    let pressed = |text: &str| unsafe { (ui.button)(ui.ctx, s(text)) } == 1;
    let progress = match campaign::progress() {
        Ok(progress) => progress,
        Err(why) => return label(&campaign_trouble(&why)),
    };
    for (side, open) in campaign::SIDES.into_iter().zip(&CAMPAIGN_OPEN) {
        let shown = open.load(Ordering::Relaxed);
        if pressed(&progress.side_line(side, shown)) {
            open.store(!shown, Ordering::Relaxed);
        }
        if shown {
            progress.tree(side).iter().for_each(|line| label(line));
            if let Some(next) = progress.next(side) {
                next_briefing(h, ui, next);
            }
        }
    }
    let mut state = RESET.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    if matches!(&*state, Reset::Asking(since) if since.elapsed() > CLEAN_ASKS_FOR) {
        *state = Reset::Idle;
    }
    let next = match &*state {
        Reset::Asking(since) => {
            label(RESET_QUESTION);
            let (no, yes) = (pressed(RESET_NO), pressed(RESET_YES));
            if since.elapsed() < CLEAN_ANSWER_AFTER {
                None
            } else if no {
                Some(Reset::Said(RESET_KEPT.to_string()))
            } else if yes {
                Some(Reset::Said(match campaign::reset() {
                    Ok(()) => {
                        note(Area::Plugin, "campaign: the progress was reset from the plugin's card");
                        art::changed(); // the list of missions in the menu is laid out again
                        RESET_DONE.to_string()
                    }
                    Err(why) => campaign_trouble(&why),
                }))
            } else {
                None
            }
        }
        other => {
            if let Reset::Said(text) = other {
                label(text);
            }
            let import = pressed(IMPORT_BUTTON).then(|| {
                let said = campaign::import().unwrap_or_else(|why| campaign_trouble(&why));
                note(Area::Plugin, &format!("campaign: import from Warcraft I: {said}"));
                art::changed();
                Reset::Said(said)
            });
            let reset = pressed(RESET_BUTTON).then(|| if progress.is_empty() { Reset::Said(RESET_NONE.to_string()) } else { Reset::Asking(Instant::now()) });
            import.or(reset)
        }
    };
    if let Some(next) = next {
        *state = next;
    }
}

/// The clean-up of match logs on the plugin's card. The button only counts what is there and
/// puts the question; files are deleted only when the player then presses "Yes". "No" comes
/// first of the two answers, an answer is not taken in the moment the question appears, and an
/// unanswered question is taken back after half a minute.
fn clean_up_rows(ui: &W2rUi) {
    let label = |text: &str| unsafe { (ui.label)(ui.ctx, s(text)) };
    let pressed = |text: &str| unsafe { (ui.button)(ui.ctx, s(text)) } == 1;
    let mut state = CLEAN_UP.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    if matches!(&*state, CleanUp::Asking { since, .. } if since.elapsed() > CLEAN_ASKS_FOR) {
        *state = CleanUp::Idle;
    }
    let next = match &*state {
        CleanUp::Asking { files, bytes, since } => {
            label(&clean_question(*files, *bytes));
            let (no, yes) = (pressed(CLEAN_NO), pressed(CLEAN_YES));
            if since.elapsed() < CLEAN_ANSWER_AFTER {
                None
            } else if no {
                Some(CleanUp::Said(CLEAN_KEPT.to_string()))
            } else if yes {
                let (gone, left) = journal::clean_match_logs();
                note(Area::Plugin, &format!("match logs cleaned up from the plugin's card: {gone} files deleted, {left} could not be deleted"));
                Some(CleanUp::Said(clean_answer(gone, left)))
            } else {
                None
            }
        }
        other => {
            if let CleanUp::Said(text) = other {
                label(text);
            }
            if pressed(CLEAN_BUTTON) {
                let (files, bytes) = journal::match_logs();
                Some(if files == 0 { CleanUp::Said(CLEAN_NONE.to_string()) } else { CleanUp::Asking { files, bytes, since: Instant::now() } })
            } else {
                None
            }
        }
    };
    if let Some(next) = next {
        *state = next;
    }
}

unsafe extern "C" fn on_unload() {
    if let Some(h) = host() {
        menu::ends(h);
        musicrow::ends(h);
        music::ends(h);
        enemy::ends(h);
        art::ends();
        let _ = hearing::briefing(None);
        let _ = naming::set(h, false);
        reads::watch(false);
        reads::hooks_out(h);
        let _ = mission_log::set(h, false);
        count_mission(h);
        goals::match_ends();
        let _ = hudlines::set(h, false);
        let _ = objectives::set(h, false);
        if h.struct_size >= W2R_HOST_OVERLAY_DRAW_SIZE {
            unsafe { (h.overlay_draw_register)(h.token, None) };
        }
        journal::close();
    }
}

static TABLE: W2rPlugin = W2rPlugin {
    struct_size: W2R_PLUGIN_V1_SIZE,
    on_load: Some(on_load),
    on_event: Some(on_event),
    on_ui: Some(on_ui),
    on_unload: Some(on_unload),
};

/// The one export every plugin provides.
///
/// # Safety
///
/// The loader calls this once when it loads the plugin. The pointer it passes is not used
/// here; the loader hands its table over again in `on_load`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn w2r_plugin_main(_host: *const W2rHost) -> *const W2rPlugin {
    &TABLE
}

#[cfg(test)]
mod tests {
    use w2r_formats::manifest::{validate, Build};

    const MANIFEST: &str = include_str!("../plugin.json");

    #[test]
    fn the_loader_would_take_the_manifest_and_it_matches_the_build() {
        // the loader's own strict reading: field limits, known permissions, version and build forms
        let manifest = validate(MANIFEST.as_bytes()).unwrap_or_else(|reason| panic!("the loader would refuse plugin.json: {reason}"));
        assert_eq!(manifest.version_text, env!("CARGO_PKG_VERSION"));
        assert_eq!(manifest.id, "w1r-port");
        assert_eq!(manifest.entry, "w1r_port_plugin.dll");
        // every build the picture load is known in, and no other
        for build in ["1.0.2.2818", "1.0.2.3110", "1.0.2.3117"] {
            assert!(manifest.supports_build(Build::parse(build).expect("a build number")), "{build}");
        }
        assert_eq!(crate::reads::build_with_picture_load_at(0x0010_7D70), Some("1.0.2.2818"));
        assert_eq!(crate::reads::build_with_picture_load_at(0x0010_81C0), Some("1.0.2.3110 or 1.0.2.3117"));
        assert_eq!(crate::reads::build_with_picture_load_at(0x0010_8000), None);
        assert!(!manifest.supports_build(Build::parse("1.0.2.9999").expect("a build number")));
        // hooks need both permissions; a version that ends matches says that it changes them
        assert_eq!(manifest.capabilities, ["game.read", "hooks.raw"]);
        assert!(manifest.affects_simulation);
    }

    #[test]
    fn the_settings_texts_keep_the_options_screens_limits() {
        // labels 1 to 64 bytes, descriptions at most 256: the loader refuses a longer one
        let source = include_str!("lib.rs").replace("\r\n", "\n");
        let mut seen = 0;
        for call in source.split("declare(\n        h,\n").skip(1) {
            let texts: Vec<&str> = call.split('"').skip(1).step_by(2).take(2).collect();
            assert!((1..=64).contains(&texts[0].len()), "label {:?}", texts[0]);
            assert!(texts[1].len() <= 256, "{} bytes: {:?}", texts[1].len(), texts[1]);
            seen += 1;
        }
        assert_eq!(seen, 3, "every switch is checked");
        // the debug log's switch is on the plugin's card only: it is never declared
        assert!(!source.contains("        DEBUG_LOG,\n"), "the debug log's switch must not be on the options screen");
        assert!(!source.contains("        LOG_MATCH_END,\n"), "nor the match end's");
    }

    #[test]
    fn the_cards_texts_keep_the_plugin_managers_limit() {
        // 128 bytes a text at most: the loader draws nothing for a longer one
        let texts = [
            super::DEBUG_BOX.to_string(),
            super::DEBUG_HINT.to_string(),
            super::MATCH_END_BOX.to_string(),
            super::MATCH_END_HINT.to_string(),
            super::CLEAN_BUTTON.to_string(),
            super::CLEAN_NO.to_string(),
            super::CLEAN_YES.to_string(),
            super::CLEAN_NONE.to_string(),
            super::CLEAN_KEPT.to_string(),
            super::IMPORT_BUTTON.to_string(),
            super::RESET_BUTTON.to_string(),
            super::RESET_QUESTION.to_string(),
            super::RESET_NO.to_string(),
            super::RESET_YES.to_string(),
            super::RESET_NONE.to_string(),
            super::RESET_KEPT.to_string(),
            super::RESET_DONE.to_string(),
            super::campaign_trouble(&"x".repeat(300)),
            super::clean_question(usize::MAX, u64::MAX),
            super::clean_answer(usize::MAX, usize::MAX),
        ];
        for text in texts {
            assert!((1..=128).contains(&text.len()), "{text:?}");
        }
        assert_eq!(super::clean_question(1, 5), "Delete 1 match log file (1 KB)? They cannot be brought back.");
        assert_eq!(super::clean_question(12, 3 * 1024 * 1024 + 500_000), "Delete 12 match log files (3.5 MB)? They cannot be brought back.");
        assert_eq!(super::clean_answer(12, 0), "Deleted 12 match log files.");
        assert_eq!(super::clean_answer(1, 2), "Deleted 1 match log file; 2 could not be deleted.");
        // the question is never answered in the moment it appears, and does not stand for ever
        assert!(super::CLEAN_ANSWER_AFTER >= std::time::Duration::from_millis(300) && super::CLEAN_ASKS_FOR > super::CLEAN_ANSWER_AFTER);
        assert!(super::DEBUG_HINT.ends_with(r"w2r\logs\w1r-port"));
        assert!(super::TABLE.on_ui.is_some());
    }

    #[test]
    fn a_read_of_memory_that_is_not_there_says_no_and_harms_nothing() {
        let held: Vec<u8> = (0..48).collect();
        assert_eq!(super::read_at(held.as_ptr() as usize, held.len()), Some(held.clone()));
        assert_eq!(super::read_at(held.as_ptr() as usize + 24, 24), Some(held[24..].to_vec()));
        // the first page of memory is never readable; neither is nothing at all
        assert_eq!(super::read_at(0x10, 24), None);
        assert_eq!(super::read_at(0, 24), None);
        assert_eq!(super::read_at(held.as_ptr() as usize, 0), None);
    }

    #[test]
    fn the_look_probe_says_something_whatever_is_at_those_places() {
        // in the test program those places hold something else or nothing: the probe must
        // still end with one of its two closing lines and harm nothing on the way
        let said = std::cell::RefCell::new(String::new());
        let put = |text: &str| {
            said.borrow_mut().push_str(text);
            true
        };
        assert!(super::probe_looks(&put));
        let said = said.into_inner();
        assert!(said.starts_with("Looks: "), "{said}");
        assert!(said.contains("could not be read") || said.contains("Looks with a sprite: "), "{said}");
        assert_ne!(super::game_base(), 0);
    }

    #[test]
    fn the_probe_asks_for_whole_tables_in_whole_reads() {
        // the card table's entries must fit in one read of the loader's
        assert!(crate::logic::CARDS * crate::logic::CARD_ENTRY_BYTES <= w2r_abi::W2R_MAX_READ_BYTES as usize);
        // a table read past one of the loader's reads is one of the long ones, and no other
        let long: Vec<&str> = super::PROBED.iter().copied().filter(|n| super::probe_bytes(n) > w2r_abi::W2R_MAX_READ_BYTES as usize).collect();
        assert_eq!(long, ["UnitTypeMaxHp"]);
        assert!(super::PROBED.iter().all(|n| super::probe_bytes(n) >= 4));
    }
}
