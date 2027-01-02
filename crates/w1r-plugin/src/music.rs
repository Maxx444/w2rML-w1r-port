//! Warcraft I's music on the port's maps, played by Warcraft II itself.
//!
//! The loader lets a plugin add songs of its own to the game's music (its ABI 1.10.0): it names a
//! WAV, MP3 or OGG file in the plugin's data folder, and says where the song is to be heard. The
//! loader decodes the file, and the game plays it as it plays its own songs, so the game's Music
//! Volume holds for it. So this module decodes nothing and hooks nothing. It
//!
//! - puts the songs of the chosen version into the plugin's data folder (`fetch`, on a thread of its
//!   own), since the loader reads nothing outside of it. Each is a second name for the file in the
//!   player's own Warcraft I Remastered (a hard link), which takes no room; only where Windows gives
//!   none, as on another drive, is it a copy. The other version's are
//!   put there too once it is chosen;
//! - tells the loader of them (`tick`). While another version's songs are not all there, the ones
//!   before go on, so that nothing of Warcraft II's is heard in between;
//! - answers each time the game is about to pick a song (`asked`, the loader's event 19): on the
//!   port's maps in single player Warcraft I's, anywhere else what was there before.
//!
//! **The choice** is made in the game's own list "Music Version" (`musicrow.rs`). There are two: one for the
//! port's maps and campaign, which is Warcraft I's Remastered until the player says otherwise, and one for
//! everything else, which is Warcraft II's until then. Random (since 0.21.0, seq 493 and 497) is both
//! versions of Warcraft I's and both of Warcraft II's, with the same chance for each. The loader is told of as
//! many songs of Warcraft I's as of Warcraft II's, and picks among them: one by chance each time a screen opens, and
//! in a match all of the player's race in a new order (seq 511). It names a song of Warcraft II's without its version, which the game then takes
//! from its own setting. That one is not touched: the version is drawn when the game opens the song's file (`drawn`).
//!
//! **Which song plays when** is Warcraft I's own rule, read from its program: in a mission of
//! the campaign the song its level names (at C8h: 2, 3, 4 in turn for Humans, 5, 6, 7 for Orcs), on any other map one of
//! these six by chance for either side (its `004E5F58`), the human war room with a briefing of either
//! side (15), the orc war room with the menus (16), each side's songs for a mission lost (8, 9), won
//! (10, 11) and the last one won (12, 13). That one song goes on through
//! the match (since 0.21.0, seq 514; until then all six followed one another). In Warcraft II's own games, for which
//! Warcraft I has no rule, all six do so still.
//!
//! **Every song goes round as a whole**, as Warcraft II's own do. Warcraft I's go round from a place of
//! their own, and until 0.19.1 the loader was told of it. But in its menus the game asks in every frame
//! whether the song is over (its `004F8CB0`), and it measures how far a song is from that place on
//! (`00552E00`): before it that is less than nothing, which the game takes for the end, and it stops the
//! song. So the war rooms were silent there, in the menus and in the port's briefings (seq 405).
//!
//! The loader's calls for music are newer than the version of its interface this plugin is built with,
//! so they are reached by their places in its table (`PLACES`), which its published interface fixes.

use crate::campaign::{Mission, Side, MISSIONS};
use crate::logic::Seen;
use core::ffi::c_void;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};
use w2r_abi::*;

/// The settings' keys.
const CHOICE: &str = "w1_music";
const CHOICES: [&str; 4] = ["Warcraft I Remastered", "Warcraft I Classic", "Warcraft II", "Random"];
const ELSEWHERE: &str = "w1_music_elsewhere";
const CHOICES_ELSEWHERE: [&str; 4] = ["Warcraft II", "Warcraft I Remastered", "Warcraft I Classic", "Random"];
/// Random's number in both: behind the others, whose numbers are stored already.
const RANDOM: i64 = 3;
/// The switch of 0.19.0 that `ELSEWHERE` takes the place of.
const EVERYWHERE: &str = "w1_music_everywhere";

/// The loader's event: the game is about to pick a song.
pub const ASK: W2rEventId = 19;

/// What a song is picked for, as the loader numbers it.
const MENU: u32 = 1;
const BRIEFING: u32 = 2;
const MISSION_WON: u32 = 3;
const WON: u32 = 4;
const LOST: u32 = 5;
const MATCH: u32 = 6;
/// The local player's side.
const HUMAN: u32 = 1;
const ORC: u32 = 2;
const SHUFFLED: u32 = 1;

/// Where the loader's calls are in its table, in a 32-bit program: for a context, for a match, and to
/// make a song known. The table has to be at least as long as `LONG_ENOUGH`.
const PLACES: [usize; 3] = [232, 236, 244];
const LONG_ENOUGH: u32 = 252;

/// Where a song goes on from at its end. Nothing else: see above.
const FROM_ITS_BEGINNING: u32 = 0;

/// Between two songs made known, where the loader had to decode the one before.
const APART: Duration = Duration::from_millis(500);
/// Longer than this, and it was decoded; the next one then waits for another frame.
const AT_ONCE: Duration = Duration::from_millis(20);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Version {
    Remastered,
    Classic,
}

/// What can be picked beside the game's own.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pick {
    Only(Version),
    /// Any of Warcraft I's two versions and Warcraft II's two.
    Random,
}

impl Pick {
    fn versions(self) -> &'static [Version] {
        match self {
            Pick::Only(Version::Remastered) => &[Version::Remastered],
            Pick::Only(Version::Classic) => &[Version::Classic],
            Pick::Random => &[Version::Remastered, Version::Classic],
        }
    }
}

/// What is chosen: for the port's maps and campaign, and for everything else. None is Warcraft II's.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Choice {
    port: Option<Pick>,
    elsewhere: Option<Pick>,
}

const THEIRS_ONLY: Choice = Choice { port: None, elsewhere: None };

impl Choice {
    /// As it is stored. What was never stored reads as 0.
    fn stored([port, elsewhere]: [i64; 2]) -> Choice {
        let pick = |number: i64, first: i64| match number {
            RANDOM => Some(Pick::Random),
            _ if number == first => Some(Pick::Only(Version::Remastered)),
            _ if number == first + 1 => Some(Pick::Only(Version::Classic)),
            _ => None,
        };
        Choice { port: pick(port, 0), elsewhere: pick(elsewhere, 1) }
    }

    fn to_store(self) -> [i64; 2] {
        let number = |pick: Option<Pick>, first: i64, theirs: i64| match pick {
            None => theirs,
            Some(Pick::Only(version)) => first + version as i64,
            Some(Pick::Random) => RANDOM,
        };
        [number(self.port, 0, 2), number(self.elsewhere, 1, 0)]
    }

    /// The player picks from the game's list, in a match on the port's maps or anywhere else. A version of
    /// Warcraft I's or Random picked elsewhere is also for the port's maps; those keep theirs when it is Warcraft II's.
    fn picked(self, in_port: bool, pick: Option<Pick>) -> Choice {
        match in_port {
            true => Choice { port: pick, ..self },
            false => Choice { port: pick.or(self.port), elsewhere: pick },
        }
    }

    fn uses(self, version: Version) -> bool {
        [self.port, self.elsewhere].into_iter().flatten().any(|pick| pick.versions().contains(&version))
    }
}

/// A song of Warcraft I's: its two files, without endings.
#[derive(Debug, PartialEq, Eq)]
pub struct Song {
    remastered: &'static str,
    classic: &'static str,
}

