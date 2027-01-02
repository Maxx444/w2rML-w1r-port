# Warcraft I Port (plugin)

> [0.21.1 checkpoint](../../docs/release-0.21.1.md) ? Open Save and Load separately from the game menu before using the shortcuts. Debug logs include save filenames.

The Warcraft I port's own plugin for the W2R Mod Loader. It is where rules go that a map cannot
carry, and since 2026-12-02 also where the game is to be handed Warcraft I's files when one of
the port's maps loads.

**Since version 0.6.0 it changes a rule**: on the port's maps in single player a match is won and
lost by Warcraft I's goals (see "Warcraft I's goals" below). **Since 0.17.0 the computer plays there as
Warcraft I's does** (see "Warcraft I's computer player").

**Since version 0.3.0 it changes what the game draws** (0.3.1 made that safe
for the game's memory, see "Memory" below; 0.4.0 added the terrain; this is 0.4.1, which mends
what the first matches with it showed, see "Memory" too; 0.4.2 is the same for the game's
build 1.0.2.3110, see "A new build of the game" at the end; 0.4.3 is about memory on Warcraft
II's own maps, see "Memory"; 0.5.0 can log how a match's end is decided, see "The end of a
match"). On the port's
maps in single player it hands the game Warcraft I's pictures for the units that have been built
(see "Units in single player" below) and Warcraft I's terrain (see "Terrain" below).
No file of the game's is touched. Everything
else it does is looking and writing down. It asks
for two permissions: reading the game (`game.read`) and the loader's hooks (`hooks.raw`, which
the loader shows as dangerous because a hook runs outside its crash guard). The hooks are used
by the file watcher while its switch is on, and for handing over the built pictures while
"Warcraft I Rules" is on and pictures have been built. Since 0.2.1 the probe uses that
permission for one more thing: it asks the loader where the game's card table is in memory, and
writes the place down.

At the start of a match it:

- reads which map is played and whether other machines are in the match;
- writes one line to its debug log saying whether it may act. It acts only on a map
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
"Terrain" below), and hands the copies over only if all of this holds: "Warcraft I Rules" is on; the map is one of the port's (`W1 ....pud`), a saved
game's as well (since 0.21.0, not seen yet); the game says no other machine is in the match; the built files are all there; and the
game's own sheets still have the sizes written in `built.txt`. Otherwise the game gets its own
files, as it does on every other map. If the game does not take a built file it is given its
own after all, and the plugin warns in the loader's log. There is nothing to undo: the game's
files on disk are never touched, and the next map is decided afresh.

**What is covered.** Whatever `unit-sheets` was run for: with no `--only`, every unit the port
converts on both sides, the workers carrying gold and wood, the buildings that have a true
counterpart, (since 0.3.2) the units' card pictures, and (since 0.3.3) all of these in classic
graphics too. The tool also builds what these units shoot (the arrow, which the Spearman
throws too in the place of the Axethrower's axe, the catapults' stone and where it lands), in
both graphics; the plugin needs no newer version for them. Not yet: the units'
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
looks at the first kilobyte of the map file for its kind. A saved game brings
its map's path with it, before these files are asked for, and is decided like a new match (since 0.21.0, not seen
yet; until then it had the port's tables with Warcraft II's pictures, which put wrong tiles everywhere). The map has to be
where it was when the game was saved: in another folder its kind cannot be read, and the terrain is Warcraft II's.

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

### The loading picture (since 0.10.0)

**Not seen in the game yet.** While one of the port's maps loads, the game shows Warcraft I's loading
picture. The plugin reads it from the player's own Warcraft I Remastered
(`x86\data\hd\backgrounds\LoadScreen.png`); it is not copied, and neither game's files are touched.
It comes on the same maps as the units' pictures, under the same switch ("Warcraft I Rules").

