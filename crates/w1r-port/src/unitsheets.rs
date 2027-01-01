//! Warcraft II Remastered's own sheets of units, with Warcraft I's units in them.
//!
//! For single player, where the loader's extensions do not reach (decided by Maxx444 on
//! 2026-12-06: the plugin hands the game its own files changed, "route A"). The game finds a
//! unit's HD frames by the name of its classic sprite: `Art\hd\sprites.json` says that
//! `art/unit/orc/grunt.grp` is in the group of sheets `orc_common` under the names `grunt_0` up
//! (`grunt_0_team` up in the mask sheet). So a Warcraft I unit is put in a Warcraft II unit's
//! place by a copy of that sheet in which the frames of those names are Warcraft I's. The port's
//! plugin hands the game the copy when one of the port's maps loads; the game's own files are
//! never touched.
//!
//! The copies are built here, once, on the player's own computer from the player's own two
//! games, and again after either game or the port has changed (the plugin compares the sizes of
//! the game's sheets with the ones written down in `built.txt` and leaves the game alone when
//! they differ). Nothing built here is shipped.
//!
//! The game's classic graphics (F5 in a match) draw from one sheet for each terrain,
//! `Art\hd\classic\classic_<era>.png`: a picture of palette entries that holds the terrain, the
//! fog and every classic sprite's frames, each frame its sprite's whole canvas, named
//! `Orc/grunt.grp/indexed_0` up. (Seen 2026-12-06: with only the classic sprite files changed,
//! classic graphics still drew Warcraft II's units. From a sprite file the game takes the
//! canvas and no picture.) So every unit and building gets a classic sprite made from Warcraft
//! I's classic pictures (`classicart.rs`), written as a sprite file in its own lot, and painted
//! into a copy of the classic sheet of each terrain the port's maps use (`classic_sheets`):
//! both graphics show Warcraft I's art (asked for by Maxx444, 2026-12-06).
//!
//! The shots of the units converted (the arrow, the catapults' stone, where it lands) are
//! sprites like any other, in the shared sheets of each terrain (`units_common_<era>`) and in
//! the classic sheets, and get Warcraft I's pictures the same way (`SHOTS`; asked for by
//! Maxx444, 2026-12-06). The game draws a shot with the middle of its classic sprite's canvas
//! on the shot's place (read from the game's program the same day: the routine that draws a
//! standing unit draws the shots too), so a shot is given Warcraft I's own canvas doubled, and
//! nothing of Warcraft I's larger pictures is cut or shrunk.
//!
//! A sheet is packed afresh: every frame that stays is copied from the game's sheet, the frames
//! of the units that go are left out, Warcraft I's are added, and all of them are laid out again.
//! The game's sheets are at most 8192 pixels a side, which is as far as some graphics cards go,
//! so the copy is held to that (`MOST`); the tool says so when it cannot.

use crate::atlas::{Frame, Rgba};
use crate::unitart::{self, Side, UnitArt, SHEET_UNITS, UNITS};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

type AnyError = Box<dyn std::error::Error>;

/// The most pixels a side of a sheet may have.
pub const MOST: usize = 8192;
/// Clear pixels kept round every frame, as in the game's own sheets (one on each side).
const SPACE: usize = 2;

/// For each unit this tool converts: the name Warcraft II gives the sprite of the unit whose
/// place it takes (`Art\Unit\<side>\<stem>.grp`). The Human side's files are named as the Orc
/// side's: the Footman's is `grunt`, the Peasant's `peon`, the Archer's `spear`; the Ogre's is
/// `knight` and the Axethrower's `spear`. Checked against the game's `sprites.json` when the
/// sheets are built. Lothar has no place of his own here: the game draws him from a sprite
/// outside these sheets.
const STEMS: &[(&str, &str)] = &[
    ("footman", "grunt"),
    ("grunt", "grunt"),
    ("peasant", "peon"),
    ("peon", "peon"),
    ("hcatapult", "catapult"),
    ("catapult", "catapult"),
    ("knight", "knight"),
    ("archer", "spear"),
    ("raider", "knight"),
    ("spearman", "spear"),
    ("skeleton", "skeleton"),
    ("conjurer", "wizard"),
    ("warlock", "dknight"),
];

/// The buildings that have a true counterpart in Warcraft II (the port's own pairing), the four
/// Warcraft I advanced buildings placed over unused Warcraft II counterparts, and the Gold Mine:
/// a name, the folder and file of Warcraft I's sprite, the folder and file of
/// Warcraft II's, and which of the game's groups of sheets it is in (`<group>_era`: the
/// buildings are drawn afresh for each terrain).
///
/// Warcraft I keeps a building in two files, `<name>_1` (three pictures of it being built, the
/// first two a building site that all share) and `<name>_2` (finished). Warcraft II keeps two
/// pictures in one: 0 finished, 1 being built. The Gold Mine is one picture in Warcraft I and
/// two in Warcraft II (the second with a worker inside); both get the one.
const BUILDINGS: &[Building] = &[
    Building { key: "farm", w1: ("human", "farm"), w2: ("human", "farm"), group: "human", one_picture: false },
    Building { key: "barracks", w1: ("human", "barr"), w2: ("human", "barr"), group: "human", one_picture: false },
    Building { key: "church", w1: ("human", "church"), w2: ("human", "church"), group: "human", one_picture: false },
    Building { key: "tower", w1: ("human", "tower"), w2: ("human", "tower"), group: "human", one_picture: false },
    Building { key: "town hall", w1: ("human", "thall"), w2: ("human", "thall"), group: "human", one_picture: false },
    Building { key: "lumber mill", w1: ("human", "lumber"), w2: ("human", "lmill"), group: "human", one_picture: false },
    Building { key: "stables", w1: ("human", "stable"), w2: ("human", "stable"), group: "human", one_picture: false },
    Building { key: "blacksmith", w1: ("human", "black"), w2: ("human", "black"), group: "human", one_picture: false },
    Building { key: "farm", w1: ("orc", "farm"), w2: ("orc", "farm"), group: "orc", one_picture: false },
    Building { key: "barracks", w1: ("orc", "barr"), w2: ("orc", "barr"), group: "orc", one_picture: false },
    Building { key: "tower", w1: ("orc", "tower"), w2: ("orc", "tower"), group: "orc", one_picture: false },
    Building { key: "town hall", w1: ("orc", "thall"), w2: ("orc", "thall"), group: "orc", one_picture: false },
    Building { key: "lumber mill", w1: ("orc", "lumber"), w2: ("orc", "lmill"), group: "orc", one_picture: false },
    Building { key: "blacksmith", w1: ("orc", "black"), w2: ("orc", "black"), group: "orc", one_picture: false },
    Building { key: "temple", w1: ("orc", "temple"), w2: ("orc", "temple"), group: "orc", one_picture: false },
    Building { key: "kennel", w1: ("orc", "kennel"), w2: ("orc", "ogrecamp"), group: "orc", one_picture: false },
    Building { key: "Stormwind Keep", w1: ("human", "strmwind"), w2: ("human", "castle"), group: "human", one_picture: true },
    Building { key: "Blackrock Spire", w1: ("orc", "blakrock"), w2: ("orc", "blakrock"), group: "orc", one_picture: true },
    Building { key: "gold mine", w1: ("other", "mine"), w2: ("other", "mine"), group: "common", one_picture: true },
];

struct Building {
    key: &'static str,
    w1: (&'static str, &'static str),
    w2: (&'static str, &'static str),
    group: &'static str,
    one_picture: bool,
}

/// The Warcraft II terrains a map of the port's can be shown in, and whose pictures Warcraft I
/// draws its buildings and shots with there: Warcraft I's name for its sheets, then Warcraft
/// II's name for its own (`units_<group>_<era>`). Forest levels take Warcraft II's forest and
/// swamp levels its second swamp (`xswamp`). Warcraft I has no winter and no wasteland: there
/// the forest's buildings stand (as the terrain is the forest's, in that tileset's colours).
/// `swamp` is Warcraft II's name for its wasteland, where the dungeons are shown too; no dungeon
/// level has a building.
const TERRAINS: &[(&str, &str)] = &[("forest", "forest"), ("swamp", "xswamp"), ("forest", "winter"), ("forest", "swamp")];

/// The name Warcraft II gives a building's sprite on a terrain: the forest's are plain, the
/// second swamp's begin with `x_`, the winter's with `s_`. The wasteland has sprites of its own
/// for a few (`l_`) and draws the rest from the forest's files, out of its own sheets.
fn stem_in(era: &str, stem: &str) -> String {
    match era {
        // Ogre Mound's themed sprite files drop the "camp" part of its forest name.
        "xswamp" if stem == "ogrecamp" => "x_ogre".to_string(),
        "winter" if stem == "ogrecamp" => "s_ogre".to_string(),
        "xswamp" if stem == "blakrock" => "x_blakrk".to_string(),
        "winter" if stem == "blakrock" => "s_blakrk".to_string(),
        "xswamp" => format!("x_{stem}"),
        "winter" => format!("s_{stem}"),
        "swamp" if matches!(stem, "farm" | "lmill" | "mine") => format!("l_{stem}"),
        _ => stem.to_string(),
    }
}

/// What the units this tool converts shoot, and where a catapult's shot lands: a name, Warcraft
/// II's sprite (`Art\Unit\Other\<w2>.grp`), Warcraft I's (`data/art/unit/other/<w1>.grp`), and
/// which of Warcraft I's frames each of Warcraft II's takes.
///
/// Both games keep a shot as five pictures, one for each way it can fly from up to down (the
/// game turns them over for the other three), and where a shot has more than five they are
/// rows of five. Warcraft I has one arrow, which its Archer and its Spearman both shoot. The
/// Spearman stands in the Troll Axethrower's place, whose axe turns through three rows: each
/// row gets the arrow, so it flies straight. The catapults' stone is three rows in both games,
/// small to large. The Human Catapult stands in the Ballista's place, whose bolt is one row:
/// it gets the stone's middle row. Where either lands is six pictures in both.
const SHOTS: &[Shot] = &[
    Shot { key: "arrow", w2: "arrow", w1: "arrow", from: |frame| frame },
    Shot { key: "spear", w2: "axe", w1: "arrow", from: |frame| frame % 5 },
    Shot { key: "catapult stone", w2: "stone", w1: "stone", from: |frame| frame },
    Shot { key: "human catapult stone", w2: "bolt", w1: "stone", from: |frame| 5 + frame },
    Shot { key: "catapult hit", w2: "cathit", w1: "cathit", from: |frame| frame },
];

