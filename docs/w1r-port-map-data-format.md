# The map data file (`W1 <level>.w1r`): format, version 1

> [0.21.1 checkpoint](release-0.21.1.md) ? See the release notes for tested behavior and known issues. The design and research below retain their original scope.

**Date:** 2026-12-12 (UTC)
**Status:** agreed with the plugin's side on 2026-12-12. The converter writes it; the plugin does not read it yet.
**Written by:** the converter (`crates/w1r-port`). **Read by:** the port's plugin (`crates/w1r-plugin`).

A Warcraft II map has no place for a Warcraft I level's goal, its attack routes, or the list of
what the computer starts with and tries to keep. The converter writes them into a small text file
beside the map, and the plugin reads it when the map is played.

**It holds facts, not behaviour.** What the level file says, and where the converter put it on
the map. When the computer attacks or rebuilds is the plugin's business.

## Name, place and key

- `W1 human04.pud` has `W1 human04.w1r` beside it, in the same folder. The plugin takes the
  map's path (`SelectedMapPath`) and changes the ending.
- The file says which map bytes it was made for: the `.pud`'s length and a checksum. If either
  differs, the plugin uses nothing from the file, says so in its log, and the map plays as it
  does today.
- No file beside the map: the same, as today.
- The checksum is FNV-1a, 64 bits, over the whole `.pud` (start `cbf29ce484222325`, then for each
  byte: xor, multiply by `100000001b3`, keep 64 bits). It tells a stale file from a fresh one; it is
  no protection against tampering.
- The file is made on the player's own computer from their own game, like the maps. It is never
  put in the repository.

## Form

Plain text, UTF-8, one record a line, lines ended by a line feed (a reader also accepts a carriage
return before it). Fields are separated by one space. The first word names the record. Numbers are
decimal unless the table says hex. This needs no JSON reader and no new dependency in the plugin.

Rules for a reader:

1. The first line must be `w1r-map 1`. Another number: use nothing.
2. The last line must be `end` with the checksum of every line above it. Missing: the file was cut
   short. Another checksum: a line was changed or lost. Use nothing either way.
3. An unknown first word is skipped, so records can be added without a new version.
4. Extra words at the end of a known record are ignored, for the same reason.
5. A known record that does not read (a word missing, a number out of range) makes the whole file
   unusable. Half a goal or half a route is worse than none.
6. The file has to fit itself: one `level`, `pud` and `goal` line; where the goal is known, one
   `attack` line for each computer side; the routes' chances add up to 100. Otherwise use nothing.
7. The file has to fit its map: the `side` lines are exactly the map's sides, and the `unit` lines
   are exactly the units in the map's `UNIT` section, in its order, none missing and none twice.
   Otherwise use nothing.
8. Changing what an existing field means raises the version.

The map can vouch for sides and units only. That a route, an exit, a door or a `left-out` line is
missing shows in the checksum on the `end` line. It is the same checksum as for the map, over all
lines before `end`, each counted with a line feed alone at its end. Changing a file by hand, for a
test, therefore means running the converter again.

## Records

Cells are whole map cells, 0 to 63, counted from the top left. A **slot** is the player's number in
the Warcraft II map. Unit types are given in both games' numbers.

| Record | Fields | How many |
|---|---|---|
| `w1r-map` | version | 1, first |
| `level` | the rest of the line: the name in the map's file name after `W1 ` | 1 |
| `pud` | length in bytes, checksum (16 hex digits) | 1 |
| `side` | slot, `person` / `computer` / `rescue`, `human` / `orc`, gold, lumber | one for each slot in use, neutral left out |
| `goal` | goal byte (2 hex digits), rescue count; or the one word `unknown` | 1 |
| `attack` | slot, first group's size, largest group's size, growth | one for each computer side; none where the goal is `unknown` |
| `plan` | what may be trained (hex), workers wanted, 16 pauses, 10 researches | 0 or 1; since 2026-12-31. What each means: `docs/w1r-port-computer-player.md` |
| `route` | chance in percent, number of points | 0 to 4 in the game's levels |
| `point` | units, x, y | as many as the `route` line above says, directly after it |
| `unit` | index, slot, Warcraft I type, Warcraft II type, x, y, Warcraft I x, Warcraft I y, then marks | one for each unit and building on the map, in the map's order |
| `left-out` | slot, Warcraft I type, x, y | one for each unit the map does not have |
| `exit` | x, y | one for each exit cell |
| `door` | x, y | one for each door cell |
| `end` | checksum (16 hex digits) | 1, last |

### Notes on single records

