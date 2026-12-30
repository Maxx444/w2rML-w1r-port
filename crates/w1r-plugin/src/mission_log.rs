//! Looks at how the game decides that a match is over (since 0.5.0). **It only looks.**
//!
//! Warcraft I's levels have goals of their own, and the plugin will one day have to say when a
//! level is won or lost. Before anything is changed this writes down what the game does by
//! itself on one of the port's maps in single player:
//!
//! - who asks `PlayerHasAssets` ("does this player have anything left?"), about which player and
//!   how often. The loader publishes that name and its shape,
//!   `uint8_t(__cdecl*)(int player)`;
//! - when the game's own list of results (`PlayerMatchResult`, one byte a player, 0 while he
//!   plays) changes;
//! - since 0.5.1, which check of the map's goal the game has chosen, and the map's goal number.
//!   The first sitting (2026-12-20 and 2026-12-29) showed that the two above say nothing in single
//!   player: there the game keeps the check it chose as a pointer, runs it every fifty steps of
//!   the match, and ends the match by putting its win or lose step in the pointer's place. The
//!   step is then run fifty steps later, so a look at every frame sees it.
//!
//! The switch is on the plugin's card, is off unless the player sets it, and needs the debug
//! log. While it is off the hook is not in at all.
//!
//! The hook passes every call on **as it came**: it notes the call and then jumps to the game's
//! routine, so the routine answers its caller directly. That matters beside other plugins: one
//! that hooks the same routine may tell a call by the place it returns to, and still can.

use crate::journal::{self, Area};
use core::ffi::c_void;
use core::sync::atomic::{AtomicBool, AtomicPtr, AtomicU32, AtomicUsize, Ordering};
use std::sync::Mutex;
use std::time::{Duration, Instant};
use w2r_abi::*;

const ASKED: &str = "PlayerHasAssets";
pub const RESULTS: &str = "PlayerMatchResult";
pub const LOCAL: &str = "LocalPlayer";
/// The players the list of results has.
pub const PLAYERS: usize = 8;
/// How many different places that ask are told apart.
const PLACES: usize = 16;
/// How long into a match the calls are written down for the first time; again at its end.
const FIRST_COUNT_AFTER: Duration = Duration::from_secs(10);

/// Places in the game's program, counted from where it is loaded, read in builds 1.0.2.3110 and
/// 1.0.2.3117 (the same in both). They have no name with the loader, so nothing is read there
/// before `goal_places_known` has found the game's own instructions that use them.
pub(crate) const GOAL_CHECK_AT: usize = 0x0053_766C;
const GOAL_NUMBER_AT: usize = 0x0051_91C4;
/// One byte: not 0 makes the game choose the check of a networked match.
const OTHER_CHECK_AT: usize = 0x0052_2F5B;
pub(crate) const LOSE_STEP: usize = 0x000F_4500;
pub(crate) const WIN_STEP: usize = 0x000F_4540;
const PLAIN_CHECK: usize = 0x000F_4D40;
const NETWORKED_CHECK: usize = 0x000F_4D70;

/// The instructions that must be there: where each is, how it begins, and the places it names.
const GOAL_CODE: [(usize, &[u8], &[usize]); 4] = [
    (0x000F_4745, &[0xC7, 0x05], &[GOAL_CHECK_AT, LOSE_STEP]),
    (0x000F_4D62, &[0xC7, 0x05], &[GOAL_CHECK_AT, WIN_STEP]),
    (0x000F_4986, &[0x66, 0x8B, 0x0D], &[GOAL_NUMBER_AT]),
    (0x000F_49A4, &[0x80, 0x3D], &[OTHER_CHECK_AT]),
];

/// Whether this program uses the places as they were read. `read` gives bytes of the game's memory.
pub(crate) fn goal_places_known(base: usize, read: impl Fn(usize, usize) -> Option<Vec<u8>>) -> bool {
    code_is_there(&GOAL_CODE, base, read)
}

/// Whether each of these instructions is where it was read, naming the places it named.
pub(crate) fn code_is_there(code: &[(usize, &[u8], &[usize])], base: usize, read: impl Fn(usize, usize) -> Option<Vec<u8>>) -> bool {
    code.iter().all(|(at, begins, names)| {
        let mut code = begins.to_vec();
        names.iter().for_each(|name| code.extend_from_slice(&(base.wrapping_add(*name) as u32).to_le_bytes()));
        read(base.wrapping_add(*at), code.len()).is_some_and(|there| there == code)
    })
}

