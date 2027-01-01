//! The room a mission's briefing is given in, as Warcraft I shows it: a short film that goes round,
//! with the torches burning (since 0.18.0).
//!
//! **Nothing is copied.** The film is the player's own Warcraft I's (`x86\movies\human_briefing.webm`),
//! and Warcraft II's own routine for its films plays it from there, a picture further each time it is
//! called. The game draws a film where a menu's background picture goes, behind the menu.
//!
//! **The background.** The game's campaign screen looks in every frame whether its own background is
//! up, by a number each background carries, and loads it if not. So the film is given the number of
//! the background whose place it takes. When the film is stopped its place is empty, and the game
//! loads its own again in the next frame.
//!
//! The routine has no name with the loader. It is used only at the places it has in the known builds,
//! and only if what is there is that routine. The Mod Loader hooks its beginning to leave out the
//! game's first film (`logo.webm`) and hands every other on as it is, so a hook there is no fault, and
//! the film is played through it. Without the routine, or without the film, the room is the still
//! picture (`art::Picture::Room`).

use crate::campaign::Side;
use core::ffi::{c_char, CStr};
use std::ffi::CString;
use std::sync::Mutex;

/// Plays on, by the film's path: what came of it, as below. The second is asked in each frame whether
/// to stop, the third is whether bars are to be left rather than the film's edges cut.
type PlayFn = unsafe extern "C" fn(*const c_char, Option<unsafe extern "C" fn() -> u32>, u32) -> u32;
const BEGUN: u32 = 0;
const GOES_ON: u32 = 1;
const OVER: u32 = 2;

/// Where the routine is, from the beginning of the program (builds 3117 and 3110, and 2818).
const PLAY_AT: [usize; 2] = [0x0022_5A10, 0x0022_5250];
const PLAY_LENGTH: usize = 0x26B;
/// In it: its words for a film left half way, the question whether to stop, and the call that empties
/// the background's place.
const WORDS: usize = 0x71;
const ASKS: usize = 0x210;
const EMPTIES: usize = 0x249;
const HALF_WAY: &CStr = c"Incomplete video playback state";

/// From the place the emptying routine names: the object there, in it the background, and its number.
const BACKGROUND: usize = 0x38;
const NUMBER: usize = 0x10;

/// Whether this is the routine, but for the addresses in it, and for its first five bytes where
/// somebody has hooked it.
fn is_play_routine(code: &[u8]) -> bool {
    let at = |place: usize, wanted: &[u8]| code.get(place..place + wanted.len()) == Some(wanted);
    // push ebp; mov ebp, esp; push -1 / push <words>; call / cmp [asks], 0; je; call [asks]; movzx edx, al
    (at(0, &[0x55, 0x8B, 0xEC, 0x6A, 0xFF]) || at(0, &[0xE9]))
        && at(5, &[0x68])
        && at(WORDS, &[0x68])
        && at(WORDS + 5, &[0xE8])
        && at(ASKS, &[0x83, 0x7D, 0x0C, 0x00, 0x74, 0x11, 0xFF, 0x55, 0x0C, 0x0F, 0xB6, 0xD0])
        && at(EMPTIES, &[0xE8])
}

/// From the emptying routine to the one after it, which gives the background's number, and what is
/// looked at of the two.
const NEXT: usize = 0x60;
const BOTH: usize = NEXT + 10;

/// The place the emptying routine names, if this is that routine. Plugins hook its beginning (the
/// loader has it as `HudBeginFrame`), so its first five bytes may be a jump. The routine after it has to
/// name the same place.
fn named_by(code: &[u8]) -> Option<usize> {
    // push ebp; mov ebp, esp; push 0; mov ecx, <place>; call; add eax, 38h
    let begins = |at: usize| code.get(at..at + 5) == Some(&[0x55, 0x8B, 0xEC, 0x6A, 0x00]) || code.get(at) == Some(&0xE9);
    let known = begins(0) && code.get(5)? == &0xB9 && code.get(10)? == &0xE8 && code.get(15..18)? == [0x83, 0xC0, BACKGROUND as u8];
    // push ebp; mov ebp, esp; push 0; push <place>
    let same = begins(NEXT) && code.get(NEXT + 5)? == &0x68 && word(code, NEXT + 6) == word(code, 6);
    (known && same).then(|| word(code, 6)).flatten()
}

