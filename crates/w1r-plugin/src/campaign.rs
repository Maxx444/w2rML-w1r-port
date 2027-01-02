//! Warcraft I's two campaigns: the order of their missions, and what has been won (since 0.7.0).
//!
//! A mission is one of the port's maps (`W1 human01.pud` to `W1 orc12.pud`), and the order is the
//! numbers'. A match counts when the plugin itself judged it (`goals.rs`): what Warcraft II's
//! rules or a cheat ended does not. The player sees it as a tree on the plugin's card in the
//! plugin manager, and can reset it there.
//!
//! **The missions are locked in Warcraft II's own way (since 0.9.0)**: a side has a count of missions
//! won, the one after it is open, and the later ones are locked until it is won. Only a
//! match started from the port's own menu counts (since 0.16.0, `menu.rs`). The game's list of scenarios
//! cannot be locked by a plugin, so each map still starts there; the player is told that such a match
//! changes nothing here (`briefing.rs`). The game's own campaigns and
//! its file of their progress are not touched.
//!
//! It is kept in one small text file in the plugin's data folder. The file is written anew beside
//! the old one and then put in its place, so a crash leaves one of the two whole. A reset puts the
//! file aside under another name.
//!
//! **What was won in Warcraft I Remastered can be brought in (since 0.15.0)**, by a button on the card. That
//! game keeps a count of missions done for each side in `GlobalSave.json`, in its folder of saved
//! games. It is only read. An import only ever adds victories, and keeps a copy of the file from before.
//!
//! The briefings are in `briefing.rs`, and the campaigns' screens in the main menu in `menu.rs`.

use crate::goals::Verdict;
use std::cmp::Ordering;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use w2r_formats::json;

pub const MISSIONS: usize = 12;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    Human,
    Orc,
}

pub const SIDES: [Side; 2] = [Side::Human, Side::Orc];

impl Side {
    pub fn key(self) -> &'static str {
        match self {
            Side::Human => "human",
            Side::Orc => "orc",
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Side::Human => "Human",
            Side::Orc => "Orc",
        }
    }
}

/// A mission: its side and its number, from 1.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Mission {
    pub side: Side,
    pub number: usize,
}

impl Mission {
    fn new(side: Side, number: usize) -> Option<Mission> {
        (1..=MISSIONS).contains(&number).then_some(Mission { side, number })
    }

    /// The mission a map is, by its file's name; `None` for every other map.
    pub fn of_map(path: &str) -> Option<Mission> {
        let name = path.rsplit(['\\', '/']).next()?.to_ascii_lowercase();
        let level = name.strip_prefix("w1 ")?.strip_suffix(".pud")?;
        let (side, number) = SIDES.into_iter().find_map(|side| Some((side, level.strip_prefix(side.key())?)))?;
        if number.len() != 2 || !number.bytes().all(|b| b.is_ascii_digit()) {
            return None;
        }
        Mission::new(side, number.parse().ok()?)
    }

    /// The map's name as the game's list of scenarios shows it.
    pub fn map(self) -> String {
        format!("W1 {}{:02}", self.side.key(), self.number)
    }

