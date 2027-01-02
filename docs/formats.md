# Warcraft I Remastered file formats (as read by `w1-formats`)

> [0.21.1 checkpoint](release-0.21.1.md) ? See the release notes for tested behavior and known issues. The design and research below retain their original scope.

Everything here was worked out from the files in `C:\Program Files (x86)\Warcraft I Remastered\x86\Data`
and from the game program beside them (`Warcraft.exe`, disassembled with Microsoft's `dumpbin`) on
2026-11-23. Each fact says what it rests on. Addresses like `004EB5A0` are in that `Warcraft.exe`.
"war1gus" means the notes in the Wargus project's `war1tool.cpp` (GPL-2.0), read for format knowledge
only: no code from it is used here.

## Resource numbers (`docs/resource-ids.tsv`)

Level files name other files by number. `Warcraft.exe` builds an array of `{u32 id, char* path}` pairs
with `mov [ebp+disp], imm32` instructions (file offset about 0xCF00). Reading those pairs gives 584
entries, ids 2 to 585.

| id | file |
|---|---|
| 32, 33 | `data/art/bgs/forest01.vmp`, `.vcm`; then two per map: forest01-12, swamp01-12, dung01-12 |
| 104 ... | `data/maps/human01.bin`, `orc01.bin`, `human02.bin`, ... |
| 176, 177, 178 | `forest.vmx`, `forest.vra`, `forest.ppl` |
| 179-181 / 182-184 | the same three for `swamp` / `dung` |
| 197, 198 | `data/art/game/h_game.ppl`, `o_game.ppl`: the in-game palettes |

Evidence: with this table `human01` asks for 50, 51 (a matching `.vmp` / `.vcm` pair) and 176-178 (one
tileset's three files), and its "next level" field (106) is `human02.bin`. All 70 levels resolve to a
matching pair and a tileset. (That count is of 2026-11-24. The game has 71 level files: 24
campaign, 42 custom, 4 demo and the test level. Which one the count of 70 left out is not
recorded; most likely the test level, which has an older layout. By the tool on 2026-11-30,
`w1r-port check`: all 71 read cleanly and resolve.)

## Tileset: `.vmx`, `.vra`, `.ppl`

- `.vra`: 8x8 mini tiles, 64 bytes each, one palette index per pixel. (forest 950, swamp 918, dung 958)
- `.vmx`: 16x16 tiles, four u16 each: top-left, top-right, bottom-left, bottom-right mini tile.
  `(value & 0xFFFC) * 2` = byte offset into `.vra`; bit 1 = flip left-right, bit 0 = flip top-bottom.
  (forest 311 tiles, swamp 283, dung 338)
- `.ppl`: 128 colours x 3 bytes, 6 bits per channel.

Evidence: sizes divide exactly; the largest `.vmx` value lands on the last mini tile of each `.vra`;
rendered maps look right (forest, swamp and dungeon checked by eye). The offset and flip rule matches war1gus.

### Colours 128-255: the in-game palette

A tileset's `.ppl` covers colours 0-127. Mini tiles also use higher colours (forest up to 142, dungeon
up to 207). Those come from `data/art/game/h_game.ppl` (Human player) or `o_game.ppl` (Orc player):
128 colours each, placed at 128-255, shared by terrain, units and the screen frame.

Evidence: with it, every colour any tileset uses has an entry (`w1r-port check` reports none missing), and
the dungeon picture, which showed magenta dots before, is clean (`human04`, checked by eye). The idea of
a second palette filling the upper half is from war1gus.

### Colour cycling (level header, 0xDA)

Each level lists colour ranges the game rotates to animate water and lava: `u16` switch mask at 0xDA,
then three bytes per range from 0xDC, ended by a 0 byte.

| Levels | Ranges | Mask |
|---|---|---|
| forest, swamp | 114-119, 121-126 | 3 |
| dungeon | 64-79, 114-119, 121-126 | 6 |

Each range is a loop of colours. How it runs, from the game's code:

- The loader (`004EB6B0`) hands each triple to `0050C130` as (number, rate, first, last), and
  switches a loop on (`0050C1D0`) only if its bit is set in the mask. Forest and swamp switch on
  both loops. **Dungeon levels have mask 6, which leaves their first loop (64-79) off**: it is listed
  but does not run when the level starts.
- The game's loop calls `0050C2F0` once per tick. Each loop counts down from its rate (10), and
  every tenth tick it moves one step: every colour moves to the next higher entry and the last
  one goes to the first (the routine saves the last entry, shifts the others up, and stores the
  saved one first). How long a tick lasts was not measured.
- So a pixel drawn with entry `first + k` shows the colours of `first + k`, `first + k - 1`, ...
  in turn: a ripple that repeats every 6 steps (60 ticks) for the two water loops.

The two water loops hold the same kind of ripple at two strengths, e.g. forest 114-119 runs
(44,60,132) (52,68,136) (60,76,140) (52,68,136) (44,60,132) (36,52,128) and 121-126 the same shape
from (24,36,96) to (60,76,140). In the dungeon palette 114-119 is blue and 121-126 red and orange
(lava), but no dungeon tile that can appear uses them.

## Terrain: `.vmp`, `.vcm`

Both are 64x64 u16, row by row (8192 bytes). `.vmp` holds tile numbers into `.vmx`. `.vcm` holds
one passability value per map cell. Over all 36 maps:

| `.vcm` | Meaning | Where |
|---|---|---|
| 0 | open ground | everywhere |
| 16 | walkable, no building | forest and swamp (shore, bridges) |
| 64 | water | forest and swamp |
| 128 | blocked (trees, rock, cave wall) | everywhere |
| 12 | a door: a wall belonging to both sides (4 + 8, the wall bits below) | dungeons, on wall-table tiles 10-19, 40, 43 |
| 32 | the dungeon's entrance: open floor | dungeons, one small area at the map edge; the player's units start on these cells in `human04`, `human08`, `orc04`, `orc08` |

The values are bits, and Warcraft II's tileset flags use the same ones (0x80 blocked, 0x40 water,
0x10 no building), which is how the meanings above were read.

During play the game keeps these values in memory and changes them. The low four bits say what was
put on the cell: 1 or 2 a road (of player 0, or of another player), 4 or 8 a wall (same split);
the table at `00708228` holds these per player. Roads set their bit and nothing else, so a road
cell stays walkable. In the tile map the low 11 bits are the tile number and the top 5 are flags.

A tile number nearly always carries the same value: of the tiles in use, 5 of 184 (forest), 4 of 196
(swamp) and 17 of 289 (dungeon) show a second value, on a handful of cells. So each tile has a
class, which `w2tileset::tile_classes` works out.

## Level: `data/maps/*.bin`

Little-endian. Read for all 71 files (24 campaign levels, 4 demo levels, 42 custom maps and
`test.bin`), with every byte of each file accounted for. `test.bin` uses an older layout: see the end.

| Offset | Size | Meaning | Evidence |
|---|---|---|---|
| 0x00 | u32 | allowed features (bit set) | war1gus; the loader overwrites it with 0x600880 for custom games |
| 0x04-0x35 | 5 bytes each | upgrade and spell levels per player | war1gus; not checked by us yet |
| 0x36 | 4 | `FF FF FF FF` | every level read |
| 0x5C | 5 x u32 | starting lumber, players 0-4 | human01: 400 / 1000 |
| 0x70 | 5 x u32 | starting gold, players 0-4 | human01: 1000 / 1000 |
| 0x84, 0x86 | u16 | race of player 0, player 1: 0 Human, 1 Orc | human01 0,1; orc01 1,0; the loader tests them when swapping unit types |
| 0x94 | u16 | offset of the objective text (0 = none) | text found there in every campaign level |
| 0xCA | u16 | next level (resource number) | human01 -> human02, orc01 -> orc02 |
| 0xD0, 0xD2 | u16 | terrain `.vmp`, `.vcm` (resource numbers) | see above |
| 0xD4, 0xD6, 0xD8 | u16 | tileset `.vmx`, `.vra`, `.ppl` (resource numbers) | see above |
| 0xDA | u16 | colour cycle switch mask | see above |
| 0xDC | 3 bytes each, then 0 | colour cycle ranges | see above |

### After the header: three sets of lists

The loader (`004EB6B0`) reads on from the byte after the colour cycles:

1. **Number lists: the computer's attack routes.** `u16` values, each list ended by `FFFF`; an
   `FFFF` where the next list would start ends the set. The game keeps a pointer to them and skips
   them here. Empty in most levels (so the file shows `FF FF FF FF`).
   Meaning (a hint from Zelya on forum.war2.ru, topic 3128, checked on 70 files on 2026-11-24, of the game's 71: see the note above):
   the first list is pairs `{i16 chance, u16 offset}`, one per route; each later list is one
   route, as points `{i16 units, i16 x, i16 y}` in tiles. A pair's offset counts 16-bit words
   from the start of this data to its route. In all 20 levels that have routes the chances add up
   to exactly 100 and every point is on the map. `orc01`: `46 5 1E C` = 70% for the route at
   word 5, 30% for the one at word 12. The reader gives them as `Level::routes`: each route's
   chance and its points. What a point's `units` number does in the game is not known.
2. **Choice lists.** Each is a list of `u16` file offsets ended by `FFFF`; an empty list ends them. For
   each list the game picks **one** entry at random and places it.
3. The blocks and the objective text the offsets point to, in any order.

What an entry points to depends on how the level was started, which the file does not say:

- **Campaign and demo levels:** one choice list with one entry, pointing straight at a block.
- **Custom-game maps (`one_*`, `two_*`):** two choice lists. The first has one entry (the gold mines);
  the second has one entry per possible start (1 to 6). An entry points to one or two `u16` block
  offsets, the second or third value being `FFFF`: the first block is one side's start, the second the
  other side's.

Custom maps write every block as **player 0 with Human units**. The loader hands the two blocks to
different players through two small tables (`0070A3D8` = 0,1,2,3,4 and `0070A3E0` = 1,0,2,3,4), and if
a side plays Orc it swaps each unit for its twin through the table at `00706400`
(0-13 and 32-49 swap in pairs: Footman / Grunt, Farm / Farm ...; 14-31, 50 and 51 map to themselves).

Example, `one_f01`: mines block, then four starts pairing one of two small player bases (Town Hall +
Farm) with one of two full computer bases (25 or 26 units and buildings).

### A block

Units until `FF FF`, then road runs until `FF FF`, then wall runs until `FF FF` (loader `004EB5A0`).

| Byte | Meaning |
|---|---|
| 0 | x in half tiles (tile = x / 2; the loader multiplies by 8 for pixels) |
| 1 | y in half tiles |
| 2 | type |
| 3 | player (0 and 1 = the two sides, 4 = neutral) |
| 4, 5 | optional: `FE nn` |

Road and wall runs are 5 bytes: x1, y1, x2, y2 (half tiles), player. Roads and walls are not in the
terrain file.

### Gold in a mine

Confirmed in the loader: after creating the unit, if the next byte is `FE` the game stores `nn * 256`
in the unit, and for a gold mine (type 50) rounds that down to a whole hundred.

| `nn` | Gold |
|---|---|
| 0x0C | 3000 |
| 0x1E | 7600 |
| 0x28 | 10200 |

A mine **without** the suffix keeps what the unit-creation routine (`005095A0`) gave it: a random
26000-34100 in a one-player game, 40000 when two people play. All custom maps and `demo01` are like this.
(war1gus reads the byte as "x 250, approximately"; the game says x 256, rounded down to hundreds.)

### Unit types

| Types | Units | Evidence |
|---|---|---|
| 0-13 | Footman, Grunt, Peasant, Peon, Catapult (H), Catapult (O), Knight, Raider, Archer, Spearman, Conjurer, Warlock, Cleric, Necrolyte | placement in the levels; the Human / Orc swap table; hit points |
| 14-18 | Medivh, Lothar, Wounded, Griselda, Garona | each appears in exactly the mission about them: 14 in `human08`, 15 and 16 in `human04`, 17 in `orc04`, 18 in `orc08` |
| 19, 21-25, 27, 28 | Ogre, Spider, Slime, Fire Elemental, Scorpion, Brigand, Skeleton, Daemon | only in dungeon levels; hit points 60, 30, 150, 200, 30, 40, 30, 300; same order as the sprite files and war1gus |
| 26 | the skeleton Raise Dead creates | the game creates a unit with `push 1Ah` at `004F5336`; 40 hit points |
| 31 | Water Elemental | the summon routine at `004F5398` creates type 31 for one spell and type 28 (Daemon) for the other, 255 magic each (and Scorpion 24 or Spider 21 for 60); the name table calls 31 "Elemental" with its own portrait (52) |
| 20, 29, 30 | unused slots | the name table calls all three "Dragon" and gives them the Ogre's portrait (44); nothing in the game creates them and no level places them; 250 hit points. The game has no dragon picture: its 14 creature sprite files are all taken by other types (`hd/units/sprites.json` lists every sprite). Which sprite these slots would be drawn with was **not found** (no per-type sprite table turned up in the program) |
| 32-49 | Farm, Barracks, Church / Temple, Tower, Town Hall, Lumber Mill, Stables / Kennel, Blacksmith (Human even, Orc odd), Stormwind Keep, Blackrock Spire | 48 only in `orc12`, 49 only in `human12` |
| 50 | Gold Mine | |
| 51 | **a dead body** | never placed by a level: the game turns a man's own record into type 51 when he has finished dying (`004DF745`), and Raise Dead looks for exactly these (`004F52E0`). See "The dead" under "Saved games". The name table calls the slot "Blacksmith" (a copy of 46's entry); 255 hit points, 1 x 1 |

**Since 2026-11-29 none of these numbers is typed into the tool.** `program.rs` reads them from
the installed `Warcraft.exe` each time the tool runs, by the addresses below. An address holds
for one build only, so the program is checked first: 3,545,808 bytes and header stamp
`699E136E`, which is Warcraft I Remastered 1.0.0.2762; any other is refused, with the reason.
Before the typed tables were removed, every number of every type was compared with what the
program gives (60 type numbers, all equal), and afterwards the 187 maps were rebuilt and came
out byte for byte the same.

Tables in the game give one entry per type, and `w1r-port units` prints them all:

- **Hit points** at `00708390`, one `u16` per type (`level::hit_points`).
- **Unit numbers** (2026-11-25, `level::stats`), one byte per type:

  | Table | At | Types | Examples |
  |---|---|---|---|
  | gold / 10 | `0070842C` | 52 | Footman 40, Catapult 90, Knight 85, Farm 50, Town Hall 40 |
  | lumber / 10 | `00708464` | 52 | Catapult 20, Archer 5, Farm 30, Town Hall 40 |
  | time to make / 10 | `0070849C` | 52 | Footman 60, Peasant 75, Farm 100, Barracks 150 |
  | range | `00708688` | 32 (units) | Catapult 8, Archer 5, Spearman 4, Conjurer 3 |
  | armor | `007086A8` | 32 | Footman 2, Knight 5, Archer 1, Slime 10 |
  | damage that armor reduces | `00708748` | 32 | Footman 9, Knight 13, Catapult 255, Daemon 65 |
  | damage that armor cannot touch | `00708768` | 32 | Footman 1, Archer 4, Spearman 5, casters 6, Water Elemental 40 |

  The cost and time tables also hold numbers for things nobody can make (Medivh 2500 gold, a
  spider 200, a time for the keeps and the mine); `stats` only reports them for the fourteen
  trainable units and the sixteen buildings. The byte table at `00708788` (units 0-31, mostly 12)
  is what a unit shoots (see "The Human Catapult and its shot"). One at `00708254` (52 entries:
  Footman 40, Peasant 60, catapults 105, Farm 20) is still not worked out.
