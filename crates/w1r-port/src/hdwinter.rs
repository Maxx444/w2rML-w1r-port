//! The winter look for the HD tiles: `w1_formats::winter`'s rules in full colour.
//!
//! Warcraft I Remastered's HD forest tiles keep their shapes; grass, water, trees and walls take
//! the colours of the player's own Warcraft II Remastered HD winter tiles, by rank of lightness
//! as in the classic files. What is none of these (dirt, roads, bridges, stones) stays as it is:
//! an HD picture has no palette to fit into.

use crate::atlas::{Atlas, Rgba};
use w1_formats::winter::{is_green, is_water, lightness_bin, lum, Ramp, Spread, Stock, PLAIN, SHORE, STOCK_ICE, STOCK_SNOW_PLAIN, STOCK_TREES, STOCK_WALL, STOCK_WATER, TREE, WALL};

type AnyError = Box<dyn std::error::Error>;

/// Pixels this see-through or more are a tile's soft edge: they are painted but not measured.
const SOLID: u8 = 200;

pub struct HdClimate {
    grass: Spread,
    water: Spread,
    tree: Spread,
    wall: Spread,
    snow_ramp: Ramp<[u8; 3]>,
    water_ramp: Ramp<[u8; 3]>,
    ice_ramp: Ramp<[u8; 3]>,
    tree_ramp: Ramp<[u8; 3]>,
    wall_ramp: Ramp<[u8; 3]>,
    /// The colours plain grass is made of, coarsely (four bits a channel): in a tree's tile a
    /// pixel of one of these is the ground under the trees.
    grass_colours: Vec<bool>,
}

fn coarse(c: [u8; 3]) -> usize {
    (c[0] as usize >> 4) << 8 | (c[1] as usize >> 4) << 4 | c[2] as usize >> 4
}

/// On a tile with water, what is neither water nor grass and at least this light is the shore's
/// rim, which freezes.
const SHORE_ICE_FROM: f64 = 70.0;

/// What a pixel of a forest tile is a picture of.
enum Material {
    Water,
    Grass,
    Tree,
    Wall,
    Ice,
    Other,
}

/// In a tree's or a wall's tile a green that plain grass is not made of belongs to the tree or
/// the wall: the HD walls have pale green tops, which would otherwise melt into the snow.
fn material(c: [u8; 3], kind: u8, grass_colours: &[bool]) -> Material {
    if is_water(c) {
        Material::Water
    } else if is_green(c) {
        match kind {
            TREE if !grass_colours[coarse(c)] => Material::Tree,
            WALL if !grass_colours[coarse(c)] => Material::Wall,
            _ => Material::Grass,
        }
    } else if kind == WALL {
        Material::Wall
    } else if kind == SHORE && lum(c).round() > SHORE_ICE_FROM {
        Material::Ice
    } else {
        Material::Other
    }
}

/// One colour for each lightness a picture's pixels have (their average), as often as it occurs.
#[derive(Clone)]
struct Tones {
    sum: [[f64; 3]; 256],
    count: [f64; 256],
}

impl Tones {
    fn new() -> Tones {
        Tones { sum: [[0.0; 3]; 256], count: [0.0; 256] }
    }

    fn add(&mut self, c: [u8; 3]) {
        let bin = lightness_bin(c);
        (0..3).for_each(|i| self.sum[bin][i] += c[i] as f64);
        self.count[bin] += 1.0;
    }

    fn ramp(&self) -> Ramp<[u8; 3]> {
        Ramp::new(
            (0..256)
                .filter(|l| self.count[*l] > 0.0)
                .map(|l| (l as f64, std::array::from_fn(|i| (self.sum[l][i] / self.count[l]).round() as u8), self.count[l]))
                .collect(),
        )
    }
}

impl HdClimate {
    /// `forest`: every HD forest tile at the size it will be written, with its kind
    /// (`winter::PLAIN` ...), whether it is plain open ground, and how often maps use it.
    /// `stock_hd` is Warcraft II Remastered's own HD winter sheet (frame `<file>_<n>` is megatile
    /// `n + 16`), `stock` its classic files, which say which megatile a map tile number is.
    pub fn new(forest: &[(&Rgba, u8, bool, usize)], stock_hd: &Atlas, stock_file: &str, stock: &Stock) -> Result<HdClimate, AnyError> {
        fn solid(frame: &Rgba) -> impl Iterator<Item = [u8; 3]> + '_ {
            frame.data.as_chunks::<4>().0.iter().filter(|p| p[3] >= SOLID).map(|p| [p[0], p[1], p[2]])
        }
        // First what plain grass is made of: the tiles of open ground that are green all over.
        let mut plain_grass = vec![0f64; 4096];
        for &(frame, _, plain_ground, uses) in forest {
            if plain_ground && solid(frame).filter(|c| !is_green(*c)).count() * 50 < frame.width * frame.height {
                solid(frame).for_each(|c| plain_grass[coarse(c)] += uses.max(1) as f64);
            }
        }
        let grass_total: f64 = plain_grass.iter().sum();
        let grass_colours: Vec<bool> = plain_grass.iter().map(|n| *n > grass_total * 0.002).collect();

        // Then how light each material's pixels are, as `colour` tells the materials apart.
        let (mut grass, mut water, mut tree, mut wall) = ([0f64; 256], [0f64; 256], [0f64; 256], [0f64; 256]);
        for &(frame, kind, _, uses) in forest {
            let weight = uses.max(1) as f64;
            for c in solid(frame) {
                match material(c, kind, &grass_colours) {
                    Material::Water => water[lightness_bin(c)] += weight,
                    Material::Grass => grass[lightness_bin(c)] += weight,
                    Material::Tree => tree[lightness_bin(c)] += weight,
                    Material::Wall => wall[lightness_bin(c)] += weight,
                    Material::Ice | Material::Other => {}
                }
            }
        }

