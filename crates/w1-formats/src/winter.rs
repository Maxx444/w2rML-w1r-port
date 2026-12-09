//! A winter look for Warcraft I's forest, so that Warcraft II's Winter has something of Warcraft
//! I's to show. Warcraft I has no winter of its own.
//!
//! The forest's tiles keep their shapes exactly; every pixel takes a colour of the player's own
//! Warcraft II winter palette, which stays as the game ships it. What a pixel becomes goes by
//! what it is:
//!
//! - grass becomes the snow of the game's snow pieces, as light or dark as the grass was among
//!   the forest's grass;
//! - water becomes the winter water (its palette entries are the ones the game animates);
//! - the green of the trees becomes the game's snowy pines;
//! - the stone of the walls becomes the game's winter wall;
//! - the light rim of a shore becomes ice;
//! - everything else (dirt, roads, bridges, stones) takes the nearest colour that does not move.
//!
//! "As light as it was" is measured by rank: a pixel lighter than 80% of the forest's grass gets a
//! snow colour lighter than 80% of the game's snow. So the forest's shading carries over and the
//! snow has the game's own range of colours.
//!
//! The same rules are used for the HD tiles (`w1r-port`'s `hdwinter`), in full colour.
//!
//! Since 2026-12-07 the same is done for Warcraft II's Wasteland (`Climate`), which Warcraft I
//! has no outdoor counterpart of either: the forest in the wasteland's colours.

use crate::tileset::{Tileset, MINI};
use crate::tiletables::TileRole;
use crate::w2tileset::{TileClass, FIRST_COLOUR, GROUP_BYTES, LAST_COLOUR, W2_LOOPS};
use crate::{Error, Result};

/// The Warcraft II tileset a look takes its colours from. Warcraft II numbers the pieces of its
/// tilesets alike, so the wasteland's are found where the winter's are: its dark water, the dark
/// mud of its coast (where the winter has ice), its cracked orange ground (snow), its olive trees
/// and its wall. Since 2026-12-07 (Maxx444: a made-up wasteland, like the winter).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Climate {
    Winter,
    Wasteland,
}

impl Climate {
    /// The name the tool's commands and built folders use.
    pub fn name(self) -> &'static str {
        match self {
            Climate::Winter => "winter",
            Climate::Wasteland => "wasteland",
        }
    }

    pub fn named(name: &str) -> Option<Climate> {
        [Climate::Winter, Climate::Wasteland].into_iter().find(|c| c.name() == name)
    }

    /// Which of `W2_LOOPS` the tileset rotates.
    fn loops(self) -> usize {
        match self {
            Climate::Winter => 1,
            Climate::Wasteland => 2,
        }
    }

    /// What the grass, the shore's rim and the trees become, for the tool's report.
    pub fn becomes(self) -> [&'static str; 3] {
        match self {
            Climate::Winter => ["snow", "ice", "pines"],
            Climate::Wasteland => ["cracked ground", "mud", "trees"],
        }
    }
}

/// What kind of tile a pixel sits in, which decides how some colours are read.
pub const PLAIN: u8 = 0;
/// A terrain tile with water in it: its light pixels are a shore's rim.
pub const SHORE: u8 = 1;
pub const TREE: u8 = 2;
pub const WALL: u8 = 3;

/// The forest's bridge tiles. Some touch water; their light wood is not a shore's rim.
pub const FOREST_BRIDGES: std::ops::RangeInclusive<usize> = 257..=302;

/// Warcraft II's own winter pieces the colours are taken from, as map tile numbers: its plain
/// water (light and dark), ice, snow, forest and Human wall.
pub const STOCK_WATER: &[u16] = &[0x10, 0x11, 0x12, 0x13, 0x20, 0x21, 0x22, 0x23];
pub const STOCK_ICE: &[u16] = &[0x30, 0x31, 0x32, 0x40, 0x41, 0x42];
pub const STOCK_SNOW_PLAIN: &[u16] = &[0x50, 0x51, 0x52, 0x60, 0x61, 0x62];
pub const STOCK_TREES: &[u16] = &[0x70, 0x71, 0x72];
pub const STOCK_WALL: &[u16] = &[0x90, 0x92, 0x94];

