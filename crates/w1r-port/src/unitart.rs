//! A Warcraft I unit's art as a Mod Loader extension folder (`extension.json` + `art/`), for the
//! loader's `extensions pack` to turn into a `.w2rx`. First built 2026-11-28 as a trial with one
//! unit; see `docs/formats.md`, "Unit art".
//!
//! Both remasters keep a unit's HD frames in a sheet (PNG + TexturePacker JSON) with a second
//! sheet of team-colour masks, and both number the frames row by row, five facings to a row
//! (up, up-right, right, down-right, down; the game mirrors the rest). They differ in:
//!
//! - **which row is what.** Warcraft II has all walking rows, then all attack rows, then the
//!   death rows. Warcraft I mixes them: walk, attack, death, walk, attack, death ... (`rows`
//!   below says, for each Warcraft II row, which Warcraft I row to take).
//! - **the frame's canvas.** A Warcraft II frame is a fixed square (608 for a 72-pixel unit) with
//!   the unit at its middle. A Warcraft I frame is only as large as that one frame of the old
//!   sprite (16 HD pixels for each old pixel, plus a border), and where it sits is in the old
//!   sprite file (`art\unit\...\name.grp`: an offset and a size for every frame).
//! - **scale.** One map cell is 259 HD pixels in Warcraft I Remastered and 216 in Warcraft II
//!   Remastered, so the art is shrunk by the same step as the terrain: 16 HD pixels of Warcraft I
//!   become 13.5 of Warcraft II.

use crate::atlas::{Frame, Rgba};
use crate::unitscript::{self, Game};
use std::path::{Path, PathBuf};

type AnyError = Box<dyn std::error::Error>;

/// HD pixels per pixel of the old sprite, in Warcraft I Remastered's unit sheets.
const W1_HD_PER_PIXEL: f64 = 16.0;
/// The same Warcraft I pixel in Warcraft II Remastered's HD pixels (a 16-pixel cell is 216).
pub const W2_HD_PER_W1_PIXEL: f64 = 13.5;
/// The square HD canvas Warcraft II Remastered uses for a unit whose old sprite is `pixels` wide:
/// 6.75 HD pixels to one, plus 122 (608 for 72, 554 for the catapult's 64; read off the game's
/// own HD sheets).
pub fn w2_canvas(pixels: usize) -> usize {
    pixels * 27 / 4 + 122
}

/// The side of a unit's square HD canvas in Warcraft II Remastered, and how many of its HD
/// pixels one Warcraft I pixel takes there.
///
/// The Skeleton is the one unit read so far whose HD frames are not at the usual measure
/// (measured 2026-12-06 on the game's own sheet and old sprite): its old sprite is 56 pixels
/// wide, which the rule above makes 500, but its HD canvas is 225 and its picture is about
/// 3.3 HD pixels to one old pixel where a Grunt's is about 7. So it is kept at half the
/// usual measure. Warcraft I's Skeleton is then drawn to that same measure, so that whatever
/// the game does with its own Skeleton's frames it does with these.
fn measure(unit: &UnitArt) -> (usize, f64) {
    if unit.key == "skeleton" { (225, W2_HD_PER_W1_PIXEL / 2.0) } else { (w2_canvas(unit.w2_pixels), W2_HD_PER_W1_PIXEL) }
}

#[derive(Clone, Copy, PartialEq)]
pub enum Side {
    Human,
    Orc,
}

/// One unit this tool knows how to convert.
pub struct UnitArt {
    /// Name on the command line.
    pub key: &'static str,
    pub side: Side,
    /// The old sprite, relative to the game's `x86` folder, without `.grp`.
    pub w1_sprite: &'static str,
    /// The HD sheet it is in (`hd\units\units_<sheet>_sprites.json`) and its frame-name prefix.
    pub w1_sheet: &'static str,
    pub w1_prefix: &'static str,
    /// The Warcraft II unit whose behaviour and frame layout it takes (the loader's name for it).
    pub like: &'static str,
    pub name: &'static str,
    /// Warcraft I's unit type, for its numbers and its script.
    pub w1_kind: u8,
    /// The stock Warcraft II unit number it takes the place of in the port (also its script).
    pub w2_slot: u8,
    /// Width of the Warcraft II unit's old sprite canvas, in its own pixels (72, or 64 for the
    /// catapult). Its HD canvas is that at 6.75 to 1 plus 122: 608 and 554.
    pub w2_pixels: usize,
    /// The Warcraft II voice files this unit speaks with, to be replaced by Warcraft I's.
    pub voice: &'static [&'static VoiceSet],
}