struct Shot {
    key: &'static str,
    w2: &'static str,
    w1: &'static str,
    from: fn(usize) -> usize,
}

/// The name of the file the plugin reads to know what was built from what.
pub const STAMP: &str = "built.txt";

fn side_name(side: Side) -> &'static str {
    if side == Side::Human { "human" } else { "orc" }
}

/// Whether a frame's name is one of the sprite `stem`'s: `grunt_12`, or `grunt_12_team` in a
/// mask sheet. `peon_3` is the peon's and not `peong_3`.
pub fn belongs(name: &str, stem: &str) -> bool {
    frame_of(name, stem).is_some()
}

/// Which of a sprite's frames a sheet's name is: `<stem>_<n>`, its mask `<stem>_<n>_team`, or
/// one picture of a frame the game plays as a short loop, `<stem>_<n>_f<k>` (the winter
/// church's lit windows).
pub fn frame_of(name: &str, stem: &str) -> Option<usize> {
    let rest = name.strip_prefix(stem)?.strip_prefix('_')?;
    let rest = rest.strip_suffix("_team").unwrap_or(rest);
    let digits = |text: &str| !text.is_empty() && text.bytes().all(|b| b.is_ascii_digit());
    let number = match rest.split_once("_f") {
        Some((number, step)) if digits(step) => number,
        _ => rest,
    };
    if digits(number) { number.parse().ok() } else { None }
}

/// One name a frame goes by, and where the frame's picture sits on its full canvas.
#[derive(Clone, Debug, PartialEq)]
pub struct Named {
    pub name: String,
    /// Top-left of the picture on the canvas, and the canvas's size.
    pub at: (usize, usize),
    pub canvas: (usize, usize),
    pub trimmed: bool,
}

/// One picture of a sheet with every name it goes by (the game's sheets share a picture between
/// frames that look alike).
pub struct Piece {
    pub picture: Rgba,
    pub names: Vec<Named>,
}

/// A sheet read whole: its picture and, for each frame, where it is and how it is named.
pub struct Sheet {
    pub picture: Rgba,
    pub frames: BTreeMap<String, (Frame, Named)>,
}

/// Reads a sheet's description (TexturePacker's JSON, as both games write it).
pub fn read_frames(text: &str) -> Result<BTreeMap<String, (Frame, Named)>, AnyError> {
    let doc: serde_json::Value = serde_json::from_str(text.trim_start_matches('\u{feff}'))?;
    let entries = doc["frames"].as_object().ok_or("no \"frames\" table in the sheet's description")?;
    let number = |v: &serde_json::Value, key: &str| v[key].as_u64().map(|n| n as usize).ok_or_else(|| format!("a frame has no \"{key}\""));
    let mut frames = BTreeMap::new();
    for (name, e) in entries {
        if e["rotated"].as_bool() == Some(true) {
            return Err(format!("frame {name} is stored turned, which this tool does not undo").into());
        }
        let (f, s, full) = (&e["frame"], &e["spriteSourceSize"], &e["sourceSize"]);
        let rect = Frame { x: number(f, "x")?, y: number(f, "y")?, w: number(f, "w")?, h: number(f, "h")? };
        let named = Named {
            name: name.clone(),
            at: (number(s, "x")?, number(s, "y")?),
            canvas: (number(full, "w")?, number(full, "h")?),
            trimmed: e["trimmed"].as_bool().unwrap_or(true),
        };
        frames.insert(name.clone(), (rect, named));
    }
    Ok(frames)
}

fn read_sheet(json: &Path) -> Result<Sheet, AnyError> {
    let text = std::fs::read_to_string(json).map_err(|e| format!("{}: {e}", json.display()))?;
    let frames = read_frames(&text).map_err(|e| format!("{}: {e}", json.display()))?;
    let picture = Rgba::read_png(&json.with_extension("png"))?;
    for (name, (f, _)) in &frames {
        if f.x + f.w > picture.width || f.y + f.h > picture.height {
            return Err(format!("{}: frame {name} reaches past the picture", json.display()).into());
        }
    }
    Ok(Sheet { picture, frames })
}

#[derive(Clone, Copy)]
struct Room {
    x: usize,
    y: usize,
    w: usize,
    h: usize,
}

impl Room {
    fn meets(&self, o: &Room) -> bool {
        self.x < o.x + o.w && o.x < self.x + self.w && self.y < o.y + o.h && o.y < self.y + self.h
    }

    fn holds(&self, o: &Room) -> bool {
        self.x <= o.x && self.y <= o.y && o.x + o.w <= self.x + self.w && o.y + o.h <= self.y + self.h
    }
}

/// Lays rectangles out in a strip `width` wide, as low and then as far left as each will go
/// (the "maximal rectangles, bottom-left" way), tallest first. Returns the top-left corner of
/// each, in the order given, and the height used; nothing when one is wider than the strip.
pub fn pack(sizes: &[(usize, usize)], width: usize) -> Option<(Vec<(usize, usize)>, usize)> {
    let mut free = vec![Room { x: 0, y: 0, w: width, h: usize::MAX / 4 }];
    let mut order: Vec<usize> = (0..sizes.len()).collect();
    order.sort_by_key(|&i| (std::cmp::Reverse(sizes[i].1), std::cmp::Reverse(sizes[i].0), i));
    let mut at = vec![(0, 0); sizes.len()];
    let mut height = 0;
    for i in order {
        let (w, h) = sizes[i];
        if w == 0 || h == 0 {
            continue;
        }
        let spot = free.iter().filter(|room| room.w >= w && room.h >= h).min_by_key(|room| (room.y + h, room.x))?;
        let placed = Room { x: spot.x, y: spot.y, w, h };
        at[i] = (placed.x, placed.y);
        height = height.max(placed.y + h);
        // what is left of every room the new rectangle reaches into
        let mut cut: Vec<Room> = Vec::with_capacity(free.len() + 4);
        for room in &free {
            if !room.meets(&placed) {
                cut.push(*room);
                continue;
            }
            if placed.x > room.x {
                cut.push(Room { w: placed.x - room.x, ..*room });
            }
            if placed.x + placed.w < room.x + room.w {
                cut.push(Room { x: placed.x + placed.w, w: room.x + room.w - (placed.x + placed.w), ..*room });
            }
            if placed.y > room.y {
                cut.push(Room { h: placed.y - room.y, ..*room });
            }
            if placed.y + placed.h < room.y + room.h {
                cut.push(Room { y: placed.y + placed.h, h: room.y + room.h - (placed.y + placed.h), ..*room });
            }
        }
        // a room inside another says nothing new
        free = (0..cut.len())
            .filter(|&a| !(0..cut.len()).any(|b| a != b && cut[b].holds(&cut[a]) && (!cut[a].holds(&cut[b]) || b < a)))
            .map(|a| cut[a])
            .collect();
    }
    Some((at, height))
}

/// A sheet made of pieces: the picture and its description.
pub struct Made {
    pub picture: Rgba,
    pub description: String,
    pub names: usize,
}

/// Lays pieces out as a sheet no wider than `width`, with clear pixels round each, and writes
/// its description the way the game's own are written. `image` is the picture's file name.
pub fn lay_out(pieces: &[Piece], width: usize, image: &str) -> Result<Made, AnyError> {
    let sizes: Vec<(usize, usize)> = pieces.iter().map(|p| (p.picture.width + SPACE, p.picture.height + SPACE)).collect();
    let (at, height) = pack(&sizes, width).ok_or_else(|| format!("a frame is wider than {width} pixels"))?;
    let wide = pieces.iter().zip(&at).map(|(p, at)| at.0 + p.picture.width + SPACE).max().unwrap_or(SPACE);
    let mut page = Rgba::new(wide, height.max(SPACE));
    let mut table = serde_json::Map::new();
    for (piece, corner) in pieces.iter().zip(&at) {
        let (x, y) = (corner.0 + SPACE / 2, corner.1 + SPACE / 2);
        page.paste(&piece.picture, x, y);
        for named in &piece.names {
            let (w, h) = (piece.picture.width, piece.picture.height);
            let entry = serde_json::json!({
                "frame": {"x": x, "y": y, "w": w, "h": h},
                "rotated": false,
                "trimmed": named.trimmed,
                "spriteSourceSize": {"x": named.at.0, "y": named.at.1, "w": w, "h": h},
                "sourceSize": {"w": named.canvas.0, "h": named.canvas.1}
            });
            if table.insert(named.name.clone(), entry).is_some() {
                return Err(format!("two frames are named {}", named.name).into());
            }
        }
    }
    let names = table.len();
    let doc = serde_json::json!({
        "frames": table,
        "meta": {
            "app": "w1r-port",
            "version": "1.0",
            "image": image,
            "format": "RGBA8888",
            "size": {"w": page.width, "h": page.height},
            "scale": "1"
        }
    });
    Ok(Made { picture: page, description: serde_json::to_string_pretty(&doc)?, names })
}

/// The pieces of a sheet of the game's without the frames of the sprites in `gone`, and the
/// count of names left out. Frames that share a picture stay one piece.
pub fn kept(sheet: &Sheet, gone: &[&str]) -> (Vec<Piece>, usize) {
    let mut by_place: BTreeMap<(usize, usize, usize, usize), Vec<Named>> = BTreeMap::new();
    let mut left_out = 0;
    for (name, (f, named)) in &sheet.frames {
        if gone.iter().any(|stem| belongs(name, stem)) {
            left_out += 1;
        } else if f.w > 0 && f.h > 0 {
            by_place.entry((f.x, f.y, f.w, f.h)).or_default().push(named.clone());
        }
    }
    let pieces = by_place.into_iter().map(|((x, y, w, h), names)| Piece { picture: sheet.picture.crop(Frame { x, y, w, h }), names }).collect();
    (pieces, left_out)
}