- **Sight** (2026-11-29) is not a number in a table. At `007082C0` each type has the address
  of a small routine, and there are five of them (`004EBB30`, `004EBB80`, `004EBBD0`,
  `004EBC20`, `004EBC70`). They differ only in one number, stored as the width and the height
  of a square, and in the stencil they name (five stencils of `u16` cells from `0070A5FC`,
  each a square with its corners cut). So a type uncovers a square of that many map cells:

  | Square | Types |
  |---|---|
  | 5 | Footman, Grunt, Peasant, Peon, Cleric, Spider, Scorpion, Brigand, raised Skeleton, Gold Mine |
  | 7 | Knight, Raider, Warlock, Necrolyte, the heroes, Ogre, Slime, Fire Elemental, Skeleton, Daemon |
  | 8 | every building |
  | 9 | Archer, Spearman, Conjurer, Water Elemental |
  | 11 | both catapults |

  The two races are not quite twins here: the Conjurer has 9 and the Warlock 7, the Cleric 5
  and the Necrolyte 7. Taken as cells each way from the unit that is 2, 3, 4 and 5, against
  Warcraft II's sight of 4 for a Footman and 9 for a Ballista. That the cells are whole map
  cells (not half cells, which is how a level file places units) is not checked in a game.
  OdinWar1's `native_vision_data.odin` named the stencils' place.
- **Walking pace** (2026-11-29) is in the unit script: the walking state moves the unit a
  pixel at a time with waits between (`unitscript::pace`). Ticks to cross one map cell, before
  any upgrade: Spider and Scorpion 30; Peasant, Peon, Knight, Raider, Archer, Spearman,
  Lothar 40; Water Elemental 44; Footman, Grunt, Ogre, Daemon 47; the four casters 56;
  Skeleton 63; the catapults 88. Warcraft II by the same count: Footman, Peasant, Archer 15;
  Knight, Ogre, Lothar 11; Mage 17; Ballista and Catapult 31. The two games' ticks are not
  the same length, so only the order within a game compares: in Warcraft I a Peasant
  outwalks a Footman and a Knight is no faster than an Archer until its mount is upgraded
  (the script's code 7 is the wait an upgrade shortens). Speed cannot travel in a map:
  Warcraft II's unit data has no field for it.
- **Research** (2026-11-29). An equipment upgrade costs 750 gold for its first step and 1500
  for its second (`007082BC`: 75, 150, a tenth each). The ten research slots take 140, 120,
  140, 140, 140, 140, 120, 120, 120, 120 (`00708818`). Both tables were pointed at by
  OdinWar1's `research.odin`, which names the slots (0 arrows and spears, 1 swords and axes,
  2 horses and wolves, 3-5 the Tower's spells, 6-8 the Church's and Temple's, 9 shields).
  **Which slot is which is now read from the game** (2026-11-29). Its command buttons are a
  table of 24-byte records at `0070C970` (189 of them), each with a picture number, the
  game's own name for the button, a number it carries and the routine it calls. A research
  button (it calls `004ECCE0`) carries its slot; a spell's button (it calls `004ECC60`)
  carries its order; and the two that belong together show the same picture:

  | Slot | The game's names | Unlocks | Gold | Time |
  |---|---|---|---|---|
  | 0 | `upgrade_arrow`, `upgrade_spear` | | 750, then 1500 | 140 |
  | 1 | `upgrade_sword`, `upgrade_axe` | | 750, then 1500 | 120 |
  | 2 | `upgrade_horse`, `upgrade_wolf` | | 750, then 1500 | 140 |
  | 3 | `research_minorsum` | `summon_scorpion` (order 25), `summon_spider` (24) | 750 | 140 |
  | 4 | `research_fire`, `research_poison` | `summon_fire` (26), `summon_poison` (27) | 1500 | 140 |
  | 5 | `research_majorsum` | `summon_elemental` (22), `summon_daemon` (23) | 3000 | 140 |
  | 6 | `research_healing`, `research_raising` | `spell_healing` (17), `spell_raise` (20) | 750 | 120 |
  | 7 | `research_seeing`, `research_vision` | `spell_seeing`, `spell_vision` (both 18) | 1500 | 120 |
  | 8 | `research_invisibility`, `research_armor` | `spell_invisibility` (19), `spell_armor` (21) | 3000 | 120 |
  | 9 | `upgrade_hshield`, `upgrade_oshield` | | 750, then 1500 | 120 |

  This agrees with OdinWar1's order, and the game's names agree with the names given to the
  spells below from what their routines do. `w1r-port units` prints the table. The price of researching a spell is
  not in a table. The routine that prices research (`004F66B0`) branches on the slot: slots
  0, 1, 2 and 9 look up the equipment table by the steps already held, and slots 3 to 8 each
  load one number and multiply it by ten: **750, 1500, 3000, 750, 1500, 3000 gold**.
  `program.rs` reads those six numbers out of the routine's own code, checking the
  instructions round each one.
- **Spells** (2026-11-29). A unit's order is a number; orders 17 to 27 are the spells. A table
  of `u16` at `0070C398` gives the magic a caster must have to be given each order (the only
  routine that reads it is the command button's, `004ECC60`), and a table of routines at
  `0070C4F8` gives what each spell does. Every routine was read; each checks for the same
  amount the table holds and then takes it:

  | Order | Spell | Magic | What its routine does |
  |---|---|---|---|
  | 17 | Healing | 3 for each hit point | `004F5020`: mends what the target has lost, at most 40 points a cast and no more than the magic pays for; not on buildings. On a Daemon (type 28) it takes the hit points away instead |
  | 18 | Far Seeing, Dark Vision | 50 | `004F50F0`: uncovers the map round the chosen spot |
  | 19 | Invisibility | 125 | `004F5150`: sets a timer of 3000 on the target |
  | 20 | Raise Dead | 70 for each body | `004F5290` (read as bytes only: it compares with 70 and takes 70) |
  | 21 | Unholy Armor | 125 | `004F5190`: sets a timer of 1000 on the target and halves its hit points (to 1 if it has 30 or fewer) |
  | 22, 23 | Water Elemental, Daemon | 255 | `004F5390`: makes unit type 31 or 28 |
  | 24, 25 | Spiders, Scorpions | 60 each | the same routine: type 21 or 24, up to four while the magic lasts |
  | 26 | Rain of Fire | 50 | `004F5230`: four fires; the order repeats while there is magic |
  | 27 | Poison Cloud | 50 | `004F5200`: one cloud |

  The spell names are ours, given by what each routine does (the summons by the unit type they
  make). The game's own button names say the same (`spell_healing`, `spell_seeing` and
  `spell_vision`, `spell_invisibility`, `spell_raise`, `spell_armor`, `summon_elemental`,
  `summon_daemon`, `summon_spider`, `summon_scorpion`, `summon_fire`, `summon_poison`), and so
  does OdinWar1's `native_ai_spells.odin`, which pointed at the table.
  How long the two timers last in seconds, and how much a fire or a cloud hurts, are not read.
- **How a blow is worked out** (routine `004DA8FA`): the attacker's two damage numbers are read;
  the weapon upgrade adds 2 per level (table `00705CC8`) to the armor-reducible part, or for
  Archers and Spearmen to the other part. A random number 0-32767 is drawn (`004E5A30`) and if it
  is 26214 or more the blow **misses** and does nothing: one blow in five. Otherwise the damage is
  `untouchable + max(0, reducible - armor - 2 x armor upgrade)`, at most 255. Nothing else is
  random. (An earlier note here and in `phase0-findings.md` said "minimum damage plus a random
  part": that was from the manual's wording and is wrong. The game's own name for the reducible
  part, "random damage", is misleading.)
- **Size in tiles** at `007084D8`, two `u16` (width, height) per type (`level::footprint`). Units are
  1 x 1; Farm, Tower and Blacksmith 2 x 2; Barracks, Church, Temple, Town Hall, Lumber Mill, Stables
  and Gold Mine 3 x 3; **Kennel 3 x 2**; Stormwind Keep and Blackrock Spire 4 x 4. Evidence: the
  routine that places a new unit (`005098D0`) is handed a pointer into this table.
- **Name and portrait** at `0070E058`, 8 bytes per type: `u16` portrait number, `u16` flag, pointer
  to the name's key in the strings file (`unit_human_footman_name` ...). The flag is 1 for the four
  spell casters and the five summoned types (Spider, Scorpion, raised Skeleton, Daemon, Water
  Elemental): the screen code at `004CEC3B` tests it before drawing an extra bar, so it most likely
  means "has magic" (`level::has_magic`).

### Not understood yet

- Header fields 0x3A-0x5B, 0x88-0x93, 0x98-0xC9, 0xCC, 0xCE.
- `.vcm` values 12 and 32 (dungeons).

**Leads for all of these, 2026-11-29:** the third-party editor War1Edit names them (mission
flags at 0x8E, rescue count at 0x92, the computer's attack settings, building timings, music,
start camera; 12 = dungeon door, 32 = mission exit). Ten levels of the game's own files fit its
names. See `docs/references/war1edit-war1load-reference-2026-11-29.md`. The reader has not been
changed yet: each field is to be checked on all 71 files first.

### The older layout: `test.bin`

`test.bin` (resource numbers 132 and 133) is an early draft of Human mission 1: the same map
(`forest10`), the same 18 units and two roads, the objective in capitals ("BUILD: 6 FARMS 1 BARRACKS"),
400 lumber for both sides instead of 400 and 1000. Two things differ in the layout:

- The header is 20 bytes shorter: the `FF FF FF FF` marker is at byte 34 instead of 54, so the
  per-player area at 0x04 holds six 5-byte fields instead of ten. Every later header field sits 20
  bytes earlier (lumber at 0x48, gold at 0x5C, races at 0x70, text offset at 0x80 ...).
- There are no number lists: the choice lists follow the colour cycles directly.

The reader tells the layouts apart by where the marker is (`Level::old_layout`). The game itself
would read this file with the newer offsets, so it is a leftover, not a playable level.

## Warcraft II Remastered's terrain files (what a Warcraft I tileset has to become)

Worked out on 2026-11-23 from the loose files under `C:\Program Files (x86)\Warcraft II Remastered\x86\Data`.
The game's program names every one of these paths, so these are the files it loads.

### Classic tileset: `Art\bgs\<Folder>\<name>.vr4 / .vx4 / .cv4 / .ppl`

Folders: `Forest\forest`, `Iceland\iceland` (Winter), `Swamp\swamp` (**Wasteland**), `XSwamp\xswamp` (Swamp).

- `.vr4`: 8x8 mini tiles, 64 bytes each: the same as Warcraft I's `.vra`. (forest 3502)
- `.vx4`: a 32x32 megatile = sixteen `u16`, four rows of four. `value >> 2` = mini tile number,
  bit 1 flips left-right, bit 0 top-bottom: Warcraft I's `.vmx` grown from 2x2 to 4x4. (forest 372)
- `.cv4`: 158 groups of 42 bytes: sixteen `u16` megatile numbers (0 = empty slot), eight bytes of
  terrain type, a `u16` of flags. A map's tile number is `group * 16 + slot`, which matches the
  known tile numbers (0x001x light water, 0x005x grass, 0x007x forest ...).
  Flags seen: 0x40 water, 0x01 grass, 0x11 shore, 0x81 forest and rock, 0x8D / 0x89 Human / Orc wall.
- `.ppl`: 256 colours, 6 bits per channel. Terrain uses entries 16-95 (plus 0 and 239); entries
  0-3, 10-15, 96-211 and most above are identical in all four tilesets (units and screen).
- `n?_tree.bin`, `n?_rock.bin`, `n?_wall.bin`: tables for redrawing edges when a tree is cut, a
  rock blown up or a wall changed. Same layout as Warcraft I's tile tables; see "Warcraft II's
  own tables" under "Tile tables" below.

Megatiles 0-15 are blank in all four tilesets, and the picture sheets below number their frames
from megatile 16: frame `swamp_0` shows megatile 16 (372 megatiles and 356 frames in forest, 384
and 368 in xswamp).

Evidence: file sizes divide exactly (6636 = 158 x 42); the largest `.vx4` value is the last mini
tile; and files **written** by `w1r-port tileset` in this layout are drawn correctly by PUDForge
(`PUDForge --tilesheet 2 --data <folder>`), a program that knows nothing about this project.

### What the game draws from

| Mode | Files | Frame per megatile |
|---|---|---|
| Classic graphics | `Art\hd\classic\classic_<name>.png` + `.json` (one sheet with terrain, units and fog) and `<name>_mapColors.bin` (minimap, 16 bytes per megatile) | 32 x 32, named `<Folder>/<name>_<n>` |
| HD graphics | `Art\hd\bgs\bgs_<Name>.png` + `.json`, water in `bgs_water_<Name>` | 216 x 216, named `<name>_<n>` |

Warcraft I Remastered has the matching files for its own tilesets, made with the same tool
(TexturePacker): `hd\bgs\bgs_Dung.png` + `.json` (338 frames of 259 x 259, `dung_<tile>`),
`hd\classic\classic_dungeon.png` + `.json` and `dung_mapColors.bin` (one byte per tile). So the
HD dungeon art exists and is keyed by the same tile numbers we already read.

**An HD frame is the whole tile and nothing more**, in both games (checked 2026-11-23 with
`w1r-port frames --edges`, `seam` and `fit`):

- every pixel is fully opaque, up to the last one at each edge: no soft, see-through border;
- the strip at one tile's edge does not repeat the start of its neighbour on a real map (tried
  for every spacing; there is no spacing where the two strips agree), so tiles do not overlap;
- shrinking a frame onto its classic tile matches no better with a few pixels trimmed off.

So 259 and 216 are just the size each game paints a tile at (216 = a tenth of a 2160-pixel
screen), and a Warcraft I HD tile becomes a Warcraft II one by shrinking it to 216 / 259 = 83%.

### `w1r-port tileset <forest|swamp|dungeon>`

Writes a Warcraft I tileset as the four classic files (`w1_formats::w2tileset`):

- every Warcraft I tile becomes one megatile, every pixel doubled. Megatiles 0-15 stay blank, as
  in Warcraft II's own files. From 16 on they come in the order Warcraft II's tables need: the
  tree table's rows, then the tiles written as rock, then all the others in Warcraft I's order
  (see "Warcraft II's own tables"). Frame `n` of the picture sheets is megatile `n + 16`;
- the three tables `n?_wall.bin`, `n?_tree.bin`, `n?_rock.bin` for the tileset whose place is taken;
- each Warcraft I mini tile becomes four, so the dungeon's 958 become 3833 (Warcraft II's own
  tilesets have 3502 to 3843);
- tiles of one class (open, no building, water, blocked) fill groups of sixteen, with the flags
  Warcraft II's own groups of that kind carry; `tile-ids.tsv` lists Warcraft I tile -> map tile number;