/// What the game has chosen to decide the match by.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Goal {
    /// The check, counted from where the program is loaded; nothing while none is chosen.
    check: Option<usize>,
    number: u16,
    other: u8,
}

fn read_goal(base: usize, read: impl Fn(usize, usize) -> Option<Vec<u8>>) -> Option<Goal> {
    let check = u32::from_le_bytes(read(base.wrapping_add(GOAL_CHECK_AT), 4)?.try_into().ok()?) as usize;
    let number = u16::from_le_bytes(read(base.wrapping_add(GOAL_NUMBER_AT), 2)?.try_into().ok()?);
    let other = *read(base.wrapping_add(OTHER_CHECK_AT), 1)?.first()?;
    Some(Goal { check: (check != 0).then(|| check.wrapping_sub(base)), number, other })
}

pub fn goal_line(goal: Option<Goal>) -> String {
    let Some(goal) = goal else { return "the goal check could not be read".to_string() };
    let check = match goal.check {
        None => "none".to_string(),
        Some(at) if at == crate::goals::check_at().wrapping_sub(crate::game_base()) => "the plugin's own (Warcraft I's rules)".to_string(),
        Some(at) => {
            let what = match at {
                WIN_STEP => " (the WIN step)",
                LOSE_STEP => " (the LOSE step)",
                PLAIN_CHECK => " (the check of goal 0)",
                NETWORKED_CHECK => " (the check of a networked match)",
                _ => "",
            };
            format!("{at:#X}{what}")
        }
    };
    format!("goal check: {check}; the map's goal number: {} ({:#X}); the networked check's byte: {}", goal.number, goal.number, goal.other)
}

/// The calls counted in one match. Filled from inside the game's routine, so it takes no memory,
/// waits for nothing and calls nobody.
pub struct Calls {
    /// The place each call returns to; 0 for a row not used yet.
    from: [AtomicUsize; PLACES],
    /// How often each place asked about each player; the last column is any other number.
    asked: [[AtomicU32; PLAYERS + 1]; PLACES],
    /// Calls from more places than there are rows.
    beyond: AtomicU32,
}

impl Calls {
    pub const fn new() -> Calls {
        Calls { from: [const { AtomicUsize::new(0) }; PLACES], asked: [const { [const { AtomicU32::new(0) }; PLAYERS + 1] }; PLACES], beyond: AtomicU32::new(0) }
    }

    pub fn note(&self, from: usize, player: i32) {
        let column = usize::try_from(player).map_or(PLAYERS, |p| p.min(PLAYERS));
        for (row, place) in self.from.iter().enumerate() {
            let held = place.load(Ordering::Acquire);
            let mine = held == from || (held == 0 && place.compare_exchange(0, from, Ordering::AcqRel, Ordering::Acquire).map_or_else(|now| now == from, |_| true));
            if mine {
                self.asked[row][column].fetch_add(1, Ordering::Relaxed);
                return;
            }
        }
        self.beyond.fetch_add(1, Ordering::Relaxed);
    }

    fn afresh(&self) {
        for (place, row) in self.from.iter().zip(&self.asked) {
            row.iter().for_each(|n| n.store(0, Ordering::Relaxed));
            place.store(0, Ordering::Release);
        }
        self.beyond.store(0, Ordering::Relaxed);
    }

    /// One line for each place that asked. The place is given from the routine's own beginning,
    /// which is the same in every run of one build of the game.
    pub fn lines(&self, routine: usize) -> Vec<String> {
        let mut lines = Vec::new();
        for (place, row) in self.from.iter().zip(&self.asked) {
            let from = place.load(Ordering::Acquire);
            if from == 0 {
                continue;
            }
            let about: Vec<String> = row
                .iter()
                .enumerate()
                .filter_map(|(player, n)| {
                    let n = n.load(Ordering::Relaxed);
                    let who = if player == PLAYERS { "another number".to_string() } else { format!("player {player}") };
                    (n > 0).then(|| format!("{who}: {n}"))
                })
                .collect();
            let way = from as i64 - routine as i64;
            lines.push(format!("  asked from {}{:#X} of the routine: {}", if way < 0 { "-" } else { "+" }, way.unsigned_abs(), about.join(", ")));
        }
        match self.beyond.load(Ordering::Relaxed) {
            0 => {}
            n => lines.push(format!("  and {n} calls from still other places")),
        }
        lines
    }
}

