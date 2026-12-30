//! Warcraft I's campaigns in the main menu (since 0.11.0).
//!
//! Main Menu > Campaign first asks which game's: Warcraft II's opens the game's own screen,
//! untouched, and Warcraft I's opens the port's: the side, its twelve missions with the campaign's
//! lock (`campaign.rs`), and the mission's briefing with Start.
//!
//! **How.** The game draws its menus anew for every frame, each in a window it begins by name.
//! The hook on `BeginNamedWindow` lets the game begin the window of its campaign screen
//! (`campaign_select`), puts the port's own buttons in with the game's own routines, and then
//! tells the game the window needs nothing more. So the game's buttons are not drawn, its window
//! is ended as always, and nothing of it is changed. For Warcraft II's campaigns the hook only
//! passes on.
//!
//! **Starting a mission** goes the way a player goes: to the screen for custom scenarios, which
//! sets up a single player match; there the map is chosen as a click in the list does; and the
//! game's own routine for that screen's Start button is run with the button said to be pressed (the
//! hook on `DrawMenuButton`). The screen is seen for a frame. The match is the same as one
//! started there by hand, so Warcraft II's campaigns and their progress have no part in it.
//!
//! The routine for Start has no name with the loader. It is used only at the place it has in the
//! known builds, and only if what is there is that routine (`start_routine`).

use crate::campaign::{Mission, Progress, Side, Standing};

/// Which of the port's screens is up in place of the game's campaign screen.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Screen {
    /// Warcraft I or Warcraft II.
    Games,
    /// Warcraft II's: the game's own screen.
    Theirs,
    Sides,
    Missions(Side),
    Briefing(Mission),
}

/// What a button does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Press {
    To(Screen),
    /// Back to the main menu.
    Leave,
    Start(Mission),
}

/// A place on a screen, in the game's own measure: 2160 high, whatever the display has.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Place {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Text {
    /// The game's own words, in its language, by the name it has for them.
    Game(&'static str),
    Own(String),
}

#[derive(Clone, Debug, PartialEq)]
pub enum Part {
    Title(Place, String),
    /// A text over several lines.
    Story(Place, String),
    /// Greyed where there is nothing to press for.
    Button(Place, Text, Option<Press>),
}

const HIGH: f32 = 120.0;
const BUTTON: f32 = 680.0;