- colours go into palette entries 16-95; the rest of the palette is kept from the Warcraft II
  tileset whose place is taken. See "Water animation" below for how the entries are shared out.
  The numbers are at the end of that section. This limit is for classic graphics only: the HD
  sheets have full colour.

  (An earlier note here said only tiles "no map uses" lose colours. That was wrong: see "Tile
  tables" below.)
- the HD sheet `Art\hd\bgs\bgs_<Name>.png` + `.json`: Warcraft I Remastered's own HD tiles shrunk
  from 259 to 216 pixels (each new pixel the average of the area it covers), laid out and named
  like Warcraft II's sheets (18 frames to a row, one spare pixel around each).

It then reads its classic files back and compares all tiles with the originals, pixel for pixel.

- the HD water sheet `Art\hd\bgs\bgs_water_<Name>.png` + `.json` (see "Water animation").
- the classic sheet `Art\hd\classic\classic_<name>.png` + `.json`. The game's own sheet holds
  terrain, units and fog in one picture (2835 frames in the Wasteland's). Only its terrain frames
  (`<Folder>/<file>_<n>`, megatile `n + 16`, 32 x 32) are repainted, in place, so the JSON is copied
  unchanged; stock frames past our last tile are blanked. The sheet is a PNG of **palette
  indexes** (8 bits per pixel, PNG colour type 3) and is written back the same way, with the
  palette it came with (see "Water animation").
- the minimap colours `Art\hd\classic\<file>_mapColors.bin`: 16 bytes per megatile from number
  16 on, one palette index per mini tile. The rule was read off the stock files: the byte is the
  mini tile's pixel at column 7, row 6, taken before any flip (22,104 of 22,104 bytes match across
  the four tilesets).

**Tested in the game (2026-11-24, `W1 human04`, HD graphics):** the game accepts groups laid out
this way, the HD sheet and the almost empty water sheet. **Classic graphics:** the first classic
sheet showed as noise, because it had been written as a true-colour picture; with the corrected
one (palette indexes) the dungeon draws correctly in the game. The carpet flashed there, because
its colours sat on a loop the Wasteland animates (see "Water animation"); fixed in the converter
and confirmed in the game. **Tested in the game (2026-11-25, `W1 human01`, HD graphics):** the
megatile order and the three tables: trees can be cut. **Not done:** doors and walls as things that
can be broken.

### One set of map tile numbers for forest and swamp

Warcraft II's four tilesets are numbered alike, which is why the game can show any map in any of
them. Warcraft I's forest and swamp are not: of the 283 tile numbers both have, 140 are the same
kind of ground. So since 2026-12-07 the two are written with one shared numbering
(`w1_formats::shared`):

- every tile of the forest and every tile of the swamp has a map tile number of its own (594 in
  44 groups). The forest's are the ones it would have alone, the swamp's follow;
- in a tileset's group file (`.cv4`) a number of its own leads to that tile's megatile, and a
  number of the other tileset to the megatile of the **partner** tile;
- a group carries the same terrain type and flags in both files, and a map's movement and action
  values are written from the map's own tiles, so nothing a match depends on changes with the
  tileset;
- a cell written as forest or rock has, in both files, a megatile inside the tree rows or the
  rock rows (the game reads it as a row of that table);
- megatiles, mini tiles, palettes, the three tables and every picture sheet are as before: their
  frames go by megatile, and the megatiles did not move.

Partners: fog, walls, rubble, roads and trees pair up by their place in the tile tables.
Ordinary terrain is listed in `crates/w1-formats/src/forest_swamp_pairs.tsv`. The dungeon keeps
its own numbers: its tiles have no counterparts outdoors.

### Winter: the forest in Warcraft II's winter colours

Warcraft I has no winter tileset. `w1r-port tileset winter` writes the forest for Warcraft II's
Winter place: shapes from Warcraft I's forest, colours from the player's own Warcraft II winter.

What a pixel is decided from its colour and its tile's kind (plain ground; a tile with water that
is not a bridge; a tree's; a wall's):

| pixel | becomes |
|---|---|
| blue (blue over red by more than 30 and over green by more than 20) | winter water |
| green (green over red by more than 6, and over blue) | snow; in a tree's tile, if plain grass has no such green, pine |
| anything else in a wall's tile | winter wall stone |
| anything else lighter than 70 in a tile with water | ice |
| the rest | classic: the nearest still colour. HD: unchanged |

Within a material a pixel keeps its rank: as light among the forest's grass as its new colour is
among the snow of the game's plain snow pieces, and so on. The game's pieces are read from its own
winter files by map tile number (water `0x10`-`0x13`, `0x20`-`0x23`; ice `0x30`-`0x32`,
`0x40`-`0x42`; snow `0x50`-`0x6F`; trees `0x70`-`0x72`; wall `0x90`, `0x92`, `0x94`).

- **Classic** (`w1_formats::winter`): the palette file is the game's own winter palette,
  unchanged, so nothing has to be fitted in and the animated entries are where the game expects
  them. A mini tile is a tree's only if nothing but tree tiles use it; otherwise wall comes before
  shore and shore before plain.
- **HD** (`crates/w1r-port/src/hdwinter.rs`): the colours are measured on the game's own HD winter
  sheet (`bgs_Ice`). In a wall's tile, too, a green that plain grass is not made of is the wall's
  (the HD walls have pale green tops). How see-through a pixel is does not change. The land frames
  of the water sheet are painted by the same rules.

The megatiles are the forest's and so are the map tile numbers (the group file is the forest's,
byte for byte): a forest map shows in winter as it is, a swamp map through its forest partners.
The tool will not take its colours from a winter that is not the game's own.

**Wasteland** (`w1r-port tileset wasteland`) is the same work with the colours of Warcraft II's
wasteland, for a forest or swamp map played with the setup screen on Wasteland: grass becomes
its cracked ground, a shore's light rim its mud, trees its trees, walls its stone. The pieces are
read by the same map tile numbers from the wasteland's own files (`Art\bgs\Swamp`, `bgs_Swamp`).
Of its ground pieces only the earthy colours count (red over blue by more than 30): the ground
there has grey stones in it, which would speckle a light patch of grass. The winter takes, of its
ground, the snowy colours (the three channels within 40 of each other, lighter than 110).

### Terrain for the plugin: lots by the kind of map

`w1r-port unit-sheets` builds the terrain for the plugin to hand over, so that no file in a game
folder has to be replaced. The game asks for a tileset's fourteen files by that tileset's own
names whatever the map is, so each is built once for every kind of map that can be shown in it:

| lot's folder (beside the other built files) | kind of map | game's tileset | what is in it |
|---|---|---|---|
| `terrain-outdoor-forest` | forest or swamp | Forest | Warcraft I's forest |
| `terrain-outdoor-swamp` | forest or swamp | Swamp (`XSwamp`) | Warcraft I's swamp |
| `terrain-outdoor-winter` | forest or swamp | Winter (`Iceland`) | the forest in winter colours |
| `terrain-outdoor-wasteland` | forest or swamp | Wasteland (`Swamp`) | the forest in wasteland colours |
| `terrain-dungeon-forest`, `-winter`, `-wasteland`, `-swamp` | dungeon | each of the four | Warcraft I's dungeon |

A built file is named after the game's path under its data folder with the strokes turned into
underlines (`Art_bgs_Forest_forest.vr4`). In `built.txt` a terrain lot is fourteen lines
`stock <tab> <path with forward strokes> <tab> <size of the game's own file>` and a closing line
`terrain <tab> <outdoor|dungeon> <tab> <forest|swamp|winter|wasteland> <tab> <folder>`. A lot is
handed over only while all fourteen of the game's own files have those sizes.

The classic sheet (`Art/hd/classic/classic_<era>.png`) holds a tileset's megatiles and the classic
frames of units and buildings together, so it is one of the fourteen: the tool takes the sheet its
tileset work wrote and paints Warcraft I's units and that tileset's buildings into it.

The kind of a map is in the map file: the converter writes Warcraft II tileset 2 into the `ERA `
section of a dungeon map and 0 or 3 into a forest or swamp map. The section is within the first
kilobyte of the file.

**The order the game asks in** (the plugin's list of file reads, 10 loadings of 10): `rez\upgrades.dat`;
the tileset's three tables `n?_wall.bin`, `n?_tree.bin`, `n?_rock.bin`; then the map begins to
load (`GameMapInit`) and asks for `.ppl`, `.vx4`, `.vr4`, the HD sheets, the classic sheet, the
descriptions and `_mapColors.bin`; `.cv4` comes after the map's loading has ended, before the
match starts. The tables, descriptions and classic files come through `SFileOpen`, the HD sheets
through `StbiLoad`, the classic sheet's picture through `TextureFileRead`. The game holds the
map's path when the wall table is asked for, which is why the plugin decides the terrain there.

### Water animation

**HD graphics: the same in both games, so it carries over as it is.** A tile with water has a
second frame in `bgs_water_<Name>`, called `<name>_<n>_water`, the same size as the tile's own.
It holds only the tile's land, with a soft see-through edge, and nothing where the water is. The
game draws moving water underneath (both games ship a 512 x 512 `waterMasks.png` for that) and
this frame on top. Open-water tiles have a frame that is completely empty. Warcraft I Remastered
has 34 such frames for forest and 46 for swamp, none for the dungeon. `w1r-port tileset` shrinks
them to 216 like the tiles and renames them. For the dungeon it writes a sheet with one empty
frame for tile 0, because the stock Wasteland sheet names megatiles that are dungeon tiles now.
Not tested in the game; whether an almost empty sheet is accepted is one of the things to try.

**Classic graphics: palette rotation, and the two games differ.**

| | Warcraft I | Warcraft II |
|---|---|---|
| Entries | two loops of 6: 114-119 and 121-126 | several loops, **different for each tileset** (table below) |
| Step | colours move to the next higher entry | to the next lower entry in PUDForge (`set_water_phase`); the game's own direction not checked |
| Speed | one step every 10 ticks | a rate per loop, 8 to 20 (table below; taken to be ticks per step, as in Warcraft I) |

Warcraft II's loops come from a table in `Warcraft II.exe` at `008C4188`: four blocks of 0x88
bytes, one per tileset in the order of the map's tileset number, each a list of 16-byte records
(`u16` rate, first entry, last entry, five zero words), found by searching for 38, 47 next to
64, 70:

| Tileset | Loops (entries, rate) |
|---|---|
| Forest | 40-47 (10), 48-54 (12), 240-244 (20), 205-207 (20), 3 (8) |
| Winter | 38-47 (8), 48-56 (12), 240-244 (20), 3 (8) |
| Wasteland | 38-47 (12), **64-70 (8)**, 240-244 (20), 3 (8) |
| Swamp | 38-47 (12), 88-95 (8), 240-244 (20), 5-9 (8), 3 (8) |

**The forest's water loop is really 38-47, whatever the table says** (seen in the game on
2026-11-25, classic graphics, `W1 human01`). With the table's 40-47 trusted, two still colours
(a cream and a grey-green) had been put on entries 38 and 39, and in the game they travelled
through the water's entries: cream speckles flashed all over the lake and along the shore, in
step with the ripple. So entries 38 and 39 take part in the rotation, as in the other three
tilesets and as PUDForge has it for all four. `W2_LOOPS` now says 38-47 for the forest, which
leaves 64 entries for still colours instead of 66. Why the table differs is not known.
Confirmed in the game the same day: with the water on 38-47 the lake ripples in plain blues and
the speckles are gone.

The first loop of each is the water: in all four tilesets the water megatiles (groups 1 and 2,
flag 0x40) use exactly those entries plus one still colour, and PUDForge's `art.hpp` has
`kWaterFirst = 38`, `kWaterCycle = 10` (MIT; read for the fact, no code used). The second loop
is inside the entries terrain uses, so a still colour put there is animated by the game.

That is what happened in the first game test (2026-11-24): the dungeon's carpet reds had landed
on Wasteland entries 65-67, and the carpet flashed between red, gold and orange as the game
rotated 64-70. In Warcraft I the carpet is still: its colours are entries 42-46, in none of the
dungeon's loops. `w2tileset::W2_LOOPS` now holds the table and still colours avoid every loop.

Classic mode really is drawn through the palette in the Remaster: the classic sheet
`classic_<name>.png` does not hold true colours. It is a PNG of palette indexes (colour type 3,
8 bits), and the palette stored inside the PNG is the **forest** one for all four tilesets (255
of its 256 entries equal `forest.ppl` x 4; entry 0 is magenta). The game uses the indexes and
applies the map's own, rotating palette when it draws. So in classic mode our `.ppl` is what
counts, and anything on entries 38-47 rotates. Warcraft I Remastered's `classic_dungeon.png` is
stored the same way.

(Mistake made here on 2026-11-23: the sheet was read with the indexes turned into colours, taken
for a colour picture, and written back as one. The game then read colour bytes as indexes and
classic graphics showed striped noise, units included. `atlas::Indexed` now reads and writes the
indexes untouched; the corrected sheet differs from the game's own only inside the terrain frames.)

What `w1r-port tileset` does about it (`w2tileset::water_ring`):

- Still colours never go on a loop of the tileset whose place is taken, or they would flicker.
  A loop with nothing to animate gets one colour in all its entries, which rotates without
  changing, so its first entry serves as one more still entry. That leaves, for still colours:
  dungeon in Wasteland's place 65 entries (63 + 2), forest in Forest's 64, swamp in Swamp's 63.
- The water loop has 8 or 10 entries and cannot repeat every 6 steps, so the ripple is stretched:
  ring colour `j` is the Warcraft I colour at step `j x 6 / length`, blended between the two
  nearest steps, and each animated entry goes to the ring entry nearest the same point of the
  ripple. The water ripples as in Warcraft I, over 8 or 10 steps instead of 6.
- Warcraft I's two loops share the water loop for now, each ring colour being the average of
  the two. **Possible improvement:** every Warcraft II tileset has a second loop (7 to 9 entries),
  so Warcraft I's second loop could have one of its own. They would run at different rates
  (Warcraft I runs both at the same rate), so it is not obviously better; not tried.

Classic colours after this change: dungeon 7 colours share an entry with a near colour (at most 11
apart on the 0-255 scale), forest 20 (at most 7), swamp 13 (at most 8). HD is exact.


### Tile tables: walls, rubble, roads, trees (`n?_wall.bin`, `n?_rubb.bin`, `n?_road.bin`, `n?_tree.bin`)

Each tileset has four small tables (resource numbers 185-188 forest, 189-192 swamp, 193-196
dungeon, in the order rubble, wall, road, tree) for the tiles the game puts down itself. They are
why 127 forest, 87 swamp and 49 dungeon tiles are in no terrain file: most of those are not unused.
Warcraft II has the same kind of file with the same layout (its `nf_tree.bin` begins with the same
numbers), which is good news for making cut trees work there.

Layout (`w1_formats::tiletables`): `u16` columns, `u16` rows counting a heading row, then the
values. The low 12 bits of a value are a row number, and a value may carry the mark 0x1000.

The loader (`00507B51`) reads the four tables and lays the tiles out one table after another,
after the ten fog tiles:

| Tiles | forest | swamp | dungeon | What |
|---|---|---|---|---|
| fog | 0-9 | 0-9 | 0-9 | tile 0 black, 1-9 the fog's edges (the only HD frames with see-through pixels) |
| walls | 10-40 | 10-41 | 10-45 | in the dungeon these are doors |
| rubble | 41-55 | 42-56 | (none) | where a building stood |
| roads | 56-70 | 57-71 | (none) | cobblestone |
| trees | 71-95 | 72-96 | (none) | forest pieces; the last one is the stumps |

How the game uses them:

- **Roads and walls** (`00508010`): a cell's piece is picked by which of its four neighbours
  hold the same thing (16 cases, through the tables at `0070F9E8` roads and `0070F9C8` walls).
- **Walls**: a row whose own entry is marked 0x1000 stands and blocks. Unmarked rows are what is
  left of a wall; when the game puts one down (`00508180`) it clears the cell's wall bits, so the
  cell is open again. Forest: rows 24-30 (tiles 33-39) are the remains. Dungeon: tiles 31, 42, 45.
- **Rubble** (`00507710`): swaps the tile, leaves passability alone, and skips road cells.
- **Trees** (`00507DE0`, `00507D70`): a row is a tree while its own entry is unmarked. The one
  marked row (25: forest tile 95, swamp tile 96) is the stumps, and the game clears the blocked
  bit when it puts it down.
- The dungeon's rubble, road and tree tables hold a single row each: stand-ins, since dungeons
  have none of those. The tiles they would name (46, 47, 48) are ordinary terrain.

So every tile now has a class (`w2tileset::TileClass`, printed by `w1r-port tileset`):

| Class | forest | swamp | dungeon |
|---|---|---|---|
| open (ground, rubble, stumps, wall remains) | 118 | 131 | 158 |
| open: dungeon entrance | | | 26 |
| no building (shore, bridge) | 44 | 42 | |
| road (walkable, nothing built on it) | 15 | 15 | |
| water | 22 | 26 | |
| tree | 24 | 24 | |
| blocked (rock, cave wall) | | | 95 |
| wall (dungeon: door) | 24 | 24 | 33 |
| fog, never terrain | 10 | 10 | 10 |
| spare: in no terrain file and no table, the game can never show it | 54 | 11 | 16 |

The spares are flower patches, planks and dirt edges (forest 132, 133, 145, 146, 184-195, 201, 217,
218, 224-240, 243-245, 253, 265-271, 287, 289, 300, 303-306; swamp 101, 118, 119, 121, 132, 141, 144,
145, 156, 157, 169). Pictures: `share\w1-forest-tiles-not-in-terrain-files.png` and the swamp one.

Nothing can be built on a road: not read from the code, confirmed by Maxx444 (2026-11-23) from how Warcraft I plays.
Walls are written to Warcraft II as plain blocked ground for now; Warcraft II's own wall rules
have not been looked at.

#### How a level's road runs become road cells (2026-11-25)

A level lists its roads as runs of four bytes: `x1, y1, x2, y2` in half tiles (see "A block").

- **Walking a run** (`00507E80`): all four are halved to whole tiles. If the first end is above
  the second (`y1 < y2`) the run goes down, in every other case right, one cell at a time, and it
  stops once it is past the second end either way. So a run only ever goes right or down.
  (`Segment::cells`)
- **Laying a cell** (`00507F10`): sets the cell's road bit (the low bits of its passability; the
  rest of the value is kept), then picks the piece for the cell and for its four neighbours again.