impl Default for Calls {
    fn default() -> Calls {
        Calls::new()
    }
}

static CALLS: Calls = Calls::new();
static COUNTING: AtomicBool = AtomicBool::new(false);
/// The game's routine as it goes on after the hook. The loader fills it before the hook is live.
static NEXT: AtomicPtr<c_void> = AtomicPtr::new(core::ptr::null_mut());
static ROUTINE_AT: AtomicUsize = AtomicUsize::new(0);
static HOOK: Mutex<Option<W2rHandle>> = Mutex::new(None);

/// What is known of the match that is looked at.
struct Watched {
    since: Instant,
    results: Option<[u8; PLAYERS]>,
    /// Where the program is loaded, if its places of the goal are the known ones.
    goal_from: Option<usize>,
    /// The goal as last written down; the outer nothing before the first look.
    goal: Option<Option<Goal>>,
    counted: bool,
}

static WATCHED: Mutex<Option<Watched>> = Mutex::new(None);

#[cfg(target_arch = "x86")]
unsafe extern "C" fn seen(from: usize, player: i32) {
    if COUNTING.load(Ordering::Relaxed) {
        CALLS.note(from, player);
    }
}

/// Notes the call and jumps on. The processor's state and the stack are as they came when the
/// game's routine begins, so it sees its caller and its caller gets the answer directly.
#[cfg(target_arch = "x86")]
#[unsafe(naked)]
unsafe extern "C" fn detour(_player: i32) -> u8 {
    core::arch::naked_asm!(
        "pushfd",
        "pushad",
        "push dword ptr [esp + 40]", // the player
        "push dword ptr [esp + 40]", // the place the call returns to
        "call {seen}",
        "add esp, 8",
        "popad",
        "popfd",
        "jmp dword ptr [{next}]",
        seen = sym seen,
        next = sym NEXT,
    );
}

/// Puts the hook in or takes it out, as the switch says. A line for the log where something
/// changed. Main thread only.
pub fn set(h: &W2rHost, wanted: bool) -> Option<Result<String, String>> {
    let mut held = HOOK.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    match (*held, wanted) {
        (None, true) => Some(put_in(h).map(|made| {
            *held = Some(made);
            format!("match end: {ASKED} hooked; on the port's maps in single player its calls are counted and passed on unchanged")
        })),
        (Some(made), false) => {
            COUNTING.store(false, Ordering::Release);
            *watched() = None;
            if unsafe { (h.hook_remove)(h.token, made) } != W2R_OK {
                return Some(Err(format!("match end: the hook on {ASKED} could not be taken out; it counts nothing any more")));
            }
            *held = None;
            Some(Ok(format!("match end: the hook on {ASKED} taken out")))
        }
        _ => None,
    }
}

#[cfg(target_arch = "x86")]
fn put_in(h: &W2rHost) -> Result<W2rHandle, String> {
    let at = crate::address(h, ASKED).ok_or_else(|| format!("match end: the loader does not give {ASKED}"))?;
    ROUTINE_AT.store(at, Ordering::Release);
    crate::reads::hook(h, ASKED, detour as unsafe extern "C" fn(i32) -> u8 as *mut c_void, &NEXT).map_err(|reason| format!("match end: could not hook {ASKED}: {reason}"))
}

#[cfg(not(target_arch = "x86"))]
fn put_in(_h: &W2rHost) -> Result<W2rHandle, String> {
    let _ = &NEXT;
    Err(format!("match end: {ASKED} is only hooked in the 32-bit game"))
}

fn watched() -> std::sync::MutexGuard<'static, Option<Watched>> {
    WATCHED.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
}

/// The results as one line.
pub fn results_line(results: &[u8; PLAYERS], local: Option<u8>) -> String {
    let all: Vec<String> = results.iter().map(u8::to_string).collect();
    let own = match local.map(|p| (p, results.get(p as usize))) {
        Some((p, Some(own))) => format!("player {p} is at this computer: {own}"),
        _ => "who is at this computer could not be read".to_string(),
    };
    format!("results of players 0 to {}: {} (0: still playing); {own}", PLAYERS - 1, all.join(" "))
}

