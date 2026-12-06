//! The list of files the game asked for, kept apart from the hooks that fill it so that it can
//! be tested on any computer.
//!
//! The list is in the order of first asking and is cut into sections by marks ("map init
//! begins", "match start", ...). Within a section a file asked for again only counts up; after a
//! mark it is listed afresh, so each section shows what that stretch of the game needed.

use std::collections::HashMap;

/// The most lines the list holds. What comes after is only counted.
pub const MOST_LINES: usize = 6000;
/// The most of a path that is kept.
pub const MOST_PATH: usize = 260;

/// The three reads of the game that are watched, by the names the loader publishes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Routine {
    /// `SFileOpen`: the game's own opening of a data file (classic art, sounds, tables).
    Open,
    /// `TextureFileRead`: the texture loader's reading of a whole picture file.
    Texture,
    /// `StbiLoad`: the loading of a picture file straight into pixels, which is how the game
    /// gets its HD pictures.
    Picture,
}

impl Routine {
    pub fn name(self) -> &'static str {
        match self {
            Routine::Open => "SFileOpen",
            Routine::Texture => "TextureFileRead",
            Routine::Picture => "StbiLoad",
        }
    }
}

/// One file the game asked for within a section.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Asked {
    pub routine: Routine,
    pub path: String,
    /// The flags the game passed (`SFileOpen`), or the colour channels it asked for
    /// (`StbiLoad`); 0 for `TextureFileRead`.
    pub flags: u32,
    pub times: u32,
    /// How many of those times the game got the file.
    pub found: u32,
    /// How many of those times the asking came from a thread other than the main one.
    pub off_main: u32,
    /// The size of the last answer in bytes, where the read tells it.
    pub size: Option<u32>,
    /// The width and height of the last answer in pixels (`StbiLoad` only).
    pub pixels: Option<(u32, u32)>,
    /// How many of those times a built file was passed on in place of the game's own, and how
    /// many of those the game did not take (it then got its own).
    pub handed: u32,
    pub refused: u32,
}

impl Asked {
    /// Whether this is a picture of units: one of the game's own sheets of them, or one of the
    /// pictures the loader writes for a unit slot.
    pub fn is_unit_picture(&self) -> bool {
        let path = self.path.to_ascii_lowercase().replace('\\', "/");
        self.routine == Routine::Picture && (path.contains("/unit/") || path.contains("/art/slot"))
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum Line {
    Mark(String),
    /// The game begins to load a map's terrain and unit pictures.
    LoadBegins {
        /// The map path the game holds at that moment; `None` where the plugin could not look.
        map: Option<String>,
        on_main: bool,
        saved_game: bool,
    },
    /// That loading is over, with what the game's routine answered.
    LoadEnds(i32),
    Asked(Asked),
}

/// A count of the files of one stretch of the list.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Tally {
    /// Files listed (a file asked for many times counts once).
    pub files: u32,
    pub through_open: u32,
    pub through_texture: u32,
    pub through_picture: u32,
    /// Files the game asked for and did not get every time.
    pub missed: u32,
    /// Files asked for at least once from a thread other than the main one.
    pub off_main: u32,
    /// Files with `bgs` in their path, which is where the game keeps terrain.
    pub terrain: u32,
}

impl Tally {
    fn count(&mut self, asked: &Asked) {
        self.files += 1;
        match asked.routine {
            Routine::Open => self.through_open += 1,
            Routine::Texture => self.through_texture += 1,
            Routine::Picture => self.through_picture += 1,
        }
        self.missed += u32::from(asked.found < asked.times);
        self.off_main += u32::from(asked.off_main > 0);
        self.terrain += u32::from(asked.path.to_ascii_lowercase().contains("bgs"));
    }

    fn words(&self) -> String {
        format!(
            "{} files ({} through SFileOpen, {} through TextureFileRead, {} through StbiLoad); {} not found; {} asked off the main thread; {} with \"bgs\" (terrain) in the path",
            self.files, self.through_open, self.through_texture, self.through_picture, self.missed, self.off_main, self.terrain
        )
    }
}

/// One loading of a map, as the list shows it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MapLoad {
    pub map: Option<String>,
    pub on_main: bool,
    pub saved_game: bool,
    /// Whether the end of the loading was seen too.
    pub ended: bool,
    /// What was asked for between the loading's beginning and its end.
    pub during: Tally,
    /// What was asked for after it, up to the next loading.
    pub after: Tally,
}