**Not where something else changes that picture already.** The plugin first takes the picture the
game would show without it and compares its pixels with Warcraft II's own. Where they differ, because
another plugin (Newsflash, say) or a changed file is at work, that picture stays. The debug log says
which it was: `loading picture: ...`. A game update with a new loading picture has the same effect
until the plugin knows the new one.

The game's first loading screen, its own maps and campaigns, and multiplayer keep the
game's picture. The small moving figures on the loading screen are the game's.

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

#### 0.4.3: both names on Warcraft II's own maps too

In a game started through a link, memory filled on Warcraft II's own maps (2026-12-12: from 1535
to 2772 MB over five loadings of one map). 0.4.1 asked under both names only where it handed a
built sheet over. Where the game's own sheet was wanted it asked by the real name only, and the
two sheets the loader starts early stood in its list by the link's name. Now, for the two big
sheets of units only, the copy under the link's name is taken and freed first, and then the
sheet is loaded by the real name. That costs up to one loading for nothing for each of the two.
The plugin's report of the match says it: `2 of the game's own big sheets were also taken under
the link's name and freed ...`. Seen in the game on 2026-12-14: nineteen loadings of one such map in
one launch began their matches at 935 to 1297 MB, with no climb, in about 1.4 seconds each. A game
started from its own folder is not affected.

### The end of a match (since 0.5.0): looking only

Warcraft I's levels have goals of their own. Before the plugin ever decides a match it has to be
known how the game does. "Log Match End (research)" on the plugin's card in the plugin manager is
**off** unless it is switched on, and needs Debug Log. With it on, on the port's maps in single
player, the match's file gets:

- which places in the game ask `PlayerHasAssets` (does this player have anything left?), about whom
  and how often: after ten seconds and at the end of the match;
- each change of the game's list of results (`PlayerMatchResult`), with the time;
- since 0.5.1, each change of the check the game has chosen for the map's goal, and the map's goal
  number, with the time. Seen on 2026-12-20 and 2026-12-29: in single player the first two stay
  silent, through a victory and two defeats. In the game's program the check is kept as a
  pointer, and a match ends when the win or the lose step takes its place. These places have no
  name with the loader; they are read only where the game's own instructions that use them are
  found (builds 1.0.2.3110 and 1.0.2.3117). Seen in the game on 2026-12-29: the LOSE step after a
  defeat, the WIN step after a victory.

The hook is taken in only while the switch is on. It notes a call and jumps on to the game's
routine, so no answer is changed, and another plugin that hooks the same routine still sees who
called.

Not seen in the game yet. Not covered: a sheet the loader gets ready under the name of a
cosmetic pack's file (loader 2.10.0) is expected to be taken through the game's own name like
any other, and has not been tried.

### Warcraft I's goals (since 0.6.0)

**Seen in the game on 2026-12-29**: Human 1 and Orc 1 won by building, with the enemy still
alive (0.6.0); Human 1, Human 4, Orc 1 and Orc 4 lost (0.6.1). Winning by a rescue, by leaving one
building and by reaching an exit is not seen yet. With "Warcraft I Rules" on, a match on one of the port's maps in
single player is won and lost by Warcraft I's rules. At the start of the match the plugin puts a
check of its own where the game keeps its own (see "The end of a match"). The game runs it every
fifty steps, and it ends the match with the game's own win or lose step, so the Victory and
Defeat screens are the game's. What a level asks for is read from the map data file beside the
map (`W1 <level>.w1r`, made by the converter with the map; it must belong to that very map).

The rules, as Warcraft I Remastered's program has them (1.0.0.2762). The person is player 0; the
enemy is players 1, 2 and 3. A goal is a number whose bits are added up:

| Bit | Levels | Won when |
|---|---|---|
| `01` | Human 1, Orc 1 | the person has 6 farms, a hall, and 2 finished houses out of hall, barracks, church and tower (the hall counts as one) |
| `02` | most levels | the enemy has no units and no buildings |
| `10` | Orc 6 | player 1 has exactly one building left and the enemy has no units (`02` is then not asked). With none left it is not won |
| `04` | Human 4, Orc 8 | as many of Lothar or Garona as the level says stand on an exit (Orc 8 also has `02`) |
| `80` | dungeon customs | any unit of the person's stands on an exit |
| `40` | Human 2, Orc 2 | asks for nothing; it is about the computer's attacks |
| `20` | maps for two | no goal: the game's own rules are kept |

Lost, looked at before winning (after it with `01`), and never while something is in training or
being built:

- no units left, and no finished house or less than 400 gold;
- only workers left, no hall, and less than 400 gold or less than 400 lumber;
- with `01` instead: with a hall, no worker and less than 400 gold; without one, no worker or
  less than 400 gold or less than 400 lumber.

The game's own cheats for winning and losing still work.

**The game's own rules are kept**, and the log says why, when: there is no data file or it is for
another map; the goal is not known (fan levels) or the map is for two; the person is not player
0; the build is not 1.0.2.3110 or 1.0.2.3117; fewer than three quarters of the level's units
stand in their places, which is how a **saved game** is told. So a match that is loaded from a save
ends by Warcraft II's rules for now. With the switch turned off in a match the game's own check
judges again from then on.

When the game loads a map it turns every unit into its owner's race: the 19 Ogres of Orc 4 belong
to the human side and come out Knights, and Griselda, a Grunt on the map, a Footman. 0.6.0 took
such a map for a saved game (Orc 4: 30 of 50 units found) and left it to the game's own rules. Since
0.6.1 a unit counts as there in either race's shape, and the log names those that are not there.
What the units look like is not changed by this: the Ogres are still Knights.

**The Objectives box** (since 0.6.1, seen in the game on 2026-12-29) says what the level asks for, for
example "Build 6 farms" and "Build a barracks", where the game says "Destroy your enemies" for
every such map. It does so only in a match the plugin judges, and in English only. The words are
the port's own (`objectives.rs`). For this the two routines that draw and measure those lines are
hooked while "Warcraft I Rules" is on; if they cannot be, the box keeps the game's text, the loader's
log says why, and the goals work all the same.

A line turns green while what it asks for is fulfilled (since 0.12.0, not seen in the game yet), like
the loader's own green in Warcraft II's missions. It is looked at every fifty steps of the match,
with the counts the goal is judged by, and goes back to white if, say, one of the six farms burns
down. When all lines are green the match is won, so a level that asks for one thing only shows its
green just before the Victory screen. The match's file says `goals: fulfilled now: ...` at each change.

Garona is a Grunt among others in Warcraft II, so the one to rescue is followed from the start of
the match by its place in the game's list of units.

If the plugin cannot read the match any more, it puts the game's own check back for the rest of it
and says so. If Lothar or Garona dies, the level cannot be won any more, and is not lost for that
alone: no such rule was found in Warcraft I's check.

The match's file gets a line when the plugin begins to judge, when a building falls or somebody
reaches an exit, and at the end: `goals: WON by Warcraft I's rules: ...` with all the counts.

### Warcraft I's computer player (since 0.17.0)

**It runs in the game** (2027-01-01, Human 2 and Human 3, by the logs); missions with churches or towers are
not tried yet. On the port's maps in single player, in the campaign and in a Custom
Scenario alike, the computer's sides play by Warcraft I's own table for that mission: what they train and
how often, how many workers they keep, which buildings they put back, when a group sets out, how big
it is and by which route. What Warcraft I does and where it was read is in
`docs/w1r-port-computer-player.md`; the table is in the map's data file (the `plan` line, so files made
before 2026-12-31 have none and the game's own computer plays there, which the log says).

**Which maps.** The 24 missions each have a table of their own. Warcraft I's custom maps for one player all
share one, without routes: there new men go straight for the player's centre. Its 21 maps for two people are left
to Warcraft II's computer, because Warcraft I's only keeps what it has and never begins a town. So are the
fan levels, whose table the converter does not read yet.

