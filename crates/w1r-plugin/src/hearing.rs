//! Warcraft I's sounds where the port is played (since 0.13.0): `sounds.rs` says which file goes in
//! place of which, and this gives them to the game and reads a mission's briefing aloud.
//!
//! **In a match** on the port's maps, in single player, the hook on the game's file opening asks
//! `file` for every `.wav`. The game opens its sounds anew for each match (in the lists of file reads
//! of 2026-12-29 and 30 those opened in the middle of a match are opened again in the next), so none of Warcraft I's stays for a match of Warcraft II's.
//!
//! **A briefing's speech** is played by Windows and not by the game, whose own way to play a file
//! has no name with the loader. So it is as loud as the program is, whatever the game's own
//! volumes say; it has a switch of its own on the plugin's card.

use crate::campaign::{Mission, Side};
use crate::sounds::{self, Choices, Instead, NoWarcraftISound};
use std::ffi::CString;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Arc, Mutex};

/// What the hook needs, made ready outside of it.
struct Ready {
    data: PathBuf,
    choices: Choices,
    /// A file with nothing to hear, where that is wanted.
    quiet: Option<CString>,
}

static READY: Mutex<Option<Arc<Ready>>> = Mutex::new(None);

fn lock<T>(what: &'static Mutex<T>) -> std::sync::MutexGuard<'static, T> {
    what.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
}

/// A path as the game's routine takes it: it opens files by names in its own code page.
fn plain(file: &Path) -> Option<CString> {
    let name = file.to_str().filter(|name| name.is_ascii() && name.len() <= 250)?;
    CString::new(name.replace('/', "\\")).ok()
}

/// The file with nothing to hear, in the plugin's own folder of data.
fn quiet_file() -> Result<CString, String> {
    let folder = crate::journal::own_file().and_then(|file| Some(file.parent()?.join("data"))).ok_or("the plugin's own folder could not be found")?;
    let file = folder.join("quiet.wav");
    let sound = sounds::silence();
    if std::fs::read(&file).ok().as_ref() != Some(&sound) {
        std::fs::create_dir_all(&folder).and_then(|()| std::fs::write(&file, &sound)).map_err(|why| format!("the file with nothing to hear could not be written: {why}"))?;
    }
    plain(&file).ok_or_else(|| "the path to the plugin's folder has letters the game's routine may not take".to_string())
}

/// Takes in what is to be heard. The answer is for the log. Not called from a hook.
pub fn set(wanted: bool, farm_mill_mine: NoWarcraftISound) -> String {
    let choices = Choices { farm_mill_mine };
    let data = crate::briefing::w1_data();
    let mut trouble = String::new();
    let ready = data.filter(|_| wanted).map(|data| {
        let quiet = (farm_mill_mine == NoWarcraftISound::Quiet).then(quiet_file).and_then(|made| made.map_err(|why| trouble = format!("; {why}")).ok());
        Arc::new(Ready { data, choices, quiet })
    });
    let line = match (&ready, wanted) {
        (Some(_), _) => format!("sounds: Warcraft I's are heard on the port's maps in single player; farms, lumber mills and gold mines {}{trouble}", if farm_mill_mine == NoWarcraftISound::Quiet { "are quiet" } else { "keep Warcraft II's" }),
        (None, true) => "sounds: Warcraft II's (Warcraft I Remastered was not found on this computer)".to_string(),
        (None, false) => "sounds: Warcraft II's (switched off)".to_string(),
    };
    *lock(&READY) = ready;
    line
}

/// Whether the hook on the game's file opening is needed.
pub fn wanted() -> bool {
    lock(&READY).is_some()
}

/// The file to open in place of a sound the game asks for, if any.
pub fn file(asked: &str) -> Option<CString> {
    let ready = lock(&READY).clone()?;
    match sounds::instead(asked, &ready.choices)? {
        Instead::WarcraftI(name) => plain(&ready.data.join(name)),
        Instead::Quiet => ready.quiet.clone(),
    }
}

static HANDED: AtomicU32 = AtomicU32::new(0);
static REFUSED: AtomicU32 = AtomicU32::new(0);

/// Counts a sound that was handed over, by whether the game took it.
pub fn went(taken: bool) {
    if taken { &HANDED } else { &REFUSED }.fetch_add(1, Ordering::Relaxed);
}

/// How the match that ended went, for the log.
pub fn match_ends() -> Option<String> {
    let (handed, refused) = (HANDED.swap(0, Ordering::Relaxed), REFUSED.swap(0, Ordering::Relaxed));
    (handed + refused > 0).then(|| format!("sounds: {handed} of Warcraft I's were opened in the match; {refused} were not taken by the game"))
}

// ---------------------------------------------------------------- the briefing, read aloud

static ALOUD: AtomicBool = AtomicBool::new(false);

pub fn set_aloud(on: bool) {
    ALOUD.store(on, Ordering::Release);
}

pub fn reads_aloud() -> bool {
    ALOUD.load(Ordering::Acquire)
}

/// The mission whose briefing is being read, or was: once for each time its screen is opened.
static READING: Mutex<Option<Mission>> = Mutex::new(None);

/// Plays a file while the game goes on, or stops what is playing.
fn play(file: Option<&Path>) -> bool {
    #[link(name = "winmm")]
    unsafe extern "system" {
        fn PlaySoundW(name: *const u16, module: *mut core::ffi::c_void, flags: u32) -> i32;
    }
    /// Go on at once; no sound of Windows' own if the file is not there; the name is a file's.
    const FLAGS: u32 = 0x0001 | 0x0002 | 0x0002_0000;
    match file {
        Some(file) => {
            use std::os::windows::ffi::OsStrExt;
            let name: Vec<u16> = file.as_os_str().encode_wide().chain([0]).collect();
            unsafe { PlaySoundW(name.as_ptr(), core::ptr::null_mut(), FLAGS) != 0 }
        }
        None => unsafe { PlaySoundW(core::ptr::null(), core::ptr::null_mut(), 0) != 0 },
    }
}

/// The mission whose briefing is on the screen, or none: starts and stops the speech. Called for
/// every frame of the port's screens, and answers with a line for the log where something changed.
pub fn briefing(shown: Option<Mission>) -> Option<String> {
    let before = std::mem::replace(&mut *lock(&READING), shown);
    if before == shown {
        return None;
    }
    if before.is_some() {
        play(None);
    }
    let mission = shown?;
    let file = crate::briefing::w1_data()?.join(sounds::briefing_speech(mission.side == Side::Human, mission.number)?);
    Some(format!("briefing: {} is {}", mission.name(), if file.is_file() && play(Some(&file)) { "read aloud" } else { "not read aloud: its speech could not be played" }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_path_is_as_the_game_takes_it() {
        assert_eq!(plain(&Path::new(r"C:\W1\Data").join("sound/sfx/a.wav")).unwrap().to_bytes(), br"C:\W1\Data\sound\sfx\a.wav");
        assert_eq!(plain(Path::new("C:\\Spi\u{EB}l\\a.wav")), None);
        assert_eq!(plain(Path::new(&"a".repeat(300))), None);
    }

    #[test]
    fn nothing_is_changed_while_it_is_off() {
        assert!(set(false, NoWarcraftISound::Quiet).contains("switched off"));
        assert!(!wanted());
        assert_eq!(file("gamesfx/misc/sword1.wav"), None);
    }
}