/// A converted look's frames as pieces, on Warcraft II's canvas.
fn new_pieces(frames: Vec<(String, unitart::Placed)>, canvas: usize) -> Vec<Piece> {
    frames
        .into_iter()
        .map(|(name, placed)| Piece { names: vec![Named { name, at: placed.at, canvas: (canvas, canvas), trimmed: true }], picture: placed.picture })
        .collect()
}

/// What the game's `sprites.json` says of a sprite: its group of sheets and its frames' prefix.
fn where_listed(sprites: &serde_json::Value, side: Side, stem: &str) -> Option<(String, String)> {
    let entry = &sprites["sprites"][format!("art/unit/{}/{stem}.grp", side_name(side))];
    Some((entry["atlas"].as_str()?.to_string(), entry["prefix"].as_str()?.to_string()))
}

/// Builds the changed sheets into `out`: for each side that has a unit in `only` (or every unit
/// this tool converts), that side's `units_<side>_common_sprites` and `_masks`, picture and
/// description, and `built.txt`.
pub fn build(root: &Path, w2_data: &Path, only: Option<&str>, out: &Path) -> Result<(), AnyError> {
    let wanted: Vec<(&UnitArt, &str)> = STEMS
        .iter()
        .filter(|(key, _)| only.is_none_or(|one| one == *key))
        .filter_map(|(key, stem)| UNITS.iter().chain(SHEET_UNITS).find(|u| u.key == *key).map(|u| (u, *stem)))
        .collect();
    if wanted.is_empty() {
        let known: Vec<&str> = STEMS.iter().map(|(key, _)| *key).collect();
        return Err(format!("'{}' is not a unit with a place in the game's sheets: {}", only.unwrap_or(""), known.join(", ")).into());
    }
    let w1_script = std::fs::read(root.join("data").join("scripts").join("script.bin")).map_err(|e| format!("Warcraft I's unit script: {e}"))?;
    let w2_path = w2_data.join("Rez").join("script.bin");
    let w2_script = std::fs::read(&w2_path).map_err(|e| format!("{}: {e}", w2_path.display()))?;
    let hd = w2_data.join("Art").join("hd");
    let listed_path = hd.join("sprites.json");
    let listed: serde_json::Value =
        serde_json::from_str(std::fs::read_to_string(&listed_path).map_err(|e| format!("{}: {e}", listed_path.display()))?.trim_start_matches('\u{feff}'))?;

    std::fs::create_dir_all(out)?;
    println!("writing {}", out.display());
    let mut stamp = format!(
        "Warcraft II Remastered's sheets of units with Warcraft I's units in them, built by w1r-port {} for the port's plugin.\n\
         Built from the two games on this computer; not to be passed on. Build them again after either game or the port has changed.\n",
        env!("CARGO_PKG_VERSION")
    );
    let mut classics: Vec<Classic> = Vec::new();
    for side in [Side::Human, Side::Orc] {
        let units: Vec<&(&UnitArt, &str)> = wanted.iter().filter(|(u, _)| u.side == side).collect();
        if units.is_empty() {
            continue;
        }
        let group = format!("{}_common", side_name(side));
        // every look that goes in, under the name of the sprite whose place it takes
        let mut looks = Vec::new();
        for (unit, stem) in &units {
            for (look_stem, look) in unitart::looks(root, (&w1_script[..], &w2_script[..]), unit, stem)? {
                match where_listed(&listed, side, &look_stem) {
                    Some((atlas, prefix)) if atlas == group && prefix == format!("{look_stem}_") => {}
                    other => {
                        return Err(format!(
                            "{}: art/unit/{}/{look_stem}.grp is not listed in {group} as {look_stem}_ (it says {other:?}), so this tool does not know its place",
                            listed_path.display(),
                            side_name(side)
                        )
                        .into());
                    }
                }
                println!(
                    "  {:<9} as {}/{look_stem}: {} frames and {} masks from Warcraft I's {} of {}{}",
                    unit.name,
                    side_name(side),
                    look.pictures.len(),
                    look.team.len(),
                    look.old_frames,
                    look.old_canvas.0,
                    if look.cut_off > 0 { format!("; {} cut at the canvas's edge", look.cut_off) } else { String::new() }
                );
                looks.push((look_stem, look));
            }
        }
        let stems: Vec<String> = looks.iter().map(|(stem, _)| stem.clone()).collect();
        let gone: Vec<&str> = stems.iter().map(String::as_str).collect();
        for kind in ["sprites", "masks"] {
            let name = format!("units_{group}_{kind}");
            let stock_json = hd.join("unit").join(format!("{name}.json"));
            let stock = read_sheet(&stock_json)?;
            let (mut pieces, left_out) = kept(&stock, &gone);
            let stays = pieces.len();
            // a look must bring a frame for every one the game's own sprite has, or the game
            // would ask for a frame that is not there
            for (stem, look) in &looks {
                let ours = if kind == "sprites" { &look.pictures } else { &look.team };
                let theirs = stock.frames.keys().filter(|n| belongs(n, stem)).count();
                if kind == "sprites" && ours.len() != theirs {
                    return Err(format!("{name}: the game has {theirs} frames of {stem}, Warcraft I's look has {}", ours.len()).into());
                }
            }
            for (_, look) in &mut looks {
                let frames = std::mem::take(if kind == "sprites" { &mut look.pictures } else { &mut look.team });
                pieces.extend(new_pieces(frames, look.canvas));
            }
            let made = lay_out(&pieces, MOST, &format!("{name}.png"))?;
            let png = out.join(format!("{name}.png"));
            if kind == "masks" {
                // the game's mask sheets are grey pictures; the mask is in every colour channel
                made.picture.write_gray_png(&png)?;
            } else {
                made.picture.write_png_fast(&png)?;
            }
            std::fs::write(out.join(format!("{name}.json")), &made.description)?;
            println!(
                "  {name}: {} x {} (the game's: {} x {}); {} pictures kept, {left_out} names of {} left out, {} pictures added; {} names",
                made.picture.width,
                made.picture.height,
                stock.picture.width,
                stock.picture.height,
                stays,
                gone.join(", "),
                pieces.len() - stays,
                made.names
            );
            if made.picture.width > MOST || made.picture.height > MOST {
                println!("    WARNING: larger than {MOST} pixels a side, which some graphics cards do not take");
            }
            for ending in ["json", "png"] {
                let file = stock_json.with_extension(ending);
                let bytes = std::fs::metadata(&file).map_err(|e| format!("{}: {e}", file.display()))?.len();
                stamp.push_str(&format!("stock\t{name}.{ending}\t{bytes}\n"));
            }
        }
        // the classic sprites: the same frames in the same order, from Warcraft I's classic
        // pictures, each on the canvas of the game's own sprite of that name. A unit's colours
        // are the same on every terrain, so the forest's palette serves.
        let colours = crate::classicart::Colours::read(root, w2_data, "forest", side_name(side))?;
        for (stem, look) in &looks {
            let name = format!("Art/unit/{}/{stem}.grp", side_name(side));
            let file = w2_data.join("Art").join("unit").join(side_name(side)).join(format!("{stem}.grp"));
            let bytes = std::fs::read(&file).map_err(|e| format!("{}: {e}", file.display()))?;
            let (theirs, canvas) = crate::grp::Grp::head(&bytes).map_err(|e| format!("{}: {e}", file.display()))?;
            if theirs != look.sources.len() || canvas.0 != canvas.1 {
                return Err(format!("{name}: {theirs} frames on {} x {}, where Warcraft I's look has {} for a square canvas", canvas.0, canvas.1, look.sources.len()).into());
            }
            let old = crate::classicart::OldPicture::read(root, &look.old_sprite, look.sources.iter().map(|s| s.0))?;
            let players: Vec<bool> = look.sources.iter().map(|s| s.1).collect();
            let (ours, cut) = crate::classicart::unit(&old, canvas.0, &colours, &players);
            write_classic(out, &name, &ours)?;
            println!(
                "  {name}: classic sprite, {theirs} frames on {} x {0}{}",
                canvas.0,
                if cut > 0 { format!("; {cut} cut at the canvas's edge") } else { String::new() }
            );
            stamp.push_str(&format!("stock\t{name}\t{}\n", bytes.len()));
            classics.push(Classic { era: None, sprite: format!("{}/{stem}.grp", sheet_folder(side_name(side))), frames: ours });
        }
        stamp.push_str(&format!("units\t{}\t{}\n", side_name(side), units.iter().map(|(u, _)| u.key).collect::<Vec<_>>().join(",")));
    }
    if only.is_none() {
        buildings(root, w2_data, &listed, out, &mut stamp, &mut classics)?;
        shots(root, w2_data, out, &mut stamp, &mut classics)?;
        terrain(root, w2_data, out, &classics, &mut stamp)?;
    }
    // the units' card pictures (the face in the selection panel and on a train button), when
    // everything is built: copies of the game's four portrait sheets with Warcraft I's
    // pictures in the stock units' frames. Their descriptions stay the game's own.
    if only.is_none() {
        crate::icons::make(root, w2_data, |sheet| out.join(built_name(sheet)))?;
        for (_, sheet) in crate::icons::SHEETS {
            let file = sheet.split('/').fold(w2_data.to_path_buf(), |path, part| path.join(part));
            let bytes = std::fs::metadata(&file).map_err(|e| format!("{}: {e}", file.display()))?.len();
            stamp.push_str(&format!("stock\t{sheet}\t{bytes}\n"));
        }
        let names = crate::icons::names();
        stamp.push_str(&format!("portraits\t{}\n", names.join(",")));
        println!("  portraits: {} units' card pictures in copies of the game's four portrait sheets ({})", names.len(), names.join(", "));
    }
    // last, so that a build that failed half way leaves no stamp that says it is whole
    std::fs::write(out.join(STAMP), stamp)?;
    println!("wrote {}", out.join(STAMP).display());
    Ok(())
}

