mod atlas;
mod classicart;
mod grp;
mod hdwinter;
mod icons;
mod logs;
mod pngbench;
mod unitart;
mod unitscript;
mod unitsheets;

use clap::{Parser, Subcommand};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use w1_formats::level::{unit_name, Level, LevelKind, GOLD_MINE, MINE_GOLD_DEFAULT};
use w1_formats::program::Numbers;
use w1_formats::level::{AttackSize, Plan, Placement, Route};
use w1_formats::mapdata::{self, Control, Fingerprint, Goal, LeftOut, MapData, Placed, Race};
use w1_formats::pud::{self, Pud, PudUnit};
use w1_formats::save::Save;
use w1_formats::terrain::{Terrain, MAP_SIZE};
use w1_formats::shared::{self, SharedIds, Side};
use w1_formats::tileset::Tileset;
use w1_formats::tiletables::{self, TileTable};
use w1_formats::w2tileset::{tile_classes, TileClass, W2Tileset, FIRST_MEGATILE, W2_LOOPS};
use w1_formats::winter::{Climate, ClimateLook, Stock};
use w1_formats::{render, resources};

const DEFAULT_GAME: &str = r"C:\Program Files (x86)\Warcraft I Remastered";
const DEFAULT_W2: &str = r"C:\Program Files (x86)\Warcraft II Remastered";

/// One of Warcraft II's four tilesets, whose place a Warcraft I tileset can take.
struct Slot {
    /// What the game calls it.
    name: &'static str,
    /// Its folder and file name under `Art/bgs` (the files named "swamp" are the Wasteland; the
    /// Swamp is "xswamp"). Sheet frames are `<file>_<n>`.
    folder: &'static str,
    file: &'static str,
    /// Its HD sheet under `Art/hd/bgs` is `bgs_<hd>`, its classic sheet under `Art/hd/classic`
    /// is `classic_<classic>`.
    hd: &'static str,
    classic: &'static str,
    /// Its number in a map's `ERA ` section.
    era: u16,
    /// Its wall, tree and rock tables, in the same folder, are `<tables>_wall.bin` and so on.
    tables: &'static str,
}

const W2_SLOTS: [Slot; 4] = [
    Slot { name: "forest", folder: "Forest", file: "forest", hd: "Forest", classic: "forest", era: 0, tables: "nf" },
    Slot { name: "winter", folder: "Iceland", file: "iceland", hd: "Ice", classic: "ice", era: 1, tables: "ni" },
    Slot { name: "wasteland", folder: "Swamp", file: "swamp", hd: "Swamp", classic: "swamp", era: 2, tables: "ns" },
    Slot { name: "swamp", folder: "XSwamp", file: "xswamp", hd: "XSwamp", classic: "xswamp", era: 3, tables: "nx" },
];

/// The Warcraft II tileset a Warcraft I one takes the place of when none is named: the forest
/// and the swamp their namesakes, the dungeon the Wasteland.
fn default_slot(w1_tileset: &str) -> &'static str {
    match w1_tileset {
        "forest" => "forest",
        "swamp" => "swamp",
        "winter" => "winter",
        _ => "wasteland",
    }
}

fn slot_named(name: &str) -> Result<&'static Slot, Box<dyn std::error::Error>> {
    W2_SLOTS
        .iter()
        .find(|s| s.name == name)
        .ok_or_else(|| format!("'{name}' is not a Warcraft II tileset: use forest, winter, wasteland or swamp").into())
}

/// The folder that holds `Art`, `Maps` ...: accepts the game folder or its `x86<BS>Data`.
/// While Battle.net is pointed at the test copy (`tools/battlenet-switch.ps1`), the stock install
/// sits beside its usual place under the name "... (stock, parked)": that is tried too.
fn w2_data_dir(w2: &Path) -> PathBuf {
    let parked = PathBuf::from(format!("{} (stock, parked)", w2.display()));
    for folder in [w2, parked.as_path()] {
        if folder.join("x86").join("Data").is_dir() {
            return folder.join("x86").join("Data");
        }
    }
    w2.to_path_buf()
}

/// How far a building is moved off blocked ground by default, in cells.
const BLOCKED_REACH: usize = 3;

/// A Warcraft II HD tile frame is 216 pixels square, and its sheets are 18 frames wide.
const W2_HD_TILE: usize = 216;
const W2_HD_COLUMNS: usize = 18;

/// Resource numbers of the in-game palettes (colours 128..256): Human and Orc.
const GAME_PALETTE: [u16; 2] = [197, 198];

#[derive(Parser)]
#[command(about = "Reads Warcraft: Orcs & Humans levels from your own Warcraft I Remastered install")]
struct Cli {
    /// The Warcraft I Remastered folder (or its x86 folder)
    #[arg(long, global = true, default_value = DEFAULT_GAME)]
    game: PathBuf,
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Say what a level holds: resources, terrain, units, roads, objective
    Info {
        /// Level name, e.g. human01 or one_f01
        level: String,
        /// Which start to show, for custom maps with several (0 = first)
        #[arg(long, default_value_t = 0)]
        variant: usize,
    },
    /// Draw a level as a PNG: real terrain, with units and buildings as coloured marks
    Render {
        /// Level name, e.g. human01 or one_f01
        level: String,
        /// Which start to draw, for custom maps with several (0 = first)
        #[arg(long, default_value_t = 0)]
        variant: usize,
        /// Where to write the picture (default: out\<level>.png)
        #[arg(long)]
        out: Option<PathBuf>,
    },
    /// Check that every level in data\maps reads cleanly, and list what each uses
    Check,
    /// Every level's kind of goal, rescue count and objective text: the 24 missions first, then
    /// a count of the goal kinds over all levels
    Goals,
    /// List every unit type with its hit points and the levels that place it
    Units,
    /// Cut named frames out of a picture sheet (a PNG with a TexturePacker JSON) and put them side by side
    Frames {
        /// The sheet's .json or .png file
        sheet: PathBuf,
        /// Frame names, e.g. dung_106 dung_107
        names: Vec<String>,
        /// Where to write the picture
        #[arg(long, default_value = "out/frames.png")]
        out: PathBuf,
        /// Draw each pixel this many times
        #[arg(long, default_value_t = 1)]
        scale: usize,
        /// Shrink (or grow) every frame to this many pixels wide first
        #[arg(long)]
        size: Option<usize>,
        /// How many frames per row (default: all in one row)
        #[arg(long)]
        columns: Option<usize>,
        /// Also print how see-through the pixels are along each frame's middle row, at both ends
        #[arg(long)]
        edges: bool,
        /// List the sheet's frame names instead of cutting any
        #[arg(long)]
        list: bool,
    },
    /// Work out which part of an HD tile frame covers the tile, by shrinking it onto the classic tile
    Fit {
        /// The HD sheet (.json or .png) and the start of its frame names, e.g. dung_
        hd: PathBuf,
        hd_prefix: String,
        /// The classic sheet and the start of its frame names, e.g. Dung/dung_
        classic: PathBuf,
        classic_prefix: String,
    },
    /// Work out how far apart two neighbouring HD tiles are drawn, from how well their edges match
    Seam {
        /// The sheet's .json or .png file
        sheet: PathBuf,
        /// Frame of the left (or upper) tile, then of its right (or lower) neighbour on a real map
        first: String,
        second: String,
        /// The second tile is below the first instead of to its right
        #[arg(long)]
        vertical: bool,
    },
    /// Say what a saved game of the 1994 game (a fan level) holds
    Save {
        /// The .SAV file
        file: PathBuf,
    },
    /// Write a level as a Warcraft II map (.pud), into out\maps
    Pud {
        /// Level name, e.g. human04, or the path of a saved game (.SAV) of the 1994 game
        level: String,
        /// Which start to write, for custom maps with several (0 = first)
        #[arg(long, default_value_t = 0)]
        variant: usize,
        /// The Warcraft II tileset whose place the level's tileset takes (default: forest for
        /// forest levels, swamp for swamp levels, wasteland for dungeons)
        #[arg(long)]
        slot: Option<String>,
        /// The Warcraft II Remastered folder
        #[arg(long, default_value = DEFAULT_W2)]
        w2: PathBuf,
        /// Where to write the map (default: out/maps/W1 <level>.pud)
        #[arg(long)]
        out: Option<PathBuf>,
        /// Leave Warcraft II's own unit numbers in the map instead of writing Warcraft I's
        #[arg(long)]
        stock_units: bool,
        /// A trial: where the Critter stands in for a Warcraft I creature that fights (Spider,
        /// Slime, Scorpion), give it in this map's unit data what a Grunt has and it lacks, so
        /// that it may attack
        #[arg(long)]
        fighting_critter: bool,
        /// How many cells a building may be moved off trees, rock or water, which Warcraft II
        /// leaves a building out on
        #[arg(long, default_value_t = BLOCKED_REACH)]
        reach: usize,
    },
    /// Write every level of the game as a Warcraft II map, into out\maps. A custom map with
    /// several possible starts gives one map per start
    All {
        /// The Warcraft II Remastered folder
        #[arg(long, default_value = DEFAULT_W2)]
        w2: PathBuf,
        /// Leave Warcraft II's own unit numbers in the maps instead of writing Warcraft I's
        #[arg(long)]
        stock_units: bool,
    },
    /// Build Warcraft II's own sheets of units with Warcraft I's units in them, for the port's
    /// plugin to hand the game on the port's maps in single player. Run once, and again after
    /// either game or the port has changed. Built from your own two games; nothing is shipped
    UnitSheets {
        /// Only this unit (footman, grunt, peasant, peon, hcatapult, catapult, knight, archer,
        /// raider, spearman); without it, every one of them
        #[arg(long)]
        only: Option<String>,
        /// Warcraft II Remastered, for its sheets of units and its unit script
        #[arg(long, default_value = r"C:\Program Files (x86)\Warcraft II Remastered")]
        w2: PathBuf,
        /// The Mod Loader's folder (default: W2R_ROOT, else Saved Games\Warcraft2Remastered\w2r)
        #[arg(long)]
        root: Option<PathBuf>,
        /// Folder to write into (default: the plugin's data folder with the loader,
        /// plugins\w1r-port\data\units)
        #[arg(long)]
        out: Option<PathBuf>,
    },
    /// A trial: write one Warcraft I unit's art as a Mod Loader extension folder, into out\ext.
    /// It takes the place of its Warcraft II counterpart unless --new-slot is given
    Unit {
        /// Which unit (footman, grunt, peasant, peon, catapult, knight, archer, lothar), or
        /// human / orc for one package with all of a side's
        name: String,
        /// Warcraft II Remastered, for its unit script (the order it plays a unit's frames in)
        #[arg(long, default_value = r"C:\Program Files (x86)\Warcraft II Remastered")]
        w2: PathBuf,
        /// Make it a new unit beside the Warcraft II one instead, in this free unit number
        /// (20-25, 34-37, 44, 46-48 or 54)
        #[arg(long)]
        new_slot: Option<u8>,
        /// Folder to write into (default: out/ext/w1-<name>)
        #[arg(long)]
        out: Option<PathBuf>,
    },
    /// Write Warcraft I's unit card pictures (the face in the selection panel and on the train
    /// button) into copies of Warcraft II's portrait sheets, HD and classic, into out\icons. For
    /// the units `unit human` and `unit orc` build. `install ... icons` puts them in a test copy
    Icons {
        /// Warcraft II Remastered, for its own portrait sheets
        #[arg(long, default_value = DEFAULT_W2)]
        w2: PathBuf,
        /// Folder to write into (default: out/icons)
        #[arg(long)]
        out: Option<PathBuf>,
    },
    /// A measuring tool: how long a picture sheet takes to decode, as it is and written again
    /// with each encoder setting (the game's load time is mostly picture decoding)
    Pngbench {
        /// The .png file
        file: PathBuf,
        /// How many times each is decoded; the middle time is shown
        #[arg(long, default_value_t = 5)]
        times: usize,
        /// Also try the slow, strongest compression
        #[arg(long)]
        high: bool,
    },
    /// Write a Warcraft I tileset as Warcraft II tileset files (classic files, sheets, minimap colours), into the out folder
    Tileset {
        /// forest, swamp or dungeon; or winter or wasteland: the forest in the colours of Warcraft
        /// II's own tileset of that name, for its place (Warcraft I has neither outdoors)
        name: String,
        /// The Warcraft II tileset whose place it takes: forest, winter, wasteland or swamp
        /// (default: forest for forest, swamp for swamp, wasteland for dungeon)
        #[arg(long)]
        slot: Option<String>,
        /// The Warcraft II Remastered folder (its palette supplies the unit colours)
        #[arg(long, default_value = DEFAULT_W2)]
        w2: PathBuf,
        /// Folder to write into (default: out/w2-tileset/<name>)
        #[arg(long)]
        out: Option<PathBuf>,
    },
    /// Copy built tilesets (from out\w2-tileset) and all maps (from out\maps) into a TEST COPY of
    /// Warcraft II Remastered. The copy's own files are kept under its stock-backup folder
    Install {
        /// The test copy's folder (never the real install)
        #[arg(long)]
        copy: PathBuf,
        /// Which built tilesets to copy: forest, swamp, dungeon. Each goes to its usual place.
        /// Also `icons`: the unit card pictures built by `w1r-port icons`
        tilesets: Vec<String>,
    },
    /// After a sitting of the game: copy what the port's plugin wrote (its own log, the file
    /// list, the probe file) and the plugin's lines from the Mod Loader's log into one dated
    /// folder, with a summary on top. Only reads the loader's folders
    Logs {
        /// The Mod Loader's folder (default: W2R_ROOT, else Saved Games\Warcraft2Remastered\w2r)
        #[arg(long)]
        root: Option<PathBuf>,
        /// Folder to write into (default: out/logs/<date and time, UTC>)
        #[arg(long)]
        out: Option<PathBuf>,
        /// How many of the latest runs of the game to take from the loader's log; 0 takes all
        #[arg(long, default_value_t = 2)]
        runs: usize,
    },
}