/// A screen's parts for a window of this width. `briefing`: the title, and the story and goals, of
/// the mission whose briefing it is. `trouble`: why no mission can be started, if so.
pub fn parts(screen: Screen, wide: f32, progress: &Progress, briefing: Option<&(String, Vec<String>)>, trouble: Option<&str>) -> Vec<Part> {
    let middle = wide / 2.0;
    let at = |x: f32, y: f32, w: f32| Place { x, y, w, h: HIGH };
    let title = |text: &str| Part::Title(at(middle - 1200.0, 330.0, 2400.0), text.to_string());
    let back = |press| Part::Button(at(middle - 400.0, 1940.0, 800.0), Text::Game("common_previous"), Some(press));
    let pair = |left: Text, l: Press, right: Text, r: Press| [Part::Button(at(middle - 60.0 - BUTTON, 1000.0, BUTTON), left, Some(l)), Part::Button(at(middle + 60.0, 1000.0, BUTTON), right, Some(r))];
    let mut parts = Vec::new();
    match screen {
        Screen::Theirs => {}
        Screen::Games => {
            parts.extend(pair(Text::Own("Warcraft I".into()), Press::To(Screen::Sides), Text::Own("Warcraft II".into()), Press::To(Screen::Theirs)));
            parts.push(back(Press::Leave));
        }
        Screen::Sides => {
            parts.push(title("Warcraft I"));
            parts.extend(pair(Text::Game("orc_campaign"), Press::To(Screen::Missions(Side::Orc)), Text::Game("human_campaign"), Press::To(Screen::Missions(Side::Human))));
            parts.push(back(Press::To(Screen::Games)));
        }
        Screen::Missions(side) => {
            parts.push(title(&format!("Warcraft I: {} campaign, {} of {} won", side.name(), progress.won(side), crate::campaign::MISSIONS)));
            for number in 1..=crate::campaign::MISSIONS {
                let mission = Mission { side, number };
                let (row, column) = ((number - 1) % 6, (number - 1) / 6);
                let place = at(middle + if column == 0 { -60.0 - 900.0 } else { 60.0 }, 620.0 + 190.0 * row as f32, 900.0);
                let (what, press) = match progress.standing(mission) {
                    Standing::Won => ("won", Some(Press::To(Screen::Briefing(mission)))),
                    Standing::Next => ("next", Some(Press::To(Screen::Briefing(mission)))),
                    Standing::Locked => ("locked", None),
                };
                parts.push(Part::Button(place, Text::Own(format!("Mission {number}: {what}")), press));
            }
            parts.push(back(Press::To(Screen::Sides)));
        }
        Screen::Briefing(mission) => {
            let name = mission.name();
            let (heading, story) = match briefing {
                Some((place, story)) => (format!("{name}: {place}"), story.clone()),
                None => (name, vec!["The briefings need Warcraft I Remastered on this computer.".to_string()]),
            };
            parts.push(title(&heading));
            let mut y = 520.0;
            for (n, text) in story.into_iter().enumerate() {
                // the story first, then a goal or two
                let h = if n == 0 { 820.0 } else { 150.0 };
                parts.push(Part::Story(Place { x: middle - 1200.0, y, w: 2400.0, h }, text));
                y += h;
            }
            if let Some(why) = trouble {
                parts.push(Part::Story(Place { x: middle - 1200.0, y: 1640.0, w: 2400.0, h: 120.0 }, why.to_string()));
            }
            parts.push(Part::Button(at(middle - 400.0, 1780.0, 800.0), Text::Game("customscenario_start"), trouble.is_none().then_some(Press::Start(mission))));
            parts.push(back(Press::To(Screen::Missions(mission.side))));
        }
    }
    parts
}

#[cfg(target_arch = "x86")]
pub use game::{ends, set, started_here};

#[cfg(not(target_arch = "x86"))]
pub fn set(_h: &w2r_abi::W2rHost, _wanted: bool) -> Option<Result<String, String>> {
    None
}
#[cfg(not(target_arch = "x86"))]
pub fn ends(_h: &w2r_abi::W2rHost) {}
#[cfg(not(target_arch = "x86"))]
pub fn started_here(_mission: Option<Mission>) -> bool {
    false
}

#[cfg(target_arch = "x86")]
mod game {
    use super::*;
    use core::ffi::{c_char, c_void, CStr};
    use core::sync::atomic::{AtomicBool, AtomicPtr, Ordering};
    use std::ffi::CString;
    use std::path::PathBuf;
    use std::sync::Mutex;
    use w2r_abi::*;

    type BeginFn = unsafe extern "C" fn(*mut c_void, *const c_char, f32, f32, f32, f32, u32) -> i32;
    /// The answer is a C bool: only its low byte counts.
    type ButtonFn = unsafe extern "C" fn(*mut c_void, *const c_char) -> u32;
    type LabelFn = unsafe extern "C" fn(*mut c_void, *const c_char, i32);
    type StoryFn = unsafe extern "C" fn(*mut c_void, *const c_char, u32);
    type SpaceFn = unsafe extern "C" fn(*mut c_void, i32, f32, i32);
    type PlaceFn = unsafe extern "C" fn(*mut c_void, f32, f32, f32, f32);
    type ContextFn = unsafe extern "C" fn(*mut c_void);
    type WordsFn = unsafe extern "C" fn(*const c_char) -> *const c_char;
    type StateFn = unsafe extern "C" fn(i32);
    type CheckMapFn = unsafe extern "C" fn(*const c_char) -> u32;
    /// The Start button's routine: an object whose second word says where to note the press.
    type StartFn = unsafe extern "thiscall" fn(*const StartButton);

