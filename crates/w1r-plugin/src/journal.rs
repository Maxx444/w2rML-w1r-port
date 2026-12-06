//! The plugin's own log folder, so that the loader's log stays clean.
//!
//! Everything the plugin writes down goes into a folder of its own inside the loader's `logs`
//! folder: `w2r\logs\w1r-port\`. The loader's own log (`w2r.log`) gets one line that says where
//! the debug log is, and warnings; nothing else of the plugin's. The rules are Maxx444's, of
//! 2026-12-06:
//!
//! - **A new file each launch of the game**, named by the time on the computer's own clock:
//!   `2026-12-06_00-01.log` (with the seconds, `2026-12-06_00-01-37.log`, if that minute already
//!   has one). One line a happening, with the seconds since the plugin was loaded and the part
//!   of the plugin that speaks. The list of file reads of the launch is beside it as
//!   `2026-12-06_00-01_reads.log`.
//! - **One file for each match**, with the match's data: `match_<time>_<map>.log`. Match files
//!   are never taken away by the plugin on its own, only by the "Clean up match logs" button on
//!   the plugin's card, which asks first.
//! - **About 10 MB a file at most.** Past that a log goes on in `..._2.log`, then `..._3.log`;
//!   nothing is dropped.
//! - **Launch logs are kept for the last 50 launches or 14 days, whichever covers more.** Older
//!   ones are taken away when a new launch starts its log. Match files are never touched by
//!   that, and neither is any file the plugin does not know by its name.
//! - **A switch, "Debug Log", on the plugin's card in the plugin manager.** While it is off no
//!   file is written.
//!
//! The `logs` folder is not the plugin's own, so the files are written with the plugin's own
//! file calls and not through the loader. The folder is worked out from where the plugin's own
//! file is (`<root>\plugins\<id>\` gives `<root>\logs\w1r-port`) and made if it is not there.
//!
//! Every line is written as it is said, so that what was said before a crash is on disk.
//! Everything here is called on the main thread only; the hooks of `reads.rs` never come here.

use core::ffi::c_void;
use core::sync::atomic::{AtomicBool, Ordering};
use std::fs;
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard};
use std::time::Instant;

/// The plugin's folder inside the loader's `logs` folder.
pub const FOLDER: &str = "w1r-port";
/// The most one file holds; past it the log goes on in the next part.
pub const CAP: u64 = 10 * 1024 * 1024;
/// Launch logs are kept for this many launches or this many days, whichever covers more.
pub const KEEP_LAUNCHES: usize = 50;
pub const KEEP_DAYS: i64 = 14;
/// The most of one line that is kept, in bytes.
pub const MOST_LINE: usize = 1000;
/// How a match file's name begins, and how the name of a launch's list of file reads ends.
const MATCH: &str = "match_";
const READS: &str = "_reads";

/// The part of the plugin that speaks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Area {
    /// Loading, switches, hooks going in and out, warnings.
    Plugin,
    /// What is found at the start, on the first frame and at the end of a match.
    Match,
    /// The game's tables.
    Probe,
    /// The list of files the game asks for.
    Reads,
}

impl Area {
    pub fn tag(self) -> &'static str {
        match self {
            Area::Plugin => "plugin",
            Area::Match => "match",
            Area::Probe => "probe",
            Area::Reads => "reads",
        }
    }
}

/// A moment on the computer's own clock, which is what the loader's logs go by too.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Moment {
    pub year: u16,
    pub month: u16,
    pub day: u16,
    pub hour: u16,
    pub minute: u16,
    pub second: u16,
}

impl Moment {
    pub fn now() -> Moment {
        #[repr(C)]
        struct SystemTime {
            year: u16,
            month: u16,
            day_of_week: u16,
            day: u16,
            hour: u16,
            minute: u16,
            second: u16,
            milliseconds: u16,
        }
        #[link(name = "kernel32")]
        unsafe extern "system" {
            fn GetLocalTime(time: *mut SystemTime);
        }
        let mut t = SystemTime { year: 0, month: 0, day_of_week: 0, day: 0, hour: 0, minute: 0, second: 0, milliseconds: 0 };
        unsafe { GetLocalTime(&mut t) };
        Moment { year: t.year, month: t.month, day: t.day, hour: t.hour, minute: t.minute, second: t.second }
    }

    /// `2026-12-06_00-01`: the name of a launch's log.
    pub fn to_minute(&self) -> String {
        format!("{:04}-{:02}-{:02}_{:02}-{:02}", self.year, self.month, self.day, self.hour, self.minute)
    }

    /// `2026-12-06_00-01-37`: for a match, and for a second launch within one minute.
    pub fn to_second(&self) -> String {
        format!("{}-{:02}", self.to_minute(), self.second)
    }

    /// `2026-12-06 00:01:37`, for a file's first lines.
    pub fn shown(&self) -> String {
        format!("{:04}-{:02}-{:02} {:02}:{:02}:{:02}", self.year, self.month, self.day, self.hour, self.minute, self.second)
    }

    /// The day as a count of days since 1970-01-01.
    pub fn days(&self) -> i64 {
        days(i64::from(self.year), i64::from(self.month), i64::from(self.day))
    }
}

