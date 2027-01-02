//! What the game's Objectives box says on one of the port's maps (since 0.6.1).
//!
//! For every map that is not one of its own missions the game says "Destroy your enemies". While
//! the plugin judges a match by Warcraft I's rules (`goals.rs`) the box, and the same lines on the
//! match's screen, say what those rules ask for. The words are the port's own.
//!
//! The game has one routine that draws the lines (`HudObjectivesDraw`) and one that says how many
//! rows they take (`HudObjectivesLines`). Both are hooked by the loader's names. In a match that
//! is not judged by the plugin each passes its call on. Otherwise the plugin goes through its own
//! lines the way the game goes through its, with the three drawing routines the game's own code
//! calls there; where they are is read out of that code, after checking that it is the same code.
//!
//! A line whose part of the goal is fulfilled at the moment is drawn in green (since 0.12.0), as the
//! loader does it in Warcraft II's own missions. The text routine takes its colour from the game's
//! drawing context, so that is changed for the one line and put back.

use crate::reads;
use core::ffi::{c_char, c_void, CStr};
use core::sync::atomic::{AtomicBool, AtomicPtr, AtomicU8, AtomicUsize, Ordering};
use std::sync::Mutex;
use crate::goals::Moment;
use w1_formats::mapdata::Goal;
use w2r_abi::{W2rHandle, W2rHost, W2R_OK};

/// Each line there is; a match shows those whose bit is set, in this order.
const LINES: [&CStr; 8] = [
    c"-Build 6 farms",
    c"-Build a barracks",
    c"-Destroy all enemy units and buildings",
    c"-Destroy all enemy units",
    c"-Leave exactly one enemy building standing",
    c"-Rescue Lothar: bring him to the exit",
    c"-Rescue Garona: bring her to the exit",
    c"-Bring one of your units to the exit",
];
const FARMS: u8 = 1 << 0;
const BARRACKS: u8 = 1 << 1;
const DESTROY: u8 = 1 << 2;
const KILL: u8 = 1 << 3;
const LEAVE_ONE: u8 = 1 << 4;
const LOTHAR: u8 = 1 << 5;
const GARONA: u8 = 1 << 6;
const EXIT: u8 = 1 << 7;

/// The lines of a goal. `rescued`: Warcraft I's types of those there are to rescue.
pub fn lines(goal: Goal, rescued: &[u8]) -> u8 {
    if goal.flags & crate::goals::TUTORIAL != 0 {
        return FARMS | BARRACKS;
    }
    let mut lines = 0;
    if goal.flags & crate::goals::LEAVE_ONE != 0 {
        lines |= KILL | LEAVE_ONE;
    } else if goal.flags & crate::goals::DESTROY != 0 {
        lines |= DESTROY;
    }
    if goal.flags & crate::goals::RESCUE != 0 {
        lines |= if rescued.contains(&15) { LOTHAR } else { 0 };
        lines |= if rescued.contains(&18) { GARONA } else { 0 };
    } else if goal.flags & crate::goals::REACH_EXIT != 0 {
        lines |= EXIT;
    }
    lines
}

/// Those of the lines that are fulfilled at this moment, each by its part of the rule that decides
/// the match (`goals::judge`): with all of them green the match is won.
pub fn fulfilled(lines: u8, goal: Goal, m: &Moment) -> u8 {
    let no_men = m.men[1..].iter().all(|n| *n == 0);
    let no_buildings = m.buildings[1..].iter().all(|n| *n == 0);
    let rescued = m.rescued >= goal.rescue_count;
    [
        (FARMS, m.farms >= 6),
        // the hall is one of the houses
        (BARRACKS, m.houses >= 2 && m.hall),
        (DESTROY, no_men && no_buildings),
        (KILL, no_men),
        (LEAVE_ONE, m.buildings[1] == 1),
        (LOTHAR | GARONA, rescued),
        (EXIT, m.at_exit != 0),
    ]
    .into_iter()
    .filter(|(_, done)| *done)
    .fold(0, |all, (line, _)| all | line)
        & lines
}

