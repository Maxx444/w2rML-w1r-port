//! Warcraft I's unit card pictures (the face in the selection panel and on a unit's train
//! button) put into Warcraft II Remastered's portrait sheets. See `docs/formats.md`, "Unit card
//! pictures".
//!
//! Both remasters keep these pictures the same way: a sheet `Portrait-face` (PNG + TexturePacker
//! JSON) with one frame per picture number and tileset, named `forest_<n>`, and a sheet
//! `Portrait-mask` of grey frames `forest_<n>_team` that say where the player's colour goes.
//! Warcraft II Remastered has the pair twice: `Art\hd\HUD` (207 x 171 a frame, full colour) and
//! `Art\classic\HUD` (46 x 38, palette indexes). Which picture number a unit type shows is in
//! each game's program: Warcraft II's table of 16-byte entries at `008C6308` (first word), and
//! Warcraft I's name-and-portrait table at `0070E058` (both read 2026-11-29; OdinWar1's
//! `hud_portraits.odin` pointed at the Warcraft II one).
//!
//! The Mod Loader's extension format has no setting for a unit's picture (its tool refuses
//! `icon` and `portrait` in a unit entry), so this does not go into a package: it writes copies
//! of the game's four sheets with Warcraft I's pictures in the stock units' frames, for
//! `w1r-port install ... icons` to put into a test copy of the game.

use crate::atlas::{self, Frame, Indexed, Rgba};
use std::path::{Path, PathBuf};

type AnyError = Box<dyn std::error::Error>;

/// A unit of the port: Warcraft I's picture number for it, and the number of the Warcraft II
/// picture it takes the place of (the stock unit it replaces shows that one).
struct Card {
    name: &'static str,
    w1_portrait: usize,
    w2_icon: usize,
}

/// The units built so far (`unitart::UNITS`). Numbers read from the two programs' tables; the
/// Raider's and the Spearman's were told from the pictures themselves (2026-12-05).
const CARDS: &[Card] = &[
    Card { name: "Raider", w1_portrait: 9, w2_icon: 9 },
    Card { name: "Spearman", w1_portrait: 11, w2_icon: 5 },
    Card { name: "Footman", w1_portrait: 0, w2_icon: 2 },
    Card { name: "Grunt", w1_portrait: 1, w2_icon: 3 },
    Card { name: "Peasant", w1_portrait: 4, w2_icon: 0 },
    Card { name: "Peon", w1_portrait: 5, w2_icon: 1 },
    Card { name: "Catapult (Human)", w1_portrait: 6, w2_icon: 16 },
    Card { name: "Catapult (Orc)", w1_portrait: 7, w2_icon: 17 },
    Card { name: "Knight", w1_portrait: 8, w2_icon: 8 },
    Card { name: "Archer", w1_portrait: 10, w2_icon: 4 },
    Card { name: "Lothar", w1_portrait: 53, w2_icon: 32 },
];

/// Warcraft II's four picture sets and the Warcraft I set that goes into each. Warcraft I has
/// two (forest and swamp); its swamp goes where the port's swamp maps are (`xswamp`).
const SETS: &[(&str, &str)] = &[("forest", "forest"), ("ice", "forest"), ("swamp", "forest"), ("xswamp", "swamp")];

/// The middle of `picture`, cut to the shape of a `w` x `h` frame and brought to that size.
/// Warcraft I's pictures are wider for their height (243 x 171 against 207 x 171), so the two
/// sides are cut and nothing is squeezed.
fn fitted(picture: &Rgba, w: usize, h: usize) -> Rgba {
    let (mut cw, mut ch) = (picture.width, picture.height);
    if cw * h > ch * w {
        cw = (ch * w + h / 2) / h;
    } else {
        ch = (cw * h + w / 2) / w;
    }
    let cut = picture.crop(Frame { x: (picture.width - cw) / 2, y: (picture.height - ch) / 2, w: cw, h: ch });
    if (cw, ch) == (w, h) { cut } else { cut.resized(w, h) }
}

/// The palette entry nearest a colour, among the entries the game's own sheet uses (so nothing
/// lands on an entry the game treats specially).
fn nearest(palette: &[u8], allowed: &[bool; 256], p: [u8; 4]) -> u8 {
    let mut best = (u32::MAX, 0u8);
    for (i, c) in palette.as_chunks::<3>().0.iter().enumerate().filter(|(i, _)| allowed[*i]) {
        let d: u32 = (0..3).map(|k| (c[k] as i32 - p[k] as i32).pow(2) as u32).sum();
        if d < best.0 {
            best = (d, i as u8);
        }
    }
    best.1
}

/// The four sheets of Warcraft II's that hold the pictures, as paths under its data folder,
/// with forward strokes: for each kind of graphics the faces and the player's-colour masks.
pub const SHEETS: [(&str, &str); 4] = [
    ("hd", "Art/hd/HUD/Portrait-face.png"),
    ("hd", "Art/hd/HUD/Portrait-mask.png"),
    ("classic", "Art/classic/HUD/Portrait-face.png"),
    ("classic", "Art/classic/HUD/Portrait-mask.png"),
];