/// A date of the calendar in use today as a count of days since 1970-01-01.
pub fn days(year: i64, month: i64, day: i64) -> i64 {
    let year = if month <= 2 { year - 1 } else { year };
    let era = year.div_euclid(400);
    let year_of_era = year.rem_euclid(400);
    let day_of_year = (153 * (if month > 2 { month - 3 } else { month + 9 }) + 2) / 5 + day - 1;
    let day_of_era = year_of_era * 365 + year_of_era / 4 - year_of_era / 100 + day_of_year;
    era * 146_097 + day_of_era - 719_468
}

/// One line of a log. Line breaks inside the text would break the one-line-a-happening rule,
/// so they become ` / `; a text too long is cut.
pub fn line(milliseconds: u64, area: Area, text: &str) -> String {
    let mut text = text.replace("\r\n", " / ").replace(['\n', '\r'], " / ");
    if text.len() > MOST_LINE {
        let mut end = MOST_LINE;
        while !text.is_char_boundary(end) {
            end -= 1;
        }
        text.truncate(end);
        text.push_str(" ...");
    }
    format!("{:>5}.{:03}  {:<6}  {text}\n", milliseconds / 1000, milliseconds % 1000, area.tag())
}

/// The name of one part of a log: the first is `<stem>.log`, the next `<stem>_2.log`.
pub fn part_name(stem: &str, part: u32) -> String {
    if part <= 1 {
        format!("{stem}.log")
    } else {
        format!("{stem}_{part}.log")
    }
}

/// Whether a text has the shape of a launch's time: `2026-12-06_00-01` or `2026-12-06_00-01-37`.
fn is_stamp(text: &str) -> bool {
    const SHAPE: &[u8] = b"dddd-dd-dd_dd-dd-dd";
    (text.len() == 16 || text.len() == 19) && text.bytes().zip(SHAPE).all(|(byte, shape)| if *shape == b'd' { byte.is_ascii_digit() } else { byte == *shape })
}

/// What a file in the plugin's log folder is, by its name alone.
#[derive(Debug, PartialEq, Eq)]
pub enum Kind<'a> {
    /// A launch's log, a later part of it, or its list of file reads; `stamp` is the launch's time.
    Launch { stamp: &'a str },
    /// A match's file, or a later part of it.
    Match,
    /// Anything else: never the plugin's to take away.
    Other,
}

pub fn kind(name: &str) -> Kind<'_> {
    let Some(stem) = name.strip_suffix(".log") else { return Kind::Other };
    if stem.len() > MATCH.len() && stem.starts_with(MATCH) {
        return Kind::Match;
    }
    for length in [19, 16] {
        let Some((stamp, rest)) = stem.split_at_checked(length) else { continue };
        let known_rest = rest.is_empty() || rest == READS || rest.strip_prefix('_').is_some_and(|part| !part.is_empty() && part.bytes().all(|b| b.is_ascii_digit()));
        if is_stamp(stamp) && known_rest {
            return Kind::Launch { stamp };
        }
    }
    Kind::Other
}

/// The day in a launch's time, as a count of days since 1970-01-01.
fn stamp_days(stamp: &str) -> Option<i64> {
    Some(days(stamp.get(0..4)?.parse().ok()?, stamp.get(5..7)?.parse().ok()?, stamp.get(8..10)?.parse().ok()?))
}

/// Of the files in the folder, the launch logs that are neither among the last `KEEP_LAUNCHES`
/// launches nor from the last `KEEP_DAYS` days. Match files and unknown files are never among them.
pub fn stale(names: &[String], today: i64) -> Vec<String> {
    let mut stamps: Vec<&str> = names
        .iter()
        .filter_map(|name| match kind(name) {
            Kind::Launch { stamp } => Some(stamp),
            _ => None,
        })
        .collect();
    stamps.sort_unstable();
    stamps.dedup();
    stamps.reverse(); // the latest launch first
    let old: Vec<&str> = stamps.iter().skip(KEEP_LAUNCHES).copied().filter(|stamp| stamp_days(stamp).is_some_and(|day| today - day > KEEP_DAYS)).collect();
    names.iter().filter(|name| matches!(kind(name), Kind::Launch { stamp } if old.contains(&stamp))).cloned().collect()
}

/// The part of a match file's name that says which map: the map's file name without its
/// ending, with everything but letters, digits and `-` made `_`, and not too long.
pub fn map_part(map: &str) -> String {
    let file = map.rsplit(['\\', '/']).next().unwrap_or(map);
    let stem = file.rsplit_once('.').map_or(file, |(stem, _)| stem);
    let plain: String = stem.chars().map(|c| if c.is_ascii_alphanumeric() || c == '-' { c } else { '_' }).take(40).collect();
    let plain = plain.trim_matches('_');
    if plain.is_empty() {
        "unknown-map".to_string()
    } else {
        plain.to_string()
    }
}

/// The loader's `logs` folder, from where one of the plugin's own files is:
/// `<root>\plugins\<id>\<file>` gives `<root>\logs`.
pub fn logs_beside(plugin_file: &Path) -> Option<PathBuf> {
    let plugins = plugin_file.ancestors().skip(1).find(|folder| folder.file_name().is_some_and(|name| name.eq_ignore_ascii_case("plugins")))?;
    Some(plugins.parent()?.join("logs"))
}

/// The loader's `logs` folder in its usual place under the user's own folder.
pub fn logs_under(home: &Path) -> PathBuf {
    home.join("Saved Games").join("Warcraft2Remastered").join("w2r").join("logs")
}

