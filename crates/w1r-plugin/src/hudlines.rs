//! The goal's lines on the match's own screen, at the top left beside the side panel (since 0.19.0).
//!
//! The game draws them there only in its own missions: for a map started as a custom scenario a
//! flag (`HudNoObjectives`) says that there are none. That flag is asked in other places too, so
//! it is not simply changed: it is lifted while the screen's last part is drawn, and put back
//! before the routine that draws the screen returns. What is then drawn are the lines of
//! `objectives.rs`. The game's two other conditions stay: none in a match with other players, and
//! none where the player chose to hide them in the game's options.
//!
//! The loader draws this screen with a routine of its own in the game's place. Both ask the same
//! flag at the same point, after the command buttons, so this works with either.

use crate::{journal, objectives, reads};
use crate::journal::Area;
use core::ffi::c_void;
use core::sync::atomic::{AtomicBool, AtomicPtr, AtomicU8, AtomicUsize, Ordering};
use std::sync::Mutex;
use w2r_abi::{W2rHandle, W2rHost, W2R_OK};

const SCREEN: &str = "BuildInMatchHud";
const BUTTONS: &str = "HudCommandButtons";
const FLAG: &str = "HudNoObjectives";

type Screen = unsafe extern "C" fn(i32);
type Buttons = unsafe extern "C" fn(i32) -> *mut c_void;

static NEXT_SCREEN: AtomicPtr<c_void> = AtomicPtr::new(core::ptr::null_mut());
static NEXT_BUTTONS: AtomicPtr<c_void> = AtomicPtr::new(core::ptr::null_mut());
/// Where the flag is; 0 while that is not known.
static FLAG_AT: AtomicUsize = AtomicUsize::new(0);
/// What the flag was before it was lifted; 0 while it is not lifted.
static LIFTED: AtomicU8 = AtomicU8::new(0);
/// Whether the screen is being drawn right now.
static DRAWING: AtomicBool = AtomicBool::new(false);
/// Whether the command buttons were drawn in this frame, which is where the flag is lifted.
static BUTTONS_SEEN: AtomicBool = AtomicBool::new(false);
/// Whether this match's line for the log is written.
static TOLD: AtomicBool = AtomicBool::new(false);

fn flag() -> Option<*mut u8> {
    let at = FLAG_AT.load(Ordering::Acquire);
    (at != 0).then_some(at as *mut u8)
}

fn lift() {
    let Some(flag) = flag().filter(|_| objectives::shown() != 0) else { return };
    let was = unsafe { flag.read_volatile() };
    if was != 0 {
        LIFTED.store(was, Ordering::Release);
        unsafe { flag.write_volatile(0) };
    }
}

/// Gives the flag back what it was. Also called once the lines are counted: by then it has been asked.
pub fn put_back() {
    let was = LIFTED.swap(0, Ordering::AcqRel);
    if let Some(flag) = flag().filter(|_| was != 0) {
        unsafe { flag.write_volatile(was) };
    }
}

unsafe extern "C" fn screen(view: i32) {
    // one that did not come back to its end leaves nothing behind
    put_back();
    let next = NEXT_SCREEN.load(Ordering::Acquire);
    if next.is_null() {
        return;
    }
    let _ = objectives::was_counted();
    BUTTONS_SEEN.store(false, Ordering::Release);
    DRAWING.store(true, Ordering::Release);
    unsafe { core::mem::transmute::<*mut c_void, Screen>(next)(view) };
    DRAWING.store(false, Ordering::Release);
    put_back();
    if objectives::shown() == 0 {
        TOLD.store(false, Ordering::Release);
    } else if !TOLD.swap(true, Ordering::AcqRel) {
        let drawn = match (objectives::was_counted(), BUTTONS_SEEN.load(Ordering::Acquire)) {
            (true, _) => "drawn",
            (false, true) => "not drawn: hidden in the game's options, or a match with others",
            (false, false) => "not drawn: the command buttons were not seen, so the flag was not lifted",
        };
        let now = flag().map(|flag| unsafe { flag.read_volatile() });
        journal::match_note(Area::Match, &format!("goals: the lines on the match's screen are {drawn}; the game's flag against them is {now:?} again"));
    }
}

unsafe extern "C" fn buttons(view: i32) -> *mut c_void {
    let next = NEXT_BUTTONS.load(Ordering::Acquire);
    if next.is_null() {
        return core::ptr::null_mut();
    }
    let hovered = unsafe { core::mem::transmute::<*mut c_void, Buttons>(next)(view) };
    // not before: a button that was clicked may start something that asks the flag
    if DRAWING.load(Ordering::Acquire) {
        BUTTONS_SEEN.store(true, Ordering::Release);
        lift();
    }
    hovered
}