fn read_results(h: &W2rHost) -> Option<[u8; PLAYERS]> {
    crate::read(h, RESULTS, PLAYERS).ok()?.try_into().ok()
}

/// Looks at the results and says so where they are not what they were.
fn look_at_results(h: &W2rHost, w: &mut Watched) {
    let now = read_results(h);
    if now != w.results {
        let text = match &now {
            Some(results) => results_line(results, crate::read(h, LOCAL, 1).ok().map(|b| b[0])),
            None => format!("{RESULTS} could not be read"),
        };
        journal::match_note(Area::Match, &format!("match end: after {:.1} s: {text}", w.since.elapsed().as_secs_f32()));
        w.results = now;
    }
}

/// Looks at the goal's check and says so where it is not what it was.
fn look_at_goal(w: &mut Watched) {
    let Some(base) = w.goal_from else { return };
    let now = read_goal(base, crate::read_at);
    if w.goal != Some(now) {
        journal::match_note(Area::Match, &format!("match end: after {:.1} s: {}", w.since.elapsed().as_secs_f32(), goal_line(now)));
        w.goal = Some(now);
    }
}

fn say_calls(w: &Watched) {
    let lines = CALLS.lines(ROUTINE_AT.load(Ordering::Acquire));
    journal::match_note(Area::Match, &format!("match end: calls of {ASKED} in {:.1} s: {}", w.since.elapsed().as_secs_f32(), if lines.is_empty() { "none" } else { "" }));
    for line in lines {
        journal::match_note(Area::Match, &line);
    }
}

/// A match begins. `look`: it is on one of the port's maps, in single player.
pub fn match_begins(h: &W2rHost, look: bool) {
    let hooked = HOOK.lock().unwrap_or_else(|poisoned| poisoned.into_inner()).is_some();
    COUNTING.store(false, Ordering::Release);
    CALLS.afresh();
    let mut held = watched();
    *held = None;
    if hooked && look {
        let base = crate::game_base();
        let known = goal_places_known(base, crate::read_at);
        let mut w = Watched { since: Instant::now(), results: None, goal_from: known.then_some(base), goal: None, counted: false };
        if !known {
            journal::match_note(Area::Match, "match end: the goal check is not looked at: this build of the game does not have it at the known places");
        }
        look_at_results(h, &mut w);
        look_at_goal(&mut w);
        *held = Some(w);
        COUNTING.store(true, Ordering::Release);
    }
}

/// A frame of the match was drawn.
pub fn frame(h: &W2rHost) {
    if !COUNTING.load(Ordering::Acquire) {
        return;
    }
    if let Some(w) = watched().as_mut() {
        look_at_results(h, w);
        look_at_goal(w);
        if !w.counted && w.since.elapsed() >= FIRST_COUNT_AFTER {
            w.counted = true;
            say_calls(w);
        }
    }
}

