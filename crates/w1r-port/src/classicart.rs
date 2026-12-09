//! Warcraft I's classic pictures as Warcraft II classic sprites.
//!
//! Warcraft I's classic sprite holds every frame's pixels as they are, one byte a pixel, row
//! after row, entry 0 see-through. A byte is an entry of the level's palette: entries 0-127
//! come from the terrain's file (`data/art/game/forest.ppl`, `swamp.ppl`), 128-255 from the
//! side's (`h_game.ppl`, `o_game.ppl`); three bytes a colour, 6 bits a channel. The player's
//! colour is entries 176-183 (red) on the Orc side's pictures and 200-207 (blue) on the Human
//! side's, eight shades each, dark to light. (A picture of one side may use a few of the
//! other's entries as plain colours: the Raider has two of the blues.)
//!
//! Warcraft II's palette (`Art/bgs/<Folder>/<file>.ppl`, 256 colours of the same make) keeps
//! entries 16-95 for the terrain, and of the rest: 208-211 are the player's colour (four
//! shades, light to dark), 205-207 and 240-244 are rotated by the game, and a few differ from
//! tileset to tileset. A picture brought over is given, pixel by pixel, the nearest of the
//! entries from 96 to 239 that all four tilesets hold alike and the game leaves still; a pixel
//! in Warcraft I's player colour gets the shade of Warcraft II's player colour nearest in
//! strength, so the building wears its owner's colour as the game's own do.
//!
//! A Warcraft I cell is 16 classic pixels and a Warcraft II one 32, so every pixel is doubled.
//! Warcraft I draws its buildings past their ground (its canvas is half a cell larger on every
//! side); Warcraft II's classic canvas has to be the ground itself (see `grp.rs`), so a
//! building that reaches past its ground is drawn smaller, all its frames alike, until it fits.
//! A unit keeps the canvas of the Warcraft II unit whose place it takes and is never shrunk:
//! the few frames that reach past that canvas (a lance's tip) are cut at its edge.
//! A shot or a hit is placed by the middle of its canvas (see `grp.rs`), so it gets Warcraft
//! I's own canvas doubled: nothing of it is cut and nothing shrunk.

use crate::grp::{Frame, Grp};
use std::path::Path;

type AnyError = Box<dyn std::error::Error>;

/// Warcraft I's player colour on a side's pictures: the Orcs' red, the Humans' blue.
const W1_RED: std::ops::RangeInclusive<usize> = 176..=183;
const W1_BLUE: std::ops::RangeInclusive<usize> = 200..=207;
/// Warcraft II's player colour.
const W2_PLAYER: std::ops::RangeInclusive<usize> = 208..=211;
/// The entries of Warcraft II's palette a unit's picture may be given, before the ones that
/// differ between tilesets are taken out: past the terrain's, short of the ones the screen uses.
const W2_UNIT: std::ops::RangeInclusive<usize> = 96..=239;
/// Entries in that span the game rotates in one tileset or another.
const W2_ROTATED: std::ops::RangeInclusive<usize> = 205..=207;
/// Warcraft II's four palettes: folder and file under `Art/bgs`.
const W2_PALETTES: [(&str, &str); 4] = [("Forest", "forest"), ("Iceland", "iceland"), ("Swamp", "swamp"), ("XSwamp", "xswamp")];

type Palette = Vec<[u8; 3]>;

fn palette(bytes: &[u8], colours: usize, what: &str) -> Result<Palette, AnyError> {
    if bytes.len() != colours * 3 {
        return Err(format!("{what}: {} bytes, where a palette of {colours} colours is {}", bytes.len(), colours * 3).into());
    }
    Ok(bytes.as_chunks::<3>().0.to_vec())
}

/// For every entry of a Warcraft I palette, the Warcraft II entry its pixels are given.
pub struct Colours {
    plain: [u8; 256],
    player: [u8; 256],
}

