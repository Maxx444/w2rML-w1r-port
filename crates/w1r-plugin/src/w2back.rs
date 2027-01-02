//! A way back from Warcraft II's own briefings (since 0.19.0): a button beside Continue that leads to
//! the list of that campaign's missions.
//!
//! **What the game does.** A briefing is a loop of its own, in the state for a match (3) and before
//! anything of the match is made: it reads the text, plays the speech and draws the window
//! `scrolling_menu` until Continue is pressed or the text has gone by. It then stops the speech and
//! the music, looks whether it is still in the state for a match, and only then loads the map. So to go
//! back the state is changed to the menus' (4), and Continue is said to be pressed: the game ends the
//! briefing as it always does, loads nothing, and goes to its menus.
//!
//! **To the missions.** The menus begin with the main menu. In its first frame, before anything of it is
//! drawn, the campaign is chosen with the game's own routine for its button on the campaign screen. That
//! sets the side and the campaign, and goes to the missions, whose screen reads the player's progress
//! again each time it is come to. Nothing is written here, and no progress is touched: a mission that
//! was won before this briefing was noted when it was won.
//!
//! **In between** the game ends a briefing with its loading picture, which a map would follow, and it would
//! be seen until the missions are up. When the briefing was left this way it gets the background of its own
//! menus instead (since 0.20.1), which the missions have too: another name for the same routine to load.
//!
//! The four routines have no name with the loader. They are used only where all four are as they should
//! be, but for a hook at their beginning; otherwise there is no button, and the briefing is the game's own.

/// The side and campaign a briefing belongs to, in the order of `PICKS_AT`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Campaign(usize);

/// The expansion's missions come after these, in the game's numbers for missions, and end before the last.
const EXPANSION: u16 = 0x1C;
const MISSIONS_END: u16 = 0x34;

impl Campaign {
    /// By the game's number for the mission: Human and Orc take turns.
    pub fn of(mission: u16) -> Option<Campaign> {
        (mission < MISSIONS_END).then(|| Campaign(usize::from(mission >= EXPANSION) * 2 + usize::from(mission % 2)))
    }

    /// The number the game's routine for this campaign begins with, and its side.
    fn first(self) -> (u32, u8) {
        let side = (self.0 % 2) as u8;
        (if self.0 >= 2 { u32::from(EXPANSION) } else { 0 } + u32::from(side), side)
    }

    fn name(self) -> &'static str {
        ["Human", "Orc", "Human, expansion", "Orc, expansion"][self.0]
    }
}

/// Where the two buttons go in the frame of the objectives, from its left edge: each x, y, width, height.
/// The game has Continue alone in the middle of this row; both stay in it, so that no objective is covered.
pub fn row(wide: f32) -> [[f32; 4]; 2] {
    const EDGE: f32 = 80.0;
    const BETWEEN: f32 = 30.0;
    // the frame is a quarter of the window and 100 more; the row's height and place are the game's
    let frame = wide * 0.25 + 100.0;
    let each = (frame - 2.0 * EDGE - BETWEEN) / 2.0;
    [[EDGE, 810.0, each, 120.0], [EDGE + each + BETWEEN, 810.0, each, 120.0]]
}

/// What one of the four routines names: the places for the side and for the mission's number, and the
/// routine that goes to another screen, as far from the beginning of this one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Names {
    side: u32,
    mission: u32,
    to_state: i32,
}

/// The picture behind the menus, in the folder the game's loading picture is asked for in; nothing for any other.
fn behind(asked: &[u8]) -> Option<Vec<u8>> {
    const LOADING: &[u8] = b"loadscreen.png";
    let asked = asked.split(|b| *b == 0).next()?;
    crate::loadscreen::is_it(&crate::swap::normal(asked)).then(|| [&asked[..asked.len() - LOADING.len()], b"main_background.png"].concat())
}

const PICK_LENGTH: usize = 0x20;