    #[repr(C)]
    struct StartButton {
        unused: usize,
        pressed: *mut u8,
    }

    /// The game's routines and places the screens need, by the loader's names for them.
    #[derive(Clone, Copy)]
    struct Game {
        label: LabelFn,
        story: StoryFn,
        space_begin: SpaceFn,
        space_end: ContextFn,
        place: PlaceFn,
        grey_begin: ContextFn,
        grey_end: ContextFn,
        end_window: ContextFn,
        words: WordsFn,
        to_state: StateFn,
        check_map: CheckMapFn,
        button: ButtonFn,
        start: StartFn,
        setup: *mut u8,
        map_path: *mut u8,
        map_id: *mut u16,
    }
    // plain addresses in the game's program, used on its main thread only
    unsafe impl Send for Game {}

    const STATE_MENU: i32 = 4;
    const STATE_CUSTOM: i32 = 0x14;
    /// Where the Start button's routine is, from the beginning of the program.
    const START_AT: [usize; 2] = [0x0012_94F0, 0x0012_90B0];
    const START_WORDS: &CStr = c"customscenario_start";

    /// Of the setup of a match (`PendingGameSetup`), what choosing a map clears, and what is set.
    const SETUP_CLEARED: usize = 0xEC;
    const SETUP_NAME: usize = 0x10;
    const SETUP_NAME_ROOM: usize = 0xDC;
    /// The setup screen's choices as bits: none of them is "as the map has it" for all.
    const SETUP_OPTIONS: usize = 0x08;
    const SETUP_OPPONENTS: usize = 0xEC;
    const SETUP_RACE: usize = 0xF0;
    const RACE_OF_THE_MAP: u8 = 2;
    const MAP_PATH_ROOM: usize = 0x104;

    /// The colour of the text a label is drawn in, in the game's drawing context.
    const TEXT_COLOUR: usize = 0x20C;
    const INK: u32 = 0xFF_08_10_18;
    const CENTRED: i32 = 0x12;

    static NEXT_BEGIN: AtomicPtr<c_void> = AtomicPtr::new(core::ptr::null_mut());
    static NEXT_BUTTON: AtomicPtr<c_void> = AtomicPtr::new(core::ptr::null_mut());
    /// The Start button is to be found pressed: only while `launch` runs its routine.
    static PRESSED: AtomicBool = AtomicBool::new(false);
    static HOOKS: Mutex<Vec<W2rHandle>> = Mutex::new(Vec::new());
    static GAME: Mutex<Option<Game>> = Mutex::new(None);
    static MENU: Mutex<Menu> = Mutex::new(Menu { screen: Screen::Games, shown: None, pending: None, started: None });

    struct Menu {
        screen: Screen,
        /// The screen that is up, made once: the window's width and its parts.
        shown: Option<(Screen, f32, Vec<Part>)>,
        /// The mission to start, and whether the screen for custom scenarios has been up a frame.
        pending: Option<(Mission, bool)>,
        /// The mission started from here last, until its match has begun.
        started: Option<Mission>,
    }

