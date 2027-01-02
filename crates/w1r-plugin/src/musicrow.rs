//! Warcraft I's music in the game's own list "Music Version" on the Sound page (since 0.19.1).
//!
//! The Mod Loader draws that list with the game's four routines for a drop-down list: begin, one entry,
//! close, end. They are hooked by the loader's names, together with the one for a label, which tells the
//! list from the page's others: the game's word for it stands right before it. For this one list
//!
//! - the closed list names the plugin's entry while one of those is chosen;
//! - it is opened higher, and before its end the plugin's three entries are drawn like the loader's two. So it has
//!   Classic, Remastered, Warcraft I Classic, Warcraft I Remastered and Random (since 0.21.0, seq 493 to 502);
//! - a pick of one of those is the plugin's to keep (`music::pick`), and a pick of one of the game's
//!   own, which the loader keeps as ever, gives the music back to the game.
//!
//! Every other list is passed on as it is.

use crate::music::{self, Pick, Version};
use core::ffi::{c_char, c_void, CStr};
use core::sync::atomic::{AtomicBool, AtomicI32, AtomicPtr, AtomicUsize, Ordering};
use std::ffi::CString;
use std::sync::Mutex;
use w2r_abi::{W2rHandle, W2rHost, W2R_OK, W2R_LOG_WARN};

type LabelFn = unsafe extern "C" fn(*mut c_void, *const c_char, i32);
type BeginFn = unsafe extern "C" fn(*mut c_void, *const c_char, i32, f32, f32) -> i32;
type ItemFn = unsafe extern "C" fn(*mut c_void, *const c_char, i32) -> i32;
type EndFn = unsafe extern "C" fn(*mut c_void);
type WordsFn = unsafe extern "C" fn(*const c_char) -> *const c_char;

static NEXT_LABEL: AtomicPtr<c_void> = AtomicPtr::new(core::ptr::null_mut());
static NEXT_BEGIN: AtomicPtr<c_void> = AtomicPtr::new(core::ptr::null_mut());
static NEXT_ITEM: AtomicPtr<c_void> = AtomicPtr::new(core::ptr::null_mut());
static NEXT_END: AtomicPtr<c_void> = AtomicPtr::new(core::ptr::null_mut());
/// The routine that closes a list, and the one for the game's words.
static CLOSE: AtomicUsize = AtomicUsize::new(0);
static WORDS: AtomicUsize = AtomicUsize::new(0);

/// The loader's window for the options.
#[cfg(any(target_arch = "x86", test))]
const WINDOW: &[u8] = b"w2r_settings";
const TITLE: &CStr = c"option_musicversion_title";
/// The entries that are added, in their order, and the game's words for them: those of its own two versions, which Warcraft
/// I's use as well, and the one that the screen for custom scenarios has for a choice by chance.
const NAMES: [(Pick, &CStr); 3] =
    [(Pick::Only(Version::Classic), c"option_musicversion_dos"), (Pick::Only(Version::Remastered), c"option_musicversion_remastered"), (Pick::Random, c"customscenario_random")];
/// What the loader adds to the height of a list's entries.
const AROUND: f32 = 40.0;

/// The options are being drawn.
static IN_OPTIONS: AtomicBool = AtomicBool::new(false);
/// The label drawn last was this list's.
static NAMED: AtomicBool = AtomicBool::new(false);
/// This list is open and being filled.
static OPEN: AtomicBool = AtomicBool::new(false);
/// How the loader has the list's texts stand.
static ALIGN: AtomicI32 = AtomicI32::new(0);
static TOLD: AtomicBool = AtomicBool::new(false);

/// The game has begun a window: for every one of them.
#[cfg(any(target_arch = "x86", test))]
pub fn window(name: &[u8]) {
    IN_OPTIONS.store(name == WINDOW, Ordering::Release);
    NAMED.store(false, Ordering::Release);
    OPEN.store(false, Ordering::Release);
}

fn word(name: &CStr) -> Option<CString> {
    let words = WORDS.load(Ordering::Acquire);
    if words == 0 {
        return None;
    }
    let text = unsafe { core::mem::transmute::<usize, WordsFn>(words)(name.as_ptr()) };
    (!text.is_null()).then(|| unsafe { CStr::from_ptr(text) }.to_owned())
}

/// What an added entry is called, in the game's language.
fn entry(pick: Pick) -> Option<CString> {
    let (_, name) = NAMES.iter().find(|(of, _)| *of == pick)?;
    let name = word(name)?;
    match pick {
        Pick::Only(_) => CString::new([b"Warcraft I ", name.as_bytes()].concat()).ok(),
        Pick::Random => Some(name),
    }
}