/// The first bytes at a place, for the log.
fn seen(code: Option<&[u8]>) -> String {
    code.map_or("nothing".to_string(), |code| code.iter().take(20).map(|byte| format!("{byte:02x}")).collect())
}

fn word(code: &[u8], at: usize) -> Option<usize> {
    Some(u32::from_le_bytes(code.get(at..at + 4)?.try_into().ok()?) as usize)
}

#[derive(Clone, Copy)]
struct Player {
    play: PlayFn,
    /// Where the game notes the object that holds the background.
    holder: usize,
}

struct Film {
    side: Side,
    path: CString,
    player: Player,
    /// The number of the background whose place it takes.
    number: u32,
    /// The thread it is played on.
    thread: u32,
    /// How many pictures were shown, in all and since it last began.
    shown: u32,
    since: u32,
}

static FILM: Mutex<Option<Film>> = Mutex::new(None);
/// It could not be played, so it is not tried again until the plugin is loaded anew.
static REFUSED: Mutex<bool> = Mutex::new(false);

fn lock<T>(what: &'static Mutex<T>) -> std::sync::MutexGuard<'static, T> {
    what.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
}

fn say(text: &str) {
    crate::journal::note(crate::journal::Area::Plugin, text);
}

fn thread() -> u32 {
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetCurrentThreadId() -> u32;
    }
    unsafe { GetCurrentThreadId() }
}

fn player() -> Result<Player, String> {
    let begins = crate::reads::game_begins();
    let found = PLAY_AT.into_iter().map(|at| begins + at).find_map(|at| Some((at, crate::read_at(at, PLAY_LENGTH).filter(|code| is_play_routine(code))?)));
    let (at, code) = found.ok_or_else(|| {
        let there = PLAY_AT.map(|at| seen(crate::read_at(begins + at, 20).as_deref()));
        format!("the game's routine for films is not where this version knows it (there is {})", there.join(" and "))
    })?;
    let words = word(&code, WORDS + 1).and_then(|words| crate::read_at(words, HALF_WAY.to_bytes_with_nul().len()));
    if words.as_deref() != Some(HALF_WAY.to_bytes_with_nul()) {
        return Err("the game's routine for films has other words than this version knows".into());
    }
    let empties = word(&code, EMPTIES + 1).map(|calls| (at + EMPTIES + 5).wrapping_add(calls));
    let empties = empties.and_then(|at| crate::read_at(at, BOTH));
    let holder = empties.as_deref().and_then(named_by).ok_or_else(|| {
        let next = empties.as_deref().and_then(|code| code.get(NEXT..));
        format!("the place of the menu's background is not where this version knows it (there is {} and {})", seen(empties.as_deref()), seen(next))
    })?;
    // the shape is that of the calls to it in the game's program
    Ok(Player { play: unsafe { core::mem::transmute::<usize, PlayFn>(at) }, holder })
}

impl Player {
    /// Where the number of the background that is up now is, if one is.
    fn number_at(&self) -> Option<usize> {
        let at = |place: usize| word(&crate::read_at(place, 4)?, 0).filter(|at| *at != 0);
        Some(at(at(self.holder)? + BACKGROUND)? + NUMBER)
    }

    fn number(&self) -> Option<u32> {
        word(&crate::read_at(self.number_at()?, 4)?, 0).map(|number| number as u32)
    }

    /// Gives the film that has just begun the number of the background before it.
    unsafe fn passes_for(&self, number: u32) -> bool {
        let at = self.number_at();
        if let Some(at) = at {
            unsafe { (at as *mut u32).write_unaligned(number) };
        }
        at.is_some()
    }
}

fn path(side: Side) -> Option<CString> {
    let file = crate::briefing::w1_data()?.parent()?.join("movies").join(format!("{}_briefing.webm", side.key()));
    // the game opens it by a name in its own code page
    let name = file.to_str().filter(|name| name.is_ascii() && name.len() < 250)?;
    file.is_file().then(|| CString::new(name).ok()).flatten()
}

fn begin(side: Side) -> Result<Film, String> {
    let path = path(side).ok_or("the film was not found in Warcraft I's folder")?;
    let player = player()?;
    let number = player.number().ok_or("the menu has no background to take the place of")?;
    let begun = unsafe { (player.play)(path.as_ptr(), None, 0) };
    let film = Film { side, path, player, number, thread: thread(), shown: 0, since: 0 };
    if begun != BEGUN {
        end(&film);
        return Err(format!("the film did not begin (the answer was {begun})"));
    }
    if unsafe { player.passes_for(number) } {
        return Ok(film);
    }
    end(&film);
    Err("the film did not take the background's place".into())
}