/// The names of the units whose pictures are put in, for a log or a stamp.
pub fn names() -> Vec<&'static str> {
    CARDS.iter().map(|card| card.name).collect()
}

/// Writes the four sheets into `out\Art\...` and says what went where.
pub fn build(root: &Path, w2_data: &Path, out: Option<PathBuf>) -> Result<(), AnyError> {
    let out = out.unwrap_or_else(|| PathBuf::from("out").join("icons"));
    println!("wrote {}", out.display());
    make(root, w2_data, |sheet| sheet.split('/').fold(out.clone(), |path, part| path.join(part)))?;
    for card in CARDS {
        println!("  {:<17} Warcraft I picture {} in the place of Warcraft II's picture {}", card.name, card.w1_portrait, card.w2_icon);
    }
    println!("  next       w1r-port install --copy <test copy> icons");
    Ok(())
}

/// Makes the four sheets (`SHEETS`) from the game's own in `w2_data` and writes each where
/// `place` says, given the sheet's path under the game's data folder.
pub fn make(root: &Path, w2_data: &Path, place: impl Fn(&str) -> PathBuf) -> Result<(), AnyError> {
    let ours = root.join("data").join("hd").join("portrait");
    let faces = atlas::Atlas::read(&ours.join("Portrait-face.json"))?;
    let masks = atlas::Atlas::read(&ours.join("Portrait-mask.json"))?;

    let mut no_mask_place: Vec<&str> = Vec::new();
    for kind in ["hd", "classic"] {
        let theirs = w2_data.join("Art").join(kind).join("HUD");
        let to = |file: &str| place(&format!("Art/{kind}/HUD/{file}"));
        let face_frames = atlas::read_frames(&theirs.join("Portrait-face.json"))?;
        let mask_frames = atlas::read_frames(&theirs.join("Portrait-mask.json"))?;
        let mut mask_sheet = Rgba::read_png(&theirs.join("Portrait-mask.png"))?;
        // the face sheet: full colour in HD, palette indexes in classic graphics
        let mut hd_sheet = None;
        let mut classic_sheet = None;
        let mut allowed = [false; 256];
        if kind == "hd" {
            hd_sheet = Some(Rgba::read_png(&theirs.join("Portrait-face.png"))?);
        } else {
            let sheet = Indexed::read_png(&theirs.join("Portrait-face.png"))?;
            sheet.data.iter().for_each(|&i| allowed[i as usize] = true);
            classic_sheet = Some(sheet);
        }
        let (mut placed, mut masked) = (0, 0);
        for card in CARDS {
            for &(their_set, our_set) in SETS {
                let name = format!("{their_set}_{}", card.w2_icon);
                let at = *face_frames.get(&name).ok_or_else(|| format!("Warcraft II's {kind} sheet has no frame {name}"))?;
                let face = fitted(&faces.frame(&format!("{our_set}_{}", card.w1_portrait))?, at.w, at.h);
                if let Some(sheet) = hd_sheet.as_mut() {
                    sheet.paste(&face, at.x, at.y);
                }
                if let Some(sheet) = classic_sheet.as_mut() {
                    let palette = sheet.palette.clone();
                    for y in 0..at.h {
                        for x in 0..at.w {
                            sheet.set(at.x + x, at.y + y, nearest(&palette, &allowed, face.pixel(x, y)));
                        }
                    }
                }
                placed += 1;
                // the player's colour: Warcraft I's own mask, or none where it has none
                match mask_frames.get(&format!("{name}_team")) {
                    Some(m) => {
                        let mask = match masks.frame(&format!("{our_set}_{}_team", card.w1_portrait)) {
                            Ok(mask) => fitted(&mask, m.w, m.h),
                            Err(_) => {
                                let mut black = Rgba::new(m.w, m.h);
                                black.data.as_chunks_mut::<4>().0.iter_mut().for_each(|p| p[3] = 255);
                                black
                            }
                        };
                        mask_sheet.paste(&mask, m.x, m.y);
                        masked += 1;
                    }
                    None => {
                        if !no_mask_place.contains(&card.name) {
                            no_mask_place.push(card.name);
                        }
                    }
                }
            }
        }
        if let Some(sheet) = hd_sheet {
            sheet.write_png_fast(&to("Portrait-face.png"))?;
        }
        if let Some(sheet) = classic_sheet {
            sheet.write_png(&to("Portrait-face.png"))?;
        }
        mask_sheet.write_gray_png(&to("Portrait-mask.png"))?;
        println!("  {kind:<8} {placed} pictures and {masked} masks put into copies of Warcraft II's Portrait-face and Portrait-mask");
    }
    if !no_mask_place.is_empty() {
        println!("  no place for a player's-colour mask in Warcraft II's sheet (the picture keeps its own colours): {}", no_mask_place.join(", "));
    }
    Ok(())
}