/// The buildings: for each terrain and each of the game's three groups of sheets there
/// (`units_human_<era>`, `units_orc_<era>`, `units_common_<era>`), a copy with Warcraft I's
/// buildings of that terrain in the stock buildings' frames, and a lot in the stamp. The shared
/// group's copy also gets the shots (`SHOTS`), each on the HD canvas of Warcraft I's classic
/// canvas doubled, and is the one copy made for the dungeons' terrain.
///
/// A building that stands on fewer cells in Warcraft I than in Warcraft II (the Town Hall, 3 for
/// 4; the Blacksmith, 2 for 3) is given Warcraft I's ground by the port's maps. The game places
/// a building's picture by its classic sprite's canvas (see `grp.rs`), and stretches the HD
/// frame's canvas onto that canvas and 9 classic pixels more on every side. So such a building
/// gets, in the same lot: its HD frames on the canvas of the smaller ground (cells x 216 + 122),
/// and its classic sprite on the canvas of that ground (cells x 32). Without the two the
/// picture under the mouse, when a worker chooses where to build, is half a cell off its ground
/// (seen by Maxx444, 2026-12-06).
///
/// Every building gets a classic sprite in the place of the game's, made from Warcraft I's
/// classic pictures (`classicart.rs`), on the canvas of its ground.
fn buildings(root: &Path, w2_data: &Path, listed: &serde_json::Value, out: &Path, stamp: &mut String, classics: &mut Vec<Classic>) -> Result<(), AnyError> {
    let hd = &w2_data.join("Art").join("hd");
    for &(w1_terrain, era) in TERRAINS {
        let terrain = unitart::Terrain::read(root, w1_terrain)?;
        for group in ["human", "orc", "common"] {
            let base = format!("units_{group}_{era}");
            let stock = [read_sheet(&hd.join("unit").join(format!("{base}_sprites.json")))?, read_sheet(&hd.join("unit").join(format!("{base}_masks.json")))?];
            let (mut pictures, mut masks, mut gone, mut keys, mut cut, mut smaller) = (Vec::new(), Vec::new(), Vec::new(), Vec::new(), Vec::new(), Vec::new());
            let (mut classic, mut regrounded, mut classic_smaller) = (Vec::new(), Vec::new(), Vec::new());
            for b in BUILDINGS.iter().filter(|b| b.group == group) {
                // The two Warcraft I keeps live in the faction unit atlases, rather than in
                // the terrain-specific building atlas used by the other structures.
                let art = match b.w1.1 {
                    "strmwind" => unitart::Terrain::read(root, "human")?,
                    "blakrock" => unitart::Terrain::read(root, "orc")?,
                    _ => unitart::Terrain::read(root, w1_terrain)?,
                };
                let stem = stem_in(era, b.w2.1);
                let entry = &listed["sprites"][format!("art/unit/{}/{stem}.grp", b.w2.0)];
                if entry["atlas"].as_str() != Some(&format!("{group}_era")) || entry["prefix"].as_str() != Some(&format!("{stem}_")) {
                    return Err(format!("sprites.json does not list art/unit/{}/{stem}.grp in {group}_era as {stem}_ (it says {entry}), so this tool does not know its place", b.w2.0).into());
                }
                // every name the game's sheet has for each of the two frames: one, or the
                // pictures of a short loop, which all get Warcraft I's one picture
                let mut frame_names: [Vec<String>; 2] = [Vec::new(), Vec::new()];
                for name in stock[0].frames.keys() {
                    match frame_of(name, &stem) {
                        Some(frame) if frame < 2 => frame_names[frame].push(name.clone()),
                        Some(frame) => return Err(format!("{base}_sprites: the game has a frame {frame} of {stem}, and this tool knows what to do with 2 frames").into()),
                        None => {}
                    }
                }
                if frame_names.iter().any(Vec::is_empty) {
                    return Err(format!("{base}_sprites: the game does not have both frames of {stem}, and this tool knows what to do with 2").into());
                }
                // Warcraft II's frame 0 is the finished building, 1 the building being built
                let sources: [(String, usize); 2] =
                    if b.one_picture { [(b.w1.1.to_string(), 0), (b.w1.1.to_string(), 0)] } else { [(format!("{}_2", b.w1.1), 0), (format!("{}_1", b.w1.1), 2)] };
                // A building whose picture reaches past Warcraft II's canvas (the Orc Farm's horn,
                // the Orc Barracks' tusks) is drawn smaller, both pictures alike, so that nothing
                // of it is cut (Maxx444, 2026-12-06).
                let sources = sources.map(|(file, index)| (format!("data/art/unit/{}/{file}", b.w1.0), index));
                let stock_canvas = stock[0].frames[&frame_names[0][0]].1.canvas;
                let (cells, stock_cells) = (unitart::Terrain::cells(root, &sources[0].0)?, (stock_canvas.0.saturating_sub(122) + 108) / 216);
                let own_ground = cells != stock_cells;
                let mut players = Vec::new();
                let canvas = if own_ground { (cells * 216 + 122, cells * 216 + 122) } else { stock_canvas };
                let per_w1_pixel = art.measure_that_fits(root, &sources, canvas.0)?;
                if per_w1_pixel < unitart::W2_HD_PER_W1_PIXEL {
                    smaller.push(format!("{} at {:.1}%", b.key, per_w1_pixel / unitart::W2_HD_PER_W1_PIXEL * 100.0));
                }
                for (target, (sprite, index)) in sources.iter().enumerate() {
                    let name = format!("{stem}_{target}");
                    let canvas = if own_ground { canvas } else { stock[0].frames[&frame_names[target][0]].1.canvas };
                    let (picture, mask, was_cut) = art.frame(root, sprite, *index, canvas.0, per_w1_pixel)?;
                    if was_cut {
                        cut.push(name.clone());
                    }
                    let names = frame_names[target].iter().map(|name| Named { name: name.clone(), at: picture.at, canvas, trimmed: true }).collect();
                    pictures.push(Piece { names, picture: picture.picture });
                    players.push(mask.is_some());
                    if let Some(mask) = mask {
                        masks.push(Piece { names: vec![Named { name: format!("{name}_team"), at: mask.at, canvas, trimmed: true }], picture: mask.picture });
                    }
                }
                {
                    // the classic sprite: Warcraft I's classic pictures on the ground's canvas, in
                    // the place of the game's file, which is read for what it holds and its size
                    let name = format!("Art/unit/{}/{stem}.grp", b.w2.0);
                    let file = w2_data.join("Art").join("unit").join(b.w2.0).join(format!("{stem}.grp"));
                    let bytes = std::fs::read(&file).map_err(|e| format!("{}: {e}", file.display()))?;
                    let (theirs, theirs_canvas) = crate::grp::Grp::head(&bytes).map_err(|e| format!("{}: {e}", file.display()))?;
                    if theirs_canvas != (stock_cells * 32, stock_cells * 32) || theirs != 2 {
                        return Err(format!("{name}: {theirs} frames on {} x {}, where this tool knows 2 on {} x {0}", theirs_canvas.0, theirs_canvas.1, stock_cells * 32).into());
                    }
                    let colours = crate::classicart::Colours::read(root, w2_data, w1_terrain, b.w1.0)?;
                    let mut old = Vec::new();
                    for (sprite, index) in &sources {
                        old.extend(crate::classicart::OldPicture::read(root, sprite, [*index])?);
                    }
                    // a picture follows its owner's colour where Warcraft I Remastered's does
                    let (ours, part) = crate::classicart::building(&old, cells, &colours, &players);
                    write_classic(out, &name, &ours)?;
                    classics.push(Classic { era: Some(era), sprite: format!("{}/{stem}.grp", sheet_folder(b.w2.0)), frames: ours });
                    classic.push((name, bytes.len()));
                    if part < 1.0 {
                        classic_smaller.push(format!("{} at {:.0}%", b.key, part * 100.0));
                    }
                    if own_ground {
                        regrounded.push(format!("{} on {cells} x {cells} (the game's: {stock_cells} x {stock_cells})", b.key));
                    }
                }
                gone.push(stem);
                keys.push(b.key);
            }
            for shot in SHOTS.iter().filter(|_| group == "common") {
                let entry = &listed["sprites"][format!("art/unit/other/{}.grp", shot.w2)];
                if entry["atlas"].as_str() != Some("common_era") || entry["prefix"].as_str() != Some(&format!("{}_", shot.w2)) {
                    return Err(format!("sprites.json does not list art/unit/other/{}.grp in common_era as {0}_ (it says {entry}), so this tool does not know its place", shot.w2).into());
                }
                let theirs = stock[0].frames.keys().filter(|n| belongs(n, shot.w2)).count();
                if theirs == 0 {
                    return Err(format!("{base}_sprites: the game has no frames of {}", shot.w2).into());
                }
                let side = unitart::w2_canvas(shot_canvas(root, shot)? * 2);
                // frames that take the same Warcraft I frame share its picture
                let mut by_source: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
                (0..theirs).for_each(|frame| by_source.entry((shot.from)(frame)).or_default().push(frame));
                for (source, frames) in by_source {
                    let (placed, was_cut) = terrain.shot(root, shot.w1, source, side)?;
                    if was_cut {
                        cut.push(format!("{}_{}", shot.w2, frames[0]));
                    }
                    let names = frames.iter().map(|frame| Named { name: format!("{}_{frame}", shot.w2), at: placed.at, canvas: (side, side), trimmed: true }).collect();
                    pictures.push(Piece { names, picture: placed.picture });
                }
                gone.push(shot.w2.to_string());
                keys.push(shot.key);
            }
            let gone: Vec<&str> = gone.iter().map(String::as_str).collect();
            println!(
                "  {group} {era}: {} ({} pictures and {} masks from Warcraft I's {w1_terrain}; {} classic sprites){}{}{}{}",
                keys.join(", "),
                pictures.len(),
                masks.len(),
                classic.len(),
                if regrounded.is_empty() { String::new() } else { format!("; on Warcraft I's ground, with the classic sprite's canvas to match: {}", regrounded.join(", ")) },
                if smaller.is_empty() { String::new() } else { format!("; drawn smaller to fit the canvas: {}", smaller.join(", ")) },
                if classic_smaller.is_empty() { String::new() } else { format!("; classic picture drawn smaller to fit the ground: {}", classic_smaller.join(", ")) },
                if cut.is_empty() { String::new() } else { format!("; cut at the canvas's edge: {}", cut.join(", ")) }
            );
            for (kind, sheet, new) in [("sprites", &stock[0], pictures), ("masks", &stock[1], masks)] {
                let name = format!("{base}_{kind}");
                let (mut pieces, left_out) = kept(sheet, &gone);
                if left_out == 0 && new.is_empty() {
                    // nothing of this sheet changes (the Gold Mine has no player's colour), so the
                    // game keeps its own
                    println!("  {name}: the game's own, nothing in it changes");
                    continue;
                }
                let stays = pieces.len();
                pieces.extend(new);
                let made = lay_out(&pieces, MOST, &format!("{name}.png"))?;
                let png = out.join(format!("{name}.png"));
                if kind == "masks" {
                    made.picture.write_gray_png(&png)?;
                } else {
                    made.picture.write_png_fast(&png)?;
                }
                std::fs::write(out.join(format!("{name}.json")), &made.description)?;
                println!(
                    "  {name}: {} x {} (the game's: {} x {}); {stays} pictures kept, {left_out} names left out, {} pictures added; {} names",
                    made.picture.width,
                    made.picture.height,
                    sheet.picture.width,
                    sheet.picture.height,
                    pieces.len() - stays,
                    made.names
                );
                if made.picture.width > MOST || made.picture.height > MOST {
                    println!("    WARNING: larger than {MOST} pixels a side, which some graphics cards do not take");
                }
                for ending in ["json", "png"] {
                    let file = hd.join("unit").join(format!("{name}.{ending}"));
                    let bytes = std::fs::metadata(&file).map_err(|e| format!("{}: {e}", file.display()))?.len();
                    stamp.push_str(&format!("stock\t{name}.{ending}\t{bytes}\n"));
                }
            }
            for (name, bytes) in &classic {
                stamp.push_str(&format!("stock\t{name}\t{bytes}\n"));
            }
            stamp.push_str(&format!("units\t{group} {era}{}\t{}\n", if group == "common" { "" } else { " buildings" }, keys.join(",")));
        }
    }
    Ok(())
}