    fn lock<T>(what: &'static Mutex<T>) -> std::sync::MutexGuard<'static, T> {
        what.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    fn say(text: &str) {
        crate::journal::note(crate::journal::Area::Plugin, text);
    }

    /// The Start button's routine, if one of the known places has it: it begins by asking for the
    /// button's words.
    fn start_routine() -> Option<usize> {
        let begins = crate::reads::game_begins();
        START_AT.into_iter().map(|at| begins + at).find(|at| {
            // push esi; push <words>; mov esi, ecx; call
            let Some(code) = crate::read_at(*at, 9) else { return false };
            let words = u32::from_le_bytes([code[2], code[3], code[4], code[5]]) as usize;
            let wanted = START_WORDS.to_bytes_with_nul();
            code[..2] == [0x56, 0x68] && code[6..] == [0x8B, 0xF1, 0xE8] && crate::read_at(words, wanted.len()).as_deref() == Some(wanted)
        })
    }

    fn find(h: &W2rHost) -> Result<Game, String> {
        let at = |name: &str| crate::address(h, name).ok_or_else(|| format!("the loader has no {name}"));
        let start = start_routine().ok_or("the Start button's routine is not where this version knows it")?;
        // each by the shape the loader gives for the name; the last was checked just now
        unsafe {
            Ok(Game {
                label: core::mem::transmute::<usize, LabelFn>(at("DrawLabel")?),
                story: core::mem::transmute::<usize, StoryFn>(at("DrawWrappedLabel")?),
                space_begin: core::mem::transmute::<usize, SpaceFn>(at("LayoutSpaceBegin")?),
                space_end: core::mem::transmute::<usize, ContextFn>(at("LayoutSpaceEnd")?),
                place: core::mem::transmute::<usize, PlaceFn>(at("OverrideNextRect")?),
                grey_begin: core::mem::transmute::<usize, ContextFn>(at("DisableBegin")?),
                grey_end: core::mem::transmute::<usize, ContextFn>(at("DisableEnd")?),
                end_window: core::mem::transmute::<usize, ContextFn>(at("EndCurrentWindow")?),
                words: core::mem::transmute::<usize, WordsFn>(at("LookupLocalized")?),
                to_state: core::mem::transmute::<usize, StateFn>(at("TransitionGameState")?),
                check_map: core::mem::transmute::<usize, CheckMapFn>(at("ValidateMapFile")?),
                button: core::mem::transmute::<usize, ButtonFn>(at("DrawMenuButton")?),
                start: core::mem::transmute::<usize, StartFn>(start),
                setup: at("PendingGameSetup")? as *mut u8,
                map_path: at("SelectedMapPath")? as *mut u8,
                map_id: at("SelectedMapId")? as *mut u16,
            })
        }
    }

    /// Puts the screens in or takes them out. The answer is for the log; nothing where nothing changed.
    pub fn set(h: &W2rHost, wanted: bool) -> Option<Result<String, String>> {
        if !wanted {
            return (!lock(&HOOKS).is_empty()).then(|| {
                ends(h);
                Ok("menu: Main Menu > Campaign is the game's own again".to_string())
            });
        }
        if !lock(&HOOKS).is_empty() {
            return None;
        }
        let trouble = |why: String| Some(Err(format!("menu: Main Menu > Campaign stays the game's own: {why}")));
        let game = match find(h) {
            Ok(game) => game,
            Err(why) => return trouble(why),
        };
        *lock(&GAME) = Some(game);
        let hooks: [(&str, *mut c_void, &AtomicPtr<c_void>); 2] =
            [("DrawMenuButton", button_hook as ButtonFn as *mut c_void, &NEXT_BUTTON), ("BeginNamedWindow", begin_hook as BeginFn as *mut c_void, &NEXT_BEGIN)];
        for (name, detour, next) in hooks {
            match crate::reads::hook(h, name, detour, next) {
                Ok(handle) => lock(&HOOKS).push(handle),
                Err(why) => {
                    ends(h);
                    return trouble(format!("could not hook {name}: {why}"));
                }
            }
        }
        Some(Ok("menu: Main Menu > Campaign asks for Warcraft I or Warcraft II".to_string()))
    }

    /// Takes the hooks out.
    pub fn ends(h: &W2rHost) {
        for handle in lock(&HOOKS).drain(..).rev() {
            unsafe { (h.hook_remove)(h.token, handle) };
        }
        *lock(&GAME) = None;
        *lock(&MENU) = Menu { screen: Screen::Games, shown: None, pending: None, started: None };
    }

    /// Whether the match that begins on this mission was started here, where its briefing was read.
    pub fn started_here(mission: Option<Mission>) -> bool {
        let started = lock(&MENU).started.take();
        started.is_some() && started == mission
    }

    /// The map's file: in the game's folder of maps, or in a folder in it.
    fn map_file(mission: Mission) -> Result<PathBuf, String> {
        let name = format!("{}.pud", mission.map());
        let maps = crate::game_folder().ok_or("the game's folder could not be found")?.join("Maps");
        let folders = std::fs::read_dir(&maps).map_err(|_| "the game's folder of maps could not be read")?;
        let mut found: Vec<PathBuf> = folders.flatten().map(|entry| entry.path().join(&name)).chain([maps.join(&name)]).filter(|file| file.is_file()).collect();
        // the same one every time, should there be two
        found.sort();
        found.into_iter().next().ok_or(format!("The map \"{}\" is not in the game's Maps folder.", mission.map()))
    }

    /// A map's path as the game can take it.
    fn map_path(mission: Mission) -> Result<CString, String> {
        let file = map_file(mission)?;
        let path = file.to_str().filter(|path| path.len() < MAP_PATH_ROOM).ok_or("The path to the map is too long.")?;
        CString::new(path).map_err(|_| "The path to the map cannot be used.".to_string())
    }

    unsafe extern "C" fn button_hook(context: *mut c_void, text: *const c_char) -> u32 {
        if PRESSED.load(Ordering::Acquire) {
            return 1;
        }
        let next = NEXT_BUTTON.load(Ordering::Acquire);
        if next.is_null() {
            return 0;
        }
        unsafe { core::mem::transmute::<*mut c_void, ButtonFn>(next)(context, text) }
    }

    unsafe extern "C" fn begin_hook(context: *mut c_void, name: *const c_char, x: f32, y: f32, w: f32, h: f32, flags: u32) -> i32 {
        let next = NEXT_BEGIN.load(Ordering::Acquire);
        if next.is_null() {
            return 0;
        }
        let answer = unsafe { core::mem::transmute::<*mut c_void, BeginFn>(next)(context, name, x, y, w, h, flags) };
        if name.is_null() {
            return answer;
        }
        let ours = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match unsafe { CStr::from_ptr(name) }.to_bytes() {
            b"main_menu" => {
                let mut menu = lock(&MENU);
                (menu.screen, menu.shown, menu.pending) = (Screen::Games, None, None);
                false
            }
            b"campaign_select" if answer != 0 => campaign_window(context, w),
            b"custom_scenario" if answer != 0 => custom_window(context),
            _ => false,
        }));
        // told that the window is not to be filled, the game goes on to end it
        if ours.unwrap_or(false) { 0 } else { answer }
    }

