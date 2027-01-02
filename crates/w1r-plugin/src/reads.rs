//! The hooks on the game's file reads: watching them, and since 0.3.0 handing the game a built
//! file in place of its own where `swap.rs` says so.
//!
//! Four of the game's routines are hooked through the loader. **Watching** ("Watch File Reads")
//! writes each request down; the list goes to a file in the plugin's log folder, one for each
//! launch of the game (`<launch>_reads.log`). It is how we learn which files a map load asks
//! for, through which of the three reads, on which thread, and whether the game already knows
//! which map it is loading at that moment. **Handing over** passes a built file's path on in
//! place of the game's own for the few files `swap.rs` names, on the port's maps in single
//! player; should the game not take a built file, it is asked again for its own. Every other
//! request is passed on exactly as it came, and every answer is handed back untouched. The two
//! are independent: the hooks are in while either needs them.
//!
//! Since 0.3.1, for what the failed loading of 2026-12-06 showed (the game ran out of room in
//! memory): before a built picture is loaded, the game's own is taken and freed (`give_back`),
//! so that a sheet the loader got ready ahead of time does not stay beside the built one; and
//! where the game was started through a link to its folder, pictures are asked for by the
//! folder's real name (`real_name`), by which the loader knows what it got ready.
//!
//! Since 0.4.1, for what the loadings of 2026-12-09 showed: the loader knows a sheet it got
//! ready by whatever name it was last asked for by, the link's or the real one, so a game
//! started through a link has the game's own picture taken and freed under both names. Before,
//! a sheet got ready under the other name stayed in memory, about 245 MB each loading, until a
//! built sheet no longer fitted. And a lot's files are kept in step (`swap::Ours`): when the
//! game does not take a built picture, what is asked for of that lot afterwards is the game's.
//!
//! Since 0.3.3 a built file is handed over through `TextureFileRead` too. The game's classic
//! graphics draw every unit and building from one sheet for each terrain
//! (`Art\hd\classic\classic_<era>.png`, a picture of palette entries), and the game reads that
//! file's bytes through this routine, not through `StbiLoad`. Seen 2026-12-06: without it the
//! classic graphics kept Warcraft II's units while the HD graphics showed Warcraft I's.
//!
//! The routines, by the names and shapes the loader publishes for them, each checked against the
//! game's program (build 1.0.2.2818): `SFileOpen` returns clearing its four arguments itself,
//! the others leave that to the caller.
//!
//! - `SFileOpen`: `bool(__stdcall*)(void* archive, const char* path, uint32_t flags, void** handleOut)`
//! - `TextureFileRead`: `void*(__cdecl*)(const char* path, size_t* sizeOut)`, called on the
//!   texture loader's own thread; it hands back a file's bytes as they are on disk
//! - `GameMapInit`: `int(__cdecl*)(int savedGame)`, which loads a map's terrain and unit pictures
//! - `StbiLoad` (since 0.2.4): `unsigned char*(__cdecl*)(const char* path, int* x, int* y, int* comp, int req_comp)`,
//!   which opens a picture file by its path and hands back its pixels. It is how the game gets
//!   its HD pictures, the sheets of units among them, mostly on the texture loader's thread.
//!   The first three never show those: of an HD sheet they only see the description (`.json`).
//!   Because this one was found by reading the game's program and not by a name seen in the
//!   loader's log, it is hooked only where the loader puts it at the place it has in that
//!   build (`STBI_LOAD_AT`); anywhere else the plugin says so and leaves it alone.
//!
//! A hook is called by the game, not by the loader, on whatever thread the game uses, and the
//! loader's guard does not cover it. So the hooks here do as little as possible: they call no
//! loader function, they hold the list's lock only while writing one line and never across the
//! game's own routine, and nothing in them can leave by a panic.

use crate::record::{Place, Record, Routine, MOST_PATH};
use core::ffi::{c_char, c_void};
use core::sync::atomic::{AtomicBool, AtomicPtr, AtomicU32, AtomicUsize, Ordering};
use std::sync::{Mutex, MutexGuard};
use w2r_abi::*;

