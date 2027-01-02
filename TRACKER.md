# Build tracker

Where the Warcraft I port stands, as a checklist. Last updated 2027-01-02 (UTC).

**Dates.** From 2026-11-30 on, every date written into this file is the UTC date. Dates before
that are the local date of whoever wrote the entry and were left as they are; for work done in
an evening that can be one day behind UTC. File and picture names keep the dates they were given.

A box is ticked only when the thing was **seen working**, and the line says how: "in the game"
means played in Warcraft II Remastered, "by the tool" means checked by reading files back.
The plan behind the phases is in `docs/plan/warcraft-1-port-plan.md`; the evidence for each item
is in `docs/formats.md` and `docs/phase0-findings.md`.

## 0.21.1 checkpoint

[Release notes and test evidence](docs/release-0.21.1.md). The Save and Load report was sent on 2027-01-02. Keep the tracker enabled pending a reply and a verified fix.

## At a glance

| | Total | Built as maps | Played in the game |
|---|---|---|---|
| Warcraft I's own levels | 71 | 71 (187 maps) | 6 |
| Fan levels of 1995-96 | 45 | 45 | 5 |

The 71 are 24 campaign missions, 42 custom maps, 4 demo levels and 1 test level. A custom map
with several possible starts gives one map per start, which is how 71 levels make 187 maps.
By tileset: 27 forest, 26 swamp, 18 dungeon. All 45 fan levels are forest.

## Tested and not tested (2027-01-02, plugin 0.21.1 installed)

On the test copy, single player, game build 1.0.2.3117. "Seen" is what Maxx444 saw or the match logs show.
All tests and the lint check of the three crates pass; that says nothing of how it looks in the game.

