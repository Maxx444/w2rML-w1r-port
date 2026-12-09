# Warcraft I Port (plugin)

The Warcraft I port's own plugin for the W2R Mod Loader. It is where rules go that a map cannot
carry, and since 2026-12-02 also where the game is to be handed Warcraft I's files when one of
the port's maps loads.

**Since version 0.3.0 it changes what the game draws, and nothing else** (0.3.1 made that safe
for the game's memory, see "Memory" below; 0.4.0 added the terrain; this is 0.4.1, which mends
what the first matches with it showed, see "Memory" too). On the port's
maps in single player it hands the game Warcraft I's pictures for the units that have been built
(see "Units in single player" below) and Warcraft I's terrain (see "Terrain" below). No rule is
changed, and no file of the game's is touched. Everything
else it does is looking and writing down. It asks
for two permissions: reading the game (`game.read`) and the loader's hooks (`hooks.raw`, which
the loader shows as dangerous because a hook runs outside its crash guard). The hooks are used
by the file watcher while its switch is on, and for handing over the built pictures while
"Warcraft I Rules" is on and pictures have been built. Since 0.2.1 the probe uses that
permission for one more thing: it asks the loader where the game's card table is in memory, and
writes the place down.

At the start of a match it:

- reads which map is played and whether other machines are in the match;
- writes one line to its debug log saying whether it would act. It would act only on a map
  the port's converter made (`W1 ....pud`), in single player, with its switch on;
- writes what a Town Hall's full hit points are in the game's table and what a hall standing on
  the map has, at that moment and again on the first frame drawn. That shows how early a plugin
  gets its turn, which the balance switch will depend on;
- with "Write Probe File" on, writes what it can read of the game's named tables into the
  match's file in its log folder. That file is how the next versions learn the tables they need.
  Since 0.2.1 the unit data is read to its end, the upgrades and the card pictures whole, and
  every command card's buttons are written down: the card table says where each card's buttons
  are, and they are read from there. The building cards lie outside the game's program, where
  the loader's read does not go, so the buttons are read with Windows' own call for reading a
  program's memory (`ReadProcessMemory`, on the game itself). It only reads, and it answers
  "not readable" where a plain read would bring the game down.
  Since 0.2.2 it also writes down the game's looks, read the same way: which sprite each unit
  type and each worker with a load is drawn from, and which looks the loader has filled. That
  is the check before the plugin points a loaded worker at Warcraft I's pictures.

## Units in single player (since 0.3.0)