/// The file this code is in: the plugin's DLL in the game, the test program in a test.
pub(crate) fn own_file() -> Option<PathBuf> {
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetModuleHandleExW(flags: u32, address: *const u16, module: *mut *mut c_void) -> i32;
        fn GetModuleFileNameW(module: *mut c_void, buffer: *mut u16, size: u32) -> u32;
    }
    let mut module = core::ptr::null_mut();
    // by an address inside the module, and without holding the module
    if unsafe { GetModuleHandleExW(0x4 | 0x2, own_file as *const u16, &mut module) } == 0 {
        return None;
    }
    let mut buffer = [0u16; 1024];
    let length = unsafe { GetModuleFileNameW(module, buffer.as_mut_ptr(), buffer.len() as u32) } as usize;
    (length > 0 && length < buffer.len()).then(|| PathBuf::from(String::from_utf16_lossy(&buffer[..length])))
}

/// In a test the loader's `logs` folder is the one the test names, and never the real one.
#[cfg(test)]
static TEST_LOGS: Mutex<Option<PathBuf>> = Mutex::new(None);

#[cfg(test)]
fn logs_folder() -> Option<PathBuf> {
    TEST_LOGS.lock().unwrap_or_else(|poisoned| poisoned.into_inner()).clone().filter(|folder| folder.is_dir())
}

/// The loader's `logs` folder, if it is there. The plugin does not make that one.
#[cfg(not(test))]
fn logs_folder() -> Option<PathBuf> {
    let beside = own_file().and_then(|file| logs_beside(&file)).filter(|folder| folder.is_dir());
    beside.or_else(|| std::env::var_os("USERPROFILE").map(|home| logs_under(Path::new(&home))).filter(|folder| folder.is_dir()))
}

/// The plugin's own folder inside a `logs` folder that is there, made if it is missing.
pub fn own_folder_in(logs: &Path) -> Option<PathBuf> {
    let own = logs.join(FOLDER);
    (logs.is_dir() && (own.is_dir() || fs::create_dir(&own).is_ok())).then_some(own)
}

/// The plugin's own log folder, `logs\w1r-port`, made if it is missing.
fn log_folder() -> Option<PathBuf> {
    own_folder_in(&logs_folder()?)
}

/// The names of the files in a folder.
fn names_in(folder: &Path) -> Vec<String> {
    let Ok(entries) = fs::read_dir(folder) else { return Vec::new() };
    entries.flatten().filter(|entry| entry.file_type().is_ok_and(|kind| kind.is_file())).filter_map(|entry| entry.file_name().into_string().ok()).collect()
}

/// A log that goes on in a next part when a part is full.
pub struct Roll {
    folder: PathBuf,
    stem: String,
    part: u32,
    file: fs::File,
    bytes: u64,
    cap: u64,
}

impl Roll {
    /// Opens the log's last part that is there, to go on at its end, or starts its first.
    pub fn start(folder: &Path, stem: &str, cap: u64) -> Option<Roll> {
        let mut part = 1;
        while folder.join(part_name(stem, part + 1)).is_file() {
            part += 1;
        }
        let file = fs::OpenOptions::new().create(true).append(true).open(folder.join(part_name(stem, part))).ok()?;
        let bytes = file.metadata().map_or(0, |about| about.len());
        Some(Roll { folder: folder.to_path_buf(), stem: stem.to_string(), part, file, bytes, cap })
    }

    /// Writes at the log's end. A part that would grow past the cap is left as it is and the
    /// text starts the next part; if that part cannot be started, the text goes into the old
    /// one after all, so that nothing is dropped. False if the text could not be written.
    pub fn put(&mut self, text: &[u8]) -> bool {
        if self.bytes > 0 && self.bytes + text.len() as u64 > self.cap {
            if let Ok(file) = fs::OpenOptions::new().create(true).append(true).open(self.folder.join(part_name(&self.stem, self.part + 1))) {
                self.bytes = file.metadata().map_or(0, |about| about.len());
                self.file = file;
                self.part += 1;
            }
        }
        // the file is not buffered here: each text goes to Windows as it is said
        let written = self.file.write_all(text).is_ok();
        if written {
            self.bytes += text.len() as u64;
        }
        written
    }

    /// The name of the log's first part, which is how the log is spoken of.
    pub fn name(&self) -> String {
        part_name(&self.stem, 1)
    }

    /// Whether a file of this name is a part of this log.
    fn has(&self, name: &str) -> bool {
        name.strip_suffix(".log").and_then(|stem| stem.strip_prefix(self.stem.as_str())).is_some_and(|rest| rest.is_empty() || rest.starts_with('_'))
    }
}

struct Own {
    since: Instant,
    /// When the plugin was loaded: the launch's time.
    began: Moment,
    /// The launch's name, settled when its log is first opened.
    stem: Option<String>,
    log: Option<Roll>,
    /// The file of the match that is being played.
    game: Option<Roll>,
}

static OWN: Mutex<Option<Own>> = Mutex::new(None);
static ON: AtomicBool = AtomicBool::new(false);

fn own() -> MutexGuard<'static, Option<Own>> {
    OWN.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
}

fn new_state() -> Own {
    Own { since: Instant::now(), began: Moment::now(), stem: None, log: None, game: None }
}