struct Loaded {
    level: Level,
    terrain: Terrain,
    tileset: Tileset,
}

fn load(root: &Path, name: &str) -> w1_formats::Result<Loaded> {
    let bytes = resources::read_path(root, &format!("data/maps/{name}.bin"))?;
    let level = Level::parse(&bytes, LevelKind::from_name(name))?;
    let terrain = Terrain::parse(&resources::read(root, level.terrain_vmp)?, &resources::read(root, level.terrain_vcm)?)?;
    let game_palette = resources::read(root, GAME_PALETTE[(level.race[0] == 1) as usize])?;
    let tileset = Tileset::parse(
        &resources::read(root, level.tileset_vmx)?,
        &resources::read(root, level.tileset_vra)?,
        &resources::read(root, level.tileset_ppl)?,
        Some(&game_palette),
    )?;
    Ok(Loaded { level, terrain, tileset })
}

fn level_names(root: &Path) -> std::io::Result<Vec<String>> {
    let mut names: Vec<String> = std::fs::read_dir(root.join("data").join("maps"))?
        .filter_map(|e| e.ok())
        .filter_map(|e| {
            let p = e.path();
            (p.extension().is_some_and(|x| x.eq_ignore_ascii_case("bin")))
                .then(|| p.file_stem().unwrap().to_string_lossy().into_owned())
        })
        .collect();
    names.sort();
    Ok(names)
}

fn file_name(id: u16) -> &'static str {
    resources::path_for(id).map_or("(not in the table)", |p| p.rsplit('/').next().unwrap_or(p))
}

fn race_name(r: u16) -> &'static str {
    match r {
        0 => "Human",
        1 => "Orc",
        _ => "?",
    }
}

fn check_variant(lv: &Level, variant: usize) -> w1_formats::Result<()> {
    if variant >= lv.variants() {
        return Err(w1_formats::Error::OutOfRange { what: "variant", value: variant, limit: lv.variants() });
    }
    Ok(())
}

fn info(root: &Path, name: &str, variant: usize) -> w1_formats::Result<()> {
    let l = load(root, name)?;
    let lv = &l.level;
    check_variant(lv, variant)?;
    println!("{name}  ({})", if lv.kind == LevelKind::Custom { "custom-game map" } else { "campaign or demo level" });
    if lv.old_layout {
        println!("  layout     older: the header is 20 bytes shorter and there are no number lists");
    }
    println!("  terrain    {} + {}", file_name(lv.terrain_vmp), file_name(lv.terrain_vcm));
    println!(
        "  tileset    {}, {}, {}  ({} tiles, highest colour used {}, colours with no palette entry: {})",
        file_name(lv.tileset_vmx),
        file_name(lv.tileset_vra),
        file_name(lv.tileset_ppl),
        l.tileset.tiles.len(),
        l.tileset.max_colour,
        l.tileset.undefined_colours.len()
    );
    let cycles: Vec<String> = lv.colour_cycles.iter().map(|c| format!("{}-{}", c.first, c.last)).collect();
    println!("  cycling    colours {} (switch mask {:#06b})", cycles.join(", "), lv.cycle_mask);
    if lv.kind == LevelKind::Campaign {
        println!("  sides      player 0 {}, player 1 {}", race_name(lv.race[0]), race_name(lv.race[1]));
        println!("  next level {}", file_name(lv.next_level));
    }
    for p in 0..5 {
        if lv.gold[p] != 0 || lv.lumber[p] != 0 {
            println!("  player {p}   gold {}  lumber {}", lv.gold[p], lv.lumber[p]);
        }
    }
    let blocked = (0..MAP_SIZE * MAP_SIZE).filter(|i| l.terrain.passability[*i] != 0).count();
    println!("  map        64x64, {blocked} tiles blocked");
    let sizes: Vec<String> = lv.choices.iter().map(|c| c.len().to_string()).collect();
    println!("  starts     {} (one pick from each list: {}), showing start {variant}", lv.variants(), sizes.join(" x "));
    let placed = lv.placement(variant);
    let mut counts: BTreeMap<(u8, u8), usize> = BTreeMap::new();
    for u in &placed.units {
        *counts.entry((u.player, u.kind)).or_default() += 1;
    }
    println!("  units      {}", placed.units.len());
    for ((player, kind), n) in counts {
        println!("    player {player}: {n} x {} (type {kind})", unit_name(kind));
    }
    for u in placed.units.iter().filter(|u| u.kind == GOLD_MINE) {
        match u.gold() {
            Some(g) => println!("    gold mine at tile {},{}: {g} gold", u.x / 2, u.y / 2),
            None => println!(
                "    gold mine at tile {},{}: no amount stored, the game rolls {} to {}",
                u.x / 2,
                u.y / 2,
                MINE_GOLD_DEFAULT.start(),
                MINE_GOLD_DEFAULT.end()
            ),
        }
    }
    println!("  roads      {} runs, walls {} runs", placed.roads.len(), placed.walls.len());
    for r in &lv.routes {
        let points: Vec<String> = r.points.iter().map(|p| format!("{},{}", p.x, p.y)).collect();
        println!("  attacks    {}% by {}", r.chance, points.join(" -> "));
    }
    println!("  objective  {:?}", lv.objective);
    if let Some(w) = &lv.layout_warning {
        println!("  WARNING    {w}");
    }
    Ok(())
}

fn render_png(root: &Path, name: &str, variant: usize, out: Option<PathBuf>) -> Result<PathBuf, Box<dyn std::error::Error>> {
    let l = load(root, name)?;
    check_variant(&l.level, variant)?;
    let pic = render::render(&l.level.placement(variant), &l.terrain, &l.tileset, &Numbers::load(root)?);
    let out = out.unwrap_or_else(|| PathBuf::from("out").join(format!("{name}.png")));
    if let Some(dir) = out.parent() {
        if !dir.as_os_str().is_empty() {
            std::fs::create_dir_all(dir)?;
        }
    }
    let file = std::io::BufWriter::new(std::fs::File::create(&out)?);
    let mut enc = png::Encoder::new(file, pic.width as u32, pic.height as u32);
    enc.set_color(png::ColorType::Rgba);
    enc.set_depth(png::BitDepth::Eight);
    enc.write_header()?.write_image_data(&pic.rgba)?;
    Ok(out)
}

fn check(root: &Path) -> Result<(), Box<dyn std::error::Error>> {
    let names = level_names(root)?;
    let (mut ok, mut warned, mut bad) = (0, 0, 0);
    for name in &names {
        match load(root, name) {
            Ok(l) => {
                let lv = &l.level;
                let top_tile = l.terrain.tiles.iter().copied().max().unwrap_or(0) as usize;
                let mut notes = Vec::new();
                if let Some(w) = &lv.layout_warning {
                    notes.push(w.clone());
                }
                if top_tile >= l.tileset.tiles.len() {
                    notes.push(format!("tile {top_tile} is past the tileset's {}", l.tileset.tiles.len()));
                }
                if !l.tileset.undefined_colours.is_empty() {
                    notes.push(format!("{} colours have no palette entry", l.tileset.undefined_colours.len()));
                }
                if notes.is_empty() {
                    ok += 1;
                } else {
                    warned += 1;
                }
                let placed = lv.placement(0);
                println!(
                    "{name:<10} {:<13} {:<11} starts {:>2}  units {:>3}  roads {:>2}  walls {:>2}{}{}",
                    file_name(lv.terrain_vmp),
                    file_name(lv.tileset_vmx),
                    lv.variants(),
                    placed.units.len(),
                    placed.roads.len(),
                    placed.walls.len(),
                    if lv.old_layout { "  (older layout, shorter header)" } else { "" },
                    if notes.is_empty() { String::new() } else { format!("  WARNING {}", notes.join("; ")) }
                );
            }
            Err(e) => {
                bad += 1;
                println!("{name:<10} FAILED: {e}");
            }
        }
    }
    println!(
        "{ok} read cleanly, {warned} with warnings, {bad} failed, of {} levels ({} resource numbers known)",
        names.len(),
        resources::count()
    );
    Ok(())
}

/// What each level asks of the player, as its file says it: the goal byte, the rescue count and
/// the objective text.
fn goals(root: &Path) -> Result<(), Box<dyn std::error::Error>> {
    let names = level_names(root)?;
    let mission = |n: &str| n.starts_with("human") || n.starts_with("orc");
    let mut by_flags: BTreeMap<u8, Vec<String>> = BTreeMap::new();
    for name in names.iter().filter(|n| mission(n)).chain(names.iter().filter(|n| !mission(n))) {
        let Ok(l) = load(root, name) else { continue };
        let lv = &l.level;
        by_flags.entry(lv.goal_flags).or_default().push(name.clone());
        if !mission(name) {
            continue;
        }
        let rescue = if lv.rescue_count > 0 { format!(", {} to rescue", lv.rescue_count) } else { String::new() };
        println!("{name:<8} goal {:02X}: {}{rescue}", lv.goal_flags, lv.goal_names().join(" + "));
        for line in lv.objective.split('\n').map(str::trim).filter(|l| !l.is_empty()) {
            println!("           {line}");
        }
    }
    println!();
    println!("goal byte over all {} levels:", names.len());
    for (flags, levels) in &by_flags {
        let shown = if levels.len() > 9 { format!("{} levels ({} ... {})", levels.len(), levels[0], levels[levels.len() - 1]) } else { levels.join(", ") };
        println!("  {flags:02X}  {shown}");
    }
    println!("what each bit makes the game do is War1Edit's description, not yet read in the program");
    Ok(())
}

fn units(root: &Path) -> Result<(), Box<dyn std::error::Error>> {
    let numbers = Numbers::load(root)?;
    let script = std::fs::read(root.join("data").join("scripts").join("script.bin")).ok();
    // type -> level -> how many, over every block of every start
    let mut seen: BTreeMap<u8, BTreeMap<String, usize>> = BTreeMap::new();
    for name in level_names(root)? {
        let Ok(l) = load(root, &name) else { continue };
        let mut blocks = BTreeMap::new();
        for e in l.level.choices.iter().flatten() {
            for k in &e.blocks {
                blocks.insert(k.offset, k);
            }
        }
        for k in blocks.values() {
            for u in &k.units {
                *seen.entry(u.kind).or_default().entry(name.clone()).or_default() += 1;
            }
        }
    }
    for kind in 0..=51u8 {
        let levels = seen.get(&kind);
        let places = match levels {
            None => "not placed in any level".to_string(),
            Some(m) if m.len() > 8 => format!("{} levels", m.len()),
            Some(m) => m.iter().map(|(n, c)| format!("{n} x{c}")).collect::<Vec<_>>().join(", "),
        };
        let (w, h) = numbers.footprint(kind);
        // ticks to cross one map cell (16 pixels), for the types that walk
        let pace = script
            .as_deref()
            .filter(|_| kind < 32)
            .and_then(|s| unitscript::pace(s, kind as usize, unitscript::Game::One).ok())
            .filter(|(pixels, _)| *pixels > 0)
            .map_or("   ".to_string(), |(pixels, ticks)| format!("{:>3}", (ticks * 16 + pixels / 2) / pixels));
        let shot = match numbers.shot(kind) {
            Some(12) | None => "  ".to_string(),
            Some(n) => format!("{n:>2}"),
        };
        println!(
            "{kind:>2}  {:<34} {:>5} hp  {w}x{h} {}  sees {:>2}  walks {pace}  shot {shot}  {places}",
            unit_name(kind),
            numbers.hit_points(kind),
            if numbers.has_magic(kind) { "magic" } else { "     " },
            numbers.sight_width(kind).unwrap_or(0)
        );
    }
    println!();
    println!("sees: the width in map cells of the square a type uncovers. walks: ticks to cross one cell, before any upgrade.");
    println!("shot: its number in the game's list of shot sprites (0 fireball, 1 stone, 2 arrow, 10 water).");
    let (first, second) = numbers.upgrade_prices();
    println!("research: an equipment upgrade costs {first} gold for its first step and {second} for its second.");
    println!();
    println!("research slots, with the game's own names for their buttons:");
    let times = numbers.research_times();
    for r in numbers.research() {
        let price = match numbers.research_price(r.slot, 1) {
            Some(second) if r.unlocks.is_empty() => format!("{first} then {second} gold"),
            _ => format!("{} gold", numbers.research_price(r.slot, 0).unwrap_or(0)),
        };
        let unlocks = if r.unlocks.is_empty() {
            String::new()
        } else {
            format!("  -> {}", r.unlocks.iter().map(|(order, label)| format!("{label} (order {order})")).collect::<Vec<_>>().join(", "))
        };
        println!("  {}  {price:<20} time {:>3}  {}{unlocks}", r.slot, times[r.slot], r.labels.join(", "));
    }
    println!();
    println!("spells, by order number: the magic a caster must have, which the cast then takes");
    for &(order, name, does) in w1_formats::program::SPELLS {
        println!("  {order}  {name:<26} {:>3}  {does}", numbers.spell_needs(order).unwrap_or(0));
    }
    Ok(())
}