    pub fn name(self) -> String {
        format!("{} {}", self.side.name(), self.number)
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Tries {
    pub won: u32,
    pub lost: u32,
}

/// Where a mission stands in its side's order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Standing {
    Won,
    /// The one after the last won: open.
    Next,
    Locked,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Progress {
    tries: [[Tries; MISSIONS]; 2],
}

const HEADER: &str = "w1r-campaign 1";

impl Progress {
    pub fn tries(&self, m: Mission) -> Tries {
        self.tries[m.side as usize][m.number - 1]
    }

    fn at(&mut self, m: Mission) -> &mut Tries {
        &mut self.tries[m.side as usize][m.number - 1]
    }

    /// Counts a match, unless the mission is locked. Says whether it did.
    pub fn record(&mut self, m: Mission, verdict: Verdict) -> bool {
        if self.standing(m) == Standing::Locked {
            return false;
        }
        let tries = self.at(m);
        let count = if verdict == Verdict::Won { &mut tries.won } else { &mut tries.lost };
        *count = count.saturating_add(1);
        true
    }

    /// How many missions of a side are won, from the first on without a gap.
    pub fn won(&self, side: Side) -> usize {
        self.tries[side as usize].iter().take_while(|t| t.won > 0).count()
    }

    /// Counts the first so many missions of a side as won, once each, where they are not. Says how many
    /// that were.
    fn import(&mut self, side: Side, done: usize) -> usize {
        let new = self.tries[side as usize].iter_mut().take(done).filter(|t| t.won == 0);
        new.map(|t| t.won = 1).count()
    }

    /// The mission of a side that is open and not won; `None` when all are won.
    pub fn next(&self, side: Side) -> Option<Mission> {
        Mission::new(side, self.won(side) + 1)
    }

    pub fn standing(&self, m: Mission) -> Standing {
        match m.number.cmp(&(self.won(m.side) + 1)) {
            Ordering::Less => Standing::Won,
            Ordering::Equal => Standing::Next,
            Ordering::Greater => Standing::Locked,
        }
    }

    pub fn is_empty(&self) -> bool {
        *self == Progress::default()
    }

    pub fn to_text(&self) -> String {
        let mut text = format!("{HEADER}\n");
        for side in SIDES {
            for m in (1..=MISSIONS).filter_map(|n| Mission::new(side, n)) {
                let Tries { won, lost } = self.tries(m);
                if (won, lost) != (0, 0) {
                    text += &format!("{} {} won {won} lost {lost}\n", side.key(), m.number);
                }
            }
        }
        text + "end\n"
    }

    /// `None` for anything that is not a whole file of this kind.
    pub fn parse(text: &str) -> Option<Progress> {
        let mut progress = Progress::default();
        let mut lines = text.lines();
        if lines.next()? != HEADER {
            return None;
        }
        for line in lines {
            if line == "end" {
                return Some(progress);
            }
            let words: Vec<&str> = line.split(' ').collect();
            let [side, number, "won", won, "lost", lost] = words[..] else { return None };
            let side = SIDES.into_iter().find(|s| s.key() == side)?;
            *progress.at(Mission::new(side, number.parse().ok()?)?) = Tries { won: won.parse().ok()?, lost: lost.parse().ok()? };
        }
        None
    }

    /// A side's line on the card, which is also the button that opens and shuts its missions.
    pub fn side_line(&self, side: Side, open: bool) -> String {
        format!("{} campaign: {} of {MISSIONS} won ({})", side.name(), self.won(side), if open { "hide" } else { "show" })
    }

    /// One mission's line in the tree.
    pub fn line(&self, m: Mission) -> String {
        let Tries { won, lost } = self.tries(m);
        let what = match self.standing(m) {
            Standing::Won => format!("WON (won {won}, lost {lost})"),
            Standing::Next => format!("NEXT: map \"{}\"{}", m.map(), if lost > 0 { format!(" (lost {lost})") } else { String::new() }),
            Standing::Locked => format!("locked (win {} first)", m.number - 1),
        };
        format!("    {}. {what}", m.number)
    }

    pub fn tree(&self, side: Side) -> Vec<String> {
        (1..=MISSIONS).filter_map(|n| Mission::new(side, n)).map(|m| self.line(m)).collect()
    }
}

const FILE: &str = "campaign.txt";
const FILE_NEW: &str = "campaign.new.txt";
const FILE_RESET: &str = "campaign-before-reset.txt";
const FILE_IMPORT: &str = "campaign-before-import.txt";
const FILE_UNREADABLE: &str = "campaign-unreadable.txt";

/// The progress and the folder it is kept in.
struct Book {
    folder: PathBuf,
    progress: Progress,
}

impl Book {
    /// What the folder holds. A file that cannot be understood is put aside, never written over;
    /// one that cannot be read or put aside is an error, and then nothing is counted.
    fn open(folder: &Path) -> Result<Book, String> {
        let file = folder.join(FILE);
        let progress = match fs::read(&file) {
            Ok(bytes) => match core::str::from_utf8(&bytes).ok().and_then(Progress::parse) {
                Some(progress) => progress,
                None => {
                    fs::rename(&file, folder.join(FILE_UNREADABLE)).map_err(|e| format!("{FILE} cannot be understood, nor put aside ({})", e.kind()))?;
                    Progress::default()
                }
            },
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Progress::default(),
            Err(e) => return Err(format!("{FILE} could not be read ({})", e.kind())),
        };
        Ok(Book { folder: folder.to_path_buf(), progress })
    }

    fn save(&self) -> Result<(), String> {
        let new = self.folder.join(FILE_NEW);
        fs::create_dir_all(&self.folder)
            .and_then(|()| fs::write(&new, self.progress.to_text()))
            .and_then(|()| fs::rename(&new, self.folder.join(FILE)))
            .map_err(|e| format!("{FILE} could not be written ({})", e.kind()))
    }

    fn reset(&mut self) -> Result<(), String> {
        match fs::rename(self.folder.join(FILE), self.folder.join(FILE_RESET)) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => return Err(format!("{FILE} could not be put aside ({})", e.kind())),
            _ => {}
        }
        self.progress = Progress::default();
        Ok(())
    }
}

/// How many missions of each side Warcraft I Remastered says are done, in the order of `SIDES`.
fn done_there(bytes: &[u8]) -> Option<[usize; 2]> {
    let value = json::parse(bytes.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(bytes)).ok()?;
    let missions = value.get("missionsCompleted")?;
    let count = |side: Side| missions.get(side.key())?.as_number()?.as_u64()?.try_into().ok().filter(|n| *n <= MISSIONS);
    Some([count(SIDES[0])?, count(SIDES[1])?])
}

/// Warcraft I Remastered's folder of saved games: beside Warcraft II's, in which the plugin is.
fn w1_saves(plugin: &Path) -> Option<PathBuf> {
    let w2 = plugin.ancestors().find(|folder| folder.file_name().is_some_and(|name| name.eq_ignore_ascii_case("Warcraft2Remastered")))?;
    Some(w2.with_file_name("WarcraftRemastered"))
}

const W1_FILE: &str = "GlobalSave.json";

impl Book {
    /// Takes over what the file in Warcraft I's folder says is won. The answer: how many missions of
    /// each side are new.
    fn import(&mut self, saves: &Path) -> Result<[usize; 2], String> {
        let bytes = fs::read(saves.join(W1_FILE)).map_err(|e| match e.kind() {
            std::io::ErrorKind::NotFound => "Warcraft I Remastered has none on this computer".to_string(),
            kind => format!("Warcraft I's could not be read ({kind})"),
        })?;
        let done = done_there(&bytes).ok_or("Warcraft I's is not in a form this version knows")?;
        let before = self.progress.clone();
        let new = [0, 1].map(|n| self.progress.import(SIDES[n], done[n]));
        if new == [0, 0] {
            return Ok(new);
        }
        let kept = fs::create_dir_all(&self.folder).and_then(|()| fs::write(self.folder.join(FILE_IMPORT), before.to_text()));
        if let Err(why) = kept.map_err(|e| format!("a copy could not be kept, so nothing was changed ({})", e.kind())).and_then(|()| self.save()) {
            self.progress = before;
            return Err(why);
        }
        Ok(new)
    }
}

static BOOK: Mutex<Option<Book>> = Mutex::new(None);
/// The mission that is being played.
static PLAYED: Mutex<Option<Mission>> = Mutex::new(None);

fn with_book<T>(act: impl FnOnce(&mut Book) -> Result<T, String>) -> Result<T, String> {
    let mut held = BOOK.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    if held.is_none() {
        let folder = crate::journal::own_file().and_then(|file| Some(file.parent()?.join("data"))).ok_or("the plugin's folder was not found")?;
        *held = Some(Book::open(&folder)?);
    }
    act(held.as_mut().ok_or("no campaign file")?)
}

pub fn progress() -> Result<Progress, String> {
    with_book(|book| Ok(book.progress.clone()))
}

pub fn reset() -> Result<(), String> {
    with_book(Book::reset)
}

/// Brings in what was won in Warcraft I Remastered. The answer is for the card.
pub fn import() -> Result<String, String> {
    let saves = crate::journal::own_file().and_then(|file| w1_saves(&file)).ok_or("the folder of saved games was not found")?;
    with_book(|book| book.import(&saves).map(|new| imported(new, &book.progress)))
}

fn imported(new: [usize; 2], progress: &Progress) -> String {
    if new == [0, 0] {
        return "Warcraft I has no victories that are not here already.".to_string();
    }
    let [human, orc] = SIDES.map(|side| format!("{} {} of {MISSIONS}", side.name(), progress.won(side)));
    format!("Brought in {} from Warcraft I. Won now: {human}, {orc}.", if new[0] + new[1] == 1 { "1 mission".to_string() } else { format!("{} missions", new[0] + new[1]) })
}

/// What follows on a mission of the campaign that was won.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum After {
    Mission(Mission),
    /// The last one was won: the side's missions.
    All(Side),
}