**How.** The sides stay computer sides to the game. Before each step of the match the plugin sets a few
of the game's own fields for those sides, so that its computer forms no groups, trains, builds and
repairs nothing for them. Then the plugin's own part (`mind.rs`) looks at the map once every three steps
and gives its orders through the same routines the game's computer uses (`enemy.rs`): prices are paid,
food is needed, and a building needs its clear ground. For a building that is never begun because its
worker died the plugin gives the price back.

**Three hooks:** `UnitsUpdate`, `AiPassB` and `AiLaunchGroup`. On every other map, in multiplayer and with
the switch off they pass everything on untouched. The plugin takes the sides only in builds 1.0.2.3110 and
1.0.2.3117, whose code it checks first; in any other the game's own computer plays.

**On the card** there are two boxes. "Warcraft I's computer player on its maps" is on at first. "Test: that
computer player gives no orders" is off: with it the sides only hold still, apart from their workers.

**Differences from Warcraft I that are known:**

- No spells are cast and no upgrades are bought by the computer yet.
- Who notices an enemy, and from how far, goes by Warcraft II's rules.
- A worker who brings something in may be sent for the other goods by the game; the plugin sends him back.
- A church trains Clerics and a tower Conjurers, and a Knight needs no stables, as in Warcraft I.
- A saved game is taken up anew from what stands on the map: lost things are still put back, but the
  attack groups begin small again.

Smarter AI hooks the same routines. The two were not tried together; use one of them.

### The campaigns (since 0.7.0)

The plugin keeps the order of Warcraft I's two campaigns and what has
been won of them. The missions are the maps `W1 human01` to `W1 human12` and `W1 orc01` to `W1 orc12`,
in that order. On the plugin's card in the plugin manager there is a button for each side ("Human
campaign: 3 of 12 won (show)") that opens its twelve missions:

    3. WON (won 1, lost 2)
    4. NEXT: map "W1 human04" (lost 1)
    5. locked (win 4 first)

- **Only missions started from Main Menu > Campaign count (since 0.16.0, not seen in the game yet).**
  A mission map started from Custom Scenario is free play: it changes no progress, won or lost, and the
  briefing over the map says so. It is still played as the mission, with its goals, its units' values
  and its computer players as the map has them, whatever is chosen on that screen. To play such
  a map as an ordinary match, turn "Warcraft I Rules" off.
- Such a match counts when the plugin itself judged it (above). A saved game, a match on Warcraft II's
  rules and one ended by the game's cheat for winning or losing do not count.
- **The missions are locked, as Warcraft II's own campaigns are (since 0.9.0).** Each side has a count
  of missions won. The one after it is open; the later ones are locked until it is won. A won
  mission can be played again.
- **What the lock cannot do:** the maps are in the game's list of custom scenarios, which a plugin
  cannot lock, so a locked map still starts there, as free play.
- Warcraft II's own campaigns and its file of their progress are not touched.
- **"Import Warcraft I progress"** (since 0.15.0, not seen in the game yet) counts the missions as won that
  Warcraft I Remastered has as done. It reads that game's `GlobalSave.json` in `Saved Games\WarcraftRemastered`
  and never writes to it. It only adds victories; what is won here stays. How often a mission was tried
  there is not known, so each counts as won once. The file from before is kept as
  `campaign-before-import.txt`.
- **"Reset campaign progress"** starts both sides over. It asks first.

It is kept in `campaign.txt` in the plugin's data folder (`w2r\plugins\w1r-port\data`). A reset puts
the file aside as `campaign-before-reset.txt`; to take a reset back, close the game and give it its old
name. A file that cannot be understood is put aside as `campaign-unreadable.txt`.

There are no cutscenes. The briefings came with 0.8.0, and the main menu's way in with 0.11.0:

### Main Menu > Campaign (since 0.11.0)

The Campaign button first asks: Warcraft I or Warcraft II.