/// A Warcraft I tileset and what it becomes as a Warcraft II one.
struct Built {
    /// The Warcraft I tileset's name in its game's files, and the name its built files go by
    /// (they differ for "winter", which is the forest in winter colours).
    file: &'static str,
    out_name: &'static str,
    roles: Vec<tiletables::TileRole>,
    /// How many cells of the tileset's campaign maps hold each tile.
    uses: Vec<usize>,
    w1: Tileset,
    made: W2Tileset,
    checked: usize,
    /// The road table and the tile its first row stands for.
    road: TileTable,
    road_first: usize,
    /// The wall table: rows 1-12 are the standing wall pieces, tiles 10-21.
    wall: TileTable,
}

/// A Warcraft I tileset as the game's files give it: its tiles, its tile tables, and what each
/// tile is.
struct W1Set {
    file: &'static str,
    w1: Tileset,
    roles: Vec<tiletables::TileRole>,
    classes: Vec<TileClass>,
    wall: TileTable,
    road: TileTable,
    road_first: usize,
    /// The tree table as it is on disk, and whether it is a real one (the dungeon's is a stand-in).
    tree_bytes: Vec<u8>,
    has_trees: bool,
    /// How many cells of the tileset's twelve campaign maps hold each tile.
    uses: Vec<usize>,
}

fn load_w1_set(root: &Path, name: &str) -> Result<W1Set, Box<dyn std::error::Error>> {
    let (file, first_id) = match name {
        "forest" => ("forest", 176u16),
        "swamp" => ("swamp", 179),
        "dungeon" | "dung" => ("dung", 182),
        _ => return Err(format!("'{name}' is not a Warcraft I tileset: use forest, swamp or dungeon (or winter or wasteland, for the forest in the colours of that Warcraft II tileset)").into()),
    };
    let w1 = Tileset::parse(
        &resources::read(root, first_id)?,
        &resources::read(root, first_id + 1)?,
        &resources::read(root, first_id + 2)?,
        Some(&resources::read(root, GAME_PALETTE[0])?),
    )?;
    let mut maps = Vec::new();
    for n in 1..=12 {
        maps.push(Terrain::parse(
            &resources::read_path(root, &format!("data/art/bgs/{file}{n:02}.vmp"))?,
            &resources::read_path(root, &format!("data/art/bgs/{file}{n:02}.vcm"))?,
        )?);
    }
    // The tileset's four tile tables follow its three art files in the resource table:
    // rubble, walls, roads, trees.
    let table = |id: u16| -> w1_formats::Result<TileTable> { TileTable::parse(&resources::read(root, id)?) };
    let table_id = match file {
        "forest" => 185,
        "swamp" => 189,
        _ => 193,
    };
    let (rubble, wall, road, tree) = (table(table_id)?, table(table_id + 1)?, table(table_id + 2)?, table(table_id + 3)?);
    let roles = tiletables::roles(&wall, &rubble, &road, &tree, w1.tiles.len());
    let classes = tile_classes(&maps, &roles);
    // The tiles come in the order fog, walls, rubble, roads, trees. A tree table with one row is
    // a stand-in (the dungeon has no trees).
    let road_first = tiletables::FOG_TILES + wall.tiles() + rubble.tiles();
    let tree_bytes = resources::read(root, table_id + 3)?;
    let has_trees = tree.tiles() > 1;
    let mut uses = vec![0usize; w1.tiles.len()];
    for t in maps.iter().flat_map(|m| m.tiles.iter()) {
        if let Some(n) = uses.get_mut((*t & 0x7FF) as usize) {
            *n += 1;
        }
    }
    Ok(W1Set { file, w1, roles, classes, wall, road, road_first, tree_bytes, has_trees, uses })
}

/// The four classic files of one of Warcraft II's own tilesets, as the game folder holds them.
struct StockFiles {
    vr4: Vec<u8>,
    vx4: Vec<u8>,
    cv4: Vec<u8>,
    ppl: Vec<u8>,
}

impl StockFiles {
    fn read(w2_data: &Path, slot: &Slot) -> Result<StockFiles, Box<dyn std::error::Error>> {
        let dir = w2_data.join("Art").join("bgs").join(slot.folder);
        let read = |ext: &str| {
            let path = dir.join(format!("{}.{ext}", slot.file));
            std::fs::read(&path).map_err(|e| format!("{}: {e}", path.display()))
        };
        Ok(StockFiles { vr4: read("vr4")?, vx4: read("vx4")?, cv4: read("cv4")?, ppl: read("ppl")? })
    }

    fn stock(&self) -> Stock<'_> {
        Stock { vr4: &self.vr4, vx4: &self.vx4, cv4: &self.cv4, ppl: &self.ppl }
    }
}

fn build_tileset(root: &Path, name: &str, slot: &Slot, w2_data: &Path) -> Result<Built, Box<dyn std::error::Error>> {
    // "winter" and "wasteland" are the forest, written in the colours of Warcraft II's own
    // tileset of that name (`w1_formats::winter`).
    let climate = Climate::named(name);
    let W1Set { file, w1, roles, classes, wall, road, road_first, tree_bytes, has_trees, uses } = load_w1_set(root, if climate.is_some() { "forest" } else { name })?;
    let look = if let Some(climate) = climate {
        if slot.name != climate.name() {
            return Err(format!("the {0} look takes its colours from Warcraft II's {0} palette, so it can only take that tileset's place", climate.name()).into());
        }
        let files = StockFiles::read(w2_data, slot)?;
        let stock = files.stock();
        // Files this tool wrote there have the megatiles of one of Warcraft I's tilesets (the
        // forest's 327, the swamp's 299, the dungeon's); the game's own have more.
        if stock.megatiles() < 340 {
            return Err(format!("{}: the {} tileset there is not the game's own (it looks like one this tool wrote). Point --w2 at a game folder that has not been changed", w2_data.display(), climate.name()).into());
        }
        Some(ClimateLook::new(&w1, &roles, &classes, &uses, &stock, climate)?)
    } else {
        None
    };
    let base_path = w2_data.join("Art").join("bgs").join(slot.folder).join(format!("{}.ppl", slot.file));
    let base_ppl = std::fs::read(&base_path).map_err(|e| format!("{}: {e}", base_path.display()))?;
    // The palette loops Warcraft I rotates (level header, see docs/formats.md). Dungeon levels
    // also list 64-79, but their switch mask (6) leaves that one off, so it is not animated.
    let animated: &[std::ops::RangeInclusive<u8>] = &[114..=119, 121..=126];
    let trees = has_trees.then_some((&tree_bytes[..], road_first + road.tiles()));
    let mut made = W2Tileset::convert_look(&w1, &classes, &base_ppl, animated, &W2_LOOPS[slot.era as usize], trees, look.as_ref())?;
    // The forest and the swamp share one set of map tile numbers, so that a map made from either
    // can be drawn with the other (`w1_formats::shared`). The dungeon keeps its own.
    if file != "dung" {
        let which = if file == "forest" { shared::FOREST } else { shared::SWAMP };
        let other = load_w1_set(root, if file == "forest" { "swamp" } else { "forest" })?;
        let (own_side, other_side) = (Side { classes: &classes, roles: &roles }, Side { classes: &other.classes, roles: &other.roles });
        let sides = if which == shared::FOREST { [own_side, other_side] } else { [other_side, own_side] };
        made.share(&SharedIds::build(sides)?, which)?;
    }
    let checked = made.verify(&w1)?;
    Ok(Built { file, out_name: climate.map_or(file, Climate::name), w1, made, checked, road, road_first, wall, roles, uses })
}

fn tileset(root: &Path, name: &str, slot: Option<&str>, w2: &Path, out: Option<PathBuf>) -> Result<(), Box<dyn std::error::Error>> {
    tileset_into(root, name, slot_named(slot.unwrap_or(default_slot(name)))?, &w2_data_dir(w2), out, true)
}

/// Prints like `println!` when its first argument is true.
macro_rules! say {
    ($loud:expr, $($text:tt)*) => {
        if $loud {
            println!($($text)*)
        }
    };
}

/// The files a Warcraft II tileset is made of, by their paths under the game's data folder
/// (forward strokes): the four classic files, the three tables, the HD sheet and its water
/// sheet, the classic sheet, and the minimap colours.
fn slot_files(slot: &Slot) -> Vec<String> {
    let mut files: Vec<String> = ["vr4", "vx4", "cv4", "ppl"].iter().map(|e| format!("Art/bgs/{}/{}.{e}", slot.folder, slot.file)).collect();
    files.extend(["wall", "tree", "rock"].iter().map(|t| format!("Art/bgs/{}/{}_{t}.bin", slot.folder, slot.tables)));
    for ext in ["png", "json"] {
        files.push(format!("Art/hd/bgs/bgs_{}.{ext}", slot.hd));
        files.push(format!("Art/hd/bgs/bgs_water_{}.{ext}", slot.hd));
        files.push(format!("Art/hd/classic/classic_{}.{ext}", slot.classic));
    }
    files.push(format!("Art/hd/classic/{}_mapColors.bin", slot.file));
    files
}

