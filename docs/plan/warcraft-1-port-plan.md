# Warcraft I in the Warcraft II Remastered engine: plan (draft, 2026-11-23)

Replaces the Warcraft II: Max HUD work (shelved 2026-11-23). What carries over: reading game files and
memory layouts from the installed games, PUD/unit knowledge, the loader's package formats, testing in a
copy before touching the real install.

## Goal
Play Warcraft: Orcs & Humans (its 24 campaign missions, units, look and sounds) inside Warcraft II
Remastered, installed and removed through Beau's W2R Mod Loader.

## What was checked (read only, 2026-11-23)

**The Mod Loader (installed 2.4.0, `mods\W2R Mod Loader\w2r-loader.exe --help`) has three ways in:**

| Mechanism | File | What it can carry | Where it applies |
|---|---|---|---|
| Map extension | `.w2rx` (zip: `extension.json`, `art/`, `sounds/`, `triggers.w2tr`) | new unit slots with HD atlas + masks + GRP, unit rules (hp, cost), sound swaps, names, triggers, per-tileset art (`art_eras`) | attached to a lobby game (custom / multiplayer) |
| Data pack | `.w2dp` | replacement files laid out like the game's `Data` folder (`Rez/...`, `Campaign/...`): campaign maps, AI | single-player campaigns; originals backed up, `restore` puts them back |
| Conversion | `.w2cv` | maps into the game's `Maps` folder + a names extension | today only Rituals of Rebirth is built in; marked EXPERIMENTAL |

- The loader has tools we can reuse: `extensions new / check / pack / hdart / grp`, `datapack pack / inspect / install`,
  `conversion install-bundle`.
- The loader's source is no longer public (hastinbe/w2r-mod-loader returns 404; local forks stop at 2026-10-31,
  before conversions existed). `hastinbe/w2r-sdk` and `hastinbe/w2r-plugins` are public and MIT.
- So: a new entry on the **Total conversions** page needs Beau to add it. Extensions and data packs install today
  without him.