const fn song(remastered: &'static str, classic: &'static str) -> Song {
    Song { remastered, classic }
}

/// In the order they are made known, so that the ones heard first are there first.
const SONGS: [Song; 14] = [
    song("warroomh_r", "warrh_opl"),
    song("human1_r", "human1_opl"),
    song("orc1_r", "orc1_opl"),
    song("human2_r", "human2_opl"),
    song("orc2_r", "orc2_opl"),
    song("human3_r", "human3_opl"),
    song("orc3_r", "orc3_opl"),
    song("humanv_r", "humv_opl"),
    song("orcv_r", "orcv_opl"),
    song("humandth_r", "humdth_opl"),
    song("orcdeath_r", "orcdth_opl"),
    song("humanvf_r", "humvf_opl"),
    song("orcvf_r", "orcvf_opl"),
    song("warroomo_r", "warro_opl"),
];
const BRIEFING_ROOM: &[usize] = &[0];
const MENU_ROOM: &[usize] = &[13];
const IN_MATCH: &[usize] = &[1, 2, 3, 4, 5, 6];
/// By side: for Random, which keeps the races apart.
const IN_MATCH_OF: [&[usize]; 2] = [&[1, 3, 5], &[2, 4, 6]];
/// By side.
const AFTER_VICTORY: [&[usize]; 2] = [&[7], &[8]];
const AFTER_DEFEAT: [&[usize]; 2] = [&[9], &[10]];
const AFTER_THE_LAST: [&[usize]; 2] = [&[11], &[12]];

/// Warcraft II's songs for Random, by the loader's names for them: as many as Warcraft I's two versions have
/// there. In a match the six of the player's side; anywhere else its one song, once for each version.
fn theirs(context: u32, side: u32) -> &'static [&'static str] {
    let orc = side == ORC;
    match context {
        MATCH if orc => &["orc1", "orc2", "orc3", "orc4", "orc5", "orc6"],
        MATCH => &["human1", "human2", "human3", "human4", "human5", "human6"],
        // in the menus whichever side was played
        MENU => &["orc_war_room"; 2],
        BRIEFING if orc => &["orc_war_room"; 2],
        BRIEFING => &["human_war_room"; 2],
        WON | MISSION_WON if orc => &["orc_victory"; 2],
        WON | MISSION_WON => &["human_victory"; 2],
        LOST if orc => &["orc_defeat"; 2],
        LOST => &["human_defeat"; 2],
        _ => &[],
    }
}

/// How the files of Warcraft II's songs end: Remastered and Classic.
const ENDINGS: [&[u8]; 2] = [b"_r.WAV", b"_opl.WAV"];
/// Those there are in both versions. For the others, a match's first and last, the game has one file for both.
const IN_BOTH: [&[u8]; 14] = [
    b"human2", b"human3", b"human4", b"human5", b"orc2", b"orc3", b"orc4", b"orc5", b"hwarroom", b"owarroom", b"hvictory", b"ovictory", b"hdefeat", b"odefeat",
];

/// The path of a song of Warcraft II's in this version; nothing where that is no such song, or the path is
/// this version's already.
fn in_version(asked: &[u8], classic: bool) -> Option<Vec<u8>> {
    let cut = |end: &[u8]| {
        let (song, ending) = asked.split_at_checked(asked.len().checked_sub(end.len())?)?;
        ending.eq_ignore_ascii_case(end).then_some(song)
    };
    let [wanted, other] = if classic { [ENDINGS[1], ENDINGS[0]] } else { ENDINGS };
    let song = cut(other)?;
    let mut parts = song.rsplit(|byte| matches!(byte, b'\\' | b'/'));
    let (name, folder) = (parts.next()?, parts.next()?);
    (folder.eq_ignore_ascii_case(b"music") && IN_BOTH.iter().any(|one| one.eq_ignore_ascii_case(name))).then(|| [song, wanted].concat())
}

/// Any number. Each of these has a seed of its own, which is all that is needed here.
fn chance() -> u64 {
    use std::hash::{BuildHasher, Hasher};
    std::collections::hash_map::RandomState::new().build_hasher().finish()
}

impl Song {
    fn file(&self, version: Version) -> &'static str {
        match version {
            Version::Remastered => self.remastered,
            Version::Classic => self.classic,
        }
    }

    /// What the loader knows it by, and the copy's name without its ending.
    fn id(&self, version: Version) -> String {
        format!("w1_{}", self.file(version))
    }

    fn copy(&self, version: Version) -> String {
        format!("{}.ogg", self.id(version))
    }
}

// ---------------------------------------------------------------- the files

/// A song that is in the plugin's folder.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Here {
    version: Version,
    song: usize,
}

/// Puts `from` at `to`, as a link where that can be and else as a copy of `whole`. It gets its name when
/// it is whole. Never writes into a file that is there: it could be a link to Warcraft I's own.
fn place(from: &Path, whole: &[u8], to: &Path) -> std::io::Result<()> {
    use std::io::Write;
    let part = to.with_extension("part");
    match std::fs::remove_file(&part) {
        Err(why) if why.kind() != std::io::ErrorKind::NotFound => return Err(why),
        _ => {}
    }
    let put = std::fs::hard_link(from, &part)
        .or_else(|_| std::fs::OpenOptions::new().write(true).create_new(true).open(&part)?.write_all(whole))
        .and_then(|()| std::fs::rename(&part, to));
    if put.is_err() {
        let _ = std::fs::remove_file(&part);
    }
    put
}

/// Brings one song, unless the same is there already.
fn fetch(song: usize, version: Version, music: &Path, data: &Path) -> Result<Here, String> {
    let name = SONGS[song].file(version);
    let from = music.join(format!("{name}.ogg"));
    let whole = std::fs::read(&from).map_err(|why| format!("{name} could not be read: {why}"))?;
    if !whole.starts_with(b"OggS") {
        return Err(format!("{name} is not a song this version knows"));
    }
    let to = data.join(SONGS[song].copy(version));
    if std::fs::read(&to).ok().as_ref() != Some(&whole) {
        std::fs::create_dir_all(data).and_then(|()| place(&from, &whole, &to)).map_err(|why| format!("{name} could not be put in the plugin's data folder: {why}"))?;
    }
    Ok(Here { version, song })
}

/// The thread that copies.
struct Fetching {
    stop: Arc<AtomicBool>,
    here: Arc<Mutex<Vec<Here>>>,
    thread: Option<JoinHandle<()>>,
}

impl Fetching {
    fn begin(version: Version, music: PathBuf, data: PathBuf) -> Fetching {
        let (stop, here) = (Arc::new(AtomicBool::new(false)), Arc::new(Mutex::new(Vec::new())));
        let (stopped, arrives) = (stop.clone(), here.clone());
        let thread = std::thread::Builder::new().name("w1 music".into()).spawn(move || {
            let mut came = 0;
            for song in 0..SONGS.len() {
                if stopped.load(Ordering::Acquire) {
                    return;
                }
                match fetch(song, version, &music, &data) {
                    Ok(one) => {
                        came += 1;
                        lock(&arrives).push(one);
                    }
                    Err(why) => say(&format!("music: {why}")),
                }
            }
            say(&format!("music: {came} of Warcraft I's {} songs ({version:?}) are in the plugin's data folder", SONGS.len()));
        });
        Fetching { stop, here, thread: thread.ok() }
    }
}

