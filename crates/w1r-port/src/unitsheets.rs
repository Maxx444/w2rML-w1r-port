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
];

/// The buildings that have a true counterpart in Warcraft II (the port's own pairing), and the
/// Gold Mine: a name, the folder and file of Warcraft I's sprite, the folder and file of
/// Warcraft II's, and which of the game's groups of sheets it is in (`<group>_era`: the
/// buildings are drawn afresh for each terrain). The four that have only a stand-in (Temple,
/// Kennel, Stormwind Keep, Blackrock Spire) are not here yet.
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
    Building { key: "gold mine", w1: ("other", "mine"), w2: ("other", "mine"), group: "common", one_picture: true },
];

struct Building {
    key: &'static str,
    w1: (&'static str, &'static str),
    w2: (&'static str, &'static str),
    group: &'static str,
    one_picture: bool,
}

/// The terrains the port's maps with buildings use: Warcraft I's name for its sheets, Warcraft
/// II's name for its own, and what Warcraft II puts before a building's name there. Forest
/// levels take Warcraft II's forest and swamp levels its second swamp (`xswamp`). The dungeons
/// take the place Warcraft II calls `swamp`, and no dungeon level has a building.
const TERRAINS: &[(&str, &str, &str)] = &[("forest", "forest", ""), ("swamp", "xswamp", "x_")];

/// The name of the file the plugin reads to know what was built from what.
pub const STAMP: &str = "built.txt";

fn side_name(side: Side) -> &'static str {
    if side == Side::Human { "human" } else { "orc" }
}

/// Whether a frame's name is one of the sprite `stem`'s: `grunt_12`, or `grunt_12_team` in a
/// mask sheet. `peon_3` is the peon's and not `peong_3`.
pub fn belongs(name: &str, stem: &str) -> bool {
    let Some(rest) = name.strip_prefix(stem).and_then(|rest| rest.strip_prefix('_')) else { return false };
    let number = rest.strip_suffix("_team").unwrap_or(rest);
    !number.is_empty() && number.bytes().all(|b| b.is_ascii_digit())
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
        stamp.push_str(&format!("units\t{}\t{}\n", side_name(side), units.iter().map(|(u, _)| u.key).collect::<Vec<_>>().join(",")));
    }
    if only.is_none() {
        buildings(root, &hd, &listed, out, &mut stamp)?;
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
/// buildings of that terrain in the stock buildings' frames, and a lot in the stamp.
fn buildings(root: &Path, hd: &Path, listed: &serde_json::Value, out: &Path, stamp: &mut String) -> Result<(), AnyError> {
    for &(w1_terrain, era, before) in TERRAINS {
        let terrain = unitart::Terrain::read(root, w1_terrain)?;
        for group in ["human", "orc", "common"] {
            let base = format!("units_{group}_{era}");
            let stock = [read_sheet(&hd.join("unit").join(format!("{base}_sprites.json")))?, read_sheet(&hd.join("unit").join(format!("{base}_masks.json")))?];
            let (mut pictures, mut masks, mut gone, mut keys, mut cut, mut smaller) = (Vec::new(), Vec::new(), Vec::new(), Vec::new(), Vec::new(), Vec::new());
            for b in BUILDINGS.iter().filter(|b| b.group == group) {
                let stem = format!("{before}{}", b.w2.1);
                let entry = &listed["sprites"][format!("art/unit/{}/{stem}.grp", b.w2.0)];
                if entry["atlas"].as_str() != Some(&format!("{group}_era")) || entry["prefix"].as_str() != Some(&format!("{stem}_")) {
                    return Err(format!("sprites.json does not list art/unit/{}/{stem}.grp in {group}_era as {stem}_ (it says {entry}), so this tool does not know its place", b.w2.0).into());
                }
                let theirs = stock[0].frames.keys().filter(|n| belongs(n, &stem)).count();
                if theirs != 2 {
                    return Err(format!("{base}_sprites: the game has {theirs} frames of {stem}, and this tool knows what to do with 2").into());
                }
                // Warcraft II's frame 0 is the finished building, 1 the building being built
                let sources: [(String, usize); 2] =
                    if b.one_picture { [(b.w1.1.to_string(), 0), (b.w1.1.to_string(), 0)] } else { [(format!("{}_2", b.w1.1), 0), (format!("{}_1", b.w1.1), 2)] };
                // A building whose picture reaches past Warcraft II's canvas (the Orc Farm's horn,
                // the Orc Barracks' tusks) is drawn smaller, both pictures alike, so that nothing
                // of it is cut (Maxx444, 2026-12-06).
                let canvas = stock[0].frames[&format!("{stem}_0")].1.canvas;
                let sources = sources.map(|(file, index)| (format!("data/art/unit/{}/{file}", b.w1.0), index));
                let per_w1_pixel = terrain.measure_that_fits(root, &sources, canvas.0)?;
                if per_w1_pixel < unitart::W2_HD_PER_W1_PIXEL {
                    smaller.push(format!("{} at {:.1}%", b.key, per_w1_pixel / unitart::W2_HD_PER_W1_PIXEL * 100.0));
                }
                for (target, (sprite, index)) in sources.iter().enumerate() {
                    let name = format!("{stem}_{target}");
                    let canvas = stock[0].frames[&name].1.canvas;
                    let (picture, mask, was_cut) = terrain.frame(root, sprite, *index, canvas.0, per_w1_pixel)?;
                    if was_cut {
                        cut.push(name.clone());
                    }
                    pictures.push(Piece { names: vec![Named { name: name.clone(), at: picture.at, canvas, trimmed: true }], picture: picture.picture });
                    if let Some(mask) = mask {
                        masks.push(Piece { names: vec![Named { name: format!("{name}_team"), at: mask.at, canvas, trimmed: true }], picture: mask.picture });
                    }
                }
                gone.push(stem);
                keys.push(b.key);
            }
            let gone: Vec<&str> = gone.iter().map(String::as_str).collect();
            println!(
                "  buildings, {group} {era}: {} ({} pictures and {} masks from Warcraft I's {w1_terrain}){}{}",
                keys.join(", "),
                pictures.len(),
                masks.len(),
                if smaller.is_empty() { String::new() } else { format!("; drawn smaller to fit the canvas: {}", smaller.join(", ")) },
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
            stamp.push_str(&format!("units\t{group} {era} buildings\t{}\n", keys.join(",")));
        }
    }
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

    #[test]
    fn a_frame_belongs_to_its_own_sprite_only() {
        assert!(belongs("grunt_0", "grunt") && belongs("grunt_59", "grunt") && belongs("grunt_12_team", "grunt"));
        assert!(belongs("peong_3", "peong") && !belongs("peong_3", "peon") && belongs("peon_3", "peon"));
        assert!(!belongs("tankero_1", "tanker") && belongs("tanker_1", "tanker"));
        assert!(!belongs("grunt_", "grunt") && !belongs("grunt_x", "grunt") && !belongs("grunt", "grunt") && !belongs("grunt_1_water", "grunt"));
    }

    #[test]
    fn every_building_has_one_place_in_one_of_the_games_three_groups() {
        assert_eq!(BUILDINGS.len(), 15);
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
