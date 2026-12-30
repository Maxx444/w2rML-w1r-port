# w2rML-w1r-port

Warcraft: Orcs & Humans inside Warcraft II Remastered, loaded through the W2R Mod Loader. MIT licensed.
Development build by Maxx444. Work in progress: it builds every Warcraft I level and tileset as
Warcraft II Remastered maps and tilesets, and eleven units, of which the first nine were **seen
in a game on 2026-12-05** (in Arcade games) and the Raider and Spearman are built but not yet
seen; missions, buildings and the computer's behaviour are not done. `TRACKER.md` says what has
been seen working.

It converts from **your own installed games**. No Blizzard art, sound or maps are in this repository,
and nothing it produces may be committed or hosted (see `.gitignore`).

## What works

```
cargo run -p w1r-port -- check                       # read every level, list what each uses
cargo run -p w1r-port -- info human01                # resources, units, roads, objective
cargo run -p w1r-port -- render human01              # out\human01.png: the map as a picture
cargo run -p w1r-port -- render one_f01 --variant 3  # custom maps have several possible starts
cargo run -p w1r-port -- units                       # every unit type: hit points, size, sight, walking pace, shot, where it is used
cargo run -p w1r-port -- goals                       # every mission's kind of goal, rescue count and objective text
cargo run -p w1r-port -- tileset forest              # a tileset as Warcraft II files (classic, tables, HD, minimap), in outcargo run -p w1r-port -- tileset winter              # the forest in the colours of your own Warcraft II winter (see "Winter and Wasteland" below)
cargo run -p w1r-port -- tileset wasteland           # the forest in the colours of your own Warcraft II wasteland
cargo run -p w1r-port -- unit-sheets                 # the units and all terrain as built files for the port's plugin, in the Mod Loader's folder for it
\
cargo run -p w1r-port -- pud human01                 # a level as a Warcraft II map with Warcraft I's unit numbers, in out\maps
cargo run -p w1r-port -- all                         # every level and every start of every custom map: 187 maps
cargo run -p w1r-port -- unit human                  # Footman, Peasant, Catapult, Knight, Archer and Lothar in place of Warcraft II's, as one Mod Loader extension folder in out\ext
cargo run -p w1r-port -- unit orc                    # Grunt, Peon and Catapult the same way, and the Raider and Spearman in place of the Ogre and the Troll Axethrower
cargo run -p w1r-port -- unit footman                # one unit alone
cargo run -p w1r-port -- unit footman --new-slot 20  # the same art as a new unit beside Warcraft II's
cargo run -p w1r-port -- icons                       # those units' card pictures in copies of Warcraft II's portrait sheets, in out\icons
cargo run -p w1r-port -- save <file.SAV>             # say what a saved game of the 1994 game (a fan level) holds
cargo run -p w1r-port -- pud <file.SAV>              # a fan level as a Warcraft II map, in out\fan-maps
cargo run -p w1r-port -- install --copy <test copy> forest dungeon icons   # copy built tilesets, card pictures and maps into a TEST COPY of Warcraft II
cargo run -p w1r-port -- frames <sheet.json> --list  # look inside a picture sheet of either game; name frames to cut them out
cargo run -p w1r-port -- pngbench <sheet.png>        # how fast a sheet decodes, as it is and with each encoder setting
cargo run -p w1r-port -- logs                        # after a game sitting: what the port's plugin wrote, and its lines in the Mod Loader's log, into out\logs
```