type OpenFn = unsafe extern "system" fn(*mut c_void, *const c_char, u32, *mut *mut c_void) -> u32;
type TextureFn = unsafe extern "C" fn(*const c_char, *mut usize) -> *mut c_void;
type MapInitFn = unsafe extern "C" fn(i32) -> i32;
pub type PictureFn = unsafe extern "C" fn(*const c_char, *mut i32, *mut i32, *mut i32, i32) -> *mut u8;
pub type FreeFn = unsafe extern "C" fn(*mut c_void);

const OPEN: &str = "SFileOpen";
const TEXTURE: &str = "TextureFileRead";
const MAP_INIT: &str = "GameMapInit";
const MAP_PATH: &str = "SelectedMapPath";
const MAP_ID: &str = "SelectedMapId";
const PICTURE: &str = "StbiLoad";
/// Where `StbiLoad` is in the game's program, counted from its beginning, in each build whose
/// routine was checked to have the shape the hook is written for (the same bytes in both, the
/// places it calls apart; compared file against file on 2026-12-10 for 3110 and on 2026-12-16 for
/// 3117, which has it where 3110 has).
const STBI_LOAD_AT: [(&str, usize); 2] = [("1.0.2.2818", 0x0010_7D70), ("1.0.2.3110 or 1.0.2.3117", 0x0010_81C0)];

/// The build whose `StbiLoad` is at that place; nothing for a place no checked build has it at.
pub fn build_with_picture_load_at(at: usize) -> Option<&'static str> {
    STBI_LOAD_AT.iter().find(|(_, known)| *known == at).map(|(build, _)| *build)
}

static RECORD: Mutex<Option<Record>> = Mutex::new(None);
static HOOKS: Mutex<Vec<(&str, W2rHandle)>> = Mutex::new(Vec::new());
/// The hooks are in. They are in while the list is kept or while built files may be handed
/// over (`swap.rs`), whichever needs them.
static HOOKED: AtomicBool = AtomicBool::new(false);
/// The list is being kept.
static WATCHING: AtomicBool = AtomicBool::new(false);
/// The game's own routines, or the next older hook on them, as the loader hands them over.
static NEXT_OPEN: AtomicPtr<c_void> = AtomicPtr::new(core::ptr::null_mut());
static NEXT_TEXTURE: AtomicPtr<c_void> = AtomicPtr::new(core::ptr::null_mut());
static NEXT_MAP_INIT: AtomicPtr<c_void> = AtomicPtr::new(core::ptr::null_mut());
static NEXT_PICTURE: AtomicPtr<c_void> = AtomicPtr::new(core::ptr::null_mut());
/// Where the game keeps the path of the chosen map; 0 while not known.
static MAP_PATH_AT: AtomicUsize = AtomicUsize::new(0);
static MAP_ID_AT: AtomicUsize = AtomicUsize::new(0);
/// The game's routine that frees memory (`CrtFree`, `void(__cdecl*)(void* p)`); 0 while not known.
static FREE_AT: AtomicUsize = AtomicUsize::new(0);
/// The game folder's two names, where the game was started through a link; nothing otherwise.
static SPELLING: Mutex<Option<std::sync::Arc<crate::swap::Spelling>>> = Mutex::new(None);
/// The thread the loader called `on_load` on.
static MAIN_THREAD: AtomicU32 = AtomicU32::new(0);

#[cfg(windows)]
#[link(name = "kernel32")]
unsafe extern "system" {
    fn GetCurrentThreadId() -> u32;
    fn GetModuleHandleW(name: *const u16) -> *mut c_void;
}

/// Where the game's program begins in memory; 0 where that cannot be told.
pub(crate) fn game_begins() -> usize {
    #[cfg(windows)]
    {
        unsafe { GetModuleHandleW(core::ptr::null()) as usize }
    }
    #[cfg(not(windows))]
    {
        0
    }
}

fn thread() -> u32 {
    #[cfg(windows)]
    {
        unsafe { GetCurrentThreadId() }
    }
    #[cfg(not(windows))]
    {
        0
    }
}

fn on_main() -> bool {
    thread() == MAIN_THREAD.load(Ordering::Relaxed)
}