| What | State |
|---|---|
| Campaign maps loaded with the plugin | Human 1, 2, 3, 4, 5, 9 and Orc 1, 2, 4. The other fifteen: not yet |
| Victory by Warcraft I's rules | seen on Human 1 and Orc 1 (building), 0.6.0 |
| Defeat by Warcraft I's rules | seen on Human 1, Human 4, Orc 1 and Orc 4, 0.6.1 |
| Goal: destroy all | won on Human 2 and twice on Human 3, 0.17.0 (2027-01-01, by the logs) |
| Goals: leave one building (Orc 6), Lothar (Human 4), Garona (Orc 8), a dungeon's exit | **not tested** |
| The objective lines' words | seen, 0.6.1 |
| An objective turns green | **not tested**, 0.12.0 |
| The objectives always at the top left in a match (seq 350) | works, 0.19.0 (2027-01-01, Maxx444's picture of Human 1) |
| Back from Warcraft II's own briefing to its mission list (seq 350) | works, 0.19.0 (2027-01-01, by the logs, Human) |
| Warcraft I's music (seq 350) | heard in matches, both versions, 0.19.1 (2027-01-02, Maxx444). **Silent in the menus** (Maxx444, seq 405), and by the same cause in the port's briefings; mended in 0.19.2, **works** (2027-01-02, Maxx444, seq 432). After a victory, and the Music Volume: **not confirmed** |
| The choice in the game's own list, and no Warcraft II song in between (seq 365) | works in a match, 0.19.1 (2027-01-02, Maxx444) |
| After a victory on to the next mission's briefing (seq 407) | works, 0.19.2 (2027-01-02, Maxx444, seq 432; by the log Orc 1, then Orc 2's briefing). After the twelfth mission: **not tested** |
| No other screen between briefing and match, and between victory and briefing (seq 432, 446) | by the logs both work in 0.20.0 (2027-01-02: Orc 2 from its briefing, and on to Orc 3's after the victory); how it looks: **not confirmed** |
| A Warcraft II mission after one of the port's maps (seq 463) | **broken up to 0.20.0**: the port's pictures on it, and a crash. Mended in 0.20.1, **works** (2027-01-02, Maxx444, seq 482: Orc 3, then Warcraft II's Orc 4) |
| Quit to Menu in the defeat box; no loading picture after Previous (seq 463) | both **work**, 0.20.1 (2027-01-02, Maxx444, seq 482) |
| A mission begun again has its briefing (seq 482, 492) | after a defeat **works**, 0.20.2 (2027-01-02, Maxx444). From Restart in the match's menu and from Alt+R it was **broken**: the map was loaded again. Mended in 0.21.0, **confirmed on 0.21.1** (seq 601) |
| Quit to Menu and Restart in Warcraft II's defeat box (seq 482) | both **work**, 0.20.2 (2027-01-02, Maxx444) |
| A saved game of one of the port's maps (seq 492, 495) | the match goes on, and no briefing before it: **works**, 0.20.2 (2027-01-02, Maxx444). Its tiles were **wrong** and its units Warcraft II's. Mended in 0.21.0, **confirmed on 0.21.1** (seq 601) |
| Five entries in the list "Music Version", with Random (seq 493, 497 to 502) | Switching back works. Random can retain the previous race after loading a save. Single-song repeats still need testing. |
| Campaign progress and lock | Human 1, 2 and 3 counted as won and Human 4 is next (by the logs, 2027-01-01); Human 3 was shown as locked before, 0.10.0. Reset: **not tested** |
| The briefing over the map, Alt+B, other languages | **not confirmed** |
| The briefing before a match as in Warcraft I: moving room, rising text, Continue, Back | **the room moves, seen by Maxx444**, 0.18.3 (2027-01-01); by the logs both rooms, 60 frames a second, and Back. Continue started Human 4 in 0.18.1, before the film played; with the film: **not tested**. How the text looks at its end: **not confirmed** |
| Warcraft I's loading picture | seen in the logs, 2026-12-30. On 2026-12-31 the Mod Loader showed a special loading picture of its own, so the plugin left it, as it should |
| Main Menu > Campaign > Warcraft I | works, 0.13.0 (2026-12-31): the first screen seen, all of them opened, Human 2 started from it and judged by Warcraft I's rules. The new look of 0.14.0: **not tested** |
| Warcraft II's own campaigns after that change | the mission list opens and a mission starts, 0.18.0 (2027-01-01, by the logs) |
| Previous on Warcraft II's campaign screen goes back to the choice of game | works, 0.18.0 (2027-01-01, by the logs) |
| The maps with units moved off blocked ground (ten maps) and Orc 10 A and B | copied to the test copy, **not tested** |
| Warcraft I's sounds, names, briefing speech, menu pictures | 0.13.0, by the logs of 2026-12-31: the game took 18 sounds in each match and refused none, 4 names were used, two briefings were read aloud, all pictures were read. The first menu screen was seen; how the rest looks and sounds: **not confirmed** |
| Warcraft I's computer player | runs without faults on Human 2 and Human 3, 0.17.0 (2027-01-01, by the logs): trains, keeps its workers, sends growing groups by its routes, puts a lost farm back. The test box holds it still. How it feels to play against: **not confirmed**. Missions with churches, towers or casters, the other maps, saved games: **not tested** |
| Anything of this in multiplayer | **not tested**; the plugin does nothing there |

**Next up:** the play test of the rows above, then the list under "Do it now" just below.

## Do it now (set 2026-11-29)

Notes and questions went to Beau, the Mod Loader's author, on 2026-11-29. His answer decides how
Warcraft I's units, terrain and mission goals reach a **single-player** game. Two flags are used
in this file from here on:

- **DO IT NOW**: does not depend on that answer. The numbered list below, in the order proposed.
- **ONHOLD**: waits for that answer. Not to be built until it comes.
- **PLUGIN**: to be done by the port's own plugin, an interim choice made on 2026-11-29
  (list F below). It does not wait for the answer; it does need a look in the game.

Nothing in the list chooses the single-player route for art. For rules, the plugin is the
interim route.

**A. Units: work that serves whatever route is chosen**

1. See the first nine units in a game. Open today in an Arcade game with the two packages
   (Maxx444 hosts), or by item 2.
2. A trial of one unit, the Footman, as files on disk in the test copy: its picture sheet, old
   sprite, voice and name. For testing only. It shows a Warcraft I unit in a plain Custom
   Scenario and tells what files on disk can and cannot do, whatever the answer is.
3. The three left out of the first batch: Skeleton (explain the size of its HD sheet), Daemon
   (decode its walking script), Ogre (waits for the stand-in suggestion, item 23).
4. The units that have only a stand-in: Raider, Spearman, Conjurer, Warlock, Cleric, Necrolyte,
   and the summoned Scorpion, Spider and Water Elemental. (The Human Catapult was on this list
   by mistake: it is Warcraft II's Ballista under another name, and was built on 2026-11-29.) Frame rows from the
   unit scripts, then the HD sheet and its masks.
5. Building art: every Warcraft I building as an HD sheet with masks, at Warcraft I's size.
6. The pictures of a worker carrying gold or lumber.
7. Sounds still missing: weapons and buildings.
8. Names and tooltips: Warcraft I's own text for every unit and building, read from the install.

**B. Unit numbers (the second job; no part of it waits on Beau)**

9. ~~Read the number tables from the installed `Warcraft.exe` when the tool runs, in place of
   the numbers typed into `level.rs`, after checking it is the build we know.~~ **Done
   2026-11-29** (section 1).
10. The gaps. **Read 2026-11-29:** sight, walking pace, the equipment upgrade prices and the
    ten research times, the six spells' research prices, what every spell costs to cast, and
    which research slot is which (section 1). The Keep and Castle step is looked into: it is
    not a Warcraft I number at all. **Decided by Maxx444, 2026-11-29: take the step away
    altogether** (section 2); that needs code running in the game, so it is not built yet.
11. Checks in the game still open: the Footman's damage line, costs and build times for the rest.
    For the same sitting (added 2026-11-30): a plain Custom Scenario on one of our maps with
    the two unit packages in the loader's folder, to see once more whether anything of an
    extension shows in single player. The loader's own text says single-player games run an
    extension's looks and names; a game on 2026-11-28 showed none. The repo's wording on
    this is left as it is until the check is done (Maxx444, 2026-11-30).

**C. Maps and terrain (alongside)**

12. Start more of the 187 maps in the game: 20 missions and 41 custom maps are not started.
13. The rock table: a blast next to rock, in the game.
14. Walls that can be knocked down, and dungeon doors. How a wall takes damage is read in the
    program first.
15. Stacked buildings: decide whether to spread them, drop the extras or leave them (**Maxx444
    decides**), then build it.
16. Leftovers: the three Orc Town Halls with no room, the farm not accounted for in "Never Give
    Up", "Louis' Revenge", the four custom starts where a Blacksmith has no room, two-player
    custom maps, and whether the demo and test levels are kept.
17. "Race: Random" replaces the side the map gives: look for a way to hold the side from the map
    itself.

**D. Missions: reading only**

18. ~~The kind of goal and the rescue count of all 24 missions, read from the level header
    (0x8E, 0x92) and printed with the objective text by one command.~~ **Done 2026-11-29:**
    `w1r-port goals` (section 6).
19. Doors and exits (terrain markers 12 and 32): confirm them in the program, then write them
    into the map.

**E. Housekeeping**

20. Automated tests for the readers and the map writer. **Started 2026-11-29:** 20 tests by
    2026-11-30 (section 8). Not yet covered: the terrain and tileset readers, the map writer as
    a whole.
21. ~~Clear the style warnings from the lint.~~ **Done 2026-11-30:** 19 warnings cleared, each by
    the lint's own suggestion; everything the tool writes came out byte for byte the same
    (section 8).
22. Confirm the unit-data layout against a published PUD format description.
23. The stand-in suggestion (pull request 1) waits for Maxx444's review. It no longer merges
    cleanly with `main`. **Rule decided by Maxx444, 2026-11-30: stand-ins keep off the loader's
    free unit numbers** (20-25, 34-37, 44, 46-48, 54), which stay whole for the project that
    puts both games' units in one match. So the suggestion's Grom (25), Danath (46) and Korgath
    (47) are out, and Medivh has to move off Khadgar (24), which the converter uses today. A
    revised table is to be drawn up for review from the units outside that list (in our maps'
    own unit data these are ready ground fighters: Cho'gall 49, Gul'dan 51, Uther 52, Zuljin 53,
    Attack Peon 17, Ranger 18, Berserker 19; Dwarves 14 and Sappers 15 blow themselves up). Read
    from the same data: Warcraft II's Daemon has a flyer's movement class, so it is a poor
    stand-in for Warcraft I's walking Daemon and Elementals; whether a Critter fights still
    needs the game. The converter's table stays as it is until the revised one is approved.
    **Seen by Maxx444, 2026-12-06, on `W1 orc04`:** the level's 17 Slimes are Critters (the
    wasteland place's boars), and since they belong to the enemy, the player's units go for
    them on an attack-move. Maxx444 asked whether they are placeholders: they are, for Spider
    21, Slime 22 and Scorpion 24. **They do not fight back (Maxx444, 2026-12-06).** Read from
    the converted map's own unit data the same day: the Critter has the Slime's hit points
    (150) and damage, but three things every ground fighter there has (Grunt, Ogre, Skeleton,
    Attack Peon, Uther) it lacks: "can target" is 0 (theirs is 1, ground), the right-click
    action is 2, move (theirs is 1, attack), and its flags have no 0x80000 (all the fighters
    carry it). Its reaction ranges are 20 and 10 as stock. Of the units with a look of their
    own that are outside the loader's free numbers, only Critter 57, Skeleton 55, Daemon 56
    (a flyer), Dwarves 14 and Sappers 15 (right-click 5, they blow up) are left; the spare
    fighters (Attack Peon 17, Ranger 18, Berserker 19, Cho'gall 49, Gul'dan 51, Uther 52,
    Zuljin 53) share another unit's look. Options put to Maxx444; nothing changed yet.
    **For the revised table, read from Warcraft I's own numbers 2026-12-06:** Warcraft I has
    no wildlife. The only types with no damage at all are Peasant, Peon, Wounded 16 (human04
    x5), Griselda 17 (orc04 x1) and Garona 18 (orc08 x1); Spider is 3+1, Slime 0+1 with armor
    10, Scorpion 0+3. The three creatures stand together on five of the ten dungeon levels
    that have any (orc08, one_d02, one_d05, one_d06, one_d07), always the enemy's, so they
    need three stand-ins that fight. And the table has the opposite fault too: Griselda and
    Garona stand as Grunts, which fight (a Grunt on the map gives them its 9+1), while
    Warcraft I's do no damage.
    **Trial of a fighting Critter (on Maxx444's word, 2026-12-06; not seen in the game yet):**
    `w1r-port pud <level> --fighting-critter` gives the Critter, in that map's unit data only,
    what the Grunt has and it lacks: may attack ground units (0 -> 1), right-click order
    attack (2 -> 1), the Grunt's reaction ranges (20 and 10 -> 6 and 4), the "can attack"
    flag, and sight 2 -> 4. Its Warcraft I hit points, armor and damage stay. Only where a
    creature that fights stands as a Critter on the map. `all` does not use it. `W1 orc04`
    built this way is in the test copy; against the map that was there, six bytes differ, all
    the Critter's. Undo: `w1r-port pud orc04` writes the old map again, byte for byte. 82
    tests, lint clean.
    **Seen by Maxx444 the same day: "they path towards but don't fight".** So the map's unit
    data does take: the Critter now goes for units near it. Why no blow lands, read from the
    game's own unit script (`Rez\script.bin`, the same file in Main and the test copy): the
    Critter's attack state (state 4) holds no code but a jump into the waiting loop, while
    every fighter's has its frames and the code for "the blow lands" (11) in it (Grunt,
    Skeleton, Peon, Dwarves, Daemon all read). A map cannot change that file. The plugin's
    list of file reads shows the game opens `Rez\script.bin` through `SFileOpen` at every
    map loading, right after map init ends (three loadings in one launch, three reads), so
    the plugin could hand the game a built copy on the port's maps, as it does the units'
    sheets. Options put to Maxx444; nothing more changed, and the trial map stays in the
    test copy for the next try.
    **Maxx444, 2026-12-06: "Use other units"** (not the plugin and the script). Read for the
    choice the same day, from the map's unit data, the game's unit script and
    `Art\hd\sprites.json`: of the spare ground units outside the loader's free numbers, only
    Dwarves 14 (`human/dwarves`) and Goblin Sappers 15 (`orc/goblins`) have a sprite and a
    script table of their own; both have an attack state with a blow, 40 hit points, damage
    4+2, range 1, "can target" 1, but right-click order 5 and flags 0x0A080001 (the Grunt's
    plus 0x02000000). Attack Peon 17 shares the Peon's sprite and script table (with Peasant
    and Attack Peasant) and is a plain fighter (right-click 1, the Grunt's flags). Cho'gall
    49 and Uther 52 are plain close fighters too, with the Ogre's and the Knight's script
    table. Ranger 18, Berserker 19, Gul'dan 51 and Zuljin 53 shoot. Proposal put to Maxx444:
    Slime -> Dwarves, Spider -> Sappers, Scorpion -> Attack Peon, tried first on `W1 orc04`
    and `W1 orc08` in the test copy. Not known until tried: whether a computer's Dwarves or
    Sappers hit as fighters or blow themselves up.
    **Maxx444, 2026-12-06: do all the pairs of the comparison sheet first** (w2r-lab's
    `w1r-w2-comparison-sheet.html`: 48 pairs, 20 stand-ins and 28 true counterparts), "the
    stand-ins only" and "the true counterparts only" being the sheet's two lists. Read for it
    from the game's `Rez\unitdata.dat`: which units share a sprite. Warcraft II has 15 looks
    for land units that fight (Footman 1045, Grunt 1046, Peasant 1047, Peon 1048, Ballista
    1049, Catapult 1050, Knight 1051, Ogre 1052, Archer 1053, Axethrower 1054, Mage 1055,
    Death Knight 1058, Dwarves 1033, Sappers 1034, Skeleton 1069), the flying Daemon 1070 and
    the Critter; every hero and second-tier unit shares one of those (Paladin, Lothar, Uther
    the Knight's; Ogre-Mage, Cho'gall the Ogre's; Khadgar the Mage's; Gul'dan the Death
    Knight's; Attack Peasant and Attack Peon the workers'). Warcraft I has 27 looks for its
    28 unit types. So stand-ins alone cannot give every Warcraft I unit a look of its own.
    **Maxx444 then made it plain (2026-12-06): "the true counterparts only".** So the
    stand-ins wait, the table below with them, and the 28 true counterparts are done first.
    Left of those: the two Skeletons (their frames are in the Orc sheet the plugin already
    builds), the Daemon (in the per-terrain `units_common_<era>` sheets), 15 buildings (in
    the per-terrain `units_human_<era>`, `units_orc_<era>` and, for the Gold Mine,
    `units_common_<era>` sheets; the port's maps use three terrains: forest, swamp, xswamp),
    and two that share a look with a unit already drawn: the Ogre (unit 7, drawn as the
    Raider) and Lothar (the Knight's sprite). Order: Skeletons, buildings, Daemon; the Ogre
    and Lothar need Maxx444's word.
    - **The Skeleton: built and in place 2026-12-06, not seen in the game yet.** The puzzle of
      its sheet's size is answered by measuring: Warcraft II's own Skeleton is drawn at half
      the usual measure (HD canvas 225 for an old sprite of 56, where the rule gives 500; its
      picture about 3.3 HD pixels to one old pixel, a Grunt's about 7). Warcraft I's is now
      drawn to that same measure (`measure` in `unitart.rs`), so the game treats it as it
      does its own. It is the levels' Skeleton (type 27, `dskel`, 75 frames, no team
      colour), not the one a Necrolyte raises (type 26, `oskel`); it is in `SHEET_UNITS`,
      built into the plugin's sheets only and not into an Arcade package. `unit-sheets`
      builds it with the Orc side: 70 frames, standing about 94 x 90 where the game's own is
      96 x 96, none past the canvas, every other unit's frames as before. Only the Orc
      sheets and `built.txt` changed in the plugin's folder (the Human sheets and the card
      pictures came out byte for byte the same); both games' stock sizes match all three
      lots. No new plugin version was needed. 82 tests, lint clean. The set that was in
      place before is kept in scratch (`unit-sheets-032`). To see: a Skeleton on a dungeon
      map (human08, orc08, one_d01, one_d03, one_d05, one_d06, one_d07), its size beside
      other units, and its death (the bones). No card picture for it yet
    - **The 15 buildings: surveyed 2026-12-06, nothing built yet.** Warcraft II keeps two
      frames a building (0 finished, 1 being built) on a square HD canvas of its cells x 216
      + 122 (554 for 2 cells, 770 for 3, 986 for 4), in `units_human_<era>` and
      `units_orc_<era>`, the Gold Mine in `units_common_<era>`. Names by terrain: plain in
      forest; `x_` for every building in xswamp; in swamp (the dungeons' place) only
      `l_farm`, `l_lmill` and `l_mine` are its own. Warcraft I keeps `<name>_1.grp` (three
      frames of building) and `<name>_2.grp` (finished), their HD frames in its forest and
      swamp sheets at 16 HD pixels to one. At the port's 13.5 the finished Farm comes to
      about 467 x 429 on Warcraft II's 554, the Barracks 640 x 592 on 770, the Town Hall 660
      x 671 on 986 (Warcraft I's hall is 3 cells, Warcraft II's 4). To build: a buildings
      part of `unit-sheets` that writes those nine per-terrain sheets with their masks as
      further lots, which the plugin as it is (0.3.2) should take, to be checked
    - **The 15 buildings: built 2026-12-06 into scratch (`unit-sheets-034`), not in place,
      not seen in the game.** `unit-sheets` (without `--only`) now also writes, for forest
      and for xswamp, copies of `units_human_<era>`, `units_orc_<era>` and
      `units_common_<era>` (sprites, and masks where anything in them changes: the Gold Mine
      has no team colour, so the two common masks sheets stay the game's own) with Warcraft
      I's buildings in the stock buildings' frames: 20 more files, six more lots in
      `built.txt` (`units` + `<side> <era> buildings` + the list), 33 files and 270 MB in
      all. The table is `BUILDINGS` in `unitsheets.rs`, the frames come from
      `unitart::Terrain` (forest levels from Warcraft I's forest sheets, swamp levels from
      its swamp sheets). Frame 0 is Warcraft I's `<name>_2` (finished), frame 1 its
      `<name>_1` third picture (being built); the Gold Mine's one picture serves both of
      Warcraft II's. Each sits with the middle of its old canvas on the middle of Warcraft
      II's, at 13.5. What that gives:
      - Farm, Barracks, Church, Tower, Lumber Mill, Stables and the Gold Mine have the same
        ground in both games and fill it. The Town Hall (3 cells on Warcraft II's 4) and the
        Blacksmith (2 on 3) are smaller than their ground and sit in its middle
      - Cut at the canvas's edge: the Orc Farm (31 of 539 HD pixels on the left, both
        frames), the Orc Barracks being built (15 of 785) and finished (2 of 768)
      - Team colour only where Warcraft I has a mask: Human Barracks and Lumber Mill; Orc
        Farm, Barracks, Tower, Town Hall, Lumber Mill, Blacksmith. The other Human buildings
        keep their painted blue for every player. The stock masks of all 15 are taken out
      - The 12 files of the set in place came out byte for byte the same; every lot's stock
        sizes match both games; the game asks for the terrain sheets the same way as for the
        big two (seen in the plugin's reads log), and the plugin's stamp rules take the new
        lots as they are, so no new plugin version is needed. 83 tests, lint clean
      - **Maxx444 on the first build, 2026-12-06: the Town Hall and Blacksmith are to "occupy
        their w1r foot print", and for the cut Orc pictures "rescale instead?".** Both done
        the same day, in scratch (`unit-sheets-035`, maps in `ground-trial`), not in place:
        - Ground: the converter writes Warcraft I's ground into the map's own unit data for
          every building that is Warcraft I's own in Warcraft II and differs: Town Hall and
          Great Hall 4 x 4 -> 3 x 3, both Blacksmiths 3 x 3 -> 2 x 2, with the picking box
          that goes with it (`UnitData::set_size`: the sizes at 2446 and the boxes at 2886,
          cells x 32 - 1). Those buildings then stand exactly where Warcraft I has them and
          are no longer moved; not with `--stock-units`. Of the 24 campaign maps, 7 still
          have a building of another size, all stand-ins (set aside). **Not known until
          seen in the game:** whether the game takes a building's ground from a map's unit
          data (placing, walking round it, building a new one), and that the picture then
          sits in the middle of the smaller ground. Also to see: a hall of 3 x 3 upgraded to
          a Keep or Stronghold, which stay 4 x 4 (the maps do not limit what may be built)
        - Fit: a building whose picture reaches past Warcraft II's canvas is drawn smaller
          about the middle of its ground, both its pictures alike, so nothing is cut
          (`Terrain::measure_that_fits`): Orc Farm at 89.4% (forest) and 89.6% (swamp), Orc
          Barracks at 96.6% and 96.8%, Orc Tower at 99.4%. Only the four Orc terrain sheets
          differ from the first build. 84 tests, lint clean
      - **Put in place 2026-12-06 on Maxx444's "Yes, both", game closed:** the 33 files of
        `unit-sheets-035` are in the plugin's `data\units` (compared byte for byte; plugin
        still 0.3.2, loader `verify` ok), and all 187 port maps were rebuilt (`all`, none
        failed) and copied into the Test copy's `Maps\0 Warcraft I port` (compared byte for
        byte). That also replaced the fighting-Critter trial `W1 orc04` with the plain map.
        The fan levels' folder was not rebuilt (its halls still stand on 4 x 4). Main has no
        port maps. Not seen in the game yet
      - **Seen by Maxx444 2026-12-06 on `W1 orc01`:** the game takes a building's ground
        from the map (Great Hall on 3 x 3, Blacksmith on 2 x 2, each in the middle of its
        selection box; the green squares when building are 2 x 2). **But "the build command
        mouse paint brush is off. The art is not centered on the tool footprint":** the
        picture under the mouse sits half a cell right and down of the green squares.
        Why, read from the game's program the same day: a standing unit is drawn with the
        middle of its classic sprite's canvas on the middle of its ground (`004EFD40`, half
        the ground from a table made from the footprints at `00917AD0`), but the picture
        under the mouse is drawn with that canvas's corner on the corner cell (`004DC3A0`
        hands `0050E4D0` the cell and the canvas's width and height; no centring). In HD
        both are then drawn 9 classic pixels wider on every side, the HD frame's whole
        canvas stretched onto that (`00619B40`, as read; this also explains the Skeleton's
        half measure). The two agree only where the canvas is the ground's size.
        **Fix built 2026-12-06 into scratch (`unit-sheets-036`), not in place, not seen:**
        the Town Hall and Blacksmith get their HD frames on the canvas of Warcraft I's
        ground (770 and 554) and, in the same lot, a copy of the game's classic sprite on
        that ground's canvas (96 and 64), its own classic picture shrunk onto it: eight
        `.grp` files (`Art/unit/<side>/[x_]thall.grp`, `[x_]black.grp`), written by the new
        `grp.rs`. The plugin as it is (0.3.2) takes such names and hands any file the game
        opens; that it does so for a `.grp` is not seen yet. 41 files; 24 of the 33 in
        place are unchanged; every stock size matches both games. 87 tests, lint clean.
        Side effects: in classic graphics those two buildings are Warcraft II's own
        pictures at two thirds and three quarters size; a dungeon map would get the smaller
        classic canvas without the HD frames to match, but no dungeon has a building or a
        worker
      - **Maxx444, 2026-12-06, on the classic side effect: "i want the w1r picture".** So
        the eight classic sprites are now made from Warcraft I's classic pictures
        (`classicart.rs`), built into scratch `unit-sheets-037` (the other 33 files are the
        same as `-036`), not in place, not seen in the game: frame 0 from `<name>_2`, frame
        1 from `<name>_1`'s last frame, every pixel doubled (16 to 32 a cell), the middle of
        the old canvas on the middle of the ground's canvas. Colours: Warcraft I's palette
        (terrain's `.ppl` for 0-127, the side's `_game.ppl` above) to the nearest of
        Warcraft II's entries 96-239 that all four tilesets hold alike, without the
        rotated 205-207 and the player's 208-211; Warcraft I's player colours (176-183 red,
        200-207 blue) become 208-211 by strength where Warcraft I Remastered has a mask for
        that picture (the Orc Town Hall and Blacksmith, finished). The classic canvas has
        to be the ground itself, and Warcraft I draws past its ground, so by the same rule
        as in HD (drawn smaller, not cut): the Town Halls fit at full size, the Human
        Blacksmith is at 94% (one row past the ground), the Orc Blacksmith at 80% (4 old
        pixels past it on either side). Looked at as a picture beside Warcraft I's own
        (that picture is replaced by the ones named below). 91 tests, lint clean
      - **Maxx444, 2026-12-06: "build all the classic art", "so I can press f5 to switch
        modes and it displays w1 correctly for each mode".** Built into scratch
        `unit-sheets-038` (78 files: the 33 of `-037` that are not classic sprites unchanged,
        and 45 classic sprites), not in place, not seen in the game:
          - every unit in the sheets gets its classic sprite in its side's lot (15 files:
            `Art/unit/human|orc/grunt, peon, peong, peonl, catapult, knight, spear.grp` and
            `orc/skeleton.grp`): the same frames in the same order as the HD look (the rows
            from the two unit scripts), every pixel doubled, on the game's own canvas for
            that sprite (72, 64 for the catapults, 56 for the Skeleton). A unit is never
            shrunk; frames that reach past the canvas are cut at its edge: 1 of the
            Footman's 60 and 14 of the Raider's 70 (up to 4 old pixels of a blade)
          - every building gets one in its terrain's lot (30 files: the 14 buildings and
            the Gold Mine, forest and xswamp), on its ground's canvas. Drawn smaller to fit
            the ground: Human Farm, Tower and Blacksmith 94%, Church 96%; Orc Farm 73%,
            Barracks 83%, Tower and Blacksmith 80%. The rest at full size
          - the player's colour is side by side now: blue 200-207 on the Human side's
            pictures, red 176-183 on the Orc side's, each only where Warcraft I Remastered
            has a mask for that frame (the Raider uses two blues as plain colours). No unit
            uses a colour that differs between Warcraft I's terrains, so the forest's
            palette serves for all units
          - the tool reads back every sprite it writes before it counts as built. Every
            one of the 77 stock sizes in the stamp matches both games. 92 tests, lint
            clean. Looked at as pictures (`out\look\classic-units.png`, `-units-2`,
            `classic-buildings-forest`, `-swamp`)
          - not covered: Lothar (drawn from a sprite outside these sheets, in HD too), the
            Daemon (not built in HD either), shots and other effects, the shared building
            site, and the terrain in classic graphics outside the Test copy. The units'
            card pictures already had their classic sheets
          - **In place 2026-12-06 (Maxx444: "Yes, put in"):** the 78 files of
            `unit-sheets-038` are in the plugin's `data/units` folder (game closed, the
            stamp written last, every file compared byte for byte; the loader's `verify`
            says ok, plugin still 0.3.2). The maps were not rebuilt. To see: F5 on a forest
            and a swamp map (units, buildings, a worker carrying gold and lumber, both
            sides' player colours), the picture under the mouse when building a Blacksmith
            and a Town Hall in both graphics, and in the plugin's log that the classic
            sprites were handed over
          - **Seen by Maxx444 2026-12-06: "HD looks good so far. CG didn't apply."** The
            plugin's list of file reads says all 45 classic sprite files were handed over
            and taken, so the game does not draw from them. It draws classic graphics from
            one sheet for each terrain, `Art/hd/classic/classic_<era>.png` (a picture of
            palette entries, 4096 x 2368, with the terrain and the fog in it too): each
            sprite frame is there as its whole canvas, untrimmed, named
            `Orc/grunt.grp/indexed_0` up, entry 0 see-through, pixel for pixel the sprite
            file's. Frames that look alike share one place (a loaded worker shares most of
            the plain worker's). The game reads the picture through `TextureFileRead` (the
            file's bytes) and its description through `SFileOpen`. From a sprite file it
            takes the canvas only
          - **Fix built 2026-12-06, not in place, not seen:** `unit-sheets` now also builds
            a copy of `classic_forest`, `classic_xswamp` and `classic_swamp` (the dungeons'
            place; units only), picture and description, each a lot of its own (`classic
            <era>`): the places of the frames that go are set free and cleared, every
            Warcraft I frame gets a place of its own (frames alike share one), and the
            entries point at them. The free places did not suffice, so the sheets grow
            below: 4096 x 2536 (forest, xswamp: 900 frames as 720 pictures) and 4096 x 2512
            (swamp: 870 as 691). The Town Hall's and Blacksmith's entries carry their
            smaller canvas. Checked outside the tool: every frame, read through its entry,
            is its sprite pixel for pixel; no frame that stays and no pixel outside the
            freed places changed. A first try painted frame over frame and was caught by
            that check (shared places overwritten)
          - the classic sheets are built from the game folder the tool is pointed at.
            The Test copy's hold the port's terrain (put there by `install`), Main's do
            not, so this set (`unit-sheets-041`, 84 files) is built with `--w2` at the
            Test copy: all 83 stock sizes match the Test copy; in Main the three classic
            lots would be left out. When the terrain goes the plugin's way too, the
            classic sheet has to be built with terrain and units together
          - **Plugin 0.3.3 built, not installed:** hands a built file over through
            `TextureFileRead` as well (0.3.2 only watched it). 94 tests, lint clean (the
            plugin for the game's 32-bit target too). To see: F5 on a forest, a swamp and
            a dungeon map; that the game takes a classic sheet taller than its own
          - **Installed 2026-12-06 (Maxx444: "Yes, install both"), not seen yet:** plugin
            0.3.3 (file, description and README in the plugin's folder; version and the
            file's sha256 set in the loader's `state.json`, a copy of the old one kept
            beside it) and the 84 files of `unit-sheets-041` in `data/units`, each the same
            as built. The loader's `verify` says ok and lists `w1r-port 0.3.3`. By the
            stamp the Test copy takes all 14 lots, Main 11 (the three classic lots left
            out there)
          - **Maxx444 after trying it, 2026-12-06: "looking good".** Played `W1 human01`
            (forest) and `W1 orc01` (swamp). The picture under the mouse when choosing
            where to build sat on the green squares ("yes it did"). Not tried yet: a
            dungeon map
      - To see once in place: buildings on a forest map (human01) and a swamp map (orc01),
        being built and finished, the Town Hall and Blacksmith on their larger ground, the
        selection box, the Orc Farm's left edge, a mine with a worker inside, and the loading
        time (five more pictures are handed a map)
    - **The Spearman's shot: Maxx444, 2026-12-06: "the orc spearman attacks with an axe not
      a spear for both graphic modes".** Found, nothing changed yet:
      - the Spearman is unit 9 (the Axethrower), and the plugin changes no rule, so its
        shot is the game's axe: `Art/unit/Other/axe.grp` (15 frames, canvas 32: five
        directions, three turns of the spin), in HD `axe_0`..`axe_14` in
        `units_common_<era>_sprites` (canvas 336, no mask), in classic
        `Other/axe.grp/indexed_<n>` in `classic_<era>`
      - Warcraft I has one shot picture for the Archer and the Spearman both:
        `data/art/unit/other/arrow.grp` (5 frames, one a direction, canvas 32, the shot 10
        long), in HD `common/other/arrow.grp/arrow_0`..`4` in `units_<terrain>_sprites`
      - Warcraft II's own arrow (the Archer's shot) is `arrow_0`..`4`, canvas 40 / 390
      - the way by art alone: Warcraft I's shot on all three turns of each direction of
        the axe, in the common sheet of each terrain the port's maps use (forest, xswamp,
        swamp; the last has no built common sheet yet) and in the three classic sheets.
        The throw's sound (`Gamesfx/misc/axe.wav`) is not art and stays
      - options put to Maxx444: the spear alone, or the spear and Warcraft I's shot on
        the Archer's arrow too
      - **Maxx444, 2026-12-06: "Change all projectiles to match w1/w1r per graphics mode,
        including catapults but not limited to. Do this for the true counterparts we have
        already decided on."**
      - **Built the same day into scratch (`unit-sheets-042`, 97 files), not in place, not
        seen.** What the converted units shoot, and what was done with each (`SHOTS` in
        `unitsheets.rs`); Warcraft II's shot numbers read from its unit data (Ballista 14,
        Catapult 13, Archer 15, Axethrower 16):
        - Archer: Warcraft II's `arrow` (5 frames) gets Warcraft I's `arrow`, frame for frame
        - Spearman (in the Axethrower's place): `axe` (15 frames, three turns of five) gets
          the arrow on every turn, so it flies straight
        - Orc Catapult: `stone` (15: three sizes of five) gets Warcraft I's `stone`, frame
          for frame
        - Human Catapult (in the Ballista's place): `bolt` (5 frames, one size) gets the
          stone's middle size. It stays one size in flight: the three sizes need the rule
          (the stone in place of the bolt), which the plugin does not change
        - where either catapult's shot lands: `cathit` (6 frames) gets Warcraft I's `cathit`
        - not shots, so not in this: fire on buildings (`ltfire`, `hvfire`: 17 frames in
          Warcraft I, 6 and 10 in Warcraft II), the blast when a building falls (`boom`: 17,
          16), and the spell casters' shots (stand-ins, set aside)
      - **Size and place.** Warcraft I's pictures doubled are larger than Warcraft II's
        canvases (the stone 64 for 32, the hit 96 for 48). Read from the game's program
        (2026-12-06): the shots are drawn by the routine that draws a standing unit
        (`004F0E40` goes through the shots and calls `004EFD40` with no unit), so with the
        middle of the classic sprite's canvas on the shot's place. So each shot gets
        Warcraft I's canvas doubled (64; the hit 96) in its sprite file and the classic
        sheet, and that canvas's HD size (554; 770) in the HD sheet: full size, nothing cut
      - **Where they go:** HD in `units_common_<era>_sprites` of forest, xswamp and (new, for
        the dungeons) swamp, lots `common <era>` (the Gold Mine's lots, renamed from `common
        <era> buildings`); the bolt's five team masks leave `units_common_<era>_masks`
        (Warcraft I's stone has no team colour; the game's own sheets have frames without a
        mask). The five sprite files are a lot of their own, `shots`. Classic in the three
        classic sheets, which grow again: 4096 x 2632 (forest, xswamp), 2536 (swamp)
      - **Checked:** 96 tests, lint clean. Outside the tool: every classic frame read
        through its entry is its sprite pixel for pixel in all three sheets, no frame that
        stays changed, nothing changed outside the freed places; the HD sheets keep every
        name the game's have; all stock sizes match the Test copy (16 lots; Main 13, the
        three classic lots left out). A slip found by the numbers and mended: the classic
        sheet's packing took two freed places for one picture
      - **Known:** in a game folder where the classic lots are left out (Main today),
        classic graphics would draw the game's own shot off its place, as its sprite file
        then says a canvas the sheet's frame is not. The throw's sound stays the game's
      - **Towers (asked by Maxx444, 2026-12-06):** no clash as the maps place them.
        Warcraft I's Tower does not shoot, and it stands in the Scout Tower's and Watch
        Tower's place (64, 65), which shoot nothing either (shot 29, none, in the game's
        unit data). The overlap is the upgrade Warcraft II offers and the port's maps do
        not yet forbid: a Guard Tower (96, 97) shoots the arrow (15), so on the port's maps
        it would shoot Warcraft I's; a Cannon Tower (98, 99) shoots the small cannon ball
        (24), which stays the game's own. Either upgraded tower is drawn as Warcraft II's
        own, the same open matter as the Ranger and the Paladin
      - **In place 2026-12-06 (Maxx444: "Yes, put in"), not seen yet:** the 97 files of
        `unit-sheets-042` in the plugin's `data/units`, each the same as built, nothing
        left over from the set before; the plugin's README with them. The plugin is the
        0.3.3 already there. The loader's `verify` says ok; by the stamp the Test copy
        takes all 16 lots, Main 13
      - To see: an Archer and a Spearman shooting, both catapults shooting and the hit, in
        HD and classic, on a forest, a swamp and a dungeon map; that the shots start and
        land where they should (the larger canvas)
      - **Maxx444, 2026-12-07 UTC (matches of local 18:12 to 18:29 on the 6th, Test copy):
        "looks good for orc01 orc04 and human04".** That is a swamp map and the two
        dungeon maps, so the first play on dungeon maps. From the logs: all 96 built files
        ready, Warcraft I's pictures handed over on all four loadings (`W1 orc04`, `W1
        orc01` twice, `W1 human04`), the built classic sheets of the swamp and the dungeon
        handed over, and the graphics were switched between HD and classic several times
        in those matches. **Not said yet:** which shots were watched (Archer, Spearman,
        each catapult and the hit) and in which graphics; no forest map in this round
    - **The Ogre: Maxx444, 2026-12-06: "Keep the Raider".** Unit 7 stays drawn as the
      Raider; Warcraft I's Ogres go on being drawn as Raiders until the stand-ins are taken
      up. Lothar's sprite is the Knight's, so he is drawn as Warcraft I's Knight (his card
      picture is his own); nothing to do there by this method
    **Revised table proposed 2026-12-06, not approved yet, nothing changed (set aside):**
    - Stay as they are: Raider -> Ogre 7, Spearman -> Axethrower 9, Conjurer -> Mage 10,
      Warlock -> Death Knight 11, Cleric -> Paladin 12, Necrolyte -> Ogre-Mage 13, Wounded ->
      Peasant 2, Brigand -> Attack Peasant 16, Water Elemental -> Daemon 56 (placed on no
      level), and the four buildings (Temple, Kennel, Stormwind Keep, Blackrock Spire)
    - Move: Slime -> Dwarves 14, Spider -> Sappers 15, Scorpion -> Attack Peon 17, Warcraft
      I's Ogre -> Cho'gall 49 (off the Raider's number, so it gets its own numbers), Fire
      Elemental -> Uther 52 (off the Daemon's number), Medivh -> Gul'dan 51 (off the free
      number 24), Griselda and Garona -> Critter 57 (they do no damage in Warcraft I)
    - That uses every spare close fighter (14, 15, 17, 49, 52) and keeps off the free numbers
    - To be tried in the game: whether a computer's Dwarves and Sappers hit or blow up, and
      whether a level ends when the Critter that is Griselda is dead (fallback: Peon 3)
    - Still sharing a look after it: Cleric and Lothar (the Knight's), Necrolyte and the
      Ogre (the Raider's), Medivh (the Warlock's), Wounded and Brigand (the Peasant's),
      Scorpion (the Peon's), Fire Elemental (the Knight's)
    - The true counterparts: 8 are done and seen (Footman, Grunt, Peasant, Peon, both
      Catapults, Knight, Archer); left are Lothar (card picture done, look shared), Ogre
      (above), the two Skeletons (art: the sheet-size puzzle), the Daemon (flies in Warcraft
      II; its walking script has a code not decoded), and 15 buildings (art not built)

**F. The plugin (decided by Maxx444, 2026-11-29)**

Maxx444: use a plugin for the workarounds needed before Beau answers, then change each to
what suits best. A plugin can reach more, with options, and can choose when and in which
game mode it acts. The terms it is built on:

1. **Rules first; terrain under review.** The plugin takes what has no file: requirements,
   goals, costs, speed. Pictures, sounds and terrain stay with files on disk in the test
   copy until Beau answers. Serving files through a plugin is the heavy, crash-prone part.
   For terrain alone it would also give what nothing else does (switching per map, no second
   copy of the game), so it was reviewed on 2026-11-30 and is to be built only if Beau's
   answer is a no (`docs/w1r-port-terrain-by-plugin-review.md`). Unit art stays out.
2. **Few changes, each with a switch, each undone when the match ends.** The loader's safe
   calls only read (`symbol_read`, `units_query`, `game_snapshot`). Writing to one of the
   game's tables needs the `hooks.raw` permission, which the loader shows as dangerous: it
   runs outside the crash guard and breaks when the game is patched.
3. **Warcraft I maps only, single player first**, with a setting on the loader's options
   screen. A plugin that changes rules has to be on every machine of a multiplayer game.
4. **The converter writes a small file for each map, and the plugin reads it.** The plugin
   holds no game numbers. The loader's plugin guide has no call that joins a plugin to an
   extension, so this file is how the pieces agree; a plugin can also read the current map,
   declare settings, and talk to its own copies in a lobby.
5. **Interim.** When Beau answers, each feature moves to whatever suits it best, which may be
   the loader, a conversion, an extension, or staying here.
6. **Every feature needs a look in the game** before its box is ticked.

**How the plugin is put together (agreed with Maxx444, 2026-11-30).** The idea of a base
plugin with a plugin for each kind of content (units, cards, sounds, terrain) was weighed and
not taken: the loader lets a plugin require another but gives no way for one to call another,
and every extra plugin is one more thing for a player to install, consent to and keep at a
matching version.

1. **One plugin, for rules,** with a switch for each part.
2. **Units, cards, sounds and terrain are data sets the converter writes,** each of which can
   be there or not. They are not code.
3. **The plugin's shared parts are to be kept as a small library inside the project** (knowing
   a map of the port, the file the converter writes for each map), so that splitting it later
   stays cheap. That library is not built yet.
4. **Swapping the game's files in memory is the route for art in single player** (decided by
   Maxx444, 2026-12-02). Until then it was a fallback, to be looked at again only if Beau's
   answer on a conversion was a no. His answer (2026-12-01) was neither a yes nor a no, and
   nothing from the loader is to be expected soon for single player. The swap hands the game
   Warcraft I's pictures on the player's own computer when the game opens its own; it has
   nothing to do with sending files to other players. The pictures stay data the converter
   writes (point 2); the plugin only hands them over. **The way (chosen 2026-12-03):** the
   plugin hooks the two reads the loader itself names and hooks for art, `SFileOpen` and
   `TextureFileRead`, through the loader's own hook call. **The order:** a watcher that only
   looks, then one terrain tileset on one Warcraft I map, then wider. If that way fails, the
   next to try is redirecting Windows' own file calls. Not to be built: a library of our own
   loaded beside the loader's, or a program that starts or wraps the game. The review of
   2026-11-30 is `docs/w1r-port-terrain-by-plugin-review.md`.

24. The plugin's frame: it loads, knows a Warcraft I map from any other, acts in single
    player only, has its switch on the options screen, and changes nothing yet (it logs).
    **Built 2026-11-30, NOT YET LOADED IN THE GAME** (`crates/w1r-plugin`, version 0.2.0
    since 2026-12-03; section 5a).
25. The Keep and Castle step taken away, its first rule: Warcraft II's building requirements
    lifted on a Warcraft I map, and the upgrade buttons taken off the halls by the map's own
    list of allowed units (section 2). The requirements table has to be read first.
26. A goal that ends a mission, from the goal byte and rescue count the converter reads
    (section 6).
27. **The balance module** (un-parked by Maxx444 on 2026-11-30 and folded into the plugin).
    One switch for all of it: Warcraft I's numbers by default on a Warcraft I map, Warcraft
    II's if the player chooses so. What it covers:
    - already in every map and always on today: hit points, armor, damage, range, gold and
      lumber costs, build time, what a unit shoots;
    - read from the game, applied nowhere yet: one blow in five missing, sight, walking
      speed, what each spell costs in magic, research prices and times, upgrade prices, what
      an upgrade adds (2 a level);
    - read only as raw timers: how long a summoned creature, Invisibility and Unholy Armor
      last;
    - not read yet: magic regained over time, food for each farm, gold and lumber for each
      trip, the cost of a repair.

    **Decided by Maxx444, 2026-11-30: the maps keep their numbers, and the plugin puts
    Warcraft II's back when the switch says so.** The maps then still play right without the
    plugin, and a unit placed by a map gets Warcraft I's hit points from the game itself, as
    it does today. Nothing about terrain or placed units changes: the switch touches the
    table of numbers only. (The other way, maps built with stock numbers and the plugin
    bringing all of Warcraft I's, was weighed and not taken: every number in one place, but
    the maps would need the plugin, all 187 would be rebuilt, and a placed unit's hit points
    would hang on the plugin acting before the game places it.) What follows from it:
    - on a Warcraft I map with the switch at its default, the plugin leaves the map's
      numbers alone and adds only what a map cannot carry;
    - switched to Warcraft II's, it puts the game's own numbers back, which it reads from
      the game's stock unit data. To get placed units' hit points right in that case it
      must act while the map loads; whether the loader's "match start" comes early enough
      is not checked. The plugin's frame logs what is needed to tell (section 5a).
28. (Now part of item 27: walking speed, and one blow in five missing.)
29. The card picture of a new unit in a free number (not looked at).
30. Terrain handed to the game by the plugin: reviewed 2026-11-30
    (`docs/w1r-port-terrain-by-plugin-review.md`), **started 2026-12-02** (point 4 above).
    First step, a watcher of the game's file reads that only looks: **built 2026-12-03, NOT
    YET LOADED IN THE GAME** (section 5a). Next, once its list has been read: one terrain
    tileset on one Warcraft I map.

What the decision changes, item by item:

| What | Before | With the plugin |
|---|---|---|
| The Keep and Castle step | on hold | the plugin's first rule (with the upgrade buttons taken off in the map) |
| A goal that ends a mission | on hold: triggers run only in Arcade games | by the plugin, from the goal byte the converter reads |
| Spell costs, research prices and times, upgrades | on hold | by the plugin's balance module |
| Walking speed; one blow in five missing | no place in a map | by the plugin's balance module |
| Sight | could go into a map, not carried | unchanged: a map can carry it |
| The Warcraft I balance switch | parked | **un-parked 2026-11-30:** one module of the plugin with one switch, Warcraft I's numbers by default on a Warcraft I map; the spell, research, upgrade, speed and miss-rule numbers are its content |
| How the computer plays; the attack routes | third and fourth jobs, planned as a plugin | built in plugin 0.17.0, runs in the game (2027-01-01) |
| The card picture of a new unit | on hold | possible; not looked at |
| Unit art, sounds, terrain | on hold (files on disk in a test copy meanwhile) | unchanged: not the plugin's work |
| A building's size in the game | on hold | unchanged; not looked at |
| Briefings, the campaign played in order | on hold | unchanged |
| Multiplayer | seventh job | every player needs the plugin, so single player comes first |
| Packaging | on hold | one more thing to install, and the player must allow it |

**ONHOLD** (Beau answered on 2026-12-01, neither a yes nor a no; what waited for him now
waits for the plugin's swap of the game's files in memory, list F, point 4 and item 30)

- The route by which units reach single player (section 5): the swap, terrain first.
- Terrain art without files swapped on disk (section 5): the swap's first job.
- A unit's card picture delivered by the loader (in a test copy it is done by files on disk,
  see section 5), where the carrying pictures go, and a building's size in the game
  (section 5). The art itself is items 5 and 6.
- Briefings, and the missions played in order (section 6).
- Packaging (section 7).

No longer on hold since the plugin decision: spells and upgrades, a goal that ends a mission,
and taking the Keep and Castle step away. They are list F.

**Waiting, but not on Beau**

- (Both of these go into the same plugin as list F when their turn comes.)
- How the computer plays (keeps and rebuilds its starting force), and after it the Orc attack
  routes: the third and fourth jobs, in their turn (both built in plugin 0.17.0, 2027-01-01). Two pieces of them are converter work and
  need nothing from the loader (the list of what the computer starts with, and the route file,
  written beside each map); they can be brought forward on Maxx444's word.
- (The Warcraft I balance switch is no longer parked: it is item 27 of list F.)
- Warcraft I and Warcraft II units in one match: a separate project.

## 1. Reading Warcraft I (done)

- [x] Every level file reads cleanly: 71 of 71 (by the tool, `w1r-port check`)
- [x] Tilesets, terrain files, tile tables for roads, walls, trees and rubble
- [x] Unit types 0-51 named, with hit points, armor, damage, range, cost and build time read
      from the game program
- [x] Warcraft I's damage rule read from the program
- [x] Saved games of the 1994 game (the fan levels): map, units, sides, gold and lumber
- [x] What a dead unit, a dead body and a computer side's "reminder" look like in a unit list
- [x] **The numbers come from the player's own program when the tool runs** (2026-11-29). No
      table of game numbers is typed into the code any more. `Warcraft.exe` is checked to be
      the build the addresses belong to (1.0.0.2762) and refused otherwise. By the tool: all
      60 type numbers compared equal to the typed ones before those were removed, and the 187
      maps came out byte for byte the same
- [x] Sight: each type uncovers a square 5, 7, 8, 9 or 11 map cells wide (`w1r-port units`)
- [x] Walking pace of every unit, from the unit script (ticks to cross one cell)
- [x] Equipment upgrade prices (750 and 1500 gold) and the ten research times
- [x] What every spell costs to cast, and what its routine does (2026-11-29, `w1r-port units`):
      Healing 3 magic a hit point, Far Seeing and Dark Vision 50, Invisibility and Unholy
      Armor 125, Raise Dead 70 a body, the two great summons 255, Spiders and Scorpions 60
      each, Rain of Fire and Poison Cloud 50
- [x] The six spells' research prices: 750, 1500 and 3000 gold, twice over (slots 3 to 8)
- [x] Which research slot is which (2026-11-29): the game's own command buttons name them.
      0 arrows and spears, 1 swords and axes, 2 horses and wolves, 9 shields; 3 the lesser
      summons, 4 Rain of Fire and Poison Cloud, 5 the great summons, 6 Healing and Raise
      Dead, 7 Far Seeing and Dark Vision, 8 Invisibility and Unholy Armor

## 2. Writing Warcraft II maps and tilesets

Terrain and tilesets:

- [x] A Warcraft I tileset as Warcraft II tileset files, classic and HD (by the tool; PUDForge
      draws it)
- [x] Forest in the game, HD (2026-11-25)
- [x] Forest in the game, classic graphics, with the water colours fixed (2026-11-25)
- [x] Trees can be cut and leave stumps (in the game, 2026-11-25)
- [x] Dungeon in the game, HD and classic graphics (2026-11-24, Human mission 4)
- [x] Swamp in the game, HD: ground, roads and trees right (2026-11-28, Human mission 3)
- [x] Swamp in the game, classic graphics (2026-11-28). The road tiles look like grey-green
      speckles on mud, which was first logged as a fault. It is not one: that is Warcraft I's own
      1994 road art, copied pixel for pixel (checked against the tile data; colours at most 8 of
      255 apart). 26 of the 71 levels use swamp
- [x] The sheets the game opens at every load are written to decode fast (by the tool,
      2026-11-30): HD terrain, water and HD card pictures, about half the decoding time for a
      third to a half more file size; every frame the same pixel for pixel. Asked by Maxx444
      for the shortest load. The map files are not what a load waits for (`docs/formats.md`,
      "Load times"). Rebuilt and put into the test copy
- [ ] The gain seen in the game: the loader's log times every load, so the next load of one
      of our maps shows it. Expected small, tens of milliseconds
- [ ] **DO IT NOW (13)** Rock table: a blast next to rock, in the game
- [x] Roads drawn by Warcraft I's own piece rule (decoration: Warcraft II has no road rule)
- [x] Wall runs from level files: laid by Warcraft I's own piece rule, as terrain that blocks
      (in the game 2026-11-28, Human mission 9: the walls round the Orc base stand)
- [ ] **DO IT NOW (14)** Walls that can be knocked down, dungeon doors

Maps:

- [x] A level as a `.pud` the game loads in a custom game (Human mission 1, played to victory
      2026-11-25 and again 2026-11-27)
- [x] Stock Warcraft II units stand in for Warcraft I's
- [x] Buildings placed by their stand-in's real size, men moved off a building's ground, ground
      under buildings made buildable (in the game, 2026-11-27: the Town Hall in "Lands End")
- [x] `w1r-port install` copies tilesets and maps into a test copy, never the real install
- [ ] The side the map gives you is kept when the setup screen says "Race: Random". Seen
      2026-11-28: it is not. Random made the player Orc in four games out of five, and then every
      Human unit and building in the map came out as its Orc counterpart
- [ ] **The setup screen's tileset choice** (asked by Maxx444, 2026-12-07: "I want to be able
      to put the map tileset selection to Random and display the correct corresponding w1r
      tileset. The only exclusion to this are the dungeon maps, they should be locked to
      dungeon tileset. Should this be moved to the plugin now instead of the altered
      files?"). Looked at the same day, nothing built, nothing decided:
      - The choice (Forest, Winter, Wasteland, Swamp, Random) replaces the tileset a map
        names. With altered files a Warcraft I tileset sits in one Warcraft II place
        (forest in Forest's, swamp in Swamp's, dungeon in the Wasteland's; Winter's is the
        game's own), and files cannot tell which map loads. So only the plugin can hold a
        map to a tileset. Not seen in the game: what a port map looks like under another
        choice
      - **Warcraft I's forest and swamp are not numbered alike.** Of the 283 tile numbers
        both have, 140 are the same kind of ground (the first 56 and scattered ones after);
        in the rest one has land where the other has water or a spare tile, and the forest
        has 28 numbers more (`out\w2-tileset\<name>\tile-ids.tsv`). A forest map cannot be
        drawn in swamp tiles by handing over other pictures: its ground would have to be
        translated tile by tile. Whether every piece has a counterpart is not looked at
      - The loader gives a plugin no call for this choice (`game_setting_set` writes one
        setting only, the button hotkeys). The game's own names for the choices are
        `customscenario_tileset_forest`, `_winter`, `_wasteland`, `_orcswamp`, `_random`
      - **The converter redone for it** (Maxx444, 2026-12-07: "Redo the converter and tiles
        chosen to accommodate for the different terrain's based on random selection or hand
        selection of a terrain type. Back up the current maps first. So there is a fall back
        option."). Built the same day, **not put into the Test copy, not seen in the game:**
        - **Backup first:** `out\backup\2026-12-07-before-terrain-redo\` holds the 187 maps
          and 45 fan maps, the same two folders as they lie in the Test copy (byte for byte
          the same), the built tilesets (the ones in the Test copy), and the converter's
          uncommitted changes as a patch with the commit they sit on
        - **One set of map tile numbers for forest and swamp** (`w1_formats::shared`). Every
          tile of each gets a number of its own; in the other tileset's group file the
          number leads to the megatile of its **partner**. A map uses only its own
          tileset's numbers, so it looks as before in its own and shows the partners in the
          other. Walking and building are written into the map cell by cell and the groups
          carry the same flags in both files, so a match plays the same either way. Only
          the two group files change (`forest.cv4`, `xswamp.cv4`): megatiles, mini tiles,
          palettes, tables and all picture sheets stay, because their frames go by megatile
        - **The forest's numbers are the ones it had**, the swamp's follow them (594 numbers
          in 44 groups of the 158). So the 109 forest and dungeon maps came out byte for
          byte as in the backup, the 45 fan maps (all forest) need no rebuild, and the 78
          swamp maps changed in their tile section and nowhere else
        - **Partners:** fog, walls, rubble, roads and trees by their place in the tile
          tables (the swamp has one rubble tile more, so its roads and trees sit one
          higher). Ordinary terrain by a list in the source, `forest_swamp_pairs.tsv`, 401
          pairs: shore pieces and dirt or light-mud patches by measuring where the water
          and the patch lie in each tile, plain ground by how light each quarter is against
          the tileset's usual ground, the bridges by eye (each has a five-piece bridge
          across and a three-piece one down). The forest's stone path has no counterpart
          and comes out as the swamp's puddle tiles
        - **Checked:** all 634,880 cells of the 155 forest and swamp maps are the same
          Warcraft I tile as in the backup, and what the other tileset draws for each is
          the listed partner; the two group files carry the same flags group for group; a
          tree stays a tree and a wall a wall on both sides (the game takes such a cell's
          megatile for a row of its tree or rock table). 102 tests, lint clean. By eye, in
          classic art drawn outside the game: three maps both ways
          (`out\look\terrain-both-ways\`, with the measuring scripts and both pair sheets)
        - **What this does and does not give.** With the two group files and the 78 swamp
          maps in the Test copy, a forest or swamp map follows the setup screen between
          Forest and Swamp. Still wrong until the plugin steps in: Winter (the game's own
          winter pictures, unless the built winter below is put in too) and Wasteland
          (the dungeon's pictures) on those maps, and any
          choice but Wasteland on a dungeon map. Random can land on all four. The buildings
          follow by themselves: the plugin hands over the sheets of the terrain the game
          asks for
        - **Next:** the plugin holds a dungeon map to the dungeon and answers Winter and
          Wasteland on the other maps: built as plugin 0.4.0, see "The plugin's part" below
      - **Winter** (Maxx444, 2026-12-07: "use w2r winter, and w1r forest to base it from").
        Warcraft I has no winter. **In the converter since 2026-12-07 (Maxx444: "yes build
        it"), for classic and HD graphics: `w1r-port tileset winter`. Built into
        `out\w2-tileset\winter`; in the Test copy since 2026-12-07 (see the last point), not
        seen in the game.** The forest's
        tiles keep their shapes and every pixel takes a colour of the player's own Warcraft
        II winter. Grass becomes the snow of the game's plain snow pieces, as light or dark
        as the grass was against the forest's usual grass; water the winter water; the
        light rim of a shore its ice; the trees its snowy pines; walls its winter stone.
        - **Classic** (`w1_formats::winter`): the palette file is the game's own, byte for
          byte, so the water entries are the ones the game animates. Dirt, roads, bridges
          and stones take the nearest still colour.
        - **HD** (`crates/w1r-port/src/hdwinter.rs`): the same rules in full colour on
          Warcraft I Remastered's HD forest tiles, the colours measured on the game's own
          HD winter sheet. Dirt, roads, bridges and stones stay as they are. In a tree's or
          a wall's tile a green that plain grass is not made of belongs to the tree or the
          wall (the HD walls have pale green tops, which melted into the snow at first).
          The land frames of the water sheet are painted the same way; the moving water
          under them is the game's own.
        - **Where it sits:** Winter's place, with the forest's megatiles and the forest's
          shared numbers (its group file is the forest's, byte for byte), so forest maps
          show in it as they are and swamp maps through their forest partners. The tool
          refuses to take its colours from a winter that is not the game's own (a folder
          this tool has written into): `--w2` must point at an unchanged game.
        - Checked: the classic files read back tile for tile in their winter colours; 110
          tests, lint clean. By eye, outside the game: `out\look\terrain-both-ways\winter-built\`
          (classic and HD; the HD pictures show the tiles apart, with grid lines).
        - Not done: snowy buildings (Warcraft I has none; under Winter the plugin's building
          sheets carry the forest's Warcraft I pictures), a look in the game.
          Known: a swamp map in winter shows the forest's small brown dirt corners along
          its shores, as it does in the forest
        - **In the Test copy, 2026-12-07 (Maxx444: "yes, install into the test copy only"),
          game closed:** `w1r-port install --copy <Test copy> forest swamp winter`. It put in
          the two new group files (`forest.cv4`, `xswamp.cv4`; the other forest and swamp
          files were the same already), the 14 winter files, and all maps (the 78 swamp maps
          are the ones that changed). The copy's own 14 winter files are kept under its
          `stock-backup` (checked: the same as Main's). Checked after: every installed file
          is the built one; no map in the copy holds a tile number that is not its own
          tileset's; the copy's Wasteland place still holds the dungeon; Main untouched.
          **To look at in the game:** a forest map and a swamp map, each with the setup
          screen on Forest, Swamp and Winter, in both graphics modes. Expected gaps: on
          Winter the buildings are not Warcraft I's snowy ones (there are none), and
          Wasteland on an outdoor map still shows the dungeon's pictures
      - **Wasteland on a forest or swamp map** (Maxx444, 2026-12-07, asked what it should
        show: "Made-up wasteland"). Warcraft I has no wasteland and the dungeon is kept for
        dungeon maps. **In the converter since 2026-12-07, for classic and HD graphics:
        `w1r-port tileset wasteland`; not in any game folder, not seen in the game.** It is
        the winter's work with another set of colours (`Climate::Wasteland` beside
        `Climate::Winter` in `w1_formats::winter`; `HdClimate` in `hdwinter.rs`): the
        forest's shapes, grass in the colours of Warcraft II's cracked ground, water its
        water, a shore's light rim its mud, the trees its trees, walls its stone.
        - Of the game's ground pieces only the earthy colours are taken (red well above
          blue): the wasteland's ground holds grey stones, which came out as grey speckles
          on a light patch of grass at first
        - A sample was shown before it was built in:
          `out\look\terrain-both-ways\wasteland-sample\` (four pictures, classic and HD).
          **Maxx444, 2026-12-07, on the sample: "looks good"**
        - Known: in classic graphics the forest's stone path turns orange (the nearest
          still colour); in HD the shore's mud rim is thin
      - **The plugin's part: plugin 0.4.0, built and tested outside the game on
        2026-12-07 (Maxx444: "now do the plugin part"); not installed, nothing built into
        the plugin's data folder, not seen in the game.** The terrain is handed over like
        the sheets of units, so a game folder needs no changed file.
        - **Which terrain.** By the kind of map, which the plugin reads from the map file's
          tileset section (the first kilobyte): a forest or swamp map gets Warcraft I's
          forest under Forest, its swamp under Swamp, the winter look under Winter and the
          wasteland look under Wasteland; a dungeon map gets the dungeon under all four.
          The dungeon is locked by building it once for each of the four tilesets; nothing
          is written into the game's memory
        - **The tool** (`unit-sheets`): eight terrain lots, each in a folder of its own
          beside the other built files (`terrain-outdoor-forest` ... `terrain-dungeon-swamp`),
          14 files each, closed in `built.txt` by a line `terrain`, kind of map, tileset,
          folder. The classic sheet of a tileset (its tiles, the units and that tileset's
          buildings) is part of its terrain lot now; the lots `tclassic <era>` are gone. The
          building sheets are built for all four tilesets (the winter's and the wasteland's
          buildings get the forest's Warcraft I pictures; the winter church's finished
          picture is a loop of three in the game, and all three get the one picture). A
          trial run into a scratch folder built all of it in 28 seconds, 572 MB
        - **The tool needs an unchanged game for the terrain**: it leaves a terrain out
          where the game folder's tileset is one this tool wrote (fewer than 340 megatiles)
        - **When the plugin decides.** The list of file reads shows the game asking for a
          tileset's three tables (`n?_wall.bin`, `n?_tree.bin`, `n?_rock.bin`) before the
          map begins to load, in 10 loadings of 10, and holding the map's path by then. So
          the terrain is decided when a wall table is asked for; the units as before, when
          the map begins to load. A map whose tables were asked for under another map's
          name gets the game's own terrain from the map's loading on
        - **Conditions** as for the units: the switch on, one of the port's maps, the game
          says no other machine is in the match, the lot built, and the game's 14 files of
          that tileset the size they were built from. In multiplayer nothing is handed over
        - **Open, to find out in the game:**
          - a saved game is known only when the map begins to load, after the three tables.
            From there on the game's own terrain is used, but the tables may already have
            been handed over. **If the game still holds the path of a port map when a saved
            game of another map is loaded, that saved game would get the port's three
            tables** (what a wall, a tree or a rock turns into when it goes). Not seen, not
            ruled out: to be tried with the file watcher on before 0.4.0 is used outside
            the Test copy
          - whether every loading asks for the wall table first (a restart of the same map
            that does not ask keeps the terrain it had)
        - **The Test copy cannot show it as it is**: its Forest, Swamp, Winter and Wasteland
          places hold the port's files from the `install` runs, so the plugin leaves all
          eight terrains out there (checked against the trial build: Main's files would
          take all eight, the Test copy's none). With the terrain left out the classic sheet
          is left out too, so classic graphics there would show Warcraft II's units until
          its own files are back. All 51 changed files have their original in the copy's
          `stock-backup`, the same as Main's byte for byte (checked 2026-12-07); putting
          them back is Maxx444's to say
        - **The Test copy's own terrain put back, 2026-12-07 (Maxx444: "yes").** The 51
          files copied from the copy's `stock-backup` over the port's, each checked against
          Main's after: all 56 terrain files of the four tilesets are the game's own again.
          The backup is left as it was (60 files; the portrait sheets in it were not
          touched, the copy keeps the port's). The port's 187 maps stay in the copy. The
          Test copy was not running (Main was). Against the trial build the copy now takes
          all eight terrains. **Until plugin 0.4.0 and its built files are in, the port's
          maps in the Test copy show Warcraft II's own tiles under the port's tile numbers
          (a jumble), and the classic sheets built for 0.3.3 no longer fit, so classic
          graphics show Warcraft II's units there**
        - **Built into the plugin's data folder, 2026-12-07 (Maxx444: "Yes, build"), game
          closed:** `w1r-port unit-sheets` with no options, from Main. 24 lots: 15 of units
          and buildings, the 8 terrains, the card pictures; 607 MB in all. Checked after as
          the plugin checks: all 24 lots fit Main's files and the Test copy's. Left behind
          from 0.3.3 and named by nothing now: six classic sheet files in the folder's top
          (7.9 MB), harmless. **The installed plugin is still 0.3.3**, which does not know
          a `terrain` line: it hands over the units as before, no terrain, and it leaves
          the card pictures out (it takes the terrains' files for part of that lot). 0.4.0
          is the next step
        - **Plugin 0.4.0 installed, 2026-12-07 (Maxx444: "yes, install to test copy"), game
          closed, not seen in the game.** The program file, description and README are in
          the loader's plugin folder, each the same as built; version and the file's sha256
          are set in the loader's `state.json` (nothing else in it changed; the old one is
          kept beside it). The loader's `verify` says ok and `list` says `w1r-port 0.4.0 ...
          disabled`. The plugin folder is one for both games; the plugin's switch in the
          loader's list was off (Main was the game in use) and was left off, so Main does
          not load it. The switcher turns it on when the Test copy is switched to, which
          is Maxx444's to run
        - **To look at in the Test copy:** a forest map (`W1 human01`), a swamp map
          (`W1 orc01`) and a dungeon map, each with the setup screen on Forest, Winter,
          Wasteland and Swamp, in HD and classic (F5); buildings under Winter and
          Wasteland; a restart of a map; then one of Warcraft II's own maps, to see it is
          left alone. With "Watch File Reads" on: load a saved game of one of Warcraft
          II's own maps right after a port map (the open point above)
        - **Seen in the game, 2026-12-09, Maxx444 (three screenshots, Test copy, single
          player, HD):** "map default looks good for this match" (`W1 human03`, a swamp
          map: Warcraft I's swamp, units and buildings of both sides), and "the human 04 on
          orc swap glitched (3rd picture) for the units": on the dungeon map `W1 human04`
          the dungeon is drawn, the units are pieces of other pictures in both colours.
          From the plugin's logs of the two launches (`2026-12-09_07-32.log`,
          `2026-12-09_07-55.log`) and the loader's log:
          - The terrain was handed over as meant in all 15 loadings: `W1 human04` got
            the dungeon under Wasteland (its own setting), Forest, Winter and Swamp
          - **The glitch is not about the tileset.** From the fourth loading of a launch
            on, the game did not take the built big sheet of units of one side or both
            (`units_human_common_sprites.png`, `units_orc_common_sprites.png`: "1 not
            taken", 11 times in 8 loadings) and got its own picture, while the sheet's
            description and masks were the built ones: Warcraft I's frames cut out of
            Warcraft II's picture. The Swamp loading was the fourth of its launch
          - **Why not taken: no room in memory.** At the starts of the matches of the first
            launch 1387, 2016, 2449, 2412 MB were taken (0.3.2 on 2026-12-06: 949, 1394,
            1396). What fills it is the loader's two sheets read ahead of time: its list
            `w2r\cache\load-order.txt` holds the slowest pictures of the last loading
            under the names they were asked by, and the two on top are read ahead. The
            launch before 07:32 ran with the plugin off, so the list named both sheets by
            the link (`W2R-in-use`); the plugin asks by the folder's real name
            (`W2R-test-copy`), so it never took those copies, about 490 MB a loading
            stayed, and a copy read ahead is itself among the slowest, so the name stays
            in the list. When the built sheet failed, the game's own came from the
            link-named copy. The list now holds one sheet under each name
          - A game started from its own folder has one name only and does not get into
            this; the wrong pictures on a refused sheet would show there too if memory ran
            short for another reason
          - The plugin's report line is cut off before its counts (the list of lots is
            too long for a log line), so "taken first and freed" cannot be read for these
            loadings
          - Two loadings of the second launch stalled 11 and 21 s (the loader's watchdog,
            `hang-1796824691.dmp`), with 2.5 GB taken
          - Maxx444, 2026-12-09: "Build 0.4.1"; then, before any code was changed: "There
            was an update to modloader, check it out and its SDK. Does this change
            anything?"
          - **The loader's update, looked at 2026-12-09.** The launches above already ran
            the new one (the loader's log: host 2.231.2; 2.228.0 the day before; the good
            three loadings of 2026-12-06 were on an older one). What is new, from its
            release notes (app 2.6.0 to 2.10.1):
            - **Cosmetic packs** (`.w2cp`, kept in `w2r\cosmetics`): the loader itself now
              hands the game other files in place of its own, for sounds, sheets of
              units, and since 2.10.0 the ground (HD sheet, classic sheet, minimap
              colours). A pack is on for every map; nothing in the notes lets one be on
              for some maps only, so it does not replace the plugin's deciding by map.
              On a port map the plugin's files win: the Winter loading of `W1 human04`
              at 07:41 ran with the Glacier pack installed, the loader's log names the
              pack's ground, and the ground the game got was the port's dungeon
              (3924 x 4142; the pack's is 3924 x 4360)
            - The loader still reads two slow pictures ahead ("starting 2 slow images
              early") from the same list, so the cause above is unchanged. With a pack
              a sheet read ahead may be known by a third name, the pack file's
            - "Enhanced Gameplay In Single Player", a switch for the loader's gameplay
              add-ons against the computer; the plugin changes no rule, not looked into
            - The plugin as built (interface 1.4.0, its four hooks) loads on 2.231.2
          - **The SDK** (`hastinbe/w2r-sdk`, `fc3f64d` of 2026-12-07, interface 1.7.0):
            one addition since the commit last looked at, `extension_active` and the
            event `W2R_EVT_EXTENSIONS`: a plugin can ask whether a map extension is in
            force for the match, the same answer on every machine. That is what the
            multiplayer rule of 2026-12-05 needs (art on and off with the Arcade
            extension). Nothing in it about pictures, memory or handing files over
          - Maxx444, 2026-12-09, on what 0.4.1 is to hold: "Memory fix only" (the
            extension call is a later version of its own)
        - **Plugin 0.4.1, built 2026-12-09; installed the same day (Maxx444: "Yes,
          install"), game closed; not seen in the game.** The program file (352,256 bytes,
          sha256 `7d5cc6df...a70426`), description and README are in the loader's plugin
          folder, each the same as built; version and sha256 are set in the loader's
          `state.json` (nothing else in it changed, same length; the old one is kept
          beside it as `state.json.20261209-143046.bak`). The loader's `verify` says ok
          and `list` says `w1r-port 0.4.1 ... enabled`; the link points at the Test copy.
          The 0.4.0 files are kept in `out\plugin\rollback-0.4.0`. The loader's list
          still names one big sheet by the link and one by the real name, which is the
          case the change is for. Three
          changes, all in the plugin; the tool and the built files are as they were:
          - **Both names** (`reads.rs`): where the game was started through a link, the
            game's own picture is taken and freed under the folder's real name and under
            the link's before a built one is loaded, so a sheet the loader read ahead
            under either name does not stay. One of the two is then always loaded for
            nothing: time (reckoned at about a second a loading), no room. A game
            started from its own folder has one name; nothing changes for it
          - **A lot kept in step** (`swap.rs`, `Turns`): each file knows its lot, and a
            description (`.json`) the picture it describes. A lot's pictures are loaded
            one after another, the lot's other files waiting for the one being loaded
            (30 s at the most, then they go on). Once the game has not taken a picture,
            whatever is asked for of that lot afterwards is the game's own, and a
            description follows its own picture. So a lot that fails shows Warcraft II's
            pictures whole for that map. What was handed over before the failing picture
            stays (a terrain's tables, asked for before its pictures)
          - **The report**: a match's line begins with its counts ("handed over: N files;
            NOT taken by the game ...: N (the lots); N more of the same lots left as the
            game's own; N of the game's own pictures were taken first and freed"), then
            what was decided. What was decided for a map names the number of lots and
            no longer every lot; the line at loading names files, lots, terrain and what
            is left out first, the list of lots last. The loader's log gets a short
            warning that names the lots and says to close the game and start it again
          - Checked: 120 tests (4 new in the plugin: a description tied to its lot's
            picture, the rest of a lot after a picture not taken, a description after
            its own picture, the waiting and its end on two threads), the plugin's 60
            also as a 32-bit program; lint clean. The hooks themselves cannot be run
            outside the game, so the freeing under both names is not tested
          - Open: a sheet read ahead under a cosmetic pack's file name (expected to be
            taken through the game's own name, not tried); the saved-game point above
          - To look at once installed: four or more loadings in one launch, changing
            the tileset; the plugin's log should say "taken first and freed" for every
            loading, memory at the starts of the matches should stay level, and no
            "NOT taken"
          - **Seen in the game, 2026-12-09, Maxx444 ("played 4 maps, check the log"), read
            from the plugin's log of that launch (`2026-12-09_08-32.log`, loader 2.231.2,
            the Test copy through the link):** 22 loadings in one launch, six maps
            (`W1 orc04`, `W1 orc03`, `W1 one_d02`, `W1 one_d04`, `W1 two_d02 start 2`,
            `W1 human07`), all four tilesets asked for. In every one of them 53 files
            were handed over (74 in the first), "32 of the game's own pictures were
            taken first and freed" (16 pictures under both names), nothing "NOT taken",
            nothing left as the game's own, and no "not taken" in the list of file
            reads. Memory at the starts of the 22 matches: 907 to 1327 MB taken, no
            climb (the first 977, the last 1327, the 16th 907); with 0.4.0 it was 2449 MB
            by the third. No warning of the plugin's about pictures in the loader's log,
            no stall. The loader's list still named one big sheet by each name the
            whole time. A loading takes 2.9 s from the map's beginning to the start of
            the match, against 1.6 to 1.7 s with 0.4.0: 1.2 to 1.3 s for the second name
            and for a lot's pictures loading one after another. How the maps looked on
            the screen: not said yet by Maxx444
          - Not shown by this: the rule for a picture the game does not take (it never
            came to that), and a cosmetic pack beside it (none was installed)
          - The made-up winter and wasteland were each handed over at least once in that launch
            (the list of file reads: the HD ground 3924x3924 under Winter's and under
            Wasteland's name, the outdoor lots' size; the other six loadings under
            those two names were dungeon maps, 3924x4142). Not looked over in the game
          - Maxx444, 2026-12-09: "Yes, commit it and push with notes on the 2 new/altered
            tilesets": the notes are the README's "Winter and Wasteland: two tilesets
            Warcraft I never had" (and the README no longer says the plugin is not in
            the repository, which it has been since 2026-12-06)
          - [x] **The minimap in a match is right** (Maxx444, 2026-12-12: "all map tilesets
            matched the minimap to the ground inside the played match"). The picture on
            the setup screens is wrong, see the 0.4.2 points below. The finer points of
            the list (dots, felled trees, a restart) were not reported one by one.
            It was asked for by Maxx444, 2026-12-09 ("double check the
            minimap display to see if it looks right. I missed checking that"). Until
            then nobody had looked at it in a game with the plugin's terrain; no log says how it
            looks. Its colours come from a tileset's `<name>_mapColors.bin`, one of the
            fourteen files of a terrain lot, built from that lot's own tiles. To look at:
            - a forest map, a swamp map and a dungeon map, each under Forest, Winter,
              Wasteland and Swamp: does the minimap show the ground the big view shows
              (snow under Winter, cracked ground under Wasteland, the dungeon's floor
              under all four on a dungeon map), with water, trees, walls and roads told
              apart
            - in HD and in classic graphics (F5)
            - units and buildings as dots in their players' colours; a tree cut down
              or a wall broken shows on it
            - after a restart of the map, and after changing the tileset between two
              loadings in one launch
            - one of Warcraft II's own maps afterwards: its minimap is the game's own
              again
            - the map's small picture on the setup screen, if it shows one: it is
              drawn before the plugin has decided the terrain, so it may show the
              game's own colours or the last map's
        - **The game's build 1.0.2.3110 (in the Test copy since 2026-12-09; Main is still
          1.0.2.2818). Maxx444, 2026-12-10: "Update for the new game version". Plugin
          0.4.2, built 2026-12-10, installed and switched on 2026-12-12 (Maxx444: yes), game
          closed; seen in the game the same day (last points below).**
          - What the update did to the port: the loader (host 2.239.0) knows the new build
            (`build-guard: PASSED (208/208)`), and loads a plugin only for the builds its
            `plugin.json` names, so 0.4.1 would be refused with `E_BUILD` (four other
            plugins were, on 2026-12-10). The port's plugin was not tried: it stands as
            disabled in the loader's list (who switched it off is not known)
          - The plugin's own place in the game's program, the loading of a picture
            (`StbiLoad`), moved from `0x107D70` to `0x1081C0`. Found by comparing the two
            program files (the first 96 bytes of the routine, the places it calls left
            out, match once in the new file), and the loader's own log of 2026-12-10
            names the same place (`hooked StbiLoad @ 0x00f081c0`, the game at
            `0x00e00000`). The whole routine was not compared end to end
          - The four places of the looks' tables did not move: 20 uses of them in the old
            program were found again in the new one, each with the same place; the data
            part of the program has the same size
          - The game's data: 85 files were written again by the update, 74 of them the
            same byte for byte as the old build's. The 11 that changed are the text
            files (`Strings\*.json`). No art, no table of a tileset. So nothing has to be
            built again, and the built files are still handed over
          - **0.4.2**: `plugin.json` names both builds; the picture load is hooked at
            either place and the log says which build it took it for; anywhere else it
            is left alone as before. The plugin's README has a new part, "A new build of
            the game", on what to check at the next update
          - Checked: 120 tests, the plugin's 60 also as a 32-bit program, lint clean (the
            manifest's test now asks for both builds and for the two places)
          - Not the port's to mend, seen in the loader's log: `basic-plugin`,
            `w2r-build-logger`, `w2r-youtalk2much` and `w2r-custom-scenario-plus` are
            refused with `E_BUILD` on the new build
          - Installed 2026-12-12: program file, description and README the same as built
            (sha256 `f966c873...107443`); version and sha256 set in the loader's
            `state.json` (the old one kept beside it as `state.json.20261212-110806.bak`);
            switched on with the loader's own command; its `verify` says ok. The 0.4.1
            files are in `out/plugin/rollback-0.4.1`. One plugin folder and one switch
            serve both games
          - To look at now: the plugin's log should say "StbiLoad hooked,
            0x1081C0 into the game's program (game build 1.0.2.3110)", and a port map
            should show Warcraft I's units and terrain as before
          - **Seen in the game 2026-12-12 (Maxx444's check, and the log
            `2026-12-12_05-22.log`, loader 2.240.0):** the loader's build guard passed
            (208 of 208), all four hooks are in, `StbiLoad` at `0x1081C0`. 12 loadings:
            `W1 human04` twice, `W1 human01` four times, `W1 human03` once, and
            `Dark Peninsula BNE` five times. Maxx444: `human01` and `human03` "both looked
            good in each f5 setting"; the dungeon's minimap is right in HD and classic;
            Warcraft II's own map looks normal. The port's maps were handed over as meant
          - **Still missing, Maxx444 on `human04`:** "we don't have Ogres, Clerics or
            wounded in the port yet" (they are stand-ins)
          - [ ] **The map picture before a match is wrong** (Maxx444: in the map selection
            of Custom Scenario and of multiplayer, and in the match's lobby). The
            loader's log says `preview: tileset ... loaded` at those moments, and the
            game did not ask for a tileset's colours through the plugin's hooks then, so
            it looks as if the loader draws it from the game's own tileset, where the
            port's tile numbers mean other ground. Not traced yet
          - [x] **Memory filled on Warcraft II's own maps (mended in 0.4.3), in the link setup only as
            far as is known.** Memory at the match starts: 1003 to 1180 MB on the port's
            maps, then 1535, 2147, 2376, 2467, 2772 MB over the five loadings of the
            stock map, and it did not go down again (2567, 2641, 2779 MB on `human01`
            after). Loadings then took about 11 s instead of 3. Likely cause: 0.4.1 takes
            the game's own picture under both names only where it hands a built one over;
            on a stock map it asks by the real name only, and the two sheets at the top
            of the loader's list stand there by the link's name
            - **0.4.3, built and installed 2026-12-12 (Maxx444: yes), seen working 2026-12-14**: for the two big sheets the copy
              under the link's name is taken and freed first on such maps too, and the
              match's report counts it. Checked: 122 tests, the plugin's 62 also as a
              32-bit program, lint clean. The tests do not run the game's hook, so it is
              not proven: the loader's log shows two sheets started early at every
              loading, but has no list of pictures for a stock map's loading, and the
              climb was not an even 490 MB each time
            - To look at: one stock map loaded five times in one launch, through the
              link. Good is: the memory at the match starts stays level, and the report
              says "2 of the game's own big sheets were also taken"
            - **Passed** (Maxx444's sitting, log `2026-12-14_06-07.log`): 24 loadings in one
              launch, 19 of them `Dark Peninsula BNE`. Its matches began at 935 to 1297 MB
              with no climb, loaded in about 1.4 s, and the 2 spare sheets were freed every
              time; nothing of the port's was refused
            - To keep an eye on: the largest free piece went up and down, 1485 MB at most
              and 464 MB at the end, and the last two port maps took 4.4 and 5.2 s instead
              of 3. Not new in 0.4.3: in the sitting of 2026-12-12 it fell from 1606 to
              265 MB. Still enough for the big sheets (about 245 MB each)
          - **0.5.0, built 2026-12-14, installed 2026-12-16 (Maxx444: yes), tried 2026-12-20 and 2026-12-29: the first step of the mission end,
            logging only** (`mission_log.rs`). Counts who asks `PlayerHasAssets` and notes
            each change of `PlayerMatchResult`, on the port's maps in single player; switch
            on the plugin's card, off by default; the hook passes every call on unchanged
            - Installed with the game closed: sha256 `aa452ea4...e6628` set in the loader's
              `state.json` (the old one kept as `state.json.20261216-073812.before-0.5.0.bak`),
              0.4.3 in `out/plugin/rollback-0.4.3`; the loader's `verify` says ok. It stands
              switched off in the loader's list, as it was before
            - Also mended: a damaged map file could have kept the reading of its tileset
              going for ever in the 32-bit game (`MapKind::of_map`)
            - To look at: one port map won and one lost by the game's own rule, with the
              switch and Debug Log on before the map is loaded. The observer plugin hooks
              the same routine, so it is best off for this test: the places in the list
              could otherwise be its own
            - **Read 2026-12-29, one Victory (`human01`) and two Defeats (`human01`, `orc01`)
              in Custom Scenario: neither signal shows the end of a single-player match.**
              `PlayerHasAssets` was not called once (662.9, 429.7 and 414.4 s), and
              `PlayerMatchResult` stayed 0 for all eight players, also with the Defeat box up
            - Why, read in the 3117 program (places from where it is loaded; not yet watched in
              a running game): `CheckMatchEnd` (`0xF4D70`), which asks `PlayerHasAssets` and
              writes the results, is only chosen when the byte at `0x522F5B` is set, which
              fits a networked match. Otherwise the game picks a check by the map's goal
              number (`0x5191C4`) and keeps it as a pointer at `0x53766C`. Those checks share
              `0xF46E0`, which counts units itself, and end the match by putting the lose
              step (`0xF4500`) or the win step (`0xF4540`) in that pointer
            - The game runs the chosen check every 50 steps of the match, so the win or lose
              step stands in the pointer for a while before it is run
          - **0.5.1, built and installed 2026-12-29 (Maxx444: yes), seen working the same day: logs that
            pointer and the goal number**, each change with its time, under the same switch.
            Changes nothing. It first looks for four of the game's own instructions that use
            those places, and leaves them alone where they are not found (2818)
            - Installed with the game closed: sha256 `c242b44c...904eba` in the loader's
              `state.json` (the old one kept as `state.json.20261229-035445.before-0.5.1.bak`),
              0.5.0 in `out/plugin/rollback-0.5.0`. The loader's command-line tool (2.11.0)
              cannot read the whole `state.json` any more, nor the one from before: it does
              not know the permission `game.sim`, which `w2r-triggers` has. The port's
              plugin alone, in a folder of its own, passes its `verify`
            - **The switcher turns Triggers off for the Test copy** (Maxx444, 2026-12-29:
              "put this in the switcher"; `tools\battlenet-switch.ps1`, not committed), so
              that only the game ends a match there. Main's own on/off is kept in
              `AppData\Local\W2R-switch\triggers-main.txt` (set to on by hand the first
              time) and put back by a switch to Main; `-To status` shows both. Where the
              loader's command-line tool refuses with `bad_capability`, the switcher now
              writes the plugin's on/off into `state.json` itself, a copy kept, the game
              closed: without that it could not switch the port's plugin or Smarter AI
              either. Tried on made-up folders, both ways; not yet run for real
            - To look at: one short win and one short loss on a port map in single player.
              Good is: "the WIN step" and "the LOSE step" at the end of each
            - **Confirmed 2026-12-29** (log `2026-12-29_04-05.log`): `orc04` lost, the
              pointer went from `0xF4820` to the LOSE step at 94.9 s; `orc02` won, to the
              WIN step at 911.1 s; the game's Defeat and Victory boxes followed. Nothing else
              changed the pointer. The goal number is 256 on both, which is what the game
              gives every custom map, so it says nothing of the level's own goal
            - Triggers was still loaded in that launch (off from the next one on)
          - [ ] **0.6.0, Warcraft I's goals: built and installed 2026-12-29 (Maxx444: yes)**
            (Maxx444 chose to go straight to a version that ends the match). What each goal
            asks was read in Warcraft I Remastered's program; the rules are in the plugin's
            README, "Warcraft I's goals". `goals.rs` puts a check of its own in the pointer's
            place at the start of a match and ends it with the game's own win or lose step
            - Checked without the game: the seven more places in the game's program are found in
              builds 3117 and 3110 and not in 2818; of the 187 maps 82 have a goal the plugin
              judges, the other 105 are maps for two players; the units in each map's own file
              are where its `.w1r` says; tests and lint pass, 64-bit and 32-bit
            - Kept in `out/plugin/built-0.6.0`, sha256 `ba586b41...b9f22e`
            - Not covered: saved games, maps for two players and fan levels keep the game's own
              rules
            - The 187 `.w1r` files are beside the maps on the test copy; the maps there are
              the same as a fresh run of the converter makes
            - **Seen in the game 2026-12-29**: `human01` won at 491.4 s and `orc01` at 426.5 s, both
              by building, with the enemy still alive. `orc04` was **not** judged: 30 of 50 units
              found in their places, so its victory and its defeat were Warcraft II's
            - Still to look at: Orc 6 with one building left, Human 4 with Lothar at the exit, Orc 8
              and a dungeon
          - [ ] **0.6.1: orc04, and the Objectives box. Built and installed 2026-12-29 (Maxx444: yes), seen in the game the same day**
            - Why `orc04` was not judged: when the game loads a map it turns every unit into its
              owner's race. The human side's 19 Ogres become Knights and Griselda a Footman, the
              20 that were missing. `one_d01`, `one_d03` and `one_d07` would have failed the same
              way; `one_d04`, `one_d05`, `one_d06` and `orc08` have such units too, but few enough.
              0.6.1 takes a unit for the one on the map in either race's shape
            - On `orc01` 1 of 19 was missing for another reason, not known; 0.6.1 logs which
            - The Objectives box says the level's own goal in the port's words, in place of
              "Destroy your enemies"; for that two routines of the game's are hooked
            - `orc04` by Warcraft I's rules asks for all 17 Slimes too, they are units of player 1
            - Checked without the game: tests and lint pass; the drawing code is found in all
              three game builds; all 82 maps with a goal pass with the race change applied.
              Kept in `out/plugin/built-0.6.1`, sha256 `b1a9c4b5...be7dff`
            - **Seen 2026-12-29**: defeats by Warcraft I's rules on `orc01`, `orc04` (judged: 49 of 50
              units found), `human04` and `human01`; the Objectives box said the right goal on each
              (Maxx444). Missing at the start: a gold mine on `orc01`, one Ogre on `orc04`
          - [ ] **0.7.0: the order of the campaigns and the completion tree. Built 2026-12-30, not
            installed.** On the plugin's card: each side's twelve missions as won, next or later,
            with wins and losses, and "Reset campaign progress", which asks first. Counts only what
            the plugin judged. Kept in `campaign.txt` in the plugin's data folder; a reset puts the
            old file aside. Not in it: starting a mission from the plugin, briefings, cutscenes
            - Tests and lint pass. Kept in `out/plugin/built-0.7.0`, sha256 `2ffec071...4ce81f`
          - [ ] **0.8.0: the briefings. Built 2026-12-30, not installed; has 0.7.0 in it.** Name, story
            and goals of a mission, read at run time from the player's own Warcraft I, in the
            game's language. Over the map at the start (Alt+B shuts and opens it; gone after a
            minute; not put up where the loader gives no key; the game is not paused), and on the plugin's card for the next mission. No text
            of the game's is in the plugin, its logs or this repository
            - All 24 briefings read and fit in all 11 languages (test on the installed games, with
              letter widths assumed). To be seen in the game: the letters' real size, the keys, the
              language, and whether the panel is in the way
            - Tests and lint pass. Kept in `out/plugin/built-0.8.0`, sha256 `a48d6a98...5e51b70`
            - Not in it: speech, the picture behind, pages after a mission, starting a mission
          - [ ] **0.9.0: the campaign lock, as Warcraft II's own campaigns have it (asked for by
            Maxx444, 2026-12-30). Built and installed 2026-12-30 (Maxx444: yes), not seen in the game yet; has
            0.7.0 and 0.8.0 in it.** A count
            of missions won for each side: the next is open, later ones are locked. A match on a
            locked mission does not count, and a note over the map says what to win first
            - Not a full lock: the maps still start from the list of custom scenarios. The game's
              own lock would need the missions in its expansion campaigns' places; not decided
            - Warcraft II's own campaigns and its progress file are not touched
            - Tests and lint pass. Kept in `out/plugin/built-0.9.0`, sha256 `b18e222b...f0472812`
          - [ ] **0.10.0: Warcraft I's loading picture on the port's maps, unless another plugin or a
            changed file has another there (asked for by Maxx444, 2026-12-30). Built and installed
            2026-12-30 (Maxx444: yes), not seen in the game yet.** Read from the player's own Warcraft I at run time; no file is changed
            - The picture the game would show is compared with Warcraft II's own, pixel for pixel,
              before it is replaced. The known one is that of Main and the test copy (1.0.2.3117)
            - Tests and lint pass. Kept in `out/plugin/built-0.10.0`, sha256 `18bb319c...f2031a45`
          - [ ] **0.11.0: Main Menu > Campaign asks for Warcraft I or Warcraft II (asked for by Maxx444,
            2026-12-30). Built 2026-12-30, installed the same day as part of 0.12.0.** Warcraft II: the game's own screen, untouched.
            Warcraft I: the side, its missions with the lock, the briefing, Start. No use of the
            expansion campaigns' places or of `GlobalSave.json`
            - How: hooks on `BeginNamedWindow` and `DrawMenuButton`; a mission starts through the game's
              own custom scenario screen and its Start routine (0x1294F0 in 3110 and 3117, 0x1290B0 in
              2818, checked before use)
            - To be seen in the game: all of it. The sizes, the text's colour on the parchment, the
              start, and that Warcraft II's campaigns still work
            - Not in it: the drawings and a Warcraft I logo; going back to the missions after a match
            - Tests and lint pass. Kept in `out/plugin/built-0.11.0`, sha256 `ce6f9b8a...318abbe8`
          - [ ] **0.12.0: an objective turns green when it is fulfilled (asked for by Maxx444, 2026-12-30).
            Built and installed 2026-12-30 (Maxx444: yes), not seen in the game yet.** It holds 0.11.0 as well. The lines are those of 0.6.1, in
            the same place; each is judged by its own part of the rule that ends the match
            - The loader's green is for Warcraft II's own missions only, so the plugin colours its own lines
            - A line goes back to white if what it asked for is lost again (a farm burns down)
            - All lines green is the same as won, so a level with one objective shows its green only just
              before the Victory screen. Best seen on `human01` and `orc01` (six farms, a barracks)
            - To be seen in the game: the green itself, whose shade was taken from a picture
            - Tests and lint pass. Kept in `out/plugin/built-0.12.0`, sha256 `9341c688...4bad33b6`
          - [ ] **0.13.0: Warcraft I's pictures in the menu, its sounds, names and spoken briefings (asked for by
            Maxx444, 2026-12-30). Built and installed 2026-12-30 (Maxx444: yes), not seen in the game yet.**
            - Menu: ground, buttons, logos, emblems, lands and war rooms, read from Warcraft I's own files by
              a thread of the plugin's; about 3 seconds in all, begun at the main menu. Drawn with the game's
              own picture routine (0x1AF6A0 in 3110 and 3117, 0x1AEEE0 in 2818, checked before use), and the
              buttons by giving the game's button style other pictures while the port's screens are drawn
            - Sounds: given over when the game opens a file, on the port's maps in single player. The four
              axe sounds are **chopping**: they are the same recordings as Warcraft II's `tree1`-`tree4`
              (0.98 alike), so nothing is left to choose there, and the Troll's throw keeps its own. Most weapon and
              building sounds are the same recordings in both games; what differs is above all the voices.
              Sounds opened in the middle of a match are opened again in the next (file lists of 2026-12-29)
            - Names: 134 of the game's texts. The log lists those a match asks for
            - Speech: played by Windows, so the game's volumes do not count for it
            - Each has a box on the plugin's card
            - To be seen in the game: all of it, above all the menu (sizes, colours), whether the game plays
              Warcraft I's sounds (8 bit, 11025 a second; four of its own are in that form), whether a hotkey is still
              marked in a renamed button, and how full the memory is at a loading (about 45 MB of textures more)
            - Not in it: Warcraft I's music (OGG)
            - Tests and lint pass. Kept in `out/plugin/built-0.13.0`, sha256 `2dff8989...09c4360e`
          - [ ] **0.14.0: the menu screens look and act as Warcraft I's own (asked for by Maxx444 with four
            pictures, 2026-12-31). Built and installed 2026-12-31 (Maxx444: yes). Opened in the game the same day; Human 1 started from it.**
            - What the mouse is on lights up: buttons with gold words, the sides' emblems, and on the first
              screen the two games' names (darkened otherwise; Warcraft I has no such picture). An emblem or a name
              also lights up with its button, and can be pressed
            - Missions: the framed list with ten rows and a bar, and beside it the land and the objectives of
              the one picked. Start Game leads to the briefing. Places measured on Maxx444's pictures
            - How: each is one of the game's own buttons with other pictures in its style, and the game notes at
              0x2098 of its drawing context whether the mouse is on the button drawn last. Checked in the programs
              of 3117, 3110 and 2818
            - To be seen in the game: the lighting up, presses on emblems and names, the bar and the wheel, the
              frames' seams, and locked missions
            - Dragging the bar's thumb came with 0.14.1
            - Tests and lint pass. Kept in `out/plugin/built-0.14.0`, sha256 `18be1af9...c8d144fd`
          - [ ] **0.14.1: the objectives in the list of missions, and dragging the bar (asked for by Maxx444,
            2026-12-31). Built and installed 2026-12-31 (Maxx444: yes), not seen in the game yet.**
            - The goals were not shown: the game leaves out a line that does not fit into its place whole, a line
              is 81 high, and each goal had 75. So too on the briefing's screen, where a long story could also
              lose its last lines. All have room now, for the longest text in each of Warcraft I's languages
            - The bar's thumb can be dragged. The list moves a row at a time, the thumb with the mouse
            - Tests and lint pass. Kept in `out/plugin/built-0.14.1`, sha256 `f7820580...f0e944e4`
          - [ ] **0.15.0: a button on the plugin's card that brings in the progress of Warcraft I Remastered (Maxx444
            chose the button over doing it at each start, 2026-12-31). Built, installed as part of 0.16.0, not seen in the game yet.**
            - That game keeps a count of missions done for each side in `GlobalSave.json`. It is only read. The
              import only adds victories, and keeps the port's file from before as `campaign-before-import.txt`
            - Tests and lint pass. Kept in `out/plugin/built-0.15.0`, sha256 `539e55e3...0eea4b44`
          - [ ] **0.16.0: only missions started from Main Menu > Campaign count, and a mission map started
            from Custom Scenario is always played as the mission (Maxx444, 2026-12-31). Has 0.15.0 in it. Built and installed 2026-12-31 (Maxx444: yes), not seen in the game yet.**
            - Why: Human 2, played 20 minutes on 2026-12-31 from Custom Scenario, ran as an ordinary game on that map:
              the person was player 1 and not 0, a hall had 1200 hit points and not 2500, the map's goal was 0.
              Not known: whether another choice was made on that screen, or the port's menu left one behind
            - How: a third hook, on `TransitionGameState`. When the player presses Start there on one of the 24
              mission maps, the screen's choices are set to "as the map has it", as the port's menu does.
              So its goals, its units' values and its computer players are the map's
            - Such a match changes no progress, and the briefing over the map says so. A mission begun
              again in the match is meant to count still, if it came from the port's menu; to be seen in the game
            - To play such a map as an ordinary match, "Warcraft I Rules" has to be off
            - Not in it: Warcraft I's own orders for the computer in each mission. The maps only say whether
              a side attacks or defends (third and fourth jobs)
            - The reset's question begins with "Are you sure?" (Maxx444 likes its two answers)
            - Tests and lint pass. Kept in `out/plugin/built-0.16.0`, sha256 `f0b5deed...51bd0a9c`
          - [ ] **0.17.0: Warcraft I's computer player, in the campaign and in Custom Scenario (Maxx444, 2026-12-31:
            "Research as needed and build it"). Built and installed 2027-01-01 (Maxx444: yes); played the same day on Human 2 and Human 3, no faults in the logs.**
            - Human 3: from about 1 to 7 minutes the computer trained nobody and sent nobody. It was at its food
              limit: 4 farms and a hall feed 17, it had 13 fighters and 4 workers. Warcraft I has the same limit for
              its computer (`004EC890`), so nothing is changed. It trained again as soon as its men fell
            - The computer's sides train, work, put back what was lost and attack by each mission's own table
              and routes. What Warcraft I does: `docs/w1r-port-computer-player.md`; how it is done: the plugin's README
            - Needs new `.w1r` files (the `plan` line). The maps themselves are the same to the byte, all 188
            - Checked without the game: the places in the program in builds 3117 and 3110 (2818 is refused), and all
              24 missions and 58 other maps run in a simulation. The maps for two people (21 levels) and the fan
              levels stay with Warcraft II's computer: Warcraft I's never begins a town (seq 320). A second look at the part that touches the game found four faults in
              the sides' money and loads and one needless step on other saved games; all five are mended
            - Still to be seen in the game: a mission with churches or towers, and a saved game
            - Not in it: the computer's spells and upgrades; no try beside Smarter AI
            - Tests and lint pass. Kept in `out/plugin/built-0.17.0`, sha256 `a7b338e9...f313db02`
          - [ ] **0.18.0: the briefing before a match looks as in Warcraft I (Maxx444, 2027-01-01, seq 326). Built
            2027-01-01, installed the same day (Maxx444: yes, seq 332), not seen in the game yet.**
            - The room is Warcraft I's own film, played from its folder by Warcraft II's film player (the routine
              is found in builds 3117, 3110 and 2818). If it cannot be played, the still room is shown
            - The place's name, the story rising 25 units a second, Continue. No goals there, as in
              Warcraft I. Back at the bottom left goes to the mission list (Maxx444: keep it, seq 330)
            - A drawing made from the plugin's layout at 1920x1200 was held against Maxx444's two pictures: frame, name,
              line width, resting place and button agree within a few pixels. Drawn by a script, not by the game
            - At 1920x1200 Warcraft II's menus leave a black band of 60 pixels above and below; whether the film
              fills them, as in Warcraft I, is to be seen
            - Also in it (Maxx444, 2027-01-01, seq 328): Previous on Warcraft II's own campaign screen goes back to the
              choice between Warcraft I and II, not to the main menu
            - To be looked at in the game: the film and its loop, the cut of the text at the frame's edge, the
              start of the match after Continue, and the memory the film takes
            - Tests and lint pass. Kept in `out/plugin/built-0.18.0`, sha256 `59d8a1f6...6789b57b`
          - [ ] **0.18.1: the briefing's room moves. Built and installed 2027-01-01 (Maxx444: yes, seq 336). Still a still picture (Maxx444 and the logs, same day).**
            - By the logs of 0.18.0 (2027-01-01) the room was the still picture: the Mod Loader hooks the start of the
              game's film routine, to leave out the game's first film, and the plugin took that for another routine.
              The loader hands every other film on as it is, so the plugin now plays its film through the hook
            - Tests and lint pass, one of them with the hook in place. Kept in `out/plugin/built-0.18.1`, sha256 `fa1cbee5...97a45a17`
          - [ ] **0.18.2: the same, one step further. Built 2027-01-01, never installed; 0.18.3 takes its place.**
            - 0.18.1 got past the loader's hook and stopped at the routine that clears the menu's background: the Map
              Preview plugin hooks it. It is now read through the hook and held against the routine after it
            - If a step still fails, the log says which and what bytes are there. The steps after this one have
              never run in the game
            - Tests and lint pass. Kept in `out/plugin/built-0.18.2`, sha256 `fd62da5e...759f7a8a`; the questions for Codex are in
              `out/plugin/review-0.18.2-film.md`
          - [ ] **0.18.3: 0.18.2 with Codex's review in it (seq 341). Built and installed 2027-01-01 (Maxx444: yes, seq 344). Seen moving by Maxx444 the same day (seq 346); four briefings in the log, no faults.**
            - Mended: after an answer it did not look for, the plugin forgot the film without stopping it. It is now
              always stopped, and the game puts its own background back
            - New test: the steps of the film with a stand-in for the game's routine (begin, go round, stop, wrong answers)
            - The log says how many frames the film was shown for
            - Codex: that the film is really seen can only be told in the game
            - Tests and lint pass. Kept in `out/plugin/built-0.18.3`, sha256 `dbd6ac5b...a9a139fa`
          - [ ] **0.19.0: goals in the match, a way back from Warcraft II's briefings, Warcraft I's music (seq 350). Built and installed 2027-01-01 (Maxx444: yes, seq 363). Seen in the game the same day (seq 365).**
            - Goals (`hudlines.rs`): a map started as a custom scenario carries a flag against the lines; it is lifted
              for the moment they are drawn and put back at once
            - Way back (`w2back.rs`): "Previous" beside Continue. The game ends the briefing as it always does, loads no
              map, and goes to that campaign's missions
            - Music (`music.rs`): through the Mod Loader's own calls for music, so the Music Volume should hold; the choice is
              on the Sound page. Songs are linked from the player's own
              Warcraft I, which takes no room (Maxx444, seq 361); copied only from another drive
            - To see in the game: whether the volume holds, whether the first loading of each song makes the game stop
              for a moment, how much room the loader's made songs take, and whether the briefing changes the song at once
            - Grok's review (seq 356, `out/plugin/review-0.19.0-answer.md`): one fault named, in the way back; checked in the
              game's code and not so: the leave is only queued while a match is running, and before one it is done at once
            - Tests and lint pass. Kept in `out/plugin/built-0.19.0`, sha256 `802f0451...44181715`
          - [ ] **0.19.1: the music is chosen in the game's own list (seq 365). Built 2027-01-01, installed 2027-01-02 (Maxx444: yes, seq 402). Works in a match; the menus are silent with Warcraft I's (seq 405).**
            - "Music Version" gets Warcraft I Remastered and Warcraft I Classic (`musicrow.rs`); the plugin's own two rows are gone
            - Mended: between two versions Warcraft II's song was heard for about two seconds; now the song before goes on
            - Mended: after a change during a match only one song was heard until its end
            - 0.19.0 as measured: unpacking a song takes 0.05 to 0.4 seconds, once; the loader keeps about 360 MB for Remastered
            - Tests and lint pass. Kept in `out/plugin/built-0.19.1`, sha256 `1c8ffe98...e50ff7ec`
            - Codex's review, round 1 (seq 401): nothing that must be mended. Open: a hook that could not be taken out
              again is kept but not reported as such
          - [x] **0.21.1: the log says what the Load and Save menus list (seq 527 to 535). Built and installed 2027-01-02 (Maxx444: yes, seq 550), reproduced with Hotkeys on and off.** Looking
            only: Maxx444 does not want the mending in the port's plugin (seq 535)
            - Found in the game's code (3117): `004DD910` reads the folder, and only the buttons lead to it (`00530DA0` for Load,
              `005450C0` for Save). The keys go by `00543F70`, which opens the menu and nothing else. So a list opened by its key before any
              button was used is empty. Neither Save Game Fix nor Hotkeys does it. Each button populated only its own list in the two trials
            - With an empty list the game does not ask before it writes over a saved game of the same name: it looks for the name in the list only
            - `savelist.rs`: how the menu was opened, the names listed and in the folder, and what is new once it is closed
            - Second build (seq 544): each new list as well, with where it came from and the names before and after. The refresh has no name with the
              loader, so it is not hooked; a new list has a new address, and that is watched with every window. Read only
            - Codex's review of the first build (seq 543): nothing in the way. Of the second (seq 547): the log gave conclusions as facts. Third
              build: "seen", "probably" and "unknown" are told apart; passed (seq 549)
          - [ ] **0.21.0: Restart in the match leads to the briefing; saved games have Warcraft I's tiles and units; Random music
            (seq 492, 493, 495). Built and installed 2027-01-02 (Maxx444: yes, seq 524), follow-up testing on 0.21.1 above.**
            - Restart and Alt+R: 0.20.2 waited for the old setup screen's state. But the loader changes that button ("patched
              Restart Scenario to restart the map" in its log), so it asks for the map's loading, as a saved game does. Not Hotkeys'
              doing. Now the two are told apart by the window: Restart is in `pause_menu`, a saved game in `load_menu` (`goes` in `menu.rs`).
              The log has a line each time such a match is left
            - Saved games: they had the port's three tables with Warcraft II's pictures. The game takes the map's number and path out of the
              saved game first of all (`004AA9F0`), before the tables (`004EB560`), so a saved game is now decided like a new match (`swap.rs`).
              Sounds, names and Quit to Menu after a defeat come with it. The open point of 0.4.0 about a saved game of another map is settled by this
            - The briefing box over the map no longer comes up after a load; it did where three quarters of the units still stood in their places
            - "Music Version" has five entries in this order (seq 497 to 502): Classic and Remastered, which are Warcraft II's and keep
              the game's names, Warcraft I Classic, Warcraft I Remastered, Random (`musicrow.rs`). Random is the four versions with the same chance: the loader gets the 12 songs of the
              player's race for a match (seq 511), or four for another screen, and shuffles or picks; for a song of Warcraft II's the version is drawn when the game opens the
              file (`_r.WAV` or `_opl.WAV`, `drawn` in `music.rs`). The game's setting is not touched. Its word for Random is used
            - With one version of Warcraft I's picked a match has the song Warcraft I gives it (seq 514). Checked in all 24 level files (C8h: Humans
              2, 3, 4 in turn, Orcs 5, 6, 7) and in its program (`004E5F58`): a mission has that one, a custom map one of the six by chance, and it
              repeats. Warcraft II's own games with Warcraft I's music keep all six. To be heard: that a single song begins again at its end
            - Not covered: a map that was moved to another folder after the game was saved has Warcraft II's terrain
            - No new files. Tests and lint pass. Kept in `out/plugin/built-0.21.0`, sha256 `ee6bf744...0722abd4`. Codex's review, round 1 (seq 522): no blocker; what is left is for the game test
          - [ ] **0.20.2: a mission begun again leads to its briefing, as in Warcraft II's campaigns; Quit to Menu in the
            defeat box of Warcraft II's campaigns too (seq 482). Built and installed 2027-01-02 (Maxx444: yes, seq 488), seen in the game the same day: works after a defeat, not from Restart in the match (0.21.0).**
            - Why the map began again at once: for a map that is not of its campaigns the game itself goes from the score
              screen to the main menu. The loader (2.390.0, `nextscenario: starting again` in its log) turns that into
              loading the same map again. Restart in the match asks for a state of the old setup screen, which the
              Hotkeys plugin turns into the same
            - Now every one of these ways ends at the main menu's state, and the hook that leads on after a victory opens
              the briefing (`goes`, `begins_again` in `menu.rs`). Loading a saved game in a match, Warcraft II's missions, other maps and
              missions started by hand go as before
            - The hook on `TransitionGameState` is put in anew at the first main menu, to be asked before Hotkeys: that one
              would keep the setup of the match and put it back into the next map
            - Not covered: a mission played from a game saved before Warcraft II was last started is loaded again at once
            - No new files. Tests and lint pass. Kept in `out/plugin/built-0.20.2`, sha256 `8d831557...41c60630`. Codex's review, round 1 (seq 486): nothing that must be mended; whether the hook then comes before Hotkeys' is for the game test
          - [x] **0.20.1: Warcraft II's missions keep their own pictures; Quit to Menu after a defeat; no loading
            picture after Previous (seq 463). Built and installed 2027-01-02 (Maxx444: yes, seq 478), works (seq 482).**
            - The fault: for a mission of its own the game goes by a number (`SelectedMapId`) and leaves the last map's path
              standing. The plugin went by the path alone, and gave Warcraft II's Orc 4 what W1 orc03 gets: units, terrain
              tables. The game then failed in reading a terrain table (`004EB8A4`). Not new in 0.20.0: the same
              happened with 0.13.0 (2026-12-31 06:30, W1 human02 and then Warcraft II's Human 1)
            - Now number and path are read as the game's `LoadMapFile` does (`logic::held`), wherever the plugin asks for the map
            - Defeat box: on the port's maps two lower buttons in the place of one. Quit to Menu is the game's own word in
              each language, and goes where the same button of the match's menu goes, without its autosave
            - Previous: the briefing ends with the menus' background in place of the loading picture
            - No new files. Tests and lint pass. Kept in `out/plugin/built-0.20.1`, sha256 `01e4e540...74f8e8cb`. Codex's review, round 1 (seq 475): nothing that must be mended
          - [ ] **0.20.0: straight from the briefing to the match, and from the victory to the next briefing
            (seq 432, 446). Built and installed 2027-01-02 (Maxx444: yes, seq 458). By the logs of the same day both ways work.**
            - Briefing: Continue checks the map, sets up the single player match and runs the game's own Start routine
              from the campaign's screen (`launch`). The custom scenario screen is no longer opened
            - Victory: the game still goes to its main menu's state, as its outer loop ends the program for the later
              ones. A hook on `MainMenuScreen` then goes on before anything of the menu is drawn. Without that hook it is as in 0.19.2
            - The same hook serves the way back from Warcraft II's own briefings
            - Changed by it: the game speed is no longer set to 6 before a mission; it stays the player's last.
              Between score screen and briefing one frame is empty
            - The port's maps are also found one folder deeper, so they can be sorted into folders (seq 448)
            - No new files. A mission started by hand from Custom Scenario, and a defeat, are as before
            - Tests and lint pass. Kept in `out/plugin/built-0.20.0`, sha256 `1c88eb13...d00aa927`. Codex's review, round 1 (seq 454): nothing that must be mended
          - [x] **0.19.2: Warcraft I's music in the menus, and on to the next briefing after a victory (seq 405, 407).
            Built and installed 2027-01-02 (Maxx444: yes, seq 414); both work in the game (Maxx444, seq 432).**
            - Why the menus were silent: in its menus the game asks in every frame whether the song is over (`004F8CB0`),
              and measures from the place the song repeats from (`00552E00`). Before that place the measure is less than
              nothing, which it takes for the end. The songs now repeat from their beginning. Found in the game's
              code and by the log of 2027-01-01 20:53; to be heard in the game
            - What it costs: Classic's two war rooms have a seam where they begin again, about once a minute
            - After a counted victory the main menu leads on at once to the next mission's briefing, after the
              twelfth to the list. Custom Scenario and a defeat are as before
            - From Codex's review of 0.19.1: a hook of the list that cannot be taken out is now in the loader's log
            - Tests and lint pass. Kept in `out/plugin/built-0.19.2`, sha256 `b6c2854a...3f92678b`. Codex's review, round 1 (seq 411): nothing that must be mended
          - [ ] **Six more of Warcraft I's pictures (2026-12-30): built in `out/unit-sheets-013` and put in the
            plugin's folder with 0.13.0 (Maxx444: yes; the old ones are in `out/plugin/rollback-0.12.0`), not seen in the game yet.** Conjurer (the Mage's place), Warlock (Death Knight), Temple,
            Kennel (Ogre Mound), Stormwind Keep (Castle), Blackrock Spire (Fortress), HD and classic. That makes
            13 kinds of unit and all 19 buildings
            - Checked by the tool: no other unit's or building's HD picture changed; every sheet is within 8192 pixels
            - Not in it: Cleric and Necrolyte (they share a picture with the Knight and the Raider), the
              creatures, and card pictures for the Conjurer and the Warlock
          - [ ] **Units and mines that were missing at the start: cause found and maps mended
            2026-12-30, in the test copy (Maxx444: yes), not seen in the game yet**
            - Warcraft II leaves out a unit or building when a cell it stands on is blocked (trees, rock, water).
              On the eight missions compared with the logs this says exactly what was missing: the
              mines of `human02` and `orc01` and an Ogre of `orc04`
            - The converter now moves a unit to the nearest open cell, and a building up to three
              cells (`--reach`). What finds no place stays and is marked `doubtful`. Ten of the 187
              maps changed: `human02`, `human12`, `orc01`, `orc04`, `orc06`, `orc07`, `orc08`, `orc11`,
              `demo01`, `one_d02`. On `orc11` two of them are the player's own Warlock and Necrolyte
            - `orc10`: the mine is on open water, and the nearest place is five cells off. To compare:
              `W1 orc10` (mine left at 27,27) and `W1 orc10 B` (mine at 22,24). B does not count for the campaign
            - The old maps are kept in the test copy, in `port-map-backups`
          - **Lists made 2026-12-30** of what is still Warcraft II's, for art, sound, units and
            menus. In short: 11 of 27 kinds of unit and 15 of 19 buildings have their own picture; no
            name is changed (17 units and 10 buildings differ); no sound is handed over in single player
          - **Decided by Maxx444, 2026-12-30:** no file of Warcraft II's is replaced where that can be
            helped: new files, or Warcraft I's read while the game runs. Farm, lumber mill and gold mine, for which
            Warcraft I has no sound: the player chooses at the first install, Warcraft II's or none
            - Open, from 0.6.1: the Ogres of a human side **look** like Knights in the game (8 maps); the map
              cannot say otherwise, so changing them back would be the plugin's
          - **Game build 1.0.2.3117** (in Main on 2026-12-15; Maxx444 is moving the test copy
            to it): 0.5.0 names it too. Compared with 3110 file against file on 2026-12-16:
            `StbiLoad` is at the same place, `0x1081C0`, and is the same routine (2048 bytes
            alike, the places it calls apart); every use of the four looks' tables is at the
            same place; the program's parts have the same sizes. Not seen in the game yet:
            the loader's own check of the build must pass too (`build-guard: PASSED`)
          - **The safeguard of 0.4.1 was needed for the first time, and worked**: at the
            last loading (`human01`, 05:46) the game did not take the orc sheet; the
            log says "NOT taken by the game: 1 (orc); 3 more of the same lots left as
            the game's own", and the loader's log has the warning. So the orcs of that
            match were Warcraft II's
        - Checked: 116 tests, lint clean (4 new in the plugin: the kind of map from a map
          file, the wall table's name, the decision, a terrain lot found by the kind of map;
          2 new in the tool: a frame played as a loop, a building's name in each tileset)

Unit numbers carried inside each map:

- [x] Hit points (in the game, 2026-11-27: Peasant 40, Town Hall 2500, Knight 90, catapult 120)
- [x] Armor and damage (in the game: Knight armor 5, damage 1-14)
- [ ] Footman's damage line read off the screen
- [x] One cost seen: Town Hall 400 gold and 400 lumber
- [ ] Costs and build times checked for the rest
- [ ] Sight and speed (not carried). Both are read now (section 1). Sight could go into a
      map's unit data but is left as it is until it is looked at in a game: Warcraft I's
      units see far less (a Footman 2 cells each way, Warcraft II's 4). Speed cannot go into
      a map: Warcraft II keeps it in its unit script. **PLUGIN (27)** for both, as part of the
      balance module
- [ ] **PLUGIN (27)** Upgrades (Warcraft II's own still apply on top): the balance module
- [ ] **PLUGIN (27)** Spells and magic
- [ ] **PLUGIN (27)** Warcraft I's damage luck rule (cannot live in a map): the balance module
- [ ] The Keep and Castle upgrades. Looked into on 2026-11-29: **Warcraft I has no such
      step.** Its own button table has `build_townhall` and nothing that upgrades a hall. The
      step is Warcraft II's, and in our maps it stands like this today: a Town Hall of 2500
      hit points (Warcraft I's) upgrades to a Keep of 1400 (stock) for 2000 gold, 1000 lumber
      and 200 oil, and that to a Castle of 5000 (Stormwind Keep's, which the Castle stands in
      for) for 2500 gold, 1200 lumber and 500 oil. Every side starts with 1000 oil and no map
      has an oil patch, so one hall can go all the way and a second cannot.
      **Decided by Maxx444, 2026-11-29: take the step away altogether**, as in Warcraft I; the
      numbers are not mended in the meantime. It has two halves and they must come together:
      the upgrade buttons taken off the halls (a map's list of allowed units can do that), and
      Warcraft II's building requirements lifted so that a Town Hall is enough (a map cannot
      do that: it needs the loader or a plugin of ours, and a look in the game). **PLUGIN
      (25)** since the decision of the same day to use a plugin in the interim; see
      `docs/formats.md`, "The Keep and Castle step"

## 3. Fan levels: checks still open

Done:

- [x] 45 levels collected and sorted, with a guide and a list of file fingerprints
- [x] All 45 convert (by the tool)
- [x] The dead and the reminders are left out
- [x] "Lands End" played, 2026-11-27: loads, plays, numbers right, Orc base as its maker drew it

Checked in the game on 2026-11-28 (Claude playing; details in `docs/formats.md`, "Four checks"):

- [x] **Stacked buildings: the game keeps one of each pile.** "Cort's Moat!!" has 19 farms on one
      spot; the food limit showed 9 (a hall and two farms)
- [x] **Stacked men: the game keeps one per cell.** "Never Give Up" showed 84 men where the map
      has 90 with 6 extra on shared cells; "Cort's Moat!!" 53 for 54
- [x] **No room: the building is left out.** "Sir Lothar": the Blacksmith that reaches off the
      map's edge is not there
- [x] Buildings on water are left out ("Never Give Up": three farms piled on water)

So what is still to do:

- [x] **Stacked men are spread out** (decided by Maxx444, 2026-11-28). The first man on a cell
      stays; each further one goes to the nearest free cell he could walk to from there. 552 men
      in 19 levels. In the game the same day: "Never Give Up" starts with all 90 men (84 before)
- [ ] **Stacked buildings are still written as piles**, so the game keeps one of each: a level
      that piled 19 farms starts 72 food short. Left for the units and buildings port
- [x] A big pile, in the game 2026-11-28: "Das Moat New" had 39 Ogres, 10 catapults and 5 Grunts
      of the computer's on one cell. They now stand as one solid block in that corner of the map
- [ ] The three Orc Town Halls with no room (not looked at: they are the computer's, out of sight)
- [ ] One farm in "Never Give Up" unaccounted for (13 food expected, 9 shown)
- [ ] "Louis' Revenge": drawn almost wholly with tiles the game's own maps never use

Not known and not blocking:

- [ ] How the computer plays a base it did not build (in "Lands End" it defended and never
      attacked in 80 minutes)
- [ ] Two parts of the save file not worked out (at 0x9362 and 0xFB42)

## 4. All of Warcraft I's own levels as maps

Built (by the tool, 2026-11-28: `w1r-port all` writes 187 maps, none fails, no unit left out):

- [x] All 12 Human missions
- [x] All 12 Orc missions
- [x] All 42 custom maps, one map per possible start (158 maps)
- [x] The 4 demo levels and the test level (built like the rest; whether they are worth keeping
      is not decided)

Started in the game (it loads, the ground, buildings and units are right at the start):

- [x] Human mission 1 (played to victory twice)
- [x] Human mission 3 (swamp, 2026-11-28)
- [x] Human mission 4 (dungeon; 2026-11-24: Ogres fight, walls hold, the Lothar rescue works)
- [x] Human mission 9 (swamp, two computer sides, walls; 2026-11-28)
- [x] Orc mission 1 (swamp, the player is Orc; 2026-11-28)
- [x] Custom map one_d01 (dungeon; 2026-11-28)
- [ ] The other 20 missions and 41 custom maps: built, not started in the game
- [ ] Any mission played through other than Human mission 1

Known gaps in these maps:

- [ ] 4 custom-map starts where a Human Blacksmith has no room (one_f01 starts 2 and 4, one_s01
      starts 1 and 3): the game will leave it out
- [ ] Two-player custom maps make the second player a computer

## 5. Units and buildings port (started 2026-11-28)

This is where the stand-ins are replaced. So far it is built through the Mod Loader's extension
format (`.w2rx`).

**Decided by Maxx444 on 2026-11-29: the extension route is not the way for single player.** An
extension runs only in an Arcade game, which is a multiplayer game. It keeps its uses in
multiplayer for now. Single player (the campaign, a custom scenario against the computer) needs
a different approach. **Which one is not chosen yet**, and nothing is built for it. What carries
over whatever the route: the converted art, the frame order read from the unit scripts, the
voice lists and the numbers.

Decided by Maxx444 on 2026-11-28:

- **Units replace the stock Warcraft II ones** (the loader renames and redraws a stock unit),
  because the maps, the computer's scripts and the buttons all name stock units. Adding them as
  new units beside Warcraft II's is for a separate project (both games' units in one match),
  which has its own session. The art is built once and serves both.
- **Buildings get Warcraft I's size and the cells Warcraft I gives them** (Town Hall 3 x 3,
  Blacksmith 2 x 2), not the stand-in's.

First trial, one unit (the Human Footman):

- [x] How the loader takes a unit with its own art, read from its sample extension: an HD sheet,
      a sheet of team-colour masks, and a classic sprite it can make itself from the HD sheet
- [x] Warcraft I's Footman art rebuilt in Warcraft II's frame layout (`w1r-port unit footman`):
      60 frames and 60 masks, checked by eye as a grid
- [x] The loader's own tool packs it and reads it back, both ways: as a replacement ("Renames
      Footman to Footman with its own art") and as a new unit (`--new-slot 20`: "Adds Footman
      (Warcraft I) (type 20, like Footman), trained at Barracks, with its own art")
- [x] Size beside Warcraft II's Footman, as a mock-up at game scale
      (`out\game-test\2026-11-28-footman-size-mockup.png`): shorter (248 pixels against 321,
      facing down) but wider (285 against 225); the two read as much the same size
- [x] **Seen in the game, 2026-11-29** (an Arcade game on `W1 human06` against the computer,
      hosted with Maxx444): the Barracks has a fifth button, W, "Train Footman (Warcraft I)",
      400 gold; the unit comes out with 60 hit points, Warcraft I's art and the player's colour
      on its shield. Pictures in `out\game-test\2026-11-29-*.jpg`
- [x] Size beside a Warcraft II Footman in the game: the two stand the same size, Warcraft I's
      wider and squatter, as the mock-up said
- [x] The order of the frames now comes from the two games' unit scripts, not from the eye
      (2026-11-29). The by-eye order had two walking rows the wrong way round (9 and 11). The
      trial package (0.3.0) had the old order. **It was taken out of the loader's folder on
      2026-11-30** (kept aside in `out\ext\old-packages`) and not rebuilt; tests use the Human
      and Orc packages 0.5.0, which have the order from the scripts
- [x] **Card pictures for the nine units, built (2026-11-29). UNTESTED IN THE GAME.** The
      face in the selection panel and on the train button. `w1r-port icons` puts Warcraft I's
      nine pictures and their player's-colour masks into copies of Warcraft II's portrait
      sheets, HD and classic, in the frames of the stock units they replace; `install ... icons`
      puts the four sheets into the test copy (done; the copy's own are kept in `stock-backup`).
      Checked by eye as a grid, `out\game-test\2026-11-29-icons-*.png`. Which picture a unit
      shows was read from both programs' tables
- [ ] The nine card pictures seen in a game, HD and classic, with the player's colour
      - Partly seen, 2026-12-06, by Maxx444: a Custom Scenario on `W1 orc01` in the test copy,
        HD, as Orc. Warcraft I's pictures show in the selection panel and on the Barracks'
        train buttons, while the units on the map are Warcraft II's (nothing brings a unit's
        art into single player yet: the plugin, 0.2.3, only looks). Still to see: the Human
        side, classic graphics, and each of the nine named one by one
- [ ] **ONHOLD** The card pictures for players: files on disk work only in a copy of the game.
      The loader's extension format refuses `icon` and `portrait` in a unit entry (asked of its
      tool, 2026-11-29); its conversion bundles do carry portrait sheets
- [ ] **ONHOLD** **Portrait.** As a new unit in number 20 it wears Alleria's portrait: 20 is her number,
      and the loader (tool 2.3.0) has no setting for a unit's portrait. As a replacement it will
      wear the Warcraft II Footman's. A Warcraft I portrait needs something from the loader.
      Maxx444 asked on 2026-11-29 to try Danath's number, 46, for a footman-like face:
      `w1r-port unit footman --new-slot 46`, package 0.3.0. It was never seen in a game, and it
      was taken out of the loader's folder on 2026-11-30 with the rest of that trial (it had the
      old walking order). The Danath-face check is dropped unless Maxx444 asks for it again
- [x] **Voice.** In number 20 it spoke with Alleria's nine lines (Maxx444, 2026-11-29). Fixed in
      the package: Warcraft I's Human lines go over them (`w1-footman-new` 0.2.0, "Replaces 9
      game sounds"). The replacement package puts them over Warcraft II's shared Human voice
      (22 files). Not heard in a game yet

After the trial:

- [x] **Units with a true Warcraft II counterpart, first batch, built (2026-11-29). UNTESTED IN
      THE GAME:** Footman, Peasant, Knight, Archer, Lothar (`w1r-port unit human`) and Grunt,
      Peon, Catapult (`w1r-port unit orc`), each in place of its counterpart, with Warcraft I's
      voice and numbers. The tick is for building: the loader's tool packs both packages and
      reads them back, and nothing more is known
- [x] **The Human Catapult joins the batch, built (2026-11-29). UNTESTED IN THE GAME.** It takes
      the place of Warcraft II's Ballista: the same unit number (4), and Warcraft II's own sprite
      file for the Ballista is named `catapult.grp`. `w1r-port unit hcatapult`, and part of
      `unit human` (package 0.5.0, six units; the loader's tool reads it back as "Renames
      Ballista to Catapult with its own art")
- [x] **Its shot is the stone, not the Ballista's bolt** (by the tool, 2026-11-29). Both of
      Warcraft I's catapults throw the same stone. A map's own unit data holds what each unit
      shoots, so every map now gives the Ballista the Catapult's shot (13 in place of 14; read
      back from a built map). The 187 maps are rebuilt; the 45 fan maps are not: rebuilding them
      needs their saved games, which are not on this computer now and which Maxx444 has to
      find again (2026-11-30). Until then a Human Catapult on a fan map still shoots a bolt. The package
      says it as well, for Arcade games on any map: the loader's rules take a `missile` number,
      and its tool reads ours back ("missile 13")
- [ ] The stone seen flying from the Human Catapult in a game
- [x] **Seen in a game (2026-12-05, by Maxx444, two Arcade games on stock Warcraft II maps
      with both packages, 0.5.0):** the loader took both ("64 table values set"). Maxx444's
      four pictures show the Footman, Knight, Archer, Peasant, Human Catapult, Peon and Orc
      Catapult in Warcraft I's art, the Human ones with HD graphics and with classic
      graphics. Not told for sure from the pictures: the Grunt. Not in them: Lothar. Nothing
      was said of the voices. What Maxx444 found wrong is in the next three entries
- [ ] **A worker carrying gold or lumber turns back into Warcraft II's** (seen 2026-12-05,
      Peasant and Peon). The cause is the entry below: the game has separate pictures for a
      loaded worker, and the packages do not replace them. Maxx444 asked for the fix on
      2026-12-05: the pictures are built (entry below); getting them into a game waits on
      where they go
- [ ] **An Archer upgraded to Ranger, and a Knight upgraded to Paladin, turn back into
      Warcraft II's** (seen 2026-12-05). The cause: the upgrade makes the unit another unit
      number (Ranger 18, Paladin 12; for the Orcs Berserker 19 and Ogre-Mage 13), which the
      packages do not touch. Warcraft I has no such upgrade. Not decided what to do. Two
      things that bear on it: the port's maps do not yet forbid these upgrades (the map
      writer writes no list of what is allowed), and numbers 12 and 13 are the stand-ins of
      Warcraft I's Cleric and Necrolyte, so they cannot also hold the Knight's and Raider's
      pictures
- [x] **The Troll Axethrower and the Ogre are Warcraft II's own** (seen 2026-12-05). They are
      the stand-ins of Warcraft I's Spearman and Raider. **Built the same day:** the Raider in
      the Ogre's number (7) and the Spearman in the Axethrower's (9), in the Orc package,
      now 0.6.0 (16 MB; the Human package is unchanged at 0.5.0). The loader's tool packs it
      and reads it back ("Renames Ogre to Raider with its own art", "Renames Axethrower to
      Spearman with its own art", "missile 15"). Looked at as pictures: both units' frames
      are in the rows where Warcraft II plays them. Their card pictures are added to
      `w1r-port icons` (Warcraft I's pictures 9 and 11)
- [ ] The Raider and the Spearman **seen in a game:** not yet. The new package is in the
      loader's `extensions` folder since 2026-12-05 (byte for byte the built one, and the
      loader's tool reads it there); the 0.5.0 it replaced is kept in `out\ext\old-packages`.
      Every player of an Arcade game needs the same version
- [ ] **Warcraft I's own Ogre shares the Raider's number.** Both are paired with Warcraft
      II's unit 7, so with the Orc package an Ogre on one of the port's maps (the dungeon
      missions) is drawn as a Raider. It needs a number of its own; not decided which
- [ ] The Spearman's arrow is in the package only. A map's own unit data still gives its
      stand-in the axe, so the 187 maps would have to say it too and be built again
- [ ] **ONHOLD** **A route for single player** for these units (see the decision of 2026-11-29
      above). Four routes were put to Beau on 2026-11-29: files on disk in a copy of the game, a
      Warcraft I conversion in the loader (preferred), a plugin of our own, and extensions made
      to apply in single player. His answer (2026-12-01) was neither a yes nor a no. **Chosen
      2026-12-02: the plugin of our own**, handing the game the files in memory ("Do it now",
      list F, point 4). Terrain comes first; units follow once that works
- [ ] **DO IT NOW (3)** Left out of the first batch: Ogre (it shares a stand-in with the Raider;
      a suggestion is open), Skeleton (its HD sheet has a size the rule does not explain), Daemon
      (Warcraft II's flies, and its walking script is not decoded)
- [x] A worker carrying gold or lumber, **the pictures** (2026-12-05): built for the Peasant
      and the Peon, with gold and with lumber, four looks of 65 frames each with their
      masks, in the worker's own rows (both games keep them as `peong` and `peonl` beside
      `peon`, laid out alike). `w1r-port unit peasant` / `peon` / `human` / `orc` writes
      them beside the package folder (`out\ext\<id>-carrying`); the loader's tool makes
      the classic sprite from each. Looked at as pictures, not seen in a game
- [ ] A worker carrying gold or lumber, **where the pictures go:** both ways, decided by
      Maxx444 on 2026-12-05. A package cannot hold them: the loader's tool takes no key
      for a loaded look and no table of art files (asked 2026-12-05). The game picks the
      loaded sprite by its file (`art/unit/human/peong.grp` and so on), which the loader
      does not redraw.
      - [x] **Ask the loader's author** for a place in a unit entry (then every player of
            an Arcade game sees them), by email to the loader's support address. Drafted
            2026-12-05, updated and **sent by Maxx444 on 2026-12-06** (`share\to-beau\`,
            not in the repository). It also asks for a way to tell a plugin that an
            extension is in force, and names the loaded tankers only so the answer can
            cover every unit with a loaded look; the port has no use for those. No answer
            yet
      - [ ] **The port's plugin** hands the game these pictures in place of its own, on
            this computer only. Maxx444's terms (2026-12-05): in multiplayer the plugin's
            art and sound work goes on and off with the Arcade extension; the probe stays
            as it is. Found so far (2026-12-05, `out\logs`): the game opens the four files
            by name through `SFileOpen`, but only in the first match of a game run, so a
            swap of the file alone could not follow the extension from match to match;
            the loader has no call or event that tells a plugin an extension is in force
            (`W2R_EVT_GAME_MODE` carries balance and pathing only); the HD sprite list
            (`Art\hd\sprites.json`) is read once, when the game starts, before plugins
            load.
            **Traced in the game's program the same day** (`docs/formats.md`, "How the
            game keeps and picks a unit's look"): the game draws no pixels from a sprite
            file, in either graphics mode; every frame comes from a sheet, found by the
            sprite file's path. So swapping `peong.grp` would change nothing that is seen.
            A unit's look is a number stored in the unit, and a table of 127 pointers
            says which sprite each look is; a worker with a load gets look 0x6E to 0x71.
            - [x] The way that fits (2026-12-05, checked with the loader's tool on a
                  trial package): the package carries each loaded look as a spare unit
                  type ("Adds Peasant with Gold (type 20, like Peasant), with its own
                  art"), so the loader puts the pictures in its own sheets for every
                  player while the extension is in force; the plugin then points the
                  worker's loaded look at that sprite for the length of a match, one
                  pointer a look, and puts it back at the end. It costs four of the
                  fifteen free unit slots (two a package), in a match where the port's
                  packages are in force. **Decided by Maxx444 on 2026-12-05: "Spare
                  slots"**
            - [x] Packages 0.7.0 built with the loaded looks (2026-12-05; `w1r-port unit
                  human` / `orc`; the loader's tool reads them: "Adds Peasant with Gold
                  (type 20, like Peasant), with its own art", Peasant with Lumber 21,
                  Peon with Gold 22, Peon with Lumber 23). In the loader's folder since
                  the same day; the 0.5.0 and 0.6.0 packages were moved to
                  `out\ext\old-packages`
            - [x] Why the loader cannot redraw the stock loaded workers themselves
                  (asked of its tool 2026-12-05): a package's `slot` takes unit types
                  only. 110, 112 and 127 are refused ("not a free unit type ... or a
                  stock type to reskin"), 58 (Farm) is taken. The loaded looks are
                  numbers above the unit types. Where the stock pictures are: HD in
                  `units_human_common_sprites` and `units_orc_common_sprites` (frames
                  `peong_0` to `peong_64`, `peonl_0` to `peonl_64`, and their masks);
                  classic in each tileset's one sheet, `classic_<tileset>`, as
                  `Human/peong.grp/indexed_0` and so on (260 frames). The loader's own
                  copy of the classic sheet holds the stock frames and its slots'
                  frames together
            - [x] Plugin 0.2.2 built (2026-12-05; 49 tests, lint clean;
                  `out\plugin\w1r-port-0.2.2.zip`): the probe also writes down the look
                  table, the lists that say which file each look is, and one line for
                  every look that has a sprite. Read only. It confirms the trace in a
                  running game and shows where the loader puts a spare unit's sprite.
                  Installed the same day with the loader's tool
            - [ ] Still to do: an Arcade game with the 0.7.0 packages and the probe on;
                  then the plugin's swap itself, on a switch, on only while the
                  extension is in force
- [ ] **DO IT NOW (4)** The units with only a stand-in: Raider and Spearman are built
      (2026-12-05, above). Left: Conjurer, Warlock, Cleric, Necrolyte and the summoned ones;
      their rows can be worked out the same way
- [ ] **DO IT NOW (4)** Warcraft I's unit art, HD and classic, for all of them
- [ ] Warcraft I's building art at Warcraft I's sizes and cells (decided, see above); the map
      writer then reads the port's sizes and stops moving things. **DO IT NOW (5)** for the art.
      **ONHOLD** for the size in the game: an extension has no setting for it, and Beau was asked
- [ ] Names, tooltips, portraits. **DO IT NOW (8)** for names and tooltips. Portraits: the
      nine built units have theirs (above); the rest follow with their units
- [ ] Sounds. Built and not heard in a game: the Human and Orc voices, in the first batch's two
      packages. **DO IT NOW (7)** for what is missing: weapons and buildings
- [ ] **PLUGIN (27)** Spells, and summoned creatures with a timed life
- [ ] **PLUGIN (27)** Upgrades
- [ ] **PLUGIN (27)** The Warcraft I balance switch (plan item 5). **Un-parked by Maxx444 on
      2026-11-30** and folded into the plugin as one module with one switch
- [ ] **ONHOLD** Terrain art delivered by the loader instead of files swapped on disk (**needs
      Beau**; asked 2026-11-29)

## 5a. The plugin (started 2026-11-30)

The port's own plugin for the W2R Mod Loader, for rules a map cannot carry ("Do it now",
list F). It is the crate `crates/w1r-plugin`, built for the 32-bit game against the loader's
public plugin interface (`hastinbe/w2r-sdk`, MIT, pinned to one commit). **The crate is not in
the repository yet** (Maxx444, 2026-12-05: everything else is pushed, the plugin is kept back).

- [x] The frame, version 0.1.1, built (2026-11-30): it asks for reading the game only and
      changes nothing. At the start of a match it reads the map's path and whether other
      machines are in the match, and logs whether it would act: only on a `W1 ....pud` map,
      in single player, with its switch on, and anything it cannot read counts as a no
- [x] Checked by the tool: five tests of its decisions; the built file is a 32-bit library
      with the one entry point the loader asks for, and needs the same system libraries as
      an installed plugin of the loader's own; packed as `w1r-port-0.1.1.zip`
- [x] The timing check is in the frame (0.1.1, 2026-11-30): at the start of a match and
      again on the first frame drawn it logs a Town Hall's full hit points in the game's
      table and the hit points of a hall standing on the map (2500 on our maps, 1200 in
      stock Warcraft II). Reading only
- [ ] **The timing result written down:** whether the loader's "match start" comes before
      or after the map's units are placed. The plugin's way of putting Warcraft II's numbers
      back (item 27) is not to be built before this is known. A hint, not a result: the
      loader's own text speaks of "units brought to their new full health" when it applies
      an extension's numbers, which reads like a second pass over units already placed
- [x] The file watcher, version 0.2.0, built (2026-12-03): the first step of handing the
      game Warcraft I's files in memory, and it only looks. With its switch on ("Watch File
      Reads", off by default) the plugin hooks `SFileOpen`, `TextureFileRead` and
      `GameMapInit` through the loader, writes every request down, passes it on exactly as it
      came and hands the answer back untouched. The list goes to `reads.txt` in its data
      folder, cut into sections (map init begins and ends, match start, first frame, match
      end). For each file: which read, how often, whether the game got it, and whether the
      asking came from the main thread. The "map init begins" line also holds the map path
      the game has at that moment. The plugin now asks for the loader's hooks permission
      (`hooks.raw`, shown as dangerous) besides reading
- [x] A log of its own (2026-12-03), so that the loader's log stays clean: `log.txt` in the
      plugin's data folder holds what the plugin says during one run of the game, each line
      with the seconds since it was loaded and the part that speaks; the run before is kept
      as `log-previous.txt`. Each line is handed over as it is said, so what was said before
      a crash is on disk. The loader's log gets only loading, hooks going in and out, and
      warnings; if the plugin's own log cannot be written, its lines go there instead
- [ ] The plugin's own log folder (plugin 0.2.3, built 2026-12-06; Maxx444's rules of that
      day, passed on by another session and checked against the saved note). Everything the
      plugin writes down goes into `logs\w1r-port\` in the loader's folder, which it makes
      if it is missing:
      - a log for each launch of the game, named by its time on the computer's own clock
        (`2026-12-06_00-01.log`), with the launch's list of file reads beside it
        (`..._reads.log`);
      - a file for each match (`match_<time>_<map>.log`) with the match's lines and, with
        "Write Probe File" on, the game's tables. So the tables of every match of a sitting
        are kept, where `probe.txt` held only the last;
      - about 10 MB a file, then `..._2.log`; nothing dropped;
      - launch logs kept for the last 50 launches or 14 days, whichever covers more, older
        ones deleted when a new launch starts its log; match files never deleted by the
        plugin on its own, nor any file it does not know by its name;
      - the loader's log gets one line that says where the launch's log is (at loading with
        the switch on, or when the switch is turned on) and warnings; nothing else. The hook
        lines went to the plugin's log;
      - on the plugin's card in the plugin manager (the gear on the title screen): the
        checkbox "Debug Log" (on by default, kept between runs, not on the options screen),
        which is the master switch (off: no file is written and the watcher's hooks are
        out; confirmed by Maxx444 on 2026-12-06), and the button "Clean up match logs",
        which asks before it deletes anything;
      - the three older switches stay on the options screen for the time being (Maxx444
        will say when they go) and count while "Debug Log" is on.
      `w1r-port logs` collects the latest launches and the matches since. 62 tests, lint
      clean; `out\plugin\w1r-port-0.2.3.zip`. **Installed 2026-12-06 on Maxx444's word
      (the loader's tool: "updated w1r-port 0.2.2 -> 0.2.3"; the installed library is the
      built one). Not seen in the game yet:** the folder and its files, the checkbox and
      the button on the plugin's card. To watch: with the probe on, every match adds about 200 KB that stays until
      a clean-up
- [ ] Units in single player, by the plugin (Maxx444, 2026-12-06: the plugin's swap, units
      first; other art and sound after). What the sitting of 2026-12-06 showed (plugin
      0.2.3, test copy, HD, Custom Scenario on `W1 orc01`, 310 requests): the classic unit
      sprites (`Art\Unit\...\*.grp`, 126) and the sounds (46 `.wav`) go through `SFileOpen`;
      of the HD sheets of units only the descriptions do (`Art/hd/unit/units_*_sprites.json`,
      `_masks`, `_water`, 15 files), and the one picture seen through `TextureFileRead` was
      the classic terrain sheet. So the HD pictures themselves take a route the watcher did
      not see. Found in the game's program: the texture loader's thread has two kinds of
      job, a whole-file read that the game decodes itself (`TextureFileRead`, the indexed
      classic sheets) and a picture load by path, which the loader publishes as `StbiLoad`
      (`unsigned char*(__cdecl*)(const char* path, int* x, int* y, int* comp, int req_comp)`,
      0x107D70 into the program of build 1.0.2.2818; it opens the path itself, so a swap can
      hand it another file's path). Steps:
      - [x] Seen in the game, 2026-12-06 (Maxx444's match on `W1 orc01`, test copy, HD;
            `logs\w1r-port\2026-12-06_04-40_reads.log`, 405 requests): `StbiLoad` was hooked
            at the expected place and **every HD picture comes through it**: 105 pictures,
            93 of them of units, all 93 on the texture loader's thread while the map loads
            (the game held the port map's path when the loading began). The sheets of units
            are loaded afresh for each map, by whole path under the game's `data` folder:
            for each of `units_common_<era>`, `units_human_common`, `units_human_<era>`,
            `units_orc_common`, `units_orc_<era>` a `_sprites`, `_masks` and `_water`
            picture (up to 8183 x 7447), each after its `.json` through `SFileOpen`. The
            loader's 26 unit slots are loaded the same way from `w2r\art\slotN*.png`, and in
            single player all of them are its 1 x 1 stand-ins. How the game finds a unit's
            HD frames: `Art\hd\sprites.json` names, for each classic sprite
            (`art/unit/orc/grunt.grp`), a group of sheets (`orc_common`) and a frame-name
            start (`grunt_`); the loader's merged copy adds its slots the same way
            (`...\w2r\art\slot20.grp` -> `w2rx_slot20`, `u20_`). The converter's unit art
            (`out\ext\*\art`) is already in that shape: Warcraft II's frame order and canvas,
            a sheet and a mask sheet for each unit, no classic sprite of its own
      - [x] Look first: plugin 0.2.4 (built 2026-12-06) adds `StbiLoad` to the watcher, look
            only. It hooks it only where the loader puts it at that place, lists each picture
            with its width and height, marks the pictures of units, and answers first whether
            the HD pictures of units come through it and on which thread. 63 tests, lint
            clean; `out\plugin\w1r-port-0.2.4.zip`. **Installed 2026-12-06 on Maxx444's word
            (the loader's tool: "updated w1r-port 0.2.3 -> 0.2.4"; the installed library is
            the built one), and run in the game the same day (the item above)**
      - [ ] The swap itself: which pictures and descriptions to hand over for a port map
            (HD sheets, classic `.grp`), built from the user's own Warcraft I, and undone
            when the match ends. Options go to Maxx444 before anything changes the game.
            **Maxx444 chose A on 2026-12-06**, also because it is the one that carries to
            other players (it needs only the plugin and art built on their own computer,
            and no changed game files, so no test copy and no switcher; B leans on slots
            that exist only where the port's Arcade packages are installed). The two put
            to Maxx444: (A) hand the game changed copies of
            its own sheets of units, with Warcraft I's frames under the Warcraft II units'
            names, built on the user's computer from both games (only the two routes seen;
            reaches loaded workers and later buildings; large files); or (B) hand the port's
            art under the loader's slot names and point the unit types at the slots (small
            files, the same art as the Arcade extension; how the game is pointed at a slot
            is not known yet, and it leans on the loader's own workings). Recommended: A,
            starting with one unit in HD
      - [x] Route A, first trial: the Grunt, HD, port maps in single player (**seen in the
            game on 2026-12-06 with plugin 0.3.1**, after the first try failed for want
            of memory: both are told below; built
            2026-12-06; **installed the same day on Maxx444's word**: the Grunt's sheets
            built into `plugins\w1r-port\data\units` (62 MB, the same files as the trial
            build that was looked at), and the loader's tool said "updated w1r-port 0.2.4
            -> 0.3.0", the installed library being the built one. The installed game and
            the test copy have the same four sheets by size, so the sheets serve both.
            **Not seen in the game yet**).
            - The tool: `w1r-port unit-sheets [--only grunt]` (`unitsheets.rs`) builds, for
              each side with a unit in it, `units_<side>_common_sprites` and `_masks`
              (picture and description) with Warcraft I's frames under the Warcraft II
              sprite's names (`grunt_0`.., `grunt_0_team`..), every other frame copied
              from the game's sheet, all laid out afresh, plus `built.txt` (the game's
              files it was built from, with their sizes). Default folder: the plugin's
              data folder, `w2r\plugins\w1r-port\data\units`. **It runs once, and again
              after either game or the port has changed; never while the game runs**
              (Maxx444 asked, 2026-12-06). Grunt alone: about 3 seconds; sheet 8192 x
              7562 against the game's 8183 x 7447; every other frame checked by eye on a
              sample (Peon, Dragon unchanged)
            - Room: the game's sheets stop at 8192 a side, taken as a limit. All of a
              side fits: the Orc units that go free 27.8 M pixels and Warcraft I's need
              26.9 M; Human 23.6 M against 23.3 M (measured 2026-12-06)
            - The plugin, 0.3.0 (`swap.rs`): when a map begins to load it hands the built
              files over only if "Warcraft I Rules" is on, the map is one of the port's
              and not a saved game, the game says no other machine is in the match, the
              built files are there, and the game's own sheets still have the sizes in
              `built.txt`. A built file the game does not take is followed by the game's
              own, with a warning. The hooks are now in for the watcher or for this,
              whichever needs them, so this works with "Debug Log" off. 72 tests, lint
              clean; `out\plugin\w1r-port-0.3.0.zip`
            - Open: whether the game's "other machines" flag is already right when the
              map begins to load (the plugin warns at match start if it was not); classic
              graphics (the `.grp`); saved games; Lothar (drawn from a sprite outside
              these sheets); a plugin folder with letters outside plain ASCII in its path
              is refused; the art rides on the "Warcraft I Rules" switch, whose label
              says rules (Maxx444 to say whether it gets its own)
            - **First try in the game, 2026-12-06 (UTC): the game stopped with "Couldn't
              load texture Art/hd/unit/units_orc_xswamp_sprites.png (no SOI)"** on the
              third map loaded in one launch (two campaign missions, then the port's map
              from Custom Scenario; test copy, started through the switcher's link). The
              sheet named is the one the game loads right after the two built ones.
              **Cause: the game ran out of room in memory.** It is a 32-bit program (4 GB
              of addresses); the loader's report of that moment
              (`w2r\logs\hang-1796555732.dmp`, its counters) shows it had been up to
              3224 MB of addresses and 2767 MB of memory of its own, against about 1635 MB
              at the most in an ordinary session. A picture needs its memory in one piece,
              and there was no piece left. "no SOI" is only the picture loader's stale
              reason. What filled it, from the loader's own log:
              - The loader gets the two biggest sheets of units ready ahead of time
                ("starting 2 slow images early", its Fast PNG setting; both sides' common
                sheets, about 245 MB each) and hands one over when the game asks for it.
              - **Through the switcher's link the game never picks those up**: the loader
                knows them by the folder's real name (`W2R-test-copy`), the game asks by
                the link's (`W2R-in-use`). Both sheets are then loaded twice in every
                loading: 1610 MB of pictures where the installed game takes 1157 MB
                (`load: images:` lines of 04:40 against every earlier loading). The
                copies got ready stay in memory, about 490 MB a loading; the third
                loading in one launch was the first to need more than there was. This
                does not come from the plugin, and the installed game started from its
                own folder does not have it. **Not measured: whether those copies pile up
                from loading to loading or are freed after a while** (the counters fit
                piling up); 0.3.1's memory lines will show
              - The plugin's own part: a built sheet is no bigger than the game's (8192 x
                7562 against 8183 x 7447), but as 0.3.0 asked for it, the sheet the loader
                got ready for the game would stay in memory beside it. On a player's
                computer, without any link, that alone is about 245 MB a side too many
            - **Made safe at once:** the built sheets were moved to
              `plugins\w1r-port\data\units-off-after-crash`, so 0.3.0 hands nothing over
              (a game already running asks for them, does not find them, and takes its
              own). They went back to `data\units` with 0.3.1
            - **Plugin 0.3.1 (built 2026-12-06; installed the same day on Maxx444's word:
              "updated w1r-port 0.3.0 -> 0.3.1", the installed library being the built one,
              and the Grunt's sheets back in `data\units`, still matching both games' own
              sheets by size):** (1) before a built
              picture is loaded, the game's own is taken and freed with the game's own
              routine (`CrtFree`, which the loader publishes), so nothing got ready stays
              behind; without `CrtFree` nothing is handed over. Where nothing was got
              ready this loads a picture for nothing: time, no room (about a quarter of
              a second for both sides' masks; more with Fast PNG off). (2) Where the
              game was started through a link, the plugin asks for the game's pictures by
              the folder's real name while its hooks are in, so the loader's sheets are
              picked up; a game started from its own folder is left exactly as it was.
              (3) `memory.rs`: the debug log says how full the game is when a map begins
              to load (written at once, with what was decided for the map, so it is
              there if the loading fails), at the start of a match and at its end. 78
              tests, the plugin's 50 also run as a 32-bit program; lint clean;
              `out\plugin\w1r-port-0.3.1.zip`. **Not seen in the game.** Open: whether the
              loader matches the real name as written (its own log line of the early
              sheets is spelled the same way); a built sheet cannot be got ready ahead of
              time, so a loading takes about 0.6 s a side longer than the game's own
            - **Seen in the game, 2026-12-06 (UTC), 0.3.1, Maxx444's match on `W1 orc01`
              (test copy through the link, HD; `logs\w1r-port\2026-12-06_05-37.log`): the
              map loaded and the Grunts are drawn from the built sheet.** The log: "4
              files handed over; 2 of the game's own pictures were taken first and freed";
              the list of reads shows the game got 8192 x 7562 and 8191 x 4957 for the
              Orc common sheet and its masks. Memory: 2901 MB free when the map began to
              load (largest piece 1808 MB), 3131 MB free at the start of the match (2040
              MB); a minute into the match Windows gave 234 MB of the game's own and a
              peak of 1956 MB of addresses, against 3224 MB at the failed loading. From
              the map's beginning to the start of the match: 1.2 s. One loading only in
              that launch: **three loadings in one launch not tried yet**
            - To tell the loader's author (Maxx444 to say): the sheets got ready ahead of
              time are not picked up when the game is started through a link to its
              folder; and a way for a plugin to name another file for a picture before it
              is got ready would spare the taking and freeing
            - **Again on 2026-12-06 (local 16:23 to 16:37), the first launches of Main
              through the link, single player, Warcraft II's own maps, plugin 0.3.3; a
              freeze on Restart Scenario and "Couldn't load texture ... (no SOI)".
              Looked at only, nothing changed.** The plugin keeps no picture (it passes
              each one on and hands back the game's own buffer), its built sheets were
              not in play on those maps, and 0.3.3 changed nothing on this path. What
              the logs show:
              - Memory taken at a map's beginning, by launch: 1166, 1881, 2427 MB
                (16:29) and 1201, 1629 MB (16:33): about 470 MB more with every loading,
                on a new start from the menu as well as on Restart Scenario. The two
                sheets the loader reads ahead are 468 MB together
              - The loader's own counters: 337 to 378 MB of files read in each of those
                loadings against 226 to 237 MB in a loading where the sheets read ahead
                are picked up. The difference is the two sheets' files (49.9 + 52.2 MB),
                so both were read twice in every loading
              - **Why they were not picked up:** the loader keeps the list of pictures to
                read ahead in `w2r\cache\load-order.txt`, by full path, and writes it
                when a loading is summed up (the file's time is 15:34:15.948, the moment
                of the last `load: images:` lines). It still names the Test copy's two
                sheets (`...\W2R-test-copy\x86\data\Art/hd/unit/...`). After the switch
                to Main the loader read the Test copy's sheets ahead at every loading,
                the game asked for Main's, and what was read ahead stayed in memory. In
                single player a loading is summed up only after 180 s (`turn 0` until
                then; in multiplayer at turn 2), and no match of those launches lasted
                that long, so the list was never written anew
              - Follows from that, **not tried**: once one loading in Main is summed up
                (a single-player match left running three minutes, or any multiplayer
                match), the list names Main's sheets and nothing piles up, until the
                next switch. Emptying the list with the game closed after a switch
                should do the same; whether the loader takes a missing list well is not
                tried either (it is the loader's file)
              - **Moved aside 2026-12-06 (Maxx444: "Yes, move it"), game and loader
                closed:** the list is now `w2r\cache\load-order.txt.stale-20261206.bak`,
                unchanged, and no `load-order.txt` is there; the loader's `verify` says
                ok. **Not seen in the game yet.** To look for at the next launch: the
                first loading without "starting 2 slow images early" (or with it and
                still about 230 MB read), and memory at a map's beginning no longer
                about 470 MB higher from loading to loading. To undo: rename the file
                back with the game closed
              - **The switcher now sees to it (2026-12-06, Maxx444: "one list per game.
                Also turn off warcraft1port plugin for the Main, turn it on for the
                copy"; `tools\battlenet-switch.ps1`, not committed).** Two more things
                ride along with a switch:
                - Each game keeps its own list. The one in use is put away under the
                  game it belongs to (`load-order.main.txt`, `load-order.test-copy.txt`
                  in `w2r\cache`) and the other game's is put back. Whose a list is: the
                  game folder its paths name; a list by the link's name is taken for the
                  game that was in use; one that names both games or cannot be placed is
                  set aside as `load-order.set-aside.txt`; a kept list that names the
                  other game is not put back. Nothing is deleted
                - The plugin `w1r-port` is switched off for Main and on for the Test
                  copy, with the loader app's own `disable` and `enable` (which write
                  `state.json` in the loader's compact form)
                - The status view (`-To status`) says whose list is in use, which are
                  kept, and whether the plugin stands as meant
                - Tried on made-up folders with a copy of the settings (nine cases, all
                  as expected, the rest of the settings unchanged)
                - **Run for real by Maxx444 on 2026-12-06, local 18:11 (Main to Test
                  copy), and it did what it should:** Main's list went to
                  `load-order.main.txt`, the Test copy's was put back (the loader read
                  two pictures ahead at the next loading), the plugin came on. Four
                  port-map loadings in two launches followed, memory at a match's start
                  1211, 1320, then 1048, 1102 MB and at its end 731, 852, then 727, 632
                  MB: nothing piles up
                - Today's state brought in line by hand, game closed: the list moved
                  aside above is now `load-order.test-copy.txt` (it names the Test
                  copy's sheets), and the plugin is off (Main is in use; the loader's
                  `list` says "disabled", `verify` ok; the settings before are kept as
                  `state.json.20261206-before-port-off.bak`)
                - **Main with the plugin off, seen 2026-12-06 (one loading, local
                  18:06, no list yet):** 237.7 MB of files read, 104 pictures, 1159 MB,
                  as it should be. The list the loader then wrote names the sheets by
                  the link's name (`...\W2R-in-use\x86\data\...`), which is how the game
                  asks with the plugin off, so read ahead and asked for agree. **Not
                  seen yet: a loading in Main with that list put back** (about 230 MB
                  read is right, about 340 MB is wrong)
                - **A freeze that is not this:** local 18:21:42 the second match of a
                  launch (`W1 orc01`) was left from the pause menu; 5 s later the
                  loader's watchdog saw no hook run, at 15 s it wrote
                  `logs\hang-1796602917.dmp` (stage `BeginNamedWindow:host`), and the
                  game was started anew at 18:22:21. Memory was not short (852 MB taken,
                  3242 MB free), and the plugin's log ends with the match's end: no map
                  had begun to load. The same watchdog lines stand at 16:26 and 16:30,
                  also right after a match was left, the first with 1204 MB taken. So
                  the texture error was memory, **the freeze on leaving a match is
                  something else** (the last lines before it are the loader's own and
                  `w2r-pause-pro`'s). **Maxx444 the same day: "It froze because I used
                  alt+r, R before my fix plugin was installed".** So a known freeze of
                  that key sequence, with a fix of Maxx444's own in a plugin; not the
                  port's and not looked into here
              - For the loader's author (Maxx444 to say): pictures read ahead that the
                game never asks for are not freed, and the list is used though its paths
                lie outside the game folder in use
      - [ ] Every unit of both sides and the workers' loaded looks (Maxx444's word,
            2026-12-06; **built and in place the same day, not seen in the game yet**).
            `w1r-port unit-sheets` with no `--only`, about 10 seconds: Human Footman,
            Peasant (with gold and with wood), Catapult, Knight, Archer; Orc Grunt, Peon
            (with gold and with wood), Catapult, Raider, Spearman. Sheets: Human 8192 x
            7761 with masks 8191 x 3390, Orc 8192 x 7612 with masks 8191 x 4500; all
            within 8192 a side. Checked against the game's own descriptions: every name
            of the game's is there, no kept frame changed, nothing outside the picture,
            no two pictures over each other; each look has as many frames as the game's
            sprite and the same canvas; five mask names more a side (the mounted unit's
            dying frames), which the game does not ask for. Sample frames of every look
            looked at, both sides. The sheets in `plugins\w1r-port\data\units` (8 files
            and `built.txt`) are the same files as the build that was checked, and the
            game's own sheets in both the installed game and the test copy have the
            sizes written in `built.txt`.
            - Expected in the game: about 1.2 s longer to load a port map than with the
              Grunt alone (both sides' big sheets are now built ones, and a built sheet
              cannot be got ready ahead of time)
            - Not in the port's art at all yet, so not in these sheets: the spell
              casters and what they summon, and Lothar (drawn from a sprite outside
              these sheets)
            - First loading with all of them, 2026-12-06 (`W1 orc02`, log
              `2026-12-06_05-43.log`): "8 files handed over; 4 of the game's own pictures
              were taken first and freed"; 1.24 s from the map's beginning to the start
              of the match; 2855 MB free at the start of the match. The loader's own
              summary of that loading confirms the link's answer: every picture of the
              game's is now asked for by the folder's real name, each of the game's two
              big sheets was loaded once (the ones got ready, then freed), and the two
              built ones once each, in about 340 ms against about 580 ms for the game's
              own
            - **Maxx444's look at them, 2026-12-06 (`W1 orc02`, three screenshots):** the
              units are Warcraft I's, and the Peon's pictures with gold and with wood are
              right. Two things said: the Spearman's card picture is not Warcraft I's
              (the panel shows the Troll Axethrower's face), and classic graphics are
              untouched (known and still open: the units there are drawn from the
              classic sprites, which this method does not reach yet). Also seen in the
              screenshots: the panel still says "Troll Axethrower" (names are not done)
            - **Why the Spearman's card picture was missing:** the card pictures in the
              test copy are changed game files put there on 2026-11-30 (`install ...
              icons`); the Raider's and the Spearman's pictures were added to the tool
              on 2026-12-05 and never put into the copy. Answered the portable way and
              not by changing the copy's files again, see the next item
            - Three map loadings in one launch (the case that failed): seen 2026-12-06
              with 0.3.2, see the next item
      - [x] The units' card pictures by the same method (plugin 0.3.2, built 2026-12-06,
            installed the same day on Maxx444's word, **seen in the game by Maxx444 the
            same day**: "yes they show", on `W1 orc04`).
            `unit-sheets` with no `--only` now also builds copies
            of the game's four portrait sheets (`Art\hd\HUD` and `Art\classic\HUD`,
            `Portrait-face.png` and `Portrait-mask.png`; the game loads all four through
            `StbiLoad` after the map's loading has begun, in HD too) with Warcraft I's
            pictures in the stock units' frames: the ten units and Lothar, 44 pictures
            and 40 masks a kind. The descriptions stay the game's, since no frame moves.
            Looked at: Peon, Grunt, Spearman, Raider, both Catapults, Peasant, Footman,
            Archer, Knight, Lothar are Warcraft I's; a frame not touched (Berserker) is
            the game's.
            - Built files now lie side by side under names made from the game's path
              (`Art_hd_HUD_Portrait-face.png`), and `built.txt` lists them in lots: each
              side's sheets of units, and the card pictures. The plugin takes or leaves
              each lot by itself, and its log says which lot was left out and why
            - **The test copy:** its four portrait sheets were the changed ones of
              2026-11-30, and with those the plugin leaves the card pictures alone. Put
              back on 2026-12-06 with the install of 0.3.2, on Maxx444's word, from the
              copy's `stock-backup` (the same files as the installed game's; checked
              byte for byte after the copying). `w1r-port install --copy <copy> icons`
              undoes that. So on the test copy the card pictures are now Warcraft II's
              wherever the plugin's art is off (multiplayer and Arcade games)
            - Installed 2026-12-06: the loader says "updated w1r-port 0.3.1 -> 0.3.2" and
              `verify` says ok; the sheets with the card pictures are in the plugin's
              `data\units` (13 files, the same as the checked trial build), and for both
              games all three lots' stock sizes match, so nothing should be left out
            - Seen 2026-12-06 on the test copy, single player: `W1 orc03`, then `W1 orc04`
              in the same launch. The plugin's log names all three lots as handed over
              both times (12 files, 8 of the game's own taken first and freed), no lot
              left out. Memory at match start: 949 MB taken on the first map, 1394 MB on
              the second (largest free piece 1140 MB, then 667 MB).
            - **Three map loadings in one launch: done** (the case that failed before).
              The same launch went on to a third loading (`W1 orc04` again), read from
              the plugin's log afterwards: 949, 1394 and 1396 MB taken at the three
              match starts, and 919, 829 and 716 MB at the three match ends. So memory
              is given back after each match and does not pile up
            - 81 tests, lint clean; `out\plugin\w1r-port-0.3.2.zip`. A stamp with card
              pictures in it must not be given to 0.3.1 (it would hand nothing over), so
              the sheets are built into the plugin's folder only together with 0.3.2
      - [ ] After that: terrain and portraits by the same method, so that a player needs
            no changed game files (Maxx444, 2026-12-06: portable for other users, no
            switcher)
- [x] Answers first (2026-12-03): `reads.txt` begins with a short block that answers the
      watcher's questions outright, worked out from the list under it: in how many map
      loadings the game held the map's path when the loading began, and whether that path is
      one of the port's maps; and for the time before the first map, for each loading and
      for the time after it, how many files were asked for, through which read, how many the
      game did not get, how many were asked for off the main thread and how many are terrain
- [x] `w1r-port logs` (2026-12-03) collects a sitting: it copies the plugin's files and picks
      the plugin's lines and every error out of the loader's log (the last two runs of the
      game by default) into `out\logs\<date and time, UTC>\`, with a `summary.txt` on top
      that repeats the answers block and the plugin's warnings. It only reads the loader's
      folders, and replaces the Windows user's name in folder paths by `<user>` in what it
      copies. Tried on this computer without the plugin installed (it says so and writes
      nothing) and on a made-up loader folder; not yet on a real sitting
- [x] Checked by the tool: 20 tests, one of which reads `plugin.json` with the loader's own
      strict reader, so a manifest the loader would refuse fails the tests. The shapes of
      the three routines are the ones the loader publishes, and each was checked against the
      game's program (build 1.0.2.2818): `SFileOpen` clears its four arguments itself, the
      other two leave that to the caller. Packed as `w1r-port-0.2.0.zip`
- [x] **The watcher's list read** for one stock map (2026-12-03, a single-player game of
      25 minutes on `OrigMaps\Multi\war8.pud`, forest; 340 requests, none refused, no
      warning; collected in `out\logs\2026-12-03_212229Z`). What it showed:
      - **Whether the game holds the map's path depends on where the map comes from**
        (corrected the same day from a second game, collected in
        `out\logs\2026-12-03_220355Z`). For a map that ships inside the game
        (`OrigMaps\Multi\war8.pud`) the loader's `SelectedMapPath` was empty when the map
        began to load and at the start of the match, and the game asked for the `.pud`
        through `SFileOpen` before the loading began. For a map that is a file in the game's
        `Maps` folder (`...\Maps\...\Broken Woods.pud`) it was the other way round:
        `SelectedMapPath` held the whole path when the loading began, and the `.pud` was not
        asked for through `SFileOpen` at all. **The port's maps are files in the `Maps`
        folder, so the frame as it is written should know them in time.** Not yet seen on
        one of them
      - Terrain, all through `SFileOpen` by short paths: `Art\bgs\Forest\nf_wall.bin`,
        `nf_tree.bin`, `nf_rock.bin` before the loading begins; `forest.ppl`, `.vx4`, `.vr4`
        while it runs, with `Art\hd\bgs\bgs_Forest.json`, `bgs_water_Forest.json`,
        `bgs_Fow.json`, `Art\hd\classic\classic_forest.json` and `forest_mapColors.bin`;
        `forest.cv4` after it. The one request through `TextureFileRead` was
        `classic_forest.png`, by its full path and off the main thread
      - **Not seen through either read:** the pictures of the HD sheets (`bgs_Forest.png`
        and the like). Only their `.json` is asked for here, so the HD pictures come in by a
        routine the watcher does not hook. Open: which
      - The loader itself hands the game files the same way: 72 requests through `SFileOpen`
        while the map loaded were for files under the loader's own `art` folder, by full
        path (its extension units). The loader's hooks on the same three routines and ours
        were in together for the whole match without an error
      - Asked for before the map began to load: `rez\unitdata.dat`, `rez\upgrades.dat`,
        `art\human.grp`, `rez\fileflt2.tbl` (whether again for a second map is not known:
        one map was loaded). Unit pictures (`.grp`) and sounds are asked for
        after the loading, and sounds go on being asked for during the match
      - Still to do: the same on one of the port's maps, and with HD and classic graphics
        told apart
- [x] Installed (2026-12-03) with the loader's own tool, from the package file: the loader
      took the package, lists the plugin as enabled with its two permissions, and the library
      it put in place is byte for byte the one built here. The loader's core on this computer
      is 2.15.3 since that day; the routines' shapes were checked against what 2.15.1 published
- [x] **Loaded in the game** (2026-12-03, by Maxx444, loader core 2.15.3): the loader loaded
      it, its switches were found on the options screen and turned on, the three hooks went
      in without a restart and came out again when the switch was turned off, `log.txt` and
      `log-previous.txt` were written, and `w1r-port logs` collected the sitting. On a stock
      map it said "not a Warcraft I map; single player; would act: no". Not yet seen: one of
      the port's maps. Its line for the game closing is not in its log, and the loader's log
      has no closing line for that run either; nothing was lost, since the list is written
      at each step
- [x] **Noticed in that game by Maxx444: pathing and attack commands felt off.** Maxx444's
      reading (2026-12-03): it was the pathing plugin's "Waypoint pathing (experimental)"
      option, not the port's plugin. The loader's log fits: the pathing plugin put groups
      into its "RangedBack" formation 230 times in that match, and formations belong to that
      option alone (it is off by default); the match also played "with A* pathing (single
      player: the setting)". The option was switched off after the match. The port's plugin
      hooked only the two file reads and the map loading. A later game the same day
      (`Broken Woods.pud`, single player) was played with the option off and "Watch File
      Reads" on: the pathing plugin logged no formation in it, and Maxx444 found pathing
      normal in it. So the port's watcher, with its three hooks in, did not cause it
- [x] **The probe file read** (2026-12-05). Written since 2026-12-03: 22 of 22 tables read
      in every match, about 120,000 bytes. Three were worked through (`war8.pud` and
      `Broken Woods.pud` in single player, `Stonewood Valley.pud` in multiplayer) and
      checked byte for byte against the game's own files. `docs/formats.md`, "The game's
      tables at the start of a match", has it table by table. In short:
      - The unit numbers (`UnitTypeMaxHp`, `UnitTypeFootprint`, `UnitTypeFlags`) are the
        tables of `Rez\unitdata.dat`, and the upgrade numbers (`UpgradeTimes`,
        `UpgradeGold`) those of `Rez\upgrades.dat`, **with a few changes on top that are
        in neither file**: Skeleton 60 hit points for the file's 40, Gryphon Rider and
        Dragon 2250 gold for 2500, and twelve upgrades cheaper or quicker. The same in all
        three matches (a fourth change, to piercing damage, was found with 0.2.1, below)
      - `AllowedUnits`, `AllowedSpells` and `AllowedUpgrades` are six blocks of sixteen
        (one a player), in the order of a map's allowed section. Everything was allowed
        in all three matches, so a forbidden bit has not been seen yet. This is the lead
        for the upgrades that change a unit on the port's maps (Ranger, Berserker,
        Paladin, Ogre-Mage)
      - `CardTable` is 120 cards: the 110 unit types and ten more. The units' cards are in
        the program's own data; 26 building cards are somewhere else at every run, so
        something builds them while the game runs. The read (4096 bytes) holds the
        buttons of seven cards only: to read every card the plugin has to follow each
        card's own pointer
      - `ProductionRequirements`, `ProductionChecks`, `UnitVoiceTable` and
        `HudPortraitByType` hold routines, not numbers. Which unit types share one is
        read; what each routine does is not
      - `MapTileset` tells the terrain and `PlayerRaces` the sides (it matched the loader's
        own line). `UnitIconTable` gives the card pictures: it confirms the ten picture
        numbers `w1r-port icons` uses, all but Lothar's, which lies past the read
- [ ] Not settled by the probe: which spell each number in `SpellManaCost` belongs to;
      what `UpgradeLevels` holds (all zeros at a match's start); and whether a port map's
      own unit numbers are the ones in these tables during its match (no port map has
      been played with the plugin yet)
- [x] The plugin read the three unit tables 512 bytes each, which ends inside the gold
      column and before most of the others (range, armor, damage, missile), and the buttons
      of seven cards only. **Made whole in 0.2.1** (built 2026-12-05): the unit data is read
      from the hit points to its end, the upgrades and the card pictures whole, and every
      different card is followed to its buttons. The building cards lie outside the game's
      program, where the loader's read does not go, so the buttons are read with Windows'
      own call (`ReadProcessMemory` on the game itself): it only reads, and says "not
      readable" where a plain read would bring the game down. 24 tests. Packed as
      `w1r-port-0.2.1.zip`
- [x] 0.2.1 **installed** (2026-12-05) with the loader's tool, from the file ("updated
      w1r-port 0.2.0 -> 0.2.1"): enabled, the installed library is the built one, and the
      settings and the data folder of 0.2.0 were kept ("Watch File Reads" still on)
- [x] 0.2.1 **run in a match** (2026-12-05, `Garden of war BNE.pud`, multiplayer; collected
      in `out\logs\2026-12-05_091628Z`): 22 of 22 tables read, every one of the 64 different
      cards followed to its buttons (38 in the game's program, 26 outside it), no warning.
      The seven cards that were readable both ways came out the same both ways. What it
      showed (`docs/formats.md`, the end of "The game's tables at the start of a match"):
      - The unit data in memory is `unitdata.dat` table for table, each rounded up to
        **eight** bytes (the note said four; corrected), with six numbers changed by the
        game: Skeleton hit points, the gold of Gryphon Rider and Dragon, and, new, the
        **piercing damage of the Archer, Axethrower, Ranger and Berserker: 7 for the
        file's 6**
      - Other parts loaded into the game write into the cards: the 26 building cards are
        built by one of them, and the casters' spell buttons carry routines of another.
        Which plugins these are is not found out. The port's plugin must add to a card as
        it finds it, not write back an earlier copy
- [ ] Still to see: a probe from one of the port's own maps (whether the map's own unit
      numbers are in these tables during its match, and a hall "found")
- [x] The two readings the frame made on trust (2026-12-03): `SelectedMapPath` is the path of
      the map being played, as text, for a map that is a file in the `Maps` folder, and is
      empty for a map that ships inside the game (see the watcher's list above); the first
      byte of `NetworkedMatch` was 0 in three single-player matches, and the frame said
      "multiplayer" in six networked ones (2026-12-04 and 2026-12-05), so it tells the two
      apart
- [ ] The frame's line on a hall standing on the map said "no hall is among them" at the
      start of every match so far. Looked into on 2026-12-05: the question the plugin puts
      to the loader is right (any owner; unit types 74 and 75), and the loader's own log
      shows each of those matches beginning with one or two idle workers, so most likely
      no hall stood yet. Proven only when a match that starts with a hall says "found":
      a port map does, its halls are placed
- [ ] For a map that ships inside the game the frame cannot name the map (it says "no map
      path"). No harm to the port, whose maps are files; the `.pud` the game asks for
      through `SFileOpen` would name it if that is ever wanted. Not planned
- [ ] A list of its maps from the converter, in place of knowing them by file name

## 6. Missions

Reading is started: every level's goal is read. A goal that ends a mission is the plugin's
item 26. Briefings and the campaign order wait.

- [ ] Goals (Human mission 1: build 6 farms and a barracks). Lead, 2026-11-29: the level header
      has a mission-flags byte (0x8E) and a rescue count (0x92); the flags fitted the ten
      levels first checked (tutorial, destroy, rescue). See `docs/references/war1edit-war1load-reference-2026-11-29.md`.
      **Read for every level, 2026-11-29** (`w1r-port goals`): the goal byte fits all 24
      missions and all 71 levels (the two tutorials, the two rescues, "save tower" in Orc
      mission 6, every two-player map, every dungeon custom map). What the game does for
      each bit is still War1Edit's description, not read in the program. **PLUGIN (26)** for a goal that ends the mission: triggers
      run only in an Arcade game, so the plugin does it in single player
- [ ] **DO IT NOW (19)** Dungeon doors and mission exits (terrain markers 12 and 32, same
      reference)
- [ ] Orc attack routes (the fourth job, in its turn)
- [ ] How the computer plays: keeps and rebuilds what the level gave it. **Third job** after the
      units port and the unit numbers (Maxx444, 2026-11-29; plan item 4;
      `docs/w1r-port-ai-reminder-system-subplan.md`)
- [ ] **ONHOLD** Briefings
- [ ] **ONHOLD** All 24 missions playable in order

## 7. Packaging (not started)

- [ ] **ONHOLD** Campaign data pack
- [ ] **ONHOLD** Offer it to Beau as a total conversion on the Mod Loader page, or install by
      file. Whether he would accept a Warcraft I conversion was asked on 2026-11-29

## 8. Housekeeping

- [x] Repository on GitHub: `Maxx444/w2rML-w1r-port`, public since 2026-11-29, our code under
      the MIT licence
- [x] Plans reviewed and corrected, 2026-11-29 (`docs/plan-review-2026-11-29.md`; the sub-plans
      are `docs/w1r-port-*.md`)
- [x] No Blizzard art, sound or maps in the repository; everything the tools write is ignored
- [x] Claude can drive the game itself for tests (2026-11-28). It needed the "run as
      administrator" compatibility setting taken off Battle.net, and clicks sent as press, short
      wait, release
- [ ] Automated tests: 14 since 2026-11-29, 20 by 2026-11-30 (`cargo test`). Thirteen need no
      game: the frame rows, the walking pace, a map's unit data (numbers going in, the Human
      Catapult's shot, a building's fields), and the plugin's decisions. The others read the
      installed game where there is one (every level file reads with nothing left over, the
      goal bytes, the program's numbers) and pass idle where there is none. Not covered:
      terrain, tilesets, the map writer as a whole
- [x] The style warnings from the lint are cleared (by the tool, 2026-11-30): 19 warnings, and
      `cargo clippy --workspace --all-targets -- -D warnings` now passes. Checked that nothing
      the tool writes changed: the 187 maps, both unit packages and the card pictures (76
      files) came out byte for byte the same
- [x] **A check on GitHub** (`.github/workflows/test.yml`, added 2026-11-30): on every push to
      `main` and every pull request it runs the tests and the lint, with warnings counted as
      failures, on Rust 1.99.1. First run seen green on 2026-11-30, for commit `69b4ae9`.
      GitHub notes that the step fetching the code (`actions/checkout@v4`) uses an older
      Node.js and should be moved to a newer version some time; it is a notice, not a failure
- [ ] Confirm the unit-data layout against a published PUD format description

## Decisions waiting for Maxx444

See "Open questions" in `docs/plan/warcraft-1-port-plan.md`.

- ~~How the computer should play (item 4)~~ decided 2026-11-29: the third job
- ~~A Warcraft I balance switch (item 5)~~ decided 2026-11-30: un-parked, one module of the
  plugin ("Do it now", list F, item 27)
- ~~When to talk to Beau about a total conversion entry (item 3)~~ done 2026-11-29: notes and
  questions sent. He answered on 2026-12-01, neither a yes nor a no; decided from it on
  2026-12-02: the plugin hands the game the files in memory ("Do it now", list F, point 4)
- Stacked buildings: spread them, drop the extras or leave them ("Do it now", item 15)
- ~~The Keep and Castle step in our maps~~ decided 2026-11-29: take it away altogether
  (section 2)
- ~~How to work round what waits for Beau~~ decided 2026-11-29: a plugin of our own, as an
  interim choice ("Do it now", list F)
- The stand-in suggestion in pull request 1 ("Do it now", item 23)

## How to keep this file

Tick a box only after seeing it work, and add the date. When a box is ticked from a game, say
which level. Update the two counts at the top whenever a level is built or played.
