//! Warcraft I's loading picture on the port's maps (since 0.10.0).
//!
//! While a map loads the game shows `Backgrounds/loadscreen.png`, which it opens through
//! `StbiLoad`. On a map that gets Warcraft I's pictures (`swap::active`) it gets the player's own
//! Warcraft I Remastered's instead (`x86\data\hd\backgrounds\LoadScreen.png`), read where it lies.
//! It is not copied, and neither game's files are touched.
//!
//! **Only where nothing else changes that picture** (Maxx444, 2026-12-30). Another plugin may swap
//! the file, or answer the game's asking with a picture of its own. Both are seen in one way: the
//! picture is first taken as it would be shown without this plugin, and its pixels are compared
//! with those of Warcraft II's own. Anything else stays, and the log says so.
//!
//! The game asks for the picture for its own campaigns too, and there before the map is known,
//! so only what is asked for while a map begins to load (`GameMapInit`) counts.

use crate::reads::{FreeFn, PictureFn};
use core::ffi::c_char;
use core::sync::atomic::{AtomicBool, Ordering};
use std::ffi::{CStr, CString};
use std::path::Path;
use std::sync::Mutex;

const SIZE: (i32, i32) = (3840, 2160);
/// The pixels of Warcraft II's own picture, in four channels (game builds 1.0.2.3110 and 3117).
const STOCK: u64 = 0x2F81_61B0_C8F2_0330;

/// A number for a picture's pixels: the same for the same picture (FNV-1a, eight bytes a step).
fn fingerprint(pixels: &[u8]) -> u64 {
    let (words, rest) = pixels.as_chunks::<8>();
    let step = |h: u64, word: u64| (h ^ word).wrapping_mul(0x0000_0100_0000_01B3);
    let h = words.iter().fold(0xCBF2_9CE4_8422_2325, |h, word| step(h, u64::from_le_bytes(*word)));
    rest.iter().fold(h, |h, byte| step(h, u64::from(*byte)))
}

/// Whether a path of the game's, made comparable (`swap::normal`), is the loading picture's.
pub fn is_it(asked: &str) -> bool {
    asked.strip_suffix("backgrounds/loadscreen.png").is_some_and(|before| before.is_empty() || before.ends_with('/'))
}

/// Warcraft I's picture, as the game's routine takes a path; or why there is none.
static PICTURE: Mutex<Result<CString, &'static str>> = Mutex::new(Err("not looked for yet"));
/// A map is beginning to load.
static LOADING: AtomicBool = AtomicBool::new(false);

fn usable(file: &Path) -> Result<CString, &'static str> {
    if !file.is_file() {
        return Err("Warcraft I Remastered has no loading picture where it should be");
    }
    // the game opens files by names in its own code page: only plain letters are sure to arrive
    let name = file.to_str().filter(|name| name.is_ascii() && name.len() <= 250).ok_or("the path to Warcraft I Remastered is too long or has letters the game's routine may not take")?;
    CString::new(name).map_err(|_| "the path to Warcraft I Remastered cannot be used")
}

/// Looks for Warcraft I's picture. Called with the hooks' setting up, not from a hook. The
/// answer is for the log.
pub fn look() -> String {
    let found = crate::briefing::w1_data().ok_or("Warcraft I Remastered was not found on this computer").and_then(|data| usable(&data.join("hd").join("backgrounds").join("LoadScreen.png")));
    let line = match &found {
        Ok(_) => "loading picture: Warcraft I's is shown on the maps that get its pictures, unless something else changes the game's".to_string(),
        Err(why) => format!("loading picture: the game's own ({why})"),
    };
    *PICTURE.lock().unwrap_or_else(|poisoned| poisoned.into_inner()) = found;
    line
}

/// For the map-init hook: a map begins to load, or has loaded.
pub fn loading(now: bool) {
    LOADING.store(now, Ordering::Release);
}

/// Warcraft I's picture, if it is to be shown for what the game asks for now.
pub fn wanted(asked: &[u8]) -> Option<CString> {
    if !LOADING.load(Ordering::Acquire) || !crate::swap::active() || !is_it(&crate::swap::normal(asked)) {
        return None;
    }
    PICTURE.lock().unwrap_or_else(|poisoned| poisoned.into_inner()).as_ref().ok().cloned()
}

/// A picture of the game's routine's, and what it said of it.
#[derive(Clone, Copy)]
pub struct Loaded {
    pub pixels: *mut u8,
    pub wide: i32,
    pub high: i32,
    pub channels: i32,
}

unsafe fn load(next: PictureFn, path: *const c_char) -> Loaded {
    let mut it = Loaded { pixels: core::ptr::null_mut(), wide: 0, high: 0, channels: 0 };
    it.pixels = unsafe { next(path, &mut it.wide, &mut it.high, &mut it.channels, 4) };
    it
}

/// Takes the picture the game would show, and Warcraft I's in its place where that is Warcraft
/// II's own (`stock`). The one that is not used is freed. The line is for the log.
///
/// # Safety
///
/// `next` answers as the game's `StbiLoad` does, `free` frees what it gives, and both paths are C
/// strings.
pub unsafe fn choose(next: PictureFn, free: FreeFn, asked: *const c_char, ours: &CStr, size: (i32, i32), stock: u64) -> (Loaded, &'static str) {
    let own = unsafe { load(next, asked) };
    if own.pixels.is_null() {
        return (own, "loading picture: the game's own could not be loaded");
    }
    // four channels were asked for, so there are four bytes a pixel whatever the file has
    let known = (own.wide, own.high) == size && fingerprint(unsafe { core::slice::from_raw_parts(own.pixels, size.0 as usize * size.1 as usize * 4) }) == stock;
    if !known {
        return (own, "loading picture: left as it is, since it is not Warcraft II's own (another plugin or a changed file)");
    }
    let w1 = unsafe { load(next, ours.as_ptr()) };
    if w1.pixels.is_null() {
        return (own, "loading picture: the game did not take Warcraft I's, so it shows its own");
    }
    if (w1.wide, w1.high) != size {
        unsafe { free(w1.pixels.cast()) };
        return (own, "loading picture: Warcraft I's has another size, so the game shows its own");
    }
    unsafe { free(own.pixels.cast()) };
    (w1, "loading picture: Warcraft I's")
}