/// Writes a Warcraft I tileset (or a climate's look of the forest) as the files of the Warcraft
/// II tileset `slot`, under `out` (default: `out\w2-tileset\<name>`), from the game whose data
/// folder is `w2_data`. `loud`: say what was made.
fn tileset_into(root: &Path, name: &str, slot: &Slot, w2_data: &Path, out: Option<PathBuf>, loud: bool) -> Result<(), Box<dyn std::error::Error>> {
    let w2_data = w2_data.to_path_buf();
    let Built { file, out_name, w1, made, checked, roles, uses, .. } = build_tileset(root, name, slot, &w2_data)?;
    let (slot_name, folder, w2_file, hd_name) = (slot.name, slot.folder, slot.file, slot.hd);

    let dir = out.unwrap_or_else(|| PathBuf::from("out").join("w2-tileset").join(out_name));
    let art = dir.join("Art").join("bgs").join(folder);
    std::fs::create_dir_all(&art)?;
    for (ext, bytes) in [("vr4", &made.vr4), ("vx4", &made.vx4), ("cv4", &made.cv4), ("ppl", &made.ppl)] {
        std::fs::write(art.join(format!("{w2_file}.{ext}")), bytes)?;
    }
    for (table, bytes) in [("wall", &made.wall_table), ("tree", &made.tree_table), ("rock", &made.rock_table)] {
        std::fs::write(art.join(format!("{}_{table}.bin", slot.tables)), bytes)?;
    }
    let mut table = String::from("w1_tile\tw2_tile\tclass\n");
    for (t, id) in made.tile_ids.iter().enumerate() {
        table.push_str(&format!("{t}\t{id:#06x}\t{}\n", made.classes[t].label()));
    }
    std::fs::write(dir.join("tile-ids.tsv"), table)?;

    say!(loud, 
        "Warcraft I {file} tileset{} -> Warcraft II {slot_name} files in {}",
        made.look.as_ref().map_or(String::new(), |look| format!(" in the colours of Warcraft II's {}", look.climate.name())),
        art.display()
    );
    say!(loud, "  tiles      {} (each 16x16, doubled to 32x32), in {} groups of 16", w1.tiles.len(), made.groups_used);
    say!(loud, "  mini tiles {} -> {}", w1.minis().len() / 64, made.vr4.len() / 64);
    if let Some(look) = &made.look {
        let [ground, rim, trees] = look.climate.becomes();
        say!(loud, 
            "  colours    Warcraft II's own {} palette, as it is: grass to its {ground}, water to its water, trees to its {trees}, walls to its wall, shore rims to its {rim}, the rest to the nearest still colour",
            look.climate.name()
        );
    } else {
        say!(loud, 
            "  colours    {} palette entries used: {} still, {} animated",
            made.colours,
            made.colours - made.animated_colours,
            made.animated_colours
        );
    }
    let room = made.still_room;
    if made.look.is_some() {
    } else if made.identical_colours + made.merged_colours == 0 {
        say!(loud, "             still colours: all exact ({room} entries are free for them)");
    } else {
        say!(loud, 
            "             still colours: {room} entries are free; {} hold a colour another also holds (nothing lost), {} share with a near colour, at most {} apart on the 0-255 scale",
            made.identical_colours, made.merged_colours, made.worst_merge
        );
    }
    if made.animated_colours > 0 && made.look.is_none() {
        let water = &W2_LOOPS[slot.era as usize][0];
        say!(loud, 
            "             animated colours: on this tileset's water loop (entries {}-{}), the 6-step ripple stretched to {} steps",
            water.start(),
            water.end(),
            water.clone().count()
        );
    }
    let mut counts: BTreeMap<TileClass, usize> = BTreeMap::new();
    for c in &made.classes {
        *counts.entry(*c).or_default() += 1;
    }
    for (c, n) in counts {
        say!(loud, "  {n:>4} tiles  {}", c.label());
    }
    if made.look.is_some() {
        say!(loud, "  read back  {checked} tiles match the Warcraft I original pixel for pixel, each pixel in its new colour");
    } else {
        say!(loud, "  read back  {checked} tiles match the Warcraft I original pixel for pixel");
    }
    say!(loud, 
        "  tables     {0}_wall.bin (no rows), {0}_tree.bin ({1}), {0}_rock.bin ({2} rows: tiles that block and never break)",
        slot.tables,
        if made.tree_rows == 0 { "no rows: no trees".to_string() } else { format!("Warcraft I's own table, {} rows: trees can be cut", made.tree_rows) },
        made.rock_rows
    );
    say!(loud, "  also wrote {} (Warcraft I tile -> Warcraft II map tile number)", dir.join("tile-ids.tsv").display());

    // The HD sheet: Warcraft I Remastered's own HD tiles (259 pixels square), shrunk to Warcraft
    // II's 216. Frame n is megatile n + 16 of the files above.
    let w1_sheet = match file {
        "dung" => "Dung",
        "forest" => "Forest",
        _ => "Swamp",
    };
    let hd = atlas::Atlas::read(&root.join("Data").join("hd").join("bgs").join(format!("bgs_{w1_sheet}.json")))?;
    let mut hd_frames = Vec::new();
    for (n, t) in made.tile_of_megatile.iter().enumerate() {
        let frame = hd.frame(&format!("{file}_{t}"))?;
        hd_frames.push((format!("{w2_file}_{n}"), frame.resized(W2_HD_TILE, W2_HD_TILE)));
    }
    // A climate's look in HD: the colours come from the game's own HD sheet of that tileset.
    let hd_look = match &made.look {
        Some(look) => {
            let stock_hd = atlas::Atlas::read(&w2_data.join("Art").join("hd").join("bgs").join(format!("bgs_{hd_name}.json")))?;
            let files = StockFiles::read(&w2_data, slot)?;
            let measured: Vec<(&atlas::Rgba, u8, bool, usize)> = hd_frames
                .iter()
                .zip(&made.tile_of_megatile)
                .filter(|(_, t)| roles[**t] != tiletables::TileRole::Fog)
                .map(|((_, frame), t)| (frame, look.tile_kind[*t], roles[*t] == tiletables::TileRole::Terrain && made.classes[*t] == TileClass::Open, uses[*t]))
                .collect();
            let hd_look = hdwinter::HdClimate::new(&measured, &stock_hd, w2_file, &files.stock())?;
            for ((_, frame), t) in hd_frames.iter_mut().zip(&made.tile_of_megatile) {
                hd_look.paint(frame, look.tile_kind[*t]);
            }
            Some(hd_look)
        }
        None => None,
    };
    let hd_out = dir.join("Art").join("hd").join("bgs").join(format!("bgs_{hd_name}.json"));
    atlas::write_sheet(&hd_out, &hd_frames, W2_HD_COLUMNS)?;
    say!(loud, 
        "  HD sheet   {} frames, {} -> {W2_HD_TILE} pixels, in {} (+ .json)",
        hd_frames.len(),
        hd.frames.values().next().map_or(0, |f| f.w),
        hd_out.with_extension("png").display()
    );

    // The HD water sheet. Both remasters animate HD water the same way: a tile that has water
    // gets a second frame, `<name>_<n>_water`, holding only its land with a soft edge; the game
    // draws moving water underneath and this frame on top. Warcraft I's frames carry over like
    // the tiles do. The sheet has to be written even when there is no water, because the stock
    // one names megatiles that are now other tiles: then it holds one empty frame for Warcraft I
    // tile 0 (the black fog tile, never on a map).
    let water_in = root.join("Data").join("hd").join("bgs").join(format!("bgs_water_{w1_sheet}.json"));
    let mut water_frames = Vec::new();
    if water_in.is_file() {
        let water = atlas::Atlas::read(&water_in)?;
        for (n, t) in made.tile_of_megatile.iter().enumerate() {
            if water.frames.contains_key(&format!("{file}_{t}_water")) {
                let mut frame = water.frame(&format!("{file}_{t}_water"))?.resized(W2_HD_TILE, W2_HD_TILE);
                if let (Some(hd_look), Some(look)) = (&hd_look, &made.look) {
                    hd_look.paint(&mut frame, look.tile_kind[*t]);
                }
                water_frames.push((format!("{w2_file}_{n}_water"), frame));
            }
        }
    }
    let real_water = water_frames.len();
    if water_frames.is_empty() {
        let fog = made.megatile_of[0] - FIRST_MEGATILE;
        water_frames.push((format!("{w2_file}_{fog}_water"), atlas::Rgba::new(W2_HD_TILE, W2_HD_TILE)));
    }
    let water_out = dir.join("Art").join("hd").join("bgs").join(format!("bgs_water_{hd_name}.json"));
    atlas::write_sheet(&water_out, &water_frames, 11)?;
    say!(loud, 
        "  HD water   {} in {} (+ .json)",
        if real_water == 0 { "no water in this tileset: one empty frame".to_string() } else { format!("{real_water} tiles with water") },
        water_out.with_extension("png").display()
    );

    // The classic sheet. The game's own sheet holds terrain, units and fog in one picture; only
    // the terrain frames (`<Folder>/<file>_<n>`, megatile n + 16, 32 pixels square) are repainted,
    // in place, so its JSON stays as it is. The sheet is a picture of palette indexes (its own
    // palette is the forest one, whatever the tileset): the game reads the indexes and applies
    // the tileset's palette itself. So the megatile's indexes go in exactly as they are, and the
    // sheet is written back as an indexed picture with the palette it came with.
    let classic_dir = w2_data.join("Art").join("hd").join("classic");
    let classic_in = classic_dir.join(format!("classic_{}.json", slot.classic));
    let frames = atlas::read_frames(&classic_in)?;
    let mut sheet = atlas::Indexed::read_png(&classic_in.with_extension("png"))?;
    let prefix = format!("{folder}/{w2_file}_");
    let (mut painted, mut blanked) = (0, 0);
    for (name, f) in &frames {
        let Some(n) = name.strip_prefix(&prefix).and_then(|n| n.parse::<usize>().ok()) else { continue };
        if f.w != 32 || f.h != 32 {
            return Err(format!("classic sheet frame {name} is {}x{}, not 32x32", f.w, f.h).into());
        }
        let mega = n + FIRST_MEGATILE;
        let pixels = if mega < made.megatiles() {
            painted += 1;
            made.megatile(mega)
        } else {
            blanked += 1;
            vec![0u8; 32 * 32]
        };
        for y in 0..32 {
            for x in 0..32 {
                sheet.set(f.x + x, f.y + y, pixels[y * 32 + x]);
            }
        }
    }
    if painted != made.megatiles() - FIRST_MEGATILE {
        return Err(format!(
            "the game's classic sheet has {} terrain frames but this tileset needs {}",
            painted + blanked,
            made.megatiles() - FIRST_MEGATILE
        )
        .into());
    }
    let classic_out = dir.join("Art").join("hd").join("classic");
    std::fs::create_dir_all(&classic_out)?;
    sheet.write_png(&classic_out.join(format!("classic_{}.png", slot.classic)))?;
    std::fs::copy(&classic_in, classic_out.join(format!("classic_{}.json", slot.classic)))?;
    std::fs::write(classic_out.join(format!("{w2_file}_mapColors.bin")), made.map_colours())?;
    say!(loud, 
        "  classic    {painted} terrain frames repainted in the game's sheet ({blanked} left over, blanked), in {}",
        classic_out.join(format!("classic_{}.png", slot.classic)).display()
    );
    say!(loud, "  minimap    {} ({} bytes)", classic_out.join(format!("{w2_file}_mapColors.bin")).display(), made.map_colours().len());
    Ok(())
}

/// Copies what `tileset` and `pud` wrote into a test copy of the game. A file the copy already
/// has is first put under `<copy>\stock-backup\Data\...`, once: a backup already there is never
/// overwritten, so it stays the game's own file.
fn install(copy: &Path, tilesets: &[String]) -> Result<(), Box<dyn std::error::Error>> {
    let data = copy.join("x86").join("Data");
    if !data.join("Art").is_dir() {
        return Err(format!("{} does not look like a copy of Warcraft II Remastered (no x86\\Data\\Art)", copy.display()).into());
    }
    let real = [PathBuf::from(DEFAULT_W2), PathBuf::from(format!("{DEFAULT_W2} (stock, parked)"))];
    let same = |a: &Path, b: &Path| a.canonicalize().ok().zip(b.canonicalize().ok()).is_some_and(|(a, b)| a == b);
    if real.iter().any(|r| same(copy, r)) {
        return Err("that is the real install: this command only writes into a test copy".into());
    }
    let put = |from: &Path, rel: &Path| -> Result<bool, Box<dyn std::error::Error>> {
        let to = data.join(rel);
        let backup = copy.join("stock-backup").join("Data").join(rel);
        let mut backed_up = false;
        if to.is_file() && !backup.exists() {
            std::fs::create_dir_all(backup.parent().unwrap())?;
            std::fs::copy(&to, &backup)?;
            backed_up = true;
        }
        std::fs::create_dir_all(to.parent().unwrap())?;
        std::fs::copy(from, &to).map_err(|e| format!("{}: {e}", to.display()))?;
        Ok(backed_up)
    };
    for name in tilesets {
        if name == "icons" {
            let built = PathBuf::from("out").join("icons").join("Art");
            let files: Vec<PathBuf> = ["hd", "classic"]
                .iter()
                .flat_map(|kind| ["Portrait-face.png", "Portrait-mask.png"].map(|f| Path::new(kind).join("HUD").join(f)))
                .collect();
            if let Some(missing) = files.iter().find(|f| !built.join(f).is_file()) {
                return Err(format!("{} is missing: run `w1r-port icons` first", built.join(missing).display()).into());
            }
            let mut backed_up = 0;
            for f in &files {
                backed_up += put(&built.join(f), &Path::new("Art").join(f))? as usize;
            }
            println!("icons: {} portrait sheets into the copy ({backed_up} of the copy's own files kept in stock-backup)", files.len());
            continue;
        }
        let file = match name.as_str() {
            "forest" => "forest",
            "swamp" => "swamp",
            "dungeon" | "dung" => "dung",
            "winter" => "winter",
            "wasteland" => "wasteland",
            _ => return Err(format!("'{name}' is not a Warcraft I tileset: use forest, swamp, dungeon, winter or wasteland").into()),
        };
        let slot = slot_named(default_slot(file))?;
        let built = PathBuf::from("out").join("w2-tileset").join(file).join("Art");
        let bgs = Path::new("bgs").join(slot.folder);
        let (hd, classic) = (Path::new("hd").join("bgs"), Path::new("hd").join("classic"));
        let mut files: Vec<PathBuf> = ["vr4", "vx4", "cv4", "ppl"].iter().map(|e| bgs.join(format!("{}.{e}", slot.file))).collect();
        files.extend(["wall", "tree", "rock"].iter().map(|t| bgs.join(format!("{}_{t}.bin", slot.tables))));
        for ext in ["png", "json"] {
            files.push(hd.join(format!("bgs_{}.{ext}", slot.hd)));
            files.push(hd.join(format!("bgs_water_{}.{ext}", slot.hd)));
            files.push(classic.join(format!("classic_{}.{ext}", slot.classic)));
        }
        files.push(classic.join(format!("{}_mapColors.bin", slot.file)));
        if let Some(missing) = files.iter().find(|f| !built.join(f).is_file()) {
            return Err(format!("{} is missing: run `w1r-port tileset {name}` first", built.join(missing).display()).into());
        }
        let mut backed_up = 0;
        for f in &files {
            backed_up += put(&built.join(f), &Path::new("Art").join(f))? as usize;
        }
        println!(
            "{name}: {} files into the copy's {} place ({backed_up} of the copy's own files kept in stock-backup)",
            files.len(),
            slot.name
        );
    }
    // The folder names start with "0" so they sort first: the loader's map list only holds the
    // first 4000 maps in folder order.
    for (from, folder) in [("maps", "0 Warcraft I port"), ("fan-maps", "0 Warcraft I fan levels")] {
        let maps = PathBuf::from("out").join(from);
        let to = copy.join("x86").join("Maps").join(folder);
        let mut count = 0;
        if maps.is_dir() {
            std::fs::create_dir_all(&to)?;
            for entry in std::fs::read_dir(&maps)? {
                let path = entry?.path();
                if path.extension().is_some_and(|x| x.eq_ignore_ascii_case("pud")) {
                    let target = to.join(path.file_name().unwrap());
                    std::fs::copy(&path, &target)?;
                    // the map's data file goes with it; one left from an older map would only be refused
                    let (data, data_target) = (path.with_extension(mapdata::EXTENSION), target.with_extension(mapdata::EXTENSION));
                    if data.is_file() {
                        std::fs::copy(&data, &data_target)?;
                    } else if data_target.is_file() {
                        std::fs::remove_file(&data_target)?;
                    }
                    count += 1;
                }
            }
        }
        println!("{from}: {count} into {}", to.display());
    }
    Ok(())
}

/// What the map writer needs, whether it comes from one of the game's level files or from a
/// saved game of the 1994 game.
struct MapSource {
    /// Goes into the map's description and its file name ("W1 <name>.pud").
    name: String,
    tileset_name: &'static str,
    terrain: Terrain,
    placed: Placement,
    race: [u16; 2],
    gold: [u32; 5],
    lumber: [u32; 5],
    /// Things worth telling whoever runs the tool, printed after the map is written.
    notes: Vec<String>,
    /// The folder under `out` the map goes to when no path is given.
    folder: &'static str,
    /// For a saved game: where a cell's own passability says something else than its tile
    /// usually means, follow the cell. Fan levels were made with an editor that could put any
    /// tile anywhere and switch any cell between passable and impassable by hand.
    trust_passability: bool,
    /// What only a level file says, for the map data file. A saved game has none of it.
    orders: Option<Orders>,
    /// How many cells a building may be moved off blocked ground.
    reach: usize,
}

/// A level's goal and how its computer attacks.
struct Orders {
    goal: Goal,
    routes: Vec<Route>,
    /// Of players 1, 2 and 3.
    attack_sizes: [AttackSize; 3],
    plan: Option<Plan>,
}