/// Stops a film and empties its place. Where it is not being played, the routine begins it and stops it
/// in the same call, so this is right in every case.
fn end(film: &Film) {
    unsafe extern "C" fn yes() -> u32 {
        1
    }
    unsafe { (film.player.play)(film.path.as_ptr(), Some(yes), 0) };
}

impl Film {
    /// A frame further, from the beginning again where it ended. Whether it can go on; if not, it is
    /// still to be stopped.
    unsafe fn goes_on(&mut self) -> bool {
        let play = || unsafe { (self.player.play)(self.path.as_ptr(), None, 0) };
        match play() {
            GOES_ON => {}
            // one that ends as soon as it begins is none
            OVER if self.since >= 10 => {
                if play() != BEGUN {
                    return false;
                }
                if !unsafe { self.player.passes_for(self.number) } {
                    return false;
                }
                self.since = 0;
                // so that no frame is without a picture
                if play() != GOES_ON {
                    return false;
                }
            }
            _ => return false,
        }
        (self.shown, self.since) = (self.shown.saturating_add(1), self.since + 1);
        true
    }
}

/// Plays this side's room behind the menu. Called in every frame of its screen; answers whether it is
/// to be seen, and the still picture is not needed.
///
/// # Safety
///
/// On the game's main thread, in its campaign screen.
pub unsafe fn plays(side: Side) -> bool {
    if *lock(&REFUSED) {
        return false;
    }
    let mut held = lock(&FILM);
    if held.as_ref().is_some_and(|film| film.side != side) {
        if let Some(film) = held.take() {
            end(&film);
        }
        // its place is filled by the game before the next frame
        return false;
    }
    let good = match held.as_mut() {
        Some(film) => unsafe { film.goes_on() }.then_some(film.shown).ok_or_else(|| "it did not go on".to_string()),
        None => begin(side).map(|film| {
            say(&format!("briefing: the {} room is Warcraft I's film", side.name()));
            *held = Some(film);
            0
        }),
    };
    match good {
        // the first picture is up when the next frame is drawn
        Ok(shown) => shown > 1,
        Err(why) => {
            // whatever it answered, neither the film nor its picture is left behind
            if let Some(film) = held.take() {
                end(&film);
            }
            *lock(&REFUSED) = true;
            say(&format!("briefing: the room is a still picture: {why}"));
            false
        }
    }
}

/// Stops it, where it plays; the game puts its own background back.
pub fn stops() {
    if let Some(film) = lock(&FILM).take() {
        say(&format!("briefing: the film is stopped after {} frames", film.shown));
        // the game's pictures can be let go of only where they were made
        if film.thread == thread() {
            end(&film);
        } else {
            // a number the game does not look for: it loads its own over it
            unsafe { film.player.passes_for(0) };
        }
    }
}