/// The units that have a true counterpart in Warcraft II (the port's own pairing, `stand_in` in
/// `w1-formats`), and at the end two that have only a stand-in there. Their rows are not listed here: they are worked out from the two games' unit
/// scripts (`unitscript.rs`). Left out for now, each for a reason given in the tracker: Ogre,
/// Skeleton, Daemon.
pub const UNITS: &[UnitArt] = &[
    UnitArt { key: "footman", side: Side::Human, w1_sprite: "data/art/unit/human/grunt", w1_sheet: "human", w1_prefix: "human/grunt.grp/grunt_", like: "Footman", name: "Footman", w1_kind: 0, w2_slot: 0, w2_pixels: 72, voice: &[&HUMAN_VOICE] },
    UnitArt { key: "grunt", side: Side::Orc, w1_sprite: "data/art/unit/orc/grunt", w1_sheet: "orc", w1_prefix: "orc/grunt.grp/grunt_", like: "Grunt", name: "Grunt", w1_kind: 1, w2_slot: 1, w2_pixels: 72, voice: &[&ORC_VOICE] },
    UnitArt { key: "peasant", side: Side::Human, w1_sprite: "data/art/unit/human/peon", w1_sheet: "human", w1_prefix: "human/peon.grp/peon_", like: "Peasant", name: "Peasant", w1_kind: 2, w2_slot: 2, w2_pixels: 72, voice: &[&PEASANT_VOICE] },
    UnitArt { key: "peon", side: Side::Orc, w1_sprite: "data/art/unit/orc/peon", w1_sheet: "orc", w1_prefix: "orc/peon.grp/peon_", like: "Peon", name: "Peon", w1_kind: 3, w2_slot: 3, w2_pixels: 72, voice: &[&ORC_VOICE, &PEON_VOICE] },
    // Warcraft II's Ballista is the Human catapult under another name: the same unit number (4),
    // and the game's own sprite file for it is `Art\unit\Human\catapult.grp`. Its shot is a bolt
    // where Warcraft I's is the stone; the map's unit data changes that (`pud::set_from_w1`).
    UnitArt { key: "hcatapult", side: Side::Human, w1_sprite: "data/art/unit/human/catapult", w1_sheet: "human", w1_prefix: "human/catapult.grp/catapult_", like: "Ballista", name: "Catapult", w1_kind: 4, w2_slot: 4, w2_pixels: 64, voice: &[] },
    UnitArt { key: "catapult", side: Side::Orc, w1_sprite: "data/art/unit/orc/catapult", w1_sheet: "orc", w1_prefix: "orc/catapult.grp/catapult_", like: "Catapult", name: "Catapult", w1_kind: 5, w2_slot: 5, w2_pixels: 64, voice: &[] },
    UnitArt { key: "knight", side: Side::Human, w1_sprite: "data/art/unit/human/knight", w1_sheet: "human", w1_prefix: "human/knight.grp/knight_", like: "Knight", name: "Knight", w1_kind: 6, w2_slot: 6, w2_pixels: 72, voice: &[&KNIGHT_VOICE] },
    UnitArt { key: "archer", side: Side::Human, w1_sprite: "data/art/unit/human/spear", w1_sheet: "human", w1_prefix: "human/spear.grp/spear_", like: "Archer", name: "Archer", w1_kind: 8, w2_slot: 8, w2_pixels: 72, voice: &[&ELF_VOICE] },
    UnitArt { key: "lothar", side: Side::Human, w1_sprite: "data/art/unit/monster/lothar", w1_sheet: "special", w1_prefix: "lothar.grp/lothar_", like: "Lothar", name: "Lothar", w1_kind: 15, w2_slot: 50, w2_pixels: 72, voice: &[] },
    // Two that have only a stand-in in Warcraft II (added 2026-12-05, after Maxx444 saw Warcraft
    // II's own Axethrowers and Ogres beside the Warcraft I units in a game). The stand-in keeps
    // its behaviour and its upgrades; it is drawn, named, voiced and numbered as Warcraft I's
    // unit. Warcraft I's files call the Raider `knight` and the Spearman `spear`, as on the Human
    // side. Warcraft I's own Ogre (type 19) is paired with the same unit 7: see the tracker.
    UnitArt { key: "raider", side: Side::Orc, w1_sprite: "data/art/unit/orc/knight", w1_sheet: "orc", w1_prefix: "orc/knight.grp/knight_", like: "Ogre", name: "Raider", w1_kind: 7, w2_slot: 7, w2_pixels: 72, voice: &[&OGRE_VOICE] },
    UnitArt { key: "spearman", side: Side::Orc, w1_sprite: "data/art/unit/orc/spear", w1_sheet: "orc", w1_prefix: "orc/spear.grp/spear_", like: "Troll Axethrower", name: "Spearman", w1_kind: 9, w2_slot: 9, w2_pixels: 72, voice: &[&TROLL_VOICE] },
];

/// Units built only into the sheets the port's plugin hands the game (`unitsheets.rs`), not
/// into an Arcade package: nothing about them has been tried there.
///
/// The Skeleton: Warcraft I has two, the one its levels place (type 27, `dskel`, no team
/// colour) and the one a Necrolyte raises (type 26, `oskel`, with team colour). Warcraft II
/// has one unit for both. The levels' own is used: it is the one on the port's maps.
pub const SHEET_UNITS: &[UnitArt] = &[UnitArt {
    key: "skeleton",
    side: Side::Orc,
    w1_sprite: "data/art/unit/monster/dskel",
    w1_sheet: "special",
    w1_prefix: "dskel.grp/dskel_",
    like: "Skeleton",
    name: "Skeleton",
    w1_kind: 27,
    w2_slot: 55,
    w2_pixels: 56,
    voice: &[],
}, UnitArt {
    // Warcraft I's two wizard types use the same side-specific art but have different
    // Warcraft I animation scripts and occupy different Warcraft II units.
    key: "conjurer",
    side: Side::Human,
    w1_sprite: "data/art/unit/human/wizard",
    w1_sheet: "human",
    w1_prefix: "human/wizard.grp/wizard_",
    like: "Mage",
    name: "Conjurer",
    w1_kind: 10,
    w2_slot: 10,
    w2_pixels: 72,
    voice: &[],
}, UnitArt {
    key: "warlock",
    side: Side::Orc,
    w1_sprite: "data/art/unit/orc/wizard",
    w1_sheet: "orc",
    w1_prefix: "orc/wizard.grp/wizard_",
    like: "Death Knight",
    name: "Warlock",
    w1_kind: 11,
    w2_slot: 11,
    w2_pixels: 72,
    voice: &[],
}];