impl Drop for Fetching {
    /// Waits for the song that is being copied, a moment at most: no thread of a plugin may outlive it.
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Release);
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

// ---------------------------------------------------------------- what is heard where

/// What is to be done with the loader or the game. Done with nothing locked: the game asks for a song
/// in the middle of `Again`.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Act {
    /// A song made known.
    Know(Here),
    Forget(String),
    /// The songs for a context and side; none gives it back.
    Context { context: u32, side: u32, songs: Vec<String> },
    Playlist { side: u32, songs: Vec<String> },
    /// The song that plays is stopped and one is picked anew: for this track of the game's, or the one
    /// that plays.
    Again(Option<u16>),
}

/// The match that is played, or was last.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Place {
    ours: bool,
    alone: bool,
    /// Warcraft I's mission, on a map of one.
    mission: Option<Mission>,
}

impl Place {
    fn of(seen: &Seen) -> Place {
        Place { ours: seen.would_act(), alone: seen.networked == Some(false), mission: seen.map.as_deref().and_then(Mission::of_map) }
    }

    /// Where in `IN_MATCH` the song of this match is, by Warcraft I's rule. `lot` is the one drawn.
    fn song(&self, lot: usize) -> usize {
        self.mission.map_or(lot, |mission| (mission.number - 1) % 3 * 2 + usize::from(mission.side == Side::Orc))
    }
}

struct State {
    choice: Choice,
    /// The songs the loader took.
    known: Vec<(Version, usize)>,
    /// The songs it was told of, taken or not.
    told: Vec<(Version, usize)>,
    place: Option<Place>,
    /// Where in `IN_MATCH` the song is that was drawn for this match.
    lot: usize,
    /// Warcraft I's briefing is on the screen.
    briefing: bool,
    /// The last thing a song was picked for.
    picked: Option<(u32, u32)>,
    /// What the loader has from this plugin: for a context and side, these songs.
    given: Vec<((u32, u32), Vec<String>)>,
}

impl State {
    const fn new() -> State {
        State { choice: THEIRS_ONLY, known: Vec::new(), told: Vec::new(), place: None, lot: 0, briefing: false, picked: None, given: Vec::new() }
    }

    /// Whether what plays now is picked at random.
    fn at_random(&self) -> bool {
        self.picked.and_then(|(context, side)| self.wanted(context, side)).is_some_and(|(pick, _)| pick == Pick::Random)
    }

    /// Whether a match on the port's maps is played now, so that the list is about the port's music.
    fn in_port(&self) -> bool {
        self.picked.is_some_and(|(context, _)| context == MATCH) && self.place.is_some_and(|place| place.ours)
    }

    /// What the choice comes to for a context and side: what is picked and the songs that belong there, known to
    /// the loader or not; none where the game keeps its own.
    fn wanted(&self, context: u32, side: u32) -> Option<(Pick, &'static [usize])> {
        let side = usize::from(side == ORC);
        let Choice { port, elsewhere } = self.choice;
        // the match that is played, or was last, and what comes after it
        let match_s = self.place.and_then(|place| if place.ours { port } else { elsewhere.filter(|_| place.alone) });
        let last = self.place.is_some_and(|place| place.ours && place.mission.is_some_and(|mission| mission.number == MISSIONS));
        let (pick, songs) = match context {
            MATCH if match_s == Some(Pick::Random) => (match_s, IN_MATCH_OF[side]),
            MATCH => (
                match_s,
                match self.place.filter(|place| place.ours).map(|place| place.song(self.lot)) {
                    Some(at) => &IN_MATCH[at..=at],
                    None => IN_MATCH,
                },
            ),
            BRIEFING => (if self.briefing { port } else { match_s }, BRIEFING_ROOM),
            MENU => (elsewhere, MENU_ROOM),
            WON | MISSION_WON => (match_s, if last { AFTER_THE_LAST[side] } else { AFTER_VICTORY[side] }),
            LOST => (match_s, AFTER_DEFEAT[side]),
            _ => (None, &[][..]),
        };
        pick.map(|pick| (pick, songs))
    }

    /// What the loader is told for a context and side. Nothing where that changes nothing; where the songs are not
    /// all there yet what was before stays. Another plugin's songs are left alone.
    fn tell(&mut self, context: u32, side: u32) -> Option<Act> {
        let had = self.given.iter().position(|(given, _)| *given == (context, side));
        let songs = match self.wanted(context, side) {
            None => {
                self.given.remove(had?);
                Vec::new()
            }
            Some((pick, songs)) => {
                let all = || pick.versions().iter().flat_map(|version| songs.iter().map(|song| (*version, *song)));
                let all_told = all().all(|one| self.told.contains(&one));
                let mut known: Vec<String> = all().filter(|one| self.known.contains(one)).map(|(version, song)| SONGS[song].id(version)).collect();
                if pick == Pick::Random && !known.is_empty() {
                    known.extend(theirs(context, side).iter().map(|id| id.to_string()));
                }
                if !all_told || known.is_empty() || had.is_some_and(|at| self.given[at].1 == known) {
                    return None;
                }
                match had {
                    Some(at) => self.given[at].1 = known.clone(),
                    None => self.given.push(((context, side), known.clone())),
                }
                known
            }
        };
        Some(if context == MATCH { Act::Playlist { side, songs } } else { Act::Context { context, side, songs } })
    }

    fn asked(&mut self, context: u32, side: u32, seen: impl FnOnce() -> Place) -> Vec<Act> {
        // what comes after a match belongs to the match, whatever is chosen by then
        if matches!(context, MATCH | BRIEFING) || self.place.is_none() && context != MENU {
            self.place = Some(seen());
        }
        if context == MATCH {
            self.lot = (chance() % IN_MATCH.len() as u64) as usize;
        }
        self.picked = Some((context, side));
        self.tell(context, side).into_iter().collect()
    }

    /// Everything given back, and the songs forgotten.
    fn withdraw(&mut self) -> Vec<Act> {
        let back = |((context, side), _)| if context == MATCH { Act::Playlist { side, songs: Vec::new() } } else { Act::Context { context, side, songs: Vec::new() } };
        let mut acts: Vec<Act> = self.given.drain(..).map(back).collect();
        acts.extend(self.known.drain(..).map(|(version, song)| Act::Forget(SONGS[song].id(version))));
        self.told.clear();
        acts
    }

    /// What plays now is told anew, and begins anew if that is a change.
    fn now(&mut self) -> Vec<Act> {
        let Some((context, side)) = self.picked else { return Vec::new() };
        self.tell(context, side).into_iter().flat_map(|act| [act, Act::Again(None)]).collect()
    }

    /// Another choice. Whether the songs have to be fetched is the caller's to see.
    fn choose(&mut self, choice: Choice) -> Vec<Act> {
        if self.choice == choice {
            return Vec::new();
        }
        self.choice = choice;
        self.now()
    }

    /// The next song the loader is to be told of: first those for what plays now. The others wait for the end
    /// of a match, which decoding them would hold up.
    fn next(&self, here: &[Here]) -> Option<Act> {
        let new = |version: Version, song: usize| here.iter().find(|one| (one.version, one.song) == (version, song) && !self.told.contains(&(version, song)));
        let wanted = self.picked.and_then(|(context, side)| self.wanted(context, side));
        if let Some(one) = wanted.and_then(|(pick, songs)| pick.versions().iter().find_map(|version| songs.iter().find_map(|song| new(*version, *song)))) {
            return Some(Act::Know(*one));
        }
        if self.picked.is_some_and(|(context, _)| context == MATCH) {
            return None;
        }
        here.iter().find(|one| self.choice.uses(one.version) && new(one.version, one.song).is_some()).map(|one| Act::Know(*one))
    }

