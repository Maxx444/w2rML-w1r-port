//! Warcraft I's names of units, buildings and buttons where the port is played (since 0.13.0):
//! `names.rs` says which of its texts goes in place of which, and this gives them to the game.
//!
//! The game asks for a text by a key (`LookupLocalized`), and gets the address of it. On the port's
//! maps in single player the hook answers for the keys in the table with Warcraft I's text, read
//! from the player's own Warcraft I Remastered; every other question is passed on. The texts are
//! made once and never let go, since the game may keep the address.
//!
//! Which keys the game asks for is not known from a match yet, so each match's are written down,
//! once each, in the launch's log.

use core::ffi::{c_char, c_void};
use core::sync::atomic::{AtomicBool, AtomicPtr, Ordering};
use std::collections::HashMap;
use std::ffi::CString;
use std::sync::{Mutex, OnceLock};
use w2r_abi::*;

type LookupFn = unsafe extern "C" fn(*const c_char) -> *const c_char;
const LOOKUP: &str = "LookupLocalized";
const LONGEST_KEY: usize = 32;

/// One of Warcraft I's texts, and whether it was asked for in this match.
struct Name {
    text: CString,
    asked: AtomicBool,
}

/// By the game's keys. Made once in a run, and read without a lock.
static NAMES: OnceLock<HashMap<Vec<u8>, Name>> = OnceLock::new();
static NEXT: AtomicPtr<c_void> = AtomicPtr::new(core::ptr::null_mut());
static HOOK: Mutex<Option<W2rHandle>> = Mutex::new(None);

/// Every key of the game's that has a name in place of it.
fn table(strings: &std::collections::BTreeMap<String, String>) -> HashMap<Vec<u8>, Name> {
    let keys = (0..=110).flat_map(|n| [format!("unit_{n}"), format!("unit_{n}_build")]).chain((0..=500).map(|n| format!("stat_txt_{n}")));
    keys.filter_map(|key| Some((crate::names::lookup(&key, strings).and_then(|text| CString::new(text).ok())?, key))).map(|(text, key)| (key.into_bytes(), Name { text, asked: AtomicBool::new(false) })).collect()
}

/// Reads the names, once in a run. Called when the main menu is up, by when the game knows its
/// language, and at the start of a match. The answer is for the log.
pub fn ready(h: &W2rHost) -> Option<String> {
    if NAMES.get().is_some() || lock().is_none() {
        return None;
    }
    let (names, line) = match crate::briefing::with_texts(h, table) {
        Ok(names) => {
            let line = format!("names: {} of the game's texts have Warcraft I's in place of them on the port's maps", names.len());
            (names, line)
        }
        Err(why) => (HashMap::new(), format!("names: the game's own ({why})")),
    };
    NAMES.set(names).is_ok().then_some(line)
}

fn lock() -> std::sync::MutexGuard<'static, Option<W2rHandle>> {
    HOOK.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
}

/// The key, if it can be one of the table's: short, and beginning like one.
///
/// # Safety
///
/// `key` is null or points at a string that ends in a zero byte.
unsafe fn likely<'a>(key: *const c_char) -> Option<&'a [u8]> {
    if key.is_null() || !matches!(unsafe { *key } as u8, b'u' | b's') {
        return None;
    }
    let length = (0..LONGEST_KEY).find(|at| unsafe { *key.add(*at) } == 0)?;
    let key = unsafe { core::slice::from_raw_parts(key.cast::<u8>(), length) };
    (key.starts_with(b"unit_") || key.starts_with(b"stat_txt_")).then_some(key)
}

unsafe extern "C" fn lookup_hook(key: *const c_char) -> *const c_char {
    if crate::swap::port_match() {
        if let Some(name) = unsafe { likely(key) }.and_then(|key| NAMES.get()?.get(key)) {
            name.asked.store(true, Ordering::Relaxed);
            return name.text.as_ptr();
        }
    }
    let next = NEXT.load(Ordering::Acquire);
    if next.is_null() {
        return key;
    }
    unsafe { core::mem::transmute::<*mut c_void, LookupFn>(next)(key) }
}

/// Whether the names are used, for which the loading of maps must be seen.
pub fn on() -> bool {
    lock().is_some()
}

/// Puts the hook in or takes it out. The answer is for the log; nothing where nothing changed.
pub fn set(h: &W2rHost, wanted: bool) -> Option<Result<String, String>> {
    if !wanted {
        let handle = lock().take()?;
        unsafe { (h.hook_remove)(h.token, handle) };
        return Some(Ok("names: the game's own again".to_string()));
    }
    if lock().is_some() || !cfg!(target_arch = "x86") {
        return None;
    }
    Some(match crate::reads::hook(h, LOOKUP, lookup_hook as LookupFn as *mut c_void, &NEXT) {
        Ok(handle) => {
            *lock() = Some(handle);
            Ok("names: Warcraft I's are used on the port's maps in single player".to_string())
        }
        Err(why) => Err(format!("names: the game's own, since {LOOKUP} could not be hooked: {why}")),
    })
}

/// The keys answered in the match that ended, for the log.
pub fn match_ends() -> Option<String> {
    let mut asked: Vec<String> = NAMES.get()?.iter().filter(|(_, name)| name.asked.swap(false, Ordering::Relaxed)).map(|(key, _)| String::from_utf8_lossy(key).into_owned()).collect();
    asked.sort();
    (!asked.is_empty()).then(|| format!("names: {} of Warcraft I's were used in the match: {}", asked.len(), asked.join(" ")))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;
    use std::ffi::CStr;

    #[test]
    fn the_table_has_both_kinds_of_keys() {
        let strings = BTreeMap::from([("unit_human_footman_name".to_string(), "Walker".to_string()), ("tooltip_train_footman".into(), "Hire a walker".into())]);
        let made = table(&strings);
        let says = |key: &str| made.get(key.as_bytes()).map(|name| name.text.to_str().unwrap());
        assert_eq!((says("unit_0"), says("stat_txt_2")), (Some("Walker"), Some("Walker")));
        assert_eq!((says("unit_0_build"), says("stat_txt_283")), (Some("Hire a walker"), Some("Hire a walker")));
        assert_eq!(made.len(), 4);
    }

    #[test]
    fn only_likely_keys_are_looked_up() {
        let likely = |key: &CStr| unsafe { likely(key.as_ptr()) }.map(<[u8]>::len);
        assert_eq!(likely(c"unit_12_build"), Some(13));
        assert_eq!(likely(c"stat_txt_9"), Some(10));
        for other in [c"", c"u", c"units", c"start", c"campaign", c"unit_0123456789012345678901234567890"] {
            assert_eq!(likely(other), None, "{other:?}");
        }
        assert_eq!(unsafe { super::likely(core::ptr::null()) }, None);
    }
}