- **Warcraft II** opens the game's own campaign screen. Since 0.18.0 its Previous button goes back to
  this choice and not to the main menu; the rest is as it always was.
- **Warcraft I** opens the port's: Orc Campaign or Human Campaign, then that side's twelve missions
  (locked ones cannot be pressed), then the mission's briefing with Continue, which starts the match.
- Back goes back one screen, and from the first one to the main menu.

**The screens look and act as Warcraft I's own menus** (since 0.14.0, not seen in the game yet). What the
mouse is on lights up, and its words turn gold. Each side's emblem and each game's name can be pressed as its
button can, and lights up with it. The missions are a list with a bar: ten are shown, and the arrows, the
mouse's wheel, dragging the bar's thumb or a press beside it move it. A press on a mission
picks it: its name turns gold, and its land and objectives are shown beside the list. At first the mission
that is next is picked. Start Game opens its briefing.

A mission starts as a custom scenario does, with everything as the map has it, and is won and
lost like one started by hand. Continue in the briefing goes straight to the match, without the game's
custom scenario screen in between (since 0.20.0, not seen yet). The game speed is the one the player last
had; that screen used to set it to 6. Warcraft II's campaigns, their places and `GlobalSave.json` have
no part in it. After a victory
that counts, the score screen leads on to the next mission's briefing (since 0.19.2, seen 2027-01-02), and after the
twelfth to the list of missions; the main menu is not drawn in between (since 0.20.0, not seen yet). After a defeat
the score screen's Continue leads back to the mission's briefing, and so does Restart in the match's menu or by its
key, without the score screen: as in Warcraft II's campaigns (after a defeat since 0.20.2, seen 2027-01-02; in the
match since 0.21.0, not seen yet). Until then the map was
loaded again at once, which the loader does for every map that is not of the game's campaigns. It still does for a
mission started by hand from Custom Scenario, and for one played from a game saved before Warcraft II was last started.
Quit to Menu below Restart in the defeat box goes to the main menu (since 0.20.1, seen 2027-01-02). That button is
on the port's maps, and in Warcraft II's campaigns too (since 0.20.2, not seen yet).

The port's maps must be in the game's `Maps` folder, in a folder in it, or (since 0.20.0) in a folder in one of those; otherwise the briefing says
so and Continue is grey. It is under the switch "Warcraft I Rules". Where a part of the game is not as the
plugin knows it, the Campaign button stays the game's own and the log says why (`menu: ...`).

**Warcraft I's pictures** (since 0.13.0): its blue ground, buttons and frames, the
logos, the sides' emblems, the missions' lands, and the war rooms behind the
briefings. The missions have their places' names. The pictures are read from the player's own Warcraft I
Remastered while the main menu is up, and Warcraft II's logo from the game's own files; nothing is
copied or changed. Until they are read, or where one cannot be had, the screens are the plain ones on the
game's parchment. The log says what was read (`menu pictures: ...`) and which screen is up
(`menu: shows ...`). The textures stay for as long as the game runs: about 57 MB, and 2 MB more for each
land that is shown. What the moving room of the briefing (0.18.0) takes beside that is not measured yet.

### Sounds and names (since 0.13.0)

On the port's maps in single player, with or without built pictures (by the logs the game takes them; not
each was listened to):

- **Sounds**: where the game opens one of its sounds, it is given Warcraft I's file for it: the voices, the
  weapons, chopping, building and the buildings. The game opens its sounds anew for every match, so
  Warcraft II's own matches keep theirs. Farms, lumber mills and gold mines have no sound in
  Warcraft I; the player chooses between Warcraft II's (the default) and none.
- **Names**: units, buildings and their buttons are called as in Warcraft I, in the language the game
  runs in. Units that share a place in Warcraft II share a name.
- **Briefings aloud**: the briefing before a mission is read by Warcraft I's own voice. Windows plays it and not
  the game, so the game's volumes do not count for it.