    /// The game's campaign screen has begun its window: fills it, unless Warcraft II's is wanted.
    fn campaign_window(context: *mut c_void, wide: f32) -> bool {
        let Some(game) = *lock(&GAME) else { return false };
        let screen = lock(&MENU).screen;
        if screen == Screen::Theirs {
            return false;
        }
        // taken out while it is drawn: the game's routines may come back to the hooks
        let kept = lock(&MENU).shown.take().filter(|(of, at, _)| *of == screen && *at == wide);
        let (_, _, parts) = kept.unwrap_or_else(|| (screen, wide, make(screen, wide)));
        let press = unsafe { draw(&game, context, &parts) };
        lock(&MENU).shown = Some((screen, wide, parts));
        match press {
            None => {}
            Some(Press::To(to)) => lock(&MENU).screen = to,
            Some(Press::Leave) => unsafe { (game.to_state)(STATE_MENU) },
            Some(Press::Start(mission)) => {
                say(&format!("menu: {} is started", mission.name()));
                lock(&MENU).pending = Some((mission, false));
                unsafe { (game.to_state)(STATE_CUSTOM) };
            }
        }
        true
    }

    fn make(screen: Screen, wide: f32) -> Vec<Part> {
        let progress = crate::campaign::progress();
        let mission = if let Screen::Briefing(mission) = screen { Some(mission) } else { None };
        let briefing = mission.zip(crate::host()).and_then(|(mission, h)| crate::briefing::of(h, mission).ok());
        let briefing = briefing.map(|b| (b.title, [vec![b.text], b.goals].concat()));
        let trouble = mission.and_then(|mission| map_path(mission).err()).or_else(|| progress.as_ref().err().cloned());
        parts(screen, wide, &progress.unwrap_or_default(), briefing.as_ref(), trouble.as_deref())
    }