- **Picking the piece** (`00508010`): add 1 if the cell above is road, 2 for the left, 4 right,
  8 below. That number, 0 to 15, is looked up in a table in the program (`0070F9E8`):
  `13, 4, 3, 7, 1, 5, 13, 9, 2, 6, 15, 10, 12, 8, 14, 11`. The result is a row of the road table,
  and the tile is `first road tile + row - 1`. Walls use the same routine with the table at
  `0070F9C8`: `2, 2, 9, 3, 9, 1, 9, 5, 12, 12, 11, 6, 8, 4, 10, 7`.
  (`tiletables::ROAD_PIECE`, `WALL_PIECE`)

Because every change re-picks the neighbours, the end result only depends on which cells are
road, not on the order of the runs. Checked by eye on Human mission 1: its two runs give 11 cells,
a T with rounded ends, as in the game.

#### Warcraft II's own tables, and how cut trees are made to work (2026-11-25)

Warcraft II Remastered keeps three tables beside each tileset: `Art\bgs\<Folder>\n?_wall.bin`,
`n?_tree.bin`, `n?_rock.bin` (`nf` Forest, `ni` Winter, `ns` Wasteland, `nx` Swamp). The layout is
Warcraft I's: `u16` columns, `u16` rows counting the heading row, then the values.

| Stock forest file | Columns | Rows | Megatiles |
|---|---|---|---|
| `nf_wall.bin` | 2 | 86 | 16-101 |
| `nf_tree.bin` | 10 | 40 | 102-141 |
| `nf_rock.bin` | 10 | 38 | 142-179 |

- **The first 25 rows of `nf_tree.bin` are Warcraft I's `nf_tree.bin`, value for value.** Rows
  26-40 are extra pieces that behave like one of the first 25. The rock table has the same 25 rows
  again and 13 extra.
- **Tiles are found by position, as in Warcraft I.** The loader (`004EB120` in `Warcraft II.exe`,
  reading through `004EA900`) takes megatile 16 as the wall table's first row, puts the tree rows
  straight after the wall rows and the rock rows after the tree rows. The megatile numbers in the
  stock `.cv4` agree: 16-101 are in wall groups, 102-141 in forest groups, 142-179 in rock groups.
  Megatile 126 (tree row 25, the stumps) is in no group at all: the game only ever puts it down
  itself.
- **Cutting** (`004EB400`): the cell's action value must say forest (0xFFFE, or 0xFFFC). The row is
  `megatile - tree base + 1`; a row whose own entry is marked 0x1000 is already stumps. Otherwise
  the new row is read from the column for the neighbour that changed and written back as
  `tree base + new row - 1`. If the new row is marked, the cell's blocking flag (0x80) is cleared
  and its action value becomes ordinary land. The rock routine (`004EA980`) is the same with 0xFFFD.
- **The game trusts the action value.** A cell marked forest or rock whose megatile is outside
  the table's rows gives a row number that is far too large, and the game reads past the table.

What `w1r-port tileset` does with this:

- Megatiles from 16: Warcraft I's tree rows in order (25 for forest and swamp), then one row for
  every tile written as rock (walls and doors for now, cave wall), then everything else.
- `n?_tree.bin`: Warcraft I's own table, byte for byte. (No rows for the dungeon.)
- `n?_rock.bin`: one row per rock tile that names only itself, so such rock never breaks, and a
  demolition unit going off beside it reads a row that exists. Forest 24 rows, dungeon 128.
- `n?_wall.bin`: the heading only. Walls that can be knocked down are not built yet; when they
  are, their megatiles have to come first, before the trees.

**Tested in the game on 2026-11-25** (`W1 human01` in the test copy, HD graphics, Maxx444
playing): workers cut trees for several minutes, lumber rose from 150 to 950, stumps appeared and
the forest's edge was redrawn with the right pieces every time, with no wrong tile, no crash and
nothing in the loader's log. So Warcraft II's cutting routine uses the columns the way Warcraft
I's does, and the game does not need megatiles 16-101 to be walls. Not tested: the rock table (no
demolition unit was used), classic graphics for the forest, the swamp tileset.

## Warcraft II map files (`.pud`) and `w1r-port pud`

Checked against all 205 maps shipped with Warcraft II Remastered (`x86\Data\Maps`, `Campaign`).
A map is a run of sections: 4-letter name, `u32` length, bytes. All 205 have them in this order:

`TYPE` 16, `VER ` 2 (17 in 194 maps, 19 in 11), `DESC` 32, `OWNR` 16, `ERA ` 2 (21 add `ERAX`),
`DIM ` 4, `UDTA` 5696 (5950 in 10), `UGRD` 782, `SIDE` 16, `SGLD` 32, `SLBR` 32, `SOIL` 32, `AIPL` 16,
`MTXM`, `SQM `, `OILM`, `REGM`, `UNIT`, and in 153 of them a 4-byte `SIGN`.

| Section | Holds | What we write |
|---|---|---|
| `OWNR` | who has each of 16 slots: 5 a person, 4 computer, 6 to be rescued, 3 nobody, 2 neutral (slot 15) | player 0 a person, other Warcraft I players computer, one slot for units to rescue |
| `ERA ` | tileset: 0 forest, 1 winter, 2 wasteland, 3 swamp | the slot our tileset takes |
| `SIDE` | 0 Human, 1 Orc, 2 neutral | from the level's race fields |
| `AIPL` | computer behaviour: a profile number in `ai.bin` (see below) | 1 (the campaign's passive computer) for a side with no buildings, so dungeon creatures stay put; else 0 (land attack) |
| `MTXM` | tile per cell (`group * 16 + slot`) | from `tile-ids` |
| `SQM ` | movement per cell | the flags of the tile's `.cv4` group: **in all 205 maps the two are equal on every cell** (2.4 million cells) |
| `REGM` | action per cell | 0x4000 land, 0 water, 0xFFFE forest, 0xFFFD rock (the stock values for groups with those flags; stock land and water values also carry a small number in the low bits, left at 0) |
| `OILM` | one byte per cell | zeros |
| `UNIT` | 8 bytes each: `u16` x, y; type; owner slot; `u16` value (gold / 2500 in a mine, 1 on ordinary units, 0 on start locations) | see below |

`TYPE`, `VER `, `UDTA` and `UGRD` (the stock unit and upgrade rules) are borrowed from the first
suitable map in the player's own `Maps` folder. `SIGN` is left out, as in 52 shipped maps.

`UDTA` is a 2-byte word and then the unit data file (`x86\Data\Rez\unitdato.dat`, 5694 bytes; the
5950-byte kind holds `unitdata.dat`, 5948); `UGRD` is a word and `upgrades.dat` (780). The word is
1 in every shipped map. Layout of the unit data, 110 units, checked 2026-11-25 by reading known
values back (Footman 60 hit points, 600 gold, armor 2, damage 6 + 3, sight 4; Farm 2x2; Town Hall
4x4, 1200 hit points): build group 110 x `u16`; four graphics tables of 127 x `u16`; sight
110 x `u32`; hit points 110 x `u16`; mana, build time, gold / 10, lumber / 10, oil / 10, each
110 x `u8`; size in tiles 110 x (`u16`, `u16`); box in pixels 110 x (`u16`, `u16`); attack range,
computer's and player's reaction range, armor, multi-select, kill priority, basic damage, piercing
damage, attack upgrade, armor upgrade, missile, movement class, decay, repair priority, each
110 x `u8`; right-click action 58 x `u8`; score 110 x `u16`; allowed targets 110 x `u8`; flags
110 x `u32`. The field order was first read in WC2Wilson's `war2-dat-editor` (MIT) and then every
field was checked against the game's maps; his layout lists widths and heights apart, the files
hold them as pairs. The same order is in the PUD format descriptions public since the 1990s (from
memory: confirm against one, so this does not rest on his tool; see the note on his repositories
in `docs\references`).
**This is how Warcraft I's unit numbers travel inside each map** (built 2026-11-25,
`pud::UnitData`; `w1r-port pud` does it unless told `--stock-units`). The first word is set to 0 and
each Warcraft II unit that stands in for a Warcraft I one gets:

- hit points, armor and the two damage numbers as they are. Warcraft II works a blow out the same
  way (`piercing + max(0, basic - armor)`) and then takes a random 50-100% of it, where Warcraft I
  lands the whole blow four times in five: on average 75% against 80%, close but not the same;
- range, gold, lumber and build time as they are (same scales in both games; cost and time only
  for what a player can make);
- sight and the two reaction ranges raised to the range where they were shorter, else left alone.

Where several Warcraft I types share a stand-in, one that is on the map wins (the dungeon's Ogres
give the Ogre its numbers, not the Raider's), then the lowest type. Checked by reading the section
back: 142 of 5696 bytes differ from the stock data, all in the fields above.

**Seen in the game on 2026-11-27** (`W1 human01`, custom game in the test copy with Beau's loader
running, Maxx444 playing): the Peasant's panel reads 40 hit points (stock 30), the Town Hall's
2500 (stock 1200), and the Peasant's Damage reads 0. So a custom game does honour a map whose
first word is 0, and the loader's balance plugin left the map's numbers alone. Not read off the
screen in that game: the Footman's damage line and any cost (the game was watched by screenshot
every 25 seconds or so, and resources moved for several reasons at once).

Not carried over: sight (no table found), speed, Warcraft I's upgrades (Warcraft II's own
upgrade table still applies), spells and mana.

`AIPL` numbers are profile numbers in `x86\Data\Rez\ai.bin` (83 profiles). The shipped maps use
0, 25 and 26 (land, sea, air); 1 is the campaign's passive computer ("Human 3A" in WC2Wilson's
`war2-ai-studio`), which is what we write for a side that should stand still.

Units: a Warcraft I position in half tiles becomes a cell (x / 2, y / 2). Each type gets the stock
Warcraft II unit that is the same thing or the nearest (`pud::stand_in`; Cleric -> Paladin,
Wounded -> Peasant ... marked "stand-in" in the tool's output) until the port has its own units.
Gold mines go to the neutral slot; other neutral units (Lothar, the wounded) to a rescue slot.
Every slot in use gets a start location on the free open cell nearest its first unit.

Roads: a level's road runs are laid the way Warcraft I lays them (see "How a level's road runs
become road cells") and written as road tiles: walkable, nothing can be built on them.

Not written yet: wall runs (the tool says so when a level has them), the mission's goal (a custom
game is "destroy everything"), building sizes that differ between the games. Gold in a mine is
rounded down to Warcraft II's steps of 2500 (10,200 becomes 10,000; 3,000 becomes 2,500).

The tileset is picked from the level unless `--slot` says otherwise: forest levels go to
Warcraft II's Forest, swamp levels to its Swamp, dungeons to its Wasteland.

First map: `w1r-port pud human04` writes `out\maps\W1 human04.pud`. PUDForge draws it with the
dungeon tileset in place (`out\human04-as-w2-map.png`): cave, rooms and carpets as in Warcraft I,
your 13 units at the entrance, 21 ogres, Lothar and the five wounded in the far room.

Second map (2026-11-25): `w1r-port pud human01`, Human mission 1, in the forest. 837 cells of forest,
11 road cells, town hall, farm, peasant, three footmen, four gold mines; five grunts and three
spearmen (as Troll Axethrowers) for the Orcs. PUDForge draws it like Warcraft I's own map
(`out\human01-as-w2.png` beside `out\human01-w1.png`).

### `w1r-port install --copy <folder> <tilesets...>`

Copies built tilesets (`out\w2-tileset`) and every map in `out\maps` into a **test copy** of
Warcraft II Remastered: the art under `x86\Data\Art`, the maps into
`x86\Maps\0 Warcraft I port`. Each file the copy already has is first kept under
`<copy>\stock-backup\Data\...`, once, so the backup stays the game's own file. It refuses the
real install's folder. A tileset is 14 files: four classic files, three tables, the HD sheet and
HD water sheet (`.png` + `.json` each), the classic sheet (`.png` + `.json`) and the minimap colours.

### Looking inside picture sheets

`w1r-port frames <sheet> <names...>` cuts named frames out of any PNG + JSON sheet of either game
(`--list` prints the names). Portraits are in `hd\portrait\Portrait-face`, frame `forest_<n>` for
portrait number `n` of the name table: 44 is the Ogre, 26 the Blacksmith.

## Saved games (`.SAV`) of the 1994 game: what fan levels are made of