impl MapLoad {
    /// Whether the game already held a map's path when the loading began: what a later version
    /// needs in order to know in time that one of the port's maps is being loaded.
    pub fn map_known(&self) -> bool {
        self.map.as_deref().is_some_and(|path| !path.is_empty())
    }
}

/// What the list answers, worked out from its lines.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Answers {
    /// What was asked for before the first loading of a map.
    pub before: Tally,
    pub loads: Vec<MapLoad>,
    /// Pictures that came through `StbiLoad`, over the whole list.
    pub pictures: u32,
    /// Those of them that are pictures of units.
    pub unit_pictures: u32,
    /// The unit pictures asked for at least once from a thread other than the main one.
    pub unit_pictures_off_main: u32,
}

/// Where a request was written down, to add its answer to. `None` when the list was full.
pub type Place = Option<usize>;

#[derive(Debug, Default)]
pub struct Record {
    lines: Vec<Line>,
    /// The files of the section being filled, by what tells two requests apart.
    section: HashMap<(Routine, u32, String), usize>,
    /// Requests and marks that found the list full.
    dropped: u32,
    asked: u32,
}

/// A path as text: up to its first zero byte, cut at `MOST_PATH`, anything that is not a plain
/// printable character shown as `?`.
pub fn path_text(bytes: &[u8]) -> String {
    bytes.iter().take_while(|&&b| b != 0).take(MOST_PATH).map(|&b| if (0x20..0x7F).contains(&b) { b as char } else { '?' }).collect()
}

impl Record {
    pub fn new() -> Record {
        Record::default()
    }

    fn start_section(&mut self, line: Line) {
        self.section.clear();
        if self.lines.len() >= MOST_LINES {
            self.dropped += 1;
            return;
        }
        self.lines.push(line);
    }

    /// Starts a new section.
    pub fn mark(&mut self, text: &str) {
        self.start_section(Line::Mark(text.to_string()));
    }

    /// Starts the section of a map's loading. `map` is the path the game holds at that moment.
    pub fn load_begins(&mut self, map: Option<&[u8]>, on_main: bool, saved_game: bool) {
        self.start_section(Line::LoadBegins { map: map.map(path_text), on_main, saved_game });
    }

    /// Ends the section of a map's loading.
    pub fn load_ends(&mut self, answered: i32) {
        self.start_section(Line::LoadEnds(answered));
    }

    /// What the list answers.
    pub fn answers(&self) -> Answers {
        let mut answers = Answers::default();
        let mut loading = false;
        for line in &self.lines {
            match line {
                Line::Mark(_) => {}
                Line::LoadBegins { map, on_main, saved_game } => {
                    answers.loads.push(MapLoad { map: map.clone(), on_main: *on_main, saved_game: *saved_game, ..MapLoad::default() });
                    loading = true;
                }
                Line::LoadEnds(_) => {
                    if let Some(load) = answers.loads.last_mut() {
                        load.ended = true;
                    }
                    loading = false;
                }
                Line::Asked(asked) => {
                    answers.pictures += u32::from(asked.routine == Routine::Picture);
                    if asked.is_unit_picture() {
                        answers.unit_pictures += 1;
                        answers.unit_pictures_off_main += u32::from(asked.off_main > 0);
                    }
                    match answers.loads.last_mut() {
                        None => answers.before.count(asked),
                        Some(load) if loading => load.during.count(asked),
                        Some(load) => load.after.count(asked),
                    }
                }
            }
        }
        answers
    }