/// The lines every launch's log starts with.
pub fn header(version: &str, began: &Moment, stem: &str) -> String {
    format!(
        "Warcraft I Port plugin {version}: its debug log for one launch of the game, begun {} by the computer's own clock.\n\
         Each line: seconds since the plugin was loaded, the part that speaks, what it says.\n\
         Each match has a file of its own beside this one (match_<time>_<map>.log). The list of file reads is {stem}_reads.log.\n\
         Past 10 MB a log goes on in a file with _2 after its name. Warnings are in the loader's log too.\n\
         Its switch is \"Debug Log\" on the plugin's card in the plugin manager.\n\n",
        began.shown()
    )
}

/// The lines every match's file starts with.
pub fn match_header(version: &str, began: &Moment, map: &str, launch: &str) -> String {
    format!(
        "Warcraft I Port plugin {version}: the data of one match, begun {} by the computer's own clock.\n\
         Map: {map}. The launch's log is {launch}.log.\n\
         Each line: seconds since the plugin was loaded, the part that speaks, what it says. Tables follow as they are read.\n\n",
        began.shown()
    )
}

/// The launch's name in a folder: its time to the minute, or to the second if that minute
/// already has a log.
pub fn launch_stem(folder: &Path, began: &Moment) -> String {
    let minute = began.to_minute();
    if folder.join(part_name(&minute, 1)).exists() {
        began.to_second()
    } else {
        minute
    }
}

/// Takes away the launch logs that are past their keeping. Returns how many files went.
pub fn sweep(folder: &Path, today: i64) -> usize {
    stale(&names_in(folder), today).iter().filter(|name| fs::remove_file(folder.join(name)).is_ok()).count()
}

/// Opens the launch's log: makes the folder, settles the name, and for a new file writes the
/// header and takes away the launch logs that are past their keeping. Says the file's name.
fn open(state: &mut Own) -> Result<String, &'static str> {
    let folder = log_folder().ok_or("its folder in the loader's logs folder could not be made")?;
    let stem = state.stem.get_or_insert_with(|| launch_stem(&folder, &state.began)).clone();
    let new_file = !folder.join(part_name(&stem, 1)).exists();
    let mut roll = Roll::start(&folder, &stem, CAP).ok_or("its log file could not be opened")?;
    if new_file {
        if !roll.put(header(env!("CARGO_PKG_VERSION"), &state.began, &stem).as_bytes()) {
            return Err("its log file could not be written");
        }
        sweep(&folder, state.began.days());
    }
    let name = roll.name();
    state.log = Some(roll);
    Ok(name)
}

/// Called once, when the plugin is loaded: the time is counted from here and the launch is
/// named by this moment. With the switch on it starts the launch's log and says its name;
/// with the switch off it writes nothing and says none.
pub fn begin(on: bool) -> Result<Option<String>, &'static str> {
    let mut slot = own();
    let state = slot.get_or_insert_with(new_state);
    ON.store(on, Ordering::Release);
    if !on {
        return Ok(None);
    }
    match &state.log {
        Some(roll) => Ok(Some(roll.name())),
        None => open(state).map(Some),
    }
}

/// Whether the debug log is switched on.
pub fn on() -> bool {
    ON.load(Ordering::Acquire)
}

/// The switch on the plugin's card. Switching off says so in the log and closes every file;
/// switching on goes on in this launch's log, or starts it if this launch has none yet, and
/// says its name.
pub fn switch(on: bool) -> Result<Option<String>, &'static str> {
    if !on {
        note(Area::Plugin, "debug log switched off: nothing more is written until it is switched on again");
        ON.store(false, Ordering::Release);
        if let Some(state) = own().as_mut() {
            state.log = None;
            state.game = None;
        }
        return Ok(None);
    }
    let name = {
        let mut slot = own();
        let state = slot.get_or_insert_with(new_state);
        match &state.log {
            Some(roll) => roll.name(),
            None => open(state)?,
        }
    };
    ON.store(true, Ordering::Release);
    note(Area::Plugin, "debug log switched on");
    Ok(Some(name))
}

/// Says one thing in the launch's log. False when it was not said: the log is switched off or
/// not open, or the write failed.
pub fn note(area: Area, text: &str) -> bool {
    if !on() {
        return false;
    }
    let mut slot = own();
    let Some(state) = slot.as_mut() else { return false };
    let at = state.since.elapsed().as_millis() as u64;
    state.log.as_mut().is_some_and(|log| log.put(line(at, area, text).as_bytes()))
}

/// Starts the file of a match that begins, named by this moment and the map. Says the file's
/// name, or nothing while the debug log is off or the file cannot be made.
pub fn match_begin(map: &str) -> Option<String> {
    if !on() {
        return None;
    }
    let folder = log_folder()?;
    let mut slot = own();
    let state = slot.as_mut()?;
    let began = Moment::now();
    let stem = format!("{MATCH}{}_{}", began.to_second(), map_part(map));
    let mut roll = Roll::start(&folder, &stem, CAP)?;
    let launch = state.stem.clone().unwrap_or_else(|| state.began.to_minute());
    if !roll.put(match_header(env!("CARGO_PKG_VERSION"), &began, map, &launch).as_bytes()) {
        return None;
    }
    let name = roll.name();
    state.game = Some(roll);
    Some(name)
}

