# Phase 0 findings (2026-11-23)

> [0.21.1 checkpoint](release-0.21.1.md) ? See the release notes for tested behavior and known issues. The design and research below retain their original scope.

Phase 0 asked: can we read Warcraft I's levels, and what can the Mod Loader carry? Short answers:
**yes** for the 24 campaign missions, and **the full Warcraft I look only works in lobby games**.

## Done and checked

- `w1r-port info|render|check` (Rust, this repo) reads the player's own Warcraft I Remastered install.
- All 71 levels read with every byte accounted for: 24 campaign, 4 demo, 42 custom maps (`one_*`,
  `two_*`, each with 1 to 6 possible starts) and `test.bin`, an early draft of Human mission 1 in an
  older layout. Terrain, tileset, starting resources, units, gold mines, roads, walls, objective text.
- The level layout now follows the game's own loader (`Warcraft.exe`, read with `dumpbin`), not guesses:
  custom-map starts, gold amounts, the Human / Orc unit swap table, hit points per unit type.
- Pictures checked by eye: `human01` (forest), `human04` (dungeon, true colours with the in-game
  palette), `one_f01` (custom map, start 3). Terrain tiles, flips, colours and positions are right.
- Level -> terrain mapping comes from the game's own resource table (`docs/resource-ids.tsv`).
- PUDForge's `--render <map.pud> --out <png>` works (0.1.80): the visual check for maps we will write.

## What the Mod Loader can carry (2.4.0, from its own help, template and messages)

| Wanted | Possible? | How |
|---|---|---|
| New unit with its own HD art, masks, classic GRP, portrait | yes | extension `units`: `slot`, `like`, `art`, `art_eras` (per tileset), `train`, `hotkey` |
| Unit stats (hit points, damage, armour, build time, costs, sight, range) | yes | extension `rules.units`, or baked into the PUD |
| Upgrade and spell numbers | yes | extension `rules` (unit / upgrade / spell tables) |
| Names and tooltips | yes | names package (`unit_N_tooltip`, `spell_N`, `upgrade_N` keys) |
| Sounds | yes | extension `sounds`: game sound path -> our wav |
| Triggers | yes | `triggers.w2tr` |
| Command card changes (spell buttons) | partly | the Rituals conversion carries `cards`; not offered to plain extensions as far as seen |
| Terrain art of our own (dungeon) | **only for the loader's own conversion** | not in plain extensions or data packs; the Rituals of Rebirth conversion carries terrain art (see below) |
| Any of the above inside the single-player **campaign** | **no** | the loader's own template says: "rules only apply in a lobby game, a computer opponent is fine; single-player ignores them" |
| Campaign maps and AI in the campaign menu | yes | data pack (`.w2dp`): `Campaign/...`, `Rez/...`; its page says art and sound are never touched |

## What this means for the plan

1. **Layer 1 (total conversion) is the real product.** Converted maps plus one extension, played as
   lobby games against the computer. That is where Warcraft I's units, art, sounds and names can appear.
   The 24 missions ship as maps played one at a time (as Rituals of Rebirth does).
2. **Layer 2 (campaign data pack) is limited.** The missions can sit in the campaign menu with Warcraft I
   rules baked into each PUD, but with Warcraft II's art and sounds, because extensions do not apply
   in single-player. Worth doing only after Layer 1, or if Beau adds extension support to campaigns.