/// Draws the added entries, each a row like the loader's.
unsafe fn add(context: *mut c_void) -> Option<Pick> {
    let next = NEXT_ITEM.load(Ordering::Acquire);
    if next.is_null() || CLOSE.load(Ordering::Acquire) == 0 {
        return None;
    }
    let mut pressed = None;
    for (pick, _) in NAMES {
        let Some(name) = entry(pick) else { continue };
        if unsafe { core::mem::transmute::<*mut c_void, ItemFn>(next)(context, name.as_ptr(), ALIGN.load(Ordering::Acquire)) } != 0 {
            pressed = Some(pick);
        }
    }
    pressed
}

/// Whether a label is the list's: the title, or the title behind the page's name when the player searches.
fn names_it(label: &[u8], title: &[u8]) -> bool {
    !title.is_empty() && (label == title || label.strip_suffix(title).is_some_and(|before| before.ends_with(b" / ")))
}

/// The height of the list with the added entries, each of the same height as its own two.
fn higher(height: f32) -> f32 {
    height + (height - AROUND).max(0.0) / 2.0 * NAMES.len() as f32
}

unsafe extern "C" fn label(context: *mut c_void, text: *const c_char, align: i32) {
    if IN_OPTIONS.load(Ordering::Acquire) && !text.is_null() {
        let named = word(TITLE).is_some_and(|title| names_it(unsafe { CStr::from_ptr(text) }.to_bytes(), title.as_bytes()));
        NAMED.store(named, Ordering::Release);
    }
    let next = NEXT_LABEL.load(Ordering::Acquire);
    if !next.is_null() {
        unsafe { core::mem::transmute::<*mut c_void, LabelFn>(next)(context, text, align) }
    }
}

unsafe extern "C" fn begin(context: *mut c_void, text: *const c_char, align: i32, width: f32, height: f32) -> i32 {
    let next = NEXT_BEGIN.load(Ordering::Acquire);
    if next.is_null() {
        return 0;
    }
    let next = unsafe { core::mem::transmute::<*mut c_void, BeginFn>(next) };
    OPEN.store(false, Ordering::Release);
    // the next list has a label of its own
    let ours = NAMED.swap(false, Ordering::AcqRel) && IN_OPTIONS.load(Ordering::Acquire) && music::to_be_had();
    if !ours {
        return unsafe { next(context, text, align, width, height) };
    }
    let chosen = music::shown().and_then(entry);
    let text = chosen.as_ref().map_or(text, |name| name.as_ptr());
    let open = unsafe { next(context, text, align, width, higher(height)) };
    OPEN.store(open != 0, Ordering::Release);
    ALIGN.store(align, Ordering::Release);
    if !TOLD.swap(true, Ordering::AcqRel) {
        crate::journal::note(crate::journal::Area::Plugin, "music: the game's list \"Music Version\" has five entries");
    }
    open
}

unsafe extern "C" fn item(context: *mut c_void, text: *const c_char, align: i32) -> i32 {
    let next = NEXT_ITEM.load(Ordering::Acquire);
    if next.is_null() {
        return 0;
    }
    let pressed = unsafe { core::mem::transmute::<*mut c_void, ItemFn>(next)(context, text, align) };
    if pressed != 0 && OPEN.load(Ordering::Acquire) && music::shown().is_some() {
        if let Some(h) = crate::host() {
            music::pick(h, None);
        }
    }
    pressed
}

unsafe extern "C" fn end(context: *mut c_void) {
    if OPEN.swap(false, Ordering::AcqRel) {
        if let Some(pick) = unsafe { add(context) } {
            unsafe { core::mem::transmute::<usize, EndFn>(CLOSE.load(Ordering::Acquire))(context) };
            if let Some(h) = crate::host() {
                music::pick(h, Some(pick));
            }
        }
    }
    let next = NEXT_END.load(Ordering::Acquire);
    if !next.is_null() {
        unsafe { core::mem::transmute::<*mut c_void, EndFn>(next)(context) }
    }
}

static HOOKS: Mutex<Vec<W2rHandle>> = Mutex::new(Vec::new());