fn record() -> MutexGuard<'static, Option<Record>> {
    RECORD.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
}

/// The bytes of a C string of the game's, up to its end or `MOST_PATH`.
///
/// # Safety
///
/// `text` is null or points at a string that ends in a zero byte.
unsafe fn c_bytes(text: *const c_char) -> Vec<u8> {
    let mut out = Vec::new();
    if text.is_null() {
        return out;
    }
    for i in 0..MOST_PATH {
        let byte = unsafe { *text.add(i) } as u8;
        if byte == 0 {
            break;
        }
        out.push(byte);
    }
    out
}

/// Runs a piece of bookkeeping so that nothing it does can reach the game as a panic.
fn quietly<T>(work: impl FnOnce() -> T) -> Option<T> {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(work)).ok()
}

fn ask(routine: Routine, path: *const c_char, flags: u32) -> Place {
    if !watching() {
        return None;
    }
    quietly(|| {
        let bytes = unsafe { c_bytes(path) };
        let main = on_main();
        record().as_mut().and_then(|r| r.ask(routine, &bytes, flags, main))
    })
    .flatten()
}

/// The built file to pass on in place of what the game asks for, where one is to be handed
/// over (`swap.rs`); nothing otherwise, and nothing if anything goes wrong in finding out.
///
/// `picture`: the file is a picture (`StbiLoad`, `TextureFileRead`). A lot's pictures are loaded
/// one after another, and while one is being loaded the lot's other files wait for it here, so
/// that they can follow how it went (`swap::ours`).
fn ours(path: *const c_char, picture: bool) -> Option<crate::swap::Ours> {
    if !crate::swap::any() {
        return None;
    }
    quietly(|| crate::swap::ours(&unsafe { c_bytes(path) }, picture)).flatten()
}

/// Writes down that a request was handed a built file, and counts how it went.
fn handed(place: Place, ours: crate::swap::Ours, taken: bool) {
    quietly(|| ours.went(taken));
    noted(place, taken);
}

/// Writes down that a request was handed another file.
fn noted(place: Place, taken: bool) {
    quietly(|| {
        if let Some(r) = record().as_mut() {
            r.handed(place, taken);
        }
    });
}

/// Whether a path of the game's ends in `end` (lower case), whatever its own case: a cheap first
/// look, so that the hook on the game's file opening does nothing more for any other file.
///
/// # Safety
///
/// `path` is null or points at a string that ends in a zero byte.
unsafe fn ends_like(path: *const c_char, end: &[u8]) -> bool {
    if path.is_null() {
        return false;
    }
    let mut length = 0;
    while length < MOST_PATH && unsafe { *path.add(length) } != 0 {
        length += 1;
    }
    length >= end.len() && (0..end.len()).all(|i| (unsafe { *path.add(length - end.len() + i) } as u8).eq_ignore_ascii_case(&end[i]))
}

/// Warcraft I's sound in place of one the game asks for, on the port's maps (since 0.13.0).
fn sound(path: *const c_char) -> Option<std::ffi::CString> {
    if !crate::swap::port_match() || !unsafe { ends_like(path, b".wav") } {
        return None;
    }
    quietly(|| crate::hearing::file(&crate::swap::normal(&unsafe { c_bytes(path) }))).flatten()
}

/// The other version of a song of Warcraft II's, where the music is picked at random (since 0.21.0).
fn song(path: *const c_char) -> Option<std::ffi::CString> {
    if !unsafe { ends_like(path, b".wav") } {
        return None;
    }
    quietly(|| crate::music::drawn(&unsafe { c_bytes(path) })).flatten()
}

fn answer(place: Place, found: bool, size: Option<u32>) {
    quietly(|| {
        if let Some(r) = record().as_mut() {
            r.answer(place, found, size);
        }
    });
}

/// Starts a new section of the list. For the main thread and for the map-init hook.
pub fn mark(text: &str) {
    quietly(|| {
        if let Some(r) = record().as_mut() {
            r.mark(text);
        }
    });
}