pub fn lum(c: [u8; 3]) -> f64 {
    0.3 * c[0] as f64 + 0.59 * c[1] as f64 + 0.11 * c[2] as f64
}

/// The forest's water is the only thing in it that is clearly blue.
pub fn is_water(c: [u8; 3]) -> bool {
    c[2] as i32 > c[0] as i32 + 30 && c[2] as i32 > c[1] as i32 + 20
}

pub fn is_green(c: [u8; 3]) -> bool {
    c[1] as i32 > c[0] as i32 + 6 && c[1] > c[2]
}

/// Values in order of lightness, each with the share of the whole that lies at or below it.
pub struct Ramp<T> {
    values: Vec<T>,
    upto: Vec<f64>,
}

impl<T: Copy> Ramp<T> {
    /// `items`: lightness, value, how often it occurs.
    pub fn new(mut items: Vec<(f64, T, f64)>) -> Ramp<T> {
        items.retain(|i| i.2 > 0.0);
        items.sort_by(|a, b| a.0.total_cmp(&b.0));
        let total: f64 = items.iter().map(|i| i.2).sum();
        let mut run = 0.0;
        let upto = items
            .iter()
            .map(|i| {
                run += i.2;
                run / total
            })
            .collect();
        Ramp { values: items.iter().map(|i| i.1).collect(), upto }
    }

    pub fn is_empty(&self) -> bool {
        self.values.is_empty()
    }

    /// The value at rank `p` (0 the darkest, 1 the lightest).
    pub fn at(&self, p: f64) -> T {
        let i = self.upto.partition_point(|u| *u < p);
        self.values[i.min(self.values.len() - 1)]
    }
}

/// How light the pixels of one kind are: for a lightness, the share of them that is darker.
pub struct Spread {
    rank: [Option<f64>; 256],
}

impl Spread {
    /// `counts`: how many pixels have each lightness, rounded to a whole number.
    pub fn new(counts: &[f64; 256]) -> Spread {
        let total: f64 = counts.iter().sum();
        let mut rank = [None; 256];
        let mut run = 0.0;
        for (l, n) in counts.iter().enumerate() {
            if *n > 0.0 {
                rank[l] = Some((run + n / 2.0) / total);
                run += n;
            }
        }
        Spread { rank }
    }

    /// The rank of lightness `l`; where no pixel has it, that of the nearest lightness one has.
    pub fn of(&self, l: f64) -> f64 {
        let at = (l.round() as usize).min(255);
        (0..256)
            .find_map(|d| {
                let below = at.checked_sub(d).and_then(|i| self.rank[i]);
                below.or_else(|| self.rank.get(at + d).copied().flatten())
            })
            .unwrap_or(0.5)
    }
}

pub fn lightness_bin(c: [u8; 3]) -> usize {
    (lum(c).round() as usize).min(255)
}

/// One of Warcraft II's own tilesets, as its four classic files.
pub struct Stock<'a> {
    pub vr4: &'a [u8],
    pub vx4: &'a [u8],
    pub cv4: &'a [u8],
    pub ppl: &'a [u8],
}

impl Stock<'_> {
    pub fn megatiles(&self) -> usize {
        self.vx4.len() / 32
    }

    /// The megatile a map tile number leads to; 0 where the tileset has none.
    pub fn megatile_of(&self, tile: u16) -> usize {
        let at = (tile as usize / 16) * GROUP_BYTES + (tile as usize % 16) * 2;
        self.cv4.get(at..at + 2).map_or(0, |b| u16::from_le_bytes([b[0], b[1]]) as usize)
    }

    pub fn colour(&self, index: usize) -> [u8; 3] {
        std::array::from_fn(|i| self.ppl[index * 3 + i].min(63) * 4)
    }

    /// How often each palette entry occurs in the megatiles of these map tile numbers.
    pub fn entries_of(&self, tiles: &[u16]) -> [f64; 256] {
        let mut counts = [0f64; 256];
        for &tile in tiles {
            let mega = self.megatile_of(tile);
            if mega == 0 || mega >= self.megatiles() {
                continue;
            }
            for cell in 0..16 {
                let v = u16::from_le_bytes([self.vx4[mega * 32 + cell * 2], self.vx4[mega * 32 + cell * 2 + 1]]) as usize;
                if let Some(mini) = self.vr4.get((v >> 2) * 64..(v >> 2) * 64 + 64) {
                    mini.iter().for_each(|i| counts[*i as usize] += 1.0);
                }
            }
        }
        counts
    }

    fn ramp(&self, tiles: &[u16], keep: impl Fn(usize) -> bool) -> Ramp<u8> {
        let counts = self.entries_of(tiles);
        Ramp::new((0..256).filter(|i| keep(*i)).map(|i| (lum(self.colour(i)), i as u8, counts[i])).collect())
    }
}