**`goal`.** The bits: 01 the tutorial, 02 destroy the enemy, 04 rescue, 10 leave one enemy
building, 20 two players, 40 the computer also sends single units, 80 reach the exit. Which level
has which bit is read from all 71 files. What the game does for each bit has not been read in the
program (`docs/formats.md`, "Goals of the levels"). A fan level comes from a saved game, where the
goal has not been found, so its file says **`goal unknown`**, and has no `attack` or `route` lines. A
file with no `goal` line at all is damaged.

**`unit`.** The index is the unit's place in the map's `UNIT` section, counted from 0, start
locations included in the count.
- The first x and y are where the converter put it. The second pair is where Warcraft I has it.
  They differ where a building was shifted or a pile of men was spread out. For a building both
  are its top left cell.
- Marks are words, in any order, and there may be none:
  - `keep`: Warcraft I's computer replaces this one when it is lost: a computer side's unit or
    building, not a Peasant or Peon (2, 3) and not a castle (48, 49). See `docs/formats.md`, "Reminders of
    the lost". In a level with no building to train a man, `keep` is there and nothing can come of it.
  - `doubtful`: the game may leave it out when the map loads (a building that overlaps another
    or reaches onto water, trees or a wall, or a man with no free cell). Not seeing it at the start does not mean that it was lost.
- Gold mines are listed with the neutral slot, 15, and never marked `keep`.

**`attack`.** The level header has these as lists at `0xA2` (first), `0xC0` (largest) and `0xAC`
(growth: one step every so many attacks). Surveyed over all 71 files on 2026-12-12: in every level
the first three values of each list are equal and the rest are 0. The converter reads them as
"player 1, 2, 3", which fits the three computer sides but is **not proven**. The meaning of all three
fields is a lead, not read in the program, so the plugin should log them before it acts on them.

**`route` and `point`.** Routes belong to the map, not to a side. Checked over all 71 files on
2026-12-12: 20 campaign levels have routes, 1 to 4 each; every level's chances add up to 100; every
offset lands exactly on the start of its route; every point is on the map. Which side uses them when a
level has several computer sides is not known. The first number of a point is written as the file has it;
its use is not known.

**`exit` and `door`.** Cells with passability 32 and 12 in the level's terrain. Surveyed over all 71
files: all 18 dungeon levels have exit cells (21 to 44 of them); 11 of the 18 have door cells. Having an exit
does not mean that the level is won there: only the goal byte says so. On `W1 orc04`, for one, the goal is
"destroy the enemy".

## Example

Made up to show the form. It is not a real level.

```text
w1r-map 1
level example
pud 34567 0123456789abcdef
side 0 person human 1000 400
side 1 computer orc 1000 1000
side 2 rescue human 0 0
goal 06 1
attack 1 1 6 3
route 70 2
point 0 51 9
point 0 29 7
route 30 1
point 0 12 40
unit 3 0 0 0 10 12 10 12
unit 4 1 1 1 50 8 50 8 keep
unit 5 1 41 75 44 5 44 5 keep
unit 6 1 3 3 46 9 45 9
unit 7 2 15 50 30 31 30 31
unit 8 15 50 92 20 20 20 20
exit 54 2
exit 55 2
end 8cba270e91a86ab1
```

## What is not in it, and why

- **The tutorial's build goal** (bit 01: so many farms and a barracks). The numbers are only known
  from the mission text. They have to be found in the program first; then they get a record
  of their own.
- **The computer's building timings and worker target** (header `0x3A`, `0x96`). Read from the
  files, meaning not proven. They can be added later under rule 3.
- **Costs, build times, balance numbers.** The maps carry what a map can carry. The balance
  switch needs its own list, the same for every map.
- **The objective text.** It is Blizzard's text, and the plugin does not need it to judge a goal.

## Settled with the plugin's side, 2026-12-12

1. The file lies beside the map and ends in `.w1r`.
2. Reader and writer are one module, `crates/w1-formats/src/mapdata.rs`, which needs no other
   library. The plugin uses `MapData::parse_for(text, map bytes)`, which refuses a file made for
   another map and one that breaks any rule above. (Rules 6 and 7 and the checksum on the `end` line
   came with the review of the same day, before anything read the file.)
3. The unit's index stays in. The plugin will find a unit by slot, type and cell.
4. `keep` stays in as a fact. What to do with it is the plugin's decision.

## In the tool

- `w1r-port pud` and `w1r-port all` write the file with every map, then read both back from disk
  and report an error if anything differs.
- `w1r-port install` copies it along with its map.