/// The side of the square canvas Warcraft I's sprite of a shot is on.
fn shot_canvas(root: &Path, shot: &Shot) -> Result<usize, AnyError> {
    let sprite = format!("data/art/unit/other/{}", shot.w1);
    let canvas = crate::classicart::OldPicture::read(root, &sprite, [0])?[0].canvas;
    if canvas.0 != canvas.1 {
        return Err(format!("{sprite}: a canvas of {} x {} is not square, as this tool knows a shot's", canvas.0, canvas.1).into());
    }
    Ok(canvas.0)
}

/// The shots' classic sprites, a lot of their own: Warcraft I's classic pictures, every pixel
/// doubled, on Warcraft I's canvas doubled, in the place of the game's sprite files (from which
/// the game takes the canvas it places a shot by), and for the classic sheets. One sprite
/// serves every terrain: a shot uses none of the colours that differ between Warcraft I's
/// terrains or its two sides.
fn shots(root: &Path, w2_data: &Path, out: &Path, stamp: &mut String, classics: &mut Vec<Classic>) -> Result<(), AnyError> {
    let colours = crate::classicart::Colours::read(root, w2_data, "forest", "other")?;
    for shot in SHOTS {
        let name = format!("Art/unit/other/{}.grp", shot.w2);
        let file = w2_data.join("Art").join("unit").join("other").join(format!("{}.grp", shot.w2));
        let bytes = std::fs::read(&file).map_err(|e| format!("{}: {e}", file.display()))?;
        let (theirs, canvas) = crate::grp::Grp::head(&bytes).map_err(|e| format!("{}: {e}", file.display()))?;
        let old = crate::classicart::OldPicture::read(root, &format!("data/art/unit/other/{}", shot.w1), (0..theirs).map(shot.from))?;
        let ours = crate::classicart::shot(&old, &colours).map_err(|e| format!("{}: {e}", shot.key))?;
        write_classic(out, &name, &ours)?;
        println!("  {name}: classic sprite, {theirs} frames on {} x {} (the game's: {} x {})", ours.canvas.0, ours.canvas.1, canvas.0, canvas.1);
        stamp.push_str(&format!("stock\t{name}\t{}\n", bytes.len()));
        classics.push(Classic { era: None, sprite: format!("Other/{}.grp", shot.w2), frames: ours });
    }
    stamp.push_str(&format!("units\tshots\t{}\n", SHOTS.iter().map(|s| s.key).collect::<Vec<_>>().join(",")));
    Ok(())
}

/// A classic sprite made here, for the classic sheets: the terrain whose sheet it goes into
/// (every one for a unit), and the name the sheet's frames have before `/indexed_<n>`.
struct Classic {
    era: Option<&'static str>,
    sprite: String,
    frames: crate::grp::Grp,
}

/// A folder under `Art/unit` as the classic sheets spell it.
fn sheet_folder(folder: &str) -> &'static str {
    match folder {
        "human" => "Human",
        "orc" => "Orc",
        _ => "Other",
    }
}

/// What `paint_classics` did, for the report.
#[derive(Debug, Default, PartialEq)]
struct Painted {
    frames: usize,
    /// Pictures put on the sheet: frames that look alike share one.
    pictures: usize,
    /// Rows of pixels added below the game's own, where the places set free did not suffice.
    added: usize,
}

/// Puts classic sprites' frames on a classic sheet and points the frames' entries in its
/// description at them.
///
/// In the game's sheet a frame is its sprite's whole canvas, untrimmed, and frames that look
/// alike share one place (a worker carrying gold shares most of the plain worker's), so a frame
/// cannot simply be painted over the game's frame of the same name: Warcraft I's two frames
/// there may differ (seen 2026-12-06). So the places of all the frames that go are set free
/// first (cleared: entry 0 is see-through; a place a frame that stays also uses is left alone),
/// and each new picture takes a free place of its canvas's size, or the corner of a larger one
/// its own sprite had (a building on Warcraft I's smaller ground), or a new place below the
/// game's own pictures, for which the sheet grows (always so for a canvas larger than the
/// game's own: a shot's). Frames that look alike share a place here too. Every entry is then
/// that frame's place and its canvas's size.
fn paint_classics(sheet: &mut crate::atlas::Indexed, doc: &mut serde_json::Value, sprites: &[&Classic]) -> Result<Painted, AnyError> {
    type Place = (usize, usize, usize, usize);
    // a canvas's size and the entries on it, row after row
    type Picture = ((usize, usize), Vec<u8>);
    let frames = doc["frames"].as_object_mut().ok_or("no \"frames\" table in the classic sheet's description")?;
    let place_of = |name: &str, entry: &serde_json::Value| -> Result<Place, AnyError> {
        let number = |v: &serde_json::Value, key: &str| v[key].as_u64().map(|n| n as usize).ok_or_else(|| format!("frame {name} has no \"{key}\""));
        let f = &entry["frame"];
        Ok((number(f, "x")?, number(f, "y")?, number(f, "w")?, number(f, "h")?))
    };
    // the frames that go, each with the place it has now
    let mut going: BTreeMap<String, Place> = BTreeMap::new();
    for sprite in sprites {
        let count = sprite.frames.frames.len();
        if frames.contains_key(&format!("{}/indexed_{count}", sprite.sprite)) {
            return Err(format!("the sheet has more frames of {} than the {count} made for it", sprite.sprite).into());
        }
        for i in 0..count {
            let name = format!("{}/indexed_{i}", sprite.sprite);
            let entry = frames.get(&name).ok_or_else(|| format!("the sheet has no frame {name}"))?;
            let (x, y, w, h) = place_of(&name, entry)?;
            let whole = entry["rotated"].as_bool() == Some(false)
                && entry["spriteSourceSize"]["x"].as_u64() == Some(0)
                && entry["spriteSourceSize"]["y"].as_u64() == Some(0)
                && (entry["sourceSize"]["w"].as_u64(), entry["sourceSize"]["h"].as_u64()) == (Some(w as u64), Some(h as u64));
            if !whole || x + w > sheet.width || y + h > sheet.height {
                return Err(format!("frame {name} is not its sprite's whole canvas inside the picture, which is how this tool knows the classic sheets").into());
            }
            if going.insert(name.clone(), (x, y, w, h)).is_some() {
                return Err(format!("frame {name} was made twice").into());
            }
        }
    }
    // their places, without the ones a frame that stays is in too: free, and cleared
    let mut staying = std::collections::BTreeSet::new();
    for (name, entry) in frames.iter().filter(|(name, _)| !going.contains_key(*name)) {
        staying.insert(place_of(name, entry)?);
    }
    let mut free: BTreeMap<(usize, usize), Vec<(usize, usize)>> = BTreeMap::new();
    for &(x, y, w, h) in going.values().collect::<std::collections::BTreeSet<_>>() {
        if staying.contains(&(x, y, w, h)) {
            continue;
        }
        for row in 0..h {
            sheet.data[(y + row) * sheet.width + x..(y + row) * sheet.width + x + w].fill(0);
        }
        free.entry((w, h)).or_default().push((x, y));
    }
    // taken from the top of the sheet down
    free.values_mut().for_each(|places| places.sort_by_key(|&(x, y)| std::cmp::Reverse((y, x))));
    let before = sheet.height;
    // where the next new place goes below the game's pictures: its corner, and its row's height
    let (mut next, mut row) = ((0, sheet.height), 0);
    let mut placed: BTreeMap<Picture, (usize, usize)> = BTreeMap::new();
    let mut report = Painted::default();
    for sprite in sprites {
        let canvas = sprite.frames.canvas;
        for (i, frame) in sprite.frames.frames.iter().enumerate() {
            let name = format!("{}/indexed_{i}", sprite.sprite);
            let mut picture = vec![0u8; canvas.0 * canvas.1];
            for (at, pixel) in frame.pixels.iter().enumerate() {
                if let Some(entry) = pixel {
                    picture[(frame.at.1 + at / frame.size.0) * canvas.0 + frame.at.0 + at % frame.size.0] = *entry;
                }
            }
            let key = (canvas, picture);
            let at = match placed.get(&key) {
                Some(&at) => at,
                None => {
                    let (_, _, w, h) = going[&name];
                    let fits = canvas.0 <= w && canvas.1 <= h;
                    let at = match free.get_mut(&canvas).and_then(Vec::pop).or_else(|| if fits { free.get_mut(&(w, h)).and_then(Vec::pop) } else { None }) {
                        Some(at) => at,
                        None => {
                            if next.0 + canvas.0 > sheet.width {
                                next = (0, next.1 + row);
                                row = 0;
                            }
                            if canvas.0 > sheet.width {
                                return Err(format!("frame {name} is wider than the sheet").into());
                            }
                            let at = next;
                            next.0 += canvas.0;
                            row = row.max(canvas.1);
                            if at.1 + canvas.1 > sheet.height {
                                sheet.height = at.1 + canvas.1;
                                sheet.data.resize(sheet.width * sheet.height, 0);
                            }
                            at
                        }
                    };
                    for y in 0..canvas.1 {
                        sheet.data[(at.1 + y) * sheet.width + at.0..(at.1 + y) * sheet.width + at.0 + canvas.0].copy_from_slice(&key.1[y * canvas.0..(y + 1) * canvas.0]);
                    }
                    placed.insert(key, at);
                    report.pictures += 1;
                    at
                }
            };
            let entry = frames.get_mut(&name).ok_or_else(|| format!("the sheet has no frame {name}"))?;
            entry["frame"] = serde_json::json!({"x": at.0, "y": at.1, "w": canvas.0, "h": canvas.1});
            entry["spriteSourceSize"] = serde_json::json!({"x": 0, "y": 0, "w": canvas.0, "h": canvas.1});
            entry["sourceSize"] = serde_json::json!({"w": canvas.0, "h": canvas.1});
            report.frames += 1;
        }
    }
    report.added = sheet.height - before;
    if report.added > 0 {
        if sheet.height > MOST / 2 {
            return Err(format!("the classic sheet would be {} pixels high, more than the {} this tool lets it grow to", sheet.height, MOST / 2).into());
        }
        doc["meta"]["size"]["h"] = sheet.height.into();
    }
    Ok(report)
}