    /// The answers as the first block of the list's file. `is_ours` says whether a map path is one
    /// of the port's maps.
    pub fn answers_text(&self, is_ours: impl Fn(&str) -> bool) -> String {
        let answers = self.answers();
        let mut out = String::from("Answers first (worked out from the list below):\n");
        out.push_str(&format!(
            "- Do the HD pictures of units come through StbiLoad? {}\n",
            match (answers.pictures, answers.unit_pictures) {
                (0, _) => "No picture came through it at all (not watched, classic graphics, or nothing was loaded yet).".to_string(),
                (all, 0) => format!("{all} pictures came through it, none of them of units."),
                (all, units) => format!(
                    "Yes: {units} of the {all} pictures that came through it are of units, {} of them asked for off the main thread. They are marked \"units\" in the list.",
                    answers.unit_pictures_off_main
                ),
            }
        ));
        if answers.loads.is_empty() {
            out.push_str(&format!("- No map was loaded while the plugin watched. Asked for so far: {}.\n", answers.before.words()));
            return out;
        }
        let known = answers.loads.iter().filter(|load| load.map_known()).count();
        out.push_str(&format!(
            "- Did the game hold the map's path when a map began to load? In {known} of {} loadings. {}\n",
            answers.loads.len(),
            match known {
                0 => "So a later version cannot tell from the path alone which map is coming, and needs another sign.",
                n if n == answers.loads.len() => "So a later version can know in time that one of the port's maps is being loaded.",
                _ => "Not every time, so the path alone is not a safe sign.",
            }
        ));
        out.push_str(&format!("- Before the first map was loaded: {}.\n", answers.before.words()));
        // a long sitting loads many maps; the first twelve say what there is to say
        for (number, load) in answers.loads.iter().enumerate().take(12) {
            let map = match load.map.as_deref() {
                None => "the map path could not be looked at".to_string(),
                Some("") => "the game held no map path".to_string(),
                Some(path) => format!("the game held \"{path}\" ({})", if is_ours(path) { "one of the port's maps" } else { "not one of the port's maps" }),
            };
            out.push_str(&format!(
                "- Map loading {}: {map}; it began {}{}{}.\n    while loading: {}\n    after it, up to the next loading: {}\n",
                number + 1,
                if load.on_main { "on the main thread" } else { "off the main thread" },
                if load.saved_game { ", from a saved game" } else { "" },
                if load.ended { "" } else { ", and its end was not seen" },
                load.during.words(),
                load.after.words()
            ));
        }
        if answers.loads.len() > 12 {
            out.push_str(&format!("- {} more loadings are in the list below.\n", answers.loads.len() - 12));
        }
        out
    }

    /// Writes down that the game asks for a file, before the game's own routine has run.
    pub fn ask(&mut self, routine: Routine, path: &[u8], flags: u32, on_main: bool) -> Place {
        self.asked += 1;
        let key = (routine, flags, path_text(path));
        let at = match self.section.get(&key) {
            Some(&at) => at,
            None => {
                if self.lines.len() >= MOST_LINES {
                    self.dropped += 1;
                    return None;
                }
                let at = self.lines.len();
                self.lines.push(Line::Asked(Asked { routine, path: key.2.clone(), flags, times: 0, found: 0, off_main: 0, size: None, pixels: None, handed: 0, refused: 0 }));
                self.section.insert(key, at);
                at
            }
        };
        if let Some(Line::Asked(asked)) = self.lines.get_mut(at) {
            asked.times += 1;
            asked.off_main += u32::from(!on_main);
        }
        Some(at)
    }

    /// Adds what the game's own routine answered to a request written down by `ask`.
    pub fn answer(&mut self, place: Place, found: bool, size: Option<u32>) {
        if let Some(Line::Asked(asked)) = place.and_then(|at| self.lines.get_mut(at)) {
            asked.found += u32::from(found);
            if found && size.is_some() {
                asked.size = size;
            }
        }
    }

    /// Adds the width and height of the picture the game got to a request written down by `ask`.
    pub fn pixels(&mut self, place: Place, wide: u32, high: u32) {
        if let Some(Line::Asked(asked)) = place.and_then(|at| self.lines.get_mut(at)) {
            asked.pixels = Some((wide, high));
        }
    }

    /// Writes down that a request was passed on with a built file in place of the game's own.
    pub fn handed(&mut self, place: Place, taken: bool) {
        if let Some(Line::Asked(asked)) = place.and_then(|at| self.lines.get_mut(at)) {
            asked.handed += 1;
            asked.refused += u32::from(!taken);
        }
    }

    /// How many listed files were handed over at least once.
    pub fn handed_over(&self) -> usize {
        self.lines.iter().filter(|line| matches!(line, Line::Asked(asked) if asked.handed > 0)).count()
    }