/// The lines that are shown, each with its bit.
fn chosen(shown: u8) -> impl Iterator<Item = (u8, &'static CStr)> {
    LINES.into_iter().enumerate().map(|(bit, line)| (1 << bit, line)).filter(move |(bit, _)| shown & bit != 0)
}

/// The lines of the match that is being played; none while the game's own are to be shown.
static SHOWN: AtomicU8 = AtomicU8::new(0);

pub fn show(lines: u8) {
    SHOWN.store(lines, Ordering::Release);
}

pub fn shown() -> u8 {
    SHOWN.load(Ordering::Acquire)
}

/// Whether the plugin's lines were counted, which comes before each drawing, since this was asked last.
static COUNTED: AtomicBool = AtomicBool::new(false);

pub fn was_counted() -> bool {
    COUNTED.swap(false, Ordering::AcqRel)
}

/// Held by each test that changes `SHOWN`.
#[cfg(test)]
pub static SHOWN_IN_TESTS: Mutex<()> = Mutex::new(());

/// The lines to be drawn in green.
static DONE: AtomicU8 = AtomicU8::new(0);

/// Says which lines are fulfilled now. The answer: whether that is a change.
pub fn done(lines: u8) -> bool {
    DONE.swap(lines, Ordering::AcqRel) != lines
}

/// The lines in one row, for the log.
pub fn said(shown: u8) -> String {
    chosen(shown).map(|(_, line)| line.to_string_lossy()).collect::<Vec<_>>().join(" ")
}

const DRAW: &str = "HudObjectivesDraw";
const COUNT: &str = "HudObjectivesLines";

/// What each routine does with one line, from its beginning on: the bytes before a call, and the
/// call's own place. The same in builds 1.0.2.2818, 1.0.2.3110 and 1.0.2.3117.
const DRAW_CODE: [(usize, &[u8]); 3] = [
    // push 1; push ecx; movss [esp], xmm1; push [esi+10h]; push eax; push edi; call: rows of a line
    (0x67, &[0x6A, 0x01, 0x51, 0xF3, 0x0F, 0x11, 0x0C, 0x24, 0xFF, 0x76, 0x10, 0x50, 0x57, 0xE8]),
    // mulss xmm0, [ebp+10h]; movss [esp], xmm0; push edi; call: a row of this height, one column
    (0x81, &[0xF3, 0x0F, 0x59, 0x45, 0x10, 0xF3, 0x0F, 0x11, 0x04, 0x24, 0x57, 0xE8]),
    // mov eax, [esi]; push eax; push edi; call: the text, wrapped
    (0x95, &[0x8B, 0x06, 0x50, 0x57, 0xE8]),
];
const COUNT_CODE: [(usize, &[u8]); 1] = [(0x67, &[0x51, 0xF3, 0x0F, 0x11, 0x04, 0x24, 0xFF, 0x76, 0x10, 0x50, 0xFF, 0x75, 0x08, 0xE8])];
/// How much of a routine has to be read for that.
const CODE_BYTES: usize = 0xA0;

/// The text routine hands its work to another one: push edx; call.
const TEXT_CODE: [(usize, &[u8]); 1] = [(0x18, &[0x52, 0xE8])];
/// And that one takes the colour from the context: mov eax, [ebp+8]; mov ecx, [eax+20Ch]; push ecx.
const COLOUR_CODE: [u8; 10] = [0x8B, 0x45, 0x08, 0x8B, 0x88, 0x0C, 0x02, 0x00, 0x00, 0x51];
const COLOUR_CODE_AT: usize = 0x0B;
const TEXT_COLOUR: usize = 0x20C;
/// The loader's green, as near as a picture of it tells: red, green and blue from the low byte up.
const GREEN: u32 = 0x0089_CD7D;
const OPACITY: u32 = 0xFF00_0000;