        let tones = |tiles: &[u16], keep: &dyn Fn([u8; 3]) -> bool| -> Result<Ramp<[u8; 3]>, AnyError> {
            let mut t = Tones::new();
            for &tile in tiles {
                let mega = stock.megatile_of(tile);
                if mega < 16 {
                    continue;
                }
                let frame = stock_hd.frame(&format!("{stock_file}_{}", mega - 16))?;
                frame.data.as_chunks::<4>().0.iter().filter(|p| p[3] >= SOLID).map(|p| [p[0], p[1], p[2]]).filter(|c| keep(*c)).for_each(|c| t.add(c));
            }
            let ramp = t.ramp();
            if ramp.is_empty() {
                return Err("Warcraft II's HD winter sheet has none of the pieces the winter look takes its colours from: is it the game's own?".into());
            }
            Ok(ramp)
        };
        let any = |_: [u8; 3]| true;
        Ok(HdClimate {
            grass: Spread::new(&grass),
            water: Spread::new(&water),
            tree: Spread::new(&tree),
            wall: Spread::new(&wall),
            snow_ramp: tones(STOCK_SNOW_PLAIN, &any)?,
            water_ramp: tones(STOCK_WATER, &any)?,
            ice_ramp: tones(STOCK_ICE, &any)?,
            tree_ramp: tones(STOCK_TREES, &any)?,
            wall_ramp: tones(STOCK_WALL, &any)?,
            grass_colours,
        })
    }

    /// What one pixel of a tile of `kind` becomes.
    pub fn colour(&self, c: [u8; 3], kind: u8) -> [u8; 3] {
        let l = lum(c).round();
        match material(c, kind, &self.grass_colours) {
            Material::Water => self.water_ramp.at(self.water.of(l)),
            Material::Grass => self.snow_ramp.at(self.grass.of(l)),
            Material::Tree => self.tree_ramp.at(self.tree.of(l)),
            Material::Wall => self.wall_ramp.at(self.wall.of(l)),
            Material::Ice => self.ice_ramp.at(((l - SHORE_ICE_FROM) / 120.0).min(1.0)),
            Material::Other => c,
        }
    }

    /// Repaints a tile in place. How see-through a pixel is does not change.
    pub fn paint(&self, frame: &mut Rgba, kind: u8) {
        debug_assert!(kind == PLAIN || kind == SHORE || kind == TREE || kind == WALL);
        for p in frame.data.as_chunks_mut::<4>().0.iter_mut().filter(|p| p[3] > 0) {
            let c = self.colour([p[0], p[1], p[2]], kind);
            p[..3].copy_from_slice(&c);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_green_that_is_not_grass_belongs_to_the_tree_or_the_wall() {
        let grass = [40u8, 100, 30];
        let pale = [150u8, 190, 170];
        let mut grass_colours = vec![false; 4096];
        grass_colours[coarse(grass)] = true;
        let is = |c, kind| std::mem::discriminant(&material(c, kind, &grass_colours));
        let d = |m: Material| std::mem::discriminant(&m);
        assert_eq!(is(grass, PLAIN), d(Material::Grass));
        assert_eq!(is(pale, PLAIN), d(Material::Grass));
        assert_eq!(is(grass, TREE), d(Material::Grass));
        assert_eq!(is(pale, TREE), d(Material::Tree));
        assert_eq!(is(grass, WALL), d(Material::Grass));
        assert_eq!(is(pale, WALL), d(Material::Wall));
        assert_eq!(is([120, 60, 40], WALL), d(Material::Wall));
    }

    #[test]
    fn only_a_shore_freezes_and_water_is_water_everywhere() {
        let none = vec![false; 4096];
        let is = |c, kind| std::mem::discriminant(&material(c, kind, &none));
        let d = |m: Material| std::mem::discriminant(&m);
        let (stone, dark, water) = ([150u8, 140, 130], [60u8, 40, 30], [30u8, 50, 160]);
        assert_eq!(is(stone, SHORE), d(Material::Ice));
        assert_eq!(is(dark, SHORE), d(Material::Other));
        assert_eq!(is(stone, PLAIN), d(Material::Other));
        for kind in [PLAIN, SHORE, TREE, WALL] {
            assert_eq!(is(water, kind), d(Material::Water));
        }
    }

    #[test]
    fn painting_keeps_how_see_through_a_pixel_is() {
        let tones = |c: [u8; 3]| Ramp::new(vec![(lum(c), c, 1.0)]);
        let flat = |l: usize| {
            let mut a = [0f64; 256];
            a[l] = 1.0;
            Spread::new(&a)
        };
        let look = HdClimate {
            grass: flat(80),
            water: flat(60),
            tree: flat(50),
            wall: flat(90),
            snow_ramp: tones([200, 200, 215]),
            water_ramp: tones([10, 60, 140]),
            ice_ramp: tones([120, 160, 200]),
            tree_ramp: tones([20, 80, 50]),
            wall_ramp: tones([70, 75, 85]),
            grass_colours: vec![false; 4096],
        };
        let mut frame = Rgba::new(3, 1);
        frame.set(0, 0, [40, 100, 30, 255]);
        frame.set(1, 0, [40, 100, 30, 77]);
        frame.set(2, 0, [40, 100, 30, 0]);
        look.paint(&mut frame, PLAIN);
        assert_eq!(frame.pixel(0, 0), [200, 200, 215, 255]);
        assert_eq!(frame.pixel(1, 0), [200, 200, 215, 77]);
        assert_eq!(frame.pixel(2, 0), [40, 100, 30, 0]);
    }
}