/// The map the game is about to load: its path, or a text that is none for one of the game's own
/// (`logic::held`). Nothing where that cannot be told, and then the map gets nothing of ours.
fn held_map() -> Option<Vec<u8>> {
    let (path, number) = (MAP_PATH_AT.load(Ordering::Relaxed), MAP_ID_AT.load(Ordering::Relaxed));
    if path == 0 || number == 0 {
        return None;
    }
    let number = unsafe { core::ptr::read_volatile(number as *const u16) };
    let text = crate::logic::held(number, String::new);
    Some(if text.is_empty() { unsafe { c_bytes(path as *const c_char) } } else { text.into_bytes() })
}

/// Since 0.4.0: a tileset's wall table is the first of its files the game asks for when a match
/// is about to load, before the map begins to load (`GameMapInit`). The game holds the map's
/// path by then, so this is where the terrain is decided (`swap::terrain_begins`): the three
/// tables must already be the right ones.
fn terrain_begins(path: *const c_char) {
    if !unsafe { ends_like(path, b"_wall.bin") } || !crate::swap::wanted() {
        return;
    }
    quietly(|| {
        if !crate::swap::is_wall_table(&crate::swap::normal(&unsafe { c_bytes(path) })) {
            return;
        }
        let map = held_map();
        let terrain = crate::swap::terrain_begins(map.as_deref());
        // the plugin's own file, no loader call
        if crate::journal::on() {
            crate::journal::note(crate::journal::Area::Match, &format!("a tileset's tables are asked for: {terrain}"));
        }
    });
}

unsafe extern "system" fn open_hook(archive: *mut c_void, path: *const c_char, flags: u32, handle_out: *mut *mut c_void) -> u32 {
    let next = NEXT_OPEN.load(Ordering::Acquire);
    if next.is_null() {
        return 0;
    }
    terrain_begins(path);
    let place = ask(Routine::Open, path, flags);
    let next = unsafe { core::mem::transmute::<*mut c_void, OpenFn>(next) };
    if let Some(sound) = sound(path) {
        // as below: should the game not take it, it gets its own after all
        let answered = unsafe { next(archive, sound.as_ptr(), flags, handle_out) };
        let taken = answered & 0xFF != 0;
        crate::hearing::went(taken);
        noted(place, taken);
        if taken {
            answer(place, true, None);
            return answered;
        }
    }
    if let Some(song) = song(path) {
        let answered = unsafe { next(archive, song.as_ptr(), flags, handle_out) };
        if answered & 0xFF != 0 {
            answer(place, true, None);
            return answered;
        }
    }
    if let Some(ours) = ours(path, false) {
        // the built file by its whole path, which the game's routine takes as it is; should
        // the game not take it, it gets its own file after all
        let answered = unsafe { next(archive, ours.path(), flags, handle_out) };
        let taken = answered & 0xFF != 0;
        handed(place, ours, taken);
        if taken {
            answer(place, true, None);
            return answered;
        }
    }
    // the answer is a C bool in the low byte; all of it is handed back as it came
    let answered = unsafe { next(archive, path, flags, handle_out) };
    answer(place, answered & 0xFF != 0, None);
    answered
}

unsafe extern "C" fn texture_hook(path: *const c_char, size_out: *mut usize) -> *mut c_void {
    let next = NEXT_TEXTURE.load(Ordering::Acquire);
    if next.is_null() {
        return core::ptr::null_mut();
    }
    let place = ask(Routine::Texture, path, 0);
    let next = unsafe { core::mem::transmute::<*mut c_void, TextureFn>(next) };
    if let Some(ours) = ours(path, true) {
        // since 0.3.3: the classic sheet comes this way (the file's bytes as they are); should
        // the game's routine not find the built one, it reads its own after all
        let data = unsafe { next(ours.path(), size_out) };
        handed(place, ours, !data.is_null());
        if !data.is_null() {
            let size = if size_out.is_null() { None } else { Some(unsafe { *size_out } as u32) };
            answer(place, true, size);
            return data;
        }
    }
    let data = unsafe { next(path, size_out) };
    let size = if data.is_null() || size_out.is_null() { None } else { Some(unsafe { *size_out } as u32) };
    answer(place, !data.is_null(), size);
    data
}