/// Whether the text routine takes its colour from the known place.
fn colour_known(text: usize, read: impl Fn(usize, usize) -> Option<Vec<u8>>) -> bool {
    let inner = read(text, 0x20).and_then(|body| calls(text, &body, &TEXT_CODE));
    inner.and_then(|[at]| read(at + COLOUR_CODE_AT, COLOUR_CODE.len())).is_some_and(|code| code == COLOUR_CODE)
}

/// Whether lines can be drawn in green.
static COLOURS: AtomicBool = AtomicBool::new(false);

/// Does `draw` with the context's text colour changed to green, as see-through as it was.
///
/// # Safety
/// `ctx` is the game's drawing context.
unsafe fn in_green(ctx: *mut c_void, draw: impl FnOnce()) {
    let colour = unsafe { ctx.cast::<u8>().add(TEXT_COLOUR) }.cast::<u32>();
    let before = unsafe { colour.read_unaligned() };
    unsafe { colour.write_unaligned(before & OPACITY | GREEN) };
    draw();
    unsafe { colour.write_unaligned(before) };
}

/// Where a routine's calls go, if its code is the known one.
fn calls<const N: usize>(at: usize, body: &[u8], code: &[(usize, &[u8]); N]) -> Option<[usize; N]> {
    let mut to = [0; N];
    for (to, (call, bytes)) in to.iter_mut().zip(code) {
        let from = (call + 1).checked_sub(bytes.len())?;
        if body.get(from..call + 1)? != *bytes {
            return None;
        }
        let step = i32::from_le_bytes(body.get(call + 1..call + 5)?.try_into().ok()?);
        *to = (at as u32).wrapping_add(*call as u32 + 5).wrapping_add_signed(step) as usize;
    }
    Some(to)
}

type RowsOf = unsafe extern "C" fn(*mut c_void, *const c_char, i32, f32) -> i32;
type NewRow = unsafe extern "C" fn(*mut c_void, f32, i32);
type Wrapped = unsafe extern "C" fn(*mut c_void, *const c_char);
type Draw = unsafe extern "C" fn(*mut c_void, i32, f32);
type Count = unsafe extern "C" fn(*mut c_void, i32) -> i32;

/// The game's three drawing routines: rows of a line, a new row, the text.
static CALLS: [AtomicUsize; 3] = [const { AtomicUsize::new(0) }; 3];
static NEXT_DRAW: AtomicPtr<c_void> = AtomicPtr::new(core::ptr::null_mut());
static NEXT_COUNT: AtomicPtr<c_void> = AtomicPtr::new(core::ptr::null_mut());

/// The routines' places, once they are known.
fn drawing() -> Option<(RowsOf, NewRow, Wrapped)> {
    let [rows, row, text] = [0, 1, 2].map(|n| CALLS[n].load(Ordering::Acquire));
    if rows == 0 || row == 0 || text == 0 {
        return None;
    }
    // each place was read out of the game's own calls, whose arguments these are (`calls`)
    Some(unsafe { (core::mem::transmute::<usize, RowsOf>(rows), core::mem::transmute::<usize, NewRow>(row), core::mem::transmute::<usize, Wrapped>(text)) })
}

fn rows(of: RowsOf, ctx: *mut c_void, line: &CStr, width: i32) -> i32 {
    unsafe { of(ctx, line.as_ptr(), line.to_bytes().len() as i32, width as f32) }
}

unsafe extern "C" fn draw(ctx: *mut c_void, width: i32, height: f32) {
    let shown = SHOWN.load(Ordering::Acquire);
    match drawing() {
        Some((of, row, text)) if shown != 0 => {
            let green = if COLOURS.load(Ordering::Acquire) && !ctx.is_null() { DONE.load(Ordering::Acquire) } else { 0 };
            for (bit, line) in chosen(shown) {
                unsafe {
                    row(ctx, rows(of, ctx, line, width) as f32 * height, 1);
                    if green & bit != 0 {
                        in_green(ctx, || text(ctx, line.as_ptr()));
                    } else {
                        text(ctx, line.as_ptr());
                    }
                }
            }
        }
        _ => {
            let next = NEXT_DRAW.load(Ordering::Acquire);
            if !next.is_null() {
                unsafe { core::mem::transmute::<*mut c_void, Draw>(next)(ctx, width, height) }
            }
        }
    }
}

