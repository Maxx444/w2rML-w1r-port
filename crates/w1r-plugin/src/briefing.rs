//! Warcraft I's briefings (since 0.8.0): the place's name, the story and the goals of a mission.
//!
//! **None of these texts is in the plugin.** They are read, when they are to be shown, out of the
//! player's own Warcraft I Remastered (`x86\Data\strings\<language>.json`, by the names
//! `human_4_title`, `human_4_text`, `human_4_objectives_1`), in the language Warcraft II runs in.
//! Without Warcraft I on the computer there is no briefing and everything else works the same.
//!
//! They are shown in two places: over the map when a mission begins, until the player shuts it or
//! a minute is over, and on the plugin's card for the mission that is next. The loader has no
//! screen a plugin could put up before a match, so the game goes on while the briefing is read.

use crate::campaign::Mission;
use core::ffi::{c_char, c_void, CStr};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::{Duration, Instant};
use w2r_abi::*;
use w2r_formats::json::{self, Value};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Briefing {
    pub title: String,
    pub text: String,
    pub goals: Vec<String>,
}

type Strings = BTreeMap<String, String>;

/// The missions' texts, and the names of units and buttons, in one of Warcraft I's files of strings.
fn strings(bytes: &[u8]) -> Option<Strings> {
    let bytes = bytes.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(bytes);
    let value = json::parse(bytes).ok()?;
    let wanted = |key: &str| ["human_", "orc_", "unit_", "tooltip_", "global_back", "global_continue"].iter().any(|start| key.starts_with(start));
    Some(value.as_object()?.iter().filter(|(key, _)| wanted(key)).filter_map(|(key, value)| Some((key.clone(), clean(value.as_str()?)))).collect())
}