    /// Draws the parts with the game's routines. Answers with the button that was pressed.
    ///
    /// # Safety
    ///
    /// On the game's main thread, in a window that has been begun and holds nothing yet.
    unsafe fn draw(game: &Game, context: *mut c_void, parts: &[Part]) -> Option<Press> {
        let text = |text: &str| CString::new(text.replace('\0', " ")).unwrap_or_default();
        let place = |p: &Place| unsafe { (game.place)(context, p.x, p.y, p.w, p.h) };
        let mut pressed = None;
        unsafe {
            (game.space_begin)(context, 1, 0.0, 1000);
            for part in parts {
                match part {
                    Part::Title(at, words) => {
                        let colour = context.cast::<u8>().add(TEXT_COLOUR).cast::<u32>();
                        let before = colour.read_unaligned();
                        colour.write_unaligned(INK);
                        place(at);
                        (game.label)(context, text(words).as_ptr(), CENTRED);
                        colour.write_unaligned(before);
                    }
                    Part::Story(at, words) => {
                        place(at);
                        (game.story)(context, text(words).as_ptr(), INK);
                    }
                    Part::Button(at, words, press) => {
                        let words = match words {
                            Text::Own(words) => text(words),
                            Text::Game(name) => {
                                let words = (game.words)(text(name).as_ptr());
                                if words.is_null() { text(name) } else { CStr::from_ptr(words).to_owned() }
                            }
                        };
                        if press.is_none() {
                            (game.grey_begin)(context);
                        }
                        place(at);
                        let now = (game.button)(context, words.as_ptr()) & 0xFF != 0;
                        if press.is_none() {
                            (game.grey_end)(context);
                        }
                        if now && pressed.is_none() {
                            pressed = *press;
                        }
                    }
                }
            }
            (game.space_end)(context);
        }
        pressed
    }

    /// The screen for custom scenarios has begun its window. With a mission to start it is left
    /// alone for one frame, in which the game sets it up, and in the next the mission is started.
    fn custom_window(context: *mut c_void) -> bool {
        let mission = {
            let mut menu = lock(&MENU);
            match menu.pending {
                None => return false,
                Some((mission, false)) => {
                    menu.pending = Some((mission, true));
                    return false;
                }
                Some((mission, true)) => {
                    menu.pending = None;
                    mission
                }
            }
        };
        let Some(game) = *lock(&GAME) else { return false };
        match map_path(mission).and_then(|path| unsafe { launch(&game, mission, &path) }) {
            Ok(()) => {
                lock(&MENU).started = Some(mission);
                // told the window is empty, this screen of the game's does not end it
                unsafe { (game.end_window)(context) };
                true
            }
            Err(why) => {
                say(&format!("menu: {} could not be started: {why}", mission.name()));
                false
            }
        }
    }