/// Puts the hooks in, and says whether the choice is now made in the game's list.
pub fn begins(h: &W2rHost) -> Result<(), String> {
    if !cfg!(target_arch = "x86") {
        return Err("only in the 32-bit game".to_string());
    }
    let place = |name: &str| crate::address(h, name).ok_or_else(|| format!("the loader does not give {name}"));
    CLOSE.store(place("ComboClose")?, Ordering::Release);
    WORDS.store(place("LookupLocalized")?, Ordering::Release);
    let hooks: [(&str, *mut c_void, &AtomicPtr<c_void>); 4] = [
        ("DrawLabel", label as LabelFn as *mut c_void, &NEXT_LABEL),
        ("ComboItem", item as ItemFn as *mut c_void, &NEXT_ITEM),
        ("ComboEnd", end as EndFn as *mut c_void, &NEXT_END),
        // last: without it none of the others does anything
        ("ComboBegin", begin as BeginFn as *mut c_void, &NEXT_BEGIN),
    ];
    for (name, detour, next) in hooks {
        match crate::reads::hook(h, name, detour, next) {
            Ok(made) => HOOKS.lock().unwrap_or_else(|poisoned| poisoned.into_inner()).push(made),
            Err(why) => {
                ends(h);
                return Err(format!("could not hook {name}: {why}"));
            }
        }
    }
    Ok(())
}

pub fn ends(h: &W2rHost) {
    let mut held = HOOKS.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    held.retain(|made| unsafe { (h.hook_remove)(h.token, *made) } != W2R_OK);
    if !held.is_empty() {
        crate::log(h, W2R_LOG_WARN, &format!("music: {} of the hooks for the list \"Music Version\" could not be taken out", held.len()));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_lists_own_label_names_it() {
        assert!(names_it(b"Music Version", b"Music Version"));
        assert!(names_it(b"Sound / Music Version", b"Music Version"));
        assert!(!names_it(b"Music Volume", b"Music Version"));
        assert!(!names_it(b"Old Music Version", b"Music Version"));
        assert!(!names_it(b"anything", b""));
    }

    /// The loader's page with stand-ins for the game's routines: another list, this one closed and open.
    #[test]
    fn the_list_has_five_entries_in_their_order_and_the_others_have_not() {
        static DRAWN: Mutex<Vec<String>> = Mutex::new(Vec::new());
        fn note(what: &str, text: *const c_char) {
            DRAWN.lock().unwrap().push(format!("{what} {}", unsafe { CStr::from_ptr(text) }.to_string_lossy()));
        }
        unsafe extern "C" fn own_begin(_: *mut c_void, text: *const c_char, _: i32, _: f32, height: f32) -> i32 {
            note(&format!("begin {height}"), text);
            1
        }
        unsafe extern "C" fn own_item(_: *mut c_void, text: *const c_char, align: i32) -> i32 {
            note(&format!("item {align}"), text);
            0
        }
        unsafe extern "C" fn own_end(_: *mut c_void) {
            note("end", c"".as_ptr());
        }
        unsafe extern "C" fn words(name: *const c_char) -> *const c_char {
            match unsafe { CStr::from_ptr(name) } {
                name if name == TITLE => c"Title".as_ptr(),
                name if name == NAMES[1].1 => c"New".as_ptr(),
                name if name == NAMES[2].1 => c"By chance".as_ptr(),
                _ => c"Old".as_ptr(),
            }
        }
        NEXT_BEGIN.store(own_begin as BeginFn as *mut c_void, Ordering::Release);
        NEXT_ITEM.store(own_item as ItemFn as *mut c_void, Ordering::Release);
        NEXT_END.store(own_end as EndFn as *mut c_void, Ordering::Release);
        CLOSE.store(own_end as EndFn as usize, Ordering::Release);
        WORDS.store(words as WordsFn as usize, Ordering::Release);
        music::had_in_tests(true);
        let list = |label_text: &CStr| {
            let none = core::ptr::null_mut();
            unsafe {
                label(none, label_text.as_ptr(), 17);
                begin(none, c"New".as_ptr(), 17, 600.0, 260.0);
                item(none, c"Old".as_ptr(), 17);
                item(none, c"New".as_ptr(), 17);
                end(none);
            }
            std::mem::take(&mut *DRAWN.lock().unwrap())
        };
        let plain = ["begin 260 New", "item 17 Old", "item 17 New", "end "];
        assert_eq!(list(c"Title"), plain); // not in the options
        window(WINDOW);
        assert_eq!(list(c"Graphics"), plain);
        assert_eq!(list(c"Title"), ["begin 590 New", "item 17 Old", "item 17 New", "item 17 Warcraft I Old", "item 17 Warcraft I New", "item 17 By chance", "end "]);
        // a list after it that has no label is not taken for it
        unsafe { begin(core::ptr::null_mut(), c"New".as_ptr(), 17, 600.0, 260.0) };
        assert_eq!(std::mem::take(&mut *DRAWN.lock().unwrap()), ["begin 260 New"]);
        music::had_in_tests(false);
        assert_eq!(list(c"Title"), plain);
        window(b"main_menu");
    }
}