**Warcraft I Remastered (`C:\Program Files (x86)\Warcraft I Remastered\x86\Data`) keeps loose files:**
- `maps\`: 71 level files (`human01-12`, `orc01-12`, 42 custom `one_*`/`two_*`, demos), about 400 bytes each:
  rules and unit placement, not terrain.
- `art\bgs\`: terrain as `forest01-12.vmp`, `swamp01-12.vmp`, `dung01-12.vmp` (36 maps), tilesets `*.vmx` / `*.vra`,
  palettes `*.ppl`; 91 classic `.grp` sprites under `art\unit`.
- `hd\units\`: HD sprite atlases with team-colour masks, the same PNG + JSON + masks layout a `.w2rx` unit uses.
- `sound\`: 111 wav, 31 ogg. `strings\`: text in 11 languages (unit names, briefings).
- The DOS edition (`Warcraft Orcs & Humans\dos\WARCRAFT`) has the same game in `DATA.WAR` archives: classic art only.

**Warcraft II Remastered campaign slots (`Data\Campaign`):** Human 14, Orc 14, XHuman 12, XOrc 12 PUD files.
Warcraft I has 12 Human + 12 Orc missions: an exact fit for the two expansion slots.

## Recommendation: both, built in layers from one converter

A total conversion and a campaign are not two projects. They are two packagings of the same converted data:

1. **Layer 1, total conversion (first):** converted maps + one `.w2rx` extension. Playable as custom games
   and multiplayer, and the 24 missions as maps played one at a time (how Rituals of Rebirth ships).
   Works with today's loader, nothing needed from Beau.
2. **Layer 2, campaign (second):** a `.w2dp` data pack that puts the 24 missions into the XHuman / XOrc
   campaign slots with Warcraft I's briefings, so they play in order from the campaign menu.

Layer 1 first because every hard problem (terrain, units, rules, art) has to be solved there anyway, and it
can be tested map by map in a custom game. Layer 2 is mostly packaging once the maps are right.

## What does not map cleanly (the real work)

| Warcraft I | Warcraft II engine | Plan |
|---|---|---|
| 64x64 maps, 3 tilesets (forest, swamp, dungeon) | 32-128 maps, 4 tilesets | forest -> forest, swamp -> swamp; dungeon -> closest tileset first, own art later if extensions allow |
| Roads (buildings must touch one), bridges | no roads, no bridges | draw roads as dirt; bridges become walkable ground; drop the road rule |
| Walls built by peasants | walls exist | keep |
| Units: footman, archer, knight, catapult, cleric, conjurer / grunt, spearman, raider, catapult, necrolyte, warlock | similar units exist | each W1 unit "like" its W2 twin, with W1 stats, names, art, sounds |
| Summons: scorpion, spider, water elemental, daemon, skeleton | skeleton exists | new unit slots in the extension |
| Spells (healing, far seeing, invisibility, rain of fire, raise dead, dark vision, unholy armor, poison cloud) | several have W2 twins | map to the W2 spell; the rest via triggers or left out, listed honestly |
| No ships, no oil, no flyers, no towers | present | switch off per map (allowed-units section of the PUD) |
| Dungeon missions (no base, rescue / kill) | campaign triggers | PUD victory conditions + `triggers.w2tr` |
| Select 4 units | select 9 | keep W2's 9 |

## Phases

0. **Feasibility spikes (no building yet):**
   - decode one mission end to end: `human01.bin` + its `.vmp` + tileset -> a picture, to prove we read the format
   - ask the loader what an extension can and cannot change (`extensions check`, a tiny test extension):
     new unit slots, spells, terrain art, and whether extensions apply inside campaigns
   - use REA on `Warcraft.exe` (W1R) for the level / terrain formats and on `Warcraft II.exe` for campaign loading
   - write down exactly what is impossible, before promising it
1. **Converter tool** (ours, C++ or Rust, in a new private repo): reads the user's own Warcraft I Remastered
   folder, writes PUD maps. First target: Human mission 1 playable in a custom game with stock W2 units.
2. **Rules:** W1 stats, costs, build times and allowed units baked into each PUD.
3. **Extension `.w2rx`:** names, HD unit art (W1R atlases), sounds, summoned units.
4. **All 24 missions + the 42 custom maps**, victory conditions, AI.
5. **Campaign data pack `.w2dp`:** missions in the XHuman / XOrc slots, briefings.
6. **Mod Loader page:** offer it to Beau as a second "Total conversion" (he owns that page), or keep installing
   by file.

## Tooling and references (decided 2026-11-23)

- **Language: Rust** (installed: 1.99.1, 64-bit and i686 targets; `png`, `image`, `serde_json`, `zip`, `clap`,
  `thiserror` already cached). The converter is a 64-bit command-line tool.
- **Repo: `w2rML-w1r-port`** (a development build, so it lives under `git\dev`, not `git\private`).
  Cargo workspace: a library crate (readers, PUD writer, translators) and a small binary crate (the CLI).
- **Checking the maps we write, three ways:**
  1. Beau's `w2r-sdk` PUD reader / map preview (MIT) in automated tests
  2. **PUDForge** (`C:\Program Files (x86)\Warcraft II Remastered\PUDForge.exe`, "Warcraft II map editor" 0.1.80):
     open each converted PUD to look at it, and to hand-fix terrain while the translator is young
  3. the game itself, in a custom game
- **Warcraft II side reference: `pudforge/PUDForge` (MIT, C++; "Copyright (c) 2026 PUDForge contributors")**
  - Reads and writes `.pud` for Battle.net Edition and Remastered. MIT means its code may be translated to Rust
    or linked, with the copyright notice kept.
  - Pieces that match our converter's Warcraft II half: `pud.cpp` (PUD read / write), `terrain.cpp` +
    `terrain_tables.hpp` (terrain tiles and their edge rules, the hardest part of writing valid terrain),
    `default_data.cpp` + `data/default-udta.bin` / `default-ugrd.bin` (stock unit and upgrade data),
    `overrides/` (allowed units, unit footprints, movement classes, AI scripts), `hd_art.cpp` + `docs/hd_art.md`
    (Remastered artwork), `tbl.cpp`, `mpq.cpp`.
  - `PUDForgeCore` has a C API (`include/pudforge/pudforge.h`) and builds on its own: it could be linked from
    Rust instead of rewriting the PUD writer. Decide in Phase 0: link it, or port the parts we need.
  - **Command-line render, tested 2026-11-23** with the installed 0.1.80:
    `PUDForge.exe --render <map.pud> --out <shot.png>` wrote a 4096x4096 picture of `All You Need BNE.pud`
    (exit code 0, no window). This is the automated visual check for every converted map.
- **Warcraft I side reference: the Wargus project (GPL-2.0)**
  - `Wargus/war1gus`: "Importer and scripts for Warcraft: Orcs and Humans". `war1tool.cpp` (112 KB) is the
    DATA.WAR extractor: archive layout, images, tilesets, level files, palettes; `xmi2mid.cpp` for the music.
  - `Wargus/stratagus` (the engine) and `Wargus/wargus` (the Warcraft II importer): PUD and unit-data knowledge.
  - **Licence consequence:** reading them to learn the formats is free. Translating their code into ours makes
    our converter a derived work, which must then be GPL-2.0 too. That is acceptable for a standalone converter
    (its *output* files are not covered), but it means the converter's code cannot be merged into Beau's MIT /
    closed loader.
  - **Decided 2026-11-23: write our own.** war1gus / Stratagus / Wargus are read for format knowledge only; no
    code is copied or translated from them. Each format is written fresh in Rust and checked against the real
    files. Note in the source where a format fact came from (file + what it told us), never paste their code.

## Rules for this project

- **Built from your own copy.** The converter reads the player's installed Warcraft I; converted Blizzard art,
  sound and maps are never hosted or committed. (Same model as the loader's Rituals of Rebirth conversion.)
- **Reference code and licences:** `hastinbe/w2r-sdk`, `w2r-plugins` (MIT); `Luxray997/wc2r-plus` (MIT);
  Mistral-war2ru (no licence: hints only, never copied); war1gus / Stratagus (GPL: format documentation for
  DATA.WAR and W1 levels; read, don't copy unless the project goes GPL).
- Addresses and formats come from the installed games (files, REA, live tests), written down with the evidence.

## Phase 0 result (2026-11-23)

Done, in `w2rML-w1r-port` (see its `docs/phase0-findings.md` and `docs/formats.md`):
- All 24 campaign levels read cleanly (terrain, units, gold mines, roads, walls, objectives); forest and
  dungeon maps rendered and checked by eye.
- **Changes the plan:** the loader applies extensions only in lobby games, not in the single-player
  campaign. So Layer 1 (total conversion, played as lobby games against the computer) is the real
  product; Layer 2 (campaign menu) can only carry rules baked into the maps, with Warcraft II's art.
- No extension key for a new tileset was found: the four dungeon missions need a stand-in tileset or a
  loader feature from Beau.
- `WAR_EDIT.EXE` (Blizzard's 1995 unit editor in the DOS install) lists every stat Warcraft I keeps per
  unit, building, spell and upgrade, and patches them inside `WAR.EXE`: the map to the stat tables.
- Solved later the same day, from the game's own loader code: custom maps (70 of 71 levels now read, every
  byte accounted for), gold amounts (`nn * 256`, rounded down to hundreds), the second palette
  (`h_game.ppl` / `o_game.ppl` = colours 128-255), unit types 14-28, hit points per type.
- Also solved 2026-11-23: every unit type (31 = Water Elemental; 20, 29, 30, 51 unused slots), building
  sizes from the game's table (Kennel is 3 x 2), `test.bin` (an early draft of Human mission 1; all 71
  levels now read), the main passability values.
- Still open: passability values 12 and 32 in dungeons, the "number lists".
- Maxx444, 2026-11-23: "do this" on the total conversion. Next is Phase 1.
- **Maxx444, 2026-11-23: "I really want its own terrain art"** (dungeon). Found the same day:
  - Warcraft II Remastered keeps terrain art as loose files (`x86\Data\Art\bgs`, `Art\hd\bgs`,
    `Art\hd\classic`) in Warcraft I's own format, one size up. `w1r-port tileset dungeon` writes the
    dungeon in that format, exact, and PUDForge draws it.
  - Warcraft I Remastered ships HD dungeon art (`hd\bgs\bgs_Dung.png`) as the same kind of sheet.
  - **The loader already swaps terrain art for Rituals of Rebirth** (`terrain.rs`, `art/conversion/Art/bgs/`,
    `art/conversion/Art/hd/bgs/`, `terrain.bin`). The earlier note "no extension key for a new tileset"
    was incomplete: plain extensions cannot, the conversion path can, but only for conversions the
    manager knows. So the ask to Beau is small and specific: let a Warcraft I conversion use that path.
  - The dungeon takes Wasteland's place while installed. The same route can give forest and swamp
    their Warcraft I look and makes terrain conversion tile for tile.
  - Not done: classic sheet, minimap colours, the water sheet, anything in the game itself.
- Later the same day:
  - The HD dungeon sheet is built. HD tiles turned out to be whole tiles with no overlap and no soft
    edges in either game, so a Warcraft I tile (259 pixels) is simply shrunk to Warcraft II's 216.
  - **Maxx444: "I like the true Warcraft 1 look"**: forest and swamp get Warcraft I's own terrain art
    too (forest in Forest's place, swamp in Swamp's, dungeon in Wasteland's). HD is full colour. In
    classic graphics the dungeon is exact; forest and swamp have 16 and 8 colours share with a colour
    one smallest step away. (Corrected: the tiles missing from the terrain files are not unused,
    they are roads, walls, rubble, stumps and fog that the game puts down during play.)
  - **Maxx444: both routes**, file swap in a copy for testing and the loader painting in memory for
    players (preferred). Tree-cutting cost accepted ("okay").
  - Test copy made: `C:\Users\<you>\W2R-test-copy` (4.1 GB, no `mods`). It starts on its own.
  - Pictures for other modders: `w2rML-w1r-port\share` (ignored by git).
  - Tiles sorted from the game's own tables (`n?_wall/rubb/road/tree.bin`, the same format Warcraft II
    uses): walls 10-40, rubble 41-55, roads 56-70, trees 71-95 in forest; dungeon walls are doors;
    dungeon value 32 is the entrance. Nothing is left unclassed.
  - Maxx444 confirmed: nothing can be built on a road.
  - Built: classic sheet, minimap colours, and `human04` as a Warcraft II map with stock units
    standing in. PUDForge draws it right. Installed in the test copy; not yet opened in the game.
  - **2026-11-24: first in-game test passed in HD.** `W1 human04` loads in the test copy (Battle.net
    pointed at it) and shows Warcraft I's dungeon with the units in place. Classic graphics works
    too after two fixes (the classic sheet must be palette indexes; still colours must stay off
    the palette runs Warcraft II animates, which differ per tileset). Ogres fight, walls hold and
    the Lothar rescue works.
  - **2026-11-25: Human mission 1 in the forest is built and in the test copy, not yet played.**
    Warcraft II's tree-cutting table begins with Warcraft I's own 25 rows and finds tree pieces by
    their place in the tile list, so trees should be cuttable with our tiles in the right order
    and Warcraft I's table shipped as it is. Roads are laid by Warcraft I's own piece rule. A
    hidden fault was closed on the way: tiles marked rock must be in the rock table, or a
    demolition blast beside them reads past it (dungeon rebuilt). New command `w1r-port install`.
    Still to do for the mission: its goal, the Orcs' attack routes, the port's own units.
  - Water animation: HD carries over as it is (same scheme in both remasters, sheets converted).
    Classic is palette rotation: Warcraft I two loops of 6 (114-119, 121-126), Warcraft II one loop
    of 10 (38-47), so it is an approximation there. Speed and direction in Warcraft II not checked.
  - Routes: swapping files on disk is for testing only; shipping means the loader painting the tiles
    in memory, as it does for Rituals of Rebirth (needs Beau). A fifth tileset is not needed.
  - First test in the game: once the classic sheet and one dungeon map exist, before the other maps.
  - Unit slots 20, 29, 30: no dragon picture exists in the game; portrait is the Ogre's. Which
    sprite they would use was not found.
  - **2026-11-26: how Warcraft I's computer plays, read from the program.** It has no build
    order: it keeps what the level starts it with. A lost building is rebuilt on the same spot, a
    lost fighter is retrained and sent to the dead one's post (the game leaves a "reminder" record
    for each loss; `w2rML-w1r-port\docs\formats.md`, "Reminders of the lost"). Workers and the two
    castles are not replaced this way. Warcraft II's scripts cannot express it and a map cannot
    carry it, so it is a piece of the port's own logic for later (it belongs with the Orc attack
    routes). Found while reading fan-level saves: slot 51 is a dead body, and 14 "units" in two
    fan levels were such reminders, not living units. The save reader now leaves out the dead and
    the reminders.
  - **2026-12-09: the minimap is still to be checked in the game** (Maxx444). Since the plugin
    hands the terrain over by the kind of map (plugin 0.4.0), nobody has looked at whether the
    minimap matches the ground shown: under each of the four tilesets, the made-up Winter and
    Wasteland among them, in HD and classic graphics. The list of what to look at is in
    `TRACKER.md` ("Still to check: the minimap").

## Open questions for Maxx444

The items keep the numbers they were given when they were raised, which other files refer to
("plan item 4", "item 5"); since 2026-11-30 they are listed in number order.

1. Source of art: **decided 2026-11-23: both.** HD art from Warcraft I Remastered (`hd\units` atlases + masks) for
   HD mode, classic art from the `.grp` sprites (W1R `art\unit`, or the DOS edition's `DATA.WAR`) for Classic
   Graphics mode. The loader's `extensions hdart` / `grp` tools convert between the two where one is missing.
2. Is the first milestone "Human mission 1 playable with stock W2 units" the right one?
3. ~~Talk to Beau now about a Total conversions entry, or only once Layer 1 works?~~ **Done
   2026-11-29:** notes and questions sent to Beau, with four routes for single player and the
   question whether he would accept a Warcraft I conversion. He answered on 2026-12-01, neither a
   yes nor a no. Decided from it by Maxx444 on 2026-12-02: the port's own plugin hands the game
   Warcraft I's files in memory (`TRACKER.md`, "Do it now", list F, point 4).
4. **Decided 2026-11-29 (Maxx444): how the computer should play is the third job**, after the units
   port and the unit numbers, as `docs/w1r-port-ai-reminder-system-subplan.md` orders it. (Saved
   for review on 2026-11-26; no longer parked.)
   - Warcraft I's computer has no build order. It keeps what the level gave it: it rebuilds each
     lost building where it stood and retrains each lost fighter for the same post. A level's
     starting units are also the computer's plan.
   - Warcraft II cannot carry this. Its computer runs its own scripts, and a map file has no place
     for this behaviour. If the Warcraft I computer is to play as it did, the port needs it written
     as its own logic, alongside the Orc attack routes. Until then a stock Warcraft II script
     stands in and will build what it likes where it likes.
   - To decide when reviewed: build that logic or accept the stock script; if built, where it
     runs (the loader, with Beau, or a plugin); and how close to the original it must be.
   - Evidence and addresses: `w2rML-w1r-port\docs\formats.md`, "Reminders of the lost". The flag the
     computer goes by turned out to mean "was there when the level started" (set on every unit
     of every side during level set-up), which is why the starting force is the plan. The same
     flag stops a level's own Spiders and Scorpions from withering as summoned ones do.
5. **A Warcraft I balance switch. Parked with the units port on 2026-11-27; un-parked by
   Maxx444 on 2026-11-30 and folded into the port's plugin as one module** (item 7 below;
   `TRACKER.md`, "Do it now", list F, item 27). What was written when it was parked:
   - Wanted: on a Warcraft I map the balance defaults to Warcraft I's, unless the host selects
     otherwise.
   - Today: each map carries Warcraft I's numbers in its own unit data and the game uses them
     (seen in the game on 2026-11-27). There is no way to switch them off short of rebuilding the
     map with `--stock-units`.
   - The idea: a plugin modelled on Beau's Classic Balance (`w2r-classic-balance` 0.5.0: a lobby
     setting the host turns on, off by default; it hooks scenario load and patches unit data,
     upgrade data and the damage roll). Ours would default to Warcraft I when the map is marked
     as a Warcraft I map, and would also hold what a map cannot: upgrades, spells, Warcraft I's
     damage luck rule, sight and speed, buildings the map does not mention (the Keep). ~~When it
     exists the numbers move out of the maps into it, so they live in one place.~~
     **Replaced on 2026-11-30:** the maps keep the numbers they carry; the plugin adds what a
     map cannot carry and puts Warcraft II's numbers back when the switch says so, so a map
     still plays right without the plugin (item 7; `TRACKER.md`, list F, item 27).
   - The mark: maps already have a description starting "Warcraft I" and a file name starting
     "W1". A dedicated section in the map is possible but not tested (does the game accept a
     section it does not know?).
   - Not checked: whether a plugin of ours can add its own lobby setting; what happens on our
     maps when the host turns Classic Balance on.
6. **Decided (Maxx444, 2026-11-28): how units and buildings come in.**
   - Units replace the stock Warcraft II ones (the loader renames and redraws a stock unit). The
     maps, the computer's scripts and the buttons name stock units, and Warcraft I's roster does
     not fit in the loader's 15 free unit numbers anyway.
   - Buildings get Warcraft I's size and the cells Warcraft I gives them, not the stand-in's.
   - Both games' units in one match is a separate project with its own session. The port builds
     each unit's art once so that project can reuse it.
7. **Decided 2026-11-29 (Maxx444): a plugin of our own for the workarounds needed before Beau
   answers**, each to be changed later to what suits it best.
   - For rules, not for art: building requirements (the Keep and Castle step first), goals
     that end a mission, spell costs, research, speed. Pictures, sounds and terrain stay
     with files on disk in the test copy.
   - On Warcraft I maps only and in single player first, with a switch on the options
     screen; few changes, each undone when the match ends.
   - The balance switch (item 5) is one module of this plugin since 2026-11-30: one switch
     for all of Warcraft I's numbers, on by default on a Warcraft I map. The maps keep the
     numbers they carry today; the plugin puts Warcraft II's back when the switch says so
     (decided the same day), so a map still plays right without the plugin. The computer's
     behaviour (item 4) will live in the same plugin and keeps its place in the order.
   - The terms and the before-and-after table are in
     `docs/w1r-port-broader-plan-vs-odinwar1.md`; the numbered work is in `TRACKER.md`.