/// One of Warcraft II's voices: its folder under `Data\Gamesfx`, and its files. `what`, `yes`
/// and `annoyed` are numbered from 1; `single` pairs a file with the kind of Warcraft I line
/// that replaces it.
pub struct VoiceSet {
    folder: &'static str,
    what: (&'static str, usize),
    yes: (&'static str, usize),
    annoyed: (&'static str, usize),
    single: &'static [(&'static str, &'static str)],
}

/// File names as in the game's own `Data\Gamesfx` folders (read 2026-11-29).
const HUMAN_VOICE: VoiceSet = VoiceSet { folder: "human", what: ("hwhat", 6), yes: ("hyessir", 4), annoyed: ("hpissed", 7), single: &[("hready", "ready"), ("hhelp1", "help1"), ("hhelp2", "help2"), ("hdead", "dead"), ("hwrkdone", "wrkdone")] };
const ORC_VOICE: VoiceSet = VoiceSet { folder: "orc", what: ("owhat", 6), yes: ("oyessir", 4), annoyed: ("opissed", 7), single: &[("oready", "ready"), ("ohelp1", "help1"), ("ohelp2", "help2"), ("odead", "dead"), ("owrkdone", "wrkdone")] };
const PEASANT_VOICE: VoiceSet = VoiceSet { folder: "peasant", what: ("pswhat", 4), yes: ("psyessr", 4), annoyed: ("pspissd", 7), single: &[("psready", "ready"), ("pswrkdon", "wrkdone")] };
const PEON_VOICE: VoiceSet = VoiceSet { folder: "peon", what: ("", 0), yes: ("", 0), annoyed: ("", 0), single: &[("pnready", "ready")] };
const KNIGHT_VOICE: VoiceSet = VoiceSet { folder: "knight", what: ("knwhat", 4), yes: ("knyessr", 4), annoyed: ("knpissd", 3), single: &[("knready", "ready")] };
// Read 2026-12-05. The Troll's files are also the Berserker's, so a Berserker speaks with them too.
const OGRE_VOICE: VoiceSet = VoiceSet { folder: "ogre", what: ("ogwhat", 4), yes: ("ogyessr", 3), annoyed: ("ogpissd", 5), single: &[("ogready", "ready")] };
const TROLL_VOICE: VoiceSet = VoiceSet { folder: "troll", what: ("trwhat", 3), yes: ("tryessr", 3), annoyed: ("trpissd", 3), single: &[("trready", "ready")] };
const ELF_VOICE: VoiceSet =VoiceSet { folder: "elves", what: ("ewhat", 4), yes: ("eyessir", 4), annoyed: ("epissed", 3), single: &[("eready", "ready")] };

/// Warcraft II's free unit numbers are mostly its heroes' numbers, and the game still gives a
/// unit there the hero's portrait and the hero's own nine voice lines (three "what", three "yes",
/// three annoyed): seen in a game on 2026-11-29 with number 20, which is Alleria's. The loader has
/// no setting for a unit's portrait, but an extension may replace sound files, so the hero's
/// lines are replaced. Folder and file prefix under `Data\Gamesfx`, and how the annoyed lines are
/// spelt. Only number 20 has been heard in a game.
fn hero_voice(slot: u8) -> Option<(&'static str, &'static str, &'static str)> {
    match slot {
        20 => Some(("aleria", "al", "pissd")),
        24 => Some(("khadgar", "kh", "pissd")),
        44 => Some(("turalyon", "tu", "pissd")),
        46 => Some(("danath", "dn", "pisd")),
        _ => None,
    }
}

/// Which Warcraft I voice line (in `data\sound\sfx`, without `.wav`) goes in place of which
/// Warcraft II sound file (path under `Data`, lower case, as the loader wants it).
///
/// Warcraft I has one voice for each race: five "what", two "yes" (Orc: four), three annoyed,
/// and one each for ready, work done, help and death. In Warcraft II the Footman speaks with a
/// shared Human voice, but the Knight, the Archer and the Peasant have voices of their own. So
/// each unit's own Warcraft II files are replaced by its race's Warcraft I lines, going round
/// again where Warcraft II has more files than Warcraft I has lines.
///
/// A new unit in a hero's number speaks with the hero's nine lines instead; those are replaced.
fn voice_lines(units: &[&UnitArt], new_slot: Option<u8>) -> Vec<(String, String)> {
    let ours = |side: Side, kind: &str, n: usize| -> String {
        let p = if side == Side::Human { "h" } else { "o" };
        match kind {
            "what" => format!("{p}what{}", n % 5 + 1),
            "yes" => format!("{p}yessir{}", n % (if side == Side::Human { 2 } else { 4 }) + 1),
            "annoyed" => format!("{p}pissed{}", n % 3 + 1),
            other => format!("{p}{other}"),
        }
    };
    let mut lines: Vec<(String, String)> = Vec::new();
    if let Some(slot) = new_slot {
        if let (Some((folder, prefix, annoyed)), Some(unit)) = (hero_voice(slot), units.first()) {
            for n in 0..3 {
                lines.push((format!("gamesfx/{folder}/{prefix}what{}.wav", n + 1), ours(unit.side, "what", n)));
                lines.push((format!("gamesfx/{folder}/{prefix}yessr{}.wav", n + 1), ours(unit.side, "yes", n)));
                lines.push((format!("gamesfx/{folder}/{prefix}{annoyed}{}.wav", n + 1), ours(unit.side, "annoyed", n)));
            }
        }
        return lines;
    }
    for unit in units {
        for set in unit.voice {
            for (kind, (stem, count)) in [("what", set.what), ("yes", set.yes), ("annoyed", set.annoyed)] {
                for n in 0..count {
                    lines.push((format!("gamesfx/{}/{stem}{}.wav", set.folder, n + 1), ours(unit.side, kind, n)));
                }
            }
            for (theirs, kind) in set.single {
                lines.push((format!("gamesfx/{}/{theirs}.wav", set.folder), ours(unit.side, kind, 0)));
            }
        }
    }
    lines.sort();
    lines.dedup_by(|a, b| a.0 == b.0);
    lines
}

/// A Warcraft I sound as Warcraft II keeps its own: 16-bit, 22050 a second, one channel.
/// Warcraft I Remastered's effects are 8-bit at 11025; each sample is widened and one is put
/// half-way between every two.
fn widen_sound(bytes: &[u8]) -> Result<Vec<u8>, AnyError> {
    if bytes.len() < 12 || &bytes[0..4] != b"RIFF" || &bytes[8..12] != b"WAVE" {
        return Err("not a WAV file".into());
    }
    let (mut at, mut format, mut data) = (12, None, None);
    while at + 8 <= bytes.len() {
        let size = u32::from_le_bytes([bytes[at + 4], bytes[at + 5], bytes[at + 6], bytes[at + 7]]) as usize;
        let body = bytes.get(at + 8..(at + 8 + size).min(bytes.len())).ok_or("a chunk runs past the end")?;
        match &bytes[at..at + 4] {
            b"fmt " => format = Some(body),
            b"data" => data = Some(body),
            _ => {}
        }
        at += 8 + size + (size & 1);
    }
    let (format, data) = (format.ok_or("no format chunk")?, data.ok_or("no data chunk")?);
    if format.len() < 16 {
        return Err("short format chunk".into());
    }
    let kind = u16::from_le_bytes([format[0], format[1]]);
    let channels = u16::from_le_bytes([format[2], format[3]]);
    let rate = u32::from_le_bytes([format[4], format[5], format[6], format[7]]);
    let bits = u16::from_le_bytes([format[14], format[15]]);
    if kind != 1 || channels != 1 {
        return Err(format!("only plain one-channel sound is handled (kind {kind}, {channels} channels)").into());
    }
    let samples: Vec<i16> = match bits {
        8 => data.iter().map(|&b| ((b as i16) - 128) << 8).collect(),
        16 => data.as_chunks::<2>().0.iter().map(|c| i16::from_le_bytes(*c)).collect(),
        _ => return Err(format!("{bits}-bit sound is not handled").into()),
    };
    let samples: Vec<i16> = match rate {
        22050 => samples,
        11025 => {
            let mut out = Vec::with_capacity(samples.len() * 2);
            for (i, &s) in samples.iter().enumerate() {
                let next = samples.get(i + 1).copied().unwrap_or(s);
                out.push(s);
                out.push(((s as i32 + next as i32) / 2) as i16);
            }
            out
        }
        _ => return Err(format!("a rate of {rate} is not handled").into()),
    };
    let mut out = Vec::with_capacity(44 + samples.len() * 2);
    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&(36 + samples.len() as u32 * 2).to_le_bytes());
    out.extend_from_slice(b"WAVEfmt ");
    out.extend_from_slice(&16u32.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&22050u32.to_le_bytes());
    out.extend_from_slice(&44100u32.to_le_bytes());
    out.extend_from_slice(&2u16.to_le_bytes());
    out.extend_from_slice(&16u16.to_le_bytes());
    out.extend_from_slice(b"data");
    out.extend_from_slice(&(samples.len() as u32 * 2).to_le_bytes());
    for s in samples {
        out.extend_from_slice(&s.to_le_bytes());
    }
    Ok(out)
}

/// Where each frame of the old sprite sits: offset and size in old pixels, and the sprite's
/// full canvas.
struct OldSprite {
    canvas: (usize, usize),
    frames: Vec<(usize, usize, usize, usize)>,
}

fn read_old_sprite(bytes: &[u8]) -> Result<OldSprite, AnyError> {
    if bytes.len() < 4 {
        return Err("the sprite file is too short".into());
    }
    let count = u16::from_le_bytes([bytes[0], bytes[1]]) as usize;
    let canvas = (bytes[2] as usize, bytes[3] as usize);
    if bytes.len() < 4 + count * 8 {
        return Err("the sprite file is shorter than its frame table".into());
    }
    let frames = (0..count)
        .map(|i| {
            let o = 4 + i * 8;
            (bytes[o] as usize, bytes[o + 1] as usize, bytes[o + 2] as usize, bytes[o + 3] as usize)
        })
        .collect();
    Ok(OldSprite { canvas, frames })
}

/// One frame of an HD sheet: where its picture is in the sheet, and where that picture sits in
/// the frame's untrimmed canvas.
struct SheetFrame {
    rect: Frame,
    at: (usize, usize),
    source: (usize, usize),
}

struct Sheet {
    picture: Rgba,
    frames: std::collections::BTreeMap<String, SheetFrame>,
}

fn read_sheet(json: &Path) -> Result<Sheet, AnyError> {
    let text = std::fs::read_to_string(json).map_err(|e| format!("{}: {e}", json.display()))?;
    let doc: serde_json::Value = serde_json::from_str(text.trim_start_matches('\u{feff}'))?;
    let number = |v: &serde_json::Value, key: &str| v[key].as_u64().map(|n| n as usize).unwrap_or(0);
    let mut frames = std::collections::BTreeMap::new();
    let entries = doc["frames"].as_object().ok_or_else(|| format!("{}: no \"frames\" table", json.display()))?;
    for (name, e) in entries {
        if e["rotated"].as_bool() == Some(true) {
            return Err(format!("{}: frame {name} is stored turned, which this tool does not undo", json.display()).into());
        }
        let (f, s, full) = (&e["frame"], &e["spriteSourceSize"], &e["sourceSize"]);
        frames.insert(
            name.clone(),
            SheetFrame {
                rect: Frame { x: number(f, "x"), y: number(f, "y"), w: number(f, "w"), h: number(f, "h") },
                at: (number(s, "x"), number(s, "y")),
                source: (number(full, "w"), number(full, "h")),
            },
        );
    }
    Ok(Sheet { picture: Rgba::read_png(&json.with_extension("png"))?, frames })
}

/// A converted frame: the shrunk picture and where its top-left corner goes on the Warcraft II
/// canvas (already cut to what fits on it).
pub struct Placed {
    pub picture: Rgba,
    pub at: (usize, usize),
}

/// Warcraft I's HD sheets of one terrain (`units_forest_*` or `units_swamp_*`: its buildings
/// and the Gold Mine are drawn afresh for each terrain), read once, for taking single frames
/// to Warcraft II's canvases.
pub struct Terrain {
    sprites: Sheet,
    masks: Sheet,
}

impl Terrain {
    pub fn read(root: &Path, terrain: &str) -> Result<Terrain, AnyError> {
        let sheets = root.join("data").join("hd").join("units");
        Ok(Terrain {
            sprites: read_sheet(&sheets.join(format!("units_{terrain}_sprites.json")))?,
            masks: read_sheet(&sheets.join(format!("units_{terrain}_masks.json")))?,
        })
    }

    fn old(root: &Path, sprite: &str, index: usize) -> Result<(OldSprite, String), AnyError> {
        let old_path = root.join(format!("{sprite}.grp"));
        let old = read_old_sprite(&std::fs::read(&old_path).map_err(|e| format!("{}: {e}", old_path.display()))?)?;
        let mut parts = sprite.rsplit('/');
        let (stem, folder) = (parts.next().unwrap_or(""), parts.next().unwrap_or(""));
        Ok((old, format!("{folder}/{stem}.grp/{stem}_{index}")))
    }

    /// How many cells across a Warcraft I building stands on, from its old sprite's canvas: a
    /// cell is 16 old pixels, and the canvas is the ground and half a cell more on every side
    /// (48 for the Farm's 2 cells, 64 for the Town Hall's 3). Warcraft I's Kennel is 3 by 2;
    /// it is placed over Warcraft II's square Ogre Mound, so use the wider footprint.
    pub fn cells(root: &Path, sprite: &str) -> Result<usize, AnyError> {
        let (old, _) = Self::old(root, sprite, 0)?;
        if old.canvas.0 < 32 || old.canvas.1 < 32 || !old.canvas.0.is_multiple_of(16) || !old.canvas.1.is_multiple_of(16) {
            return Err(format!("{sprite}: a canvas of {} x {} is not a building's as this tool knows them", old.canvas.0, old.canvas.1).into());
        }
        Ok((old.canvas.0.max(old.canvas.1)) / 16 - 1)
    }

    /// The measure (Warcraft II HD pixels to one Warcraft I pixel) at which these frames, each
    /// an old sprite's path and a frame's number, all stay inside a square canvas `canvas` wide
    /// with the middle of their old canvas on its middle: the port's usual 13.5, or less for a
    /// picture that reaches further from its middle than Warcraft II leaves room for.
    pub fn measure_that_fits(&self, root: &Path, frames: &[(String, usize)], canvas: usize) -> Result<f64, AnyError> {
        let mut furthest = 0f64;
        for (sprite, index) in frames {
            let (old, name) = Self::old(root, sprite, *index)?;
            furthest = furthest.max(reach(&self.sprites, &name, &old, *index)?.ok_or_else(|| format!("frame {name} is missing or empty"))?);
        }
        // a pixel to spare on each side, for the rounding when the picture is placed
        let room = canvas as f64 / 2.0 - 1.0;
        Ok(if furthest * W2_HD_PER_W1_PIXEL / W1_HD_PER_PIXEL <= room { W2_HD_PER_W1_PIXEL } else { room / furthest * W1_HD_PER_PIXEL })
    }

    /// Frame `index` of the old sprite `sprite` (its path under the game's folder, without
    /// `.grp`), at `per_w1_pixel` Warcraft II HD pixels to one of Warcraft I's, the middle of
    /// its old canvas on the middle of a square Warcraft II canvas `canvas` wide: the picture,
    /// its team-colour mask where Warcraft I has one, and whether the picture had to be cut at
    /// the canvas's edge.
    pub fn frame(&self, root: &Path, sprite: &str, index: usize, canvas: usize, per_w1_pixel: f64) -> Result<(Placed, Option<Placed>, bool), AnyError> {
        let (old, name) = Self::old(root, sprite, index)?;
        self.taken(&old, &name, index, canvas, per_w1_pixel)
    }

    /// Frame `index` of a shot or a hit (`data/art/unit/other/<stem>.grp`; the sheets list
    /// these under `common/`), at the port's usual measure, the middle of its old canvas on the
    /// middle of a square Warcraft II canvas `canvas` wide; and whether it had to be cut at the
    /// canvas's edge. Warcraft II's shots have no place for a team colour, so one that has a
    /// mask in Warcraft I is refused.
    pub fn shot(&self, root: &Path, stem: &str, index: usize, canvas: usize) -> Result<(Placed, bool), AnyError> {
        let (old, name) = Self::old(root, &format!("data/art/unit/other/{stem}"), index)?;
        let name = format!("common/{name}");
        let (placed, mask, cut) = self.taken(&old, &name, index, canvas, W2_HD_PER_W1_PIXEL)?;
        if mask.is_some() {
            return Err(format!("frame {name} has a team-colour mask, which a Warcraft II shot has no place for").into());
        }
        Ok((placed, cut))
    }

    fn taken(&self, old: &OldSprite, name: &str, index: usize, canvas: usize, per_w1_pixel: f64) -> Result<(Placed, Option<Placed>, bool), AnyError> {
        let measure = (canvas, per_w1_pixel);
        let placed = place(&self.sprites, name, old, index, measure)?.ok_or_else(|| format!("frame {name} is missing or empty"))?;
        let f = &self.sprites.frames[name];
        let scale = per_w1_pixel / W1_HD_PER_PIXEL;
        let cut = placed.picture.width + 1 < (f.rect.w as f64 * scale) as usize || placed.picture.height + 1 < (f.rect.h as f64 * scale) as usize;
        let mask = place(&self.masks, &format!("{name}_team"), old, index, measure)?;
        Ok((placed, mask, cut))
    }
}

/// How far a frame's picture reaches from the middle of its old canvas, across or down, in
/// Warcraft I HD pixels (the same reckoning as `place`).
fn reach(sheet: &Sheet, name: &str, old: &OldSprite, index: usize) -> Result<Option<f64>, AnyError> {
    let Some(f) = sheet.frames.get(name) else { return Ok(None) };
    if f.rect.w == 0 || f.rect.h == 0 {
        return Ok(None);
    }
    let (ox, oy, ow, oh) = *old.frames.get(index).ok_or_else(|| format!("the old sprite has no frame {index}"))?;
    let side = |offset: usize, pixels: usize, source: usize, trim: usize, canvas: usize, length: usize| {
        let border = (source as f64 - pixels as f64 * W1_HD_PER_PIXEL) / 2.0;
        let near = offset as f64 * W1_HD_PER_PIXEL - border + trim as f64 - canvas as f64 * W1_HD_PER_PIXEL / 2.0;
        near.abs().max((near + length as f64).abs())
    };
    Ok(Some(side(ox, ow, f.source.0, f.at.0, old.canvas.0, f.rect.w).max(side(oy, oh, f.source.1, f.at.1, old.canvas.1, f.rect.h))))
}

/// Takes one Warcraft I frame to its place on the Warcraft II canvas.
fn place(sheet: &Sheet, name: &str, old: &OldSprite, index: usize, (canvas, per_w1_pixel): (usize, f64)) -> Result<Option<Placed>, AnyError> {
    let Some(f) = sheet.frames.get(name) else { return Ok(None) };
    if f.rect.w == 0 || f.rect.h == 0 {
        return Ok(None);
    }
    let (ox, oy, ow, oh) = *old.frames.get(index).ok_or_else(|| format!("the old sprite has no frame {index}"))?;
    // the HD frame is the old frame at 16 to 1 with a border round it: share the difference
    let border = |source: usize, pixels: usize| (source as f64 - pixels as f64 * W1_HD_PER_PIXEL) / 2.0;
    let scale = per_w1_pixel / W1_HD_PER_PIXEL;
    // top-left of the trimmed picture, in Warcraft I HD pixels from the old canvas's middle
    let from_middle = |offset: usize, border: f64, trim: usize, canvas: usize| {
        offset as f64 * W1_HD_PER_PIXEL - border + trim as f64 - canvas as f64 * W1_HD_PER_PIXEL / 2.0
    };
    let x = canvas as f64 / 2.0 + from_middle(ox, border(f.source.0, ow), f.at.0, old.canvas.0) * scale;
    let y = canvas as f64 / 2.0 + from_middle(oy, border(f.source.1, oh), f.at.1, old.canvas.1) * scale;
    let (w, h) = (((f.rect.w as f64 * scale).round() as usize).max(1), ((f.rect.h as f64 * scale).round() as usize).max(1));
    let shrunk = sheet.picture.crop(f.rect).resized(w, h);
    // cut to the canvas
    let (x, y) = (x.round() as i64, y.round() as i64);
    let (left, top) = ((-x).max(0) as usize, (-y).max(0) as usize);
    let (right, bottom) = (w.min((canvas as i64 - x).max(0) as usize), h.min((canvas as i64 - y).max(0) as usize));
    if left >= right || top >= bottom {
        return Ok(None);
    }
    let picture = shrunk.crop(Frame { x: left, y: top, w: right - left, h: bottom - top });
    Ok(Some(Placed { picture, at: ((x + left as i64) as usize, (y + top as i64) as usize) }))
}

/// Writes placed frames as a sheet: a grid of cells as large as the largest frame, each frame
/// recorded as trimmed, with its place on the canvas.
fn write_sheet(path: &Path, frames: &[(String, Placed)], canvas: usize) -> Result<(usize, usize), AnyError> {
    let cell_w = frames.iter().map(|(_, p)| p.picture.width).max().unwrap_or(1) + 2;
    let cell_h = frames.iter().map(|(_, p)| p.picture.height).max().unwrap_or(1) + 2;
    let columns = (4096 / cell_w).max(1);
    let rows = frames.len().div_ceil(columns);
    let mut page = Rgba::new(columns * cell_w, rows * cell_h);
    let mut table = serde_json::Map::new();
    for (i, (name, p)) in frames.iter().enumerate() {
        let (x, y) = (i % columns * cell_w + 1, i / columns * cell_h + 1);
        page.paste(&p.picture, x, y);
        table.insert(
            name.clone(),
            serde_json::json!({
                "frame": {"x": x, "y": y, "w": p.picture.width, "h": p.picture.height},
                "rotated": false,
                "trimmed": true,
                "spriteSourceSize": {"x": p.at.0, "y": p.at.1, "w": p.picture.width, "h": p.picture.height},
                "sourceSize": {"w": canvas, "h": canvas}
            }),
        );
    }
    let png = path.with_extension("png");
    page.write_png(&png)?;
    let doc = serde_json::json!({
        "frames": table,
        "meta": {
            "app": "w1r-port",
            "version": "1.0",
            "image": png.file_name().map(|n| n.to_string_lossy().into_owned()),
            "format": "RGBA8888",
            "size": {"w": page.width, "h": page.height},
            "scale": "1"
        }
    });
    std::fs::write(path.with_extension("json"), serde_json::to_string_pretty(&doc)?)?;
    Ok((page.width, page.height))
}

/// What converting one unit's art gave, for the report.
struct Converted {
    rows: Vec<usize>,
    notes: Vec<String>,
    old_frames: usize,
    old_canvas: (usize, usize),
    frames: usize,
    masks: usize,
    cut_off: usize,
    sheet: (usize, usize),
}

/// Writes one unit's two sheets into `dir\art`, its frames in the order Warcraft II's script
/// for the unit `w2_unit` plays them.
fn convert(root: &Path, scripts: (&[u8], &[u8]), unit: &UnitArt, w2_unit: u8, dir: &Path) -> Result<Converted, AnyError> {
    convert_look(root, scripts, unit, w2_unit, dir, (unit.w1_sprite, unit.w1_prefix), &format!("w1{}", unit.key))
}

/// A worker's two loaded looks. Both games keep them as sprites of their own beside the
/// worker's (`peon`), with the same 65 frames in the same rows: `peong` with gold, `peonl` with
/// lumber. The game shows them by itself while the worker carries something. A unit entry of an
/// extension has one `art`, and the loader redraws unit types only, not these looks (asked of
/// its tool on 2026-12-05: an entry takes `slot`, `name`, `like`, `art`, `art_eras`, `train`,
/// `hotkey`; a `slot` above the unit types is refused).
///
/// So each loaded look goes into the package as a unit type of its own in one of the free
/// numbers (decided by Maxx444 on 2026-12-05, "Spare slots"): the loader then carries its
/// pictures to every player of the match and puts them in its own sheets. Nothing trains such a
/// unit and no map places one. The port's plugin points the worker's loaded look at it.
const LOADS: [(&str, &str, &str); 2] = [("peong", "gold", "Gold"), ("peonl", "lumber", "Lumber")];

/// The free unit type a worker's loaded look takes. The plugin knows the same four numbers
/// (`LOADED_WORKERS` in `w1r-plugin`), so a change here is a change there.
pub fn loaded_slot(key: &str, what: &str) -> Option<u8> {
    match (key, what) {
        ("peasant", "gold") => Some(20),
        ("peasant", "lumber") => Some(21),
        ("peon", "gold") => Some(22),
        ("peon", "lumber") => Some(23),
        _ => None,
    }
}

/// The unit as it looks with a load: the loaded sprite's file and its frames' prefix, or nothing
/// for a unit that is not a worker.
fn loaded(unit: &UnitArt, stem: &str) -> Option<(String, String)> {
    let sprite = unit.w1_sprite.strip_suffix("/peon")?;
    let prefix = unit.w1_prefix.strip_suffix("peon.grp/peon_")?;
    Some((format!("{sprite}/{stem}"), format!("{prefix}{stem}.grp/{stem}_")))
}

/// The same for one look of a unit: `look` is the old sprite (without `.grp`) and the frame-name
/// prefix in the HD sheet, `art` the name the two sheets and their frames get.
fn convert_look(root: &Path, scripts: (&[u8], &[u8]), unit: &UnitArt, w2_unit: u8, dir: &Path, look: (&str, &str), art: &str) -> Result<Converted, AnyError> {
    let made = look_frames(root, scripts, unit, w2_unit, look, art)?;
    let sheet = write_sheet(&dir.join("art").join(format!("{art}.json")), &made.pictures, made.canvas)?;
    write_sheet(&dir.join("art").join(format!("{art}_masks.json")), &made.team, made.canvas)?;
    Ok(Converted {
        rows: made.rows,
        notes: made.notes,
        old_frames: made.old_frames,
        old_canvas: made.old_canvas,
        frames: made.pictures.len(),
        masks: made.team.len(),
        cut_off: made.cut_off,
        sheet,
    })
}

/// One look of a unit as Warcraft II wants it, before it is written anywhere: its frames in the
/// order Warcraft II plays them, named `<art>_0` up, and their team-colour masks, named
/// `<art>_0_team` up, each with its place on the Warcraft II canvas.
pub struct Look {
    pub pictures: Vec<(String, Placed)>,
    pub team: Vec<(String, Placed)>,
    /// The side of the square canvas the places are counted on.
    pub canvas: usize,
    pub rows: Vec<usize>,
    pub notes: Vec<String>,
    pub old_frames: usize,
    pub old_canvas: (usize, usize),
    pub cut_off: usize,
    /// The old sprite the look is from (its path under the game's folder, without `.grp`) and,
    /// for each frame in Warcraft II's order, the old sprite's frame and whether Warcraft I
    /// Remastered has a team-colour mask for it. For the classic sprite (`classicart.rs`).
    pub old_sprite: String,
    pub sources: Vec<(usize, bool)>,
}

/// A unit's own look and, for a worker, its two loaded looks, each under the name Warcraft II
/// gives that look's sprite: `stem` for the unit's own (`grunt`, `peon`, ...), then `peong` and
/// `peonl`. For `unitsheets`, which puts them into the game's own sheets under those names.
pub fn looks(root: &Path, scripts: (&[u8], &[u8]), unit: &UnitArt, stem: &str) -> Result<Vec<(String, Look)>, AnyError> {
    let mut out = vec![(stem.to_string(), look_frames(root, scripts, unit, unit.w2_slot, (unit.w1_sprite, unit.w1_prefix), stem)?)];
    for (loaded_stem, _, _) in LOADS {
        if let Some((sprite, prefix)) = loaded(unit, loaded_stem) {
            out.push((loaded_stem.to_string(), look_frames(root, scripts, unit, unit.w2_slot, (&sprite, &prefix), loaded_stem)?));
        }
    }
    Ok(out)
}

fn look_frames(root: &Path, scripts: (&[u8], &[u8]), unit: &UnitArt, w2_unit: u8, look: (&str, &str), art: &str) -> Result<Look, AnyError> {
    let old_path = root.join(format!("{}.grp", look.0));
    let old = read_old_sprite(&std::fs::read(&old_path).map_err(|e| format!("{}: {e}", old_path.display()))?)?;
    let sheets = root.join("data").join("hd").join("units");
    let sprites = read_sheet(&sheets.join(format!("units_{}_sprites.json", unit.w1_sheet)))?;
    let masks = read_sheet(&sheets.join(format!("units_{}_masks.json", unit.w1_sheet)))?;
    let ours = unitscript::moves(scripts.0, unit.w1_kind as usize, Game::One).map_err(|e| format!("Warcraft I's script for {}: {e}", unit.name))?;
    let theirs = unitscript::moves(scripts.1, w2_unit as usize, Game::Two).map_err(|e| format!("Warcraft II's script for unit {w2_unit}: {e}"))?;
    let (rows, notes) = unitscript::row_map(&ours, &theirs);
    let (canvas, per_w1_pixel) = measure(unit);
    let (mut pictures, mut team, mut sources) = (Vec::new(), Vec::new(), Vec::new());
    let mut cut_off = 0;
    for (row, &w1_row) in rows.iter().enumerate() {
        for column in 0..5 {
            let (target, source) = (row * 5 + column, w1_row * 5 + column);
            let name = format!("{}{source}", look.1);
            let placed = place(&sprites, &name, &old, source, (canvas, per_w1_pixel))?.ok_or_else(|| format!("frame {name} is missing or empty"))?;
            let f = &sprites.frames[&name];
            let scale = per_w1_pixel / W1_HD_PER_PIXEL;
            if placed.picture.width + 1 < (f.rect.w as f64 * scale) as usize || placed.picture.height + 1 < (f.rect.h as f64 * scale) as usize {
                cut_off += 1;
            }
            pictures.push((format!("{art}_{target}"), placed));
            let mask = place(&masks, &format!("{name}_team"), &old, source, (canvas, per_w1_pixel))?;
            sources.push((source, mask.is_some()));
            if let Some(mask) = mask {
                team.push((format!("{art}_{target}_team"), mask));
            }
        }
    }
    Ok(Look { pictures, team, canvas, rows, notes, old_frames: old.frames.len(), old_canvas: old.canvas, cut_off, old_sprite: look.0.to_string(), sources })
}

/// Builds an extension folder: one unit (`footman`), or every unit of a side that has a true
/// Warcraft II counterpart (`human`, `orc`).
///
/// The loader takes a unit entry in two ways (asked of its tool on 2026-11-28). With no `like`
/// and a stock unit's number, that unit is renamed and redrawn: **this is what the port does**
/// (decided by Maxx444 the same day), because the maps, the computer's scripts and the buttons
/// all name stock units. With a `like` and one of the fifteen free numbers (20-25, 34-37, 44,
/// 46-48, 54) it is a new unit beside the stock ones: `new_slot` asks for that, for trying one
/// unit next to its Warcraft II counterpart, and for a later project that keeps both games' units.
pub fn build(root: &Path, w2_data: &Path, key: &str, new_slot: Option<u8>, out: Option<PathBuf>) -> Result<(), AnyError> {
    let group = match key {
        "human" => Some(Side::Human),
        "orc" => Some(Side::Orc),
        _ => None,
    };
    let units: Vec<&UnitArt> = match group {
        Some(side) => UNITS.iter().filter(|u| u.side == side).collect(),
        None => vec![UNITS.iter().find(|u| u.key == key).ok_or_else(|| {
            format!("'{key}' is not a unit this tool can convert yet: {}, or human / orc for all of a side", UNITS.iter().map(|u| u.key).collect::<Vec<_>>().join(", "))
        })?],
    };
    if group.is_some() && new_slot.is_some() {
        return Err("--new-slot is for one unit at a time".into());
    }
    let numbers = w1_formats::program::Numbers::load(root)?;
    let w1_script = std::fs::read(root.join("data").join("scripts").join("script.bin")).map_err(|e| format!("Warcraft I's unit script: {e}"))?;
    let w2_path = w2_data.join("Rez").join("script.bin");
    let w2_script = std::fs::read(&w2_path).map_err(|e| format!("{}: {e}", w2_path.display()))?;

    let side_name = |s: Side| if s == Side::Human { "Human" } else { "Orc" };
    let (id, title, description) = match (group, new_slot) {
        (Some(side), _) => (
            format!("w1-units-{}", side_name(side).to_lowercase()),
            // the loader allows an extension's name 40 bytes
            format!("Warcraft I units: {}", side_name(side)),
            format!("For the Warcraft I port: Warcraft II's {} units that Warcraft I also has or that stand in for one of its own, drawn with Warcraft I's art, speaking with its voice and given its numbers.", side_name(side)),
        ),
        (None, None) => (
            format!("w1-{}", units[0].key),
            format!("Warcraft I {}", units[0].name),
            format!("For the Warcraft I port: Warcraft II's {} drawn with Warcraft I's art and given its numbers.", units[0].like),
        ),
        (None, Some(_)) => (
            format!("w1-{}-new", units[0].key),
            format!("Warcraft I {} (new unit)", units[0].name),
            format!("A trial: Warcraft I's {} as a new unit, trained at the Barracks beside the Warcraft II one.", units[0].name),
        ),
    };
    let dir = out.unwrap_or_else(|| PathBuf::from("out").join("ext").join(&id));
    std::fs::create_dir_all(dir.join("art"))?;
    println!("wrote {}", dir.display());

    let (mut entries, mut rules) = (Vec::new(), serde_json::Map::new());
    for unit in &units {
        let slot = new_slot.unwrap_or(unit.w2_slot);
        let art = format!("w1{}", unit.key);
        let done = convert(root, (&w1_script[..], &w2_script[..]), unit, unit.w2_slot, &dir)?;
        entries.push(match new_slot {
            None => serde_json::json!({ "slot": slot, "name": unit.name, "art": art }),
            Some(_) => serde_json::json!({
                "slot": slot,
                "name": format!("{} (Warcraft I)", unit.name),
                "like": unit.like,
                "art": art,
                "train": ["Barracks"],
                "hotkey": "w"
            }),
        });
        let stats = numbers.stats(unit.w1_kind).ok_or("no numbers for this unit type")?;
        let mut numbers = serde_json::json!({
            "hp": stats.hit_points,
            "armor": stats.armor,
            "basic": stats.basic_damage,
            "pierce": stats.piercing_damage,
            "range": stats.range,
            "gold": stats.gold as u32 * 10,
            "lumber": stats.lumber as u32 * 10
        });
        // The Human Catapult throws the stone, as Warcraft II's Catapult does, not the Ballista's
        // bolt. The loader's rules take a `missile` number (its tool names the key; found
        // 2026-11-29), so the package says so itself and does not lean on the map.
        // The Spearman shoots Warcraft I's one arrow, as its Archer does, not the Axethrower's axe.
        let mut shot = None;
        let borrowed = match unit.w1_kind {
            w1_formats::pud::W1_HUMAN_CATAPULT => Some(("the stock Catapult's", "the Ballista's bolt", None)),
            w1_formats::pud::W1_SPEARMAN => Some(("the stock Archer's arrow", "the Axethrower's axe", Some(w1_formats::pud::W2_ARCHER))),
            _ => None,
        };
        if let Some((whose, instead_of, from)) = borrowed {
            let path = w2_data.join("Rez").join("unitdato.dat");
            let table = std::fs::read(&path).map_err(|e| format!("{}: {e}", path.display()))?;
            let found = match from {
                Some(unit) => w1_formats::pud::stock_shot(&table, unit),
                None => w1_formats::pud::stock_catapult_shot(&table),
            };
            let missile = found.ok_or_else(|| format!("{}: not the unit data this tool knows", path.display()))?;
            numbers["missile"] = serde_json::json!(missile);
            shot = Some((missile, whose, instead_of));
        }
        rules.insert(slot.to_string(), numbers);
        match new_slot {
            None => println!("  {:<9} Warcraft I type {}: takes the place of Warcraft II's {} (unit {slot})", unit.name, unit.w1_kind, unit.like),
            Some(_) => println!("  {:<9} Warcraft I type {}: a new unit in free slot {slot}, behaving like Warcraft II's {}", unit.name, unit.w1_kind, unit.like),
        }
        println!(
            "            {} frames from {} ({} x {} canvas); Warcraft II rows take Warcraft I rows {:?}; {} team-colour masks; sheet {} x {}",
            done.frames, done.old_frames, done.old_canvas.0, done.old_canvas.1, done.rows, done.masks, done.sheet.0, done.sheet.1
        );
        for note in &done.notes {
            println!("            {note}");
        }
        if done.cut_off > 0 {
            let (canvas, _) = measure(unit);
            println!("            {} frames reach past the {canvas} x {canvas} canvas and are cut at its edge", done.cut_off);
        }
        println!(
            "            hit points {}, armor {}, damage {} + {}, range {}, gold {}, lumber {}",
            stats.hit_points,
            stats.armor,
            stats.basic_damage,
            stats.piercing_damage,
            stats.range,
            stats.gold as u32 * 10,
            stats.lumber as u32 * 10
        );
        if let Some((missile, whose, instead_of)) = shot {
            println!("            shot: {whose} (missile {missile}), in place of {instead_of}");
        }
        // A worker's loaded looks: each a unit type of its own in a free number, like the worker.
        if new_slot.is_none() {
            for (stem, what, title) in LOADS {
                let (Some((sprite, prefix)), Some(spare)) = (loaded(unit, stem), loaded_slot(unit.key, what)) else { continue };
                let art = format!("w1{}_{what}", unit.key);
                let done = convert_look(root, (&w1_script[..], &w2_script[..]), unit, unit.w2_slot, &dir, (&sprite, &prefix), &art)?;
                entries.push(serde_json::json!({ "slot": spare, "name": format!("{} with {title}", unit.name), "like": unit.like, "art": art }));
                println!(
                    "            carrying {what}: {} frames and {} masks from {stem}.grp, in the same rows; in the package as a unit type of its own, free number {spare}",
                    done.frames, done.masks
                );
            }
        }
    }

    // the voice: Warcraft I's own lines over the Warcraft II files these units would play
    let lines = voice_lines(&units, new_slot);
    let mut sounds = serde_json::Map::new();
    if !lines.is_empty() {
        std::fs::create_dir_all(dir.join("sounds"))?;
    }
    let mut written = std::collections::BTreeSet::new();
    for (theirs, ours) in &lines {
        let name = format!("w1-{ours}");
        if written.insert(name.clone()) {
            let from = root.join("data").join("sound").join("sfx").join(format!("{ours}.wav"));
            let sound = widen_sound(&std::fs::read(&from).map_err(|e| format!("{}: {e}", from.display()))?)
                .map_err(|e| format!("{}: {e}", from.display()))?;
            std::fs::write(dir.join("sounds").join(format!("{name}.wav")), sound)?;
        }
        sounds.insert(theirs.clone(), serde_json::Value::String(name));
    }

    let mut extension = serde_json::json!({
        "schema": 1,
        "id": id,
        "version": "0.7.0",
        "name": title,
        "description": description,
        "author": "Maxx444",
        "units": entries,
        "rules": { "units": rules }
    });
    if !sounds.is_empty() {
        extension["sounds"] = serde_json::Value::Object(sounds);
    }
    std::fs::write(dir.join("extension.json"), serde_json::to_string_pretty(&extension)?)?;
    std::fs::write(
        dir.join("README.md"),
        format!(
            "# {title}\n\nUnits for the Warcraft I port: Warcraft I's own art, rebuilt in Warcraft II's frame layout\nfrom the Warcraft I Remastered files on this computer. Not for sharing: the art is Blizzard's.\n"
        ),
    )?;
    match (lines.len(), new_slot) {
        (0, _) => println!("  voice      none replaced"),
        (n, Some(slot)) => println!(
            "  voice      {} Warcraft I lines over the {n} voice files of the hero whose number {slot} is; its portrait stays the hero's (the loader has no setting for it)",
            written.len()
        ),
        (n, None) => println!("  voice      {} Warcraft I lines over {n} Warcraft II voice files of these units", written.len()),
    }
    println!("  next       w2r-loader extensions pack \"{}\"", dir.display());
    Ok(())
}