    fn told(&mut self, version: Version, song: usize, taken: bool) -> Vec<Act> {
        self.told.push((version, song));
        if taken {
            self.known.push((version, song));
        }
        self.now()
    }

    fn screen(&mut self, screen: Screen) -> Vec<Act> {
        let opens = matches!(screen, Screen::Briefing(_));
        if self.briefing == opens {
            return Vec::new();
        }
        self.briefing = opens;
        let heard = self.given.iter().any(|((context, _), _)| *context == BRIEFING);
        // the game's side may be the last match's, so both are told
        let mut acts: Vec<Act> = [HUMAN, ORC].into_iter().filter_map(|side| self.tell(BRIEFING, side)).collect();
        match screen {
            Screen::Briefing(side) if !acts.is_empty() => acts.push(Act::Again(Some(if side == Side::Human { 20 } else { 21 }))),
            Screen::Menu if heard => acts.push(Act::Again(Some(22))),
            _ => {}
        }
        acts
    }
}

/// What the port's menu shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Screen {
    Briefing(Side),
    /// Back from a briefing to the menus.
    Menu,
    /// On from a briefing to its match, which starts its own music.
    Match,
}

static STATE: Mutex<State> = Mutex::new(State::new());
/// One for each version that was chosen since the game was started.
static FETCHING: Mutex<Vec<(Version, Fetching)>> = Mutex::new(Vec::new());
static LAST: Mutex<Option<Instant>> = Mutex::new(None);

fn lock<T>(what: &Mutex<T>) -> MutexGuard<'_, T> {
    what.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
}

fn say(text: &str) {
    crate::journal::note(crate::journal::Area::Plugin, text);
}

// ---------------------------------------------------------------- the loader and the game

type ContextFn = unsafe extern "C" fn(*mut c_void, u32, u32, *const W2rStr, u32) -> W2rStatus;
type PlaylistFn = unsafe extern "C" fn(*mut c_void, u32, *const W2rStr, u32, u32) -> W2rStatus;
type KnowFn = unsafe extern "C" fn(*mut c_void, W2rStr, W2rStr, u32) -> W2rStatus;

#[derive(Clone, Copy)]
struct Calls {
    context: ContextFn,
    playlist: PlaylistFn,
    know: KnowFn,
}

fn calls(h: &W2rHost) -> Option<Calls> {
    if cfg!(not(target_pointer_width = "32")) || h.struct_size < LONG_ENOUGH {
        return None;
    }
    let at = |place: usize| unsafe { (h as *const W2rHost).cast::<u8>().add(place).cast::<usize>().read() };
    let [context, playlist, know] = PLACES.map(at);
    if [context, playlist, know].contains(&0) {
        return None;
    }
    // the shapes its published interface gives them
    Some(unsafe {
        Calls {
            context: core::mem::transmute::<usize, ContextFn>(context),
            playlist: core::mem::transmute::<usize, PlaylistFn>(playlist),
            know: core::mem::transmute::<usize, KnowFn>(know),
        }
    })
}

/// The game's own way to start a song, by the loader's names, if it is the one this version knows:
/// `EnsureMusicTrack` starts a track where none plays, and ends in a jump to `PlayMusicTrack`, which
/// stops with -1 and compares with `MusicCurrentTrack`. The loader hooks the first five bytes of the
/// first, so those are not looked at.
fn player(h: &W2rHost) -> Result<[usize; 3], &'static str> {
    let named = ["EnsureMusicTrack", "PlayMusicTrack", "MusicCurrentTrack"].map(|name| crate::address(h, name));
    let [Some(ensure), Some(play), Some(current)] = named else { return Err("the loader does not give its names") };
    let (Some(first), Some(second)) = (crate::read_at(ensure, 34), crate::read_at(play, 40)) else { return Err("it could not be read") };
    is_player(&first, &second, play.wrapping_sub(ensure), current).then_some([ensure, play, current]).ok_or("it has another shape")
}

fn is_player(ensure: &[u8], play: &[u8], apart: usize, current: usize) -> bool {
    let word = |code: &[u8], at: usize| code.get(at..at + 4).map(|four| u32::from_le_bytes([four[0], four[1], four[2], four[3]]));
    // je; cmp byte ptr [..]; ... mov [ebp+8], eax; pop ebp; jmp PlayMusicTrack
    ensure.get(9..14) == Some(&[0x00, 0x74, 0x09, 0x80, 0x3D])
        && ensure.get(25..30) == Some(&[0x89, 0x45, 0x08, 0x5D, 0xE9])
        && word(ensure, 30).map(|jump| jump.wrapping_add(34)) == Some(apart as u32)
        // mov esi, [ebp+8]; push edi; ... cmp esi, [MusicCurrentTrack]
        && play.get(20..24) == Some(&[0x8B, 0x75, 0x08, 0x57])
        && play.get(34..36) == Some(&[0x3B, 0x35])
        && word(play, 36) == Some(current as u32)
}

/// Stops the song and has the game start one as each of its screens does, so that the loader and other
/// plugins see it as any other.
fn again(h: &W2rHost, track: Option<u16>) -> Result<(), &'static str> {
    let [ensure, play, current] = player(h)?;
    let now = crate::read_at(current, 4).map(|four| i32::from_le_bytes([four[0], four[1], four[2], four[3]]));
    let track = match track.or_else(|| u16::try_from(now?).ok()) {
        Some(track) if track < 26 => track,
        _ => return Ok(()), // nothing plays: the next song is picked by the new rule anyway
    };
    unsafe {
        core::mem::transmute::<usize, unsafe extern "C" fn(i32)>(play)(-1);
        core::mem::transmute::<usize, unsafe extern "C" fn(u16)>(ensure)(track);
    }
    Ok(())
}

fn perform(h: &W2rHost, acts: Vec<Act>) {
    let Some(calls) = calls(h) else { return };
    let mut left = std::collections::VecDeque::from(acts);
    while let Some(act) = left.pop_front() {
        let good = match &act {
            Act::Know(here) => {
                let (id, copy, begun) = (SONGS[here.song].id(here.version), SONGS[here.song].copy(here.version), Instant::now());
                let answer = unsafe { (calls.know)(h.token, crate::s(&id), crate::s(&copy), FROM_ITS_BEGINNING) };
                say(&format!("music: the loader was told of {id} in {} ms (its answer: {answer})", begun.elapsed().as_millis()));
                left.extend(lock(&STATE).told(here.version, here.song, answer == W2R_OK));
                continue;
            }
            Act::Forget(id) => unsafe { (calls.know)(h.token, crate::s(id), crate::s(""), 0) == W2R_OK },
            Act::Context { context, side, songs } => {
                let tell = |songs: &[W2rStr]| unsafe { (calls.context)(h.token, *context, *side, songs.as_ptr(), songs.len() as u32) == W2R_OK };
                let mut songs: Vec<W2rStr> = songs.iter().map(|id| crate::s(id)).collect();
                // the one that is there twice is the last; should the loader not take that, it is there once
                tell(&songs) || songs.len() > 2 && songs.pop().is_some() && tell(&songs)
            }
            Act::Playlist { side, songs } => {
                let songs: Vec<W2rStr> = songs.iter().map(|id| crate::s(id)).collect();
                unsafe { (calls.playlist)(h.token, *side, songs.as_ptr(), songs.len() as u32, SHUFFLED) == W2R_OK }
            }
            Act::Again(track) => again(h, *track).map_err(|why| say(&format!("music: the game's way to start a song cannot be used ({why}), so the change waits for the next song"))).is_ok(),
        };
        say(&format!("music: {act:?}{}", if good { "" } else { ": not done" }));
    }
}