3. **The dungeon gets its own terrain art** (Maxx444, 2026-11-23: "I really want its own terrain
   art"). 18 of the 70 levels use it (18 of the game's 71 by the tool's count on 2026-11-30: the 71st, the test level, is a forest level) (4 campaign missions: `human04`, `human08`, `orc04`, `orc08`;
   14 custom maps). Warcraft II has four tilesets and no dungeon, so the dungeon takes the place of
   one of them (Wasteland, which Warcraft I never uses) while the conversion is installed.

   **Correction to the first pass:** it said the loader had no way to carry terrain art. That was
   wrong. It searched for "tileset" and missed the loader's terrain code. Loader 2.4.0 and its core
   mod contain `crates\w2r-loader-lib\src\terrain.rs`, the package paths `art/conversion/Art/bgs/`
   and `art/conversion/Art/hd/bgs/`, a `terrain.bin` beside `icons.bin` and `script.bin`, and the
   message "classic terrain: N tiles of the conversion's ground painted into the ... atlas". So the
   Rituals of Rebirth conversion already swaps terrain art, classic and HD. What blocks us is only
   that a bundle must be "a conversion this manager knows", and today that is Rituals of Rebirth alone.

   What is proven (see `docs/formats.md`, "Warcraft II Remastered's terrain files"):
   - Warcraft II keeps terrain art as loose files in a format that is Warcraft I's own, one size up.
   - `w1r-port tileset dungeon` writes the dungeon in that format: all 338 tiles, every colour exact.
     PUDForge draws it correctly from a scratch folder (`out\dungeon-as-w2-tileset.png`).
   - Warcraft I Remastered ships the HD dungeon art as a sheet of the same kind Warcraft II uses.

   - The HD sheet is built too (`out\w2-tileset\dung\Art\hd\bgs\bgs_Swamp.png`): the edges were
     looked at and HD tiles do not overlap, so each Warcraft I tile is simply shrunk from 259 to 216.

   - Every tile is sorted (2026-11-23): the game's own wall, rubble, road and tree tables say which
     tiles those are, dungeon "walls" are doors, and the dungeon value 32 is the entrance.
   - Water animation is worked out. HD: both games use the same scheme, and the water sheets are
     converted. Classic: Warcraft I rotates two loops of 6 colours, Warcraft II one loop of 10
     (entries 38-47), so the ripple is stretched to 10 steps and the two loops share one ring.

   - Built 2026-11-23: the classic sheet, the minimap colours, and the first dungeon mission as a
     Warcraft II map (`w1r-port pud human04`). PUDForge draws the map correctly with units on it.
     All of it is installed in the test copy (`C:\Users\<you>\W2R-test-copy`): eleven art files
     under `x86\Data\Art` (the originals are in the copy's `stock-backup` folder) and
     `x86\Maps\0 Warcraft I port\W1 human04.pud` (in a folder of its own, since a file directly in `Maps` was offered as a stock map and did not start; and named to sort first, since the Mod Loader lists only the first 4000 maps it finds, in alphabetical folder order).

   - **First test in the game, 2026-11-24: the dungeon loads and shows in HD.** Battle.net was
     pointed at the test copy (`tools\battlenet-switch.ps1`, then "Locate the game"), since a copy
     started by hand stops at the Battle.net login. Maxx444 started `W1 human04` in a custom game:
     Warcraft I's cave, floor and lit entrance are drawn, the 13 units stand at the entrance, the
     minimap shows the explored part. So the game accepts the tile grouping, the HD sheet, the
     nearly empty water sheet and the map file. The loader's log confirms our file was the one
     loaded, with you as player 0 (Human) against player 1 (Orc).
     Classic graphics first showed striped noise: my classic sheet was a colour picture where the
     game wants palette indexes. Fixed and reinstalled the same day.
   - **Watched on screen, 2026-11-24 (classic graphics, about five minutes of play):** the whole
     dungeon draws correctly in classic too (cave walls, floor, stone rooms, carpets), the minimap
     shows it in matching colours, ogres fight when met, walls and cave edges hold units back,
     and the rescue works: Lothar and the five wounded (as Peasants) joined the player's units.
     One fault, explained and fixed the same day: the large carpet flashed between red, gold and
     orange. Warcraft II animates a second run of palette entries in each tileset (64-70 in the
     Wasteland, from a table in its program), and the carpet's reds had been put there. In
     Warcraft I the carpet is still. The converter now keeps still colours off every such run;
     Maxx444 confirmed in the game that the carpet is still with the new files.
     Lessons: Battle.net puts back changed files of a different size when it registers a folder,
     so the art has to be copied in again afterwards; and the map has to sit in a folder that sorts
     early, because the loader lists only the first 4000 maps.

   What is left, in order:
   1. **More of the first test in the game**, before the other 69 maps are built: start
      `x86\Warcraft II.exe` in the test copy and open the map in a custom game. It decides how
      tiles are grouped, and every map is written against that grouping.
   2. Getting it to players: see the routes below.
   3. Doors that can be broken (`human08` and `orc08` cannot be finished without), roads and walls
      from the level files, the port's own units.

   **Routes (2026-11-23).** Warcraft II has exactly four tilesets, so the dungeon has to stand in
   one of their places; what differs is how:
   - *Swap the files on disk.* What `w1r-port tileset` writes. Simple, and the way to test. While
     installed, every map of that tileset shows the dungeon, so it is not fit for players.
   - *The loader paints it in memory* (how Rituals of Rebirth gets its ground: the core mod's
     message is "tiles of the conversion's ground painted into the ... atlas"). No game file
     changes, gone when switched off. Needs Beau to accept a Warcraft I conversion. **Best.**
   - *A real fifth tileset.* Would need the game itself changed to know a fifth; far more work for
     Beau, and nothing we need: Warcraft I has three tilesets and Warcraft II has four places.
   The pictures we build are the same for all three routes (frame `n` = Warcraft I tile `n`).

   **Forest and swamp get their true Warcraft I look as well** (Maxx444, 2026-11-23: "I like the
   true Warcraft 1 look"). Forest takes Forest's place, swamp takes Swamp's, dungeon Wasteland's.
   Terrain converts tile for tile instead of being approximated with Warcraft II's grass and trees.
   Colours: HD is full colour; in classic graphics the dungeon is exact, and forest and swamp have
   16 and 8 colours share an entry with a colour one smallest step away (see `docs/formats.md`).
   The price: cutting trees needs Warcraft I's tree tiles fitted to Warcraft II's tree tables
   (Maxx444, 2026-11-23: "okay").

   **Decided 2026-11-23 (Maxx444):** both routes. Swapping files in a copy of the game for testing,
   the loader painting it in memory for players ("I prefer the loader paints it in memory").
   The test copy is `C:\Users\<you>\W2R-test-copy` (the game folder without `mods`, 4.1 GB, copied
   2026-11-23). `x86\Warcraft II.exe` in it starts and shows the game window; nothing in it has been
   changed yet. It includes the loader's core mod (`x86\version.dll`).

## Human mission 1 in the forest (2026-11-25)

Built, drawn and installed in the test copy; **played on 2026-11-25 in HD: it loads, and trees
can be cut** (see "First look in the game" below).

- **Trees that can be cut.** Warcraft II's tree table turned out to begin with Warcraft I's own
  25 rows, and the game finds tree pieces by their place in the tile list, as Warcraft I does. So
  the tiles are now ordered the way Warcraft II expects and Warcraft I's tree table is shipped as
  it is. Details in `formats.md`, "Warcraft II's own tables".
- **A hidden fault found and closed.** Warcraft II trusts a cell marked "rock" to be one of the
  rock table's tiles. Our dungeon cave walls and doors were marked rock but were not in that
  table, so a demolition unit going off beside one would have made the game read past the table.
  Every such tile now has a row of its own that never breaks. The dungeon was rebuilt and
  reinstalled; its map file did not change.
- **Roads.** The level's road runs are laid by Warcraft I's own rule (which piece fits which
  neighbours). Mission 1's two runs give the T of cobblestones beside the town hall.
- **In the test copy now:** forest art in Forest's place, dungeon art in the Wasteland's place,
  `x86\Maps\0 Warcraft I port\W1 human01.pud` and `W1 human04.pud`. The copy's own 28 files are in
  `stock-backup`. Every stock forest map in the copy now shows Warcraft I's forest and is scrambled:
  that is expected, the copy is for these two maps.
- **To check in the game:** the map loads; grass, forest, water and roads look right in HD and
  classic; the water moves; a peasant cuts a tree and stumps appear with the forest's edge redrawn;
  the peasant brings wood home; the Orcs fight.
- **First look in the game, 2026-11-25 (Maxx444 playing, watched by screenshots; HD graphics):**
  - The map is offered in Custom Scenario with a correct preview, and loads. No warning or error
    in the loader's log.
  - Grass, the dirt path, the rocks, the cobblestone T by the town hall, the town hall, farm,
    footmen, peasant and the gold mine all show correctly.
  - Mining works (gold rose from 1,000 to over 2,000), a worker was trained and a farm was built.
  - **Trees can be cut.** Two workers chopped for several minutes of game time: lumber went
    from 150 to 950, stumps (Warcraft I's stump tile) appear where trees stood, and the forest's
    edge is redrawn with the right Warcraft I pieces each time, down to single leftover trees. No
    wrong tile, no crash, nothing in the log. So Warcraft II's cutting routine does use the table
    the way Warcraft I's does, and megatiles 16 on need not be walls.
  - The lake and its shore show correctly at the edge of the view.
  - **Classic graphics, same day, second sitting (played as Human, whole map revealed):** grass,
    forest, dirt path, shore, roads, town hall, farm and mines all show correctly, and the water
    moves. **One fault:** cream speckles flashed over the lake and the shoreline. Two still
    colours sat on palette entries 38 and 39, which the game rotates with the water in the Forest
    too (its table says 40-47; see `formats.md`, "Water animation"). Fixed in the converter and
    the forest art reinstalled. **Confirmed in a fresh match the same day:** the lake is a calm
    blue with a gentle moving ripple, no speckles, and the shoreline holds still. (The match that
    was running kept the old art until it was ended and the map started again.)
  - Trees are cut in classic graphics as well: stumps show and the forest's edge is redrawn.
  - Small yellow-green dots drift over the screen in both graphics modes, also over unexplored
    black. They are the weather effects of Beau's mod (Maxx444, 2026-11-25), not our files; with
    Weather set to Off they are gone.
  - The Orcs (grunts, axethrowers standing in for spearmen) are where the level puts them and
    stand still, as written. **They fight when attacked:** three footmen sent against a grunt
    traded blows with it (damage numbers on both sides; one footman came out with 6 of 60 hit
    points).
  - The lake in HD, out of fog, shows correctly.
  - **The match ends in victory once every Orc is dead:** the Victory box came up at 86 minutes
    of game time (screenshot and the loader's log, 16:54).
  - **Not seen yet:** the rock table (no demolition unit was used).
  - **Race setting:** the setup screen's Race was left on Random and the game made the player
    Orc: the log shows the lobby's pick replacing the map's own (Human). The town hall is then
    called Great Hall and trains Peons, while the units the map placed stay Human. Pick Human in
    the setup screen for now; later the map or the loader should fix the side.
  - Claude could not play it: Battle.net was running as administrator, so the game was too, and
    Windows blocks an ordinary program's clicks into it.
- **Warcraft I's unit numbers are in the map (2026-11-25, after the tests above; not yet seen
  in the game).** Both maps were rebuilt and reinstalled. What to look for on `W1 human01`: the
  Footman's panel should read Damage 1-10 instead of 2-9, the Town Hall 2500 hit points instead
  of 1200, a Farm should cost 500 gold and 300 lumber, a Barracks 600 and 500.
- **Seen in the game on 2026-11-27: the map's own unit numbers are used.** Maxx444 played
  `W1 human01` through to the victory screen (13 units and 8 buildings left, all 8 Orcs dead,
  6,500 gold and 5,350 lumber gathered, about 58 minutes on the game clock), Claude watching by
  screenshot. The Peasant's panel read 40 hit points (Warcraft II's own is 30) and Damage 0, the
  Town Hall's 2500 (1200). Farms, a Barracks and a Lumber Mill were built, Footmen and an Archer
  trained, lumber and gold gathered, all on Warcraft I's forest art in HD. Not read off the
  screen: the Footman's damage line and the costs. Pictures: `out\game-test\2026-11-27-*.jpg`.
- **First fan level played, 2026-11-27: "Lands End"** (Maxx444 playing, Claude watching). It
  loads and plays as a real level, with Warcraft I's numbers on every unit looked at. One fault:
  the player's Town Hall was missing at the start. Warcraft II's Town Hall is a cell wider and
  taller than Warcraft I's. Moving the two men who stood against it did not bring it back (played
  again the same day). The cause found next: the bigger hall reaches onto road cells, which the
  maps mark "no building here". The map writer now places buildings by their real Warcraft II
  size, moves men out of the way and makes the ground under buildings buildable; all 45 fan maps
  are rebuilt. **Played again with the road change: the Town Hall is there from the start.** Also seen: the computer's casters wiped out the player's
  starting force at their base but never came to the player's town in 80 minutes; a Town Hall
  upgraded to a Keep drops from 2500 to 1400 hit points. Details in `formats.md`, "Fan levels as
  Warcraft II maps".
- **Not done for this mission:** the goal (6 farms and a barracks; a custom game ends when the
  Orcs are dead), the Orcs' attack routes (they stand still as "defends only"), Warcraft I's own
  units and buildings (stock Warcraft II ones stand in), the 3,000-gold mine holds 2,500.

## Not possible or not solved yet (said plainly)

- Roads as a rule (buildings must touch a road): no equivalent. Roads become decoration.
- Extensions in the campaign menu: not supported by the loader today.
- Terrain art of our own: not through plain extensions; through the loader's conversion path once
  Beau allows a Warcraft I conversion.
- Solved since the first pass (2026-11-23): custom maps, gold amounts, colours above 127, every unit
  type (31 is the Water Elemental; 20, 29 and 30 are unused slots; 51 is a dead body, worked out
  on 2026-11-26), building sizes, `test.bin`,
  the main passability values.
- Not found: which sprite the unused "Dragon" slots (20, 29, 30) would be drawn with. The game has
  no dragon picture; their portrait is the Ogre's (`out\unused-slot-portraits.png`).
- Still open in `docs/formats.md`: the "number lists" in some levels, passability values 12 and 32
  in dungeons, a few header fields.
- Warcraft I's damage rule, read from the program on 2026-11-25, is close to Warcraft II's: two
  numbers, one that armor is taken from and one it cannot touch. The difference is the luck:
  Warcraft I lands the whole blow four times in five, Warcraft II always lands 50-100% of it.
  (The earlier wording here, "minimum damage plus a random part", was wrong.) The numbers are
  now copied into each map's own unit data; see `formats.md`.

- Warcraft I's computer, read from the program on 2026-11-26: it has no build order. It keeps
  what the level gave it. A lost building is built again where it stood, a lost fighter is trained
  again and sent to the dead one's post, money allowing (`formats.md`, "Reminders of the lost").
  Warcraft II's computer runs its own scripts and a map cannot carry this, so the port needs it as
  its own piece of logic if the computer is to behave as it did. Until then a stock Warcraft II
  script stands in.

## Next (Phase 1)

1. Terrain: with Warcraft I's own tilesets (`w1r-port tileset`) a map's terrain is tile for tile, using
   `tile-ids.tsv`. A stand-in translation into Warcraft II's stock terrain is only needed for
   playing before the art can be delivered.
2. PUD writer: link PUDForge's core (C API) or port the needed parts (MIT). Decide by trying its
   `pudforge.h` from Rust.
3. Milestone: `human01` as a `.pud` that PUDForge renders and the game loads in a custom game, with stock
   Warcraft II units standing where Warcraft I's did.