fn source_from_level(root: &Path, level_name: &str, variant: usize) -> Result<MapSource, Box<dyn std::error::Error>> {
    let l = load(root, level_name)?;
    check_variant(&l.level, variant)?;
    let tileset_name = match l.level.tileset_vmx {
        176 => "forest",
        179 => "swamp",
        182 => "dungeon",
        other => return Err(format!("resource {other} is not a tileset this tool knows").into()),
    };
    // A custom map has several possible starts (the game picks one each time it is played). Each
    // becomes a map of its own, named by its start, counted from 1.
    let name = if l.level.variants() > 1 { format!("{level_name} start {}", variant + 1) } else { level_name.to_string() };
    Ok(MapSource {
        name,
        tileset_name,
        placed: l.level.placement(variant),
        race: l.level.race,
        gold: l.level.gold,
        lumber: l.level.lumber,
        terrain: l.terrain,
        notes: Vec::new(),
        folder: "maps",
        trust_passability: false,
        reach: BLOCKED_REACH,
        orders: Some(Orders {
            goal: Goal { flags: l.level.goal_flags, rescue_count: l.level.rescue_count },
            routes: l.level.routes,
            attack_sizes: l.level.attack_sizes,
            plan: l.level.plan,
        }),
    })
}

/// Writes every level, and every start of every custom map, as maps. One that fails does not
/// stop the rest; the failures are listed at the end.
fn make_all(root: &Path, w2: &Path, stock_units: bool) -> Result<(), Box<dyn std::error::Error>> {
    let (mut written, mut failed) = (0, Vec::new());
    for name in level_names(root)? {
        let starts = match load(root, &name) {
            Ok(l) => l.level.variants(),
            Err(e) => {
                failed.push(format!("{name}: {e}"));
                continue;
            }
        };
        for variant in 0..starts {
            let made = source_from_level(root, &name, variant).and_then(|source| make_pud(root, source, None, w2, None, stock_units, false));
            match made {
                Ok(()) => written += 1,
                Err(e) => failed.push(format!("{name}, start {}: {e}", variant + 1)),
            }
        }
    }
    println!();
    println!("{written} maps written, {} failed", failed.len());
    for f in &failed {
        println!("  FAILED  {f}");
    }
    Ok(())
}

/// A short fingerprint of a file's bytes (FNV-1a, 16 bits shown), so two fan levels with the same
/// title get different map names. Warcraft II finds a map by its file name.
fn short_fingerprint(bytes: &[u8]) -> String {
    let hash = bytes.iter().fold(0x811C_9DC5u32, |h, b| (h ^ *b as u32).wrapping_mul(0x0100_0193));
    format!("{:04x}", hash & 0xFFFF)
}