    /// Chooses the map as a click in the game's list does, and presses Start.
    ///
    /// # Safety
    ///
    /// On the game's main thread, on the screen for custom scenarios after its first frame.
    unsafe fn launch(game: &Game, mission: Mission, path: &CStr) -> Result<(), String> {
        unsafe {
            if (game.check_map)(path.as_ptr()) & 0xFF == 0 {
                return Err("the game does not take the map".to_string());
            }
            core::ptr::write_bytes(game.setup, 0, SETUP_CLEARED);
            game.map_id.write_unaligned(0);
            put(game.map_path, MAP_PATH_ROOM, path.to_bytes());
            game.setup.write(1);
            put(game.setup.add(SETUP_NAME), SETUP_NAME_ROOM, mission.map().as_bytes());
            let mut noted = 0u8;
            PRESSED.store(true, Ordering::Release);
            (game.start)(&StartButton { unused: 0, pressed: &mut noted });
            PRESSED.store(false, Ordering::Release);
            if noted == 0 {
                return Err("the game's Start did nothing".to_string());
            }
            // that took over whatever was last chosen on that screen: here all is as the map has it
            game.setup.add(SETUP_OPTIONS).cast::<u32>().write_unaligned(0);
            game.setup.add(SETUP_OPPONENTS).write(0);
            game.setup.add(SETUP_RACE).write(RACE_OF_THE_MAP);
        }
        Ok(())
    }