/// The winter look for the classic files: which winter palette entry each of the forest's
/// palette entries becomes, by the kind of tile it sits in.
#[derive(Clone)]
pub struct ClimateLook {
    pub climate: Climate,
    /// `maps[kind][forest entry]` = winter entry; `kind` is `PLAIN`, `SHORE`, `TREE` or `WALL`.
    pub maps: [[u8; 256]; 4],
    /// The kind of each of the forest's tiles, and the kind each of its mini tiles is drawn as.
    pub tile_kind: Vec<u8>,
    pub mini_kind: Vec<u8>,
}

/// The kind a mini tile is drawn as, from the kinds of the tiles that use it: a tree's only if
/// nothing but trees uses it (a piece of grass shared with a forest's edge stays grass), else a
/// wall's before a shore's before plain.
pub fn kind_of_mini(users: &[u8]) -> u8 {
    if !users.is_empty() && users.iter().all(|k| *k == TREE) {
        return TREE;
    }
    users.iter().copied().filter(|k| *k != TREE).max_by_key(|k| [0, 1, 0, 2][*k as usize]).unwrap_or(PLAIN)
}

impl ClimateLook {
    /// `uses[t]`: how many map cells hold tile `t` (the weight its pixels get when the forest's
    /// colours are ranked). `stock` is the player's own Warcraft II tileset of that climate.
    pub fn new(w1: &Tileset, roles: &[TileRole], classes: &[TileClass], uses: &[usize], stock: &Stock, climate: Climate) -> Result<ClimateLook> {
        let tiles = w1.tiles.len();
        if roles.len() != tiles || classes.len() != tiles || uses.len() != tiles {
            return Err(Error::OutOfRange { what: "winter look: tiles", value: roles.len(), limit: tiles + 1 });
        }
        if stock.ppl.len() != 768 {
            return Err(Error::BadSize { what: "Warcraft II .ppl", len: stock.ppl.len(), want: "768 bytes (256 colours)" });
        }
        let minis = w1.minis();
        let mini_count = minis.len() / (MINI * MINI);
        let rgb = |i: usize| -> [u8; 3] { std::array::from_fn(|k| w1.palette6[i][k].min(63) * 4) };
        let pixels = |t: usize| w1.tiles[t].iter().flat_map(|m| minis[m.index * MINI * MINI..(m.index + 1) * MINI * MINI].iter().map(|i| *i as usize));

        let tile_kind: Vec<u8> = (0..tiles)
            .map(|t| match roles[t] {
                TileRole::Tree { .. } => TREE,
                TileRole::Wall { .. } => WALL,
                TileRole::Terrain if !FOREST_BRIDGES.contains(&t) && pixels(t).any(|i| is_water(rgb(i))) => SHORE,
                _ => PLAIN,
            })
            .collect();
        let mut users: Vec<Vec<u8>> = vec![Vec::new(); mini_count];
        for (t, quad) in w1.tiles.iter().enumerate() {
            quad.iter().for_each(|m| users[m.index].push(tile_kind[t]));
        }
        let mini_kind = users.iter().map(|u| kind_of_mini(u)).collect();

        // How light the forest's grass, water, trees and walls are, tile by tile as often as the maps use it.
        let (mut grass, mut water, mut tree, mut wall) = ([0f64; 256], [0f64; 256], [0f64; 256], [0f64; 256]);
        // The colours plain grass is made of: a tree tile's pixels of these colours are the ground under the trees.
        let mut plain_grass = [0f64; 256];
        for t in 0..tiles {
            if roles[t] == TileRole::Fog {
                continue;
            }
            let weight = uses[t].max(1) as f64;
            let all_green = roles[t] == TileRole::Terrain && classes[t] == TileClass::Open && pixels(t).all(|i| is_green(rgb(i)));
            for i in pixels(t) {
                let c = rgb(i);
                let bin = lightness_bin(c);
                if is_water(c) {
                    water[bin] += weight;
                } else if is_green(c) {
                    if tile_kind[t] == TREE { tree[bin] += weight } else { grass[bin] += weight }
                    if all_green {
                        plain_grass[i] += weight;
                    }
                } else if tile_kind[t] == WALL {
                    wall[bin] += weight;
                }
            }
        }
        let grass_total: f64 = plain_grass.iter().sum();
        let is_grass_colour = |i: usize| plain_grass[i] > grass_total * 0.002;
        let (grass, water, tree, wall) = (Spread::new(&grass), Spread::new(&water), Spread::new(&tree), Spread::new(&wall));

        // The winter colours. Entries the game rotates all the time are kept for the water (and
        // where the game's own trees use one); nothing else may sit on them, or it would flash.
        let rotated = |i: usize| W2_LOOPS[climate.loops()].iter().any(|l| l.contains(&i));
        // Of the ground pieces only what is ground: the winter's have rocks and dark specks in
        // the snow, the wasteland's grey stones in the earth (a light patch of grass came out as
        // grey speckles at first).
        let snowy = |i: usize| {
            let c = stock.colour(i);
            !rotated(i)
                && match climate {
                    Climate::Winter => c.iter().max().unwrap() - c.iter().min().unwrap() < 40 && lum(c) > 110.0,
                    Climate::Wasteland => c[0] as i32 > c[2] as i32 + 30,
                }
        };
        let all_snow: Vec<u16> = (0x50..0x70).collect();
        let snow_ramp = stock.ramp(&all_snow, snowy);
        let water_ramp = stock.ramp(STOCK_WATER, |_| true);
        let ice_ramp = stock.ramp(STOCK_ICE, |i| !rotated(i));
        let tree_ramp = stock.ramp(STOCK_TREES, |_| true);
        let wall_ramp = stock.ramp(STOCK_WALL, |i| !rotated(i));
        for (name, ramp) in [("ground", &snow_ramp), ("water", &water_ramp), ("coast", &ice_ramp), ("forest", &tree_ramp), ("wall", &wall_ramp)] {
            if ramp.is_empty() {
                return Err(Error::Layout(format!("Warcraft II's {} tileset has no {name} pieces where they are expected: is it the game's own?", climate.name())));
            }
        }
        let still: Vec<usize> = (FIRST_COLOUR..=LAST_COLOUR).filter(|i| !rotated(*i)).collect();
        let nearest = |c: [u8; 3]| -> u8 {
            let far = |i: usize| -> i32 { stock.colour(i).iter().zip(&c).map(|(a, b)| (*a as i32 - *b as i32).pow(2)).sum() };
            still.iter().copied().min_by_key(|i| far(*i)).unwrap_or(FIRST_COLOUR) as u8
        };

        let mut maps = [[0u8; 256]; 4];
        for (kind, map) in maps.iter_mut().enumerate() {
            for (i, entry) in map.iter_mut().enumerate() {
                let c = rgb(i);
                let l = lum(c).round();
                *entry = if is_water(c) {
                    water_ramp.at(water.of(l))
                } else if is_green(c) {
                    if kind as u8 == TREE && !is_grass_colour(i) { tree_ramp.at(tree.of(l)) } else { snow_ramp.at(grass.of(l)) }
                } else if kind as u8 == WALL {
                    wall_ramp.at(wall.of(l))
                } else if kind as u8 == SHORE && l > 70.0 {
                    ice_ramp.at(((l - 70.0) / 120.0).min(1.0))
                } else {
                    nearest(c)
                };
            }
        }
        Ok(ClimateLook { climate, maps, tile_kind, mini_kind })
    }