/// `choose` with the real picture's size and number.
///
/// # Safety
///
/// As `choose`.
pub unsafe fn take(next: PictureFn, free: FreeFn, asked: *const c_char, ours: &CStr) -> (Loaded, &'static str) {
    unsafe { choose(next, free, asked, ours, SIZE, STOCK) }
}

#[cfg(test)]
mod tests {
    use super::*;
    use core::ffi::c_void;
    use core::sync::atomic::AtomicI32;

    static HELD: AtomicI32 = AtomicI32::new(0);

    /// Pictures of 2 x 1 by name; `w1big` is larger, and others are not there.
    unsafe extern "C" fn next(path: *const c_char, wide: *mut i32, high: *mut i32, channels: *mut i32, wanted: i32) -> *mut u8 {
        assert_eq!(wanted, 4);
        let (fill, w) = match unsafe { CStr::from_ptr(path) }.to_bytes() {
            b"stock" => (1u8, 2),
            b"changed" => (2, 2),
            b"w1" => (3, 2),
            b"w1big" => (4, 3),
            _ => return core::ptr::null_mut(),
        };
        unsafe { (*wide, *high, *channels) = (w, 1, 3) };
        HELD.fetch_add(1, Ordering::SeqCst);
        Box::into_raw(Box::new([fill; 16])).cast()
    }

    unsafe extern "C" fn free(p: *mut c_void) {
        HELD.fetch_sub(1, Ordering::SeqCst);
        drop(unsafe { Box::from_raw(p.cast::<[u8; 16]>()) });
    }

    #[test]
    fn warcraft_ones_picture_comes_only_in_place_of_the_games_own() {
        let stock = fingerprint(&[1; 8]);
        for (asked, ours, shown, says) in [
            (c"stock", c"w1", 3, "Warcraft I's"),
            (c"changed", c"w1", 2, "left as it is"),
            (c"stock", c"gone", 1, "did not take"),
            (c"stock", c"w1big", 1, "another size"),
            (c"gone", c"w1", 0, "could not be loaded"),
        ] {
            let (it, line) = unsafe { choose(next, free, asked.as_ptr(), ours, (2, 1), stock) };
            assert!(line.contains(says), "{line}");
            let one = i32::from(!it.pixels.is_null());
            // the picture that is not shown was freed
            assert_eq!(HELD.load(Ordering::SeqCst), one, "{asked:?} {ours:?}");
            if one == 1 {
                assert_eq!((unsafe { *it.pixels }, it.wide, it.high), (shown, 2, 1));
                unsafe { free(it.pixels.cast()) };
            } else {
                assert_eq!(shown, 0);
            }
        }
    }

    #[test]
    fn only_the_loading_picture_is_meant() {
        assert!(is_it(&crate::swap::normal(br"C:\Game\x86\data\Backgrounds/loadscreen.png")) && is_it("backgrounds/loadscreen.png"));
        for other in ["c:/x/backgrounds/loadscreen.original.png", "c:/x/backgrounds/main_background.png", "c:/x/mybackgrounds/loadscreen.png", "loadscreen.png", ""] {
            assert!(!is_it(other), "{other}");
        }
        // not outside a map's loading, whatever was played before
        assert_eq!(wanted(b"backgrounds/loadscreen.png"), None);
    }

    #[test]
    fn a_changed_pixel_changes_the_number() {
        let mut pixels = vec![7u8; 8 * 5 + 3];
        let before = fingerprint(&pixels);
        for i in 0..pixels.len() {
            pixels[i] ^= 1;
            assert_ne!(fingerprint(&pixels), before, "{i}");
            pixels[i] ^= 1;
        }
        assert_eq!(fingerprint(&pixels), before);
    }

    fn pixels_of(path: &Path) -> (Vec<u8>, u32, u32) {
        let mut reader = png::Decoder::new(std::io::BufReader::new(std::fs::File::open(path).unwrap())).read_info().unwrap();
        let mut pixels = vec![0; reader.output_buffer_size().unwrap()];
        let info = reader.next_frame(&mut pixels).unwrap();
        assert_eq!((info.color_type, info.bit_depth), (png::ColorType::Rgba, png::BitDepth::Eight));
        (pixels, info.width, info.height)
    }

    /// The installed games: `STOCK` is Warcraft II's picture, and Warcraft I's fits in its place.
    /// `W2R_DATA`: one or more `x86\Data` folders of Warcraft II, with `;` between them.
    #[test]
    #[ignore = "needs both games on this computer"]
    fn the_real_pictures_are_the_ones_expected() {
        for data in std::env::var("W2R_DATA").expect("W2R_DATA").split(';') {
            let (pixels, wide, high) = pixels_of(&Path::new(data).join("Backgrounds").join("loadscreen.png"));
            assert_eq!((fingerprint(&pixels), wide as i32, high as i32), (STOCK, SIZE.0, SIZE.1), "{data}");
        }
        assert!(look().contains("Warcraft I's is shown"));
        let ours = PICTURE.lock().unwrap().clone().unwrap();
        let (pixels, wide, high) = pixels_of(Path::new(ours.to_str().unwrap()));
        assert_eq!((wide as i32, high as i32), SIZE);
        assert_ne!(fingerprint(&pixels), STOCK);
    }
}