// ---------------------------------------------------------------- for the rest of the plugin

/// Declares the two choices. Only while the plugin loads. `in_list`: they are made in the game's own list, and
/// else they are rows of their own on the Sound page.
pub fn declare(h: &W2rHost, in_list: bool) {
    if h.struct_size < W2R_HOST_SETTINGS_DECLARE_SIZE {
        return;
    }
    let (labels, labels_elsewhere) = (CHOICES.map(crate::s), CHOICES_ELSEWHERE.map(crate::s));
    let mut port = W2rSettingDef::new(
        W2R_SETTING_CHOICE,
        CHOICE,
        "Warcraft I Port Music",
        "The music of the Warcraft I port's campaign and maps in single player. Follows the Music Volume. Warcraft I's songs need Warcraft I Remastered on this computer.",
        "Sound",
        "Music Version",
    );
    port.choices = labels.as_ptr();
    let mut elsewhere = W2rSettingDef::new(
        W2R_SETTING_CHOICE,
        ELSEWHERE,
        "Music Elsewhere",
        "The music of the menus and of Warcraft II's own single player games. Follows the Music Volume.",
        "Sound",
        "Music Version",
    );
    elsewhere.choices = labels_elsewhere.as_ptr();
    for mut def in [port, elsewhere] {
        def.choice_count = CHOICES.len() as u32;
        def.flags = if in_list { W2R_SETTING_HIDDEN } else { W2R_SETTING_LIVE };
        let mut answer = unsafe { (h.settings_declare)(h.token, &def) };
        if answer != W2R_OK {
            // an older loader does not know of settings that hold at once
            def.flags &= W2R_SETTING_HIDDEN;
            answer = unsafe { (h.settings_declare)(h.token, &def) };
        }
        if answer != W2R_OK {
            say(&format!("music: a setting could not be declared (the answer was {answer})"));
        }
    }
    // who had 0.19.0's music everywhere has it still
    if stored(h, EVERYWHERE) != 0 {
        let now = Choice::stored([stored(h, CHOICE), 0]);
        store(h, Choice { elsewhere: now.port, ..now });
        unsafe { (h.settings_set_i64)(h.token, crate::s(EVERYWHERE), 0) };
    }
}

fn stored(h: &W2rHost, key: &str) -> i64 {
    let mut value = 0i64;
    if unsafe { (h.settings_get_i64)(h.token, crate::s(key), &mut value) } == W2R_OK { value } else { 0 }
}

fn store(h: &W2rHost, choice: Choice) {
    for (key, value) in [CHOICE, ELSEWHERE].into_iter().zip(choice.to_store()) {
        let answer = unsafe { (h.settings_set_i64)(h.token, crate::s(key), value) };
        if answer != W2R_OK {
            say(&format!("music: the choice could not be kept (the answer was {answer})"));
        }
    }
}

/// Which of the plugin's entries the game's list is to show as chosen; none for the game's own.
pub fn shown() -> Option<Pick> {
    let state = lock(&STATE);
    if state.in_port() { state.choice.port } else { state.choice.elsewhere }
}

/// Whether Warcraft I's songs can be had, and the plugin is switched on.
static TO_BE_HAD: AtomicBool = AtomicBool::new(false);

/// Whether the list is to name Warcraft I's.
pub fn to_be_had() -> bool {
    TO_BE_HAD.load(Ordering::Acquire)
}

#[cfg(test)]
pub fn had_in_tests(had: bool) {
    TO_BE_HAD.store(had, Ordering::Release);
}

/// The player has picked one of the plugin's entries in the game's list, or one of the game's own.
pub fn pick(h: &W2rHost, pick: Option<Pick>) {
    let choice = {
        let state = lock(&STATE);
        state.choice.picked(state.in_port(), pick)
    };
    say(&format!("music: picked in the game's list: {pick:?}; now {choice:?}"));
    store(h, choice);
    set(h, true);
}

fn songs_folder() -> Option<PathBuf> {
    crate::briefing::w1_data().map(|data| data.join("sound").join("music")).filter(|music| music.is_dir())
}

/// Takes in the choice, and has its songs fetched. When the plugin loads and when its settings change.
pub fn set(h: &W2rHost, enabled: bool) {
    let chosen = if enabled { Choice::stored([stored(h, CHOICE), stored(h, ELSEWHERE)]) } else { THEIRS_ONLY };
    let folders = songs_folder().zip(crate::journal::own_file().and_then(|file| Some(file.parent()?.join("data"))));
    let can = calls(h).is_some() && folders.is_some();
    TO_BE_HAD.store(enabled && can, Ordering::Release);
    let choice = if can { chosen } else { THEIRS_ONLY };
    if chosen != choice {
        say("music: Warcraft II's (this loader has no music for plugins, or Warcraft I Remastered was not found)");
    }
    if let Some((music, data)) = folders {
        let mut fetching = lock(&FETCHING);
        for version in [Version::Remastered, Version::Classic].into_iter().filter(|version| choice.uses(*version)) {
            if !fetching.iter().any(|(of, _)| *of == version) {
                fetching.push((version, Fetching::begin(version, music.clone(), data.clone())));
            }
        }
    }
    let acts = lock(&STATE).choose(choice);
    perform(h, acts);
}

/// Tells the loader of songs that were fetched: as many as it has ready, or one that it has to decode.
/// To be called often, on the game's main thread, from a frame of the menu or a match.
pub fn tick(h: &W2rHost) {
    if lock(&LAST).is_some_and(|last| last.elapsed() < APART) {
        return;
    }
    let here: Vec<Here> = lock(&FETCHING).iter().flat_map(|(_, fetching)| lock(&fetching.here).clone()).collect();
    loop {
        let Some(act) = lock(&STATE).next(&here) else { return };
        let begun = Instant::now();
        perform(h, vec![act]);
        if begun.elapsed() > AT_ONCE {
            // from its end, so that one that takes long does not follow on another
            *lock(&LAST) = Some(Instant::now());
            return;
        }
    }
}

/// The game is about to pick a song: the loader's event `ASK`, with what it says.
///
/// # Safety
///
/// `payload` is null or the loader's for that event.
pub unsafe fn asked(h: &W2rHost, payload: *const c_void, seen: impl FnOnce() -> Seen) {
    #[repr(C)]
    #[derive(Clone, Copy)]
    struct Ask {
        struct_size: u32,
        context: u32,
        side: u32,
        mission: u32,
        song: W2rStr,
    }
    let Some(ask) = (unsafe { payload.cast::<Ask>().as_ref() }).filter(|ask| ask.struct_size as usize >= core::mem::size_of::<Ask>()) else { return };
    let acts = lock(&STATE).asked(ask.context, ask.side, || Place::of(&seen()));
    say(&format!("music: the game picks a song for {} (side {})", context_name(ask.context), ask.side));
    perform(h, acts);
}