unsafe extern "C" fn count(ctx: *mut c_void, width: i32) -> i32 {
    let shown = SHOWN.load(Ordering::Acquire);
    match drawing() {
        Some((of, _, _)) if shown != 0 => {
            COUNTED.store(true, Ordering::Release);
            crate::hudlines::put_back();
            chosen(shown).map(|(_, line)| rows(of, ctx, line, width)).sum()
        }
        _ => {
            let next = NEXT_COUNT.load(Ordering::Acquire);
            if next.is_null() {
                return 0;
            }
            unsafe { core::mem::transmute::<*mut c_void, Count>(next)(ctx, width) }
        }
    }
}

static HOOKS: Mutex<Vec<W2rHandle>> = Mutex::new(Vec::new());

/// Takes both hooks in or out. `None` where nothing was to be done.
pub fn set(h: &W2rHost, wanted: bool) -> Option<Result<String, String>> {
    let mut held = HOOKS.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    if wanted && held.is_empty() {
        return Some(put_in(h, &mut held).map_err(|why| {
            take_out(h, &mut held);
            format!("objectives: the box keeps the game's own text: {why}")
        }));
    }
    if !wanted && !held.is_empty() {
        take_out(h, &mut held);
        return Some(if held.is_empty() { Ok("objectives: the hooks are taken out".to_string()) } else { Err("objectives: a hook could not be taken out".to_string()) });
    }
    None
}

fn take_out(h: &W2rHost, held: &mut Vec<W2rHandle>) {
    held.retain(|made| unsafe { (h.hook_remove)(h.token, *made) } != W2R_OK);
}