/// Says one thing in the file of the match that is being played. False when it was not said.
pub fn match_note(area: Area, text: &str) -> bool {
    if !on() {
        return false;
    }
    let mut slot = own();
    let Some(state) = slot.as_mut() else { return false };
    let at = state.since.elapsed().as_millis() as u64;
    state.game.as_mut().is_some_and(|game| game.put(line(at, area, text).as_bytes()))
}

/// Writes a text as it is into the file of the match that is being played: a table, which is
/// not a line of the log. False when it was not written.
pub fn match_put(text: &str) -> bool {
    on() && own().as_mut().and_then(|state| state.game.as_mut()).is_some_and(|game| game.put(text.as_bytes()))
}

/// Whether a match's file is open.
pub fn in_match() -> bool {
    own().as_ref().is_some_and(|state| state.game.is_some())
}

/// Closes the file of the match that has ended. It stays in the folder.
pub fn match_end() {
    if let Some(state) = own().as_mut() {
        state.game = None;
    }
}

/// Starts the launch's list of file reads anew, to be written whole: `<launch>_reads.log`.
/// Gives the file and its name, or nothing while there is no launch log to go with it.
pub fn reads_file() -> Option<(fs::File, String)> {
    let folder = log_folder()?;
    let name = part_name(&format!("{}{READS}", own().as_ref()?.stem.as_ref()?), 1);
    Some((fs::File::create(folder.join(&name)).ok()?, name))
}

/// Closes this launch's files. What was said is already on disk.
pub fn close() {
    if let Some(state) = own().as_mut() {
        state.log = None;
        state.game = None;
    }
}

/// The match files in a folder that a clean-up would take away, each with its size: all of
/// them but the parts of the match that is being played.
fn match_files(folder: &Path, open: Option<&Roll>) -> Vec<(PathBuf, u64)> {
    names_in(folder)
        .into_iter()
        .filter(|name| kind(name) == Kind::Match && !open.is_some_and(|roll| roll.has(name)))
        .map(|name| folder.join(name))
        .map(|path| {
            let size = fs::metadata(&path).map_or(0, |about| about.len());
            (path, size)
        })
        .collect()
}

/// How many match files a clean-up would take away, and their bytes together.
pub fn match_logs() -> (usize, u64) {
    let Some(folder) = log_folder() else { return (0, 0) };
    let slot = own();
    let files = match_files(&folder, slot.as_ref().and_then(|state| state.game.as_ref()));
    (files.len(), files.iter().map(|(_, size)| size).sum())
}