/// Reading a saved game needs the game's own numbers (a unit below its full hit points is
/// counted as wounded), so it needs the game installed as every other command does.
fn read_save(root: &Path, path: &Path) -> Result<(Save, String), Box<dyn std::error::Error>> {
    let bytes = std::fs::read(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let save = Save::parse(&bytes, &Numbers::load(root)?)?;
    Ok((save, short_fingerprint(&bytes)))
}

fn source_from_save(root: &Path, path: &Path) -> Result<MapSource, Box<dyn std::error::Error>> {
    let (save, fingerprint) = read_save(root, path)?;
    let tileset_name = save.tileset_name()?;
    // a title is free text: keep what a file name may hold, and no dot or space at the end
    let title: String = save.title.chars().map(|c| if c.is_ascii_alphanumeric() || " -_'!&()".contains(c) { c } else { ' ' }).collect();
    let title = title.split_whitespace().collect::<Vec<_>>().join(" ");
    let mut notes = Vec::new();
    if save.stacked > 0 {
        notes.push(format!(
            "{} units stand on a cell where the save's own map shows another unit (stacked with the editor, or inside a building): see the piles and sizes lines for where they go",
            save.stacked
        ));
    }
    if save.wounded > 0 {
        notes.push(format!("{} units were below full hit points in the save: a Warcraft II map starts everything at full", save.wounded));
    }
    if save.unreadable > 0 {
        notes.push(format!("{} records in use could not be read as a unit and were left out", save.unreadable));
    }
    if save.bodies + save.dead > 0 {
        notes.push(format!(
            "the dead are left out (bodies lying on the map: {}, units dying or already gone: {})",
            save.bodies, save.dead
        ));
    }
    if save.reminders > 0 {
        notes.push(format!(
            "{} records are a computer side's reminders of units it had lost and meant to replace: nothing stood on the map for them, so they are left out",
            save.reminders
        ));
    }
    Ok(MapSource {
        name: format!("fan {} {fingerprint}", if title.is_empty() { "untitled" } else { &title }),
        tileset_name,
        placed: Placement { units: save.units, roads: Vec::new(), walls: Vec::new() },
        race: save.race,
        gold: save.gold,
        lumber: save.lumber,
        terrain: save.terrain,
        notes,
        folder: "fan-maps",
        trust_passability: true,
        reach: BLOCKED_REACH,
        orders: None,
    })
}

/// Prints what a saved game holds.
fn save_info(root: &Path, path: &Path) -> Result<(), Box<dyn std::error::Error>> {
    let (save, fingerprint) = read_save(root, path)?;
    println!("{}  (saved game of the 1994 game, fingerprint {fingerprint})", path.display());
    println!("  title      {:?}", save.title);
    println!(
        "  tileset    numbers {:?}: {}",
        save.tileset_numbers,
        save.tileset_name().map_or_else(|e| e.to_string(), |n| n.to_string())
    );
    println!("  sides      player 0 {}, player 1 {}", race_name(save.race[0]), race_name(save.race[1]));
    for p in 0..5 {
        if save.gold[p] != 0 || save.lumber[p] != 0 || save.units.iter().any(|u| u.player as usize == p) {
            println!("  player {p}   gold {}  lumber {}", save.gold[p], save.lumber[p]);
        }
    }
    println!(
        "  units      {} of at most {} ({} stacked on another's cell, {} below full hit points, {} unreadable)",
        save.units.len(),
        w1_formats::save::MAX_UNITS,
        save.stacked,
        save.wounded,
        save.unreadable
    );
    println!(
        "  the dead   bodies lying on the map: {}, units dying or already gone: {}, a computer side's reminders of lost units: {} (none of them is among the units)",
        save.bodies, save.dead, save.reminders
    );
    let mut counts: BTreeMap<(u8, u8), usize> = BTreeMap::new();
    for u in &save.units {
        *counts.entry((u.player, u.kind)).or_default() += 1;
    }
    for ((player, kind), n) in counts {
        println!("    player {player}: {n} x {} (type {kind})", unit_name(kind));
    }
    for u in save.units.iter().filter(|u| u.kind == GOLD_MINE) {
        println!("    gold mine at tile {},{}: {} gold", u.x / 2, u.y / 2, u.gold().unwrap_or(0));
    }
    let roads = save.terrain.passability.iter().filter(|v| **v & 0x3 != 0).count();
    let walls = save.terrain.passability.iter().filter(|v| **v & 0xC != 0).count();
    println!("  map        64x64, {roads} road cells and {walls} wall cells already laid in the map's tiles");
    Ok(())
}

/// Writes a level as a Warcraft II map: Warcraft I's terrain tile for tile (it needs the
/// tileset from `tileset` in the game to look right), and stock Warcraft II units standing in
/// for Warcraft I's.
fn make_pud(
    root: &Path,
    source: MapSource,
    slot: Option<&str>,
    w2: &Path,
    out: Option<PathBuf>,
    stock_units: bool,
    fighting_critter: bool,
) -> Result<(), Box<dyn std::error::Error>> {
    let (level_name, tileset_name) = (source.name.as_str(), source.tileset_name);
    let numbers = Numbers::load(root)?;
    let footprint = |kind: u8| numbers.footprint(kind);
    let stats = |kind: u8| numbers.stats(kind);
    let slot = slot_named(slot.unwrap_or(default_slot(tileset_name)))?;
    let w2_data = w2_data_dir(w2);
    let built = build_tileset(root, tileset_name, slot, &w2_data)?;

    // Borrow the stock unit and upgrade rules from one of the player's own maps.
    let mut candidates: Vec<PathBuf> = std::fs::read_dir(w2_data.join("Maps"))
        .map_err(|e| format!("{}: {e}", w2_data.join("Maps").display()))?
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.extension().is_some_and(|x| x.eq_ignore_ascii_case("pud")))
        .collect();
    candidates.sort();
    let mut template = None;
    for path in candidates {
        if let Ok(map) = Pud::parse(&std::fs::read(&path)?) {
            if map.get(b"VER ") == Some(&[0x11, 0][..]) && map.get(b"UDTA").is_some_and(|u| u.len() == 5696 && u[0] == 1) {
                template = Some((path, map));
                break;
            }
        }
    }
    let (template_path, mut map) = template.ok_or("no usable map found in the Warcraft II Maps folder to borrow the stock rules from")?;

    // Terrain: the map's tile, its movement value and its action value, cell by cell.
    let cells = MAP_SIZE * MAP_SIZE;
    let (mut mtxm, mut sqm, mut regm) = (Vec::with_capacity(cells), Vec::with_capacity(cells), Vec::with_capacity(cells));
    let (mut never_shown, mut disagree, mut missing) = (0, 0, 0);
    // A saved game can hold a tile number the tileset does not have (one of the 45 fan levels
    // does, on one cell). Such a cell is drawn as the map's commonest open tile.
    let classes = &built.made.classes;
    let mut open_counts: BTreeMap<usize, usize> = BTreeMap::new();
    for t in source.terrain.tiles.iter().map(|t| (*t & 0x7FF) as usize) {
        if classes.get(t) == Some(&TileClass::Open) {
            *open_counts.entry(t).or_default() += 1;
        }
    }
    let plain_ground = open_counts.iter().max_by_key(|(_, n)| **n).map(|(t, _)| *t);
    for i in 0..cells {
        let mut tile = (source.terrain.tiles[i] & 0x7FF) as usize;
        if tile >= classes.len() {
            missing += 1;
            tile = match (source.trust_passability, plain_ground) {
                (true, Some(ground)) => ground,
                _ => return Err(format!("tile {tile} is past the tileset").into()),
            };
        }
        let class = classes[tile];
        if !class.can_appear() {
            never_shown += 1;
        }
        let (mut movement, mut action) = (class.movement(), class.action());
        // Warcraft I's own value for the cell: walkable unless water (64), blocked (128) or a wall or door (4, 8)
        let own = source.terrain.passability[i];
        let own_walkable = own & 0xCC == 0;
        if own_walkable != class.walkable() {
            disagree += 1;
            if source.trust_passability {
                // The action value stays "land" for a cell blocked by hand: "rock" would promise
                // the game a rock tile there (see `W2Tileset::convert`).
                (movement, action) = match (own_walkable, own & 0x40 != 0, own & 0x10 != 0) {
                    (true, _, true) => (0x0011, 0x4000),
                    (true, _, false) => (0x0001, 0x4000),
                    (false, true, _) => (0x0040, 0x0000),
                    (false, false, _) => (0x0081, 0x4000),
                };
            }
        }
        mtxm.push(built.made.tile_ids[tile]);
        sqm.push(movement);
        regm.push(action);
    }

    // Roads. The level lists them as runs; the game lays a run cell by cell and gives every road
    // cell the piece that fits which of its four neighbours are road too (`ROAD_PIECE`). It only
    // changes the low bits of the cell's passability, so a road on ground that blocks would stay
    // blocked: those cells keep their own values here too.
    let placed = &source.placed;
    let mut is_road = vec![false; cells];
    for run in &placed.roads {
        for (x, y) in run.cells() {
            if x < MAP_SIZE && y < MAP_SIZE {
                is_road[y * MAP_SIZE + x] = true;
            }
        }
    }
    let (mut road_cells, mut road_on_blocked) = (0, 0);
    for i in 0..cells {
        if !is_road[i] {
            continue;
        }
        let (x, y) = ((i % MAP_SIZE) as i32, (i / MAP_SIZE) as i32);
        let road_at = |dx: i32, dy: i32| {
            let (nx, ny) = (x + dx, y + dy);
            (0..MAP_SIZE as i32).contains(&nx) && (0..MAP_SIZE as i32).contains(&ny) && is_road[ny as usize * MAP_SIZE + nx as usize]
        };
        let neighbours = road_at(0, -1) as usize | (road_at(-1, 0) as usize) << 1 | (road_at(1, 0) as usize) << 2 | (road_at(0, 1) as usize) << 3;
        let row = built
            .road
            .rows
            .get(tiletables::ROAD_PIECE[neighbours] as usize)
            .map(|r| (r[0] & 0x0FFF) as usize)
            .filter(|r| *r >= 1)
            .ok_or("the road table has no row for a road piece")?;
        let tile = built.road_first + row - 1;
        let class = *built.made.classes.get(tile).ok_or_else(|| format!("road tile {tile} is past the tileset"))?;
        mtxm[i] = built.made.tile_ids[tile];
        road_cells += 1;
        if sqm[i] & 0x00C0 != 0 {
            road_on_blocked += 1;
        } else {
            sqm[i] = class.movement();
            regm[i] = class.action();
        }
    }

    // Walls. Listed as runs like the roads and laid by the same walker; each wall cell gets the
    // piece that fits which of its four neighbours are wall too (`WALL_PIECE`, a row of the wall
    // table; the wall tiles come straight after the ten fog tiles). They are written as terrain
    // that blocks. Warcraft I's walls can be knocked down; these cannot yet.
    let mut is_wall = vec![false; cells];
    for run in &placed.walls {
        for (x, y) in run.cells() {
            if x < MAP_SIZE && y < MAP_SIZE {
                is_wall[y * MAP_SIZE + x] = true;
            }
        }
    }
    let mut wall_cells = 0;
    for i in 0..cells {
        if !is_wall[i] {
            continue;
        }
        let (x, y) = ((i % MAP_SIZE) as i32, (i / MAP_SIZE) as i32);
        let wall_at = |dx: i32, dy: i32| {
            let (nx, ny) = (x + dx, y + dy);
            (0..MAP_SIZE as i32).contains(&nx) && (0..MAP_SIZE as i32).contains(&ny) && is_wall[ny as usize * MAP_SIZE + nx as usize]
        };
        let neighbours = wall_at(0, -1) as usize | (wall_at(-1, 0) as usize) << 1 | (wall_at(1, 0) as usize) << 2 | (wall_at(0, 1) as usize) << 3;
        let row = built
            .wall
            .rows
            .get(tiletables::WALL_PIECE[neighbours] as usize)
            .map(|r| (r[0] & 0x0FFF) as usize)
            .filter(|r| *r >= 1)
            .ok_or("the wall table has no row for a wall piece")?;
        let tile = tiletables::FOG_TILES + row - 1;
        let class = *built.made.classes.get(tile).ok_or_else(|| format!("wall tile {tile} is past the tileset"))?;
        mtxm[i] = built.made.tile_ids[tile];
        sqm[i] = class.movement();
        regm[i] = class.action();
        wall_cells += 1;
    }

    // Players. Warcraft I's player 0 is the person. Player 4 holds neutral things: gold mines go
    // to Warcraft II's neutral slot, anything else (Lothar, the wounded) to a rescue slot.
    let used: Vec<bool> = (0..4).map(|p| placed.units.iter().any(|u| u.player == p)).collect();
    let rescue_slot = (2..8u8).find(|s| !used.get(*s as usize).copied().unwrap_or(false)).unwrap_or(7);
    let owner = |player: u8, kind: u8| match (player, kind) {
        (_, GOLD_MINE) => pud::NEUTRAL_SLOT,
        (4, _) => rescue_slot,
        (p, _) => p,
    };
    let mut owners = [pud::OWNER_NOBODY; 16];
    let mut sides = [0u8; 16];
    let mut ai = [0u8; 16];
    owners[pud::NEUTRAL_SLOT as usize] = pud::OWNER_NEUTRAL;
    sides[pud::NEUTRAL_SLOT as usize] = 2;
    let race = |p: usize| if p == 0 { source.race[0] as u8 } else { source.race[1] as u8 };
    for p in 0..4 {
        if p == 0 || used[p] {
            owners[p] = if p == 0 { pud::OWNER_PERSON } else { pud::OWNER_COMPUTER };
            sides[p] = race(p);
            // 0 is the attacking computer, 1 the one that only defends: a side with no buildings
            // (dungeon creatures) defends.
            if p != 0 && !placed.units.iter().any(|u| u.player as usize == p && u.kind >= 32) {
                ai[p] = 1;
            }
        }
    }
    let rescued = placed.units.iter().any(|u| u.player == 4 && u.kind != GOLD_MINE);
    if rescued {
        owners[rescue_slot as usize] = pud::OWNER_RESCUE;
        sides[rescue_slot as usize] = race(0);
    }
    let word_list = |name: &[u8; 4]| -> Vec<u16> {
        map.get(name).map(|b| b.as_chunks::<2>().0.iter().map(|c| u16::from_le_bytes(*c)).collect()).unwrap_or_else(|| vec![0; 16])
    };
    let (mut gold, mut lumber) = (word_list(b"SGLD"), word_list(b"SLBR"));
    for p in 0..4 {
        gold[p] = source.gold[p].min(u16::MAX as u32) as u16;
        lumber[p] = source.lumber[p].min(u16::MAX as u32) as u16;
    }

    // Units.
    let mut units = Vec::new();
    let mut taken = vec![false; cells];
    let mut stand_ins: BTreeMap<u8, (usize, &'static str, bool)> = BTreeMap::new();
    let mut skipped: BTreeMap<u8, usize> = BTreeMap::new();
    // A stand-in can cover more cells than the Warcraft I building it stands for: Warcraft II's
    // Town Hall is 4 x 4 where Warcraft I's is 3 x 3. Seen in the game on 2026-11-27 ("Lands
    // End"): the player's Town Hall was simply not there when the level started. Moving the
    // Peasant and the Archer that stood against it did not bring it back. What the bigger hall
    // also reached onto was road, and road cells are written as "no building here": the game
    // leaves out a building that stands on such a cell. (Mission 1's hall, which appears, reaches
    // onto open ground only.) So the ground under every building is made buildable, the road
    // picture staying as it is. Buildings are placed first, by the size the
    // stand-in really has (read from the borrowed map's own unit data), moved up or left a cell
    // where that keeps them clear of other buildings and of ground nothing can stand on; then
    // the men, and a man who would stand inside a building goes to the nearest free cell.
    let mut stock_units_data = map.get(b"UDTA").ok_or("the borrowed map has no unit data")?.to_vec();
    let stock_sizes = pud::UnitData(&mut stock_units_data);
    stock_sizes.check_stock()?;
    // A building that is Warcraft I's own in Warcraft II (not one standing in for another) keeps
    // Warcraft I's ground: the Town Hall 3 x 3 where Warcraft II's is 4 x 4, the Blacksmith 2 x 2
    // where Warcraft II's is 3 x 3 (Maxx444, 2026-12-06). The map's own unit data says so, further
    // down; with `--stock-units` nothing is changed and the stand-in's size stands.
    let own_ground: BTreeMap<u8, (usize, usize)> = (32..52u8)
        .filter(|_| !stock_units)
        .filter_map(|kind| match pud::stand_in(kind) {
            Some((w2_unit, _, true)) if stock_sizes.size(w2_unit) != footprint(kind) => Some((w2_unit, footprint(kind))),
            _ => None,
        })
        .collect();
    let w2_size = |w2_unit: u8| {
        let (w, h) = own_ground.get(&w2_unit).copied().unwrap_or_else(|| stock_sizes.size(w2_unit));
        (w.max(1), h.max(1))
    };
    let mut built_on = vec![false; cells];
    let mut where_now: Vec<Option<(usize, usize)>> = vec![None; placed.units.len()];
    // buildings that reach onto ground nothing can stand on: the game may leave them out
    let mut on_bad_ground = vec![false; placed.units.len()];
    let (mut grown, mut shifted, mut crowded, mut moved_men) = (0usize, 0usize, 0usize, 0usize);
    let mut no_room: BTreeMap<u8, usize> = BTreeMap::new();
    let mut on_roads = 0usize;
    // Buildings whose stand-in has Warcraft I's own size go first, exactly where they stand, so
    // that a building that has grown finds its place around them and not the other way round.
    let buildings = |same_size: bool| {
        let w2_size = &w2_size;
        placed.units.iter().enumerate().filter(move |(_, u)| {
            u.kind >= 32 && pud::stand_in(u.kind).is_some_and(|(kind, _, _)| (w2_size(kind) == footprint(u.kind)) == same_size)
        })
    };
    let mut stacked_buildings = 0usize;
    let (mut off_blocked_buildings, mut still_blocked_buildings) = (0usize, 0usize);
    for (n, u) in buildings(true).chain(buildings(false)) {
        let Some((kind, _, _)) = pud::stand_in(u.kind) else { continue };
        let (x, y) = ((u.x / 2) as usize, (u.y / 2) as usize);
        let (w1w, w1h) = footprint(u.kind);
        let (w, h) = w2_size(kind);
        // how good a place is: None if it runs off the map or onto another building, else the
        // number of cells on ground nothing can stand on (water, trees, rock: fewer is better)
        let fit = |px: usize, py: usize| -> Option<usize> {
            if px + w > MAP_SIZE || py + h > MAP_SIZE {
                return None;
            }
            let cells_of = (py..py + h).flat_map(|cy| (px..px + w).map(move |cx| cy * MAP_SIZE + cx));
            let mut bad_ground = 0;
            for i in cells_of {
                if built_on[i] {
                    return None;
                }
                // cells the Warcraft I building itself covers are fine whatever the tile says
                let (cx, cy) = (i % MAP_SIZE, i / MAP_SIZE);
                let own = cx >= x && cx < x + w1w && cy >= y && cy < y + w1h;
                if !own && sqm[i] & 0x00C0 != 0 {
                    bad_ground += 1;
                }
            }
            Some(bad_ground)
        };
        // Warcraft II leaves out a building any of whose cells is blocked, its own cells too (seen
        // in the logs of 2026-12-29: the gold mines of Human 2 and Orc 1, each on one or more
        // tree cells, were not there; no other unit of those maps stands on one). Stock maps never
        // put one there. So where the building's own ground is not all open, it goes to the
        // nearest place within `reach` cells (three unless asked) where every cell is.
        let all_open = |px: usize, py: usize| -> bool {
            px + w <= MAP_SIZE
                && py + h <= MAP_SIZE
                && (py..py + h).all(|cy| (px..px + w).all(|cx| !built_on[cy * MAP_SIZE + cx] && sqm[cy * MAP_SIZE + cx] & 0x00C0 == 0))
        };
        let mut best: Option<(usize, usize, usize, usize)> = None; // (bad ground, shift, x, y)
        for dy in 0..=h.saturating_sub(w1h) {
            for dx in 0..=w.saturating_sub(w1w) {
                if dx > x || dy > y {
                    continue;
                }
                if let Some(bad) = fit(x - dx, y - dy) {
                    if best.is_none_or(|b| (bad, dx + dy) < (b.0, b.1)) {
                        best = Some((bad, dx + dy, x - dx, y - dy));
                    }
                }
            }
        }
        if best.is_some_and(|(_, _, px, py)| !all_open(px, py)) {
            let r = source.reach as i32;
            let near = (-r..=r)
                .flat_map(|dy| (-r..=r).map(move |dx| (dx, dy)))
                .filter_map(|(dx, dy)| Some(((x as i32 + dx).try_into().ok()?, (y as i32 + dy).try_into().ok()?, dx.abs().max(dy.abs()) + dx.abs() + dy.abs())))
                .filter(|&(px, py, _): &(usize, usize, i32)| all_open(px, py))
                .min_by_key(|&(px, py, d)| (d, py, px));
            if let Some((px, py, _)) = near {
                best = Some((0, 0, px, py));
                off_blocked_buildings += 1;
            } else if best.is_some() {
                // nowhere near is all open: it stays, and the game may leave it out
                on_bad_ground[n] = true;
                still_blocked_buildings += 1;
            }
        }
        let (px, py) = match best {
            Some((bad, shift, px, py)) => {
                if bad > 0 {
                    crowded += 1;
                    on_bad_ground[n] = true;
                }
                if shift > 0 {
                    shifted += 1;
                }
                (px, py)
            }
            // a building of Warcraft I's own size that overlaps another was like that in the
            // level itself (the fan editor allowed it)
            None if (w, h) == (w1w, w1h) => {
                stacked_buildings += 1;
                (x, y)
            }
            None => {
                *no_room.entry(u.kind).or_default() += 1;
                (x, y)
            }
        };
        if (w, h) != (w1w, w1h) {
            grown += 1;
        }
        let mut on_road = false;
        for cy in py..(py + h).min(MAP_SIZE) {
            for cx in px..(px + w).min(MAP_SIZE) {
                let i = cy * MAP_SIZE + cx;
                built_on[i] = true;
                taken[i] = true;
                // walkable but "no building here" (a road, a bridge end): plain land instead
                if sqm[i] == 0x0011 {
                    sqm[i] = 0x0001;
                    on_road = true;
                }
            }
        }
        if on_road {
            on_roads += 1;
        }
        where_now[n] = Some((px, py));
    }
    // One man per cell. Seen in the game on 2026-11-28: where a map puts several men on one cell
    // (the 1995 editor allowed it, and level makers piled up dozens), Warcraft II keeps one and
    // drops the rest without a word. So the first man on a cell stays, and each further one goes
    // to the nearest free cell he could walk to from there, which keeps a pile inside the walls
    // or on the island its maker put it on.
    let mut men_on = vec![false; cells];
    let open = |i: usize| sqm[i] & 0x00C0 == 0;
    let mut waiting: Vec<(usize, usize, bool)> = Vec::new(); // (unit, cell, was inside a building)
    for (n, u) in placed.units.iter().enumerate().filter(|(_, u)| u.kind < 32) {
        if pud::stand_in(u.kind).is_none() {
            continue;
        }
        let at = (u.y / 2) as usize * MAP_SIZE + (u.x / 2) as usize;
        // a man on a blocked cell (trees, rock, water) is left out by Warcraft II, as a pile is
        // (the Ogre of Orc 4 on a tree, seen 2026-12-29): he goes to the nearest free cell too
        if built_on[at] || men_on[at] || !open(at) {
            waiting.push((n, at, built_on[at]));
            continue;
        }
        men_on[at] = true;
        taken[at] = true;
        where_now[n] = Some((at % MAP_SIZE, at / MAP_SIZE));
    }
    let (mut spread, mut no_cell, mut off_blocked_men) = (0usize, 0usize, 0usize);
    for (n, from, inside) in waiting {
        let (x, y) = ((from % MAP_SIZE) as i32, (from / MAP_SIZE) as i32);
        // walk outwards from the pile, cell by cell, through open ground only
        let mut found = None;
        if !inside {
            let mut seen = vec![false; cells];
            let mut queue = std::collections::VecDeque::from([from]);
            seen[from] = true;
            while let Some(i) = queue.pop_front() {
                if !men_on[i] && !built_on[i] && open(i) {
                    found = Some(i);
                    break;
                }
                let (cx, cy) = ((i % MAP_SIZE) as i32, (i / MAP_SIZE) as i32);
                for (dx, dy) in [(0, -1), (-1, 0), (1, 0), (0, 1), (-1, -1), (1, -1), (-1, 1), (1, 1)] {
                    let (nx, ny) = (cx + dx, cy + dy);
                    if nx < 0 || ny < 0 || nx >= MAP_SIZE as i32 || ny >= MAP_SIZE as i32 {
                        continue;
                    }
                    let j = ny as usize * MAP_SIZE + nx as usize;
                    if !seen[j] && !built_on[j] && open(j) {
                        seen[j] = true;
                        queue.push_back(j);
                    }
                }
            }
        }
        // a man inside a building, or a pile with no free ground it can reach: the nearest free
        // open cell as the crow flies
        let found = found.or_else(|| {
            (0..cells)
                .filter(|i| !built_on[*i] && !men_on[*i] && open(*i))
                .min_by_key(|i| ((i % MAP_SIZE) as i32 - x).pow(2) + ((i / MAP_SIZE) as i32 - y).pow(2))
        });
        let at = match found {
            Some(at) => {
                if inside {
                    moved_men += 1;
                } else if !open(from) && !men_on[from] {
                    off_blocked_men += 1;
                } else {
                    spread += 1;
                }
                at
            }
            None => {
                no_cell += 1;
                from
            }
        };
        men_on[at] = true;
        taken[at] = true;
        where_now[n] = Some((at % MAP_SIZE, at / MAP_SIZE));
    }
    // For the map data file: every unit again, with where Warcraft I has it and what is known of it.
    let mut listed: Vec<Placed> = Vec::new();
    let mut left_out: Vec<LeftOut> = Vec::new();
    let mut covered_by = vec![0usize; cells];
    let covers = |at: (u8, u8), w1_kind: u8, w2_kind: u8| {
        let (w, h) = if w1_kind < 32 { (1, 1) } else { w2_size(w2_kind) };
        let (x, y) = (at.0 as usize, at.1 as usize);
        (y..(y + h).min(MAP_SIZE)).flat_map(move |cy| (x..(x + w).min(MAP_SIZE)).map(move |cx| cy * MAP_SIZE + cx))
    };
    for (n, u) in placed.units.iter().enumerate() {
        let w1_at = (u.x / 2, u.y / 2);
        let Some((kind, name, same)) = pud::stand_in(u.kind) else {
            left_out.push(LeftOut { slot: owner(u.player, u.kind), w1_kind: u.kind, at: w1_at });
            *skipped.entry(u.kind).or_default() += 1;
            continue;
        };
        let (x, y) = where_now[n].unwrap_or(((u.x / 2) as usize, (u.y / 2) as usize));
        let value = if u.kind == GOLD_MINE { (u.gold().unwrap_or(30_000) / 2500).max(1) as u16 } else { 1 };
        let (at, slot) = ((x as u8, y as u8), owner(u.player, u.kind));
        covers(at, u.kind, kind).for_each(|i| covered_by[i] += 1);
        let keep = owners[slot as usize] == pud::OWNER_COMPUTER && mapdata::computer_keeps(u.kind);
        listed.push(Placed { index: units.len() as u16, slot, w1_kind: u.kind, w2_kind: kind, at, w1_at, keep, doubtful: on_bad_ground[n] });
        units.push(PudUnit { x: x as u16, y: y as u16, kind, owner: owner(u.player, u.kind), value });
        stand_ins.entry(u.kind).or_insert((0, name, same)).0 += 1;
    }
    // Every slot in use needs a start location: the free walkable cell nearest its first unit.
    let mut starts = Vec::new();
    for slot_number in 0..16u8 {
        if !matches!(owners[slot_number as usize], pud::OWNER_PERSON | pud::OWNER_COMPUTER | pud::OWNER_RESCUE) {
            continue;
        }
        let Some(first) = units.iter().find(|u| u.owner == slot_number) else { continue };
        let (fx, fy) = (first.x as i32, first.y as i32);
        let mut best: Option<(i32, usize)> = None;
        for i in 0..cells {
            if taken[i] || sqm[i] != 0x0001 {
                continue;
            }
            let d = ((i % MAP_SIZE) as i32 - fx).pow(2) + ((i / MAP_SIZE) as i32 - fy).pow(2);
            if best.is_none_or(|b| d < b.0) {
                best = Some((d, i));
            }
        }
        let cell = best.ok_or("no free cell for a start location")?.1;
        taken[cell] = true;
        let kind = if sides[slot_number as usize] == 1 { pud::UNIT_START_ORC } else { pud::UNIT_START_HUMAN };
        starts.push(PudUnit { x: (cell % MAP_SIZE) as u16, y: (cell / MAP_SIZE) as u16, kind, owner: slot_number, value: 0 });
    }
    for p in &mut listed {
        // the start locations come first in the map's list
        p.index += starts.len() as u16;
        p.doubtful |= covers(p.at, p.w1_kind, p.w2_kind).any(|i| covered_by[i] > 1);
    }
    starts.extend(units);

    // Unit numbers. Each Warcraft II unit that stands in for a Warcraft I one gets that unit's
    // hit points, armor, damage, range, cost and build time, in the map's own unit data. Where
    // several Warcraft I types share one stand-in, a type that is on this map wins (so a dungeon
    // full of Ogres gets the Ogre's numbers, not the Raider's), then the lowest type.
    let mut unit_changes: Vec<String> = Vec::new();
    if !stock_units {
        let mut udta = map.get(b"UDTA").ok_or("the borrowed map has no unit data")?.to_vec();
        let mut data = pud::UnitData(&mut udta);
        data.check_stock()?;
        let on_map = |kind: u8| placed.units.iter().any(|u| u.kind == kind);
        let mut chosen: BTreeMap<u8, u8> = BTreeMap::new();
        for kind in 0..52u8 {
            let Some((w2_unit, _, _)) = pud::stand_in(kind) else { continue };
            match chosen.get(&w2_unit) {
                Some(&held) if on_map(held) || !on_map(kind) => {}
                _ => {
                    chosen.insert(w2_unit, kind);
                }
            }
        }
        for (&w2_unit, &kind) in &chosen {
            let Some(s) = stats(kind) else { continue };
            let (hp, armor, basic, piercing, range) = data.set_from_w1(w2_unit, kind, &s);
            if on_map(kind) {
                let name = pud::stand_in(kind).map_or("", |s| s.1);
                unit_changes.push(if kind < 32 {
                    format!(
                        "{name:<17} hit points {hp} -> {}, armor {armor} -> {}, damage {basic}+{piercing} -> {}+{}, range {range} -> {}",
                        s.hit_points, s.armor, s.basic_damage, s.piercing_damage, s.range
                    )
                } else {
                    format!("{name:<17} hit points {hp} -> {}", s.hit_points)
                });
            }
        }
        for (&w2_unit, &ground) in &own_ground {
            let before = data.set_size(w2_unit, ground);
            let name = (32..52u8).filter_map(pud::stand_in).find(|s| s.0 == w2_unit).map_or("", |s| s.1);
            unit_changes.push(format!("{name:<17} ground {} x {} -> {} x {} (Warcraft I's)", before.0, before.1, ground.0, ground.1));
        }
        // A trial (2026-12-06, on Maxx444's word): Warcraft II's Critter cannot attack, while the
        // Warcraft I creatures it stands in for do. Only where such a creature is on this map.
        if fighting_critter {
            let fights = |kind: u8| stats(kind).is_some_and(|s| s.basic_damage > 0 || s.piercing_damage > 0);
            match chosen.get(&pud::W2_CRITTER) {
                Some(&kind) if on_map(kind) && fights(kind) => {
                    let (target, click, react_computer, react_player, attack) = data.fighting(pud::W2_CRITTER);
                    if data.make_fighter(pud::W2_CRITTER, pud::W2_GRUNT).is_some() {
                        let now = data.fighting(pud::W2_CRITTER);
                        unit_changes.push(format!(
                            "Critter           made a fighter as the Grunt is (--fighting-critter): may attack {target} -> {}, right-click order {click} -> {}, reaction ranges {react_computer} and {react_player} -> {} and {}, the \"can attack\" flag {} -> {}",
                            now.0,
                            now.1,
                            now.2,
                            now.3,
                            if attack { "set" } else { "not set" },
                            if now.4 { "set" } else { "not set" }
                        ));
                    }
                }
                _ => unit_changes.push("Critter           left as it is (--fighting-critter): no Warcraft I creature that fights stands as a Critter on this map".to_string()),
            }
        }
        map.set(b"UDTA", udta);
    }

    let mut description = format!("Warcraft I {level_name}").into_bytes();
    description.resize(32, 0);
    map.set(b"DESC", description);
    map.set(b"OWNR", owners.to_vec());
    map.set(b"ERA ", slot.era.to_le_bytes().to_vec());
    map.remove(b"ERAX");
    map.set(b"DIM ", pud::words(&[MAP_SIZE as u16, MAP_SIZE as u16]));
    map.set(b"SIDE", sides.to_vec());
    map.set(b"SGLD", pud::words(&gold));
    map.set(b"SLBR", pud::words(&lumber));
    map.set(b"AIPL", ai.to_vec());
    map.set(b"MTXM", pud::words(&mtxm));
    map.set(b"SQM ", pud::words(&sqm));
    map.set(b"OILM", vec![0; cells]);
    map.set(b"REGM", pud::words(&regm));
    map.set(b"UNIT", pud::units_section(&starts));
    map.remove(b"SIGN");

    let path = out.unwrap_or_else(|| PathBuf::from("out").join(source.folder).join(format!("W1 {level_name}.pud")));
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let map_bytes = map.to_bytes();
    std::fs::write(&path, &map_bytes)?;

    // What the map has no place for goes into a file beside it (docs/w1r-port-map-data-format.md).
    let controls = [(pud::OWNER_PERSON, Control::Person), (pud::OWNER_COMPUTER, Control::Computer), (pud::OWNER_RESCUE, Control::Rescue)];
    let map_sides = (0..16u8)
        .filter_map(|slot| {
            let p = slot as usize;
            let control = controls.iter().find(|c| c.0 == owners[p])?.1;
            let race = if sides[p] == 1 { Race::Orc } else { Race::Human };
            Some(mapdata::Side { slot, control, race, gold: gold[p] as u32, lumber: lumber[p] as u32 })
        })
        .collect();
    let computer = |slot: u8| owners[slot as usize] == pud::OWNER_COMPUTER;
    let attacks = source.orders.iter().flat_map(|o| (1..4u8).zip(o.attack_sizes)).filter(|a| computer(a.0)).collect();
    // exits and doors are a dungeon's; outdoors, and in a saved game, the same bits are walls
    let marked = |value: u16| -> Vec<mapdata::Cell> {
        (0..cells)
            .filter(|i| tileset_name == "dungeon" && source.terrain.passability[*i] == value)
            .map(|i| ((i % MAP_SIZE) as u8, (i / MAP_SIZE) as u8))
            .collect()
    };
    let data = MapData {
        level: level_name.to_string(),
        pud: Fingerprint::of(&map_bytes),
        sides: map_sides,
        goal: source.orders.as_ref().map(|o| o.goal),
        attacks,
        plan: source.orders.as_ref().and_then(|o| o.plan),
        routes: source.orders.as_ref().map_or_else(Vec::new, |o| o.routes.clone()),
        units: listed,
        left_out,
        exits: marked(32),
        doors: marked(12),
    };
    let data_path = path.with_extension(mapdata::EXTENSION);
    std::fs::write(&data_path, data.to_text())?;
    // both files are read back from disk: what the plugin will see is what was meant
    if MapData::parse_for(&std::fs::read_to_string(&data_path)?, &std::fs::read(&path)?)? != data {
        return Err(format!("{} does not read back as it was written", data_path.display()).into());
    }

    println!("wrote {}", path.display());
    println!(
        "  data       {}: {} units ({} the computer keeps, {} the game may leave out), {} attack routes, {} exit and {} door cells",
        data_path.file_name().unwrap_or_default().to_string_lossy(),
        data.units.len(),
        data.units.iter().filter(|u| u.keep).count(),
        data.units.iter().filter(|u| u.doubtful).count(),
        data.routes.len(),
        data.exits.len(),
        data.doors.len()
    );
    println!("  terrain    64x64, Warcraft I {tileset_name} tiles in Warcraft II's {} place (tileset number {})", slot.name, slot.era);
    println!(
        "             {disagree} cells where the level's own passability differs from the tile's class{}, {never_shown} cells with a tile the game's own maps never use",
        if source.trust_passability { " (the cell's own value is followed)" } else { "" }
    );
    if missing > 0 {
        println!("             {missing} cells held a tile number the tileset does not have: drawn as plain ground");
    }
    println!("  rules      stock unit and upgrade rules borrowed from {}", template_path.display());
    for (slot_number, o) in owners.iter().enumerate() {
        let what = match *o {
            pud::OWNER_PERSON => "you",
            pud::OWNER_COMPUTER => {
                if ai[slot_number] == 1 {
                    "computer, defends only"
                } else {
                    "computer"
                }
            }
            pud::OWNER_RESCUE => "to be rescued",
            _ => continue,
        };
        let count = starts.iter().filter(|u| u.owner as usize == slot_number && u.value != 0).count();
        println!(
            "  player {slot_number}   {what}: {} side, {count} units, gold {} lumber {}",
            if sides[slot_number] == 1 { "Orc" } else { "Human" },
            gold[slot_number],
            lumber[slot_number]
        );
    }
    println!("  units      Warcraft I unit -> the stock Warcraft II unit standing in for it");
    for (kind, (count, name, same)) in &stand_ins {
        println!("    {count:>3} x {:<18} -> {name}{}", unit_name(*kind), if *same { "" } else { "  (stand-in)" });
    }
    for (kind, count) in &skipped {
        println!("    {count:>3} x {:<18} -> LEFT OUT: nothing stands in for it yet", unit_name(*kind));
    }
    if !placed.roads.is_empty() {
        println!(
            "  roads      {} runs -> {road_cells} road cells{}",
            placed.roads.len(),
            if road_on_blocked == 0 { String::new() } else { format!(" ({road_on_blocked} of them on ground that blocks: left blocked)") }
        );
    }
    let cuttable = regm.iter().filter(|v| **v == 0xFFFE).count();
    if cuttable > 0 {
        println!("  trees      {cuttable} cells of forest that can be cut");
    }
    if !placed.walls.is_empty() {
        println!(
            "  walls      {} runs -> {wall_cells} wall cells (they block; knocking them down is not built yet)",
            placed.walls.len()
        );
    }
    for note in &source.notes {
        println!("  note       {note}");
    }
    if grown > 0 {
        println!(
            "  sizes      {grown} buildings have a stand-in of another size than Warcraft I's: {shifted} moved up or left to fit, {moved_men} men moved off a building's ground, {crowded} reach onto water, trees or a wall"
        );
    }
    if spread + no_cell > 0 {
        println!(
            "  piles      {spread} men who shared a cell with another are moved to the nearest free cell they could walk to (the game keeps one unit per cell){}",
            if no_cell > 0 { format!("; {no_cell} found no free cell and stay where they are") } else { String::new() }
        );
    }
    if off_blocked_buildings + still_blocked_buildings + off_blocked_men > 0 {
        println!(
            "  blocked    {off_blocked_buildings} buildings and {off_blocked_men} men stood on trees, rock or water, which Warcraft II leaves out: moved to the nearest open ground{}",
            if still_blocked_buildings > 0 { format!("; {still_blocked_buildings} buildings found none within {} cells and stay (marked doubtful)", source.reach) } else { String::new() }
        );
    }
    if on_roads > 0 {
        println!(
            "  roads      {on_roads} buildings stand on road cells: the ground under them is made buildable so that the game places them"
        );
    }
    if stacked_buildings > 0 {
        println!(
            "  NOTE       {stacked_buildings} buildings overlap another building in the level itself: left where they are; the game may leave one of each pair out"
        );
    }
    for (kind, count) in &no_room {
        println!(
            "  NO ROOM    {count} x {}: the bigger stand-in overlaps another building wherever it is put; the game may leave one of them out",
            unit_name(*kind)
        );
    }
    if stock_units {
        println!("  numbers    Warcraft II's own unit numbers (--stock-units)");
    } else {
        println!("  numbers    Warcraft I's hit points, armor, damage, range, cost and build time, for every stand-in. On this map:");
        for line in &unit_changes {
            println!("    {line}");
        }
    }
    Ok(())
}

/// If neighbouring tiles are drawn `pitch` pixels apart and each frame is wider than that, the
/// strip of the first frame past `pitch` lies over the start of the second. Where the two show
/// the same picture, that strip matches. Prints the difference for every candidate pitch.
fn seam(sheet: &Path, first: &str, second: &str, vertical: bool) -> Result<(), Box<dyn std::error::Error>> {
    let sheet = atlas::Atlas::read(sheet)?;
    let (a, b) = (sheet.frame(first)?, sheet.frame(second)?);
    let (size, other) = if vertical { (a.height, a.width) } else { (a.width, a.height) };
    let at = |f: &atlas::Rgba, along: usize, across: usize| if vertical { f.pixel(across, along) } else { f.pixel(along, across) };
    let mut results = Vec::new();
    for pitch in size * 3 / 4..size {
        let strip = size - pitch;
        let mut total = 0u64;
        for along in 0..strip {
            for across in 0..other {
                let (p, q) = (at(&a, pitch + along, across), at(&b, along, across));
                total += (0..3).map(|i| (p[i] as i64 - q[i] as i64).unsigned_abs()).sum::<u64>();
            }
        }
        results.push((total as f64 / (strip * other * 3) as f64, pitch, strip));
    }
    results.sort_by(|x, y| x.0.partial_cmp(&y.0).unwrap());
    println!("{first} then {second} ({}, frames {size} pixels): best matches", if vertical { "one above the other" } else { "side by side" });
    for (difference, pitch, strip) in results.iter().take(4) {
        println!("  drawn {pitch} pixels apart, {strip} shared: average difference {difference:.1} of 255");
    }
    let worst = results.last().unwrap();
    println!("  (worst: {} apart, difference {:.1})", worst.1, worst.0);
    Ok(())
}

/// An HD frame is a little larger than a whole number of classic pixels (259 for 16, 216 for 32).
/// This tries every way of trimming it (so many pixels off the left/top, so many off the
/// right/bottom), shrinks what is left onto the classic tile and reports which trim matches best.
fn fit(hd: &Path, hd_prefix: &str, classic: &Path, classic_prefix: &str) -> Result<(), Box<dyn std::error::Error>> {
    let (hd, classic) = (atlas::Atlas::read(hd)?, atlas::Atlas::read(classic)?);
    let mut pairs = Vec::new();
    for (name, f) in &hd.frames {
        let Some(number) = name.strip_prefix(hd_prefix).filter(|n| n.chars().all(|c| c.is_ascii_digit())) else { continue };
        if let Some(c) = classic.frames.get(&format!("{classic_prefix}{number}")) {
            pairs.push((hd.picture.crop(*f), classic.picture.crop(*c)));
        }
    }
    if pairs.is_empty() {
        return Err("no frame numbers are in both sheets with those name starts".into());
    }
    let (size, cells) = (pairs[0].0.width, pairs[0].1.width);
    println!("{} tiles in both sheets; HD frame {size} pixels, classic tile {cells} pixels ({:.3} HD pixels per classic pixel)", pairs.len(), size as f64 / cells as f64);
    let mut results = Vec::new();
    for before in 0..=12usize {
        for after in 0..=12usize {
            let span = (size - before - after) as f64 / cells as f64;
            let mut total = 0f64;
            let mut count = 0u64;
            for (h, c) in &pairs {
                if h.width != size || c.width != cells {
                    continue;
                }
                for cy in 0..cells {
                    for cx in 0..cells {
                        // the middle half of the cell, to stay clear of its neighbours
                        let (x0, x1) = ((before as f64 + (cx as f64 + 0.25) * span) as usize, (before as f64 + (cx as f64 + 0.75) * span) as usize);
                        let (y0, y1) = ((before as f64 + (cy as f64 + 0.25) * span) as usize, (before as f64 + (cy as f64 + 0.75) * span) as usize);
                        let mut sum = [0u64; 3];
                        let mut n = 0u64;
                        for y in (y0..=y1.min(size - 1)).step_by(2) {
                            for x in (x0..=x1.min(size - 1)).step_by(2) {
                                let p = h.pixel(x, y);
                                (0..3).for_each(|i| sum[i] += p[i] as u64);
                                n += 1;
                            }
                        }
                        let want = c.pixel(cx, cy);
                        total += (0..3).map(|i| ((sum[i] / n.max(1)) as f64 - want[i] as f64).abs()).sum::<f64>();
                        count += 3;
                    }
                }
            }
            results.push((total / count as f64, before, after));
        }
    }
    results.sort_by(|x, y| x.0.partial_cmp(&y.0).unwrap());
    for (difference, before, after) in results.iter().take(6) {
        println!("  trim {before} before and {after} after: average difference {difference:.2} of 255");
    }
    let none = results.iter().find(|r| r.1 == 0 && r.2 == 0).unwrap();
    println!("  no trim at all: {:.2}; worst tried: {:.2}", none.0, results.last().unwrap().0);
    Ok(())
}

#[allow(clippy::too_many_arguments)]
fn frames(
    sheet: &Path,
    names: &[String],
    out: &Path,
    scale: usize,
    size: Option<usize>,
    columns: Option<usize>,
    edges: bool,
    list: bool,
) -> Result<(), Box<dyn std::error::Error>> {
    if list {
        let table = atlas::read_frames(sheet)?;
        println!("{} frames", table.len());
        for (name, f) in &table {
            println!("{name}\t{}x{}", f.w, f.h);
        }
        return Ok(());
    }
    let sheet = atlas::Atlas::read(sheet)?;
    let mut cut: Vec<atlas::Rgba> = names.iter().map(|n| sheet.frame(n)).collect::<Result<_, _>>()?;
    if let Some(width) = size.filter(|w| *w > 0) {
        cut = cut.iter().map(|f| f.resized(width, (f.height * width / f.width).max(1))).collect();
    }
    if cut.is_empty() {
        return Err("name at least one frame (or use --list)".into());
    }
    let scale = scale.max(1);
    let columns = columns.unwrap_or(cut.len()).clamp(1, cut.len());
    let rows = cut.len().div_ceil(columns);
    let cell_w = cut.iter().map(|f| f.width).max().unwrap() * scale + 4;
    let cell_h = cut.iter().map(|f| f.height).max().unwrap() * scale + 4;
    let mut page = atlas::Rgba::new(columns * cell_w, rows * cell_h);
    // a mid-grey page, so see-through edges and black pixels both show
    for p in page.data.as_chunks_mut::<4>().0 {
        p.copy_from_slice(&[90, 90, 90, 255]);
    }
    for (i, f) in cut.iter().enumerate() {
        let (ox, oy) = (i % columns * cell_w + 2, i / columns * cell_h + 2);
        for y in 0..f.height * scale {
            for x in 0..f.width * scale {
                let [r, g, b, a] = f.pixel(x / scale, y / scale);
                let under = page.pixel(ox + x, oy + y);
                let mix = |top: u8, bottom: u8| ((top as u32 * a as u32 + bottom as u32 * (255 - a as u32)) / 255) as u8;
                page.set(ox + x, oy + y, [mix(r, under[0]), mix(g, under[1]), mix(b, under[2]), 255]);
            }
        }
        if edges {
            let raw = (0..8.min(f.width)).map(|x| format!("{:?}", f.pixel(x, 0))).collect::<Vec<_>>().join(" ");
            println!("{}  first pixels (red, green, blue, alpha): {raw}", names[i]);
            let y = f.height / 2;
            let alpha = |xs: std::ops::Range<usize>| xs.map(|x| f.pixel(x, y)[3].to_string()).collect::<Vec<_>>().join(" ");
            let n = 16.min(f.width);
            println!("{} ({}x{})  alpha, middle row: left {}  ...  right {}", names[i], f.width, f.height, alpha(0..n), alpha(f.width - n..f.width));
            let x = f.width / 2;
            let column = |ys: std::ops::Range<usize>| ys.map(|y| f.pixel(x, y)[3].to_string()).collect::<Vec<_>>().join(" ");
            let n = 16.min(f.height);
            println!("{:width$}  alpha, middle column: top {}  ...  bottom {}", "", column(0..n), column(f.height - n..f.height), width = names[i].len());
        }
    }
    page.write_png(out)?;
    println!("wrote {} ({} frames)", out.display(), cut.len());
    Ok(())
}

fn main() {
    let cli = Cli::parse();
    let root = resources::data_root(&cli.game);
    let result: Result<(), Box<dyn std::error::Error>> = match cli.command {
        Command::Info { level, variant } => info(&root, &level, variant).map_err(Into::into),
        Command::Render { level, variant, out } => {
            render_png(&root, &level, variant, out).map(|p| println!("wrote {}", p.display()))
        }
        Command::Check => check(&root),
        Command::Goals => goals(&root),
        Command::Units => units(&root),
        Command::Tileset { name, slot, w2, out } => tileset(&root, &name, slot.as_deref(), &w2, out),
        Command::Save { file } => save_info(&root, &file),
        Command::Pud { level, variant, slot, w2, out, stock_units, fighting_critter, reach } => {
            let is_save = Path::new(&level).extension().is_some_and(|x| x.eq_ignore_ascii_case("sav"));
            let source = if is_save { source_from_save(&root, Path::new(&level)) } else { source_from_level(&root, &level, variant) };
            source.and_then(|source| make_pud(&root, MapSource { reach, ..source }, slot.as_deref(), &w2, out, stock_units, fighting_critter))
        }
        Command::All { w2, stock_units } => make_all(&root, &w2, stock_units),
        Command::Unit { name, new_slot, w2, out } => unitart::build(&root, &w2_data_dir(&w2), &name, new_slot, out),
        Command::UnitSheets { only, w2, root: loader, out } => match out.map(Ok).unwrap_or_else(|| logs::root(loader).map(|r| unitsheets::default_out(&r))) {
            Ok(out) => unitsheets::build(&root, &w2_data_dir(&w2), only.as_deref(), &out),
            Err(e) => Err(e),
        },
        Command::Icons { w2, out } => icons::build(&root, &w2_data_dir(&w2), out),
        Command::Pngbench { file, times, high } => pngbench::run(&file, times, high),
        Command::Install { copy, tilesets } => install(&copy, &tilesets),
        Command::Logs { root, out, runs } => logs::run(root, out, runs),
        Command::Seam { sheet, first, second, vertical } => seam(&sheet, &first, &second, vertical),
        Command::Fit { hd, hd_prefix, classic, classic_prefix } => fit(&hd, &hd_prefix, &classic, &classic_prefix),
        Command::Frames { sheet, names, out, scale, size, columns, edges, list } => {
            frames(&sheet, &names, &out, scale, size, columns, edges, list)
        }
    };
    if let Err(e) = result {
        eprintln!("error: {e}");
        std::process::exit(1);
    }
}