Worked out on 2026-11-26 from the 45 fan levels in `C:\Users\<you>\W1-fan-maps` (all 68,122
bytes; see that folder's guide). Reader: `w1_formats::save`. A save is the game's memory written
out, and its unit records have the layout the Remastered program still uses in memory.

| Offset | Size | What | Checked how |
|---|---|---|---|
| 0x0000 | text | the save's title, ended by a zero byte | all 45 |
| 0x0022 | `u16` | 2 in all 45 | meaning not known |
| 0x0028 | 5 | the letters `War1C` | all 45 |
| 0x05AA | 0xBB8 | **the level's header, laid out as in a level file**: `FF FF FF FF` at +0x36, lumber at +0x5C, gold at +0x70, the two sides at +0x84, terrain numbers at +0xD0, tileset numbers at +0xD4 | the marker is at 0x5E0 in all 45; resources and sides read sensibly (a save edited from Human mission 1 has 1000 gold, 400 lumber). The place was a hint from Zelya on the forum |
| 0x1362 | 8192 | **the map's tiles**, 64 x 64 `u16`, as in a `.vmp` file. The low 11 bits are the tile number | rows of a stock terrain file are found here unchanged in 22 saves |
| 0x3362 | 8192 | **passability**, 64 x 64 `u16`: the `.vcm` values plus bits the running game adds (1 and 2 road, 4 and 8 wall, more in the high byte) | rows of a stock `.vcm` found here in 9 saves |
| 0x5362 | 16,384 | **which unit stands on each cell**, 64 x 64 `u32`: the unit's offset in the unit list (a multiple of 92), or `FF FF FF FF` | all 5,482 values are multiples of 92; the unit they name has that cell as its tile in 5,481 |
| 0x9362 | 8192 | two bytes per cell, mostly 0x0A 0x0A | not worked out; probably what each side has seen |
| 0xB362 | 18,400 | **the units: 200 records of 92 bytes** | below |
| 0xFB42 | 3,800 | not looked at | |

The tileset numbers are those of the 1994 data file, not the Remaster's: all 45 saves have 191,
192, 193, and all 45 are forest maps (the editor edits nothing else). Terrain numbers come in 12
different pairs. A few tile values have higher bits set (20 in the top five bits on 3,916 cells),
not explained.

### A unit record (92 bytes)

| Offset | Size | What | Checked on the 5,482 units that the cell map names |
|---|---|---|---|
| 0x00, 0x02 | `u16` | position in pixels | 16 x the tile in 5,385 (the rest were moving) |
| 0x0A, 0x0C | `u16` | **tile x, y** (the top left cell for a building) | the cell map agrees in 5,481 |
| 0x10 | `u16` | flags: 0x0490 on most. **Bit 0 (1) = the record is free. Bit 1 (2) = killed. Bit 2 (4) = the death is over** (see "The dead"). **`0x0200` = a computer side's reminder of a lost unit, `0x0400` = was there when the level started** (see "Reminders of the lost") | free records are otherwise empty |
| 0x16 | `u16` | **hit points**. A killed unit keeps the value it had before the last blow | at most the type's full hit points in 5,452; exactly full in 5,407 |
| 0x1B | `u8` | **unit type**, the same numbers as in level files | a real type in all 5,482; the cells it covers are the type's size in 5,402 |
| 0x1E | `u8` | **owner**: 0 the player, 1 the computer, 2 and 3 further sides, 4 neutral | 0-4 in all |
| 0x54 | `u32` | **gold left**, in a gold mine | whole hundreds, 11,500 to 64,000 |

Type, owner and hit points sit where the Remastered program has them in its own unit structure
(`[unit+1Bh]`, `[unit+1Eh]`, `[unit+16h]` in the damage routine).

**Stacked units.** Of the 6,146 living units (not dead, not a reminder: see below) the cell map
names 5,460. The other 686 all stand on a cell that names another record: several units on one
cell (the editor could switch its "occupied check" off: its help mentions "an invincible stack of
100 archers in the middle of a mine"), or a unit inside a building. So the units are read from
the list, not from the cell map. The cell map can also still name a record that is dead or a
reminder.

### The dead: type 51 and the flags that mark a death

Worked out on 2026-11-26 from the Remastered program, and the 45 saves agree with it on every
point.

What the program does when a unit dies:

1. **The blow.** The damage routine (`004DA9F9`) compares the damage with the hit points. If the
   damage is enough it does not write the hit points; it calls the kill routine (`00509D10`), which
   sets the unit's order to 1 (die) and **flag bit 1 (value 2)**. The unit plays its death.
2. **The body.** When the death has played, the routine at `004DF6F0` runs (it is entry `0070744C`
   of the order table). For a man (type below 32) it looks up one byte per type in the table at
   `007074C8`. If that byte is not 0, the record itself becomes the body: **type is set to 51 and
   owner to 4** (neutral), flag bit 1 stays, and the byte picks the body's picture.
3. **The end.** When the body has rotted away the same routine runs again, now on a type 51
   record: it clears bits 1 and 2, sets the order to 0 and sets **flag bit 2 (value 4)**. A unit
   whose table byte is 0, and every building, goes straight to this step. The record then waits to
   be given to a new unit.

The table at `007074C8`, by unit type: 1 (a Human body) for Footman, Peasant, Knight, Archer,
Conjurer, Cleric, Lothar, the Wounded and Brigand; 2 (an Orc body) for Grunt, Peon, Raider,
Spearman, Warlock, Necrolyte, Medivh, Griselda and Garona; 0 (no body) for both catapults and
every other type from Ogre up.

Who uses the bodies: **Raise Dead** (`004F5290`). It needs 70 magic, goes through all 200 records
for one with type 51 and flags `& 0x20F == 2` no more than 6 cells away, creates a type 26 skeleton
for the caster's side at the body's place and takes 70 magic, again and again while the magic
lasts. The computer's Necrolyte looks for the same kind of record within 10 cells before it casts
(`00506481`). Everything that picks a target skips records with any of the bits `0x207` set.

In the saves:

| Records in use | Count | Flags | Notes |
|---|---|---|---|
| type 51, bit 1: **a body lying on the map** | 11, in 4 saves | ..2 | all owned by 4, all with order 1 |
| type 51, bit 2: a body that has rotted away | 21, in 3 saves | ..4 | all owned by 4, all with order 0 |
| another type, bit 1: a unit caught while dying | 3 | ..2 | a Spearman with 48 hit points (the same record in two saves), a Peasant with 1 |
| another type, bit 2: dead and gone, no body | 1 | ..4 | an Ogre: its table byte is 0, as the program says |

Every type 51 record has exactly one of the two bits, and no record in use has no hit points: a
killed unit keeps its last value (bodies in the saves have 2 to 60). So the dead are told by the
flags, never by the hit points. 19 more type 51 records are free ones not yet reused.

### Reminders of the lost: flags `0x0200` and `0x0400`, and how the computer keeps its army

Worked out on 2026-11-26 from the Remastered program; the saves fit it.

**`0x0400` = "was there when the level started".** The routine that creates a unit (`005095A0`)
sets `0x0480` on every unit it makes while a level is being set up (`005097BB`; the word at
`00747898` is 1 for the length of the set-up routine at `004E5D80`), on every side, men and
buildings alike. A unit made during play does not get it. The saves fit: 6,043 of 6,146 living
units have it, and the 103 without are what was made after the start (the player's own new
buildings and fighters in six saves) or what the computer's routine takes it from (below).

The program reads the flag in two places:

- **A computer side keeps such a unit** (the rest of this section).
- **A summoned creature that has it does not wither** (`0050AFC3`). Five types have a life
  timer, one byte per type in the table at `00708288`, 45 for each: Spider (21), Scorpion (24),
  the raised Skeleton (26), Daemon (28) and Water Elemental (31). One made during play starts with
  255 magic; every 45 turns of the unit loop it loses 1; at 0 it loses 5 hit points each time
  instead and dies below 5. A Spider or Scorpion a dungeon level starts with has the flag and
  lives on. No living unit in the saves is a summoned one made in play.

**`0x0200` = a reminder, not a unit.** When a unit's death is over its record is released by the
routine at `00509B20`. Normally that sets owner 4 and flags 1 (free). But if the unit's side is
run by the computer (`0070E860[owner] == 1`) and the unit has `0x0400`, the record is **not** freed:
its flags word is overwritten with exactly `0x0200`, and for a building a wait of 255 is put in
`[+4Ch]`. The record stays in the list of 200 with its type, owner, place and last hit points,
and nothing stands on the map for it. Every routine that picks a target, gives an order or draws
a unit skips it (the mask `0x207`, or `0x20D`).

What the computer does with reminders:

- **A lost building is built again on the same spot.** The routine that finds work for a worker
  (`005057B0`) rates reminders of buildings by a table of one byte per type (`0070F370`), ahead
  of damaged buildings to repair (below three quarters of full; table `0070F384`). If the side
  can pay and the site is clear (`00506A5B`), the reminder is freed, a new building of the same
  type is created at the same place and given `0x0400`, and the worker is sent to build it.
- **A lost man is trained again and takes over the dead one's post.** When a new unit joins a
  computer side (`00506040`), the routine looks for a reminder of the same side and the same
  type. If there is one, the new unit takes the reminder's four bytes at `[+40h]` (a place on the
  map: x and y), the reminder is freed, and the new unit is given `0x0400` (`0050623D`).
- Not kept, so never replaced this way: Peasants and Peons, and Stormwind Keep and Blackrock
  Spire (`00506063`, `0050608A`; the routine clears `0x0400` on them).
- So what a computer side starts a level with, fighters and buildings, is what it tries to keep:
  all of it has the flag from the set-up, and a replacement gets it again (`0050624C`,
  `00506BC6`).
- In the saves this fits too: the only two castles (Stormwind Keeps of side 3) lack the flag, and
  so do 50 workers of sides 1 to 3.
- **67 workers of side 1 do have the flag, and the fan editor put them there.** The game only
  takes the flag off a computer's worker in the routine that runs when the game itself creates
  the unit; it never looks again. A unit the editor adds is written straight into the save with
  the flag set (flags `0x0490` in the eleven such records read byte by byte). The evidence:
  - 18 of the 67 are records the game has never run: no path was ever worked out (the 20 bytes
    at 0x22 are still zero; the game fills them with `FE`), no timers, and the unit stands
    exactly on its post. They are still as the editor wrote them.
  - The other 49 have been run: the level was played on after the editing and saved again. In
    "Never Give Up" seven of them have posts in one neat block (columns 26-27, rows 6-9), where a
    hand placed them.
  - Per save, the workers without the flag are the 1 to 4 a level starts a computer side with;
    the ones with it come in lots of up to 12.
  - An earlier guess here, that the editor had turned fighters into workers, does not hold: all
    67 have a worker's type in the field that remembers what a unit was created as (0x46), a
    worker's 40 hit points and a worker's picture.
  What it did in the 1994 game: such a worker, once killed, left a reminder that nothing ever
  cleared, because a new worker does not look for one. One of the 200 records was lost for the
  rest of that game. It changes nothing for the Warcraft II maps: a living worker is placed
  either way.

In the saves 14 records are reminders, all of men, all of computer sides, all with flags exactly
`0x0200` and order 0: 12 Ogres of side 1 in "Sir Lothar" and 2 Human catapults (sides 1 and 3) in
"NO NAME". Six of the Ogres have 1 to 5 hit points, the value before the last blow. In the 1994
record the remembered type is at 0x46 and the post at 0x3E (two bytes earlier than in the
Remastered program's 96-byte record). An Ogre cannot be trained, so its reminder stays for good.

**Reminders are left out of the Warcraft II map.** Before this was worked out they were placed
as live units: "Sir Lothar" had 20 Ogres where the save has 8 alive.

What this means for the port, beyond reading saves:

- Warcraft I's computer does not follow a build order. It **keeps what the level gave it**: it
  rebuilds each lost building where it stood and retrains each lost fighter for the same post,
  money allowing. A level's starting units are therefore also the computer's plan.
- Warcraft II's computer works from its own scripts (`AIPL` in the map picks one) and has nothing
  like this. A map file cannot carry it. A port that wants Warcraft I's computer to behave as it
  did needs this written as its own piece of logic; until then the stand-in is a stock Warcraft II
  script, which will build what it likes where it likes.
- For reading any Warcraft I unit list (saves now, memory later): a unit is alive only if none of
  the bits `0x207` is set and its type is not 51.
- Summoned creatures wither, the same creature placed by a level does not. For the port's spells
  later: a summoned Spider, Scorpion, Skeleton, Daemon or Water Elemental needs a timed life, and
  a dungeon's own Spiders and Scorpions must not get one. Warcraft II gives its own summoned
  units timed lives; whether a map's unit data can set that for our stand-ins is not checked.
  Nothing to change in today's maps: every creature in them was placed by its level.

**The dead are left out of the Warcraft II map**: bodies, and the units dying or gone. Before
this was worked out the four dying or gone units were placed as live ones, and a save whose only
neutral units were bodies got an empty rescue side. Warcraft II maps have no way known here to
place a body, and the bodies in these saves are what was left of fights before the level was
saved, not something a level's maker put there.

### Fan levels as Warcraft II maps

`w1r-port save <file.SAV>` prints what a save holds. `w1r-port pud <file.SAV>` writes it as a map
into `out\fan-maps`, named `W1 fan <title> <four hex digits>.pud` (the digits are a fingerprint of
the save, so two levels with one title get two names). `w1r-port install` copies them into the test
copy's `Maps\0 Warcraft I fan levels`.

- Terrain comes from the save's tiles. Roads and walls are already laid in them.
- **Each cell follows its own passability where that differs from what its tile usually means.**
  The editor could put any tile anywhere and switch any cell between passable and impassable by
  hand; one level ("Louis' Revenge", "a totally new map") is drawn almost wholly with tiles the
  game's own maps never use. Such a cell gets the movement value its own passability asks for and
  the action value "land" (never "rock": see "Warcraft II's own tables").
- A tile number the tileset does not have (one cell in one save) is drawn as the map's commonest
  open tile.
- Units are placed at their own tiles; men who share a cell are spread out (see the checks of
  2026-11-28 below). The dead are left out (see "The dead"),
  and so are a computer side's reminders of lost units (see "Reminders of the lost").
  Hit points below full are not carried: a Warcraft II map starts everything at full. Gold in a mine is rounded down to steps of 2,500.
- Gold, lumber, sides and Warcraft I's unit numbers are written as for the campaign maps.

- **Buildings are placed by the size their stand-in really has** (read from the borrowed map's
  unit data, the list of pairs at 2446). Warcraft II's Town Hall is 4 x 4 where Warcraft I's is
  3 x 3, and its Blacksmith 3 x 3 for 2 x 2. Buildings of Warcraft I's own size go down first,
  where they stand. A bigger one may move up or left by the cells it has grown, to stay clear of
  other buildings first and of water, trees and walls second. Then the men: one who would stand
  inside a building goes to the nearest free open cell. Over the 45 levels: 22 buildings moved,
  138 men moved, 4 buildings still reach onto water, trees or a wall, and 4 (three Orc Town
  Halls, one Blacksmith) overlap another building wherever they are put. The tool says so for
  each map.
- **The ground under every building is made buildable.** Road cells are written as walkable but
  "no building here" (movement value `0x0011`), and the game leaves out a building that stands on
  such a cell (see "Lands End" below). Where a building covers one, the cell becomes plain land
  (`0x0001`); the road picture stays. 156 buildings in 37 of the 45 levels stand on road cells,
  nearly all of them because Warcraft I's roads run right up to a building and the bigger
  stand-in reaches one cell further.
- **Stacked buildings stay stacked, and the game will probably leave all but one out.** 86
  buildings in 17 levels stand on exactly the same spot as another of the same kind (farms on
  farms, barracks on barracks; 171 pairs in "Cort's Moat!!" alone): the fan editor let a level's
  maker pile them up for food and for faster training. Seen in the game on 2026-11-28 (below):
  **the game keeps one of each pile.**

**Four checks played by Claude on 2026-11-28** (custom games in the test copy, classic graphics;
pictures in `out\game-test\2026-11-28-*.jpg`). The food line at the top of the screen counts
both sides of the question: men alive, and room made by the hall (1) and each farm (4).

| Level | In the map file | The game showed | So |
|---|---|---|---|
| "Cort's Moat!!" | 54 men, one cell holding two of them; 20 farms, 19 of them on one spot | food 53 of 9 | one man of the two is gone; of the pile of 19 farms one is left (hall 1 + two farms 8) |
| "Never Give Up" (dc06) | 90 men, three cells holding 9 of them; 8 farms: three on one spot, three on one spot **on water**, two alone | food 84 of 9 | 90 less the 6 extra men on those cells is 84, as predicted; the three farms on water are gone; one farm fewer than the remaining piles predict (13 expected), not looked into |
| "Sir Lothar" | 27 men, 9 farms, nothing stacked; a Blacksmith at the map's edge whose stand-in is one cell too wide | food 27 of 37; the corner where the Blacksmith should stand is empty | with nothing stacked the counts are exact; a building that reaches off the map is left out |
| Human mission 3 | the first swamp level built | HD: ground, roads and trees right. Classic: ground right, road tiles look like grey-green speckles | the swamp tileset works in both; the speckles are Warcraft I's own classic road art (see below) |

What follows from it:

- **One unit per cell, one building per spot.** Where the 1995 editor piled units up, Warcraft II
  keeps one and silently drops the rest. A level that piled 19 farms for food starts 72 food
  short; one that piled 39 Ogres on a cell would start with one Ogre (that level was not played).
- **A building that does not fit is dropped**, whether it reaches off the map or stands on water.
- In four games out of five the setup screen's "Race: Random" gave the player the Orc side, and
  then every Human unit and building in the map came out as its Orc counterpart (Archers as
  Axethrowers, farms as Pig Farms). The fifth game came up Human, as the map has it. The dropdown would not open under Claude's clicks, so no game was played
  with the race set by hand.
- **Stacked men are now spread out** (2026-11-28). The first man on a cell stays where he is.
  Each further one goes to the nearest free cell he could walk to from there: the search goes
  outwards cell by cell through open ground only, never through water, trees, walls or
  buildings, so a pile stays inside the walls or on the island its maker put it on. If no such
  cell exists he goes to the nearest free open cell as the crow flies. 552 men in 19 of the 45
  levels move; no cell holds two men afterwards. Played again the same day: "Never Give Up"
  shows food 90 of 9, all 90 men (84 before).
- A big pile, looked at the same day: "Das Moat New" had 39 Ogres, 10 catapults and 5 Grunts of
  the computer's on one cell in a corner of the map. In the game they stand as one solid block
  in that corner (`out\game-test\2026-11-28-das-moat-big-pile-spread.jpg`).
- **Stacked buildings are still written as piles**, so the game keeps one of each. Left for the
  units and buildings port.
- **The swamp's classic roads are not a fault.** In classic graphics they look like grey-green
  speckles on mud, where the HD art shows large pale cobbles, and that was first written down as
  wrong colours. The road megatiles in the built sheet use palette entries 53-58 (grey-greens,
  116,132,116 down to 52,64,64) and 72-81 (browns); the tiles match Warcraft I's own pixel for
  pixel and the colours are at most 8 of 255 from Warcraft I's palette. So this is what the 1994
  swamp road looks like at twice its size. The forest's roads are the same pattern in grey on
  red-brown (`out\game-test\2026-11-28-swamp-road-tiles-classic-enlarged.png`, and the forest
  one beside it). The game's table of rotating palette runs was read again for the swamp: 38-47
  and 88-95 inside the terrain's entries, as the converter assumes.

**All 71 of the game's own levels, 2026-11-28.** `w1r-port all` writes every level, and every
start of every custom map, into `out\maps`: 187 maps, none fails, no unit is left without a
stand-in. A custom map with several possible starts (Warcraft I picks one each time the map is
played) gives one map per start, named `W1 one_f01 start 2`.

Wall runs are now laid: listed like road runs and walked the same way, each wall cell getting
the piece that fits its four neighbours (`WALL_PIECE`; the wall tiles are the twelve after the
ten fog tiles). They are written as terrain that blocks; knocking them down is not built. 13
levels have walls (Human missions 7 and 9 to 12, Orc missions 7 and 9 to 12, custom maps
one_f05, one_f07 and one_s05).

Started in the game the same day (Claude playing, classic graphics): Orc mission 1 (swamp, the
player Orc: hall, farm, four men, food 4 of 5, as the level has), Human mission 9 (swamp, two
computer sides in two colours, food 9 of 13; the Orc base in the south-west has its road grid,
its buildings and its walls), custom map one_d01 (dungeon: the room, its carpet and shelves,
the one unit). Not started: the other 20 missions and 41 custom maps.

All 45 saves convert. PUDForge draws "Lands End" as a real level: a Human town with its roads, an
Orc base inside walls, seven gold mines, a bridge (`out\fan-lands-end.png`).

**"Lands End" played in the game on 2026-11-27** (Maxx444 playing, Claude watching by
screenshot; pictures in `out\game-test\2026-11-27-lands-end-*.jpg`):

- The level loads and plays: terrain, roads, the bridge, the Orc base behind its walls, seven
  gold mines, starting gold 2500 and lumber 1500 as in the save.
- **The player's Town Hall was missing at the start** (food showed 12/16: four farms and no
  hall). Its stand-in is one cell wider and taller than Warcraft I's. First guess: the Peasant
  and the Archer standing against it were in the way. The map was rebuilt with those two moved a
  cell and played again the same day: **still no Town Hall**, so that was not it (the men are
  moved all the same). What the bigger hall also reaches is road: in Warcraft I the hall is boxed
  in by roads above, to the right and below, and the stand-in's extra column and row lie on six
  road cells, which the map marked "no building here". Mission 1's hall, which does appear,
  reaches onto open ground only. The map is rebuilt with the ground under buildings made
  buildable. **Played again with that change, the same day: the Town Hall stands between the
  roads from the start and food reads 12/17**, in HD and in classic graphics
  (`out/game-test/2026-11-27-lands-end-town-hall-fixed.jpg`).
- The Orc base came out as the level's maker drew it: the walled cross-shaped compound, four
  Watch Towers at its corners, two Altars of Storms, the casters lined up in two columns
  (`out\game-test\2026-11-27-lands-end-orc-compound.jpg`).
- Warcraft I's numbers show: the Cleric's stand-in (Paladin) 40 hit points and Damage 3-6, the
  Knight 90 hit points, Armor 5 and Damage 1-14 (with Warcraft II's own Blacksmith upgrades
  added on top as +2), the
  catapult's (Ballista) 120 hit points and Damage 112-255, a new Town Hall 2500 hit points for
  400 gold and 400 lumber (gold and lumber each fell by exactly 400 with nothing else going on).
  Upgrading the Town Hall to a Keep gives a building with Warcraft II's own 1400 hit points,
  fewer than the hall it came from: Warcraft I has no such upgrade, so nothing sets it.
- The computer: its casters (Death Knights standing in for 22 Warlocks) and Trolls killed the
  player's whole starting force when it walked into their base, and used spells doing it. In the
  first 80 minutes it did not come to the player's town. Whether it builds or trains was not
  seen.
- Stacked men and stacked buildings: not in this level; see the four checks of 2026-11-28 above.

## Unit art: a Warcraft I unit as a Mod Loader extension

First worked out on 2026-11-28 with one unit, the Human Footman (`w1r-port unit footman`,
`crates/w1r-port/src/unitart.rs`). **Not seen in the game yet.**

**What the loader wants** (read from its sample extension "Ranger Captain", version 0.1.0, and
its own tool's messages; loader tool 2.3.0):

- `extension.json` with a `units` entry: `slot` (a free Warcraft II unit number, 20 in the
  sample), `name`, `like` (the Warcraft II unit whose behaviour it copies), `art` (a file name),
  `train` (where it is trained), `hotkey`; and `rules.units.<slot>` for its numbers (`hp` and
  `gold` are the two keys seen).
- `art/<art>.png` + `.json`: the HD frames, a TexturePacker sheet, frames named `<art>_0` up.
- `art/<art>_masks.png` + `.json`: the team-colour masks, frames named `<art>_0_team` up. Not
  every frame needs one.
- `art/<art>.grp`: the classic sprite. `extensions pack` makes it from the HD sheet when it is
  missing ("made from the HD art, 60 frames of 72x72").
- The loader's template says rules "only apply in a lobby game, a computer opponent is fine;
  single-player ignores them".
- **A unit entry either adds a unit or redraws one.** Asked of the loader's tool for every unit
  number (2026-11-28): there are 110, numbered 0 to 109, and no more ("there is no unit 110").
  Fifteen are free and take a new unit with a `like`: **20-25, 34-37, 44, 46-48 and 54**. The
  other 95 are stock units; an entry for one of them must have no `like` ("a stock type is only
  renamed and redrawn"), which is how an existing unit gets another name and other art.
  Warcraft I has 14 army units, 5 heroes and special units, 10 creatures and 21 buildings: as
  new units only the 14 army units would fit beside all of Warcraft II's.

**How the two games' unit sheets differ:**

| | Warcraft I Remastered | Warcraft II Remastered |
|---|---|---|
| Sheets | `hd\units\units_human_sprites` (+ `_masks`), frames `human/grunt.grp/grunt_N` | `hd\unit\units_human_common_sprites`, frames `grunt_N` |
| Frames per row | 5 facings (the game mirrors the rest) | the same |
| Footman | 65 frames, 13 rows | 60 frames, 12 rows |
| Row order | walk, attack, death, walk, attack, death, walk, attack, death, walk, attack, walk, attack | 5 walk rows, 4 attack rows, 3 death rows |
| A frame's canvas | only as large as that frame of the old sprite: 16 HD pixels per old pixel plus a border (340 for a 17-pixel frame; the border is 34 a side, 32 in one case seen) | a fixed square, 608 for a 72-pixel unit, the unit at its middle |
| Where the frame sits | in the old sprite file, `art\unit\human\grunt.grp`: 2 bytes frame count, 1 byte each canvas width and height, then per frame 1 byte each x offset, y offset, width, height and 4 bytes of data offset | in the sheet's JSON (`spriteSourceSize`) |

The Human Footman's files are called `grunt` in both games.

**Two ways to write it.** `w1r-port unit footman` writes a replacement: an entry for the stock
Footman's number with a name and art and no `like`, which the loader reads back as "Renames
Footman to Footman with its own art". This is the port's way (Maxx444, 2026-11-28).
`w1r-port unit footman --new-slot 20` writes the same art as a new unit in a free number, trained
at the Barracks. The art files are the same either way. (An extension's name may be 40 bytes.)

**Size beside Warcraft II's Footman**, drawn as a mock-up with each 608 canvas on the middle of
a 216-pixel cell (`out\game-test\2026-11-28-footman-size-mockup.png`). Trimmed frames: facing
down, Warcraft II 225 x 321 and Warcraft I 285 x 248; facing right, 276 x 261 and 214 x 245. So
at the port's scale Warcraft I's Footman is shorter but wider, and the two read as much the same
size. (An earlier note that Warcraft I's units would look clearly smaller was a guess, and wrong
for this unit.) Both overhang their cell; the frames include border and shadow.

**Seen in the game, 2026-11-29.** How an extension gets into a game, found by doing it:

- The loader runs extensions only in an **Arcade game** (its log says "not an Arcade game: every
  mod feature is off" in any other lobby). Multiplayer, Games tab, **Host Arcade**: a `.w2rx`
  lying in `Saved Games\Warcraft2Remastered\w2r\extensions` shows in the Library; Add, Next,
  pick the map, Create. A plain single-player game does not carry one.
- An Arcade lobby is listed on Community's Games tab for players with the mod, with an automatic
  password they do not have to type. The loader option "List Games I Host On Community" is what
  lists it.
- The game has to be signed in to Battle.net's multiplayer or Create does nothing (log:
  "connected 0"). Twice the first start after Battle.net came up was not signed in and the second
  was.
- In the game the Barracks has a fifth button, W, and the unit works: its own art, team colour,
  60 hit points, 400 gold. Beside a Warcraft II Footman it stands the same size.
- **Number 20 is Alleria's.** The free unit numbers are mostly the heroes' (20 Alleria, 21 Teron,
  22 Kurdran, 23 Dentarg, 24 Khadgar, 25 Grom, 44 Turalyon, 46 Danath, 47 Kargath). A new unit
  there still gets the hero's portrait and the hero's own voice (`Data\Gamesfx\Aleria`: three
  "what", three "yes", three annoyed). A unit entry has only `slot`, `name`, `like`, `art`,
  `art_eras`, `train`, `hotkey`: no portrait. Sounds can be replaced by path, so the tool now
  writes Warcraft I's Human lines (`data\sound\sfx\hwhat1.wav` and so on, 8-bit at 11025, made
  16-bit at 22050 like Warcraft II's own) over the hero's nine files, or over the shared Human
  voice (`Gamesfx\Human`, 22 files) when the unit takes a stock unit's place.
- The loader also has a larger package kind it calls a **conversion** (its own example is
  "Rituals of Rebirth": maps with their unit rules, names, art, sounds, computer opponents and a
  campaign as maps). Its file names include portraits and icons. Not tried; the loader seems to
  know conversions by name, so this is a question for Beau.

**A crash that was not the Footman's.** Two Arcade games on 2026-11-28 crashed a minute in, at
the same instruction (`0x4EB464` with the game loaded at `0x400000`). That routine swaps a tree's
tile for its stump when the tree is cut. Both games were stock maps played on the test copy,
whose forest tileset files are the Warcraft I ones, and a stock map's tree tile numbers do not
fit them. So: **no stock forest maps on the test copy** while it holds the Warcraft I tileset,
and cutting a tree on a Warcraft I map there still has to be tried.

**What the tool does:** for each Warcraft II row it takes one Warcraft I row (Footman: rows 0, 3,
6, 9, 11 walking, 1, 4, 7, 10 attacking, 2, 5, 8 dying; row 12, a fifth attack frame, has no
place and is left out). Each frame is shrunk from 16 to 13.5 HD pixels per old pixel, the same
step as the terrain (a cell is 259 HD pixels in one game and 216 in the other), and put on the
608 canvas so that the middle of the old 48 x 48 canvas is the middle of the new one. Masks go
the same way. The row order in this paragraph was read off the frames by eye on 2026-11-28 and
two of its rows were the wrong way round (9 and 11); since 2026-11-29 the tool works the rows
out from the games' unit scripts, below.

### Unit scripts: `script.bin` in both games, and the order of a unit's frames

`data\scripts\script.bin` (Warcraft I Remastered, 4964 bytes, resource 199) and
`Data\Rez\script.bin` (Warcraft II Remastered, 4998 bytes) have the same layout:

- a table of `u16`, one per unit type: where that type's six state pointers are;
- six `u16` pointers: state 1 is dying, 2 standing, 3 walking, 4 attacking;
- byte code. A frame number in it is `row * 5`: the game adds the facing.

| Code | Warcraft I | Warcraft II |
|---|---|---|
| 0 | checkpoint: a new order may start | the same |
| 1 n | wait | the same |
| 2 | stop | the same |
| 3 nn | jump | the same |
| 4 f | show frame f | the same |
| 5 n | move n pixels | the same |
| 6 n f | move n pixels and show frame f | the same |
| 7 n | wait, shorter with the speed upgrade | the same |
| 8 | sound | not seen |
| 9 | the blow lands | wait n |
| 10 | wait n, one longer when carrying | sound |
| 11 | | the blow lands |
| 12 | | wait n |

Warcraft I's codes were first named by OdinWar1 (`animation.odin`, `native_motion.odin`).
Evidence that both tables are right: fifteen unit types of each game decode without an unknown
code, every frame number is a multiple of five, and the rows come out as the sprites show them
(Warcraft II's Footman: walking rows 0-4, attacking 5-8, dying 9-11). Not decoded: Warcraft
II's flying units (the Daemon's walking state uses a code 13).

What the scripts say, as rows:

| Unit | Warcraft I: walk / attack before the blow, after / death | Warcraft II |
|---|---|---|
| Footman | 0 3 6 3 0 11 9 11 / 1 4 7, 10 12 / 2 5 8 | 0 1 2 0 3 4 / 5 6 7, 8 / 9 10 11 |
| Grunt | 0 3 6 3 0 11 9 11 / 4 7 10 12, none / 2 5 8 | as the Footman |
| Peasant | 0 3 6 3 0 11 9 11 / 10 12 1, 4 7 / 2 5 8 | 0 1 2 0 3 4 / 5 6 7, 8 9 / 10 11 12 |
| Peon | as the Peasant, attack 4 7 10, 12 1 | as the Peasant |
| Knight | 0 3 6 9 12 / 1 4 7 10, 13 / 2 5 8 11 14 | 0 1 2 3 4 / 5 6 7, 8 / 9 to 13 |
| Archer | 0 3 6 3 0 9 8 9 / none, 4 / 5 7 | 0 1 2 0 3 4 / 5, 6 / 7 8 9 |
| Catapult | 0 3 / none, 4 6 8 9 8 9 ... / 2 5 7 | 0 1 / none, 3 2 3 2 ... / none |

Warcraft I walks one leg out and back (0, 3, 6, 3, 0) and then the other (11, 9, 11); Warcraft
II shows each row once (0, 1, 2, 0, 3, 4). So Warcraft II's rows 1 to 4 take Warcraft I's 3, 6,
11, 9: the order the script first shows them in.

**How the tool lines them up** (`unitscript.rs`): walking rows in the order each script first
shows them; the attack split at the blow, so the blow lands on the same picture in both games;
dying rows in order. Where Warcraft II wants fewer rows than Warcraft I has, the rows the
script shows most often are kept (the catapult's arm swinging between 8 and 9), or else they
are taken evenly; where it wants more, rows are held twice. Every such case is printed.

**The nine units built on 2026-11-29** (`w1r-port unit human`, `w1r-port unit orc`): Footman,
Peasant, Catapult, Knight, Archer and Lothar in one package, Grunt, Peon and Catapult in another,
each taking the place of its Warcraft II counterpart. The loader's tool packs both and reads them
back ("Renames Knight to Knight with its own art", 63 and 23 game sounds replaced). **Seen in
the game on 2026-12-05** by Maxx444, in Arcade games, with HD and with classic graphics (the
tracker says which, and what was found wrong). As extensions they can run only in an Arcade
game, which is multiplayer; single player gets them by the port's plugin (decided 2026-12-02).

**Two units that have only a stand-in, built on 2026-12-05:** the Raider in the place of
Warcraft II's Ogre (unit 7) and the Spearman in the place of the Troll Axethrower (unit 9), both
in the Orc package (0.6.0). Warcraft I's files call them `orc\knight` and `orc\spear`. The
stand-in keeps its behaviour, its place on the build buttons and its upgrades. The Spearman's
sprite has ten rows and uses them all (attack 1 before the throw and 4 after it, death 2, 5, 7);
the Human Archer's has ten rows too and a different order (attack 4, death 5 and 7), so each is
taken from its own script. The Raider's last death row, the bare bones, has no player's colour,
so the package has 65 masks for its 70 frames. The Spearman shoots the stock Archer's arrow
(missile 15) in place of the axe (16): Warcraft I has one arrow, and its Archer and Spearman
both shoot it. The package says so; **a map's own unit data does not yet**, so in a game without
the package a Spearman's stand-in still throws axes. The Ogre's and the Troll's voice files are
replaced by Warcraft I's Orc lines; the Troll's are also the Berserker's. Not seen in a game.
Their numbers (hit points, armor, both damage parts, range, gold, lumber) go
into the package's rules; build time does not, because the two games count it differently.

A Warcraft II unit's HD canvas is its old sprite's width at 6.75 to 1 plus 122: 608 for the
72-pixel units, 554 for the catapult's 64 (read off the game's own HD sheets). The Skeleton's
sheet does not follow that rule (225 for 56), so it is not built yet.

**Voices.** In Warcraft II the Footman speaks with a shared Human voice, but the Knight, the
Archer (the Elves' voice) and the Peasant have their own, and the Peon has its own "ready".
Each unit's own files are replaced by its race's Warcraft I lines.

**Known gaps.** A worker carrying gold or lumber is a separate sprite in both games; a unit
entry has one `art`, so a loaded Peasant or Peon still shows Warcraft II's picture. Portraits
stay Warcraft II's.

**The carrying workers** (2026-12-05). Both games name the files alike: beside a side's
`peon.grp` there is `peong.grp` (with gold) and `peonl.grp` (with lumber), each with the worker's
own 65 frames in the worker's own rows, so the row order worked out for the worker serves all
three. Warcraft II Remastered finds a sprite's HD frames through `Art\hd\sprites.json`, which
gives for each sprite file a sheet and a frame prefix: `art/unit/human/peong.grp` is the sheet
`human_common`, prefix `peong_`. The loader redraws a stock unit by giving the game a sprite file
of its own for that unit's number (`w2r\art\slot2.grp`, with its own line in a merged copy of
`sprites.json`); the game picks the loaded sprite itself, by file, and the loader does not touch
it. That is why a loaded worker turns back. Its tool takes no key for it either: a unit entry
may have `slot`, `name`, `like`, `art`, `art_eras`, `train`, `hotkey` and nothing else, and the
package has no table of files other than `sounds`, which takes `.wav` paths only.

`w1r-port unit peasant` and `unit peon` (and `human`, `orc`) also build the two loaded looks:
`w1peasant_gold`, `w1peasant_lumber`, `w1peon_gold`, `w1peon_lumber`, each a sheet and a mask
sheet of 65 frames in Warcraft II's order. Since the packages' 0.7.0 (2026-12-05) each is in
the package as a unit type of its own in a free number (Peasant with Gold 20, with Lumber 21,
Peon with Gold 22, with Lumber 23; the reason is below). The loader's tool makes the classic
sprite from each when it packs (65 frames of 72 x 72). Looked at as pictures: the Peasant carries his sack and
the Peon his planks in every row. **Not in the game yet.**

**How the game keeps and picks a unit's look** (traced in the game's program, build 1.0.2.2818,
on 2026-12-05; places are given for the program loaded at 0x400000; **not yet confirmed in a
running game**, which is what the probe of plugin 0.2.2 is for).

- *The look table.* At 0x91D3B0 the game keeps 127 pointers, one a "look", each to a sprite
  file read whole into memory. Looks 0 to 109 are the unit types' own. Higher ones are extra
  looks: 0x6E and 0x6F are the Peasant and the Peon with lumber, 0x70 and 0x71 the two with
  gold, 0x72 and 0x73 the loaded tankers (which is which among these six follows from the order
  the files are opened in, and is to be confirmed). A list of 127 words at 0x917208 says which
  file each look is (a resource number; `0xFFFF` for none; bit 15 for "the same file as an
  earlier look"); four more lists, one a tileset, hold the looks that differ by tileset.
- *Once a run.* The looks of the first list are loaded when the first match of a game run
  loads (a byte at 0x91D624 says it is done) and kept until the game closes. The tileset's list
  is loaded and freed with every match. That is why the worker's files are opened only once.
- *The look is stored in the unit.* One routine (0x4C95D0) sets a unit's look whenever its
  state changes: for a worker, when the unit holds a load, look 0x6E or 0x70 (plus one for the
  Peon); otherwise the look equal to its type. The number is kept in the unit (a byte, 0x2B
  into it), and drawing takes the sprite at that place in the look table.
- *The sprite file holds no pixels the game draws.* In both graphics modes the frames come from
  sheets. When a sprite file is loaded the game notes its path (0x510750): HD looks the path up
  in the list read from `Art\hd\sprites.json` and draws frame "prefix + number" from that
  sheet; classic graphics draws frame "folder/indexed_name + number" from one sheet a tileset,
  `Art\hd\classic\classic_<tileset>`. A path that is not in the sprite list is refused. So
  handing the game a different `peong.grp` would change nothing that is seen.
- *The sheets.* The sprite list is read once, when the game starts, before plugins are loaded.
  The sheets themselves are read again with every map: the frame lists through the game's file
  call (`SFileOpen`), the pictures by a loading thread that opens the file itself, through
  neither of the two reads the loader names. Nothing is kept from one match to the next.

What follows for the carrying workers: the pictures have to be in sheets the game already
knows, and the only sheets that can take new pictures are the loader's own, one a unit slot,
which it fills while an extension is in force. A unit's look can then be pointed at such a slot
by changing one pointer in the look table for the length of a match.

**The Human Catapult and its shot** (2026-11-29). Warcraft II's Ballista is the Human catapult
under another name: the same unit number (4), a sprite of the same shape as the Orc Catapult's
(20 frames of 64 x 64), and the game's own file for it is `Art\unit\Human\catapult.grp`. So
Warcraft I's Human Catapult takes its place as the Orc one takes the Catapult's
(`w1r-port unit hcatapult`; Warcraft II's four rows take Warcraft I's rows 0, 3, 4 and 8).

What a unit shoots is one byte per type in both games. Warcraft I: a table at `00708788`, units
0-31: 12 for the close fighters, **1 for both catapults**, 2 for Archer and Spearman, 0 for the
four casters and Medivh, 10 for the Water Elemental. The numbers follow the order of the game's
list of shot sprites (`art\unit\other`: 0 `fireball`, 1 `stone`, 2 `arrow` ... 10 `water`,
11 `water2`), so 1 is the stone and 12 is none. That reading rests on the order of the two
lists; the routine that uses the table was not read. Warcraft II: the missile list of the unit
data (at 4426 in `unitdato.dat`): 29 for the close fighters, Ballista 14, Catapult 13, Archer 15,
Axethrower 16. A map carries that list, so `pud::set_from_w1` gives the Ballista whatever the
stock Catapult shoots (read back from a built map: 13). Not seen in the game.

An extension can say it too. The loader's tool (2.3.0) holds the list of keys it takes under
`rules.units.<number>`: `hp`, `mana`, `build_time`, `gold`, `lumber`, `oil`, `range`,
`react_computer`, `react_human`, `armor`, `priority`, `basic`, `pierce`, `weapons_upgradable`,
`armor_upgradable`, `missile`, `decay`, `annoy`, `point_value`, `flags` (read as text in the
tool, 2026-11-29; only the first seven of ours and `missile` have been tried). So the Human
package gives unit 4 `"missile": 13`, the number read from the game's `unitdato.dat` when the
package is built, and the tool reads it back: "Catapult: ... missile 13 ...".

### The Keep and Castle step (2026-11-29)

**Warcraft I has none.** Its command buttons (the table above) include `build_townhall` and no
button that upgrades a hall: a Town Hall stays a Town Hall. Stormwind Keep and Blackrock Spire
(types 48 and 49, 5000 hit points) are placed by the last missions and cannot be built.

The step exists in our maps only because they play in Warcraft II, whose Town Hall has an
upgrade button. Read from a built map and from the game's stock unit data:

| | Hit points | Gold | Lumber | Oil | Where the numbers come from |
|---|---|---|---|---|---|
| Town Hall, Great Hall | 2500 | 400 | 400 | 0 | Warcraft I's Town Hall (stock: 1200 hit points, 1200 gold, 800 lumber) |
| Keep, Stronghold | 1400 | 2000 | 1000 | 200 | stock Warcraft II: nothing of Warcraft I's stands in them |
| Castle, Fortress | 5000 | 2500 | 1200 | 500 | hit points from Stormwind Keep and Blackrock Spire, which they stand in for; prices stock |

So upgrading a hall first costs it 1100 hit points and then gives it 3600, and both steps ask
for oil. Our maps give every side 1000 oil to start with (the borrowed map's own figure) and
none of the 187 has an oil patch, so one hall can be taken to a Castle (700 oil) and a second
cannot.

Why it matters beyond the numbers: Warcraft II is known to ask for a Keep before Stables and
for a Castle before a Church or a Mage Tower. That is from how the game plays; it was not read
from its program here. If it holds on our maps, a player has to take this step to reach
Knights, Clerics and Conjurers, which Warcraft I never asked for.

**Decided by Maxx444, 2026-11-29: take the step away altogether**, so that a Town Hall is
enough, as in Warcraft I. Mending the Keep's numbers in the meantime was offered and not
chosen, so the maps stay as the table above shows until the step can go.

Taking it away has two halves, and one without the other makes things worse:

1. **The upgrade buttons off the halls.** A map can do this itself: its `ALOW` section lists,
   for each side, which units and buildings may be made, and the Keep, Stronghold, Castle and
   Fortress can be left off. Our maps write no `ALOW` section today (everything is allowed).
   Not built: done alone it would lock away whatever Warcraft II puts behind a Keep.
2. **Warcraft II's requirements lifted.** A map has no say in what a building requires. It
   takes code running in the game. Two ways are in sight:
   - the Mod Loader. Its extension rules have no key for requirements today (the keys it
     takes are listed under "The Human Catapult and its shot"); a Warcraft I conversion, if
     Beau accepts one, would be the place to ask for it;
   - a plugin of ours. The loader publishes the game's own tables to plugins by name, and
     the names include `ProductionRequirements`, `ProductionChecks`, `CommandCardTable`,
     `AllowedUnits` and `AllowedUpgrades` (read as text in the loader's core, 2026-11-29).
     Plugins run in single-player games. What the requirements table looks like inside is
     not read yet, and a change to it has to be seen in a game.

   **Decided by Maxx444, 2026-11-29: the plugin, as an interim choice**, to be changed to
   whatever suits best once Beau has answered. It is the first rule of the port's plugin
   (`TRACKER.md`, "Do it now", list F, item 25).

Stormwind Keep and Blackrock Spire stay as they are: placed by the last missions, standing in
as a Castle and a Fortress of 5000 hit points.

### Load times (2026-11-30)

Asked by Maxx444: make the port's maps load as fast as they can. What decides it, measured:

- **The map file does not.** A converted map is about 36 KB.
- **Picture decoding does.** The Mod Loader's log times every load ("load: loaded: 1953 ms
  wall ... 71 images decoded, 3131 ms of decoding") and lists the slowest pictures. In the
  eight loads it holds, a load took 0.9 to 2.0 seconds, and the two heaviest pictures were
  always the game's own unit sheets for both races (about 600 ms each to decode). Our forest
  terrain sheet took 176 to 215 ms, against 158 to 168 ms for the game's own forest sheet,
  although ours has fewer pixels.
- **Why ours was slower.** The loader decodes with the same `png` library this tool is built
  on (its text names `png-0.18.1`), so decoding can be measured here: `w1r-port pngbench
  <file>` writes a sheet again with each encoder setting and times the decoding. With the
  encoder's usual settings nearly every row of our sheet used the "paeth" row filter, the
  slowest to undo.

  | Forest HD sheet, 3924 x 3924 | Size | Decodes in |
  |---|---|---|
  | usual settings (as it was) | 15.6 MB | 152 ms |
  | light compression, "sub" filter | 23.5 MB | 74 ms |
  | light compression, "up" filter | 21.1 MB | 89 ms |
  | the game's own forest sheet, 3924 x 4360 | 16.9 MB | 138 ms |

  (One processor core, the middle of nine passes, each measured after the same heavy work;
  the first measurement of a run is taken on a cool processor and comes out lower.)
- **What was changed.** The sheets the game opens at the start of every match are now written
  to decode fast (`Rgba::write_png_fast`: light compression, "sub" filter): the HD terrain
  sheets, the water sheets and the HD card-picture sheet; the grey mask sheet likewise. They
  are a third to a half larger and decode in about half the time. Checked that the pictures
  are the same: every frame of every rebuilt sheet matches the old one pixel for pixel, and
  two tests write a picture both ways and read it back. Sheets inside an extension package
  keep the small form, because a package has a size limit.
- **What to expect.** A small gain: these are two or three of about seventy pictures in a
  load, so tens of milliseconds in a load of one to two seconds. **Not measured in the
  game**: the next load of one of our maps will show it in the loader's log.
- **What the larger files cost in reading** (measured 2026-11-30, at Maxx444's asking, with
  Windows' file cache bypassed, the middle of nine passes). The sheets together grew from 69.9 MB
  to 93.3 MB. On the solid-state drive this was measured on, a 15.5 MB sheet read in 5.5 ms from
  the disk itself and the 23.5 MB one in 5.9 ms; from the file cache, 3.8 ms and 5.9 ms. So the
  extra size costs under 3 ms a load, against about 78 ms saved in decoding. On a spinning disk
  it was not measured (there is none here): at the 100 to 150 MB a second such disks manage, 8 MB
  more would take 50 to 80 ms on the first load of a session, which would cancel the gain there;
  later loads read from the cache.
- **Older hardware (decided by Maxx444, 2026-11-30: the fast form only, no switch).** Three
  settings were weighed for the forest sheet: small (15.6 MB, 152 ms to decode), a middle one
  (the usual compression with the "up" filter: 16.8 MB, about 110 ms) and fast (23.5 MB, 74 ms).
  Reading and decoding added together, fast is best on a solid-state drive, on any later load
  (the file is then in memory) and on a slow processor. Only on the first load of a session
  from a spinning disk does the middle setting come out ahead, by an estimated 20 ms. No setting
  is more than about that far from the best in any case worked out, so one setting serves
  everyone and the tool has no option for it. What an old computer really waits for is not our
  sheet: a load reads about 239 MB (the loader's log), nearly all of it the game's own unit
  sheets, which is some two seconds on a spinning disk. Only sheets holding Warcraft I's units
  alone would change that, and that belongs to the unit-art route.
- **Where the real time is.** The game's own unit sheets. On a map of the port they could be
  much smaller, holding only Warcraft I's units, but only if unit art comes by files on disk
  or a conversion, which is not chosen yet.

### Goals of the levels (2026-11-29)

`w1r-port goals` prints each mission's goal byte (header 0x8E), rescue count (0x92) and
objective text, and counts the goal byte over all 71 levels:

| Goal byte | Levels |
|---|---|
| 01 | Human mission 1, Orc mission 1, `test` (the build tutorials) |
| 42 | Human mission 2, Orc mission 2 |
| 02 | 35 levels: the other missions and the one-player custom maps outdoors |
| 04 | Human mission 4 (find Lothar), with 1 to rescue |
| 06 | Orc mission 8 (save Garona, destroy the abbey), with 1 to rescue |
| 12 | Orc mission 6 ("raze Sunnyglade, save tower") |
| 20 | all 21 two-player custom maps |
| 80 | the 7 one-player dungeon custom maps |

Every pairing agrees with the names War1Edit gives the bits (01 tutorial, 02 destroy the
enemy, 04 rescue, 10 leave one enemy building, 20 two players, 40 the computer also sends
single units, 80 reach the exit): bit 10 is set only on the mission whose text says "save
tower", bit 80 only on dungeons. What the game does for each bit has not been read in the
program by us.

### Unit card pictures (2026-11-29)

The face in the selection panel, which is also the picture on a unit's train button. Both
remasters keep them the same way:

| | Warcraft I Remastered | Warcraft II Remastered |
|---|---|---|
| Sheets | `hd\portrait\Portrait-face` and `Portrait-mask` (PNG + TexturePacker JSON) | the same two names, in `Art\hd\HUD` and again in `Art\classic\HUD` |
| A frame | `forest_<n>`, `swamp_<n>`: 92 pictures in each set, 243 x 171 | `forest_<n>`, `ice_<n>`, `swamp_<n>`, `xswamp_<n>`: 196 in each set; HD 207 x 171, classic 46 x 38 |
| Player's colour | a grey frame `forest_<n>_team` in the mask sheet (42 of the 92 have one) | the same (111 of the 196 in HD) |
| File form | face full colour, mask 8-bit grey | HD the same; the classic face is palette indexes, its mask 8-bit grey |
| Which picture a unit shows | the name table at `0070E058`, first word of 8 bytes per type | a table of 16-byte entries at `008C6308`, first word, one per unit (OdinWar1's `hud_portraits.odin` pointed at it; values read from the program) |

The nine built units, Warcraft I's picture to the Warcraft II picture it replaces: Footman 0 to
2, Grunt 1 to 3, Peasant 4 to 0, Peon 5 to 1, Human Catapult 6 to 16, Orc Catapult 7 to 17,
Knight 8 to 8, Archer 10 to 4, Lothar 53 to 32. Drawn side by side, every pair shows the same
unit, which is the check on both tables.

`w1r-port icons` (`icons.rs`) writes copies of Warcraft II's four sheets with those frames
replaced, in all four sets (Warcraft I's swamp set goes into `xswamp`, its forest set into the
other three). A Warcraft I picture is wider for its height, so 18 pixels are cut from each side
and nothing is squeezed; the mask is cut the same way. The classic face is brought to 46 x 38
(two pixels for each of Warcraft I's own) and each pixel takes the nearest colour among the
palette entries the game's own sheet uses. Lothar's Warcraft II picture has no mask frame, so
his keeps its own colours. `w1r-port install --copy <copy> icons` puts the four sheets into a
test copy. **Not seen in the game**: whether the game takes our files, and how the player's
colour looks on Warcraft I's masks (they colour the whole background, Warcraft II's only cloth
and trim), are both still to be looked at.

This is files on disk, so it serves a test copy only. The Mod Loader's extension format has
no setting for it: its tool answers "unknown field" to `icon` and to `portrait` in a unit
entry, and to `icons`, `portraits`, `cards`, `art` and `files` at the top of `extension.json`.
Its conversion bundles do carry portrait sheets (the tool's own text names
`Art/hd/HUD/Portrait-face`, `Art/classic/HUD/Portrait-face`, `Portrait-mask` and an
`icons.bin`), which is one more reason the conversion route was put to Beau. For a **new** unit
in a free number (20 shows Alleria's face) the picture number is in the program's table, not in
a file: WC2Wilson's `war2-unit-forge` changes it by writing into the running game (an "icon
donor"), which a plugin of ours could do the same way; not built.

Frame counts of the other Human units, for later: Knight 75 for Warcraft II's 70, Peasant 65 for
65, Archer 50 for 50, Conjurer 65 for the Mage's 80, Cleric 60.

### The game's tables at the start of a match (read 2026-12-05)

*Since plugin 0.2.1 (built 2026-12-05, first run in a match the same day; what it showed is at
the end of this section) the probe reads more than is described here: the unit data from the hit points to its end (4328 bytes), the upgrades whole
(836), the card pictures whole (1768), and after the tables every different card's buttons,
each under a line `Card <entry>: <n> buttons at <place>, also the card of ...; read`. The first
line of that part gives the place of `CardTable` in that run, so a card in the game's own program
can be told from one built while the game runs.*

The port's plugin writes `probe.txt` at the start of every match: 512 bytes (4096 for the cards
and the production tables) from each of 22 tables it asks the Mod Loader for by name. Three were
worked through: `war8.pud` (shipped inside the game) and `Broken Woods.pud` in single player, and
`Stonewood Valley.pud` in a multiplayer match. An address in a table is the running game's; to
compare runs, take the game's base off it (the loader's log gives it for each run).

**Unit numbers.** `UnitTypeMaxHp`, `UnitTypeFootprint` and `UnitTypeFlags` are tables of the unit
data file the game asks for before a map loads, `Rez\unitdata.dat`, in the file's own order with
each table rounded up to a multiple of eight bytes (a table of 110 bytes takes 112, the 220 of
the hit points 224). Compared byte for byte:

| Name | What it is | Against `unitdata.dat` |
|---|---|---|
| `UnitTypeMaxHp` | hit points, a word a unit type; the read runs on into mana, build time and the first 64 of gold / 10 | the same but for the Skeleton (60 for the file's 40) and the gold of the Gryphon Rider and the Dragon (225 for 250) |
| `UnitTypeFootprint` | size in cells, two words a type; the read runs on into the box in pixels | the same |
| `UnitTypeFlags` | the flags, a double word a type | the same |

Against `unitdato.dat`, the kind a map carries, ten more differ: that file has zeros for Alleria,
Teron Gorefiend, Kurdran, Dentarg, Khadgar, Grom Hellscream, Deathwing, Turalyon, Danath and
Korgath (hit points, mana, build time, gold and flags alike).

What the flag bits mean can be told from which units have them: 0 walks, 1 flies, 3 sails, 5 a
building, 8 a worker, 9 a tanker, 10 a transport, 12 a hall (Town Hall, Great Hall, Keep,
Stronghold, Castle, Fortress), 15 undead, 17 a spell caster, 18 a lumber mill, 19 can attack,
20 a tower, 21 the oil patch, 22 the gold mine, 23 a hero (Cho'gall, Lothar, Gul'dan, Uther,
Zuljin), 27 a living thing. A hall can be told by bit 12 as well as by its number.

**Upgrade numbers.** `UpgradeTimes` is the first table of `Rez\upgrades.dat` (52 bytes, then
four of padding) and `UpgradeGold` the rest: gold, lumber, oil, picture and group, 52 words
each. Oil, picture and group are the file's. Time, gold or lumber differ in twelve of the 52
(time, gold, lumber; the game's against the file's):

| Upgrade | In the game | In `upgrades.dat` |
|---|---|---|
| 4 and 6 | 150, 200, 200 | 200, 300, 300 |
| 5 and 7 | 200, 600, 300 | 250, 900, 500 |
| 25 and 29 | 200, 1000, 300 | 250, 2000, 0 |
| 26 and 30 | 150, 500, 200 | 250, 1500, 0 |
| 27 | 200, 2000, 0 | 250, 2500, 0 |
| 31 | 150, 1000, 0 | 250, 3000, 0 |
| 35 | 100, 1000, 0 | 200, 1000, 0 |
| 36 | 150, 2000, 0 | 200, 2000, 0 |

The differences were the same in all three matches. Where they come from is not read: the
loader names a routine of the game `UnitDataBalancePatch`, which is the likely place. The numbers
a match plays with are therefore not the files' alone. **Not known:** whether the same changes
land on a map that carries its own unit numbers, as the port's maps do.

**Allowed tables.** `AllowedUnits`, `AllowedSpells` and `AllowedUpgrades` are 128 bytes apart,
each two blocks of sixteen double words, one a player: six blocks in the order of a map's
allowed section (units allowed, spells at the start, spells allowed, upgrades being researched,
upgrades allowed, upgrades at the start). In all three matches the three "allowed" blocks were
all ones, "upgrades being researched" and "upgrades at the start" all zeros, and "spells at the
start" 00004020 for every player: two spells,
which fits the Mage and the Death Knight having one each before any research. No map with a
forbidden unit or upgrade has been probed, so which bit is which is not checked.

**Cards.** `CardTable` (`CommandCardTable` is the same place) has 8 bytes a card: how many
buttons, and where they are. There are 120 cards up to the picture table: one a unit type and
ten more, of which nine are in use (the build menus and the like). Units share cards: Footman,
Ballista, Kurdran, Gryphon Rider and Danath one; Lothar, Uther and Turalyon the Paladin's;
Gul'dan the Death Knight's; Zuljin the Axethrower's and Berserker's; Cho'gall has his own. The
units' cards lie in the program's own data, and so do the Guard and Cannon Towers'. The other
26 building cards (barracks, halls, mills, smiths ...) lie outside it, at a different place in
each run: something
builds them while the game runs. It is not the game itself (see the end of this section). A button is 24 bytes: a word for its place on the card (0 to 8), a word for its picture,
two routine addresses, and bytes and words not worked out. The 4096 bytes read hold the buttons
of seven cards only (the Footman's, the Grunt's, the Archer's, the Dwarves', the Sappers' and
the two attack workers'), which 22 unit types use.

**Pictures.** `UnitIconTable` has 16 bytes a unit type: a word for the card picture, three more
words (the second counts up like a text number) and two routines. The 512 bytes read hold the
first 32 types: Footman 2, Grunt 3, Peasant 0, Peon 1, Ballista 16, Catapult 17, Knight 8, Ogre
9, Archer 4, Axethrower 5, Mage 14, Death Knight 15, Paladin 10, Ogre-Mage 11, Ranger 6,
Berserker 7. These are the numbers `w1r-port icons` uses.

**Tables of routines.** What each routine does has not been read.

| Name | Entries | What is known |
|---|---|---|
| `ProductionRequirements` | 4 | three different routines |
| `ProductionChecks` | 53 (what follows is laid out another way) | 18 different; nineteen entries share one |
| `UnitVoiceTable` | 58, one a unit type | 34 different. Lothar shares the Knight's, Zuljin the Axethrower's and Berserker's, Gul'dan the Death Knight's, Uther the Paladin's, Cho'gall the Ogre-Mage's; Footman, Grunt, Peon and Attack Peon share one |
| `HudPortraitByType` | 110, one a unit type | 15 different, by kind of unit (most land units one, archers one, ships one, halls one ...) |

**The match.**

| Name | What was read |
|---|---|
| `MapTileset` | first word 0 in `war8.pud`, for which the game loaded `Art\bgs\Forest`, and 2 in `Broken Woods.pud`, for which it loaded `Art\bgs\Swamp` (the folder of the Wasteland); 0 in `Stonewood Valley.pud`. The sixth byte was 1 every time; not known |
| `PlayerRaces` | a byte a player: 0 and 1 for the two sides; 2 for the sixteenth (neutral); 3 once, not known. The first eight equal the loader's "races at match start" line |
| `GameSettingsFlags` | the same in all three but for the last double word read; holds 1920 and 1080 |
| `SpellManaCost` | 38 zero words, then 70, 5, 5, 4, 80, 100, 50, 200, 200, 25, 70, 60, 50, 100, 100, 50, 100, 200, 30. Which spell each is has not been checked |
| `UpgradeLevels` | 192 zero bytes at the start of a match; layout not known |
| `SelectedMapPath`, `NetworkedMatch` | as the tracker says: the map's path as text for a map that is a file; first byte 0 in single player |

**The whole unit data, the upgrades and every card (plugin 0.2.1, 2026-12-05).** One match,
`Garden of war BNE.pud` in multiplayer: 22 of 22 tables read, 64 cards followed, no warning.

- The 4328 bytes from the hit points on are the 27 tables of `unitdata.dat` from its hit points
  to its end, each rounded up to eight bytes, and they end exactly where the upgrade times
  begin. 24 tables are the file's byte for byte. Three are not: hit points (Skeleton 60 for 40),
  gold / 10 (Gryphon Rider and Dragon 225 for 250) and **piercing damage (Elven Archer, Troll
  Axethrower, Ranger and Berserker 7 for the file's 6)**. So the game changes six numbers of the
  unit data after reading the file; the last was not seen before, the read was too short.
- The upgrades are `upgrades.dat` in the same way (times 52 bytes rounded up to 56, then gold,
  lumber, oil, picture, group and flags). Oil, picture, group and flags are the file's; the twelve
  differences in time, gold and lumber are the ones listed above.
- The 120 entries name 64 different cards: 38 in the game's own program and 26 outside it (the
  building cards named above). The seven cards that the loader's read of the table also holds
  whole came out byte for byte the same both ways, so the plugin's own read can be trusted.
- **Other parts loaded into the game have written into the cards.** The last button of each of
  the 26 building cards (place 8, picture 91) names a routine that is not in the game's
  program, the same one for all 26: whoever built those cards put it there. And the spell
  buttons on the cards of the Knight, Ogre, Mage, Death Knight, Paladin and Ogre-Mage name two
  routines outside the game's program, in another place than the first. Which plugins (or the
  loader) these are has not been found out. For the port it means that a card may only be
  changed by adding to what is found there at the time, never by writing back a copy made
  earlier.
- A Human Barracks card as an example, place and picture of its seven buttons: 0 and 2
  (Footman), 1 and 4 (Archer), 1 and 6 (Ranger, the same place), 2 and 16 (Ballista), 3 and 8
  (Knight), 3 and 10 (Paladin, the same place), 8 and 91 (cancel). The picture is the unit's
  card picture.

### Where the fan levels came from: the Warcraft Saved Game Editor

`WE.EXE` (695,873 bytes, attached to forum.war2.ru topic 3128) calls itself "Warcraft Saved Game
Editor v1.1" by Brad J. Pollard: the shareware editor the 1995-96 fan levels were made with. It
is a 16-bit Windows 3.x program written in Visual Basic 3 (it needs `VBRUN300`). REA cannot open
that kind of program and its code is Visual Basic bytecode, so only its text was read; it was
never run. What its text says:

- it only edits **forest** maps, not swamps or dungeons;
- a save holds at most **200** men and buildings;
- a save cannot be made from nothing: a real save is loaded and changed;
- the header holds the computer's campaign instructions (city locations, staging areas,
  objective) and the army and spell limits, and can be copied from one save onto another;
- a road or wall belongs to one side ("Is this Your Road (or Wall) or His?"); a cell can be made
  passable or impassable by hand; the gold in a mine and the starting gold and lumber can be set;
- network saves are `.net` files, and both players need the same one.