/// A text in one piece: line feeds and runs of blanks become one blank.
fn clean(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

impl Briefing {
    fn of(strings: &Strings, m: Mission) -> Option<Briefing> {
        let get = |what: &str| strings.get(&format!("{}_{}_{what}", m.side.key(), m.number)).filter(|text| !text.is_empty()).cloned();
        let goals = (1..=9).map_while(|n| get(&format!("objectives_{n}"))).collect();
        Some(Briefing { title: get("title")?, text: get("text")?, goals })
    }
}

/// The most a text may have where the loader takes it.
const MOST_BYTES: usize = 128;

/// Breaks a text into lines no wider than `width`, at blanks, and inside a word only where the
/// word alone is too wide or too long (some languages have no blanks).
pub fn wrap(text: &str, width: f32, measure: &dyn Fn(&str) -> f32) -> Vec<String> {
    let fits = |line: &str| line.len() <= MOST_BYTES && measure(line) <= width;
    let mut lines = Vec::new();
    let mut line = String::new();
    for word in text.split(' ').filter(|w| !w.is_empty()) {
        let longer = if line.is_empty() { word.to_string() } else { format!("{line} {word}") };
        if fits(&longer) {
            line = longer;
            continue;
        }
        if !line.is_empty() {
            lines.push(std::mem::take(&mut line));
        }
        for c in word.chars() {
            line.push(c);
            if !fits(&line) && line.chars().count() > 1 {
                line.pop();
                lines.push(std::mem::replace(&mut line, c.to_string()));
            }
        }
    }
    if !line.is_empty() {
        lines.push(line);
    }
    lines
}

// ---------------------------------------------------------------- where the texts are

fn registered(key: &str) -> Option<PathBuf> {
    #[link(name = "advapi32")]
    unsafe extern "system" {
        fn RegGetValueW(root: isize, key: *const u16, value: *const u16, flags: u32, kind: *mut u32, data: *mut c_void, size: *mut u32) -> i32;
    }
    const LOCAL_MACHINE: isize = 0x8000_0002_u32 as i32 as isize;
    const ONLY_TEXT: u32 = 2;
    let wide = |text: &str| text.encode_utf16().chain([0]).collect::<Vec<u16>>();
    let (key, value) = (wide(key), wide("InstallLocation"));
    let mut buffer = [0u16; 1024];
    let mut size = core::mem::size_of_val(&buffer) as u32;
    let answer = unsafe { RegGetValueW(LOCAL_MACHINE, key.as_ptr(), value.as_ptr(), ONLY_TEXT, core::ptr::null_mut(), buffer.as_mut_ptr().cast(), &mut size) };
    let end = buffer.iter().position(|c| *c == 0)?;
    (answer == 0 && end > 0).then(|| PathBuf::from(String::from_utf16_lossy(&buffer[..end])))
}

/// Warcraft I's `x86\Data` folder: where Windows says the game was installed, or the usual place.
pub fn w1_data() -> Option<PathBuf> {
    let uninstall = |view: &str| registered(&format!(r"SOFTWARE\{view}Microsoft\Windows\CurrentVersion\Uninstall\Warcraft I Remastered"));
    let usual = ["ProgramFiles(x86)", "ProgramFiles"].into_iter().filter_map(std::env::var_os).map(|p| PathBuf::from(p).join("Warcraft I Remastered"));
    uninstall("").into_iter().chain(uninstall(r"WOW6432Node\")).chain(usual).filter(|p| p.is_absolute()).map(|p| p.join("x86").join("Data")).find(|p| p.is_dir())
}

fn w1_strings() -> Option<PathBuf> {
    w1_data().map(|data| data.join("strings")).filter(|p| p.is_dir())
}

/// The game's own text for a name.
const LOOKUP: &str = "LookupLocalized";
/// A text that is another in each of Warcraft II's languages.
const TELLING: &CStr = c"generic_objectives";
const USUAL_LANGUAGE: &str = "enUS";

/// The language whose file of Warcraft II's has this text under the telling name.
fn language_of(w2_strings: &Path, says: &str) -> Option<String> {
    let name = TELLING.to_str().ok()?;
    std::fs::read_dir(w2_strings).ok()?.flatten().map(|e| e.path()).find_map(|path| {
        let language = path.file_stem()?.to_str()?.to_string();
        if language.len() != 4 || path.extension()? != "json" {
            return None;
        }
        let bytes = std::fs::read(&path).ok()?;
        let value = json::parse(bytes.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(&bytes)).ok()?;
        (value.get(name).and_then(Value::as_str) == Some(says)).then_some(language)
    })
}

/// The language the game runs in: what it says for one name is looked for in its own files.
fn language(h: &W2rHost) -> Option<String> {
    if !cfg!(target_arch = "x86") {
        return None;
    }
    let at = crate::address(h, LOOKUP)?;
    // the loader gives this name to `const char* (const char* key)`; the game's thread is the one here
    let lookup: unsafe extern "C" fn(*const c_char) -> *const c_char = unsafe { core::mem::transmute(at) };
    let says = unsafe { lookup(TELLING.as_ptr()) };
    if says.is_null() {
        return None;
    }
    let says = unsafe { CStr::from_ptr(says) }.to_str().ok()?;
    language_of(&std::env::current_exe().ok()?.parent()?.join("Data").join("Strings"), says)
}

/// Warcraft I's texts once they are read, or why there are none. Looked for once in a run.
static TEXTS: Mutex<Option<Result<Strings, &'static str>>> = Mutex::new(None);

/// A mission's briefing in English, without the game: for a test that draws the screens.
#[cfg(test)]
pub fn usual(m: Mission) -> Option<Briefing> {
    Briefing::of(&strings(&std::fs::read(w1_strings()?.join(format!("{USUAL_LANGUAGE}.json"))).ok()?)?, m)
}

/// Does something with Warcraft I's texts, or answers why there are none.
pub fn with_texts<T>(h: &W2rHost, work: impl FnOnce(&BTreeMap<String, String>) -> T) -> Result<T, &'static str> {
    let mut held = TEXTS.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    let texts = held.get_or_insert_with(|| {
        let folder = w1_strings().ok_or("The briefings need Warcraft I Remastered on this computer.")?;
        let read = |language: &str| strings(&std::fs::read(folder.join(format!("{language}.json"))).ok()?);
        language(h).and_then(|l| read(&l)).or_else(|| read(USUAL_LANGUAGE)).ok_or("Warcraft I's texts could not be read.")
    });
    texts.as_ref().map(work).map_err(|why| *why)
}

pub fn of(h: &W2rHost, m: Mission) -> Result<Briefing, &'static str> {
    with_texts(h, |texts| Briefing::of(texts, m))?.ok_or("Warcraft I has no briefing for this mission.")
}

// ---------------------------------------------------------------- over the map

/// How long a briefing stays that nobody shuts.
const STAYS: Duration = Duration::from_secs(60);
const ROW: f32 = 22.0;
const EDGE: f32 = 16.0;
/// Colours as the loader has them: red, green, blue, and how solid, from the lowest byte up.
const BACK: u32 = 0xE0_10_10_10;
const GOLD: u32 = 0xFF_40_D0_FF;
const GREY: u32 = 0xFF_B0_B0_B0;
const WHITE: u32 = 0xFF_FF_FF_FF;

struct Shown {
    briefing: Briefing,
    /// When it was first drawn.
    since: Option<Instant>,
    /// Broken into lines for a map view of this size.
    lines: Option<((f32, f32), Panel)>,
}

#[derive(Clone, Debug, PartialEq)]
struct Panel {
    width: f32,
    rows: Vec<(String, u32)>,
}

impl Panel {
    fn height(&self) -> f32 {
        self.rows.len() as f32 * ROW + 2.0 * EDGE
    }
}

/// The mission that is played, and whether the match counts for the campaign.
static MISSION: Mutex<Option<(Mission, bool)>> = Mutex::new(None);
static SHOWN: Mutex<Option<Shown>> = Mutex::new(None);
/// The keys that open and shut it, if the loader gave them.
static KEYS: Mutex<Option<&'static str>> = Mutex::new(None);

pub const HOTKEY: u32 = 1;
const COMBINATIONS: [&str; 2] = ["Alt+B", "Ctrl+Alt+B"];

fn lock<T>(what: &'static Mutex<T>) -> std::sync::MutexGuard<'static, T> {
    what.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
}

/// Asks the loader for the keys. The answer is for the log.
pub fn ask_for_keys(h: &W2rHost) -> String {
    let got = (h.struct_size >= W2R_HOST_HOTKEY_SIZE).then(|| COMBINATIONS.into_iter().find(|keys| unsafe { (h.hotkey_register)(h.token, crate::s(keys), HOTKEY) } == W2R_OK)).flatten();
    *lock(&KEYS) = got;
    match got {
        Some(keys) => format!("briefings: {keys} opens and shuts a mission's briefing"),
        None => "briefings: the loader gave no keys to shut one with, so they are on the plugin's card only".to_string(),
    }
}

/// A match begins, on this mission if it is one. `show`: put its briefing up. `counts`: for the campaign.
pub fn match_begins(h: &W2rHost, mission: Option<Mission>, show: bool, counts: bool) -> Option<String> {
    *lock(&MISSION) = mission.map(|m| (m, counts));
    *lock(&SHOWN) = None;
    // never without a way to shut it: the game goes on behind it
    let mission = mission.filter(|_| show && lock(&KEYS).is_some())?;
    Some(match open(h, mission, counts) {
        Ok(()) => format!("briefing: put up for {}", mission.name()),
        Err(why) => format!("briefing: none for {}: {why}", mission.name()),
    })
}

const DOES_NOT_COUNT: &str = "(Custom Scenario: this match does not change your campaign progress.)";

/// The briefing of a match that does not count, which says so first, also where there is no briefing.
fn not_counted(mission: Mission, briefing: Option<Briefing>) -> Briefing {
    let b = briefing.unwrap_or_else(|| Briefing { title: mission.name(), text: String::new(), goals: vec![] });
    Briefing { text: format!("{DOES_NOT_COUNT} {}", b.text).trim_end().to_string(), ..b }
}

fn open(h: &W2rHost, mission: Mission, counts: bool) -> Result<(), &'static str> {
    let briefing = of(h, mission);
    let briefing = if counts { briefing? } else { not_counted(mission, briefing.ok()) };
    *lock(&SHOWN) = Some(Shown { briefing, since: None, lines: None });
    Ok(())
}

/// The keys were pressed.
pub fn turn(h: &W2rHost) {
    if lock(&SHOWN).take().is_none() {
        let played = *lock(&MISSION);
        if let Some((mission, counts)) = played {
            let _ = open(h, mission, counts);
        }
    }
}

pub fn match_ends() {
    *lock(&MISSION) = None;
    *lock(&SHOWN) = None;
}

/// The briefing for a map view of this size: as narrow as reads well, wider where it would not fit.
fn panel(b: &Briefing, view: (f32, f32), hint: &str, measure: &dyn Fn(&str) -> f32) -> Panel {
    let most = (view.0 - 2.0 * EDGE).max(160.0);
    let made = |width: f32| {
        let mut rows = vec![];
        let mut add = |text: &str, colour| rows.extend(wrap(text, width - 2.0 * EDGE, measure).into_iter().map(|line| (line, colour)));
        add(&b.title, GOLD);
        // near the top, so that it is there even where the end does not fit
        add(hint, GREY);
        add(&b.text, WHITE);
        b.goals.iter().for_each(|goal| add(goal, GOLD));
        Panel { width, rows }
    };
    let narrow = made(most.min(620.0));
    if narrow.height() <= view.1 - 2.0 * EDGE { narrow } else { made(most) }
}

/// Draws it, if one is up. Called for every frame of a match.
pub fn draw(o: &W2rOverlay) {
    if o.struct_size < W2R_OVERLAY_V1_SIZE {
        return;
    }
    let mut held = lock(&SHOWN);
    if held.as_ref().is_some_and(|shown| shown.since.is_some_and(|since| since.elapsed() > STAYS)) {
        *held = None;
    }
    let Some(shown) = held.as_mut() else { return };
    shown.since.get_or_insert_with(Instant::now);
    let size = (o.view.w, o.view.h);
    if shown.lines.as_ref().is_none_or(|(of, _)| *of != size) {
        let hint = lock(&KEYS).map(|keys| format!("({keys} shuts this and opens it again)")).unwrap_or_default();
        let measure = |text: &str| unsafe { (o.measure)(o.ctx, crate::s(text), 0) };
        shown.lines = Some((size, panel(&shown.briefing, size, &hint, &measure)));
    }
    let Some((_, panel)) = &shown.lines else { return };
    let height = panel.height().min(o.view.h);
    let (x, y) = (o.view.x + (o.view.w - panel.width) / 2.0, o.view.y + (o.view.h - height) / 2.0);
    let back = W2rRect { x, y, w: panel.width, h: height };
    unsafe {
        (o.fill)(o.ctx, &back, BACK, 6.0);
        (o.outline)(o.ctx, &back, GOLD, 2.0);
    }
    for (n, (text, colour)) in panel.rows.iter().enumerate() {
        let row = W2rRect { x: x + EDGE, y: y + EDGE + n as f32 * ROW, w: panel.width - 2.0 * EDGE, h: ROW };
        if row.y + ROW <= y + height {
            unsafe { (o.label)(o.ctx, &row, crate::s(text), W2R_ALIGN_LEFT, *colour) };
        }
    }
}

// ---------------------------------------------------------------- on the card

/// The briefing in rows for the plugin's card, which cannot measure: so many letters a row, and
/// letters that are twice as wide count twice.
pub fn card_rows(b: &Briefing) -> Vec<String> {
    let measure = |text: &str| text.chars().map(|c| if c as u32 >= 0x1100 { 2.0 } else { 1.0 }).sum();
    [&b.title, &b.text].into_iter().chain(&b.goals).flat_map(|text| wrap(text, 76.0, &measure)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::campaign::{MISSIONS, SIDES};

    fn letters(text: &str) -> f32 {
        text.chars().count() as f32
    }

    #[test]
    fn a_missions_texts_are_found_by_their_names() {
        let file = "\u{feff}{\"human_1_title\":\"A place\",\"human_1_text\":\"Two\\n lines\",\"human_1_objectives_1\":\"-One\",\"human_1_objectives_2\":\"-Two\",\"orc_1_title\":\"Only a title\",\"menu\":\"x\"}";
        let strings = strings(file.as_bytes()).unwrap();
        let first = Mission::of_map("W1 human01.pud").unwrap();
        assert_eq!(Briefing::of(&strings, first), Some(Briefing { title: "A place".into(), text: "Two lines".into(), goals: vec!["-One".into(), "-Two".into()] }));
        assert_eq!(Briefing::of(&strings, Mission::of_map("W1 orc01.pud").unwrap()), None);
        assert!(super::strings(b"no json").is_none() && !strings.contains_key("menu"));
    }

    #[test]
    fn lines_break_at_blanks_and_long_words_anywhere() {
        assert_eq!(wrap("one two three", 7.0, &letters), ["one two", "three"]);
        assert_eq!(wrap("abcdefgh ij", 3.0, &letters), ["abc", "def", "gh", "ij"]);
        assert_eq!(wrap("", 5.0, &letters), Vec::<String>::new());
        // no letter is ever cut in two, and no line is longer than the loader takes
        let wide = "\u{6218}".repeat(100);
        let lines = wrap(&wide, 1000.0, &letters);
        assert!(lines.iter().all(|l| l.len() <= MOST_BYTES) && lines.concat() == wide);
        // narrower than a letter: one letter a line, and it ends
        assert_eq!(wrap("ab", 0.5, &letters), ["a", "b"]);
    }

    #[test]
    fn the_panel_gets_wider_where_it_would_be_too_tall() {
        let b = Briefing { title: "Place".into(), text: "word ".repeat(150), goals: vec!["-Goal".into()] };
        let measure = |text: &str| letters(text) * 8.0;
        let tall = panel(&b, (1200.0, 900.0), "[Alt+B]", &measure);
        assert_eq!((tall.width, tall.rows[0].0.as_str(), tall.rows[1].0.as_str()), (620.0, "Place", "[Alt+B]"));
        let low = panel(&b, (1200.0, 300.0), "[Alt+B]", &measure);
        assert!(low.width > tall.width && low.rows.len() < tall.rows.len());
    }

    /// The player's own Warcraft I: every mission in every language. No text is printed.
    #[test]
    #[ignore = "needs Warcraft I Remastered on this computer"]
    fn the_real_briefings_are_all_there() {
        let registered = registered(r"SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall\Warcraft I Remastered");
        assert!(registered.is_some_and(|p| p.join("x86").is_dir()), "Windows says where Warcraft I is");
        let folder = w1_strings().expect("Warcraft I Remastered is installed");
        let mut languages = 0;
        for path in std::fs::read_dir(folder).unwrap().map(|e| e.unwrap().path()).filter(|p| p.file_stem().unwrap().len() == 4) {
            let strings = strings(&std::fs::read(&path).unwrap()).unwrap_or_else(|| panic!("{path:?}"));
            for m in SIDES.into_iter().flat_map(|side| (1..=MISSIONS).map(move |number| Mission { side, number })) {
                let b = Briefing::of(&strings, m).unwrap_or_else(|| panic!("{path:?} {}", m.name()));
                assert!(!b.goals.is_empty() && card_rows(&b).iter().all(|row| (1..=MOST_BYTES).contains(&row.len())), "{path:?} {}", m.name());
                // the smallest view the game has, with letters of 8
                let p = panel(&b, (640.0, 400.0), "[Alt+B]", &|text: &str| letters(text) * 8.0);
                assert!(p.height() <= 400.0, "{path:?} {}: {} rows", m.name(), p.rows.len());
            }
            languages += 1;
        }
        println!("{languages} languages");
        assert!(languages >= 1);
        if let Some(w2) = std::env::var_os("W2R_STRINGS").map(PathBuf::from) {
            for path in std::fs::read_dir(&w2).unwrap().map(|e| e.unwrap().path()).filter(|p| p.file_stem().unwrap().len() == 4) {
                let bytes = std::fs::read(&path).unwrap();
                let value = json::parse(bytes.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(&bytes)).unwrap();
                let says = value.get("generic_objectives").unwrap().as_str().unwrap();
                assert_eq!(language_of(&w2, says).as_deref(), path.file_stem().unwrap().to_str());
            }
        }
    }
}