fn context_name(context: u32) -> &'static str {
    match context {
        MENU => "the menu",
        BRIEFING => "a briefing",
        MISSION_WON => "a mission won",
        WON => "a game won",
        LOST => "a game lost",
        MATCH => "a match",
        _ => "something else",
    }
}

/// The game opens a file: the one to open instead, where that is a song of Warcraft II's that is played at
/// random and the other version is drawn. May be called on any thread.
pub fn drawn(asked: &[u8]) -> Option<std::ffi::CString> {
    // which of the two it is asked for says what the game's setting is, and nothing else
    if ![true, false].into_iter().any(|classic| in_version(asked, classic).is_some()) || !lock(&STATE).at_random() {
        return None;
    }
    let classic = chance() & 1 == 1;
    say(&format!("music: at random Warcraft II's {}", if classic { "Classic" } else { "Remastered" }));
    std::ffi::CString::new(in_version(asked, classic)?).ok()
}

/// The port's menu opens or leaves a briefing. On the game's main thread; may be called in every frame.
pub fn screen(h: &W2rHost, screen: Screen) {
    let acts = lock(&STATE).screen(screen);
    perform(h, acts);
}

/// A screen of the menus comes where the main menu would have been, which starts its song: so this starts
/// the one for that screen, a briefing of this side or another.
pub fn instead_of_the_main_menu(h: &W2rHost, briefing: Option<Side>) {
    let acts = briefing.map(|side| lock(&STATE).screen(Screen::Briefing(side))).unwrap_or_default();
    let starts = acts.iter().any(|act| matches!(act, Act::Again(_)));
    perform(h, acts);
    if !starts {
        perform(h, vec![Act::Again(Some(22))]);
    }
}

/// The plugin is unloaded.
pub fn ends(h: &W2rHost) {
    lock(&FETCHING).clear();
    let acts = {
        let mut state = lock(&STATE);
        let acts = state.withdraw();
        *state = State::new();
        acts
    };
    perform(h, acts);
}