unsafe extern "C" fn map_init_hook(saved_game: i32) -> i32 {
    let next = NEXT_MAP_INIT.load(Ordering::Acquire);
    if next.is_null() {
        return 0;
    }
    quietly(|| {
        let map = held_map();
        // first of all: whether this map gets Warcraft I's pictures, before it asks for any
        let units = crate::swap::map_begins(map.as_deref(), saved_game != 0);
        // written down at once, with how full the game is: a loading that fails never gets
        // to the start of a match, where the rest is said (the plugin's own file, no loader call)
        if crate::journal::on() {
            crate::journal::note(crate::journal::Area::Match, &format!("a map begins to load: {units}; {}", crate::memory::now()));
        }
        let path = map.as_deref().map(crate::record::path_text);
        if let Some(line) = crate::enemy::map_begins(path.as_deref(), saved_game != 0, crate::swap::ours_to_rule(path.as_deref()), crate::swap::single_player()) {
            crate::journal::note(crate::journal::Area::Match, &line);
        }
        if !watching() {
            return;
        }
        let main = on_main();
        if let Some(r) = record().as_mut() {
            r.load_begins(map.as_deref(), main, saved_game != 0);
        }
    });
    let next = unsafe { core::mem::transmute::<*mut c_void, MapInitFn>(next) };
    crate::loadscreen::loading(true);
    let answered = unsafe { next(saved_game) };
    crate::loadscreen::loading(false);
    quietly(|| {
        if !watching() {
            return;
        }
        if let Some(r) = record().as_mut() {
            r.load_ends(answered);
        }
    });
    answered
}

/// The path the game asks for by the game folder's real name, where the game was started
/// through a link (`swap::Spelling`); nothing otherwise, and then the path is passed on as it came.
fn real_name(path: *const c_char) -> Option<std::ffi::CString> {
    let spelling = SPELLING.lock().unwrap_or_else(|poisoned| poisoned.into_inner()).clone()?;
    quietly(|| spelling.of(&unsafe { c_bytes(path) })).flatten()
}

/// Takes the picture the game asked for and frees it at once, before a built one is loaded in
/// its place (since 0.3.1).
///
/// The loader gets the biggest sheets of units ready ahead of time, about 245 MB each, and
/// hands one over when the game asks for it. If the plugin only asked for another file, the
/// sheet got ready would stay in memory beside the built one, and the 32-bit game has no room
/// for that (the failed loading of 2026-12-06). Asked for and freed, it is gone. Where nothing
/// was got ready this loads the picture for nothing, which costs time and no room. A game
/// started through a link is asked under both of its folder's names (since 0.4.1), so there
/// one of the two is always loaded for nothing. Answers whether a picture was loaded and freed.
///
/// # Safety
///
/// `next` is the game's routine and `path` a path of the game's, as in the hook.
unsafe fn give_back(next: PictureFn, path: *const c_char, wanted: i32) -> bool {
    let free = FREE_AT.load(Ordering::Acquire);
    if free == 0 {
        return false;
    }
    let (mut wide, mut high, mut channels) = (0i32, 0i32, 0i32);
    let own = unsafe { next(path, &mut wide, &mut high, &mut channels, wanted) };
    if !own.is_null() {
        // the game's own routine for freeing, the one it frees its pictures with
        let free = unsafe { core::mem::transmute::<usize, FreeFn>(free) };
        unsafe { free(own.cast()) };
    }
    !own.is_null()
}

/// Warcraft I's loading picture, where that is what the game asks for and is to get.
fn load_screen(path: *const c_char, wanted: i32) -> Option<std::ffi::CString> {
    if wanted != 4 || !crate::swap::active() || !can_free() {
        return None;
    }
    quietly(|| crate::loadscreen::wanted(&unsafe { c_bytes(path) })).flatten()
}

