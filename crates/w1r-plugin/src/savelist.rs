//! What the game's Load and Save menus list, for the debug log (since 0.21.1, seq 535). Nothing is changed by it.
//!
//! The game keeps the list of each menu (`load_menu`, `save_menu`). It reads the folder for it only when the
//! menu is opened with a button: of the match's menu, or of the main menu. Its keys for the two menus
//! in a match leave that out, so the list can be empty or old (Maxx444's play test of 2027-01-02). To see
//! that, each time one of them opens the log gets
//!
//! - what was seen right before: the match's menu, the main menu or neither, and whether a new list was;
//! - the names in the list, and the saved games in the folder, by their files' names, without the path;
//! - and when the folder has changed once it is closed.
//!
//! Besides, each time the game makes one of the two lists anew it gets the names before and after (seq 544). The
//! loader hooks only routines that it has a name for, and neither these nor any they call have one, so they are not hooked. But
//! the game never changes a list in its place: it makes a new one, while the old one is still there, and puts it in the old
//! one's stead. So a new list has another address, also where its names are the same. That is looked at with every
//! window the game begins, many times a frame. The window before hints at where it came from:
//!
//! - the match's menu or the main menu: its button, which reads the folder;
//! - the open menu itself: an empty list, which is made from the names of the last reading without a new one (in each
//!   frame while it stays empty, which is not told), or a list with something in it, after a saved game is deleted, which reads the folder.
//!
//! Only the new list, its names, the files and the windows are seen. That the folder was read, and that a button or a key
//! was pressed, is concluded from them, so the log says "probably" there, and "unknown" where nothing can be concluded (seq 547).
//!
//! The lists and the folder have no name with the loader. They are taken out of the game's own two routines that
//! fill the lists, which are looked at first: where they are not as this version knows them, the log says so once and that is all.

#![cfg_attr(not(target_arch = "x86"), allow(dead_code))]

use crate::journal::{self, Area};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};
use std::time::{Duration, Instant};

/// Where the routines that fill the lists are, in the game's builds 3117 and 3110, then 2818. Of the one for the
/// save menu it is the part after its beginning.
const FILLS_LOAD: [usize; 2] = [0x0013_0DA0, 0x0013_0950];
const FILLS_SAVE: [usize; 3] = [0x0014_50ED, 0x0014_510D, 0x0014_496D];
/// How much of them, and of the routine that reads the folder, is looked at.
const LOOK: usize = 0x60;
/// A window that was not begun for this long is closed: the game begins each in every frame.
const GONE: Duration = Duration::from_millis(400);
/// The game has room for no more than this many.
const MOST: usize = 256;
/// The names that one line of the log gives.
const MOST_NAMES: usize = 40;
/// The folder of the saved games inside the one the game keeps.
const FOLDER: &str = "Warcraft2Remastered";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Menu {
    Load,
    Save,
}

impl Menu {
    fn of(window: &[u8]) -> Option<Menu> {
        match window {
            b"load_menu" => Some(Menu::Load),
            b"save_menu" => Some(Menu::Save),
            _ => None,
        }
    }

    fn name(self) -> &'static str {
        match self {
            Menu::Load => "Load",
            Menu::Save => "Save",
        }
    }
}

/// Where the game has the two lists and the folder's path.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Places {
    load: usize,
    save: usize,
    folder: usize,
}

fn word(code: &[u8], at: usize) -> Option<usize> {
    Some(u32::from_le_bytes(code.get(at..at + 4)?.try_into().ok()?) as usize)
}

/// Out of a routine that fills a list: the list, and where the routine is that reads the folder. `call` is where in
/// `code` that one is called, and `at` is where `code` is.
fn filled(code: &[u8], at: usize, call: usize) -> Option<(usize, usize)> {
    let is = |place: usize, wanted: &[u8]| code.get(call + place..call + place + wanted.len()) == Some(wanted);
    // call [reads]; lea eax, [new]; push eax; call [lists]; mov edi, eax; add esp, 4; cmp edi, [list]; je
    let known = is(0, &[0xE8]) && is(5, &[0x8D, 0x45]) && is(8, &[0x50, 0xE8]) && is(14, &[0x8B, 0xF8, 0x83, 0xC4, 0x04, 0x81, 0xFF]) && is(25, &[0x74]);
    let reads = ((at + call + 5) as u32).wrapping_add(word(code, call + 1)? as u32) as usize;
    known.then_some((word(code, call + 21)?, reads))
}