/// Reads a routine that chooses a campaign, if this is the one for `campaign`.
fn pick(code: &[u8], campaign: Campaign) -> Option<Names> {
    let (first, side) = campaign.first();
    // call <click>, or a jump where somebody has hooked it
    if !matches!(code.first()?, 0xE8 | 0xE9) {
        return None;
    }
    // mov eax, <number>, or xor eax, eax
    let mut load = vec![0xB8];
    load.extend(first.to_le_bytes());
    if first == 0 {
        load = vec![0x33, 0xC0];
    }
    let rest = code.get(5..)?.strip_prefix(load.as_slice())?;
    let at = |place: usize, wanted: &[u8]| rest.get(place..place + wanted.len()) == Some(wanted);
    let word = |place: usize| Some(u32::from_le_bytes(rest.get(place..place + 4)?.try_into().ok()?));
    // mov byte [side], <side>; push 12h; mov [mission], ax; call; pop ecx; ret
    let shaped = at(0, &[0xC6, 0x05]) && at(6, &[side, 0x6A, 0x12, 0x66, 0xA3]) && at(15, &[0xE8]) && at(20, &[0x59, 0xC3]);
    let after = (5 + load.len() + 20) as i32;
    shaped.then_some(())?;
    Some(Names { side: word(2)?, mission: word(11)?, to_state: after.wrapping_add(word(16)? as i32) })
}

const STATE_LENGTH: usize = 0x2E;

/// The place for the number of the game's screen, from the routine that goes to another one.
fn state_place(code: &[u8]) -> Option<u32> {
    let at = |place: usize, wanted: &[u8]| code.get(place..place + wanted.len()) == Some(wanted);
    let word = |place: usize| Some(u32::from_le_bytes(code.get(place..place + 4)?.try_into().ok()?));
    // ...; mov cx, [state]; mov eax, [asked]; cmp cx, ax / cmp cx, 3 / mov [state], ax
    let shaped = at(5, &[0x0D]) && at(10, &[0x8B, 0x45, 0x08, 0x66, 0x3B, 0xC8]) && at(18, &[0x66, 0x83, 0xF9, 0x03]) && at(40, &[0x66, 0xA3]);
    (shaped && word(6)? == word(42)?).then(|| word(6)).flatten()
}

#[cfg(target_arch = "x86")]
pub use game::*;

#[cfg(target_arch = "x86")]
mod game {
    use super::*;
    use core::ffi::{c_char, c_void, CStr};
    use core::sync::atomic::{AtomicU32, Ordering};
    use std::sync::Mutex;
    use std::time::{Duration, Instant};

    pub type ButtonFn = unsafe extern "C" fn(*mut c_void, *const c_char) -> u32;
    pub type PlaceFn = unsafe extern "C" fn(*mut c_void, f32, f32, f32, f32);
    pub type WordsFn = unsafe extern "C" fn(*const c_char) -> *const c_char;
    pub type StateFn = unsafe extern "C" fn(i32);
    type PickFn = unsafe extern "C" fn();

    /// The game's routines this needs, by the loader's names for them.
    pub struct Tools {
        /// `OverrideNextRect`
        pub place: PlaceFn,
        /// `LookupLocalized`
        pub words: WordsFn,
        /// `TransitionGameState`
        pub to_state: StateFn,
        /// `DrawMenuButton`, with everybody's hooks
        pub button: ButtonFn,
    }

    /// Human, Orc, and the same for the expansion, from the beginning of the program (builds 3117 and
    /// 3110, and 2818).
    const PICKS_AT: [[usize; 4]; 2] = [[0x0012_7630, 0x0012_75C0, 0x0012_7650, 0x0012_7610], [0x0012_71E0, 0x0012_7170, 0x0012_7200, 0x0012_71C0]];
    const WINDOW: &[u8] = b"scrolling_menu";
    const CONTINUE: &CStr = c"common_continue";
    const PREVIOUS: &CStr = c"common_previous";
    const STATE_MATCH: u16 = 3;
    const STATE_MENU: u16 = 4;

    #[derive(Clone, Copy)]
    struct Found {
        picks: [usize; 4],
        mission: usize,
        state: usize,
    }