static HOOKS: Mutex<Vec<W2rHandle>> = Mutex::new(Vec::new());

/// Takes the hooks in or out. `None` where nothing was to be done.
pub fn set(h: &W2rHost, wanted: bool) -> Option<Result<String, String>> {
    let mut held = HOOKS.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    if wanted == !held.is_empty() {
        return None;
    }
    if wanted {
        return Some(put_in(h, &mut held).map_err(|why| {
            take_out(h, &mut held);
            format!("objectives: no lines on the match's screen: {why}")
        }));
    }
    take_out(h, &mut held);
    Some(if held.is_empty() { Ok("objectives: the match's screen is the game's own again".to_string()) } else { Err("objectives: a hook of the match's screen could not be taken out".to_string()) })
}

fn take_out(h: &W2rHost, held: &mut Vec<W2rHandle>) {
    held.retain(|made| unsafe { (h.hook_remove)(h.token, *made) } != W2R_OK);
    put_back();
}

fn put_in(h: &W2rHost, held: &mut Vec<W2rHandle>) -> Result<String, String> {
    if !cfg!(target_arch = "x86") {
        return Err("only in the 32-bit game".to_string());
    }
    let at = crate::address(h, FLAG).ok_or_else(|| format!("the loader does not give {FLAG}"))?;
    // the flag is 0 or 1; anything else there is something else
    if !crate::read_at(at, 1).is_some_and(|byte| byte[0] <= 1) {
        return Err(format!("{FLAG} is not the flag it should be"));
    }
    FLAG_AT.store(at, Ordering::Release);
    held.push(reads::hook(h, SCREEN, screen as Screen as *mut c_void, &NEXT_SCREEN).map_err(|why| format!("{SCREEN}: {why}"))?);
    held.push(reads::hook(h, BUTTONS, buttons as Buttons as *mut c_void, &NEXT_BUTTONS).map_err(|why| format!("{BUTTONS}: {why}"))?);
    Ok("objectives: on the port's maps the lines are on the match's screen too".to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The whole way through with stand-ins: a screen that asks the flag after its buttons.
    #[test]
    fn the_flag_is_lifted_only_for_the_lines_and_always_put_back() {
        static GAME_FLAG: AtomicU8 = AtomicU8::new(1);
        /// What the flag was at the buttons, and where the lines are drawn.
        static SEEN: Mutex<Vec<(&str, u8)>> = Mutex::new(Vec::new());
        fn see(place: &'static str) {
            SEEN.lock().unwrap().push((place, GAME_FLAG.load(Ordering::SeqCst)));
        }
        unsafe extern "C" fn own_buttons(_: i32) -> *mut c_void {
            see("buttons");
            7 as *mut c_void
        }
        unsafe extern "C" fn own_screen(view: i32) {
            if view == 9 {
                return; // a frame that is skipped
            }
            assert_eq!(unsafe { buttons(view) } as usize, 7);
            see("lines");
        }
        let _one = objectives::SHOWN_IN_TESTS.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
        NEXT_SCREEN.store(own_screen as Screen as *mut c_void, Ordering::Release);
        NEXT_BUTTONS.store(own_buttons as Buttons as *mut c_void, Ordering::Release);
        FLAG_AT.store(GAME_FLAG.as_ptr() as usize, Ordering::Release);
        let frame = |view, lines, before: u8| {
            objectives::show(lines);
            GAME_FLAG.store(before, Ordering::SeqCst);
            unsafe { screen(view) };
            assert_eq!(GAME_FLAG.load(Ordering::SeqCst), before);
            std::mem::take(&mut *SEEN.lock().unwrap())
        };
        // a match the plugin judges; one it does not; one of the game's own missions; a skipped frame
        assert_eq!(frame(0, 3, 1), [("buttons", 1), ("lines", 0)]);
        assert_eq!(frame(1, 0, 1), [("buttons", 1), ("lines", 1)]);
        assert_eq!(frame(0, 3, 0), [("buttons", 0), ("lines", 0)]);
        assert_eq!(frame(9, 3, 1), []);
        // the buttons drawn from anywhere else change nothing
        unsafe { buttons(0) };
        assert_eq!(GAME_FLAG.load(Ordering::SeqCst), 1);
        // a frame that broke off after the lifting is made good by the next
        LIFTED.store(1, Ordering::Release);
        GAME_FLAG.store(0, Ordering::SeqCst);
        unsafe { screen(9) };
        assert_eq!(GAME_FLAG.load(Ordering::SeqCst), 1);
        objectives::show(0);
        FLAG_AT.store(0, Ordering::Release);
    }
}