/// Takes the match files away, all but the parts of the match that is being played. Only ever
/// called after the player has said yes on the plugin's card. Says how many went and how many
/// could not be taken away.
pub fn clean_match_logs() -> (usize, usize) {
    let Some(folder) = log_folder() else { return (0, 0) };
    let files = {
        let slot = own();
        match_files(&folder, slot.as_ref().and_then(|state| state.game.as_ref()))
    };
    let gone = files.iter().filter(|(path, _)| fs::remove_file(path).is_ok()).count();
    (gone, files.len() - gone)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_folder(what: &str) -> PathBuf {
        let folder = std::env::temp_dir().join(format!("w1r-port-{what}-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        fs::create_dir_all(&folder).expect("a folder to test in");
        folder
    }

    const MIDNIGHT: Moment = Moment { year: 2026, month: 12, day: 6, hour: 0, minute: 1, second: 37 };

    #[test]
    fn a_moment_names_a_launch_and_a_match() {
        assert_eq!(MIDNIGHT.to_minute(), "2026-12-06_00-01");
        assert_eq!(MIDNIGHT.to_second(), "2026-12-06_00-01-37");
        assert_eq!(MIDNIGHT.shown(), "2026-12-06 00:01:37");
        assert_eq!(days(1970, 1, 1), 0);
        assert_eq!(days(2000, 2, 29), 11_016);
        assert_eq!(days(2000, 3, 1) - days(2000, 2, 28), 2);
        assert_eq!(days(2100, 3, 1) - days(2100, 2, 28), 1);
        assert_eq!(MIDNIGHT.days() - days(2026, 11, 22), 14);
        // the computer's clock gives a date that can be a date
        let now = Moment::now();
        assert!(now.year >= 2026 && (1..=12).contains(&now.month) && (1..=31).contains(&now.day) && now.hour < 24);
    }

    #[test]
    fn a_line_has_the_time_the_part_and_the_text() {
        assert_eq!(line(12_345, Area::Match, "match start"), "   12.345  match   match start\n");
        assert_eq!(line(7, Area::Reads, "x"), "    0.007  reads   x\n");
        assert_eq!(line(3_600_000, Area::Plugin, "late"), " 3600.000  plugin  late\n");
    }

    #[test]
    fn a_line_stays_one_line_and_is_cut_when_too_long() {
        let said = line(0, Area::Probe, "first\r\nsecond\nthird\rfourth");
        assert_eq!(said.matches('\n').count(), 1);
        assert!(said.ends_with("first / second / third / fourth\n"), "{said}");
        let long = line(0, Area::Probe, &"é".repeat(MOST_LINE));
        assert!(long.len() < MOST_LINE + 40 && long.ends_with(" ...\n"));
    }

    #[test]
    fn the_headers_say_what_the_file_is_and_where_the_rest_is() {
        let text = header("0.2.3", &MIDNIGHT, "2026-12-06_00-01");
        assert!(text.starts_with("Warcraft I Port plugin 0.2.3"));
        assert!(text.contains("begun 2026-12-06 00:01:37") && text.contains("2026-12-06_00-01_reads.log") && text.contains("\"Debug Log\""));
        assert!(text.ends_with("\n\n"));
        let text = match_header("0.2.3", &MIDNIGHT, "Garden of war BNE.pud", "2026-12-06_00-01");
        assert!(text.contains("one match, begun 2026-12-06 00:01:37") && text.contains("Map: Garden of war BNE.pud.") && text.contains("2026-12-06_00-01.log"));
        assert!(text.ends_with("\n\n"));
    }

    #[test]
    fn a_file_is_known_by_its_name() {
        let launch = |stamp| Kind::Launch { stamp };
        assert_eq!(kind("2026-12-06_00-01.log"), launch("2026-12-06_00-01"));
        assert_eq!(kind("2026-12-06_00-01_2.log"), launch("2026-12-06_00-01"));
        assert_eq!(kind("2026-12-06_00-01_reads.log"), launch("2026-12-06_00-01"));
        assert_eq!(kind("2026-12-06_00-01-37.log"), launch("2026-12-06_00-01-37"));
        assert_eq!(kind("2026-12-06_00-01-37_12.log"), launch("2026-12-06_00-01-37"));
        assert_eq!(kind("match_2026-12-06_00-10-54_Garden_of_war_BNE.log"), Kind::Match);
        assert_eq!(kind("match_2026-12-06_00-10-54_Garden_of_war_BNE_2.log"), Kind::Match);
        // anything else is not the plugin's to take away
        for other in ["notes.txt", "2026-12-06_00-01.txt", "2026-12-06_00-01_x.log", "2026-12-06_00-01_.log", "2026-12-06.log", "match_.log", "w2r.log", "x2026-12-06_00-01.log", "2026-12-06_00-0a.log", "probe.txt", ".log"] {
            assert_eq!(kind(other), Kind::Other, "{other}");
        }
        assert_eq!((part_name("a", 1), part_name("a", 2), part_name("a", 0)), ("a.log".to_string(), "a_2.log".to_string(), "a.log".to_string()));
    }

    #[test]
    fn launch_logs_are_kept_for_fifty_launches_or_fourteen_days_whichever_covers_more() {
        let today = days(2026, 12, 6);
        // sixty launches, one a day, the latest today: fifty are kept by their number
        let mut names: Vec<String> = Vec::new();
        for back in 0..60 {
            let (mut year, mut month, mut day) = (2026, 12, 6 - back);
            while day < 1 {
                month -= 1;
                if month < 1 {
                    (year, month) = (year - 1, 12);
                }
                day += [31, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31][month as usize - 1];
            }
            names.push(format!("{year:04}-{month:02}-{day:02}_20-00.log"));
        }
        names.push("2026-10-08_20-00_reads.log".to_string()); // of the oldest launch
        names.push("2026-10-08_20-00_2.log".to_string());
        names.push("match_2026-10-08_20-05-00_Old_map.log".to_string());
        names.push("somebody-elses.log".to_string());
        let mut gone = stale(&names, today);
        gone.sort();
        assert_eq!(gone.len(), 12, "ten launches go, the oldest with its three files: {gone:?}");
        assert!(gone.iter().all(|name| name.as_str() < "2026-10-18"), "{gone:?}");
        assert!(gone.contains(&"2026-10-08_20-00_reads.log".to_string()) && gone.contains(&"2026-10-08_20-00_2.log".to_string()));
        assert!(gone.iter().all(|name| kind(name) != Kind::Match && kind(name) != Kind::Other));

        // many launches within fourteen days: the days keep them all
        let busy: Vec<String> = (0..80).map(|n| format!("2026-12-0{}_{:02}-{:02}.log", 1 + n % 6, n / 6, n % 60)).collect();
        assert!(stale(&busy, today).is_empty());
        // and the same eighty a year on: thirty go
        assert_eq!(stale(&busy, today + 365).len(), 30);
        // a launch of exactly fourteen days ago is still kept; of fifteen, not
        let mut edge: Vec<String> = (0..50).map(|n| format!("2026-12-06_10-{n:02}.log")).collect();
        edge.push("2026-11-22_10-00.log".to_string());
        edge.push("2026-11-21_10-00.log".to_string());
        assert_eq!(stale(&edge, today), ["2026-11-21_10-00.log"]);
        assert!(stale(&[], today).is_empty());
    }

    #[test]
    fn a_map_gives_a_plain_part_of_a_file_name() {
        assert_eq!(map_part(r"C:\Program Files (x86)\Warcraft II Remastered\x86\Maps\Ladder\Garden of war BNE.pud"), "Garden_of_war_BNE");
        assert_eq!(map_part("Maps/W1 Human 01.pud"), "W1_Human_01");
        assert_eq!(map_part("woodw.pud"), "woodw");
        assert_eq!(map_part("no-ending"), "no-ending");
        assert_eq!(map_part(""), "unknown-map");
        assert_eq!(map_part("...pud"), "unknown-map");
        assert_eq!(map_part(&format!("{}.pud", "é".repeat(60))), "unknown-map");
        assert_eq!(map_part(&format!("{}.pud", "a".repeat(60))).len(), 40);
    }

    #[test]
    fn the_logs_folder_is_found_from_where_the_plugin_is() {
        let root = Path::new(r"C:\Users\Somebody\Saved Games\Warcraft2Remastered\w2r");
        let logs = root.join("logs");
        assert_eq!(logs_beside(&root.join(r"plugins\w1r-port\w1r_port_plugin.dll")), Some(logs.clone()));
        assert_eq!(logs_beside(&root.join(r"Plugins\w1r-port\bin\w1r_port_plugin.dll")), Some(logs.clone()));
        // a file that is not under a plugins folder, or is itself named so, gives nothing
        assert_eq!(logs_beside(Path::new(r"C:\somewhere\w1r_port_plugin.dll")), None);
        assert_eq!(logs_beside(Path::new(r"C:\somewhere\plugins")), None);
        assert_eq!(logs_under(Path::new(r"C:\Users\Somebody")), logs);
        assert!(own_file().is_some_and(|file| file.is_file()));
    }

    #[test]
    fn the_plugins_own_folder_is_made_inside_a_logs_folder_that_is_there() {
        let logs = test_folder("folder");
        fs::remove_dir_all(&logs).expect("taken away again");
        // the loader's logs folder is not the plugin's to make
        assert_eq!(own_folder_in(&logs), None);
        assert!(!logs.exists());
        fs::create_dir_all(&logs).expect("a folder to test in");
        let own = logs.join("w1r-port");
        assert_eq!(own_folder_in(&logs), Some(own.clone()));
        assert!(own.is_dir());
        // a second time it is simply there, with what is in it
        fs::write(own.join("kept.log"), "kept").expect("a file");
        assert_eq!(own_folder_in(&logs), Some(own.clone()));
        assert_eq!(fs::read_to_string(own.join("kept.log")).ok().as_deref(), Some("kept"));
        fs::remove_dir_all(&logs).expect("the test's folder taken away");
    }

    #[test]
    fn a_full_part_is_left_and_the_log_goes_on_in_the_next_with_nothing_dropped() {
        let folder = test_folder("roll");
        let read = |name: &str| fs::read_to_string(folder.join(name)).ok();
        let mut log = Roll::start(&folder, "2026-12-06_00-01", 20).expect("a log");
        assert!(log.put(b"0123456789\n") && log.put(b"abcdefgh\n"));
        assert_eq!(read("2026-12-06_00-01.log").as_deref(), Some("0123456789\nabcdefgh\n"));
        // the next text would take the part past its cap: it starts part 2 whole
        assert!(log.put(b"next part\n"));
        assert_eq!(read("2026-12-06_00-01.log").as_deref(), Some("0123456789\nabcdefgh\n"));
        assert_eq!(read("2026-12-06_00-01_2.log").as_deref(), Some("next part\n"));
        // a text longer than the cap is still written whole, in a part of its own
        assert!(log.put(b"a text that is longer than the cap of twenty bytes\n") && log.put(b"after\n"));
        assert_eq!(read("2026-12-06_00-01_3.log").as_deref(), Some("a text that is longer than the cap of twenty bytes\n"));
        assert_eq!(read("2026-12-06_00-01_4.log").as_deref(), Some("after\n"));
        assert_eq!(log.name(), "2026-12-06_00-01.log");
        assert!(log.has("2026-12-06_00-01.log") && log.has("2026-12-06_00-01_3.log") && !log.has("2026-12-06_00-02.log") && !log.has("2026-12-06_00-01-37.log"));
        drop(log);
        // opened again in the same launch, it goes on at the end of its last part
        let mut again = Roll::start(&folder, "2026-12-06_00-01", 20).expect("the same log");
        assert!(again.put(b"and on\n"));
        assert_eq!(read("2026-12-06_00-01_4.log").as_deref(), Some("after\nand on\n"));
        drop(again);
        fs::remove_dir_all(&folder).expect("the test's folder taken away");
    }

    #[test]
    fn a_second_launch_in_one_minute_gets_the_seconds_in_its_name() {
        let folder = test_folder("stem");
        assert_eq!(launch_stem(&folder, &MIDNIGHT), "2026-12-06_00-01");
        fs::write(folder.join("2026-12-06_00-01.log"), "the first launch").expect("a file");
        assert_eq!(launch_stem(&folder, &MIDNIGHT), "2026-12-06_00-01-37");
        fs::remove_dir_all(&folder).expect("the test's folder taken away");
    }

    #[test]
    fn a_sweep_takes_old_launch_logs_and_nothing_else() {
        let folder = test_folder("sweep");
        let today = days(2026, 12, 6);
        for n in 0..KEEP_LAUNCHES {
            fs::write(folder.join(format!("2026-12-06_10-{n:02}.log")), "new").expect("a file");
        }
        for name in ["2026-01-01_10-00.log", "2026-01-01_10-00_2.log", "2026-01-01_10-00_reads.log", "match_2026-01-01_10-05-00_Old.log", "notes.txt", "other.log"] {
            fs::write(folder.join(name), "old").expect("a file");
        }
        fs::create_dir(folder.join("2026-01-02_10-00.log")).expect("a folder that only looks like a log");
        assert_eq!(sweep(&folder, today), 3);
        let mut left: Vec<String> = names_in(&folder).into_iter().filter(|name| !name.starts_with("2026-12-06")).collect();
        left.sort();
        assert_eq!(left, ["match_2026-01-01_10-05-00_Old.log", "notes.txt", "other.log"]);
        assert!(folder.join("2026-01-02_10-00.log").is_dir());
        assert_eq!(sweep(&folder, today), 0);
        fs::remove_dir_all(&folder).expect("the test's folder taken away");
    }

    #[test]
    fn a_clean_up_would_take_the_match_files_but_not_the_match_being_played() {
        let folder = test_folder("clean");
        for name in ["match_2026-12-05_20-00-00_A.log", "match_2026-12-05_20-00-00_A_2.log", "match_2026-12-06_00-10-54_B.log", "2026-12-06_00-01.log", "notes.txt"] {
            fs::write(folder.join(name), "12345").expect("a file");
        }
        let all = match_files(&folder, None);
        assert_eq!((all.len(), all.iter().map(|(_, size)| size).sum::<u64>()), (3, 15));
        let open = Roll::start(&folder, "match_2026-12-06_00-10-54_B", CAP).expect("the match being played");
        let mut others: Vec<String> = match_files(&folder, Some(&open)).into_iter().filter_map(|(path, _)| path.file_name().map(|name| name.to_string_lossy().into_owned())).collect();
        others.sort();
        assert_eq!(others, ["match_2026-12-05_20-00-00_A.log", "match_2026-12-05_20-00-00_A_2.log"]);
        drop(open);
        fs::remove_dir_all(&folder).expect("the test's folder taken away");
    }

    #[test]
    fn a_launch_writes_its_log_its_matches_and_its_reads_and_nothing_while_switched_off() {
        // the one test that uses the plugin's state as the game does, from loading to closing
        let logs = test_folder("launch");
        *TEST_LOGS.lock().expect("the test's folder") = Some(logs.clone());
        let own = logs.join(FOLDER);
        let files = || {
            let mut names = names_in(&own);
            names.sort();
            names
        };
        let read = |name: &str| fs::read_to_string(own.join(name)).unwrap_or_default();

        // loaded with the switch off: no folder, no file, nothing said
        assert_eq!(begin(false), Ok(None));
        assert!(!on() && !own.exists());
        assert!(!note(Area::Plugin, "not said") && !match_note(Area::Match, "not said") && !match_put("not said"));
        assert_eq!(match_begin("a map.pud"), None);
        assert!(!in_match() && reads_file().is_none());
        assert_eq!(match_logs(), (0, 0));

        // switched on from the card: the folder is made and the launch's log begins
        let log = switch(true).expect("switched on").expect("a log's name");
        assert_eq!(kind(&log), Kind::Launch { stamp: log.trim_end_matches(".log") });
        assert!(on() && files() == [log.clone()]);
        assert!(note(Area::Plugin, "loaded"));
        assert!(read(&log).starts_with("Warcraft I Port plugin") && read(&log).contains("debug log switched on") && read(&log).ends_with("plugin  loaded\n"));

        // a match: a file of its own, with lines and a table; the launch's log does not get them
        let game = match_begin(r"C:\Maps\Garden of war BNE.pud").expect("a match file");
        assert!(game.starts_with("match_") && game.ends_with("_Garden_of_war_BNE.log") && kind(&game) == Kind::Match);
        assert!(in_match() && match_note(Area::Match, "match start") && match_put("Table: read\n  00 01\n"));
        assert!(read(&game).contains(r"Map: C:\Maps\Garden of war BNE.pud.") && read(&game).ends_with("match   match start\nTable: read\n  00 01\n"));
        assert!(!read(&log).contains("Table: read"));
        // the match being played is not for a clean-up
        assert_eq!(match_logs(), (0, 0));
        assert_eq!(clean_match_logs(), (0, 0));
        match_end();
        assert!(!in_match() && !match_note(Area::Match, "after the end"));

        // the launch's list of file reads is written whole each time
        let (mut reads, reads_name) = reads_file().expect("the list's file");
        assert_eq!(reads_name, format!("{}_reads.log", log.trim_end_matches(".log")));
        reads.write_all(b"first writing").expect("written");
        drop(reads);
        let (mut reads, _) = reads_file().expect("the list's file again");
        reads.write_all(b"second").expect("written");
        drop(reads);
        assert_eq!(read(&reads_name), "second");

        // switched off: said once, then nothing more; on again goes on in the same log
        assert_eq!(switch(false), Ok(None));
        assert!(!note(Area::Plugin, "while off") && match_begin("x.pud").is_none());
        assert_eq!(switch(true), Ok(Some(log.clone())));
        assert!(note(Area::Plugin, "back"));
        let text = read(&log);
        assert!(text.contains("debug log switched off") && !text.contains("while off") && text.ends_with("plugin  back\n"));
        assert_eq!(text.matches("Warcraft I Port plugin").count(), 1, "one header a launch");
        assert_eq!(files().len(), 3, "{:?}", files());

        // the ended match's file is kept until a clean-up, which leaves everything else
        assert_eq!(match_logs().0, 1);
        assert_eq!(clean_match_logs(), (1, 0));
        assert_eq!(files(), [log.clone(), reads_name]);

        close();
        assert!(!note(Area::Plugin, "after closing"));
        ON.store(false, Ordering::Release);
        *TEST_LOGS.lock().expect("the test's folder") = None;
        fs::remove_dir_all(&logs).expect("the test's folder taken away");
    }
}