/// The terrain the plugin hands the game, by the kind of map and the Warcraft II tileset the
/// setup screen chose (since 2026-12-07): the kind of map, what is built (a name `w1r-port
/// tileset` takes), and the Warcraft II tileset whose files it is handed in the place of.
///
/// An outdoor map (forest or swamp: the two share one set of map tile numbers) is shown as
/// Warcraft I's forest under Forest, its swamp under Swamp, and the forest in Warcraft II's
/// colours under Winter and Wasteland. A dungeon map is the dungeon whatever was chosen: its
/// tiles have no counterparts outdoors (Maxx444, 2026-12-07: "locked to dungeon tileset").
const LOTS: &[(&str, &str, &str)] = &[
    ("outdoor", "forest", "forest"),
    ("outdoor", "swamp", "swamp"),
    ("outdoor", "winter", "winter"),
    ("outdoor", "wasteland", "wasteland"),
    ("dungeon", "dungeon", "forest"),
    ("dungeon", "dungeon", "winter"),
    ("dungeon", "dungeon", "wasteland"),
    ("dungeon", "dungeon", "swamp"),
];

/// The name the game's sheets of units give a Warcraft II tileset (`units_human_<era>`).
fn units_era(place: &str) -> &'static str {
    match place {
        "forest" => "forest",
        "winter" => "winter",
        "wasteland" => "swamp",
        _ => "xswamp",
    }
}