    static FOUND: Mutex<Option<Found>> = Mutex::new(None);
    /// The campaign to go to once the main menu is up.
    static BACK_TO: Mutex<Option<(Campaign, Instant)>> = Mutex::new(None);
    /// The main menu follows in under a second; one that comes later was not asked for here.
    const SOON: Duration = Duration::from_secs(5);
    /// How wide the briefing's window is while it is being filled, as bits; nothing for any other window.
    static WIDE: AtomicU32 = AtomicU32::new(0);

    fn lock<T>(what: &'static Mutex<T>) -> std::sync::MutexGuard<'static, T> {
        what.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    fn say(text: &str) {
        crate::journal::note(crate::journal::Area::Plugin, text);
    }

    fn short(at: usize) -> Option<u16> {
        crate::read_at(at, 2).map(|b| u16::from_le_bytes([b[0], b[1]]))
    }

    /// The four routines at these places, if they are they, with `read` for the program's memory.
    fn found_at(begins: usize, places: [usize; 4], read: &dyn Fn(usize, usize) -> Option<Vec<u8>>) -> Option<Found> {
        let mut all = None;
        for (number, place) in places.into_iter().enumerate() {
            let at = begins + place;
            let names = pick(&read(at, PICK_LENGTH)?, Campaign(number))?;
            let now = (names.side, names.mission, at.wrapping_add_signed(names.to_state as isize));
            if *all.get_or_insert(now) != now {
                return None;
            }
        }
        let (_, mission, to_state) = all?;
        let state = state_place(&read(to_state, STATE_LENGTH)?)? as usize;
        Some(Found { picks: places.map(|place| begins + place), mission: mission as usize, state })
    }

    /// Looks for what the way back needs. The answer is for the log.
    pub fn begins() -> String {
        let begins = crate::reads::game_begins();
        let found = PICKS_AT.into_iter().find_map(|places| found_at(begins, places, &crate::read_at));
        *lock(&FOUND) = found;
        if found.is_some() {
            return "Warcraft II's briefings have a way back to the missions".to_string();
        }
        let bytes = crate::read_at(begins + PICKS_AT[0][0], PICK_LENGTH).unwrap_or_default();
        format!("Warcraft II's briefings have no way back: the campaign screen's routines are not where this version knows them ({bytes:02X?})")
    }

    pub fn ends() {
        *lock(&FOUND) = None;
        *lock(&BACK_TO) = None;
        WIDE.store(0, Ordering::Release);
    }

    /// The game has begun a window: for every one of them, and whether it is to be filled.
    pub fn window(name: &[u8], wide: f32, filled: bool) {
        let briefing = filled && name == WINDOW;
        WIDE.store(if briefing { wide.to_bits() } else { 0 }, Ordering::Release);
        if briefing {
            // a briefing that is up was not left
            *lock(&BACK_TO) = None;
        }
    }

    /// What to load in place of a picture the game asks for, if anything: see the beginning of this file.
    pub fn background(asked: &[u8]) -> Option<std::ffi::CString> {
        let picture = behind(asked)?;
        let left = lock(&BACK_TO).is_some_and(|(_, when)| when.elapsed() < SOON);
        left.then(|| std::ffi::CString::new(picture).ok()).flatten()
    }

    /// The main menu's window has begun. If a briefing was left for it, goes on to that campaign's
    /// missions, and the main menu is not to be filled.
    ///
    /// # Safety
    ///
    /// On the game's main thread.
    pub unsafe fn main_menu() -> bool {
        let Some((campaign, _)) = lock(&BACK_TO).take().filter(|(_, when)| when.elapsed() < SOON) else { return false };
        let Some(found) = *lock(&FOUND) else { return false };
        unsafe { core::mem::transmute::<usize, PickFn>(found.picks[campaign.0])() };
        true
    }

    /// The game draws a button. If it is Continue in one of its briefings, draws it in the right half of
    /// its row and the way back in the left, and answers for it; for any other button there is no answer,
    /// and nothing was drawn.
    ///
    /// # Safety
    ///
    /// On the game's main thread, with the game's context and words, and `next` the button routine
    /// without the caller's own hook.
    pub unsafe fn button(context: *mut c_void, text: *const c_char, tools: &Tools, next: ButtonFn) -> Option<u32> {
        let wide = f32::from_bits(WIDE.load(Ordering::Acquire));
        if wide <= 0.0 || text.is_null() {
            return None;
        }
        let found = (*lock(&FOUND))?;
        let words = unsafe { (tools.words)(CONTINUE.as_ptr()) };
        if words.is_null() || unsafe { CStr::from_ptr(words) != CStr::from_ptr(text) } {
            return None;
        }
        let campaign = Campaign::of(short(found.mission)?)?;
        let back = unsafe { (tools.words)(PREVIOUS.as_ptr()) };
        if back.is_null() || short(found.state) != Some(STATE_MATCH) {
            return None;
        }
        let [left, right] = row(wide);
        let put = |[x, y, w, h]: [f32; 4]| unsafe { (tools.place)(context, x, y, w, h) };
        // the place asked for last is the one the next button takes
        put(right);
        let goes_on = unsafe { next(context, text) };
        put(left);
        let goes_back = unsafe { (tools.button)(context, back) } & 0xFF != 0;
        if goes_on & 0xFF != 0 || !goes_back {
            return Some(goes_on);
        }
        unsafe { (tools.to_state)(i32::from(STATE_MENU)) };
        match short(found.state) {
            Some(STATE_MENU) => *lock(&BACK_TO) = Some((campaign, Instant::now())),
            None | Some(STATE_MATCH) => {
                say("menu: the briefing could not be left: the game stays in the state for a match");
                return Some(0);
            }
            // somebody's hook leads elsewhere: the briefing is over all the same
            Some(other) => say(&format!("menu: the briefing is left, but for the state {other:#X} and not the main menu")),
        }
        say(&format!("menu: back from Warcraft II's briefing to the missions ({})", campaign.name()));
        // told that Continue is pressed, the game ends the briefing, and loads no map in this state
        Some(1)
    }

    #[cfg(test)]
    mod tests {
        use super::*;
        use core::sync::atomic::{AtomicI32, AtomicUsize};

        /// The four routines are at one known place in each game program there is here, and name one
        /// place for the mission and one for the screen.
        #[test]
        #[ignore = "needs the game: W2R_EXES, a list of its programs with ; between"]
        fn the_routines_for_the_campaigns_are_where_they_should_be() {
            for exe in std::env::var("W2R_EXES").expect("W2R_EXES").split(';') {
                let file = std::fs::read(exe).unwrap();
                let word = |at: usize| u32::from_le_bytes(file[at..at + 4].try_into().unwrap()) as usize;
                let head = word(0x3C);
                let section = head + 24 + (word(head + 20) & 0xFFFF);
                let (from, on_disk) = (word(section + 12), word(section + 20));
                let as_it_is = |at: usize, length: usize| file.get(at - from + on_disk..)?.get(..length).map(<[u8]>::to_vec);
                // as it is while the game runs: everything hooked
                let hooked = |at: usize, length: usize| {
                    let mut code = as_it_is(at, length)?;
                    code[..5].copy_from_slice(&[0xE9, 0xEB, 0x03, 0x12, 0x0F]);
                    Some(code)
                };
                for read in [&as_it_is as &dyn Fn(usize, usize) -> Option<Vec<u8>>, &hooked] {
                    let found: Vec<Found> = PICKS_AT.into_iter().filter_map(|places| found_at(0, places, read)).collect();
                    assert_eq!(found.len(), 1, "{exe}");
                    assert_eq!((found[0].mission, found[0].state), (0x91_91AC, 0x91_C184), "{exe}");
                }
            }
        }

        static STATE: AtomicI32 = AtomicI32::new(3);
        static MISSION: AtomicI32 = AtomicI32::new(29);
        static PRESSED: AtomicI32 = AtomicI32::new(0);
        static STUCK: AtomicI32 = AtomicI32::new(0);
        static PICKED: AtomicUsize = AtomicUsize::new(0);
        static PLACES: Mutex<Vec<[f32; 4]>> = Mutex::new(Vec::new());

        unsafe extern "C" fn place(_: *mut c_void, x: f32, y: f32, w: f32, h: f32) {
            lock(&PLACES).push([x, y, w, h]);
        }
        unsafe extern "C" fn words(name: *const c_char) -> *const c_char {
            name
        }
        unsafe extern "C" fn to_state(state: i32) {
            if STUCK.load(Ordering::Relaxed) == 0 {
                STATE.store(state, Ordering::Relaxed);
            }
        }
        /// Pressed is 1 for Continue and 2 for the way back; only the lowest byte of an answer counts.
        unsafe extern "C" fn draws(_: *mut c_void, text: *const c_char) -> u32 {
            let wanted = if unsafe { CStr::from_ptr(text) } == CONTINUE { 1 } else { 2 };
            0xAB00 | u32::from(PRESSED.load(Ordering::Relaxed) == wanted)
        }
        unsafe extern "C" fn picks() {
            PICKED.fetch_add(1, Ordering::Relaxed);
        }
        unsafe extern "C" fn picks_wrongly() {
            PICKED.fetch_add(100, Ordering::Relaxed);
        }

        #[test]
        fn a_briefing_is_left_for_its_missions() {
            let tools = Tools { place, words, to_state, button: draws };
            let drawn = |text: &CStr| unsafe { button(core::ptr::null_mut(), text.as_ptr(), &tools, draws) }.map(|answer| answer & 0xFF);
            let set = |state: i32, pressed: i32| {
                STATE.store(state, Ordering::Relaxed);
                PRESSED.store(pressed, Ordering::Relaxed);
                lock(&PLACES).clear();
            };
            let (wrong, right) = (picks_wrongly as PickFn as usize, picks as PickFn as usize);
            window(WINDOW, 3840.0, true);
            set(3, 2);
            // without the routines the briefing is as it was
            assert_eq!(drawn(CONTINUE), None);
            *lock(&FOUND) = Some(Found { picks: [wrong, wrong, wrong, right], mission: MISSION.as_ptr() as usize, state: STATE.as_ptr() as usize });
            // other windows, and other buttons
            for (name, filled) in [(&b"mission_select"[..], true), (WINDOW, false)] {
                window(name, 3840.0, filled);
                assert_eq!(drawn(CONTINUE), None);
            }
            window(WINDOW, 3840.0, true);
            assert_eq!(drawn(PREVIOUS), None);
            assert!(lock(&PLACES).is_empty());
            // nothing is pressed, then Continue
            set(3, 0);
            assert_eq!(drawn(CONTINUE), Some(0));
            let [left, beside] = row(3840.0);
            assert_eq!(*lock(&PLACES), [beside, left]);
            set(3, 1);
            assert_eq!(drawn(CONTINUE), Some(1));
            assert_eq!(STATE.load(Ordering::Relaxed), 3);
            assert!(!unsafe { main_menu() });
            // the way back: the briefing is over, the state is the menus', and the campaign is chosen once
            set(3, 2);
            assert_eq!(drawn(CONTINUE), Some(1));
            assert_eq!(STATE.load(Ordering::Relaxed), 4);
            let loading = b"C:\\Game\\data\\Backgrounds/loadscreen.png\0";
            assert_eq!(background(loading).as_deref(), Some(c"C:\\Game\\data\\Backgrounds/main_background.png"));
            assert_eq!(background(b"Backgrounds/orcact1.png"), None);
            window(b"main_menu", 3840.0, true);
            assert!(unsafe { main_menu() } && !unsafe { main_menu() });
            assert_eq!(PICKED.load(Ordering::Relaxed), 1);
            // once the missions are chosen, and before every map, the loading picture is the game's
            assert_eq!(background(loading), None);
            // the game will not leave: the briefing stays, rather than that its match begins
            STUCK.store(1, Ordering::Relaxed);
            set(3, 2);
            window(WINDOW, 3840.0, true);
            assert_eq!(drawn(CONTINUE), Some(0));
            assert!(!unsafe { main_menu() });
            // a mission that is none of the campaigns'
            MISSION.store(0x40, Ordering::Relaxed);
            assert_eq!(drawn(CONTINUE), None);
            ends();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A routine as the game has it: `first` as its instruction, then the rest with made-up places.
    fn routine(first: &[u8], side: u8) -> Vec<u8> {
        let mut code = vec![0xE8, 1, 2, 3, 4];
        code.extend(first);
        code.extend([0xC6, 0x05, 0x10, 0x20, 0x30, 0x40, side, 0x6A, 0x12, 0x66, 0xA3, 0x50, 0x60, 0x70, 0x00, 0xE8]);
        code.extend((-0x100i32).to_le_bytes());
        code.extend([0x59, 0xC3]);
        code
    }

    #[test]
    fn a_mission_belongs_to_a_campaign() {
        assert_eq!([0, 1, 26, 27, 28, 29, 50, 51].map(|n| Campaign::of(n).map(|c| c.0)), [0, 1, 0, 1, 2, 3, 2, 3].map(Some));
        assert_eq!(Campaign::of(52), None);
        assert_eq!(Campaign::of(u16::MAX), None);
        assert_eq!([0, 1, 2, 3].map(|n| Campaign(n).first()), [(0, 0), (1, 1), (28, 0), (29, 1)]);
    }

    #[test]
    fn a_campaigns_routine_is_known() {
        let human = routine(&[0x33, 0xC0], 0);
        let orcs = routine(&[0xB8, 29, 0, 0, 0], 1);
        let names = |to_state| Some(Names { side: 0x4030_2010, mission: 0x0070_6050, to_state });
        assert_eq!(pick(&human, Campaign(0)), names(27 - 0x100));
        assert_eq!(pick(&orcs, Campaign(3)), names(30 - 0x100));
        // not each other's
        assert_eq!(pick(&human, Campaign(3)), None);
        assert_eq!(pick(&orcs, Campaign(1)), None);
        assert_eq!(pick(&orcs, Campaign(2)), None);
        // hooked it is still the same, and with anything else changed it is not
        let mut hooked = human.clone();
        hooked[0] = 0xE9;
        assert_eq!(pick(&hooked, Campaign(0)), names(27 - 0x100));
        for changed in [0, 5, 7, 13, 15, 22, 27] {
            let mut other = human.clone();
            other[changed] ^= 0x55;
            assert_eq!(pick(&other, Campaign(0)), None, "{changed}");
        }
        assert_eq!(pick(&human[..20], Campaign(0)), None);
        assert_eq!(pick(&[], Campaign(0)), None);
    }

    #[test]
    fn the_buttons_share_the_row() {
        for wide in [2880.0, 3456.0, 3840.0, 5040.0] {
            let [left, right] = row(wide);
            let frame = wide * 0.25 + 100.0;
            assert!(left[0] + left[2] < right[0] && left[2] == right[2] && left[2] >= 300.0);
            assert!((left[0] - (frame - right[0] - right[2])).abs() < 0.01);
            assert_eq!((left[1], left[3], right[1], right[3]), (810.0, 120.0, 810.0, 120.0));
        }
    }

    #[test]
    fn the_place_of_the_state_is_read() {
        let mut code = vec![0x55, 0x8B, 0xEC, 0x66, 0x8B, 0x0D, 1, 2, 3, 4, 0x8B, 0x45, 0x08, 0x66, 0x3B, 0xC8, 0x74, 0x1C, 0x66, 0x83, 0xF9, 0x03];
        code.resize(40, 0);
        code.extend([0x66, 0xA3, 1, 2, 3, 4]);
        assert_eq!(state_place(&code), Some(0x0403_0201));
        code[..5].copy_from_slice(&[0xE9, 9, 9, 9, 9]);
        assert_eq!(state_place(&code), Some(0x0403_0201));
        code[42] = 7;
        assert_eq!(state_place(&code), None);
        assert_eq!(state_place(&code[..30]), None);
    }
}