The loader's extensions give the port's units their Warcraft I art in multiplayer; in single
player they are not in force. There the plugin does it (Maxx444's decision of 2026-12-06).

**How.** The game finds a unit's HD frames by name in a large sheet for each side
(`Art\hd\unit\units_orc_common_sprites.png` with its `.json`, and `_masks` for the player's
colour). The port's tool builds a copy of such a sheet in which Warcraft I's unit sits under the
Warcraft II unit's frame names:

    w1r-port unit-sheets

It is run **once**, on the player's own computer, from the player's own two games, and again
after either game or the port has been updated. Nothing is converted while the game runs. The
copies go into the plugin's data folder (`w2r\plugins\w1r-port\data\units`) with a
`built.txt` that says which of the game's files they were built from; they are not shipped.

When a map begins to load the plugin decides (for the terrain a little earlier, see
"Terrain" below), and hands the copies over only if all of this holds: "Warcraft I Rules" is on; the map is one of the port's (`W1 ....pud`) and not a saved
game; the game says no other machine is in the match; the built files are all there; and the
game's own sheets still have the sizes written in `built.txt`. Otherwise the game gets its own
files, as it does on every other map. If the game does not take a built file it is given its
own after all, and the plugin warns in the loader's log. There is nothing to undo: the game's
files on disk are never touched, and the next map is decided afresh.

**What is covered.** Whatever `unit-sheets` was run for: with no `--only`, every unit the port
converts on both sides, the workers carrying gold and wood, the buildings that have a true
counterpart, (since 0.3.2) the units' card pictures, and (since 0.3.3) all of these in classic
graphics too. The tool also builds what these units shoot (the arrow, which the Spearman
throws too in the place of the Axethrower's axe, the catapults' stone and where it lands), in
both graphics; the plugin needs no newer version for them. Not yet: saved games, the units'
sounds and names, the spell casters, fire and the other effects.

### Terrain (since 0.4.0)

Warcraft II draws a map in the tileset chosen on the setup screen (Forest, Winter, Wasteland,
Swamp), from fourteen files of that tileset. Before 0.4.0 the port's terrain had to be put in
the game's folder in the place of those files. Now `unit-sheets` builds the terrain too, and
the plugin hands it over like the sheets of units: the game's folder stays as it was installed.

Which terrain a map gets goes by the kind of map, which the plugin reads from the map file (the
tileset the converter wrote into it):

| Kind of map | Setup screen says | The map is shown in |
|---|---|---|
| forest or swamp | Forest | Warcraft I's forest |
| forest or swamp | Swamp | Warcraft I's swamp |
| forest or swamp | Winter | Warcraft I's forest in the colours of Warcraft II's winter |
| forest or swamp | Wasteland | Warcraft I's forest in the colours of Warcraft II's wasteland |
| dungeon | any of the four | Warcraft I's dungeon |

A dungeon map is the dungeon whatever was chosen, because a dungeon's tiles are numbered in
their own way and no other terrain fits its map. Nothing is written into the game's memory for
that: the dungeon is built once for each of the four tilesets, and the plugin hands over the
one for the tileset the game asks for.

**When it is decided.** The first file of a tileset the game asks for is its wall table
(`Art\bgs\Forest\nf_wall.bin`), and it asks before the map begins to load. The game holds the
map's path by then, so the plugin decides there, on the same conditions as for the units, and
looks at the first kilobyte of the map file for its kind. A saved game is known only when the
map begins to load: from there on it gets the game's own terrain, and this version does not
cover saved games.

**The built files** are in a folder for each terrain beside the other built files
(`data\units\terrain-outdoor-forest`, `terrain-dungeon-winter`, ...), eight in all, each a lot of
its own in `built.txt` (a closing line `terrain`, the kind of map, the tileset, the folder). A
terrain is left out, and the game's own shown, where one of the game's fourteen files has
another size than the one it was built from. That is the case in a game folder whose terrain
was replaced by hand, as the port's `install` did before: put that folder's own files back, or
the plugin leaves its terrain alone.

The classic sheet of a tileset holds its tiles and its units together, so since 0.4.0 it
belongs to the terrain's lot: with no terrain ready, classic graphics stay the game's own.

In multiplayer nothing is handed over, as for the units.

### Classic graphics (since 0.3.3)

The game's classic graphics (F5 in a match) draw every unit and building from one sheet for
each terrain, `Art\hd\classic\classic_<era>.png`: a picture of palette entries that also holds
that terrain's tiles. `unit-sheets` paints Warcraft I's classic pictures over the stock frames
in a copy of it, and the plugin hands the copy over. The game reads that file through another
routine than its HD pictures (`TextureFileRead`), which the plugin only watched before 0.3.3.
The copy is built from the classic sheet of the game folder the tool is pointed at; in a game
folder whose classic sheet is another, that lot is left out and classic graphics stay the
game's own.

### The units' card pictures (since 0.3.2)

The face in the selection panel and on a train button comes from four sheets of the game's
(`Art\hd\HUD\Portrait-face.png` and `Portrait-mask.png`, and the same two under
`Art\classic\HUD`; the game loads all four in HD too). `unit-sheets` builds copies of them with
Warcraft I's pictures in the stock units' frames, and the plugin hands them over like the
sheets of units. Their descriptions stay the game's own, because no frame moves.

The built files lie side by side in `data\units`, each named after the game's file with the
strokes of its path turned into underlines (`Art_hd_HUD_Portrait-face.png`). `built.txt` lists
them in **lots**: a side's sheets of units, or the card pictures. Each lot is taken or left out
by itself. A lot is left out when one of the game's files it was built from has another size
now, and the log says which; the other lots are still handed over. That is what happens in a
copy of the game whose portrait sheets were replaced by hand: the plugin leaves that copy's
own sheets alone.

### Memory (since 0.3.1)

The game is a 32-bit program: all it holds must fit in 4 GB of addresses, and one loading of a
map passes over 1 GB of pictures through it. The first trial of 0.3.0 ended in "Couldn't load
texture ..." on the third map loaded in one launch: the game had run out of room (the loader's
report of that moment shows it had been up to 3.2 GB). Two things came together, and 0.3.1
answers both:

- **The loader gets the two biggest sheets of units ready ahead of time** (its "Fast PNG"
  setting; about 245 MB each). When the plugin simply asked for a built file instead, the sheet
  got ready would have stayed in memory beside the built one. Now the plugin first takes the
  game's own picture, frees it with the game's own routine (`CrtFree`), and only then loads the
  built one. Where nothing was got ready that loads a picture for nothing, which costs a little
  time and no room. If the loader does not give `CrtFree`, nothing is handed over.