/// The terrain lots: for each line of `LOTS` the files of a Warcraft II tileset, built from the
/// game's own (`tileset_into`), in a folder of their own beside the sheets of units, and a lot
/// in the stamp that names the game's files they stand in for.
///
/// The classic sheet is part of the lot: the game's classic graphics draw terrain, units and
/// fog from one picture for each tileset, so the lot's sheet is the game's with this terrain's
/// megatiles and the classic sprites made here (every unit; the buildings of that tileset).
///
/// Everything is built from the game's own tilesets, so the tool must be pointed at a game
/// whose terrain files have not been changed, and the plugin hands a lot over only in a game
/// whose files have the sizes written down here.
fn terrain(root: &Path, w2_data: &Path, out: &Path, classics: &[Classic], stamp: &mut String) -> Result<(), AnyError> {
    for place in ["forest", "winter", "wasteland", "swamp"] {
        let slot = crate::slot_named(place)?;
        let file = w2_data.join("Art").join("bgs").join(slot.folder).join(format!("{}.vx4", slot.file));
        let megatiles = std::fs::metadata(&file).map_err(|e| format!("{}: {e}", file.display()))?.len() / 32;
        // files this tool wrote have the megatiles of one of Warcraft I's tilesets (327 at most)
        if megatiles < 340 {
            return Err(format!(
                "{}: this is not the game's own {place} tileset (it looks like one this tool wrote). The plugin's terrain is built from the game's own: point --w2 at a game whose terrain files have not been changed",
                file.display()
            )
            .into());
        }
    }
    for &(class, name, place) in LOTS {
        let slot = crate::slot_named(place)?;
        let folder = format!("terrain-{class}-{place}");
        let (dir, work) = (out.join(&folder), out.join(&folder).join("work"));
        if dir.exists() {
            std::fs::remove_dir_all(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
        }
        crate::tileset_into(root, name, slot, w2_data, Some(work.clone()), false).map_err(|e| format!("{name} as Warcraft II's {place}: {e}"))?;
        let era = units_era(place);
        let sprites: Vec<&Classic> = classics.iter().filter(|c| c.era.is_none_or(|e| e == era)).collect();
        let in_work = |name: &str| name.split('/').fold(work.clone(), |path, part| path.join(part));
        let mut report = String::new();
        for name in crate::slot_files(slot) {
            let made = in_work(&name);
            if name.starts_with("Art/hd/classic/classic_") {
                if name.ends_with(".png") {
                    report = classic_sheet(&made, &dir.join(built_name(&name)), &sprites)?;
                }
            } else {
                std::fs::rename(&made, dir.join(built_name(&name))).map_err(|e| format!("{}: {e}", made.display()))?;
            }
            let stock = name.split('/').fold(w2_data.to_path_buf(), |path, part| path.join(part));
            let bytes = std::fs::metadata(&stock).map_err(|e| format!("{}: {e}", stock.display()))?.len();
            stamp.push_str(&format!("stock\t{name}\t{bytes}\n"));
        }
        std::fs::remove_dir_all(&work).map_err(|e| format!("{}: {e}", work.display()))?;
        stamp.push_str(&format!("terrain\t{class}\t{place}\t{folder}\n"));
        println!("  terrain, {class} maps under {place}: Warcraft I's {name}, {} files in {folder}; {report}", crate::slot_files(slot).len());
    }
    Ok(())
}

/// A terrain lot's classic sheet: the sheet `tileset_into` wrote (the game's own with this
/// terrain's megatiles in it, at `made`, its description beside it) with the classic sprites
/// made here in the place of the game's frames, written to `to` with its description beside it.
/// Returns a line for the report.
fn classic_sheet(made: &Path, to: &Path, sprites: &[&Classic]) -> Result<String, AnyError> {
    let json = made.with_extension("json");
    let text = std::fs::read_to_string(&json).map_err(|e| format!("{}: {e}", json.display()))?;
    let mut doc: serde_json::Value = serde_json::from_str(text.trim_start_matches('\u{feff}')).map_err(|e| format!("{}: {e}", json.display()))?;
    let mut sheet = crate::atlas::Indexed::read_png(made)?;
    let (wide, high) = (sheet.width, sheet.height);
    let painted = paint_classics(&mut sheet, &mut doc, sprites).map_err(|e| format!("{}: {e}", made.display()))?;
    sheet.write_png(to)?;
    std::fs::write(to.with_extension("json"), serde_json::to_string_pretty(&doc)?)?;
    Ok(format!(
        "classic sheet with {} classic sprites, {} frames as {} pictures, {wide} x {}{}",
        sprites.len(),
        painted.frames,
        painted.pictures,
        sheet.height,
        if painted.added > 0 { format!(" (the game's: {wide} x {high})") } else { String::new() }
    ))
}

/// Writes a classic sprite under the built name of the game's file `name`, and reads it back:
/// a file this tool's own reader does not take whole is not handed to the game.
fn write_classic(out: &Path, name: &str, sprite: &crate::grp::Grp) -> Result<(), AnyError> {
    let bytes = sprite.write()?;
    let back = crate::grp::Grp::read(&bytes).map_err(|e| format!("{name}: the sprite written does not read back: {e}"))?;
    if back.canvas != sprite.canvas || back.frames.len() != sprite.frames.len() || back.frames.iter().zip(&sprite.frames).any(|(a, b)| a.at != b.at || a.pixels != b.pixels) {
        return Err(format!("{name}: the sprite written does not read back the same").into());
    }
    std::fs::write(out.join(built_name(name)), bytes)?;
    Ok(())
}

/// The name a built file has in the folder of built files, for a file of the game's named by
/// its path under the game's data folder: every stroke an underline, so that all built files
/// lie side by side (`Art/hd/HUD/Portrait-face.png` is `Art_hd_HUD_Portrait-face.png`). The
/// port's plugin works the name out the same way.
pub fn built_name(sheet: &str) -> String {
    sheet.replace('/', "_")
}

/// Where the sheets go when no folder is given: the plugin's own data folder with the loader.
pub fn default_out(loader_root: &Path) -> PathBuf {
    loader_root.join("plugins").join("w1r-port").join("data").join("units")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn classic_entry(x: usize, y: usize, side: usize) -> serde_json::Value {
        serde_json::json!({"frame": {"x": x, "y": y, "w": side, "h": side}, "rotated": false, "trimmed": false,
            "spriteSourceSize": {"x": 0, "y": 0, "w": side, "h": side}, "sourceSize": {"w": side, "h": side}})
    }

    /// What a frame of the sheet shows, read through its entry in the description.
    fn shown(sheet: &crate::atlas::Indexed, doc: &serde_json::Value, name: &str) -> (usize, Vec<u8>) {
        let e = &doc["frames"][name];
        let n = |v: &serde_json::Value| v.as_u64().unwrap() as usize;
        let (x, y, w, h) = (n(&e["frame"]["x"]), n(&e["frame"]["y"]), n(&e["frame"]["w"]), n(&e["frame"]["h"]));
        assert_eq!((n(&e["sourceSize"]["w"]), n(&e["sourceSize"]["h"]), n(&e["spriteSourceSize"]["x"]), n(&e["spriteSourceSize"]["w"])), (w, h, 0, w), "{name}");
        (w, (0..h).flat_map(|row| sheet.data[(y + row) * sheet.width + x..(y + row) * sheet.width + x + w].to_vec()).collect())
    }

    #[test]
    fn classic_sprites_take_the_places_set_free_and_frames_that_shared_one_get_their_own() {
        use crate::grp::{Frame as Part, Grp};
        // a sheet 8 x 2 full of entry 9, in 2 x 2 places: A's two frames share the first, B has
        // the second, a frame that stays (C) is in the third, and D shares C's
        let mut sheet = crate::atlas::Indexed { width: 8, height: 2, data: vec![9; 16], palette: vec![0; 768] };
        let mut frames = serde_json::Map::new();
        for (name, x) in [("Orc/a.grp/indexed_0", 0), ("Orc/a.grp/indexed_1", 0), ("Orc/b.grp/indexed_0", 2), ("Orc/c.grp/indexed_0", 4), ("Orc/d.grp/indexed_0", 4)] {
            frames.insert(name.into(), classic_entry(x, 0, 2));
        }
        let mut doc = serde_json::json!({"frames": frames, "meta": {"size": {"w": 8, "h": 2}}});
        let one = |pixels: [u8; 4]| Part { at: (0, 0), size: (2, 2), pixels: pixels.iter().map(|&p| (p != 0).then_some(p)).collect() };
        let sprite = |name: &str, frames: Vec<Part>| Classic { era: None, sprite: name.into(), frames: Grp { canvas: (2, 2), frames } };
        // A's two frames differ now, B's is the same picture as A's second, D gets a picture
        let made = [sprite("Orc/a.grp", vec![one([1, 0, 0, 2]), one([3, 3, 0, 0])]), sprite("Orc/b.grp", vec![one([3, 3, 0, 0])]), sprite("Orc/d.grp", vec![one([4, 4, 4, 4])])];
        let report = paint_classics(&mut sheet, &mut doc, &made.iter().collect::<Vec<_>>()).unwrap();
        // four frames as three pictures: two in the places set free, one below (C's place stays C's)
        assert_eq!(report, Painted { frames: 4, pictures: 3, added: 2 });
        assert_eq!((sheet.height, sheet.data.len(), &doc["meta"]["size"]["h"]), (4, 32, &serde_json::json!(4)));
        assert_eq!(shown(&sheet, &doc, "Orc/a.grp/indexed_0").1, [1, 0, 0, 2]);
        assert_eq!(shown(&sheet, &doc, "Orc/a.grp/indexed_1").1, [3, 3, 0, 0]);
        assert_eq!((&doc["frames"]["Orc/a.grp/indexed_0"]["frame"]["y"], &doc["frames"]["Orc/a.grp/indexed_1"]["frame"]["y"]), (&serde_json::json!(0), &serde_json::json!(0)));
        assert_eq!(doc["frames"]["Orc/b.grp/indexed_0"]["frame"], doc["frames"]["Orc/a.grp/indexed_1"]["frame"]);
        assert_eq!(shown(&sheet, &doc, "Orc/d.grp/indexed_0").1, [4, 4, 4, 4]);
        assert_eq!(shown(&sheet, &doc, "Orc/c.grp/indexed_0").1, [9, 9, 9, 9]);
        assert_eq!(doc["frames"]["Orc/c.grp/indexed_0"], classic_entry(4, 0, 2));
        // the part of the sheet no frame had is as it was
        assert_eq!(sheet.data[6..8], [9, 9]);
    }

    #[test]
    fn a_classic_sprite_on_a_smaller_canvas_takes_the_corner_of_its_own_place() {
        use crate::grp::{Frame as Part, Grp};
        let mut sheet = crate::atlas::Indexed { width: 8, height: 4, data: vec![9; 32], palette: vec![0; 768] };
        let mut frames = serde_json::Map::new();
        frames.insert("Orc/x.grp/indexed_0".into(), classic_entry(0, 0, 4));
        frames.insert("Orc/x.grp/indexed_1".into(), classic_entry(4, 0, 4));
        let mut doc = serde_json::json!({"frames": frames, "meta": {"size": {"w": 8, "h": 4}}});
        let part = |at, pixels: Vec<Option<u8>>| Part { at, size: (2, 1), pixels };
        let sprite = |canvas, frames| Classic { era: None, sprite: "Orc/x.grp".into(), frames: Grp { canvas, frames } };
        let small = sprite((2, 2), vec![part((0, 1), vec![Some(1), Some(2)]), part((0, 0), vec![None, Some(3)])]);
        assert_eq!(paint_classics(&mut sheet, &mut doc, &[&small]).unwrap(), Painted { frames: 2, pictures: 2, added: 0 });
        assert_eq!(shown(&sheet, &doc, "Orc/x.grp/indexed_0"), (2, vec![0, 0, 1, 2]));
        assert_eq!(shown(&sheet, &doc, "Orc/x.grp/indexed_1"), (2, vec![0, 3, 0, 0]));
        // both of the old places were cleared whole, and the sheet did not grow
        assert_eq!((sheet.height, sheet.data.iter().filter(|&&p| p == 9).count()), (4, 0));
        // refused: fewer frames than the sheet has, or more
        let empty = || part((0, 0), vec![None, None]);
        assert!(paint_classics(&mut sheet, &mut doc, &[&sprite((2, 2), vec![empty()])]).is_err());
        assert!(paint_classics(&mut sheet, &mut doc, &[&sprite((2, 2), vec![empty(), empty(), empty()])]).is_err());
        // a canvas larger than the game's frame (a shot's) cannot go in its old place: its two
        // frames, which differ, get places below, the old places stay cleared
        let large = sprite((6, 3), vec![part((4, 2), vec![Some(5), Some(6)]), part((0, 0), vec![Some(7), None])]);
        assert_eq!(paint_classics(&mut sheet, &mut doc, &[&large]).unwrap(), Painted { frames: 2, pictures: 2, added: 6 });
        assert_eq!(doc["frames"]["Orc/x.grp/indexed_0"]["frame"], serde_json::json!({"x": 0, "y": 4, "w": 6, "h": 3}));
        assert_eq!(doc["frames"]["Orc/x.grp/indexed_1"]["frame"], serde_json::json!({"x": 0, "y": 7, "w": 6, "h": 3}));
        let mut first = vec![0; 18];
        (first[16], first[17]) = (5, 6);
        assert_eq!(shown(&sheet, &doc, "Orc/x.grp/indexed_0"), (6, first));
        assert_eq!((sheet.height, &doc["meta"]["size"]["h"], sheet.data[..32].iter().all(|&p| p == 0)), (10, &serde_json::json!(10), true));
        assert_eq!((sheet_folder("human"), sheet_folder("orc"), sheet_folder("other")), ("Human", "Orc", "Other"));
    }

    #[test]
    fn a_frame_belongs_to_its_own_sprite_only() {
        assert!(belongs("grunt_0", "grunt") && belongs("grunt_59", "grunt") && belongs("grunt_12_team", "grunt"));
        assert!(belongs("peong_3", "peong") && !belongs("peong_3", "peon") && belongs("peon_3", "peon"));
        assert!(!belongs("tankero_1", "tanker") && belongs("tanker_1", "tanker"));
        assert!(!belongs("grunt_", "grunt") && !belongs("grunt_x", "grunt") && !belongs("grunt", "grunt") && !belongs("grunt_1_water", "grunt"));
    }

    #[test]
    fn a_frame_the_game_plays_as_a_loop_is_one_frame_under_several_names() {
        // the winter church's lit windows
        assert_eq!(frame_of("s_church_0_f0", "s_church"), Some(0));
        assert_eq!(frame_of("s_church_0_f2", "s_church"), Some(0));
        assert_eq!(frame_of("s_church_0_team", "s_church"), Some(0));
        assert_eq!(frame_of("s_church_1", "s_church"), Some(1));
        assert_eq!(frame_of("s_church_0_f", "s_church"), None);
        assert_eq!(frame_of("s_church_0_fx", "s_church"), None);
        assert_eq!(frame_of("church_0", "s_church"), None);
    }

    #[test]
    fn a_building_is_named_by_the_tileset_it_stands_in() {
        assert_eq!(stem_in("forest", "barr"), "barr");
        assert_eq!(stem_in("xswamp", "barr"), "x_barr");
        assert_eq!(stem_in("winter", "church"), "s_church");
        assert_eq!((stem_in("winter", "ogrecamp"), stem_in("xswamp", "ogrecamp")), ("s_ogre".to_string(), "x_ogre".to_string()));
        assert_eq!((stem_in("winter", "blakrock"), stem_in("xswamp", "blakrock")), ("s_blakrk".to_string(), "x_blakrk".to_string()));
        // the wasteland has sprites of its own for three and the forest's for the rest
        assert_eq!((stem_in("swamp", "farm"), stem_in("swamp", "lmill"), stem_in("swamp", "mine")), ("l_farm".to_string(), "l_lmill".to_string(), "l_mine".to_string()));
        assert_eq!(stem_in("swamp", "barr"), "barr");
        assert_eq!((units_era("forest"), units_era("winter"), units_era("wasteland"), units_era("swamp")), ("forest", "winter", "swamp", "xswamp"));
    }

    #[test]
    fn every_building_has_one_place_in_one_of_the_games_three_groups() {
        assert_eq!(BUILDINGS.len(), 19);
        for (i, a) in BUILDINGS.iter().enumerate() {
            assert!(["human", "orc", "common"].contains(&a.group), "{}", a.key);
            // a side's buildings are in that side's sheets, and the Gold Mine in the shared ones
            assert_eq!(a.group == "common", a.w2.0 == "other", "{}", a.key);
            assert!(a.group == "common" || a.group == a.w2.0, "{}", a.key);
            for b in &BUILDINGS[..i] {
                assert!(a.group != b.group || (a.w2.1 != b.w2.1 && a.key != b.key), "{} twice in {}", a.key, a.group);
            }
        }
        // a building's frames are told from another's by the whole name, with what the terrain puts first
        assert!(belongs("x_farm_1", "x_farm") && !belongs("x_farm_1", "farm") && !belongs("l_farm_0", "farm") && belongs("farm_0", "farm"));
    }

    #[test]
    fn every_shot_takes_the_frames_that_fly_its_way() {
        // (Warcraft II's frames, Warcraft I's) for each shot, as both games' files have them
        let counts = [("arrow", 5, 5), ("axe", 15, 5), ("stone", 15, 15), ("bolt", 5, 15), ("cathit", 6, 6)];
        assert_eq!(SHOTS.len(), counts.len());
        for (shot, (w2, ours, theirs)) in SHOTS.iter().zip(counts) {
            assert_eq!(shot.w2, w2);
            let from: Vec<usize> = (0..ours).map(shot.from).collect();
            assert!(from.iter().all(|&f| f < theirs), "{w2}");
            // a shot that flies keeps its way: Warcraft II's frame and Warcraft I's are in the
            // same place of their rows of five
            assert!(w2 == "cathit" || from.iter().enumerate().all(|(frame, f)| frame % 5 == f % 5), "{w2}");
            assert!(!belongs(&format!("{w2}_0"), "mine") && SHOTS.iter().filter(|s| s.w2 == w2).count() == 1);
        }
        // the spear is the arrow on every turn of the axe; the bolt is the stone's middle row
        assert_eq!(((SHOTS[1].from)(7), (SHOTS[1].from)(14), (SHOTS[3].from)(0), (SHOTS[3].from)(4)), (2, 4, 5, 9));
    }

    fn apart(sizes: &[(usize, usize)], at: &[(usize, usize)]) -> bool {
        (0..sizes.len()).all(|a| {
            (0..a).all(|b| {
                let (ra, rb) = (Room { x: at[a].0, y: at[a].1, w: sizes[a].0, h: sizes[a].1 }, Room { x: at[b].0, y: at[b].1, w: sizes[b].0, h: sizes[b].1 });
                !ra.meets(&rb)
            })
        })
    }

    #[test]
    fn packed_rectangles_stay_apart_inside_the_strip_and_waste_little() {
        // sizes like a sheet of units: a spread of widths and heights, in no order
        let sizes: Vec<(usize, usize)> = (0..400usize).map(|i| (40 + (i * 37) % 260, 30 + (i * 53) % 300)).collect();
        let (at, height) = pack(&sizes, 2048).expect("everything fits a strip this wide");
        assert!(apart(&sizes, &at));
        assert!(sizes.iter().zip(&at).all(|(s, a)| a.0 + s.0 <= 2048 && a.1 + s.1 <= height));
        let used: usize = sizes.iter().map(|s| s.0 * s.1).sum();
        assert!(used * 100 / (2048 * height) >= 85, "only {}% of the strip is used", used * 100 / (2048 * height));
        // one that cannot fit says so; nothing at all takes no room
        assert!(pack(&[(10, 10), (3000, 5)], 2048).is_none());
        assert_eq!(pack(&[], 100), Some((vec![], 0)));
        // perfect fits pack perfectly
        let (at, height) = pack(&[(50, 10), (50, 10), (100, 10)], 100).unwrap();
        assert_eq!(height, 20);
        assert!(apart(&[(50, 10), (50, 10), (100, 10)], &at));
    }

    /// A sheet of the game's in small: two sprites, two frames of one sharing a picture.
    fn small_sheet() -> Sheet {
        let text = r#"{"frames": {
            "grunt_0": {"frame": {"x":1,"y":1,"w":4,"h":3}, "rotated": false, "trimmed": true, "spriteSourceSize": {"x":10,"y":11,"w":4,"h":3}, "sourceSize": {"w":32,"h":32}},
            "grunt_1": {"frame": {"x":1,"y":1,"w":4,"h":3}, "rotated": false, "trimmed": true, "spriteSourceSize": {"x":12,"y":11,"w":4,"h":3}, "sourceSize": {"w":32,"h":32}},
            "peon_0": {"frame": {"x":7,"y":1,"w":2,"h":5}, "rotated": false, "trimmed": true, "spriteSourceSize": {"x":3,"y":4,"w":2,"h":5}, "sourceSize": {"w":32,"h":32}},
            "peong_0": {"frame": {"x":1,"y":8,"w":3,"h":2}, "rotated": false, "trimmed": false, "spriteSourceSize": {"x":0,"y":0,"w":3,"h":2}, "sourceSize": {"w":3,"h":2}}
        }, "meta": {"size": {"w":12,"h":12}}}"#;
        let mut picture = Rgba::new(12, 12);
        for (name, colour) in [("grunt_0", 10u8), ("peon_0", 20), ("peong_0", 30)] {
            let frames = read_frames(text).unwrap();
            let f = frames[name].0;
            for y in f.y..f.y + f.h {
                for x in f.x..f.x + f.w {
                    picture.set(x, y, [colour, (x - f.x) as u8, (y - f.y) as u8, 255]);
                }
            }
        }
        Sheet { picture, frames: read_frames(text).unwrap() }
    }

    #[test]
    fn a_sheet_keeps_every_other_frame_as_it_was_and_takes_the_new_ones_under_the_old_names() {
        let stock = small_sheet();
        let (mut pieces, left_out) = kept(&stock, &["peon"]);
        // peon_0 goes; peong_0 is another sprite and stays; the two grunt frames stay one picture
        assert_eq!((pieces.len(), left_out), (2, 1));
        let mut ours = Rgba::new(6, 2);
        ours.data.fill(77);
        pieces.push(Piece { picture: ours, names: vec![Named { name: "peon_0".to_string(), at: (5, 6), canvas: (32, 32), trimmed: true }] });
        let made = lay_out(&pieces, 64, "sheet.png").unwrap();
        assert_eq!(made.names, 4);
        let frames = read_frames(&made.description).unwrap();
        // shared picture, two names, each with its own place on the canvas
        assert_eq!((frames["grunt_0"].0.x, frames["grunt_0"].0.y), (frames["grunt_1"].0.x, frames["grunt_1"].0.y));
        assert_eq!((frames["grunt_0"].1.at, frames["grunt_1"].1.at), ((10, 11), (12, 11)));
        assert_eq!(frames["peong_0"].1, Named { name: "peong_0".to_string(), at: (0, 0), canvas: (3, 2), trimmed: false });
        assert_eq!((frames["peon_0"].0.w, frames["peon_0"].0.h, frames["peon_0"].1.at), (6, 2, (5, 6)));
        // every kept frame's pixels are the game's, the new one's are ours
        for name in ["grunt_0", "peong_0"] {
            let (was, now) = (stock.frames[name].0, frames[name].0);
            assert_eq!(stock.picture.crop(was).data, made.picture.crop(now).data, "{name}");
        }
        assert!(made.picture.crop(frames["peon_0"].0).data.iter().all(|&b| b == 77));
        // clear pixels round every frame, and no frame over another
        let rooms: Vec<Room> = ["grunt_0", "peong_0", "peon_0"].iter().map(|n| frames[*n].0).map(|f| Room { x: f.x - 1, y: f.y - 1, w: f.w + 2, h: f.h + 2 }).collect();
        assert!(rooms.iter().enumerate().all(|(a, ra)| rooms.iter().take(a).all(|rb| !ra.meets(rb))));
        assert!(rooms.iter().all(|r| r.x + r.w <= made.picture.width && r.y + r.h <= made.picture.height));
        // the same name twice is refused
        let twice = [
            Piece { picture: Rgba::new(1, 1), names: vec![Named { name: "a_0".to_string(), at: (0, 0), canvas: (1, 1), trimmed: false }] },
            Piece { picture: Rgba::new(1, 1), names: vec![Named { name: "a_0".to_string(), at: (0, 0), canvas: (1, 1), trimmed: false }] },
        ];
        assert!(lay_out(&twice, 64, "x.png").is_err());
    }

    #[test]
    fn a_built_file_lies_beside_the_others_whatever_folder_the_games_own_is_in() {
        assert_eq!(built_name("Art/hd/HUD/Portrait-face.png"), "Art_hd_HUD_Portrait-face.png");
        assert_eq!(built_name("units_orc_common_sprites.png"), "units_orc_common_sprites.png");
        // each of the four portrait sheets gets a name of its own
        let names: std::collections::BTreeSet<String> = crate::icons::SHEETS.iter().map(|(_, sheet)| built_name(sheet)).collect();
        assert_eq!(names.len(), 4);
    }

    #[test]
    fn a_frame_stored_turned_is_refused() {
        let text = r#"{"frames": {"a_0": {"frame": {"x":0,"y":0,"w":1,"h":1}, "rotated": true, "trimmed": false, "spriteSourceSize": {"x":0,"y":0,"w":1,"h":1}, "sourceSize": {"w":1,"h":1}}}}"#;
        assert!(read_frames(text).is_err());
        assert!(read_frames("{}").is_err());
    }
}