fn put_in(h: &W2rHost, held: &mut Vec<W2rHandle>) -> Result<String, String> {
    if !cfg!(target_arch = "x86") {
        return Err("only in the 32-bit game".to_string());
    }
    let place = |name: &str| crate::address(h, name).ok_or_else(|| format!("the loader does not give {name}"));
    let (draw_at, count_at) = (place(DRAW)?, place(COUNT)?);
    let body = |at| crate::read_at(at, CODE_BYTES).ok_or("the game's code could not be read");
    let found = calls(draw_at, &body(draw_at)?, &DRAW_CODE).zip(calls(count_at, &body(count_at)?, &COUNT_CODE));
    let Some((to, _)) = found.filter(|(to, [same])| to[0] == *same) else {
        return Err("this build of the game draws them in another way".to_string());
    };
    for (at, to) in CALLS.iter().zip(to) {
        at.store(to, Ordering::Release);
    }
    let colours = colour_known(to[2], crate::read_at);
    COLOURS.store(colours, Ordering::Release);
    // the count goes in first: a box measured for the plugin's lines is never drawn too small
    held.push(reads::hook(h, COUNT, count as Count as *mut c_void, &NEXT_COUNT).map_err(|why| format!("{COUNT}: {why}"))?);
    held.push(reads::hook(h, DRAW, draw as Draw as *mut c_void, &NEXT_DRAW).map_err(|why| format!("{DRAW}: {why}"))?);
    let green = if colours { "a fulfilled line is green" } else { "all in one colour: this build of the game takes it from another place" };
    Ok(format!("objectives: on the port's maps the box says what Warcraft I's rules ask for; {green}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_kind_of_goal_has_its_lines() {
        let said = |flags, rescued: &[u8]| said(lines(Goal { flags, rescue_count: rescued.len() as u16 }, rescued));
        assert_eq!(said(0x01, &[]), "-Build 6 farms -Build a barracks");
        assert_eq!(said(0x02, &[]), "-Destroy all enemy units and buildings");
        assert_eq!(said(0x42, &[]), said(0x02, &[]));
        assert_eq!(said(0x12, &[]), "-Destroy all enemy units -Leave exactly one enemy building standing");
        assert_eq!(said(0x04, &[15]), "-Rescue Lothar: bring him to the exit");
        assert_eq!(said(0x06, &[18]), "-Destroy all enemy units and buildings -Rescue Garona: bring her to the exit");
        assert_eq!(said(0x80, &[]), "-Bring one of your units to the exit");
    }

    /// Every moment there can be, by small numbers: all lines are green exactly when the match is won.
    #[test]
    fn all_lines_are_green_exactly_when_the_match_is_won() {
        use crate::goals::{judge, Verdict};
        let (mut won, mut some) = (0, 0);
        for (flags, rescued) in [(0x01, &[][..]), (0x02, &[]), (0x42, &[]), (0x12, &[]), (0x04, &[15]), (0x06, &[18]), (0x80, &[])] {
            let goal = Goal { flags, rescue_count: rescued.len() as u16 };
            let asked = lines(goal, rescued);
            for n in 0..3 * 3 * 2 * 2 * 3 * 2 * 2 * 2u32 {
                let mut left = n;
                let mut pick = |of: u32| { let one = left % of; left /= of; one as u16 };
                let m = Moment {
                    men: [5, pick(3), 0, pick(2)],
                    buildings: [4, pick(3), pick(2), 0],
                    houses: pick(3),
                    hall: pick(2) == 1,
                    farms: 5 + pick(2),
                    rescued: pick(2),
                    at_exit: 1,
                    workers: 1,
                    gold: 1000,
                    lumber: 1000,
                    ..Moment::default()
                };
                let m = Moment { at_exit: m.rescued, ..m };
                let green = fulfilled(asked, goal, &m);
                // Warcraft I looks only at player 1's buildings where one is to be left
                assert_eq!(green == asked, judge(goal, &m) == Some(Verdict::Won), "{flags:02x} {m:?}");
                won += u32::from(green == asked);
                some += u32::from(green != 0 && green != asked);
            }
        }
        assert!(won > 0 && some > 0);
    }

    #[test]
    fn a_line_goes_back_when_what_it_asked_for_is_lost() {
        let goal = Goal { flags: 0x01, rescue_count: 0 };
        let m = Moment { farms: 6, houses: 1, hall: true, ..Moment::default() };
        assert_eq!(fulfilled(FARMS | BARRACKS, goal, &m), FARMS);
        assert_eq!(fulfilled(FARMS | BARRACKS, goal, &Moment { farms: 5, houses: 2, ..m }), BARRACKS);
    }

    #[test]
    fn the_colour_is_used_only_where_the_known_code_takes_it() {
        let text = routine(0x5A_F640, &TEXT_CODE, &[0x5A_F490]);
        let good = |at: usize, len: usize| match at {
            0x5A_F640 => Some(text[..len].to_vec()),
            0x5A_F49B => Some(COLOUR_CODE.to_vec()),
            _ => None,
        };
        assert!(colour_known(0x5A_F640, good));
        assert!(!colour_known(0x5A_F640, |at, len| good(at, len).map(|mut b| { if at == 0x5A_F49B { b[5] ^= 4 } b })));
        assert!(!colour_known(0x5A_F640, |_, _| None));
    }

    /// A routine with the known bytes in their places, its calls going to `to`.
    fn routine(at: usize, code: &[(usize, &[u8])], to: &[usize]) -> Vec<u8> {
        let mut body = vec![0x90; CODE_BYTES];
        for ((call, bytes), to) in code.iter().zip(to) {
            body[call + 1 - bytes.len()..call + 1].copy_from_slice(bytes);
            body[call + 1..call + 5].copy_from_slice(&(to.wrapping_sub(at + call + 5) as u32).to_le_bytes());
        }
        body
    }

    #[test]
    fn the_calls_are_read_only_out_of_the_known_code() {
        let to = [0x0062_5EF0, 0x005A_C1C0, 0x005A_F640];
        let mut body = routine(0x0054_5F30, &DRAW_CODE, &to);
        assert_eq!(calls(0x0054_5F30, &body, &DRAW_CODE), Some(to));
        // a hook of somebody else's in the first five bytes does not matter
        body[..5].copy_from_slice(&[0xE9, 1, 2, 3, 4]);
        assert_eq!(calls(0x0054_5F30, &body, &DRAW_CODE), Some(to));
        body[0x80] ^= 1;
        assert_eq!(calls(0x0054_5F30, &body, &DRAW_CODE), None);
        assert_eq!(calls(0x0054_5F30, &body[..0x60], &DRAW_CODE), None);
    }

    /// The whole way through with routines of the test's own in the game's place.
    #[test]
    fn the_box_gets_the_plugins_lines_or_the_games() {
        static DRAWN: Mutex<Vec<String>> = Mutex::new(Vec::new());
        fn note(what: String) {
            DRAWN.lock().unwrap().push(what);
        }
        unsafe extern "C" fn of(_: *mut c_void, text: *const c_char, len: i32, width: f32) -> i32 {
            assert_eq!(unsafe { CStr::from_ptr(text) }.to_bytes().len(), len as usize);
            (len as f32 / width).ceil() as i32
        }
        unsafe extern "C" fn row(_: *mut c_void, height: f32, columns: i32) {
            note(format!("row {height} {columns}"));
        }
        unsafe extern "C" fn text(ctx: *mut c_void, text: *const c_char) {
            let colour = unsafe { ctx.cast::<u8>().add(TEXT_COLOUR).cast::<u32>().read_unaligned() };
            note(format!("{} {colour:08X}", unsafe { CStr::from_ptr(text) }.to_string_lossy()));
        }
        unsafe extern "C" fn own_draw(_: *mut c_void, width: i32, height: f32) {
            note(format!("own {width} {height}"));
        }
        unsafe extern "C" fn own_count(_: *mut c_void, _: i32) -> i32 {
            77
        }
        let _one = SHOWN_IN_TESTS.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
        NEXT_DRAW.store(own_draw as Draw as *mut c_void, Ordering::Release);
        NEXT_COUNT.store(own_count as Count as *mut c_void, Ordering::Release);
        for (at, to) in CALLS.iter().zip([of as RowsOf as usize, row as NewRow as usize, text as Wrapped as usize]) {
            at.store(to, Ordering::Release);
        }
        let mut context = vec![0u8; TEXT_COLOUR + 4];
        context[TEXT_COLOUR..].copy_from_slice(&0x80FF_FFFEu32.to_le_bytes());
        let ctx = context.as_mut_ptr().cast::<c_void>();
        show(FARMS | BARRACKS);
        // where the colour's place is not known, nothing is changed there
        COLOURS.store(false, Ordering::Release);
        assert!(done(FARMS));
        assert!(!done(FARMS));
        unsafe { draw(ctx, 15, 20.0) };
        assert_eq!(DRAWN.lock().unwrap().drain(..).collect::<Vec<_>>(), ["row 20 1", "-Build 6 farms 80FFFFFE", "row 40 1", "-Build a barracks 80FFFFFE"]);
        COLOURS.store(true, Ordering::Release);
        assert_eq!(unsafe { count(ctx, 15) }, 3);
        unsafe { draw(ctx, 15, 20.0) };
        show(0);
        assert_eq!(unsafe { count(ctx, 15) }, 77);
        unsafe { draw(ctx, 15, 20.0) };
        assert_eq!(*DRAWN.lock().unwrap(), ["row 20 1", "-Build 6 farms 8089CD7D", "row 40 1", "-Build a barracks 80FFFFFE", "own 15 20"]);
        done(0);
    }
}