/// Loads it (`loadscreen::take`) and answers as the game's routine does; null where nothing could
/// be loaded, and then the hook goes on as if this had not been tried.
///
/// # Safety
///
/// As `give_back`; the three places are the game's, or null.
unsafe fn load_screen_in(next: PictureFn, asked: *const c_char, w1: &std::ffi::CStr, wide: *mut i32, high: *mut i32, channels: *mut i32) -> *mut u8 {
    // the game's own routine for freeing (`can_free` was asked first)
    let free = unsafe { core::mem::transmute::<usize, FreeFn>(FREE_AT.load(Ordering::Acquire)) };
    let (it, line) = unsafe { crate::loadscreen::take(next, free, asked, w1) };
    quietly(|| crate::journal::note(crate::journal::Area::Match, line));
    if !it.pixels.is_null() {
        for (place, value) in [(wide, it.wide), (high, it.high), (channels, it.channels)] {
            if !place.is_null() {
                unsafe { *place = value };
            }
        }
    }
    it.pixels
}

unsafe extern "C" fn picture_hook(path: *const c_char, wide: *mut i32, high: *mut i32, channels: *mut i32, wanted: i32) -> *mut u8 {
    let next = NEXT_PICTURE.load(Ordering::Acquire);
    if next.is_null() {
        return core::ptr::null_mut();
    }
    let next = unsafe { core::mem::transmute::<*mut c_void, PictureFn>(next) };
    // since 0.20.1: a briefing of Warcraft II's that is left for its missions ends with their background
    #[cfg(target_arch = "x86")]
    if let Some(behind) = quietly(|| crate::w2back::background(&unsafe { c_bytes(path) })).flatten() {
        let pixels = unsafe { next(behind.as_ptr(), wide, high, channels, wanted) };
        if !pixels.is_null() {
            return pixels;
        }
    }
    let place = ask(Routine::Picture, path, wanted as u32);
    // by the folder's real name where the game was started through a link, so that the loader
    // sees the game asks for what it got ready
    let real = real_name(path);
    let asked = real.as_ref().map_or(path, |real| real.as_ptr());
    let mut pixels = core::ptr::null_mut();
    if let Some(w1) = load_screen(path, wanted) {
        // since 0.10.0: the loading picture, Warcraft I's or what would be shown without us
        pixels = unsafe { load_screen_in(next, asked, &w1, wide, high, channels) };
    } else if let Some(ours) = ours(path, true) {
        if unsafe { give_back(next, asked, wanted) } {
            crate::swap::gave_back();
        }
        // since 0.4.1: and under the name the game asked by. The loader knows a sheet it
        // got ready by the name it was last asked for by, which may be either
        if real.is_some() && unsafe { give_back(next, path, wanted) } {
            crate::swap::gave_back();
        }
        pixels = unsafe { next(ours.path(), wide, high, channels, wanted) };
        handed(place, ours, !pixels.is_null());
    } else if real.is_some() && quietly(|| crate::swap::got_ready_early(&unsafe { c_bytes(path) })).unwrap_or(false) {
        // since 0.4.3: the game's own sheet is wanted, and it is asked for by the real name
        // below. Where the loader got it ready under the link's name, that copy is freed first,
        // so that it does not stay in memory unasked for. Before the loading and not after it,
        // so that the copy to be freed and the one to be used are not held together
        if unsafe { give_back(next, path, wanted) } {
            crate::swap::freed_spare();
        }
    }
    if pixels.is_null() {
        pixels = unsafe { next(asked, wide, high, channels, wanted) };
    }
    if pixels.is_null() && real.is_some() {
        // the real name did not serve: as the game asked
        pixels = unsafe { next(path, wide, high, channels, wanted) };
    }
    answer(place, !pixels.is_null(), None);
    if !pixels.is_null() && !wide.is_null() && !high.is_null() {
        let (wide, high) = unsafe { (*wide, *high) };
        quietly(|| {
            if let Some(r) = record().as_mut() {
                r.pixels(place, wide.max(0) as u32, high.max(0) as u32);
            }
        });
    }
    pixels
}

fn why(status: W2rStatus) -> &'static str {
    match status {
        W2R_E_DENIED => "not allowed (the hooks.raw permission was not given)",
        W2R_E_NOT_FOUND => "the loader has no such name",
        W2R_E_INVALID => "the loader says the name is not a routine",
        W2R_E_CONFLICT => "another patch sits too close to it",
        W2R_E_LIMIT => "too many hooks",
        W2R_E_UNSUPPORTED => "this loader does not offer hooks",
        _ => "the loader refused",
    }
}