    /// Writes a text and its end; it fits, or is cut.
    unsafe fn put(to: *mut u8, room: usize, text: &[u8]) {
        let length = text.len().min(room - 1);
        unsafe {
            core::ptr::copy_nonoverlapping(text.as_ptr(), to, length);
            to.add(length).write(0);
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        static MATCH: Mutex<[u8; 0x100]> = Mutex::new([0xAA; 0x100]);

        unsafe extern "C" fn yes(_: *const c_char) -> u32 {
            0xFFFF_FF01
        }
        unsafe extern "C" fn no(_: *const c_char) -> u32 {
            0xFFFF_FF00
        }
        unsafe extern "C" fn nothing(_: *mut c_void) {}
        unsafe extern "C" fn label(_: *mut c_void, _: *const c_char, _: i32) {}
        unsafe extern "C" fn story(_: *mut c_void, _: *const c_char, _: u32) {}
        unsafe extern "C" fn space(_: *mut c_void, _: i32, _: f32, _: i32) {}
        unsafe extern "C" fn place(_: *mut c_void, _: f32, _: f32, _: f32, _: f32) {}
        unsafe extern "C" fn words(name: *const c_char) -> *const c_char {
            name
        }
        unsafe extern "C" fn state(_: i32) {}
        /// As the game's: asks the button, and only then notes the press.
        unsafe extern "thiscall" fn start(it: *const StartButton) {
            if unsafe { button_hook(core::ptr::null_mut(), c"Start".as_ptr()) } & 0xFF != 0 {
                unsafe { *(*it).pressed = 1 };
            }
        }

        #[test]
        fn a_mission_is_set_up_as_the_map_has_it() {
            let mut setup = MATCH.lock().unwrap();
            let (mut path, mut id) = ([0xAAu8; MAP_PATH_ROOM], 7u16);
            let mut game = Game {
                label,
                story,
                space_begin: space,
                space_end: nothing,
                place,
                grey_begin: nothing,
                grey_end: nothing,
                end_window: nothing,
                words,
                to_state: state,
                check_map: no,
                button: button_hook,
                start,
                setup: setup.as_mut_ptr(),
                map_path: path.as_mut_ptr(),
                map_id: &mut id,
            };
            let mission = Mission { side: Side::Orc, number: 3 };
            assert!(unsafe { launch(&game, mission, c"C:\\Maps\\W1 orc03.pud") }.is_err());
            assert_eq!((setup[0], id), (0xAA, 7), "a map the game refuses changes nothing");
            game.check_map = yes;
            assert_eq!(unsafe { launch(&game, mission, c"C:\\Maps\\W1 orc03.pud") }, Ok(()));
            assert!(!PRESSED.load(Ordering::Acquire));
            assert_eq!((id, &path[..22]), (0, &b"C:\\Maps\\W1 orc03.pud\0\xAA"[..]));
            assert_eq!((setup[0], &setup[0x10..0x1A]), (1, &b"W1 orc03\0\0"[..]));
            assert_eq!((&setup[8..12], setup[0xEC], setup[0xF0], setup[0xED]), (&[0; 4][..], 0, 2, 0xAA));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::goals::Verdict;

    const WIDE: f32 = 3840.0;

    fn buttons(parts: &[Part]) -> Vec<(Text, Option<Press>)> {
        parts.iter().filter_map(|part| if let Part::Button(_, text, press) = part { Some((text.clone(), *press)) } else { None }).collect()
    }

    fn story() -> (String, Vec<String>) {
        ("A place".into(), vec!["What happened.".into(), "-A goal".into(), "-Another".into()])
    }

    #[test]
    fn every_screen_leads_on_and_back() {
        let p = Progress::default();
        let of = |screen| buttons(&parts(screen, WIDE, &p, Some(&story()), None)).into_iter().filter_map(|(_, press)| press).collect::<Vec<_>>();
        assert_eq!(of(Screen::Games), [Press::To(Screen::Sides), Press::To(Screen::Theirs), Press::Leave]);
        assert_eq!(of(Screen::Sides), [Press::To(Screen::Missions(Side::Orc)), Press::To(Screen::Missions(Side::Human)), Press::To(Screen::Games)]);
        let first = Mission { side: Side::Human, number: 1 };
        assert_eq!(of(Screen::Missions(Side::Human)), [Press::To(Screen::Briefing(first)), Press::To(Screen::Sides)]);
        assert_eq!(of(Screen::Briefing(first)), [Press::Start(first), Press::To(Screen::Missions(Side::Human))]);
        assert!(parts(Screen::Theirs, WIDE, &p, None, None).is_empty());
    }

    #[test]
    fn locked_missions_cannot_be_pressed() {
        let mut p = Progress::default();
        p.record(Mission { side: Side::Orc, number: 1 }, Verdict::Won);
        let missions = buttons(&parts(Screen::Missions(Side::Orc), WIDE, &p, None, None));
        assert_eq!(missions.len(), 13);
        assert_eq!(missions.iter().filter(|(_, press)| press.is_none()).count(), 10);
        assert_eq!(missions[0].0, Text::Own("Mission 1: won".into()));
        assert_eq!((missions[1].0.clone(), missions[1].1.is_some()), (Text::Own("Mission 2: next".into()), true));
        assert_eq!(missions[2], (Text::Own("Mission 3: locked".into()), None));
    }

    #[test]
    fn a_mission_without_its_map_cannot_be_started() {
        let first = Mission { side: Side::Human, number: 1 };
        let it = parts(Screen::Briefing(first), WIDE, &Progress::default(), None, Some("no map"));
        assert_eq!(buttons(&it)[0], (Text::Game("customscenario_start"), None));
        assert!(it.iter().any(|part| matches!(part, Part::Story(_, text) if text == "no map")));
    }

    #[test]
    fn nothing_lies_over_anything_else() {
        let first = Mission { side: Side::Human, number: 1 };
        // the narrowest and a wide display
        for wide in [2700.0, WIDE, 5120.0] {
            for screen in [Screen::Games, Screen::Sides, Screen::Missions(Side::Orc), Screen::Briefing(first)] {
                let places: Vec<Place> = parts(screen, wide, &Progress::default(), Some(&story()), Some("no map"))
                    .into_iter()
                    .map(|part| match part {
                        Part::Title(at, _) | Part::Story(at, _) | Part::Button(at, _, _) => at,
                    })
                    .collect();
                for (n, a) in places.iter().enumerate() {
                    assert!(a.x >= 0.0 && a.x + a.w <= wide && a.y >= 0.0 && a.y + a.h <= 2160.0, "{screen:?} {a:?}");
                    for b in &places[n + 1..] {
                        assert!(a.x + a.w <= b.x || b.x + b.w <= a.x || a.y + a.h <= b.y || b.y + b.h <= a.y, "{screen:?} {a:?} {b:?}");
                    }
                }
            }
        }
    }
}