/// For when the game is back in its menus after a mission that was won and counted.
static AFTER: Mutex<Option<After>> = Mutex::new(None);

/// What to go on to in the menus, told once.
pub fn goes_on() -> Option<After> {
    AFTER.lock().unwrap_or_else(|poisoned| poisoned.into_inner()).take()
}

/// The mission after the one won, also where that one had been won before.
fn after(won: Mission) -> After {
    Mission::new(won.side, won.number + 1).map_or(After::All(won.side), After::Mission)
}

/// A match begins, on this mission if it is one. `counts`: it was started from the port's menu. The
/// answer is for the log.
pub fn match_begins(mission: Option<Mission>, counts: bool) -> Option<String> {
    *PLAYED.lock().unwrap_or_else(|poisoned| poisoned.into_inner()) = mission.filter(|_| counts);
    goes_on(); // another match was begun instead
    let mission = mission?;
    if !counts {
        return Some(format!("campaign: this is mission {}, not started from the campaign menu, so it does not count", mission.name()));
    }
    Some(match progress() {
        Ok(progress) => format!("campaign: this is mission {}, {}", mission.name(), progress.line(mission).trim_start()),
        Err(why) => format!("campaign: this is mission {}; {why}", mission.name()),
    })
}

/// The plugin has judged the match. Counted once; the answer is for the log.
pub fn judged(verdict: Verdict) -> Option<Result<String, String>> {
    let mission = PLAYED.lock().unwrap_or_else(|poisoned| poisoned.into_inner()).take()?;
    Some(with_book(|book| {
        if !book.progress.record(mission, verdict) {
            return Ok(format!("campaign: {} is locked, so this match does not count", mission.name()));
        }
        // also where it cannot be written down: the next one is open until the game is closed
        *AFTER.lock().unwrap_or_else(|poisoned| poisoned.into_inner()) = (verdict == Verdict::Won).then(|| after(mission));
        book.save()?;
        let next = match book.progress.next(mission.side) {
            Some(next) => format!("the next mission is {}, map \"{}\"", next.name(), next.map()),
            None => format!("all {MISSIONS} missions of the {} campaign are won", mission.side.name()),
        };
        Ok(format!("campaign: {} {}; {next}", mission.name(), if verdict == Verdict::Won { "won" } else { "lost" }))
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_match_from_the_menu_counts() {
        let mission = Some(m(Side::Human, 2));
        assert!(match_begins(mission, false).unwrap().ends_with("does not count"));
        assert!(judged(Verdict::Won).is_none(), "nothing is written for it");
        assert_eq!(match_begins(None, true), None);
        assert!(judged(Verdict::Won).is_none());
    }

    #[test]
    fn a_mission_won_leads_to_the_next_and_the_last_to_the_list() {
        assert_eq!(after(m(Side::Orc, 1)), After::Mission(m(Side::Orc, 2)));
        assert_eq!(after(m(Side::Human, MISSIONS)), After::All(Side::Human));
    }

    fn m(side: Side, number: usize) -> Mission {
        Mission::new(side, number).unwrap()
    }

    #[test]
    fn a_mission_is_known_by_its_maps_name() {
        assert_eq!(Mission::of_map(r"C:\Games\Maps\0 Warcraft I port\W1 human01.pud"), Some(m(Side::Human, 1)));
        assert_eq!(Mission::of_map("w1 ORC12.PUD"), Some(m(Side::Orc, 12)));
        for other in ["W1 human13.pud", "W1 orc00.pud", "W1 orc1.pud", "W1 human+1.pud", "human01.pud", "W1 one_d01.pud", "W1 human01 copy.pud", "W1 orc10 B.pud", "W1 fan orc01.pud", ""] {
            assert_eq!(Mission::of_map(other), None, "{other}");
        }
        for side in SIDES {
            for n in 1..=MISSIONS {
                assert_eq!(Mission::of_map(&format!("{}.pud", m(side, n).map())), Some(m(side, n)));
            }
        }
    }

    #[test]
    fn the_order_goes_on_from_the_first_that_is_not_won() {
        let mut p = Progress::default();
        assert_eq!((p.next(Side::Human), p.standing(m(Side::Human, 2))), (Some(m(Side::Human, 1)), Standing::Locked));
        p.record(m(Side::Human, 1), Verdict::Lost);
        assert_eq!(p.next(Side::Human), Some(m(Side::Human, 1)));
        p.record(m(Side::Human, 1), Verdict::Won);
        assert_eq!((p.standing(m(Side::Human, 1)), p.next(Side::Human)), (Standing::Won, Some(m(Side::Human, 2))));
        // a locked mission counts for nothing, won or lost, and opens nothing
        let before = p.clone();
        assert!(!p.record(m(Side::Human, 3), Verdict::Won) && !p.record(m(Side::Human, 12), Verdict::Lost));
        assert_eq!(p, before);
        assert!(p.record(m(Side::Human, 2), Verdict::Won));
        assert_eq!((p.next(Side::Human), p.standing(m(Side::Human, 4))), (Some(m(Side::Human, 3)), Standing::Locked));
        // one won before can be won again, and the count stays
        assert!(p.record(m(Side::Human, 1), Verdict::Won));
        assert_eq!(p.won(Side::Human), 2);
        // a gap in the file does not open what is behind it
        let gap = Progress::parse("w1r-campaign 1\nhuman 1 won 1 lost 0\nhuman 3 won 1 lost 0\nend\n").unwrap();
        assert_eq!((gap.won(Side::Human), gap.standing(m(Side::Human, 3))), (1, Standing::Locked));
        // the other side is its own
        assert_eq!((p.won(Side::Orc), p.next(Side::Orc)), (0, Some(m(Side::Orc, 1))));
        assert!((1..=MISSIONS).all(|n| p.record(m(Side::Orc, n), Verdict::Won)));
        assert_eq!(p.next(Side::Orc), None);
        // a defeat after a victory takes nothing away
        p.record(m(Side::Orc, 1), Verdict::Lost);
        assert_eq!(p.standing(m(Side::Orc, 1)), Standing::Won);
    }

    #[test]
    fn the_tree_says_where_each_mission_stands() {
        let mut p = Progress::default();
        p.record(m(Side::Orc, 1), Verdict::Won);
        p.record(m(Side::Orc, 2), Verdict::Lost);
        let tree = p.tree(Side::Orc);
        assert_eq!(tree.len(), MISSIONS);
        assert_eq!(tree[..3], ["    1. WON (won 1, lost 0)", "    2. NEXT: map \"W1 orc02\" (lost 1)", "    3. locked (win 2 first)"]);
        assert_eq!(p.side_line(Side::Orc, false), "Orc campaign: 1 of 12 won (show)");
        // the card takes 128 bytes a text at most
        *p.at(m(Side::Orc, 12)) = Tries { won: u32::MAX, lost: u32::MAX };
        assert!(p.tree(Side::Orc).iter().all(|line| line.len() <= 128));
    }

    #[test]
    fn the_file_reads_back_and_a_broken_one_is_refused() {
        let mut p = Progress::default();
        p.record(m(Side::Human, 1), Verdict::Won);
        p.record(m(Side::Orc, 1), Verdict::Lost);
        let text = p.to_text();
        assert_eq!(Progress::parse(&text), Some(p));
        assert_eq!(Progress::parse(&text.replace('\n', "\r\n")), Progress::parse(&text));
        for broken in ["", "w1r-campaign 2\nend\n", "w1r-campaign 1\n", "w1r-campaign 1\nhuman 13 won 1 lost 0\nend\n", "w1r-campaign 1\nhuman 1 won x lost 0\nend\n", "w1r-campaign 1\nelf 1 won 1 lost 0\nend\n"] {
            assert_eq!(Progress::parse(broken), None, "{broken:?}");
        }
        assert_eq!(Progress::parse(&text[..text.len() - 4]), None, "cut off");
    }

    #[test]
    fn warcraft_ones_count_is_read() {
        assert_eq!(done_there(br#"{"missionsCompleted":{"orc":0,"human":4}}"#), Some([4, 0]));
        assert_eq!(done_there(b"\xEF\xBB\xBF{\"missionsCompleted\": {\"human\": 12, \"orc\": 3, \"else\": 1}}"), Some([12, 3]));
        for other in ["", "{}", r#"{"missionsCompleted":{"human":4}}"#, r#"{"missionsCompleted":{"orc":13,"human":4}}"#, r#"{"missionsCompleted":{"orc":-1,"human":4}}"#, r#"{"missionsCompleted":{"orc":"1","human":4}}"#] {
            assert_eq!(done_there(other.as_bytes()), None, "{other}");
        }
        assert_eq!(w1_saves(Path::new(r"D:\Saved Games\Warcraft2Remastered\w2r\plugins\w1r-port\x.dll")), Some(PathBuf::from(r"D:\Saved Games\WarcraftRemastered")));
        assert_eq!(w1_saves(Path::new(r"D:\Games\x.dll")), None);
    }

    #[test]
    fn an_import_only_adds() {
        let root = std::env::temp_dir().join(format!("w1r-import-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        let (ours, theirs) = (root.join("ours"), root.join("theirs"));
        fs::create_dir_all(&theirs).unwrap();
        let mut book = Book::open(&ours).unwrap();
        assert!(book.import(&theirs).unwrap_err().contains("none on this computer"));
        // Human 1 won twice and lost once here, and three of the orcs' won, more than there
        for (side, n, verdict) in [(Side::Human, 1, Verdict::Won), (Side::Human, 1, Verdict::Won), (Side::Human, 1, Verdict::Lost), (Side::Orc, 1, Verdict::Won), (Side::Orc, 2, Verdict::Won), (Side::Orc, 3, Verdict::Won)] {
            assert!(book.progress.record(m(side, n), verdict));
        }
        book.save().unwrap();
        let before = book.progress.clone();
        let there = br#"{"missionsCompleted":{"orc":1,"human":4}}"#;
        fs::write(theirs.join(W1_FILE), there).unwrap();
        let new = book.import(&theirs).unwrap();
        assert_eq!((new, book.progress.won(Side::Human), book.progress.won(Side::Orc)), ([3, 0], 4, 3));
        assert_eq!(book.progress.tries(m(Side::Human, 1)), Tries { won: 2, lost: 1 });
        assert_eq!(book.progress.next(Side::Human), Some(m(Side::Human, 5)));
        assert_eq!(imported(new, &book.progress), "Brought in 3 missions from Warcraft I. Won now: Human 4 of 12, Orc 3 of 12.");
        // it is kept, with the file from before beside it, and Warcraft I's is as it was
        assert_eq!(Book::open(&ours).unwrap().progress, book.progress);
        assert_eq!(Progress::parse(&fs::read_to_string(ours.join(FILE_IMPORT)).unwrap()), Some(before.clone()));
        assert_eq!(fs::read(theirs.join(W1_FILE)).unwrap(), there);
        // a second time there is nothing new, and the copy stays
        assert_eq!(book.import(&theirs), Ok([0, 0]));
        assert_eq!(Progress::parse(&fs::read_to_string(ours.join(FILE_IMPORT)).unwrap()), Some(before));
        // after a reset it can be brought in again
        book.reset().unwrap();
        assert_eq!(book.import(&theirs), Ok([4, 1]));
        fs::write(theirs.join(W1_FILE), "something else").unwrap();
        let kept = book.progress.clone();
        assert!(book.import(&theirs).is_err() && book.progress == kept);
        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn the_book_is_kept_reset_and_never_written_over_unread() {
        let folder = std::env::temp_dir().join(format!("w1r-campaign-{}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        let mut book = Book::open(&folder).unwrap();
        assert!(book.progress.is_empty());
        book.progress.record(m(Side::Human, 1), Verdict::Won);
        book.save().unwrap();
        book.progress.record(m(Side::Human, 2), Verdict::Won);
        book.save().unwrap();
        let mut again = Book::open(&folder).unwrap();
        assert_eq!(again.progress, book.progress);
        again.reset().unwrap();
        assert!(again.progress.is_empty() && Book::open(&folder).unwrap().progress.is_empty());
        assert_eq!(Progress::parse(&fs::read_to_string(folder.join(FILE_RESET)).unwrap()), Some(book.progress));
        again.reset().unwrap();
        fs::write(folder.join(FILE), "something else").unwrap();
        assert!(Book::open(&folder).unwrap().progress.is_empty());
        assert_eq!(fs::read_to_string(folder.join(FILE_UNREADABLE)).unwrap(), "something else");
        fs::remove_dir_all(&folder).unwrap();
    }
}