/// Out of the routine that reads the folder: where the folder's path is.
fn folder(code: &[u8]) -> Option<usize> {
    // test eax, eax; mov edx, [folder]; mov ecx, [the replays' folder]
    (code.get(0x3B..0x3E)? == [0x85, 0xC0, 0xBA] && code.get(0x42)? == &0xB9).then(|| word(code, 0x3E))?
}

/// `read` gives what is at a place in the game, which begins at `begins`.
fn places(begins: usize, read: impl Fn(usize, usize) -> Option<Vec<u8>>) -> Option<Places> {
    let one = |at: &[usize], call: usize| at.iter().find_map(|at| filled(&read(begins + at, LOOK)?, begins + at, call));
    let (load, reads) = one(&FILLS_LOAD, 7)?;
    let (save, also) = one(&FILLS_SAVE, 0)?;
    (reads == also).then_some(Places { load, save, folder: folder(&read(reads, LOOK)?)? })
}

/// The names in one of the lists, which the game keeps as a tree: (its head, how many).
fn listed(list: usize, read: &impl Fn(usize, usize) -> Option<Vec<u8>>) -> Option<Vec<String>> {
    let at = read(list, 8)?;
    let (head, count) = (word(&at, 0)?, word(&at, 4)?);
    let mut names = Vec::new();
    // before its first use there is no tree yet
    if head == 0 || count == 0 {
        return Some(names);
    }
    if count > MOST {
        return None;
    }
    let mut left = vec![word(&read(head, 0x10)?, 4)?];
    while let Some(at) = left.pop() {
        // lower, above, higher, colour and whether it is the end, number, name
        let node = read(at, 0x2C)?;
        if node[0x0D] != 0 {
            continue;
        }
        if names.len() == count {
            return None;
        }
        let (length, room) = (word(&node, 0x24)?, word(&node, 0x28)?);
        let name = if room > 15 { read(word(&node, 0x14)?, length.min(MOST))? } else { node[0x14..0x14 + length.min(15)].to_vec() };
        names.push(String::from_utf8_lossy(&name).into_owned());
        left.extend([word(&node, 0)?, word(&node, 8)?]);
    }
    names.sort();
    Some(names)
}

/// The saved games in the folder, without the ending.
fn in_folder(folder: &Path) -> std::io::Result<BTreeSet<String>> {
    let mut names = BTreeSet::new();
    for file in std::fs::read_dir(folder)? {
        let file = PathBuf::from(file?.file_name());
        if file.extension().is_some_and(|ending| ending.eq_ignore_ascii_case("sav")) {
            names.extend(file.file_stem().map(|name| name.to_string_lossy().into_owned()));
        }
    }
    Ok(names)
}

fn said<'a>(names: impl ExactSizeIterator<Item = &'a String>) -> String {
    let count = names.len();
    if count == 0 {
        return "0".to_string();
    }
    let given: Vec<String> = names.take(MOST_NAMES).map(|name| format!("\"{name}\"")).collect();
    format!("{count}: {}{}", given.join(", "), if count > MOST_NAMES { ", ..." } else { "" })
}

/// What was up right before.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Before {
    Match,
    Main,
    Neither,
}

impl Before {
    fn said(self) -> &'static str {
        match self {
            Before::Match => "the match's menu was up within 0.4 s before (seen); probably opened by its button",
            Before::Main => "the main menu was up within 0.4 s before (seen); probably opened by its button",
            Before::Neither => "neither the match's menu nor the main menu was up within 0.4 s before (seen); probably opened by its key",
        }
    }
}

/// An open menu.
struct Open {
    menu: Menu,
    seen: Instant,
    before: Before,
    /// Whether a new list was seen right before it, not counting what the open menu itself makes.
    anew: bool,
    /// Told in its second frame: in the first the game may still fill the list.
    told: bool,
    files: Option<BTreeSet<String>>,
}

/// A list as it was when it was last looked at.
#[derive(Debug, Clone, PartialEq, Eq)]
struct List {
    head: usize,
    count: usize,
    names: Option<Vec<String>>,
}

struct Watch {
    open: Option<Open>,
    /// When the match's menu and the main menu were last begun.
    pause: Option<Instant>,
    main: Option<Instant>,
    /// The window begun last.
    window: Vec<u8>,
    /// Load's and Save's.
    lists: [Option<List>; 2],
    /// When a new one of them was last seen.
    made: [Option<Instant>; 2],
}

/// What is to be done about a window.
#[derive(Debug, PartialEq, Eq)]
enum Step {
    Nothing,
    /// The open menu is in a later frame: its list can be read.
    Look,
    /// A menu that was open is closed.
    Closed,
}

fn recent(at: Option<Instant>, now: Instant) -> bool {
    at.is_some_and(|at| now.duration_since(at) < GONE)
}