pub(crate) fn hook(h: &W2rHost, name: &str, detour: *mut c_void, next: &AtomicPtr<c_void>) -> Result<W2rHandle, &'static str> {
    let text = W2rStr { ptr: name.as_ptr().cast(), len: name.len() as u32 };
    let mut symbol: W2rHandle = 0;
    match unsafe { (h.symbol_lookup)(h.token, text, &mut symbol) } {
        W2R_OK => {}
        status => return Err(why(status)),
    }
    let mut made: W2rHandle = 0;
    // the loader fills `next` before the hook goes live
    match unsafe { (h.hook_install)(h.token, symbol, detour, next.as_ptr(), &mut made) } {
        W2R_OK => Ok(made),
        status => Err(why(status)),
    }
}

/// Where the loader puts one of the game's names, counted from the beginning of the game's
/// program, or why that cannot be told.
fn place_of(h: &W2rHost, name: &str) -> Result<usize, &'static str> {
    let text = W2rStr { ptr: name.as_ptr().cast(), len: name.len() as u32 };
    let mut symbol: W2rHandle = 0;
    match unsafe { (h.symbol_lookup)(h.token, text, &mut symbol) } {
        W2R_OK => {}
        status => return Err(why(status)),
    }
    let mut at: usize = 0;
    match unsafe { (h.symbol_address)(h.token, symbol, &mut at) } {
        W2R_OK => {}
        status => return Err(why(status)),
    }
    match game_begins() {
        0 => Err("where the game's program begins could not be told"),
        begins if at < begins => Err("the loader puts it before the game's program"),
        begins => Ok(at - begins),
    }
}

/// Where the game keeps the chosen map's path and number, read once so the map-init hook needs no loader call.
fn find_map_path(h: &W2rHost) {
    for (name, place) in [(MAP_PATH, &MAP_PATH_AT), (MAP_ID, &MAP_ID_AT)] {
        let text = W2rStr { ptr: name.as_ptr().cast(), len: name.len() as u32 };
        let mut symbol: W2rHandle = 0;
        let mut at: usize = 0;
        if unsafe { (h.symbol_lookup)(h.token, text, &mut symbol) } == W2R_OK && unsafe { (h.symbol_address)(h.token, symbol, &mut at) } == W2R_OK {
            place.store(at, Ordering::Relaxed);
        }
    }
}

/// Call once from `on_load`, on the main thread.
pub fn note_main_thread() {
    MAIN_THREAD.store(thread(), Ordering::Relaxed);
}

pub fn watching() -> bool {
    WATCHING.load(Ordering::Acquire)
}

/// Takes in where the game's routine that frees memory is (0: not known), which a handing
/// over needs (`give_back`). Main thread only.
pub fn set_free(at: usize) {
    FREE_AT.store(at, Ordering::Release);
}

/// Whether a picture of the game's can be freed, and so a built one handed over in its place.
pub fn can_free() -> bool {
    FREE_AT.load(Ordering::Acquire) != 0
}

/// Takes in the game folder's two names, where it was started through a link. Main thread only.
pub fn set_spelling(spelling: Option<crate::swap::Spelling>) {
    *SPELLING.lock().unwrap_or_else(|poisoned| poisoned.into_inner()) = spelling.map(std::sync::Arc::new);
}

pub fn hooked() -> bool {
    HOOKED.load(Ordering::Acquire)
}

/// Starts or stops the keeping of the list. The hooks are another matter (`hooks_in`): with
/// them in and the list not kept, requests pass through unwritten. The list itself stays when
/// the keeping stops, so it can still be written. Main thread only.
pub fn watch(on: bool) {
    if on && !WATCHING.load(Ordering::Acquire) {
        {
            let mut list = record();
            if list.is_none() {
                *list = Some(Record::new());
            }
        }
        WATCHING.store(true, Ordering::Release);
        mark("watching begins");
    } else if !on && WATCHING.swap(false, Ordering::AcqRel) {
        mark("watching ends");
    }
}