impl Colours {
    /// `w1_terrain` is `forest` or `swamp`, `side` is `human` or `orc` (anything else has no
    /// player's colour: the Gold Mine).
    pub fn read(root: &Path, w2_data: &Path, w1_terrain: &str, side: &str) -> Result<Colours, AnyError> {
        let game = root.join("data").join("art").join("game");
        let file = |name: &str| -> Result<Palette, AnyError> {
            let path = game.join(format!("{name}.ppl"));
            palette(&std::fs::read(&path).map_err(|e| format!("{}: {e}", path.display()))?, 128, &path.display().to_string())
        };
        let mut w1 = file(w1_terrain)?;
        w1.extend(file(if side == "orc" { "o_game" } else { "h_game" })?);
        let mut w2 = Vec::new();
        for (folder, name) in W2_PALETTES {
            let path = w2_data.join("Art").join("bgs").join(folder).join(format!("{name}.ppl"));
            w2.push(palette(&std::fs::read(&path).map_err(|e| format!("{}: {e}", path.display()))?, 256, &path.display().to_string())?);
        }
        Colours::of(&w1, &w2, match side {
            "human" => Some(W1_BLUE),
            "orc" => Some(W1_RED),
            _ => None,
        })
    }

    /// From Warcraft I's 256 colours and Warcraft II's palettes (the first is the one measured
    /// against; the others only say which entries are the same everywhere), and the entries
    /// that are the player's colour in these pictures.
    fn of(w1: &Palette, w2: &[Palette], players: Option<std::ops::RangeInclusive<usize>>) -> Result<Colours, AnyError> {
        let first = w2.first().ok_or("no Warcraft II palette")?;
        let still: Vec<usize> = W2_UNIT.filter(|i| !W2_ROTATED.contains(i) && !W2_PLAYER.contains(i) && w2.iter().all(|p| p[*i] == first[*i])).collect();
        if still.len() < 64 {
            return Err(format!("only {} of Warcraft II's unit colours are the same in all its palettes, too few to draw with", still.len()).into());
        }
        let apart = |a: [u8; 3], b: [u8; 3]| -> i32 { (0..3).map(|c| (a[c] as i32 - b[c] as i32).pow(2)).sum() };
        let strength = |c: [u8; 3]| c[0].max(c[1]).max(c[2]) as i32;
        let (mut plain, mut player) = ([0u8; 256], [0u8; 256]);
        for (i, &colour) in w1.iter().enumerate().take(256) {
            // the first of the nearest, so the same colour always gets the same entry
            plain[i] = still.iter().copied().min_by_key(|&e| apart(first[e], colour)).unwrap_or(0) as u8;
            player[i] = match players.as_ref().is_some_and(|r| r.contains(&i)) {
                true => W2_PLAYER.min_by_key(|&e| (strength(first[e]) - strength(colour)).abs()).unwrap_or(0) as u8,
                false => plain[i],
            };
        }
        Ok(Colours { plain, player })
    }

    /// The Warcraft II entry for a Warcraft I one. `players` says whether this picture's player
    /// colours follow the owner (Warcraft I Remastered marks the pictures that do with a mask).
    pub fn entry(&self, w1: u8, players: bool) -> u8 {
        if players {
            self.player[w1 as usize]
        } else {
            self.plain[w1 as usize]
        }
    }
}

/// One frame of a Warcraft I classic sprite, as its file holds it.
pub struct OldPicture {
    pub canvas: (usize, usize),
    pub at: (usize, usize),
    pub size: (usize, usize),
    /// Row after row; 0 is see-through.
    pub pixels: Vec<u8>,
}

