//! How much room the game has left in memory, for the log (since 0.3.1).
//!
//! The game is a 32-bit program: everything it holds has to fit in 4 GB of addresses, and one
//! loading of a map passes more than 1 GB of pictures through it. On 2026-12-06 a loading
//! failed for want of room (the game said "Couldn't load texture ..."): the loader's report of
//! that moment showed the game had been up to 3.2 GB. So the plugin writes down how full the
//! game is each time a map begins to load and each time a match starts, and a later failure of
//! that kind can be read off its log.
//!
//! This only asks Windows how the game's addresses are laid out. Nothing is written anywhere.

/// One stretch of the game's addresses, as Windows describes it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Stretch {
    pub bytes: u64,
    pub free: bool,
}

/// How the game's addresses are used, in bytes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Room {
    /// Taken by anything at all: the program, its memory, what is only set aside.
    pub taken: u64,
    pub free: u64,
    /// The largest stretch that is free in one piece. A picture needs its memory in one piece,
    /// so this is what decides whether a big sheet can still be loaded.
    pub largest: u64,
}

/// Adds stretches up, in the order of their addresses. Free stretches that touch count as one piece.
pub fn sum(stretches: impl IntoIterator<Item = Stretch>) -> Room {
    let mut room = Room::default();
    let mut piece = 0u64;
    for stretch in stretches {
        if stretch.free {
            room.free += stretch.bytes;
            piece += stretch.bytes;
            room.largest = room.largest.max(piece);
        } else {
            room.taken += stretch.bytes;
            piece = 0;
        }
    }
    room
}

fn megabytes(bytes: u64) -> u64 {
    bytes / (1024 * 1024)
}

/// The line for the log.
pub fn line(room: &Room) -> String {
    format!(
        "memory: {} MB of the game's addresses taken, {} MB free, the largest free piece {} MB",
        megabytes(room.taken),
        megabytes(room.free),
        megabytes(room.largest)
    )
}

/// The line for the log as things are now, or a line that says it could not be told.
pub fn now() -> String {
    match room() {
        Some(room) => line(&room),
        None => "memory: could not be looked at".to_string(),
    }
}

/// How the game's addresses are used right now. Any thread.
#[cfg(windows)]
pub fn room() -> Option<Room> {
    use core::ffi::c_void;

    #[repr(C)]
    struct Info {
        base: *mut c_void,
        allocation_base: *mut c_void,
        allocation_protect: u32,
        #[cfg(target_pointer_width = "64")]
        partition: u16,
        size: usize,
        state: u32,
        protect: u32,
        kind: u32,
    }
    const FREE: u32 = 0x1_0000;
    // far more stretches than a program has; only there so the walk always ends
    const MOST: usize = 1_000_000;

    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn VirtualQuery(address: *const c_void, info: *mut Info, length: usize) -> usize;
    }

    let mut stretches = Vec::new();
    let mut at = 0usize;
    for _ in 0..MOST {
        let mut info = core::mem::MaybeUninit::<Info>::zeroed();
        // answers 0 past the last address a program can have, which ends the walk
        if unsafe { VirtualQuery(at as *const c_void, info.as_mut_ptr(), core::mem::size_of::<Info>()) } == 0 {
            break;
        }
        let info = unsafe { info.assume_init() };
        if info.size == 0 {
            break;
        }
        stretches.push(Stretch { bytes: info.size as u64, free: info.state == FREE });
        match at.checked_add(info.size) {
            Some(next) => at = next,
            None => break,
        }
    }
    (!stretches.is_empty()).then(|| sum(stretches))
}

#[cfg(not(windows))]
pub fn room() -> Option<Room> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    const MB: u64 = 1024 * 1024;

    #[test]
    fn stretches_are_added_up_and_free_ones_that_touch_are_one_piece() {
        let taken = |mb| Stretch { bytes: mb * MB, free: false };
        let free = |mb| Stretch { bytes: mb * MB, free: true };
        let room = sum([taken(300), free(100), free(150), taken(50), free(200)]);
        assert_eq!(room, Room { taken: 350 * MB, free: 450 * MB, largest: 250 * MB });
        assert_eq!(sum([]), Room::default());
    }

    #[test]
    fn the_line_is_in_megabytes() {
        let room = Room { taken: 2374 * MB, free: 1722 * MB, largest: 240 * MB + 5 };
        assert_eq!(line(&room), "memory: 2374 MB of the game's addresses taken, 1722 MB free, the largest free piece 240 MB");
    }

    #[cfg(windows)]
    #[test]
    fn this_program_can_be_looked_at() {
        let room = room().expect("Windows describes this program's addresses");
        assert!(room.taken > 0 && room.free > 0 && room.largest > 0 && room.largest <= room.free);
    }
}