impl Watch {
    const fn new() -> Watch {
        Watch { open: None, pause: None, main: None, window: Vec::new(), lists: [None, None], made: [None, None] }
    }

    /// Is asked again after `Closed`.
    fn window(&mut self, name: &[u8], now: Instant) -> Step {
        let menu = Menu::of(name);
        if let Some(open) = &mut self.open {
            if now.duration_since(open.seen) >= GONE || menu.is_some_and(|menu| menu != open.menu) {
                return Step::Closed;
            }
            if menu.is_some() {
                open.seen = now;
                return Step::Look;
            }
        }
        match name {
            b"pause_menu" => self.pause = Some(now),
            b"main_menu" => self.main = Some(now),
            _ => {}
        }
        if let Some(menu) = menu {
            let before = if recent(self.pause, now) { Before::Match } else if recent(self.main, now) { Before::Main } else { Before::Neither };
            self.open = Some(Open { menu, seen: now, before, anew: recent(self.made[menu as usize], now), told: false, files: None });
        }
        Step::Nothing
    }

    /// One of the lists is at `head` now and has `count` names: what the log says if it is a new one. Before the window
    /// that is begun now is taken in, so `self.window` is the one in which it was made.
    fn list(&mut self, menu: Menu, head: usize, count: usize, now: Instant, names: impl FnOnce() -> Option<Vec<String>>) -> Option<String> {
        let had = &mut self.lists[menu as usize];
        if had.as_ref().is_some_and(|had| (had.head, had.count) == (head, count)) {
            return None;
        }
        let is = List { head, count, names: if count == 0 { Some(Vec::new()) } else { names() } };
        // what it was when it was first looked at is no change
        let had = had.replace(is.clone())?;
        let inside = Menu::of(&self.window) == Some(menu);
        let from_folder = !(inside && had.count == 0);
        if !from_folder && count == 0 {
            return None;
        }
        self.made[menu as usize] = Some(now);
        let window = String::from_utf8_lossy(&self.window);
        let how = match (self.window.as_slice(), inside) {
            (b"pause_menu" | b"main_menu", _) => "probably its button, which reads the folder",
            (_, true) if from_folder => "probably a deletion, after which the folder is read",
            (_, true) => "probably filled from the names of the last reading, without reading the folder",
            _ => "what made it, and whether the folder was read, is unknown",
        };
        let same = if had.names.is_some() && had.names == is.names { " (the same names)" } else { "" };
        Some(format!("saved games: new list for {} (seen): before {}; now {}{same}; the window before it: \"{window}\"; {how}", menu.name(), names_said(had.names.as_deref()), names_said(is.names.as_deref())))
    }
}

fn names_said(names: Option<&[String]>) -> String {
    names.map_or_else(|| "not readable".to_string(), |names| said(names.iter()))
}

static WATCH: Mutex<Watch> = Mutex::new(Watch::new());
/// Looked for once: the places, or none.
static PLACES: Mutex<Option<Option<Places>>> = Mutex::new(None);

fn known() -> Option<Places> {
    *PLACES.lock().unwrap_or_else(PoisonError::into_inner).get_or_insert_with(|| {
        let found = places(crate::reads::game_begins(), crate::read_at);
        if found.is_none() {
            journal::note(Area::Plugin, "saved games: the game's lists are not where this version knows them, so what the menus list is not logged");
        }
        found
    })
}

fn files(places: Places) -> Option<BTreeSet<String>> {
    let path = crate::read_at(places.folder, 0x104)?;
    let path = &path[..path.iter().position(|byte| *byte == 0)?];
    if path.is_empty() {
        return None;
    }
    in_folder(&Path::new(std::str::from_utf8(path).ok()?).join(FOLDER)).ok()
}