    /// The map a mini tile's pixels go through.
    pub fn map_of_mini(&self, mini: usize) -> &[u8; 256] {
        &self.maps[self.mini_kind.get(mini).copied().unwrap_or(PLAIN) as usize]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_ramp_gives_the_value_at_a_rank() {
        // three colours: the dark one a quarter of the pixels, the middle one half, the light one a quarter
        let ramp = Ramp::new(vec![(200.0, 'c', 1.0), (10.0, 'a', 1.0), (100.0, 'b', 2.0), (50.0, 'x', 0.0)]);
        assert_eq!([ramp.at(0.0), ramp.at(0.25), ramp.at(0.26), ramp.at(0.75), ramp.at(0.76), ramp.at(1.0)], ['a', 'a', 'b', 'b', 'c', 'c']);
        assert_eq!(ramp.at(7.0), 'c', "past the end is the lightest");
        assert!(Ramp::<u8>::new(vec![(1.0, 0, 0.0)]).is_empty());
    }

    #[test]
    fn a_spread_ranks_a_lightness_among_its_pixels() {
        let mut counts = [0f64; 256];
        (counts[10], counts[20], counts[200]) = (1.0, 2.0, 1.0);
        let spread = Spread::new(&counts);
        assert_eq!(spread.of(10.0), 0.125);
        assert_eq!(spread.of(20.0), 0.5);
        assert_eq!(spread.of(200.0), 0.875);
        // a lightness no pixel has takes the nearest one's rank
        assert_eq!(spread.of(24.0), 0.5);
        assert_eq!(spread.of(255.0), 0.875);
        assert_eq!(spread.of(0.0), 0.125);
        assert_eq!(Spread::new(&[0f64; 256]).of(50.0), 0.5, "nothing to rank among");
    }

    #[test]
    fn colours_are_told_apart() {
        assert!(is_water([40, 56, 120]) && !is_green([40, 56, 120]));
        assert!(is_green([20, 80, 12]) && !is_water([20, 80, 12]));
        // dirt, stone, and the swamp's olive water are neither blue nor counted as water
        for c in [[120, 72, 40], [150, 150, 150], [68, 72, 0]] {
            assert!(!is_water(c), "{c:?}");
        }
        assert!(!is_green([120, 72, 40]) && !is_green([150, 150, 150]));
    }

    #[test]
    fn a_mini_tile_is_a_trees_only_if_nothing_else_uses_it() {
        assert_eq!(kind_of_mini(&[]), PLAIN);
        assert_eq!(kind_of_mini(&[TREE, TREE]), TREE);
        assert_eq!(kind_of_mini(&[TREE, PLAIN]), PLAIN, "grass shared with a forest's edge stays grass");
        assert_eq!(kind_of_mini(&[PLAIN, SHORE]), SHORE);
        assert_eq!(kind_of_mini(&[SHORE, WALL, TREE]), WALL);
    }

    #[test]
    fn a_stock_tileset_is_read_by_map_tile_number() {
        // megatile 1 is sixteen times mini tile 1, which is all palette entry 7; tile 0x50 leads to it
        let mut vr4 = vec![0u8; 64];
        vr4.extend([7u8; 64]);
        let mut vx4 = vec![0u8; 32];
        (0..16).for_each(|_| vx4.extend(4u16.to_le_bytes()));
        let mut cv4 = vec![0u8; 158 * GROUP_BYTES];
        cv4[5 * GROUP_BYTES..5 * GROUP_BYTES + 2].copy_from_slice(&1u16.to_le_bytes());
        let mut ppl = vec![0u8; 768];
        ppl[21..24].copy_from_slice(&[60, 60, 62]);
        let stock = Stock { vr4: &vr4, vx4: &vx4, cv4: &cv4, ppl: &ppl };
        assert_eq!((stock.megatiles(), stock.megatile_of(0x50), stock.megatile_of(0x51)), (2, 1, 0));
        let counts = stock.entries_of(&[0x50, 0x51, 0x9999]);
        assert_eq!(counts[7], 1024.0);
        assert_eq!(counts.iter().sum::<f64>(), 1024.0);
        assert_eq!(stock.colour(7), [240, 240, 248]);
        assert_eq!(stock.ramp(&[0x50], |_| true).at(0.5), 7);
        assert!(stock.ramp(&[0x50], |i| i != 7).is_empty());
    }
}