/// Puts the four hooks in. Returns one line a hook for the log. Main thread only.
pub fn hooks_in(h: &W2rHost) -> Vec<Result<String, String>> {
    if HOOKED.swap(true, Ordering::AcqRel) {
        return Vec::new();
    }
    find_map_path(h);
    let wanted: [(&str, *mut c_void, &AtomicPtr<c_void>); 3] = [
        (OPEN, open_hook as OpenFn as *mut c_void, &NEXT_OPEN),
        (TEXTURE, texture_hook as TextureFn as *mut c_void, &NEXT_TEXTURE),
        (MAP_INIT, map_init_hook as MapInitFn as *mut c_void, &NEXT_MAP_INIT),
    ];
    let mut lines = Vec::new();
    let mut made = HOOKS.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    for (name, detour, next) in wanted {
        match hook(h, name, detour, next) {
            Ok(handle) => {
                made.push((name, handle));
                lines.push(Ok(format!("hooks: {name} hooked")));
            }
            Err(reason) => lines.push(Err(format!("hooks: could not hook {name}: {reason}"))),
        }
    }
    // the picture load only where it is known to be the routine whose shape was checked
    match place_of(h, PICTURE).map(|at| (at, build_with_picture_load_at(at))) {
        Ok((at, Some(build))) => match hook(h, PICTURE, picture_hook as PictureFn as *mut c_void, &NEXT_PICTURE) {
            Ok(handle) => {
                made.push((PICTURE, handle));
                lines.push(Ok(format!("hooks: {PICTURE} hooked, {at:#X} into the game's program (game build {build})")));
            }
            Err(reason) => lines.push(Err(format!("hooks: could not hook {PICTURE}: {reason}"))),
        },
        Ok((at, None)) => lines.push(Err(format!(
            "hooks: {PICTURE} left alone: the loader puts it {at:#X} into the game's program, and this version knows it at {}",
            STBI_LOAD_AT.iter().map(|(build, known)| format!("{known:#X} (game build {build})")).collect::<Vec<_>>().join(" and ")
        ))),
        Err(reason) => lines.push(Err(format!("hooks: {PICTURE} left alone: {reason}"))),
    }
    if made.is_empty() {
        HOOKED.store(false, Ordering::Release);
    }
    lines
}

/// Whether every routine a handing over needs is hooked: the opening of a description, the
/// loading of a picture, the reading of a classic sheet, and the map's loading that decides.
/// With one of them missing a map would get a description of one sheet and the picture of
/// another.
pub fn all_in() -> bool {
    let made = HOOKS.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    hooked() && [OPEN, TEXTURE, PICTURE, MAP_INIT].iter().all(|name| made.iter().any(|(hooked, _)| hooked == name))
}

/// Takes the hooks out again. Main thread only.
pub fn hooks_out(h: &W2rHost) -> usize {
    let mut made = HOOKS.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    let mut removed = 0;
    for (_, handle) in made.drain(..) {
        if unsafe { (h.hook_remove)(h.token, handle) } == W2R_OK {
            removed += 1;
        }
    }
    HOOKED.store(false, Ordering::Release);
    removed
}

/// Writes the list to the launch's file of reads, whole, replacing the last writing. Returns a line for the
/// log, or `None` when nothing was ever watched. Main thread only.
pub fn write() -> Option<Result<String, String>> {
    let (text, counts) = {
        let list = record();
        let r = list.as_ref()?;
        (r.text(env!("CARGO_PKG_VERSION"), crate::logic::is_w1_map), r.counts())
    };
    let Some((mut file, name)) = crate::journal::reads_file() else {
        return Some(Err("watching file reads: the list could not be opened in the plugin's log folder".to_string()));
    };
    let written = std::io::Write::write_all(&mut file, text.as_bytes()).is_ok();
    let (asked, listed, dropped) = counts;
    let outcome = if written { "written" } else { "only partly written" };
    Some(Ok(format!("watching file reads: {asked} requests so far, {listed} lines, {dropped} left out; {name} {outcome}")))
}