impl OldPicture {
    /// Frames of the sprite `sprite` (its path under the game's folder, without `.grp`), in the
    /// order asked for.
    pub fn read(root: &Path, sprite: &str, frames: impl IntoIterator<Item = usize>) -> Result<Vec<OldPicture>, AnyError> {
        let path = root.join(format!("{sprite}.grp"));
        let bytes = std::fs::read(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        frames.into_iter().map(|index| Self::of(&bytes, index).map_err(|e| format!("{}: {e}", path.display()).into())).collect()
    }

    fn of(bytes: &[u8], index: usize) -> Result<OldPicture, AnyError> {
        if bytes.len() < 4 {
            return Err("the sprite file is too short".into());
        }
        let head = bytes.get(4 + index * 8..12 + index * 8).ok_or_else(|| format!("no frame {index}"))?;
        if index >= u16::from_le_bytes([bytes[0], bytes[1]]) as usize {
            return Err(format!("no frame {index}").into());
        }
        let (at, size) = ((head[0] as usize, head[1] as usize), (head[2] as usize, head[3] as usize));
        let data = u32::from_le_bytes([head[4], head[5], head[6], head[7]]) as usize;
        let pixels = bytes.get(data..data + size.0 * size.1).ok_or_else(|| format!("frame {index} ends early"))?.to_vec();
        Ok(OldPicture { canvas: (bytes[2] as usize, bytes[3] as usize), at, size, pixels })
    }

    /// How far the picture reaches from the middle of its canvas, across or down.
    fn reach(&self) -> f64 {
        let side = |at: usize, length: usize, canvas: usize| {
            let near = at as f64 - canvas as f64 / 2.0;
            near.abs().max((near + length as f64).abs())
        };
        side(self.at.0, self.size.0, self.canvas.0).max(side(self.at.1, self.size.1, self.canvas.1))
    }
}

/// A building's Warcraft II classic sprite from Warcraft I's pictures, one frame for each, on a
/// square canvas of `cells` cells with the middle of the old canvas on its middle; and the
/// part of full size (two pixels for one) it is drawn at, 1 when nothing had to shrink.
/// `players` says, picture by picture, whether its player colours follow the owner.
pub fn building(pictures: &[OldPicture], cells: usize, colours: &Colours, players: &[bool]) -> (Grp, f64) {
    let canvas = cells * 32;
    let furthest = pictures.iter().map(OldPicture::reach).fold(0.0, f64::max);
    let room = canvas as f64 / 2.0;
    let per_old_pixel = if furthest * 2.0 <= room { 2.0 } else { room / furthest };
    (sprite(pictures, canvas, per_old_pixel, colours, players), per_old_pixel / 2.0)
}

/// A unit's Warcraft II classic sprite from Warcraft I's pictures, one frame for each, every
/// pixel doubled, on the square canvas of the Warcraft II unit whose place it takes; and how
/// many frames reached past that canvas and were cut at its edge.
pub fn unit(pictures: &[OldPicture], canvas: usize, colours: &Colours, players: &[bool]) -> (Grp, usize) {
    let cut = pictures.iter().filter(|p| p.reach() * 2.0 > canvas as f64 / 2.0).count();
    (sprite(pictures, canvas, 2.0, colours, players), cut)
}

/// A shot's or a hit's Warcraft II classic sprite from Warcraft I's pictures, one frame for
/// each, every pixel doubled, on Warcraft I's own canvas doubled (which must be square and the
/// same for every picture).
pub fn shot(pictures: &[OldPicture], colours: &Colours) -> Result<Grp, AnyError> {
    let canvas = pictures.first().ok_or("a shot with no picture")?.canvas;
    if canvas.0 != canvas.1 || pictures.iter().any(|p| p.canvas != canvas) {
        return Err(format!("a shot's pictures are not all on one square canvas ({} x {})", canvas.0, canvas.1).into());
    }
    Ok(sprite(pictures, canvas.0 * 2, 2.0, colours, &[]))
}

fn sprite(pictures: &[OldPicture], canvas: usize, per_old_pixel: f64, colours: &Colours, players: &[bool]) -> Grp {
    let room = canvas as f64 / 2.0;
    let frames = pictures
        .iter()
        .zip(players.iter().chain(std::iter::repeat(&false)))
        .map(|(old, &players)| {
            // each new pixel takes the old one its middle falls on
            let from = |new: usize, old_canvas: usize| ((new as f64 + 0.5 - room) / per_old_pixel + old_canvas as f64 / 2.0).floor() as i64;
            let whole: Vec<Option<u8>> = (0..canvas)
                .flat_map(|y| (0..canvas).map(move |x| (x, y)))
                .map(|(x, y)| {
                    let (ox, oy) = (from(x, old.canvas.0) - old.at.0 as i64, from(y, old.canvas.1) - old.at.1 as i64);
                    let inside = ox >= 0 && oy >= 0 && (ox as usize) < old.size.0 && (oy as usize) < old.size.1;
                    inside.then(|| old.pixels[oy as usize * old.size.0 + ox as usize]).filter(|&p| p != 0).map(|p| colours.entry(p, players))
                })
                .collect();
            Frame::of_canvas(&whole, (canvas, canvas))
        })
        .collect();
    Grp { canvas: (canvas, canvas), frames }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Warcraft II palettes for the tests: grey steps on the unit entries, the player's four
    /// reds, and a second palette that differs at one entry.
    fn palettes() -> (Palette, Vec<Palette>) {
        let mut w2: Palette = (0..256).map(|i| [(i % 64) as u8; 3]).collect();
        for (i, red) in [(208, 41), (209, 31), (210, 23), (211, 17)] {
            w2[i] = [red, 0, 0];
        }
        // an exact red and an exact blue among the unit colours
        w2[160] = [20, 0, 0];
        w2[180] = [0, 2, 9];
        let mut other = w2.clone();
        other[100] = [63, 0, 63];
        let mut w1: Palette = vec![[0, 0, 0]; 256];
        w1[5] = [36, 36, 36]; // grey: entry 100 is it exactly in the first palette, 164 and 228 too
        w1[6] = [20, 0, 0];
        w1[176] = [14, 0, 0];
        w1[178] = [23, 0, 0];
        w1[183] = [51, 0, 0];
        w1[200] = [0, 2, 9];
        w1[205] = [6, 10, 45];
        (w1, vec![w2, other])
    }

    #[test]
    fn a_colour_gets_the_nearest_entry_that_is_safe_to_draw_with() {
        let (w1, w2) = palettes();
        let colours = Colours::of(&w1, &w2, Some(W1_RED)).unwrap();
        // entry 100 holds the grey but differs in the other palette: the next that holds it
        assert_eq!(colours.entry(5, false), 164);
        assert_eq!(colours.entry(6, false), 160);
        // a player's red drawn as a plain colour stays off the player's entries
        assert!(!W2_PLAYER.contains(&(colours.entry(183, false) as usize)));
        // the other side's colour is a plain colour here, with the player or without
        assert_eq!((colours.entry(200, false), colours.entry(200, true)), (180, 180));
        // nothing is ever given a terrain entry, a rotated one or one past the unit colours
        for i in 0..=255u8 {
            for players in [false, true] {
                let e = colours.entry(i, players) as usize;
                assert!(W2_UNIT.contains(&e) && !W2_ROTATED.contains(&e), "entry {i} became {e}");
            }
        }
    }

    #[test]
    fn a_player_colour_gets_the_players_shade_nearest_in_strength() {
        let (w1, w2) = palettes();
        let colours = Colours::of(&w1, &w2, Some(W1_RED)).unwrap();
        // red, dark to light
        assert_eq!([176, 178, 183].map(|i| colours.entry(i, true)), [211, 210, 208]);
        // on the Human side's pictures it is the blue, by its strongest channel
        let human = Colours::of(&w1, &w2, Some(W1_BLUE)).unwrap();
        assert_eq!([200, 205].map(|i| human.entry(i, true)), [211, 208]);
        assert!(!W2_PLAYER.contains(&(human.entry(183, true) as usize)));
        // other colours are as they are without the player, and a picture with no side has none
        assert_eq!(colours.entry(5, true), colours.entry(5, false));
        let neither = Colours::of(&w1, &w2, None).unwrap();
        assert!((0..=255u8).all(|i| neither.entry(i, true) == neither.entry(i, false)));
    }

    fn straight() -> Colours {
        let table: [u8; 256] = std::array::from_fn(|i| i as u8);
        Colours { plain: table, player: table }
    }

    #[test]
    fn a_picture_that_fits_its_ground_is_doubled() {
        // a 2-cell building's canvas (48), a picture of 2 x 1 at the ground's top-left corner
        let bytes = [1, 0, 48, 48, 8, 8, 2, 1, 12, 0, 0, 0, 7, 9];
        let old = OldPicture::of(&bytes, 0).unwrap();
        assert_eq!((old.canvas, old.at, old.size, &old.pixels), ((48, 48), (8, 8), (2, 1), &vec![7, 9]));
        let (grp, part) = building(&[old], 2, &straight(), &[false]);
        assert_eq!((grp.canvas, part), ((64, 64), 1.0));
        let f = &grp.frames[0];
        assert_eq!((f.at, f.size), ((0, 0), (4, 2)));
        assert_eq!(f.pixels, [7, 7, 9, 9, 7, 7, 9, 9].map(Some).to_vec());
        assert!(OldPicture::of(&bytes, 1).is_err());
        assert!(OldPicture::of(&bytes[..13], 0).is_err());
    }

    #[test]
    fn a_picture_that_reaches_past_its_ground_is_drawn_smaller_and_whole() {
        // 40 wide on the 48 canvas (4 past the ground on either side), one row at the middle
        let mut bytes = vec![1, 0, 48, 48, 4, 24, 40, 1, 12, 0, 0, 0];
        bytes.extend((1..=40).map(|i| i as u8));
        let (grp, part) = building(&[OldPicture::of(&bytes, 0).unwrap()], 2, &straight(), &[false]);
        assert_eq!(part, 0.8);
        let f = &grp.frames[0];
        // the whole width of the ground, from the picture's first pixel to its last
        assert_eq!((f.at.0, f.size.0), (0, 64));
        assert_eq!((f.pixels[0], f.pixels[63]), (Some(1), Some(40)));
        // see-through pixels of the old picture stay see-through
        let hole = [1, 0, 48, 48, 8, 8, 2, 1, 12, 0, 0, 0, 0, 9];
        let (grp, _) = building(&[OldPicture::of(&hole, 0).unwrap()], 2, &straight(), &[false]);
        assert_eq!((grp.frames[0].at, grp.frames[0].size), ((2, 0), (2, 2)));
    }

    #[test]
    fn a_shot_is_doubled_on_its_own_canvas_doubled() {
        // a 4 x 4 canvas with one pixel at (3, 0): on 8 x 8 it is the block at (6, 0)
        let old = |canvas| OldPicture { canvas, at: (3, 0), size: (1, 1), pixels: vec![5] };
        let grp = shot(&[old((4, 4)), old((4, 4))], &straight()).unwrap();
        assert_eq!((grp.canvas, grp.frames.len()), ((8, 8), 2));
        assert_eq!((grp.frames[1].at, grp.frames[1].size, &grp.frames[1].pixels), ((6, 0), (2, 2), &vec![Some(5); 4]));
        // pictures on canvases that differ, or on one that is not square, are refused
        assert!(shot(&[old((4, 4)), old((6, 6))], &straight()).is_err());
        assert!(shot(&[old((4, 6))], &straight()).is_err());
        assert!(shot(&[], &straight()).is_err());
    }

    #[test]
    fn a_unit_is_doubled_on_its_canvas_and_cut_where_it_reaches_past() {
        // a 32 canvas: one frame of 2 x 2 at the middle, one row 30 wide (15 either side)
        let mut bytes = vec![2, 0, 32, 32, 15, 15, 2, 2, 20, 0, 0, 0, 1, 16, 30, 1, 24, 0, 0, 0];
        bytes.extend([1, 2, 3, 4]);
        bytes.extend((1..=30).map(|i| i as u8));
        let old = [OldPicture::of(&bytes, 0).unwrap(), OldPicture::of(&bytes, 1).unwrap()];
        // a canvas of 72 holds both: the row is 60 wide there
        let (grp, cut) = unit(&old, 72, &straight(), &[false, false]);
        assert_eq!((grp.canvas, cut), ((72, 72), 0));
        assert_eq!((grp.frames[0].at, grp.frames[0].size), ((34, 34), (4, 4)));
        assert_eq!(grp.frames[0].pixels[..4], [1, 1, 2, 2].map(Some));
        assert_eq!((grp.frames[1].at, grp.frames[1].size), ((6, 36), (60, 2)));
        // a canvas of 56 does not: 2 old pixels are lost on either side, and it says so
        let (grp, cut) = unit(&old, 56, &straight(), &[false, false]);
        assert_eq!(cut, 1);
        assert_eq!((grp.frames[1].at.0, grp.frames[1].size.0), (0, 56));
        assert_eq!((grp.frames[1].pixels[0], grp.frames[1].pixels[55]), (Some(2), Some(29)));
    }
}