/// The plugin is going.
pub fn ends() {
    stops();
    *lock(&REFUSED) = false;
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The routine, and the one it calls to empty the background's place, are at one known place in
    /// each game program there is here.
    #[test]
    #[ignore = "needs the game: W2R_EXES, a list of its programs with ; between"]
    fn the_routine_for_films_is_where_it_should_be() {
        for exe in std::env::var("W2R_EXES").expect("W2R_EXES").split(';') {
            let file = std::fs::read(exe).unwrap();
            let head = word(&file, 0x3C).unwrap();
            let section = head + 24 + (word(&file, head + 20).unwrap() & 0xFFFF);
            let (from, on_disk) = (word(&file, section + 12).unwrap(), word(&file, section + 20).unwrap());
            let code = |at: usize, length: usize| &file[at - from + on_disk..][..length];
            let found: Vec<usize> = PLAY_AT.into_iter().filter(|at| is_play_routine(code(*at, PLAY_LENGTH))).collect();
            assert_eq!(found.len(), 1, "{exe}");
            // as it is while the game runs: the Mod Loader's jump over its first five bytes
            let mut hooked = code(found[0], PLAY_LENGTH).to_vec();
            hooked[..5].copy_from_slice(&[0xE9, 0xEB, 0x03, 0x12, 0x0F]);
            assert!(is_play_routine(&hooked), "{exe}");
            hooked[5] = 0x90;
            assert!(!is_play_routine(&hooked), "{exe}");
            let calls = word(code(found[0], PLAY_LENGTH), EMPTIES + 1).unwrap() as u32;
            let empties = (found[0] as u32 + EMPTIES as u32 + 5).wrapping_add(calls) as usize;
            let mut both = code(empties, BOTH).to_vec();
            let place = named_by(&both);
            assert!(place.is_some_and(|place| place > 0x40_0000), "{exe}");
            // hooked by a plugin, and so the one after it
            both[..5].copy_from_slice(&[0xE9, 0xEB, 0x03, 0x12, 0x0F]);
            assert_eq!(named_by(&both), place, "{exe}");
            both[NEXT..NEXT + 5].copy_from_slice(&[0xE9, 0xEB, 0x03, 0x12, 0x0F]);
            assert_eq!(named_by(&both), place, "{exe}");
            both[NEXT + 6] ^= 4;
            assert_eq!(named_by(&both), None, "{exe}");
        }
        assert!(!is_play_routine(&[0x55, 0x8B]) && named_by(&[0x55]).is_none());
    }

    /// What the stand-in for the game's routine answers next, and how often it was told to stop.
    static ANSWERS: Mutex<Vec<u32>> = Mutex::new(Vec::new());
    static STOPPED: Mutex<u32> = Mutex::new(0);

    unsafe extern "C" fn stand_in(_: *const c_char, asks: Option<unsafe extern "C" fn() -> u32>, _: u32) -> u32 {
        if asks.is_some_and(|asks| unsafe { asks() } & 0xFF != 0) {
            *lock(&STOPPED) += 1;
            return 3;
        }
        lock(&ANSWERS).remove(0)
    }

    #[test]
    fn a_film_goes_round_and_is_always_stopped() {
        // the background with its number, the object that holds it, and where that is noted
        let mut background = [0u32; 8];
        let mut object = [0u32; 20];
        object[BACKGROUND / 4] = background.as_mut_ptr() as u32;
        let noted = object.as_ptr() as u32;
        let number = || unsafe { background.as_ptr().add(NUMBER / 4).read_volatile() };
        let player = Player { play: stand_in, holder: &raw const noted as usize };
        let begins = || {
            *lock(&FILM) = Some(Film { side: Side::Human, path: c"a film".into(), player, number: 77, thread: thread(), shown: 0, since: 0 });
            *lock(&STOPPED) = 0;
        };
        let shows = |answers: &[u32]| {
            *lock(&ANSWERS) = answers.to_vec();
            unsafe { plays(Side::Human) }
        };

        begins();
        assert!(!shows(&[GOES_ON]), "the still room stays until the film is seen");
        assert!((0..10).all(|_| shows(&[GOES_ON])));
        // at its end it begins again, under the same number, and no frame is without it
        assert_eq!(number(), 0);
        assert!(shows(&[OVER, BEGUN, GOES_ON]));
        assert_eq!((number(), *lock(&STOPPED), lock(&ANSWERS).len()), (77, 0, 0));
        stops();
        assert_eq!((*lock(&STOPPED), lock(&FILM).is_none()), (1, true));

        // an answer that is not looked for, at any step
        for answers in [&[BEGUN][..], &[3], &[9], &[OVER]] {
            begins();
            assert!(!shows(answers));
            assert_eq!((*lock(&STOPPED), lock(&FILM).is_none(), *lock(&REFUSED)), (1, true, true), "{answers:?}");
            assert!(!unsafe { plays(Side::Human) }, "it is not tried again");
            ends();
        }
        for answers in [&[OVER, GOES_ON][..], &[OVER, BEGUN, OVER]] {
            begins();
            assert!((0..10).filter(|_| shows(&[GOES_ON])).count() == 9);
            assert!(!shows(answers));
            assert_eq!((*lock(&STOPPED), lock(&FILM).is_none()), (1, true), "{answers:?}");
            ends();
        }
    }

    #[test]
    #[ignore = "needs Warcraft I Remastered on this computer"]
    fn both_rooms_films_are_there() {
        assert!(crate::campaign::SIDES.into_iter().all(|side| path(side).is_some()));
    }
}
