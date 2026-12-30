//! Readers for the game files of Warcraft: Orcs & Humans, as laid out by Warcraft I Remastered
//! (`<game>\x86\Data`). Written from the files themselves; `docs/formats.md` records what each
//! fact is based on. Nothing here contains game data: it only reads the player's own install.

pub mod level;
pub mod mapdata;
pub mod program;
pub mod pud;
pub mod render;
pub mod resources;
pub mod save;
pub mod shared;
pub mod terrain;
pub mod tileset;
pub mod tiletables;
pub mod w2tileset;
pub mod winter;

use std::fmt;

/// Why a file could not be read.
#[derive(Debug)]
pub enum Error {
    /// The file is shorter than the format needs, or a size does not divide evenly.
    BadSize { what: &'static str, len: usize, want: &'static str },
    /// A value points outside the data it refers to.
    OutOfRange { what: &'static str, value: usize, limit: usize },
    /// The level file's layout was not what the reader expects.
    Layout(String),
    /// A resource number has no file in the table.
    UnknownResource(u16),
    Io(std::path::PathBuf, std::io::Error),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::BadSize { what, len, want } => write!(f, "{what}: {len} bytes, expected {want}"),
            Error::OutOfRange { what, value, limit } => write!(f, "{what}: {value} is outside 0..{limit}"),
            Error::Layout(s) => write!(f, "level layout: {s}"),
            Error::UnknownResource(id) => write!(f, "resource number {id} is not in the table"),
            Error::Io(p, e) => write!(f, "{}: {e}", p.display()),
        }
    }
}

impl std::error::Error for Error {}

pub type Result<T> = std::result::Result<T, Error>;

pub(crate) fn u16le(b: &[u8], o: usize) -> u16 {
    u16::from_le_bytes([b[o], b[o + 1]])
}

pub(crate) fn u32le(b: &[u8], o: usize) -> u32 {
    u32::from_le_bytes([b[o], b[o + 1], b[o + 2], b[o + 3]])
}