/// The match is over; called while its log file is still open.
pub fn match_ends(h: &W2rHost) {
    COUNTING.store(false, Ordering::Release);
    if let Some(mut w) = watched().take() {
        look_at_results(h, &mut w);
        look_at_goal(&mut w);
        say_calls(&w);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn calls_are_counted_by_the_place_and_the_player() {
        let calls = Calls::new();
        assert!(calls.lines(0x1000).is_empty());
        for player in [0, 1, 1, 15, -1] {
            calls.note(0x1769, player);
        }
        calls.note(0x0F00, 7);
        assert_eq!(calls.lines(0x1000), ["  asked from +0x769 of the routine: player 0: 1, player 1: 2, another number: 2", "  asked from -0x100 of the routine: player 7: 1"]);
        calls.afresh();
        assert!(calls.lines(0x1000).is_empty());
    }

    #[test]
    fn more_places_than_rows_are_counted_together() {
        let calls = Calls::new();
        for place in 1..=PLACES + 3 {
            calls.note(place, 0);
        }
        let lines = calls.lines(0);
        assert_eq!(lines.len(), PLACES + 1);
        assert_eq!(lines[PLACES], "  and 3 calls from still other places");
    }

    #[test]
    fn the_results_say_whose_they_are() {
        assert_eq!(results_line(&[1, 2, 0, 0, 0, 0, 0, 0], Some(0)), "results of players 0 to 7: 1 2 0 0 0 0 0 0 (0: still playing); player 0 is at this computer: 1");
        assert!(results_line(&[0; 8], Some(200)).ends_with("could not be read"));
        assert!(results_line(&[0; 8], None).ends_with("could not be read"));
    }

    /// A made-up game: the four instructions and the three places, loaded at `base`.
    fn game(base: usize, check: usize, number: u16) -> impl Fn(usize, usize) -> Option<Vec<u8>> {
        let mut parts: Vec<(usize, Vec<u8>)> = vec![
            (GOAL_CHECK_AT, (check as u32).to_le_bytes().to_vec()),
            (GOAL_NUMBER_AT, number.to_le_bytes().to_vec()),
            (OTHER_CHECK_AT, vec![0]),
        ];
        for (at, begins, names) in GOAL_CODE {
            let mut code = begins.to_vec();
            names.iter().for_each(|n| code.extend(((base + n) as u32).to_le_bytes()));
            parts.push((at, code));
        }
        move |at, len| parts.iter().find(|(place, _)| base + place == at).and_then(|(_, bytes)| bytes.get(..len).map(<[u8]>::to_vec))
    }

    #[test]
    fn the_goal_is_read_wherever_the_program_is_loaded() {
        for base in [0x0040_0000, 0x0023_0000] {
            let read = game(base, base + WIN_STEP, 3);
            assert!(goal_places_known(base, &read));
            let goal = read_goal(base, &read);
            assert_eq!(goal, Some(Goal { check: Some(WIN_STEP), number: 3, other: 0 }));
            assert_eq!(goal_line(goal), "goal check: 0xF4540 (the WIN step); the map's goal number: 3 (0x3); the networked check's byte: 0");
        }
        assert!(goal_line(read_goal(0x0040_0000, game(0x0040_0000, 0, 0))).starts_with("goal check: none;"));
        assert!(goal_line(read_goal(0x0040_0000, game(0x0040_0000, 0x0040_0000 + LOSE_STEP, 0))).contains("LOSE step"));
    }

    #[test]
    fn a_program_with_other_code_there_is_left_alone() {
        let read = game(0x0040_0000, 0, 0);
        for (changed, ..) in GOAL_CODE {
            let other = |at: usize, len: usize| read(at, len).map(|mut b| {
                if at == 0x0040_0000 + changed {
                    b[len - 1] ^= 1;
                }
                b
            });
            assert!(!goal_places_known(0x0040_0000, other));
        }
        assert!(!goal_places_known(0x0040_0000, |_, _| None));
        assert_eq!(goal_line(read_goal(0x0040_0000, |_, _| None)), "the goal check could not be read");
    }

    /// The hook itself, with a routine of the test's in the game's place: the answer is the
    /// routine's own, every time, whether calls are counted or not.
    #[cfg(target_arch = "x86")]
    #[test]
    fn the_hook_passes_every_call_on_and_never_changes_the_answer() {
        unsafe extern "C" fn routine(player: i32) -> u8 {
            u8::from(player == 3 || player == -1)
        }
        // one place that calls, however the test is built
        #[inline(never)]
        fn ask(hooked: unsafe extern "C" fn(i32) -> u8, player: i32) -> u8 {
            std::hint::black_box(unsafe { hooked(player) })
        }
        NEXT.store(routine as unsafe extern "C" fn(i32) -> u8 as *mut c_void, Ordering::Release);
        let hooked: unsafe extern "C" fn(i32) -> u8 = std::hint::black_box(detour);
        for counting in [false, true] {
            COUNTING.store(counting, Ordering::Release);
            for player in -1..9 {
                assert_eq!(ask(hooked, player), u8::from(player == 3 || player == -1), "player {player}");
            }
        }
        COUNTING.store(false, Ordering::Release);
        let lines = CALLS.lines(0);
        assert_eq!(lines.len(), 1, "{lines:?}");
        let lines = lines.join("\n");
        for player in 0..8 {
            assert!(lines.contains(&format!("player {player}: 1")), "{lines}");
        }
        assert!(lines.contains("another number: 2"), "{lines}");
        CALLS.afresh();
    }
}