#[cfg(test)]
mod tests {
    /// Warcraft I's file is the same after everything that can happen to its second name.
    #[test]
    fn a_song_is_linked_and_warcraft_i_keeps_its_own() {
        let folder = std::env::temp_dir().join(format!("w1r-port-link-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let (own, to, part) = (folder.join("own.ogg"), folder.join("w1_x.ogg"), folder.join("w1_x.part"));
        let kept = || assert_eq!(std::fs::read(&own).unwrap(), b"the song");
        std::fs::write(&own, b"the song").unwrap();
        // a link that an earlier launch left half way is not written into
        std::fs::hard_link(&own, &part).unwrap();
        super::place(&own, b"a copy", &to).unwrap();
        assert!(!part.exists());
        // where there can be links it is one
        assert_eq!(std::fs::read(&to).unwrap(), b"the song");
        // without a file to link to it is a copy, in the link's place and not into it
        super::place(&folder.join("none.ogg"), b"a copy", &to).unwrap();
        assert_eq!(std::fs::read(&to).unwrap(), b"a copy");
        kept();
        super::place(&own, b"the song", &to).unwrap();
        std::fs::remove_file(&to).unwrap();
        kept();
        std::fs::remove_dir_all(&folder).unwrap();
    }

    use super::*;

    const OURS: Place = Place { ours: true, alone: true, mission: None };
    const THEIRS: Place = Place { ours: false, alone: true, mission: None };
    const NETWORK: Place = Place { ours: false, alone: false, mission: None };

    const BOTH: [Version; 2] = [Version::Remastered, Version::Classic];
    const NEW: Option<Pick> = Some(Pick::Only(Version::Remastered));
    const CLASSIC: Option<Pick> = Some(Pick::Only(Version::Classic));
    const RANDOMLY: Option<Pick> = Some(Pick::Random);
    const PORT_ONLY: Choice = Choice { port: NEW, elsewhere: None };
    const BOTH_NEW: Choice = Choice { port: NEW, elsewhere: NEW };

    fn all(versions: &[Version]) -> Vec<(Version, usize)> {
        versions.iter().flat_map(|version| (0..SONGS.len()).map(|song| (*version, song))).collect()
    }

    fn ready() -> State {
        State { choice: PORT_ONLY, known: all(&BOTH), told: all(&BOTH), ..State::new() }
    }

    fn picks(act: &[Act]) -> Vec<String> {
        match act {
            [Act::Context { songs, .. }] | [Act::Playlist { songs, .. }] => songs.clone(),
            _ => Vec::new(),
        }
    }

    #[test]
    fn the_ports_maps_get_warcraft_is_songs_and_others_get_their_own_back() {
        let mut state = ready();
        assert_eq!(state.asked(MENU, ORC, || unreachable!()), []);
        let first = Place { mission: Some(Mission { side: Side::Human, number: 1 }), ..OURS };
        assert_eq!(picks(&state.asked(MATCH, HUMAN, || first)), ["w1_human1_r"]);
        assert_eq!(picks(&state.asked(WON, HUMAN, || unreachable!())), ["w1_humanv_r"]);
        assert_eq!(state.asked(MENU, HUMAN, || unreachable!()), []);
        // the next match is Warcraft II's: the list for the match is given back, once
        assert_eq!(state.asked(MATCH, HUMAN, || THEIRS), [Act::Playlist { side: HUMAN, songs: vec![] }]);
        assert_eq!(state.asked(MATCH, HUMAN, || THEIRS), []);
        assert_eq!(state.asked(WON, HUMAN, || unreachable!()), [Act::Context { context: WON, side: HUMAN, songs: vec![] }]);
        assert!(state.given.is_empty());
    }

    /// As Warcraft I's level files and its program have it.
    #[test]
    fn a_mission_has_its_own_song_and_any_other_map_one_by_chance() {
        for (side, name) in [(Side::Human, "human"), (Side::Orc, "orc")] {
            for number in 1..=MISSIONS {
                let (mut state, place) = (ready(), Place { mission: Some(Mission { side, number }), ..OURS });
                // the same whoever asks, and in the other version the same song
                assert_eq!(picks(&state.asked(MATCH, HUMAN, || place)), [format!("w1_{name}{}_r", (number - 1) % 3 + 1)]);
                let acts = state.choose(Choice { port: CLASSIC, elsewhere: None });
                assert_eq!(picks(&acts[..1]), [format!("w1_{name}{}_opl", (number - 1) % 3 + 1)]);
            }
        }
        let mut heard: Vec<String> = (0..300).flat_map(|_| picks(&ready().asked(MATCH, HUMAN, || OURS))).collect();
        assert_eq!(heard.len(), 300, "one each match");
        heard.sort();
        heard.dedup();
        assert_eq!(heard, ["w1_human1_r", "w1_human2_r", "w1_human3_r", "w1_orc1_r", "w1_orc2_r", "w1_orc3_r"]);
    }

    #[test]
    fn the_last_mission_and_a_lost_one_have_songs_of_their_own() {
        let mut state = ready();
        state.asked(MATCH, ORC, || Place { mission: Some(Mission { side: Side::Orc, number: MISSIONS }), ..OURS });
        assert_eq!(picks(&state.asked(WON, ORC, || unreachable!())), ["w1_orcvf_r"]);
        assert_eq!(picks(&state.asked(LOST, ORC, || unreachable!())), ["w1_orcdeath_r"]);
    }

    #[test]
    fn warcraft_is_music_elsewhere_is_not_in_a_game_with_others() {
        let mut state = State { choice: Choice { port: None, elsewhere: CLASSIC }, ..ready() };
        assert_eq!(picks(&state.asked(MENU, ORC, || unreachable!())), ["w1_warro_opl"]);
        assert_eq!(state.asked(MENU, ORC, || unreachable!()), []); // it has them
        assert_eq!(picks(&state.asked(MATCH, ORC, || THEIRS)).len(), 6);
        assert_eq!(state.asked(MATCH, ORC, || NETWORK), [Act::Playlist { side: ORC, songs: vec![] }]);
        // the port's maps have a choice of their own
        assert_eq!(state.asked(MATCH, ORC, || OURS), []);
    }

    #[test]
    fn a_pick_in_the_list_is_for_where_the_player_is() {
        let (new, classic) = (NEW, CLASSIC);
        assert_eq!(Choice::stored([0, 0]), PORT_ONLY); // nothing was ever picked
        assert_eq!(PORT_ONLY.picked(false, classic), Choice { port: classic, elsewhere: classic });
        assert_eq!(PORT_ONLY.picked(true, classic), Choice { port: classic, elsewhere: None });
        assert_eq!(PORT_ONLY.picked(true, None), THEIRS_ONLY);
        assert_eq!(Choice { port: new, elsewhere: new }.picked(false, None), PORT_ONLY);
        assert_eq!(PORT_ONLY.picked(false, RANDOMLY), Choice { port: RANDOMLY, elsewhere: RANDOMLY });
        assert_eq!(PORT_ONLY.picked(true, RANDOMLY), Choice { port: RANDOMLY, elsewhere: None });
        // the numbers are in the players' settings, and name the rows of the fallback
        for (pick, name) in [(new, "Warcraft I Remastered"), (classic, "Warcraft I Classic"), (None, "Warcraft II"), (RANDOMLY, "Random")] {
            let [port, elsewhere] = Choice { port: pick, elsewhere: pick }.to_store();
            assert_eq!((CHOICES[port as usize], CHOICES_ELSEWHERE[elsewhere as usize]), (name, name));
        }
        for port in [None, new, classic, RANDOMLY] {
            for elsewhere in [None, new, classic, RANDOMLY] {
                let choice = Choice { port, elsewhere };
                assert_eq!(Choice::stored(choice.to_store()), choice);
            }
        }
        let mut state = ready();
        state.asked(MATCH, HUMAN, || OURS);
        assert!(state.in_port());
        state.asked(MENU, HUMAN, || unreachable!());
        assert!(!state.in_port());
    }

    /// Each new song is one of all four versions, each with the same chance.
    #[test]
    fn at_random_every_version_has_the_same_chance() {
        let random = Choice { port: RANDOMLY, elsewhere: RANDOMLY };
        assert!(BOTH.iter().all(|version| random.uses(*version)));
        let mut state = State { choice: random, ..ready() };
        assert_eq!(picks(&state.asked(MENU, HUMAN, || unreachable!())), ["w1_warroomo_r", "w1_warro_opl", "orc_war_room", "orc_war_room"]);
        for (place, side, own, other) in [(OURS, HUMAN, "human", "orc"), (THEIRS, ORC, "orc", "human")] {
            let songs = picks(&state.asked(MATCH, side, || place));
            let count = |which: &dyn Fn(&str) -> bool| songs.iter().filter(|id| which(id)).count();
            assert_eq!((count(&|id| id.ends_with("_r")), count(&|id| id.ends_with("_opl")), count(&|id| !id.starts_with("w1_")), songs.len()), (3, 3, 6, 12));
            // only those of the player's race
            assert!(songs.iter().all(|id| id.contains(own) && !id.contains(other)), "{songs:?}");
            let mut each = songs.clone();
            each.sort();
            each.dedup();
            assert_eq!(each.len(), songs.len());
            assert!(state.at_random());
        }
        assert_eq!(picks(&state.asked(WON, ORC, || unreachable!())), ["w1_orcv_r", "w1_orcv_opl", "orc_victory", "orc_victory"]);
        assert_eq!(picks(&state.asked(LOST, HUMAN, || unreachable!())), ["w1_humandth_r", "w1_humdth_opl", "human_defeat", "human_defeat"]);
        // the same songs are not told again: the loader picks anew by itself
        assert_eq!(state.asked(LOST, HUMAN, || unreachable!()), []);
        // not in a game with others
        assert_eq!(state.asked(MATCH, ORC, || NETWORK), [Act::Playlist { side: ORC, songs: vec![] }]);
        assert!(!state.at_random());
        // nor where one version is picked
        state.asked(MATCH, ORC, || OURS);
        assert!(state.at_random());
        state.choose(PORT_ONLY);
        assert!(!state.at_random());
    }

    #[test]
    fn a_song_of_warcraft_iis_is_had_in_either_version() {
        let other = |asked: &str, classic: bool| in_version(asked.as_bytes(), classic).map(|path| String::from_utf8(path).unwrap());
        assert_eq!(other("Music\\ORC2_r.WAV", true).as_deref(), Some("Music\\ORC2_opl.WAV"));
        assert_eq!(other("Music\\ORC2_opl.WAV", false).as_deref(), Some("Music\\ORC2_r.WAV"));
        assert_eq!(other("C:/Games/x86/Data/Music/HWARROOM_r.wav", true).as_deref(), Some("C:/Games/x86/Data/Music/HWARROOM_opl.WAV"));
        // as it is asked for already
        assert_eq!((other("Music\\ORC2_r.WAV", false), other("Music\\ORC2_opl.WAV", true)), (None, None));
        // one file for both, no song, another folder, no folder, and hardly a name
        for asked in ["Music\\ORC1_r.WAV", "Music\\HUMAN6_r.WAV", "Music\\DISCOWC_r.WAV", "Sfx\\ORC2_r.WAV", "ORC2_r.WAV", "_r.WAV", "", "Music\\ORC2.WAV", "Music\\w1_human2_r.ogg"] {
            assert_eq!((other(asked, true), other(asked, false)), (None, None), "{asked}");
        }
        let heads = (0..1000).filter(|_| chance() & 1 == 1).count();
        assert!((350..650).contains(&heads), "{heads}");
    }

    /// Picked in a match with one version there: what is missing comes at once, and is heard when it is all there.
    #[test]
    fn random_in_a_match_waits_for_both_versions() {
        let mut state = State { known: all(&BOTH[..1]), told: all(&BOTH[..1]), ..ready() };
        state.asked(MATCH, HUMAN, || OURS);
        assert_eq!(state.choose(Choice { port: RANDOMLY, elsewhere: None }), []);
        let here: Vec<Here> = all(&BOTH).into_iter().map(|(version, song)| Here { version, song }).collect();
        let mut heard = Vec::new();
        for _ in IN_MATCH_OF[0] {
            assert_eq!(heard, []);
            let Some(Act::Know(one)) = state.next(&here) else { panic!() };
            assert_eq!(one.version, Version::Classic);
            heard = state.told(one.version, one.song, true);
        }
        assert_eq!((picks(&heard[..1]).len(), &heard[1..]), (12, &[Act::Again(None)][..]));
        assert_eq!(state.next(&here), None);
    }

    #[test]
    fn a_briefing_has_the_human_war_room_and_the_menu_its_own_again() {
        let mut state = ready();
        let acts = state.screen(Screen::Briefing(Side::Orc));
        assert_eq!(acts.len(), 3);
        assert_eq!(acts[0], Act::Context { context: BRIEFING, side: HUMAN, songs: vec!["w1_warroomh_r".into()] });
        assert_eq!(acts[2], Act::Again(Some(21)));
        assert_eq!(state.screen(Screen::Briefing(Side::Orc)), []); // in every frame after it
        let acts = state.screen(Screen::Menu);
        assert_eq!((acts.len(), acts.last()), (3, Some(&Act::Again(Some(22)))));
        assert!(state.given.is_empty());
        // on to the match: nothing is started in between
        state.screen(Screen::Briefing(Side::Human));
        assert!(!state.screen(Screen::Match).iter().any(|act| matches!(act, Act::Again(_))));
        // with Warcraft II's music chosen the menu's goes on
        let mut state = State::new();
        assert_eq!(state.screen(Screen::Briefing(Side::Human)), []);
        assert_eq!(state.screen(Screen::Menu), []);
    }

    /// The old songs go on until all of the new ones are there: never Warcraft II's in between.
    #[test]
    fn another_version_in_a_match_follows_on_the_one_before() {
        let mut state = State { known: all(&BOTH[..1]), told: all(&BOTH[..1]), choice: BOTH_NEW, ..ready() };
        state.asked(MATCH, HUMAN, || THEIRS);
        assert_eq!(state.choose(Choice { port: CLASSIC, elsewhere: CLASSIC }), []);
        let here: Vec<Here> = all(&BOTH).into_iter().map(|(version, song)| Here { version, song }).collect();
        let mut heard = Vec::new();
        for song in IN_MATCH {
            assert_eq!(heard, []);
            let Some(Act::Know(one)) = state.next(&here) else { panic!() };
            assert_eq!((one.version, one.song), (Version::Classic, *song));
            heard = state.told(one.version, one.song, *song != 2); // one is refused
        }
        assert_eq!(picks(&heard[..1]), ["w1_human1_opl", "w1_human2_opl", "w1_orc2_opl", "w1_human3_opl", "w1_orc3_opl"]);
        assert_eq!(heard[1..], [Act::Again(None)]);
        // the rest waits for the end of the match
        assert_eq!(state.next(&here), None);
        state.asked(LOST, HUMAN, || unreachable!());
        assert_eq!(state.next(&here), Some(Act::Know(here[SONGS.len() + 9])));
        // what was known stays so, and the way back is at once
        state.asked(MATCH, HUMAN, || THEIRS);
        let acts = state.choose(BOTH_NEW);
        assert_eq!((picks(&acts[..1]).len(), &acts[1..]), (6, &[Act::Again(None)][..]));
        // and so is Warcraft II's
        assert_eq!(state.choose(THEIRS_ONLY), [Act::Playlist { side: HUMAN, songs: vec![] }, Act::Again(None)]);
    }

    #[test]
    fn songs_that_come_late_are_heard_when_all_are_there() {
        let mut state = State { choice: BOTH_NEW, ..State::new() };
        assert_eq!(state.asked(MATCH, HUMAN, || THEIRS), []);
        for song in &IN_MATCH[..5] {
            assert_eq!(state.told(Version::Remastered, *song, true), []);
        }
        assert_eq!(state.told(Version::Remastered, IN_MATCH[5], true).len(), 2);
    }

    #[test]
    fn refused_songs_are_not_told_of_again_nor_played() {
        let mut state = State { choice: PORT_ONLY, ..State::new() };
        let here = [Here { version: Version::Remastered, song: 1 }];
        state.told(Version::Remastered, 1, false);
        assert_eq!(state.next(&here), None);
        for song in &IN_MATCH[1..] {
            state.told(Version::Remastered, *song, false);
        }
        assert_eq!(state.asked(MATCH, HUMAN, || OURS), []);
    }

    #[test]
    fn songs_are_brought_whole_and_both_versions_stay() {
        let folder = std::env::temp_dir().join(format!("w1r-music-{}", std::process::id()));
        let (music, data) = (folder.join("music"), folder.join("data"));
        std::fs::create_dir_all(&music).unwrap();
        for song in &SONGS {
            for version in [Version::Remastered, Version::Classic] {
                std::fs::write(music.join(format!("{}.ogg", song.file(version))), b"OggS, made up").unwrap();
            }
        }
        std::fs::write(music.join("human1_opl.ogg"), b"something else").unwrap();
        std::fs::create_dir_all(&data).unwrap();
        std::fs::write(data.join("campaign.txt"), "stays").unwrap();
        let mut first = Fetching::begin(Version::Remastered, music.clone(), data.clone());
        first.thread.take().unwrap().join().unwrap();
        assert_eq!(*lock(&first.here), (0..SONGS.len()).map(|song| Here { version: Version::Remastered, song }).collect::<Vec<_>>());
        assert_eq!(std::fs::read(data.join("w1_human1_r.ogg")).unwrap(), std::fs::read(music.join("human1_r.ogg")).unwrap());
        let mut second = Fetching::begin(Version::Classic, music, data.clone());
        second.thread.take().unwrap().join().unwrap();
        assert_eq!(lock(&second.here).len(), SONGS.len() - 1);
        let mut left: Vec<String> = std::fs::read_dir(&data).unwrap().flatten().map(|file| file.file_name().into_string().unwrap()).collect();
        left.sort();
        assert_eq!(left.len(), 2 * SONGS.len()); // one was no song; and the file that is not one of them
        std::fs::remove_dir_all(&folder).unwrap();
    }

    #[test]
    fn the_loader_takes_the_names() {
        let mut ids: Vec<String> = SONGS.iter().flat_map(|song| [song.id(Version::Remastered), song.id(Version::Classic)]).collect();
        assert!(ids.iter().all(|id| id.len() <= 24 && id.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')));
        ids.sort();
        ids.dedup();
        assert_eq!(ids.len(), 2 * SONGS.len());
        assert!(CHOICES.iter().chain(&CHOICES_ELSEWHERE).all(|label| label.len() <= 64));
    }

    /// The game's code as build 1.0.2.3117 has it, hooked at its beginning as the loader does.
    #[test]
    fn the_games_way_to_start_a_song_is_known_through_a_hook() {
        let (at, play_at, current) = (0x4FA0B0u32, 0x4FA200u32, 0x8C8DD4u32);
        let code = |text: &str| -> Vec<u8> { (0..text.len()).step_by(2).map(|at| u8::from_str_radix(&text[at..at + 2], 16).unwrap()).collect() };
        let mut ensure = code("558bec833d989b9300007409803d6a79930000750d0fb745088945085de92e010000");
        let play = code("558bec81ec4c010000a1c0d6900033c58945fc568b7508578b3d989b930085ff740c3b35d48d8c00");
        assert!(is_player(&ensure, &play, (play_at - at) as usize, current as usize));
        ensure[..5].copy_from_slice(&[0xE9, 1, 2, 3, 4]);
        assert_eq!((ensure.len(), play.len()), (34, 40));
        assert!(is_player(&ensure, &play, (play_at - at) as usize, current as usize));
        assert!(!is_player(&ensure, &play, (play_at - at) as usize + 1, current as usize));
        assert!(!is_player(&ensure, &play, (play_at - at) as usize, current as usize + 4));
        assert!(!is_player(&ensure[..20], &play, (play_at - at) as usize, current as usize));
    }
}