/// The game has begun a window: for every one of them, on its main thread.
pub fn window(name: &[u8]) {
    if !journal::on() {
        return;
    }
    let Some(places) = known() else { return };
    let mut watch = WATCH.lock().unwrap_or_else(PoisonError::into_inner);
    let now = Instant::now();
    for (menu, list) in [(Menu::Load, places.load), (Menu::Save, places.save)] {
        let Some((head, count)) = crate::read_at(list, 8).and_then(|at| Some((word(&at, 0)?, word(&at, 4)?))) else { continue };
        if let Some(line) = watch.list(menu, head, count, now, || listed(list, &crate::read_at)) {
            journal::note(Area::Plugin, &line);
        }
    }
    let mut step = watch.window(name, now);
    if step == Step::Closed {
        let closed = watch.open.take().and_then(|open| Some((open.menu, open.files?, files(places)?)));
        if let Some((menu, had, has)) = closed.filter(|(_, had, has)| had != has) {
            let (new, gone): (Vec<_>, Vec<_>) = (has.difference(&had).collect(), had.difference(&has).collect());
            journal::note(Area::Plugin, &format!("saved games: {} is closed (seen); new in the folder {}; gone {}", menu.name(), said(new.into_iter()), said(gone.into_iter())));
        }
        step = watch.window(name, now);
    }
    watch.window.clear();
    watch.window.extend_from_slice(name);
    let Watch { open, lists, .. } = &mut *watch;
    let Some(open) = open.as_mut().filter(|open| step == Step::Look && !open.told) else { return };
    open.told = true;
    let at = open.menu as usize;
    let names = names_said(lists[at].as_ref().and_then(|list| list.names.as_deref()));
    let anew = if open.anew { "a new list was seen within 0.4 s before it" } else { "no new list was seen within 0.4 s before it, so the folder was probably not read for it" };
    journal::note(Area::Plugin, &format!("saved games: {} is open (seen): listed {names}; {anew}; {}", open.menu.name(), open.before.said()));
    open.files = files(places);
    let there = open.files.as_ref().map_or_else(|| "not readable".to_string(), |names| said(names.iter()));
    journal::note(Area::Plugin, &format!("saved games: in the folder (seen) {there}"));
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;

    #[test]
    fn a_menu_is_told_apart_by_what_was_before_it() {
        let begin = Instant::now();
        let at = |ms: u64| begin + Duration::from_millis(ms);
        let mut watch = Watch::new();
        // by its key: the match's screen only
        assert_eq!(watch.window(b"game_hud", at(0)), Step::Nothing);
        assert_eq!(watch.window(b"load_menu", at(16)), Step::Nothing);
        assert_eq!(watch.open.as_ref().unwrap().before, Before::Neither);
        // the match's screen is begun in between, in every frame
        assert_eq!(watch.window(b"game_hud", at(32)), Step::Nothing);
        assert_eq!(watch.window(b"load_menu", at(33)), Step::Look);
        // back to the match's menu, and from there to Save
        assert_eq!(watch.window(b"pause_menu", at(500)), Step::Closed);
        watch.open = None;
        assert_eq!(watch.window(b"pause_menu", at(500)), Step::Nothing);
        assert_eq!(watch.window(b"save_menu", at(516)), Step::Nothing);
        assert_eq!(watch.open.as_ref().unwrap().before, Before::Match);
        // one menu right after the other
        assert_eq!(watch.window(b"load_menu", at(530)), Step::Closed);
        watch.open = None;
        assert_eq!(watch.window(b"main_menu", at(2000)), Step::Nothing);
        assert_eq!(watch.window(b"load_menu", at(2016)), Step::Nothing);
        assert_eq!(watch.open.as_ref().unwrap().before, Before::Main);
    }

    /// As in the play test of 2027-01-02: the keys first, then the match's menu.
    #[test]
    fn a_new_list_is_told_with_where_it_came_from() {
        let now = Instant::now();
        let mut watch = Watch::new();
        let names = |names: &[&str]| Some(names.iter().map(|name| (*name).to_string()).collect::<Vec<_>>());
        let mut is = |window: &[u8], head: usize, list: &[&str]| {
            watch.window = window.to_vec();
            let line = watch.list(Menu::Load, head, list.len(), now, || names(list));
            (line, watch.made[0].take().is_some())
        };
        // how it was at the start is nothing new, and neither is the same list
        assert_eq!(is(b"", 0x10, &[]), (None, false));
        assert_eq!(is(b"game_hud", 0x10, &[]), (None, false));
        // opened by its key with nothing read yet: made anew in every frame
        assert_eq!(is(b"load_menu", 0x20, &[]), (None, false));
        assert_eq!(is(b"load_menu", 0x10, &[]), (None, false));
        // and when something was saved in the meantime
        let (line, read) = is(b"load_menu", 0x20, &["made up"]);
        assert_eq!(line.unwrap(), "saved games: new list for Load (seen): before 0; now 1: \"made up\"; the window before it: \"load_menu\"; probably filled from the names of the last reading, without reading the folder");
        assert!(read);
        // with the button
        let (line, read) = is(b"pause_menu", 0x30, &["made up", "other"]);
        assert_eq!(line.unwrap(), "saved games: new list for Load (seen): before 1: \"made up\"; now 2: \"made up\", \"other\"; the window before it: \"pause_menu\"; probably its button, which reads the folder");
        assert!(read);
        // as many, and other names; then the same
        assert!(is(b"pause_menu", 0x40, &["made up", "third"]).0.unwrap().contains("now 2: \"made up\", \"third\"; the"));
        assert!(is(b"main_menu", 0x30, &["made up", "third"]).0.unwrap().contains("(the same names)"));
        let (line, read) = is(b"load_menu", 0x40, &["third"]);
        assert!(line.unwrap().contains("probably a deletion") && read);
        assert!(is(b"another", 0x50, &[]).0.unwrap().ends_with("before 1: \"third\"; now 0; the window before it: \"another\"; what made it, and whether the folder was read, is unknown"));
        // the other menu's list is its own
        assert!(watch.lists[1].is_none());
    }

    /// A game made up of pieces at their places.
    fn reader(pieces: BTreeMap<usize, Vec<u8>>) -> impl Fn(usize, usize) -> Option<Vec<u8>> {
        move |at, length| {
            let (from, piece) = pieces.range(..=at).next_back()?;
            piece.get(at - from..at - from + length).map(<[u8]>::to_vec)
        }
    }

    fn node(lower: u32, higher: u32, end: bool, name: &[u8], long: Option<u32>) -> Vec<u8> {
        let mut node = vec![0; 0x2C];
        node[0..4].copy_from_slice(&lower.to_le_bytes());
        node[8..12].copy_from_slice(&higher.to_le_bytes());
        node[0x0D] = u8::from(end);
        match long {
            Some(at) => node[0x14..0x18].copy_from_slice(&at.to_le_bytes()),
            None => node[0x14..0x14 + name.len()].copy_from_slice(name),
        }
        node[0x24..0x28].copy_from_slice(&(name.len() as u32).to_le_bytes());
        node[0x28..0x2C].copy_from_slice(&if long.is_some() { 31u32 } else { 15 }.to_le_bytes());
        node
    }

    #[test]
    fn the_names_are_read_out_of_the_list() {
        let list = |head: u32, count: u32| [head.to_le_bytes(), count.to_le_bytes()].concat();
        let long = b"a name of more than fifteen";
        let mut head = node(0x2000, 0x2100, true, b"", None);
        head[4..8].copy_from_slice(&0x2000u32.to_le_bytes());
        let pieces = BTreeMap::from([
            (0x100, list(0x1000, 2)),
            (0x200, list(0, 0)),
            (0x300, list(0x1000, 1)),
            (0x400, list(0x1000, 100_000)),
            (0x1000, head),
            (0x2000, node(0x1000, 0x2100, false, b"second", None)),
            (0x2100, node(0x1000, 0x1000, false, long, Some(0x3000))),
            (0x3000, long.to_vec()),
        ]);
        let read = reader(pieces);
        assert_eq!(listed(0x100, &read).unwrap(), ["a name of more than fifteen", "second"]);
        assert_eq!(listed(0x200, &read), Some(vec![]));
        // more in the tree than it says, or more than there can be: nothing is said
        assert_eq!(listed(0x300, &read), None);
        assert_eq!(listed(0x400, &read), None);
        assert_eq!(listed(0x50, &read), None);
    }

    #[test]
    fn the_folder_gives_saved_games_only() {
        let folder = std::env::temp_dir().join(format!("w1r-savelist-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        for name in ["one.sav", "Two.SAV", "other.json"] {
            std::fs::write(folder.join(name), "").unwrap();
        }
        let names = in_folder(&folder);
        std::fs::remove_dir_all(&folder).unwrap();
        assert_eq!(said(names.unwrap().iter()), "2: \"Two\", \"one\"");
        assert!(in_folder(&folder).is_err());
        assert_eq!(said([].iter()), "0");
    }

    /// The lists and the folder are found in each game program there is here.
    #[test]
    #[ignore = "needs the game: W2R_EXES, a list of its programs with ; between"]
    fn the_lists_are_where_they_should_be() {
        for exe in std::env::var("W2R_EXES").expect("W2R_EXES").split(';') {
            let file = std::fs::read(exe).unwrap();
            let long = |at: usize| word(&file, at).unwrap();
            let head = long(0x3C);
            let section = head + 24 + (long(head + 20) & 0xFFFF);
            let (from, on_disk, begins) = (long(section + 12), long(section + 20), long(head + 24 + 28));
            let read = |at: usize, length: usize| file.get(at - begins - from + on_disk..)?.get(..length).map(<[u8]>::to_vec);
            assert_eq!(places(begins, read), Some(Places { load: 0x0095_CBB8, save: 0x0095_E1A0, folder: 0x0096_4A50 }), "{exe}");
        }
    }
}