    /// Requests seen, lines listed, and requests or marks that found the list full.
    pub fn counts(&self) -> (u32, usize, u32) {
        (self.asked, self.lines.iter().filter(|line| matches!(line, Line::Asked(_))).count(), self.dropped)
    }

    /// The files of one section, for tests and for reading a list back.
    pub fn section_of(&self, mark: &str) -> Vec<&Asked> {
        let mut inside = false;
        let mut out = Vec::new();
        for line in &self.lines {
            match line {
                Line::Mark(text) => inside = text == mark,
                Line::LoadBegins { .. } | Line::LoadEnds(_) => inside = false,
                Line::Asked(asked) if inside => out.push(asked),
                Line::Asked(_) => {}
            }
        }
        out
    }

    /// The whole list as the text of its file: the answers first, then the list itself,
    /// tab-separated, one file a line, marks as lines that start with `==`. `is_ours` says
    /// whether a map path is one of the port's maps.
    pub fn text(&self, version: &str, is_ours: impl Fn(&str) -> bool) -> String {
        let (asked, listed, dropped) = self.counts();
        let changed = match self.handed_over() {
            0 => "Nothing was changed: every request was passed on as it came.".to_string(),
            files => format!("{files} files were handed over: for those the game was passed a built file in place of its own (marked below). Every other request was passed on as it came."),
        };
        let mut out = format!(
            "Warcraft I Port plugin {version}: the files the game asked for, in the order it first asked.\n\
             {changed}\n\
             {asked} requests, {listed} lines; {dropped} left out because the list was full.\n\n"
        );
        out.push_str(&self.answers_text(is_ours));
        out.push_str(
            "\nThe list. Columns: routine, times asked, times found, times asked off the main thread, flags (SFileOpen) or colour channels asked for (StbiLoad), bytes of the last answer (TextureFileRead) or its width x height in pixels (StbiLoad), path; then \"units\" where it is a picture of units.\n",
        );
        for line in &self.lines {
            match line {
                Line::Mark(text) => out.push_str(&format!("\n== {text}\n")),
                Line::LoadBegins { map, on_main, saved_game } => out.push_str(&format!(
                    "\n== map init begins, {}: the game holds the map path \"{}\" ({})\n",
                    if *on_main { "on the main thread" } else { "off the main thread" },
                    map.as_deref().unwrap_or("(could not be looked at)"),
                    if *saved_game { "a saved game" } else { "not a saved game" }
                )),
                Line::LoadEnds(answered) => out.push_str(&format!("\n== map init ends (it answered {answered})\n")),
                Line::Asked(a) => {
                    let flags = if a.routine == Routine::Texture { "-".to_string() } else { format!("{:X}", a.flags) };
                    let size = match (a.pixels, a.size) {
                        (Some((wide, high)), _) => format!("{wide}x{high}"),
                        (None, Some(bytes)) => bytes.to_string(),
                        (None, None) => "-".to_string(),
                    };
                    let units = if a.is_unit_picture() { "\tunits" } else { "" };
                    let handed = match (a.handed, a.refused) {
                        (0, _) => String::new(),
                        (times, 0) => format!("\thanded over {times} times"),
                        (times, refused) => format!("\thanded over {times} times, {refused} not taken"),
                    };
                    out.push_str(&format!("{}\t{}\t{}\t{}\t{}\t{}\t{}{units}{handed}\n", a.routine.name(), a.times, a.found, a.off_main, flags, size, a.path));
                }
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_file_asked_for_again_only_counts_up_within_a_section() {
        let mut r = Record::new();
        r.mark("map init begins");
        let a = r.ask(Routine::Open, b"Art\\bgs\\Forest\\Forest.vr4\0junk", 1, true);
        r.answer(a, true, None);
        let b = r.ask(Routine::Open, b"Art\\bgs\\Forest\\Forest.vr4", 1, false);
        r.answer(b, false, None);
        assert_eq!(a, b);
        let files = r.section_of("map init begins");
        assert_eq!(files.len(), 1);
        assert_eq!((files[0].times, files[0].found, files[0].off_main), (2, 1, 1));
        assert_eq!(files[0].path, "Art\\bgs\\Forest\\Forest.vr4");
        assert_eq!(r.counts(), (2, 1, 0));
    }

    #[test]
    fn the_same_path_through_the_other_read_or_with_other_flags_is_its_own_line() {
        let mut r = Record::new();
        r.mark("s");
        r.ask(Routine::Open, b"a.png", 1, true);
        r.ask(Routine::Open, b"a.png", 0, true);
        r.ask(Routine::Texture, b"a.png", 0, true);
        assert_eq!(r.section_of("s").len(), 3);
    }

    #[test]
    fn a_mark_starts_a_fresh_section() {
        let mut r = Record::new();
        r.ask(Routine::Texture, b"menu.png", 0, true);
        r.mark("map init begins");
        let first = r.ask(Routine::Texture, b"Art\\hd\\bgs\\Forest.png", 0, false);
        r.mark("match start");
        let second = r.ask(Routine::Texture, b"Art\\hd\\bgs\\Forest.png", 0, false);
        assert_ne!(first, second);
        assert_eq!(r.section_of("map init begins").len(), 1);
        assert_eq!(r.section_of("match start").len(), 1);
        // an answer that comes after the mark still lands on the request it belongs to
        r.answer(first, true, Some(23_500_000));
        assert_eq!(r.section_of("map init begins")[0].size, Some(23_500_000));
        assert_eq!(r.section_of("match start")[0].size, None);
    }

    #[test]
    fn a_full_list_counts_what_it_leaves_out_and_never_grows() {
        let mut r = Record::new();
        for n in 0..MOST_LINES + 10 {
            let place = r.ask(Routine::Open, format!("file{n}").as_bytes(), 1, true);
            assert_eq!(place.is_some(), n < MOST_LINES);
            r.answer(place, true, None);
        }
        r.mark("too late");
        let (asked, listed, dropped) = r.counts();
        assert_eq!((asked as usize, listed, dropped), (MOST_LINES + 10, MOST_LINES, 11));
        assert!(r.section_of("too late").is_empty());
        // a file already listed in the section still counts up when the list is full
        let mut r = Record::new();
        r.ask(Routine::Open, b"first", 1, true);
        for n in 1..MOST_LINES {
            r.ask(Routine::Open, format!("file{n}").as_bytes(), 1, true);
        }
        assert!(r.ask(Routine::Open, b"first", 1, true).is_some());
    }

    /// A sitting as the hooks would write it down: the menus, one of the port's maps, a stock map.
    fn a_sitting() -> Record {
        let mut r = Record::new();
        r.mark("watching begins");
        let menu = r.ask(Routine::Texture, b"Art\\hd\\menu.png", 0, false);
        r.answer(menu, true, Some(10));
        r.load_begins(Some(b"Maps\\0 Warcraft I port\\W1 human01.pud\0"), true, false);
        for (routine, path, on_main, found) in [
            (Routine::Open, &b"Art\\bgs\\Forest\\forest.vr4"[..], true, true),
            (Routine::Open, b"Art\\bgs\\Forest\\forest.ppl", true, true),
            (Routine::Open, b"Art\\unit\\human\\footman.grp", true, false),
            (Routine::Texture, b"Art\\hd\\bgs\\bgs_Forest.png", false, true),
            (Routine::Texture, b"Art\\hd\\units\\footman.png", false, true),
        ] {
            let place = r.ask(routine, path, 1, on_main);
            r.answer(place, found, None);
        }
        r.load_ends(1);
        r.mark("match start");
        let late = r.ask(Routine::Texture, b"Art\\hd\\units\\late.png", 0, false);
        r.answer(late, true, Some(5));
        r.mark("match end");
        r.load_begins(Some(b""), true, true);
        let stock = r.ask(Routine::Open, b"Art\\bgs\\Iceland\\iceland.vr4", 1, true);
        r.answer(stock, true, None);
        r
    }

    #[test]
    fn the_answers_count_each_stretch_of_a_sitting() {
        let answers = a_sitting().answers();
        assert_eq!(answers.before, Tally { files: 1, through_texture: 1, off_main: 1, ..Tally::default() });
        assert_eq!(answers.loads.len(), 2);
        let first = &answers.loads[0];
        assert!(first.map_known() && first.on_main && !first.saved_game && first.ended);
        assert_eq!(first.map.as_deref(), Some("Maps\\0 Warcraft I port\\W1 human01.pud"));
        assert_eq!(first.during, Tally { files: 5, through_open: 3, through_texture: 2, through_picture: 0, missed: 1, off_main: 2, terrain: 3 });
        // what the texture thread asks for after the loading still belongs to that map
        assert_eq!(first.after, Tally { files: 1, through_texture: 1, off_main: 1, ..Tally::default() });
        let second = &answers.loads[1];
        assert!(!second.map_known() && second.saved_game && !second.ended);
        assert_eq!(second.during.files, 1);
        assert_eq!(second.during.terrain, 1);
    }

    #[test]
    fn the_answers_come_first_in_the_text_and_say_what_a_later_version_needs() {
        let r = a_sitting();
        let text = r.text("0.2.0", |path| path.contains("W1 "));
        let answers = text.find("Answers first").expect("the block is there");
        let list = text.find("\nThe list. Columns:").expect("the list follows");
        assert!(answers < list && list < text.find("== watching begins").expect("the first mark"));
        assert!(text.contains("In 1 of 2 loadings. Not every time, so the path alone is not a safe sign."), "{text}");
        assert!(text.contains("- Map loading 1: the game held \"Maps\\0 Warcraft I port\\W1 human01.pud\" (one of the port's maps); it began on the main thread.\n"));
        assert!(text.contains("    while loading: 5 files (3 through SFileOpen, 2 through TextureFileRead, 0 through StbiLoad); 1 not found; 2 asked off the main thread; 3 with \"bgs\" (terrain) in the path\n"));
        assert!(text.contains("- Map loading 2: the game held no map path; it began on the main thread, from a saved game, and its end was not seen.\n"));
        // the marks of a loading read as before
        assert!(text.contains("\n== map init begins, on the main thread: the game holds the map path \"Maps\\0 Warcraft I port\\W1 human01.pud\" (not a saved game)\n"));
        assert!(text.contains("\n== map init ends (it answered 1)\n"));
        // every loading known: the plain yes
        let mut all = Record::new();
        all.load_begins(Some(b"Maps\\W1 orc01.pud"), true, false);
        assert!(all.answers_text(|_| true).contains("In 1 of 1 loadings. So a later version can know in time"));
        // none known, and a path that could not be looked at
        let mut none = Record::new();
        none.load_begins(None, false, false);
        let said = none.answers_text(|_| true);
        assert!(said.contains("In 0 of 1 loadings. So a later version cannot tell from the path alone"), "{said}");
        assert!(said.contains("the map path could not be looked at; it began off the main thread, and its end was not seen"));
        // nothing loaded at all
        assert!(Record::new().answers_text(|_| true).contains("No map was loaded while the plugin watched"));
    }

    #[test]
    fn hd_pictures_are_listed_with_their_size_and_the_ones_of_units_are_marked() {
        let mut r = Record::new();
        assert!(r.answers_text(|_| true).contains("- Do the HD pictures of units come through StbiLoad? No picture came through it at all"));
        r.load_begins(Some(b"Maps\\W1 orc01.pud"), true, false);
        let hud = r.ask(Routine::Picture, b"Art\\hd\\HUD\\BG_Orc.png", 4, true);
        r.answer(hud, true, None);
        r.pixels(hud, 1920, 1080);
        assert!(r.answers_text(|_| true).contains("1 pictures came through it, none of them of units."));
        let sheet = r.ask(Routine::Picture, b"Art/hd/unit/units_orc_common_sprites.png", 4, false);
        r.answer(sheet, true, None);
        r.pixels(sheet, 8192, 4096);
        // the loader's own picture for a unit slot, by its whole path
        let slot = r.ask(Routine::Picture, b"C:\\Users\\me\\Saved Games\\Warcraft2Remastered\\w2r\\art\\slot3.png", 4, false);
        r.answer(slot, false, None);
        // the description of a sheet is not a picture, however it is named
        r.ask(Routine::Open, b"Art/hd/unit/units_orc_common_sprites.json", 1, true);
        let answers = r.answers();
        assert_eq!((answers.pictures, answers.unit_pictures, answers.unit_pictures_off_main), (3, 2, 2));
        assert_eq!(answers.loads[0].during.through_picture, 3);
        let text = r.text("0.2.4", |_| true);
        assert!(text.contains("- Do the HD pictures of units come through StbiLoad? Yes: 2 of the 3 pictures that came through it are of units, 2 of them asked for off the main thread."), "{text}");
        assert!(text.contains("StbiLoad\t1\t1\t0\t4\t1920x1080\tArt\\hd\\HUD\\BG_Orc.png\n"), "{text}");
        assert!(text.contains("StbiLoad\t1\t1\t1\t4\t8192x4096\tArt/hd/unit/units_orc_common_sprites.png\tunits\n"));
        // a picture the game did not get keeps no size
        assert!(text.contains("StbiLoad\t1\t0\t1\t4\t-\tC:\\Users\\me\\Saved Games\\Warcraft2Remastered\\w2r\\art\\slot3.png\tunits\n"));
        assert!(text.contains("SFileOpen\t1\t0\t0\t1\t-\tArt/hd/unit/units_orc_common_sprites.json\n"));
    }

    #[test]
    fn a_file_handed_over_is_marked_and_the_first_lines_say_so() {
        let mut r = Record::new();
        r.mark("s");
        let plain = r.ask(Routine::Open, b"Art/hd/HUD/BG_Orc.json", 1, true);
        r.answer(plain, true, None);
        assert!(r.text("0.3.0", |_| true).lines().nth(1).unwrap().starts_with("Nothing was changed"));
        let sheet = r.ask(Routine::Picture, b"Art/hd/unit/units_orc_common_sprites.png", 4, false);
        r.handed(sheet, true);
        r.answer(sheet, true, None);
        let other = r.ask(Routine::Open, b"Art/hd/unit/units_orc_common_masks.json", 1, true);
        r.handed(other, false);
        r.answer(other, true, None);
        assert_eq!(r.handed_over(), 2);
        let text = r.text("0.3.0", |_| true);
        assert!(text.lines().nth(1).unwrap().starts_with("2 files were handed over"), "{text}");
        assert!(text.lines().nth(2).unwrap().starts_with("3 requests, 3 lines"));
        assert!(text.contains("units_orc_common_sprites.png\tunits\thanded over 1 times\n"), "{text}");
        assert!(text.contains("units_orc_common_masks.json\thanded over 1 times, 1 not taken\n"));
        assert!(text.contains("SFileOpen\t1\t1\t0\t1\t-\tArt/hd/HUD/BG_Orc.json\n"));
    }

    #[test]
    fn paths_are_cut_and_what_is_not_text_is_hidden() {
        assert_eq!(path_text(b"Art\\a.png\0rest"), "Art\\a.png");
        assert_eq!(path_text(&[b'a', 0x09, b'b', 0xE9]), "a?b?");
        assert_eq!(path_text(&[b'x'; 1000]).len(), MOST_PATH);
        assert_eq!(path_text(b""), "");
    }

    #[test]
    fn the_text_has_one_line_a_file_and_marks_between() {
        let mut r = Record::new();
        r.mark("map init begins: map \"Maps\\W1 human01.pud\"");
        let a = r.ask(Routine::Open, b"Art\\bgs\\Forest\\Forest.vr4", 1, true);
        r.answer(a, true, None);
        let b = r.ask(Routine::Texture, b"Art\\hd\\bgs\\Forest.png", 0, false);
        r.answer(b, true, Some(1234));
        let c = r.ask(Routine::Texture, b"Art\\hd\\missing.png", 0, false);
        r.answer(c, false, Some(99));
        let text = r.text("0.2.0", |_| false);
        let lines: Vec<&str> = text.lines().collect();
        assert!(lines[0].contains("plugin 0.2.0"));
        assert!(lines[2].starts_with("3 requests, 3 lines; 0 left out"));
        assert_eq!(lines[4], "Answers first (worked out from the list below):");
        assert!(text.contains("\n== map init begins: map \"Maps\\W1 human01.pud\"\n"));
        assert!(text.contains("SFileOpen\t1\t1\t0\t1\t-\tArt\\bgs\\Forest\\Forest.vr4\n"));
        assert!(text.contains("TextureFileRead\t1\t1\t1\t-\t1234\tArt\\hd\\bgs\\Forest.png\n"));
        // a read that failed keeps no size
        assert!(text.contains("TextureFileRead\t1\t0\t1\t-\t-\tArt\\hd\\missing.png\n"));
    }
}