- **A game started through a link to its folder** (as a test copy can be) asks for its pictures
  by the link's name, while the loader knows what it got ready by the folder's real name. The
  two big sheets were then loaded twice in every loading, and the copies got ready stayed in
  memory: 1610 MB of pictures in a loading that otherwise takes 1157 MB. While its hooks are in,
  the plugin now asks for the game's pictures by the folder's real name. A game started from
  its own folder is not affected and nothing is changed for it.

The debug log now says how full the game is, each time a map begins to load, at the start of a
match and at its end: `memory: ... MB of the game's addresses taken, ... MB free, the largest
free piece ... MB`. The line for a map that begins to load is written at once, with what was
decided for that map, so it is there even if the loading fails.

#### 0.4.1: both names, and a lot kept in step

The first matches with 0.4.0 (2026-12-09) showed units as pieces of other pictures from the
fourth map loaded in one launch on. Two things again:

- **The loader knows a sheet it got ready by the name it was last asked for by.** In a game
  started through a link that may be the link's name or the folder's real one, whichever the
  last loading used (a launch with the plugin off uses the link's). The plugin took the game's
  own picture under the real name only, so a sheet got ready under the link's name stayed in
  memory, about 490 MB for the two a loading, until a built sheet no longer fitted. Now the
  game's own picture is taken and freed under both names before a built one is loaded. In such
  a game one of the two is always loaded for nothing, which costs time (reckoned at about a
  second a loading, not measured) and no room. A game started from its own folder has one name, and nothing changes
  for it.
- **A lot's files are kept in step.** When the game did not take a built sheet it got its own
  picture, but the sheet's description and masks were still the built ones, which is what drew
  the pieces. Now a lot's pictures are loaded one after another, and its other files wait for
  the one being loaded (30 seconds at the most). Once the game has not taken a picture,
  whatever is asked for of that lot afterwards is the game's own, and a description always
  follows its own picture. So a lot that fails shows Warcraft II's pictures, whole, for that
  map; the next map is decided afresh. What was handed over before the failing picture stays
  (for a terrain: its tables), since the game already has it.

When the game does not take a built file, the loader's log gets a short warning that names the
lots and says what to do (close the game and start it again), and the plugin's own report of
the match begins with the counts: `handed over: N files; NOT taken by the game ...: N (lots);
N more of the same lots left as the game's own ...; N of the game's own pictures were taken
first and freed ...`. Before, the counts came after the list of lots and were cut off with it.

Not seen in the game yet. Not covered: a sheet the loader gets ready under the name of a
cosmetic pack's file (loader 2.10.0) is expected to be taken through the game's own name like
any other, and has not been tried.

## The file watcher ("Watch File Reads", off by default)

The first step of handing the game Warcraft I's files in memory is to learn exactly what a map
load asks for. With the switch on, the plugin hooks four of the game's routines through the
loader, by the names and shapes the loader publishes:

- `SFileOpen`, the game's own opening of a data file;
- `TextureFileRead`, the texture loader's reading of a whole picture file, on its own thread;
- `GameMapInit`, which loads a map's terrain and unit pictures;
- `StbiLoad` (since 0.2.4), which opens a picture file by its path and hands back its pixels.
  It is how the game gets its HD pictures, the sheets of units among them; the first three
  only ever see an HD sheet's description (`.json`). The plugin hooks it only where the loader
  puts it at the place it has in game build 1.0.2.2818, and says so in its log otherwise.

Every request is written down. All but the few files handed over on the port's maps (above;
they are marked "handed over" in the list) are passed on exactly as they came, and every answer
is handed back untouched. The list is written to the launch's file of reads in the plugin's log folder at the start of a
match, on its first frame, at its end and when the game closes. It is cut into sections ("map
init begins", "match start", ...), and for each file it says through which read it was asked
for, how often, whether the game got it, and whether the asking came from the main thread. A
picture that came through `StbiLoad` is listed with its width and height, and marked "units"
where it is a sheet of units or one of the pictures the loader writes for a unit slot. The
"map init begins" line also says which map path the game holds at that moment, which is what
decides whether a later version can know in time that a Warcraft I map is being loaded.

The file begins with a short block, "Answers first", worked out from the list under it, so that
the questions the watcher is there for are answered without reading the list:

- whether the HD pictures of units come through `StbiLoad`, and on which thread (since 0.2.4);
- in how many map loadings the game held the map's path when the loading began, and for each
  loading whether that path is one of the port's maps;
- for the time before the first map, for each loading, and for the time after it up to the next:
  how many files were asked for, through which read, how many the game did not get, how many
  were asked for off the main thread, and how many are terrain.

The switch works without restarting the game: it takes effect when the options screen is
applied. To see what the game reads before the first map, leave it on and start the game again.
Nothing is sent anywhere.

Those three switches ("Warcraft I Rules", "Write Probe File", "Watch File Reads") are on the
game's options screen, under "Warcraft I Port". They stay there for the time being.

## The log folder and its switch ("Debug Log", on by default)

Since 0.2.3, by Maxx444's rules of 2026-12-06: everything the plugin writes down goes into a
folder of its own inside the loader's `logs` folder, `w2r\logs\w1r-port\`, and not into the
loader's log. The plugin makes that folder if it is not there. The loader's own log
(`w2r\logs\w2r.log`) gets one line that says where the launch's log is, when the plugin is
loaded with the switch on or the switch is turned on, and warnings. Nothing else of the
plugin's goes there.

The switch is **not** on the options screen. It is a checkbox, "Debug Log", on the plugin's
card in the plugin manager, which opens from the gear next to "N plugins loaded" on the title
screen. It takes effect at once and is kept between runs of the game. It is the master switch:
while it is off the plugin writes no file at all, and the file watcher's hooks are taken out.
"Write Probe File" and "Watch File Reads" on the options screen count only while it is on.

The `logs` folder is not the plugin's own, so the plugin writes these files itself and not
through the loader. It finds the folder from where its own file is installed.

## Where it writes

All in `w2r\logs\w1r-port\` (`w2r` is `Saved Games\Warcraft2Remastered\w2r`). Times in the names
are the computer's own clock, as in the loader's logs.

| File | What it holds | When it is written |
|---|---|---|
| `2026-12-06_00-01.log` | the log of one launch of the game, named by when the plugin was loaded: one line a happening, with the seconds since then and the part that speaks (`plugin`, `match`, `probe`, `reads`). A second launch within the same minute gets the seconds in its name | as each thing happens, so that what was said before a crash is on disk |
| `2026-12-06_00-01_reads.log` | that launch's list of the files the game asked for | at the start of a match, on its first frame, at its end and when the game closes, once the watcher has been on |
| `match_2026-12-06_00-10-54_<map>.log` | one match: its lines, and with "Write Probe File" on what could be read of the game's named tables (about 200 KB) | from the start of the match to its end |

- **Size.** A file holds about 10 MB at most. Past that it goes on in `..._2.log`, then
  `..._3.log`. Nothing is dropped.
- **Launch logs** are kept for the last 50 launches or 14 days, whichever covers more. Older
  ones, with their later parts and their lists of file reads, are deleted when a new launch
  starts its log.
- **Match files are never deleted by the plugin on its own.** The "Clean up match logs" button
  on the plugin's card counts them, asks ("Delete 12 match log files (3.5 MB)? They cannot be
  brought back."), and deletes them only on "Yes, delete them". The file of a match that is
  being played is left. An unanswered question is taken back after half a minute.
- The plugin never deletes a file in that folder that it does not know by its name.

Versions before 0.2.3 wrote into the plugin's data folder (`w2r\plugins\w1r-port\data\`:
`log.txt`, `log-previous.txt`, `probe.txt`, `reads.txt`). What they left there stays where it
is and is no longer written.

What the tables in a match file hold is in `docs/formats.md`, "The game's tables at the start
of a match".

## Collecting after a sitting

    cargo run -p w1r-port -- logs

copies the plugin's files of the latest two launches and of the matches since, and picks the
plugin's lines, and every error of anybody, out of the loader's log, into one folder
`out\logs\<date and time, UTC>\`. `--runs 0` takes every launch the folder and the log hold.
While the log folder has no launch log yet, it takes what an older version left in the data
folder. A `summary.txt` on top says what was found and repeats the answers block of the latest
list of file reads and the plugin's warnings.

It only reads the loader's folders. In what it copies, the Windows user's name in folder paths
(`Users\<name>`) is replaced by `<user>`, so the folder can be handed to somebody else as it is.
If the plugin is not installed or has not run, it says so and writes nothing.

## Build and package

The game is a 32-bit program, so the plugin is built for it:

    cargo build --release -p w1r-plugin --target i686-pc-windows-msvc

A package is a zip with `plugin.json`, `w1r_port_plugin.dll` and this file at its top, named
`w1r-port-<version>.zip`. Install it with the loader ("Install from file...", or
`w2r-loader install-file <zip>`); the loader must be set to allow native plugins from files.

Our code is MIT. The plugin holds no game data.