### Music (since 0.19.0, heard in the game 2027-01-01; in the game's own list since 0.19.1, seen 2027-01-02)

Warcraft I's music is chosen in the game's own list, **Options > Sound > Music Version**, which has five
entries (since 0.21.0, not seen yet): the game's own Classic and Remastered, then Warcraft I Classic, Warcraft I Remastered and Random.
The game plays it at its own Music Volume. A pick holds at once. Random is all four versions, with the same chance for
each: in a match the songs of the player's race, Human or Orc, from all four follow one another in a new order, and
every other screen picks one song each time it opens. Which of Warcraft II's versions is heard is drawn when the game opens
the song; the game's own setting stays as it is. Warcraft II has its first and last song of each side in one version only.

- **On the port's maps and in its campaign**, in single player, Warcraft I Remastered is chosen from the
  beginning. What is picked during such a match is for these maps.
- **Anywhere else** (the menus and Warcraft II's own single player games) it is Warcraft II's until the player picks
  Warcraft I's. That pick also sets the version for the port's maps; picking Warcraft II's again leaves them theirs.
- From one version to the other, the song before goes on until the new ones are ready.

Each song repeats as a whole. Until 0.19.1 the menus' and the briefings' repeated from a place inside them, as in
Warcraft I, and Warcraft II's menus then stopped them at once (mended in 0.19.2, heard 2027-01-02).

As in Warcraft I a mission of the campaign has its own song: the three Human or the three Orc ones in turn. Any other of the
port's maps has one of the six by chance. That song goes on through the match (since 0.21.0, not heard yet; before, all six followed one
another, as they still do in Warcraft II's own games). Random is not bound to the mission. And the briefings, a victory and a defeat
have their own. The plugin links the songs from the player's Warcraft I Remastered into its `data` folder, which
takes no room; where the two are on different drives it copies them (94 MB, and 32 MB for Classic). Warcraft I's own
files are not changed. The loader makes the songs ready for the game and keeps what it makes: about 360 MB for
each version that was chosen. Without Warcraft I Remastered, or with a loader that has no music for plugins,
Warcraft II's music stays. With a loader whose list cannot be added to, the choice has two rows of its own.

### The goals on the match's screen, and the way back from a briefing (since 0.19.0, seen in the game 2027-01-01)

- On the port's maps the goals are always at the top left during a match, as in Warcraft II's own missions, and
  turn green when they are fulfilled. The game's option to hide objectives counts for them too.
- Warcraft II's own campaign briefings have a button "Previous" beside Continue. It goes to that campaign's
  mission list. Progress is not touched. The game's loading picture no longer shows in between (since 0.20.1, not
  seen yet).

**Warcraft II's own missions after one of the port's maps** got the port's pictures until 0.20.0, which looked
broken and could end the game. The game still holds the last map's path then, and the plugin went by it. Since
0.20.1 it goes by what the game itself loads the map by.

Each of these, and the pictures of the menu, has a box on the plugin's card: "Warcraft I's pictures in its
menu", "Read Warcraft I's briefings aloud", "Warcraft I's sounds on its maps", "Farms, lumber mills and gold
mines keep Warcraft II's sounds" and "Warcraft I's names of units and buttons on its maps". All are on at first. They take
effect at once, sounds with the next match. `quiet.wav` in the plugin's `data` folder is written only where
those three buildings are to be silent.

### The briefings (since 0.8.0)

Before a mission the player can read Warcraft I's briefing: the place's
name, the story and the goals. **The texts are not in the plugin.** It reads them, when they are to be
shown, from the player's own Warcraft I Remastered (`x86\Data\strings\<language>.json`), in the
language Warcraft II runs in, or in English where that cannot be told. Nothing of them is copied,
kept or written to a log.

- **Over the map**, when a mission begins that the plugin judges. **Alt+B** shuts it and opens it
  again (Ctrl+Alt+B if another plugin has Alt+B; the log says which). It goes by itself after a minute.
  The game does not wait: the loader has no screen a plugin could show before a match.