**The `unit` commands write Mod Loader extensions (`.w2rx` once packed), and those are for
multiplayer only at this time.** The loader runs an extension only in an Arcade game; a
single-player game does not carry one. Nine units of `unit human` and `unit orc` were seen in
Arcade games on 2026-12-05; what was found wrong there is in `TRACKER.md`. Single player will get
the units by a different route (the port's plugin, handing the game the files in memory). For
rules a map cannot carry (building requirements, goals that end a mission, spell costs,
speed) the port uses a plugin of its own in the meantime, decided on 2026-11-29. Its first
version only looked and logged, and was first loaded in a game on 2026-12-03. The plugin is in
`crates/w1r-plugin`; since 0.4.0 it hands the game Warcraft I's units and terrain on the port's
maps in single player, from files `unit-sheets` builds on your own computer, and no file of the
game's is changed (see its `README.md`). See `TRACKER.md`.

## Winter and Wasteland: two tilesets Warcraft I never had

Warcraft I has three kinds of ground: forest, swamp and dungeon. Warcraft II's setup screen
offers four tilesets for any map: Forest, Winter, Wasteland and Swamp. So that a port map shows
something sensible whichever is chosen, two tilesets were made up (Maxx444, 2026-12-07), and
the forest and the swamp were changed to fit together:

- **Winter (new).** The shapes of Warcraft I's forest in the colours of your own Warcraft II
  winter: grass becomes snow, water the winter's water, the light rim of a shore ice, trees
  snowy pines, walls winter stone. Dirt, roads, bridges and stones stay as they are. A pixel
  keeps its rank: as light among the forest's grass as its new colour is among the game's snow.
- **Wasteland (new).** The same work with the colours of Warcraft II's wasteland: grass becomes
  its cracked ground, a shore's rim its mud, trees its trees, walls its stone. Only the earthy
  colours of the game's ground are taken, since its grey stones would speckle the grass.
- **Forest and swamp (changed).** The two are written with one shared set of map tile numbers
  (594 in 44 groups), each tile leading to its partner in the other tileset, so a forest map
  can be shown as swamp and a swamp map as forest. Winter and Wasteland use the forest's
  numbers, so they fit every forest or swamp map too.
- **Dungeon.** A dungeon map is the dungeon whatever tileset is chosen: its tiles have no
  counterparts outdoors.

Both are built for classic and HD graphics from your own two games (`w1_formats::winter`,
`crates/w1r-port/src/hdwinter.rs`), and the tool will not take its colours from a tileset that
is not the game's own. The plugin hands the right one over by the kind of map and the tileset
chosen. `docs/formats.md` has the rules pixel by pixel ("Winter: the forest in Warcraft II's
winter colours", "One set of map tile numbers for forest and swamp", "Terrain for the plugin").

Where they stand (2026-12-09): the wasteland sample was looked at outside the game and found
good; both were handed over in a game on 2026-12-09 without a fault in the logs, and have not
been looked over in the game yet. Known gaps:

- there are no snowy or wasteland buildings: under both, buildings are Warcraft I's forest ones;
- a swamp map under Winter shows the forest's small brown dirt corners along its shores;
- under Wasteland in classic graphics the forest's stone path turns orange, and in HD the
  shore's mud rim is thin.

`seam` and `fit` are measuring tools for HD tile sheets (see `docs/formats.md`).

`out\` holds what the tools write and `share\` pictures kept to show other modders. Both are made
from Blizzard's art and are ignored by git.

`--game <folder>` points at Warcraft I Remastered (default `C:\Program Files (x86)\Warcraft I Remastered`).

## Layout

| Path | What |
|---|---|
| `crates/w1-formats` | readers: tileset, terrain, level, tile tables, resource numbers, picture; writers: Warcraft II tileset and map |
| `crates/w1r-port` | the command-line tool |
| `crates/w1r-plugin` | the port's plugin for the W2R Mod Loader |
| `docs/formats.md` | each file format and the evidence for it |
| `docs/phase0-findings.md` | what is possible through the Mod Loader, and what is not |
| `docs/resource-ids.tsv` | the game's resource number -> file table |
| `TRACKER.md` | the build tracker: a checklist of what is done, what was seen working, and what is next |
| `docs/plan/warcraft-1-port-plan.md` | the overall plan, what is decided and what is still open |
| `docs/references/` | notes on other people's Warcraft I and II modding work that was read for this project, with licences |

## References and licences

- **Our own code and notes are under the MIT licence** (`LICENSE`). That covers what is written
  in this repository. It does not cover Blizzard's games or anything made from their files, and
  it does not change the terms of other people's projects named below.
- Our code is written fresh from the game files. Format knowledge was also read from the Wargus project
  (`war1gus`, GPL-2.0); no code is copied or translated from it.
- Warcraft II side: PUDForge (MIT) and Beau's `w2r-sdk` (MIT) may be linked or ported, with credit.
- [RuneFoundry](https://github.com/pudforge/RuneFoundry) (MIT, Copyright (c) 2026 pudforge) by
  [Milestone](https://discord.com/users/506521863674134540): used as a reference for Warcraft II
  Remastered mission objectives and AI scripts. Not bundled; not a substitute for the W2R Mod Loader.

## License

MIT, see [LICENSE](LICENSE). Each crate also carries a `LICENSE-MIT`.