- **On the plugin's card**, under an opened campaign: "Briefing of human04 (show)" for the mission
  that is next. This one can be read in peace, before the match.
- **Before the match** (since 0.11.0), when the mission is started from the main menu. It is then not
  put over the map again; the keys still open it. **Since 0.18.0 it looks as in Warcraft I**:
  the place's name at the top of the frame, and the story rising from below until it rests under the
  name, which takes about 50 seconds. Continue can be pressed at any time. As in Warcraft I the goals are not on
  this screen: they are beside the mission list before it, and in the match. Back, at the
  bottom left, goes to the mission list; Warcraft I has no such button here.
- **The room behind it moves** (since 0.18.3, seen in the game 2027-01-01): it is Warcraft I's own film (`x86\movies\human_briefing.webm`,
  `orc_briefing.webm`), played from the player's Warcraft I folder by Warcraft II's own film player. Where that
  cannot be done the room is a still picture, and the log says why (`briefing: the room is a still picture: ...`).
  Without Warcraft I's pictures the screen is the plain one, with the goals and a way back.
- A saved game does not put it up by itself. Nor does a match where the loader gave neither key:
  then it is on the card only.
- Without Warcraft I on the computer the card says so, and nothing else changes.

Since 0.13.0 the one before the match is read aloud. Not in it: the pages after a mission.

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
  puts it at the place it has in a game build it knows (1.0.2.2818, since 0.4.2 1.0.2.3110, since 0.5.0 1.0.2.3117),
  and says so in its log otherwise.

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

### What the Load and Save menus list (since 0.21.1): looking only

The game reads the folder of the saved games when Load or Save is opened with a button. Its keys for the two in a
match leave that out, so the list can be empty or old. The plugin does not change that; it writes to the debug log
(`saved games: ...`)

- each time one of the two opens: whether a menu stood there before it or not, whether a new list was seen right before,
  the names in the list, and the names of the saved games in the folder;
- each time the game makes one of the lists anew: the window before it, and the names before and after. The loader cannot
  hook the routine that does it, as it has no name for it, so the plugin watches for a list at a new address instead;
- after the menu is closed, what is new in the folder and what is gone.

What the log marks as seen is observed. That the folder was read, or that a button or a key was used, is concluded from that:
the log says "probably", and "unknown" where nothing can be concluded.

These are the names the player gave the saved games, up to 40 in a line; the folder's path is not written. On every map,
Warcraft II's as well, while Debug Log and the plugin's campaign menus are on. With a build of the game where the lists are not
where the plugin knows them, the log says so once, and nothing else happens.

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

## A new build of the game

The loader loads a plugin only for the game builds its `plugin.json` names (`game_builds`), and
says `E_BUILD` in its log for any other. When the game is updated:

1. the loader itself must know the new build first (its log says `build-guard: PASSED`);
2. the plugin's one place of its own in the game's program, the loading of a picture, is looked
   up again. The loader's log names it at every start (`hooked StbiLoad @ ...`); the routine
   there must still be the one the hook is written for;
3. the four places of the looks' tables (`logic.rs`) are checked the same way;
4. the game's art is compared with what the built files were made from. If a sheet changed,
   `w1r-port unit-sheets` is run again; a lot whose game files have other sizes is not handed
   over until then.

For build 1.0.2.3110 (2026-12-09, plugin 0.4.2): the picture load moved from `0x107D70` to
`0x1081C0` and is the same routine; the tables did not move; of the game's data only its text
files changed, so nothing had to be built again.

For build 1.0.2.3117 (2026-12-15, plugin 0.5.0): the picture load is where 3110 has it, and the
same routine (its first 2048 bytes alike, the places it calls apart); every use of the four
tables is at the same place; the program's parts have the same sizes. Of the game's data no
the data folder has the same files,
and those compared were alike byte for byte.

Our code is MIT. The plugin holds no game data.
