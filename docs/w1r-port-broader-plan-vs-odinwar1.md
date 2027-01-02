# w1r-port Broader Plan vs OdinWar1

> [0.21.1 checkpoint](release-0.21.1.md) ? See the release notes for tested behavior and known issues. The design and research below retain their original scope.

**Project:** Maxx444/w2rML-w1r-port (w1r-port)  
**Reference:** OdinWar1 (guffzilla/war1)  
**Date:** 2026-11-28  
**Status:** Draft for review

## Purpose

This document provides a structured comparison between **w1r-port** (the Rust converter that lets Warcraft I content run inside Warcraft II Remastered via the W2R Mod Loader) and **OdinWar1** (the Odin/SDL3 + Go from-scratch recreation of Warcraft I and II).  

It identifies what can be reused, what must be adjusted, and how the comparison informs a phased plan. Subplans for individual topics (AI reminder system, attack routes, unit tables, etc.) can be derived from this document later.

## Baseline

**w1r (Warcraft I Remastered) is the functional baseline.**  
All behavior, stats, AI (reminders, rebuilds, routes, focus, production), unit rules, terrain handling, and conversion output must be checked against w1r.  

OdinWar1 (guffzilla/war1) is a useful reference for reverse-engineered native logic and recovered tables from classic **war1**, but it is not the authority. Every concrete claim taken from it must be validated against w1r before it is treated as correct for w1r-port.

## State on 2026-11-29

*Reviewed 2026-11-29 against the working folder, the game tests of 2026-11-28/29, OdinWar1 and War1Edit (`docs/plan-review-2026-11-29.md`).*

- **Maps:** all 71 of Warcraft I's own levels are built, 187 maps (one per possible start of a
  custom map); 6 played. 45 fan levels built, 5 played. Roads, trees and wall runs are placed;
  walls do not break yet. Men that the level stacks on one cell are spread out.
- **Tilesets:** forest, swamp and dungeon, classic and HD, checked in the game.
- **Units:** one trial unit, the Human Footman, built as a Mod Loader extension
  (`w1r-port unit footman`) and seen in an Arcade game on 2026-11-29 beside Warcraft II's.
  A first batch of nine units with a true Warcraft II counterpart is built the same way
  (Footman, Peasant, Knight, Archer, Lothar, both Catapults, Grunt, Peon) and is **untested in the
  game**.
- **Decided by Maxx444, 2026-11-29: extensions (`.w2rx`) are not the route for single player.**
  They run only in an Arcade game, so they keep their uses in multiplayer for now. Single
  player needs a different approach; it is not chosen yet.
- **Not started:** buildings, mission goals, the computer's behaviour, briefings, packaging.

`TRACKER.md` is the checklist; this section only keeps the plans from quoting old counts.

## Reuse rule

- Code from a public source, or a source we have permission to use, may be used or ported:
  under its licence where it has one, and where it has none with its author's recorded
  permission.
- **OdinWar1 has no licence file.** Guffzilla gave Maxx444 permission on 2026-11-28 to do
  whatever he wants with it (recorded in `docs/references/odinwar1-reference-2026-11-29.md`).
  His permission covers his own writing. It cannot cover what is Blizzard's in it (the tables
  taken from the executable), and its own provenance note says so.
- **Working rule: take the address from OdinWar1, read the behaviour and the numbers from the
  program ourselves.** OdinWar1 is taken from the same `Warcraft.exe` the port reads and its
  addresses match ours, so this costs minutes per routine. Its author says much of it is
  untested; this is also how we find out which parts are right.
- Tables of game values are read from the player's own install, not copied from anyone.
- Our own code is under the MIT licence (`LICENSE`).

### What we take from OdinWar1

A claim without a date in the last column is a lead, not a fact.

| OdinWar1 file | Address | What it says | Read by us |
|---|---|---|---|
| `rules.odin` | `0070842C`, `00708464` | gold and lumber tables, in tens | 2026-11 (`level.rs`) |
| `rules.odin` | `00708288`, `005095A0` | summoned creature's lifetime; unit creation | 2026-11-26 (`docs/formats.md`, reminders) |
| `rules.odin` | `004DA880`, `004DAB70` | the hit rule and its random draw | 2026-11 (`level.rs`, routine `004DA8FA`) |
| `native_ai_routes.odin` | `004EB6B0`, `00505F00`, `00505FC0`, `00506760` | route table, weighted choice, next point, waiting at a point | layout only, 2026-11-24 (`docs/formats.md`) |
| `native_ai_routes.odin` | `00506040` | the computer's new unit draws a route | 2026-11-26 (reminders) |
| `native_ai_production.odin` | `004DB460`, `004DC560` | production timers from the level header; weights 4, 6, 2, 8 | not yet |
| `native_vision_data.odin` | `0070A508`, `0070A5FC` | fog tables; the sight stencils | sight per type, 2026-11-29 (`program.rs`); the fog table not yet |
| `research.odin` | `007082BC`, `00708818`, `004F66B0` | equipment upgrade prices; research times; the routine that prices research | 2026-11-29 (`program.rs`); its slot order not checked |
| `native_ai_spells.odin` | `0070C398`, `004F5020` and after | what each spell needs in magic; the spell routines | 2026-11-29 (`program.rs`, `docs/formats.md`) |
| `animation.odin` | `004F3500` | the unit script runner (frame order) | the script's codes decoded from the file, 2026-11-29 (`unitscript.rs`); the runner itself not read |
| `native_wall_attack.odin` | `004EDF70`, `004EE200` | attacking a wall | not yet |

## Other references

- **War1Edit** (a third-party map editor for Warcraft I Remastered; no licence seen, read not
  run): names the level-header fields the port had not understood: mission flags, rescue count,
  the computer's group sizes and building timings, the start camera, and the terrain markers
  for doors and exits. Ten levels of the game's files fit its names. See
  `docs/references/war1edit-war1load-reference-2026-11-29.md`. Hints only, checked on the
  game's files before use.

## How things are tested

- An extension (`.w2rx`) runs only in an **Arcade game**: Multiplayer, Games tab, Host Arcade.
  A plain lobby and a plain single-player game do not carry it.
- An Arcade lobby is listed to players with the mod. Maxx444 hosts, or says to.
- The game must be signed in to Battle.net's multiplayer, or Create does nothing.
- On the test copy, whose tileset files are Warcraft I's, play `W1 ...` maps only: a stock
  forest map crashes there when a tree is cut.
- A tick in the tracker means "seen working", with the date.

## Who is working on what (2026-11-29)

- **Maxx444:** the units port (sub-plan 1) first.
- **Guffzilla** has offered to work on the port from a fork, on whatever Maxx444 is not working
  on, and to keep to Rust so the code matches Beau's. His work comes in as branches that
  Maxx444 merges or declines.
- For anyone contributing: no Blizzard art, sound, maps or tables in the repository; say where
  ported code came from; check behaviour against Warcraft I Remastered; tick the tracker only
  for what was seen working.
- **Needs Beau (ONHOLD):** terrain art through the loader, extensions in single-player, a
  portrait per extension unit, a building's footprint. The list is in the loader limits note
  (kept locally). Notes and questions went to him on 2026-11-29, with four routes for single
  player; his answer is awaited.

## What goes on while the answer is awaited (2026-11-29)

`TRACKER.md`, "Do it now", has the numbered list. By sub-plan:

| Sub-plan | Standing |
|---|---|
| 1. Units & buildings port | **DO IT NOW** for art, frame rows, sounds, names. **PLUGIN** for spells, upgrades and building requirements. **ONHOLD** for the single-player route for art, a building's size in the game, portraits |
| 2. Unit stats, priorities & production tables | **DO IT NOW**; the numbers are read. **PLUGIN** for the ones a map cannot carry (spell costs, research, speed, the miss rule) |
| 3. AI Reminder System | waits for its turn; goes into the same plugin |
| 4. Attack routes | waits for its turn; goes into the same plugin |
| 5. Campaign briefings & cinematics | reading every mission's goal: done. **PLUGIN** for a goal that ends a mission. **ONHOLD** for briefings and the campaign order |
| 6. Tileset edge cases & the 71 levels | **DO IT NOW** |
| 7. Multiplayer | waits for its turn; every player will need the plugin |

Packaging is **ONHOLD**. **PLUGIN** means the port's own plugin, the interim choice of
2026-11-29 (next section but one). The balance switch is no longer parked: Maxx444 un-parked
it on 2026-11-30 as one module of that plugin.

## The interim plugin (decided 2026-11-29)

Decided by Maxx444: for the workarounds the port needs before Beau answers, use a plugin of
our own, and change each one later to what suits it best. A plugin can reach more than a map
or an extension, can carry options, and can choose when and in which game mode it acts. In
the notes sent to Beau this was "Route 3", ranked last because serving files through a
plugin is heavy and fragile. The decision takes it up for **rules**, not for files.

The terms it is built on:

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

What the loader's public plugin guide (`hastinbe/w2r-sdk`, `docs/abi.md`, MIT) offers, read
2026-11-29: events for a match starting and ending and for the lobby's game modes; reading a
named table of the game (4,096 bytes a call, never crashing); a list of the units the local
player may know about; settings declared for the options screen; a data folder of 64 files and
16 MiB; messages to the same plugin on other machines, in a lobby only; orders for the local
player's own units only. Writing to a table, or changing what a routine does, is `hooks.raw`.
There is no event for each tick and none for a map being loaded.

What the decision changes:

| What | Before | With the plugin |
|---|---|---|
| The Keep and Castle step | on hold | the plugin's first rule (with the upgrade buttons taken off in the map) |
| A goal that ends a mission | on hold: triggers run only in Arcade games | by the plugin, from the goal byte the converter reads |
| Spell costs, research prices and times, upgrades | on hold | by the plugin's balance module |
| Walking speed; one blow in five missing | no place in a map | by the plugin's balance module |
| Sight | could go into a map, not carried | unchanged: a map can carry it |
| The Warcraft I balance switch | parked | **un-parked 2026-11-30:** one module of the plugin with one switch, Warcraft I's numbers by default on a Warcraft I map; the spell, research, upgrade, speed and miss-rule numbers are its content |
| How the computer plays; the attack routes | third and fourth jobs, planned as a plugin | the same plugin; their order is unchanged |
| The card picture of a new unit | on hold | possible; not looked at |
| Unit art, sounds, terrain | on hold (files on disk in a test copy meanwhile) | unchanged: not the plugin's work |
| A building's size in the game | on hold | unchanged; not looked at |
| Briefings, the campaign played in order | on hold | unchanged |
| Multiplayer | seventh job | every player needs the plugin, so single player comes first |
| Packaging | on hold | one more thing to install, and the player must allow it |

The numbered work is in `TRACKER.md`, "Do it now", list F. The plugin's first rule is the
Keep and Castle step (`docs/formats.md`).

**The frame is built (2026-11-30, `crates/w1r-plugin`; version 0.2.0 since 2026-12-03) and
not yet loaded in the game.** It changes nothing. Besides logging what it would do, it can
write what it reads of the game's named tables to a file, so that the tables the rules need
are learned from one started match instead of from taking the game apart. Since 0.2.0 it can
also watch the game's file reads and list them, passing every request on unchanged: the first
step of handing the game Warcraft I's files in memory (point 4 above). For that it asks for
the loader's hooks permission besides reading.

**The balance module (un-parked by Maxx444, 2026-11-30).** The balance switch that was parked
on 2026-11-27 is folded into the plugin as one module, so that the plugin does not apply half
of Warcraft I's balance with no way to turn it off. One switch covers all of it, Warcraft I's
numbers by default on a Warcraft I map: hit points, armor, damage and the miss rule, range,
every cost from magic to gold and lumber, build and research times, what upgrades add, sight
and speed. What is read, what is applied and what is still to read is listed under item 27
of list F. **Decided by Maxx444, 2026-11-30: the maps keep their numbers, and the plugin puts
Warcraft II's back when the switch says so**, so the maps still play right without the
plugin. Terrain and placed units are the same either way; the switch touches the table of
numbers only.

## Comparison Table

| Aspect | w1r-port (Maxx444/w2rML-w1r-port) | OdinWar1 (guffzilla/war1) | Reuse / Value for w1r-port | Adjustments / Notes | Use Cases |
|--------|-------------------------------|---------------------------|--------------------------|---------------------|-----------|
| **Primary goal** | Converter: play W1 content inside W2R via Mod Loader (PUDs + tilesets + .w2rx) | Full from-scratch recreation of W1 + W2 (Odin/SDL3 + Go services) | High-level AI behavior reference; unit/building priority tables | Different runtime target (W2R engine vs own engine) | W1 campaign/custom maps in W2R; parity reference |
| **Architecture** | Rust Cargo workspace (CLI converter + formats lib) | Odin client + Go multiplayer/account services | Patterns for data-driven AI, reminder system | Keep Rust; plugin for runtime behavior | Conversion pipeline + future plugin |
| **Content loading** | Reads W1R files (.bin, .vmp, tilesets); writes PUDs + tileset files | Native loaders + editors | Format insights already used; attack route tables | Already largely independent | Level conversion (71 levels) |
| **Tilesets / terrain** | Exports classic + HD (forest/swamp/dungeon); road/wall/tree tables | Own rendering + editors | Validation of tile classes, edge cases | Already advanced in w1r-port | In-game visual parity |
| **Unit stats / balance** | Embeds HP, armor, damage, cost into PUDs; stand-ins today | Recovered native tables + production weights | Priority tables, original stats for fidelity | Move to .w2rx / plugin later | Accurate combat numbers |
| **AI — reminder / rebuild** | Not yet implemented (parked, plan item 4) | Native reconstruction: reminder records, rebuild on original coords, retrain to posts | **Direct reference** for the plugin design | Must live in plugin (cannot be in PUD) | Computer keeps starting base |
| **AI — routes / focus / production** | Routes present in level files; not yet consumed | Weighted attack routes, focus/target selection, worker allocation | Route data + priority logic | Routes may need triggers or plugin | Authentic computer attacks |
| **Map editing** | Converter + PUDForge for validation | Integrated map editors | Placement rules, stacked unit handling | Spreading already done for units | Clean PUDs |
| **Multiplayer** | Via W2R (stock + Mod Loader). Must preserve all existing **w1r** multiplayer functions; only add to or enhance them. Goal: keep using the W2R multiplayer system. | Custom authoritative services (Go) separate from the client; full multiplayer reimplementation for OdinWar1. | Less direct (different stack). w1r-port stays on the W2R path so **w1r** multiplayer behavior is retained and can be extended. | Single-player / computer AI first; multiplayer later via existing W2R systems. No loss of **w1r** multiplayer features. | Custom games and campaigns against computer or other players inside W2R, with full **w1r** multiplayer compatibility |
| **Status / maturity** | Converter strong on terrain/maps; AI and full units pending | Advanced AI reverse-engineering; full engines WIP | Provenance-tracked native behavior | Cite source of borrowed ideas/code; port allowed by the author's permission | Evidence for design decisions |

## Broader Plan

### 1. Foundation (current focus)
- ~~Finish converting all 71 official Warcraft I levels.~~ Done 2026-11-28 (187 maps). What is left is playing them: 6 of 71 played.
- Resolve remaining terrain edge cases: a blast next to rock; walls that break (wall runs are placed already); dungeon doors and mission exits (terrain markers 12 and 32).
- ~~Cut a tree on a Warcraft I map.~~ Seen on 2026-11-25: trees are cut and leave stumps.
- Address stacked buildings (currently written as piles; game keeps only one).
- Keep the existing unit-spreading logic for stacked men.

### 2. Units & content fidelity
- Read unit stats, priorities, costs and production weights from the program, using OdinWar1's addresses as the index (see the reuse rule). Hit points, armor, damage, range, costs and time are done.
- Align them with what w1r-port currently embeds in PUDs.
- Prepare the data for the future .w2rx extension (art, sounds, names, spells) so numbers live in one place.

### 3. Computer AI (plugin path)
- Implement the AI Reminder System first (design already drafted).
  - Snapshot starting buildings and fighters on match start.
  - Rebuild on original coordinates / retrain fighters to posts.
  - Skip workers and the two castles.
- Layer attack routes and focus/target selection afterward, using OdinWar1 as the behavioral spec.
- All runtime AI that cannot live in a PUD goes into a W2R Mod Loader plugin (`game.read` + likely `hooks.raw`, `affects_simulation: true`).

### 4. Missions & packaging
- **Mission goals first.** Each level's header has a flags byte (0x8E) that says what kind of goal it has (tutorial, destroy, rescue, reach the exit) and a rescue count (0x92). Reading them for all 24 missions is a small converter job and unblocks the briefings sub-plan.
- Encode victory conditions, and **campaign briefings / cinematics**.
- Briefings and cinematics are content that sit on top of the converted maps; they can be authored once the maps load cleanly and do not block unit or AI work.
- Package as a Mod Loader total conversion (or campaign data pack once terrain/art path is settled with the loader maintainer).
- Fog of war (campaign): optional one-time prompt at total-conversion install (“keep current W2R fog” vs “prefer w1r-style while conversion is active”). If the prompt is not built or fails, fall back to the player’s current W2R setting. Detailed w1r-style fog parity deferred. Multiplayer does not override the host’s options.

### 5. Cross-project reference process
- Maintain a living “What we take from OdinWar1” section (or companion doc) so later subplans stay aligned.
- Note the source of any borrowed ideas or ported code so they can be checked against w1r. Code may be used or ported as the reuse rule above says.

## Suggested Subplans (ordered)

1. **Units & buildings port** (art, sizes, names, tooltips, portraits, sounds, basic spells/upgrades) — highest priority; establishes real W1 units and correct placement sizes.
2. **Unit stats, priorities & production tables** — data fidelity for HP/armor/damage/cost and production weights (feeds converter and AI).
3. **AI Reminder System** (design draft already exists) — first runtime AI piece.
4. **Attack routes consumption** (draft exists) — second runtime AI piece.
5. **Campaign briefings & cinematics** — mission presentation layer (goals, briefings, cutscenes). Can start once maps are playable; does not block units or AI.
6. **Tileset edge-case checklist** & **Full 71-level conversion status tracker** — supporting / parallel work.
7. **Multiplayer** — preserve every existing w1r multiplayer function and only add to or enhance it, using the W2R multiplayer system. Comes after single-player content (units, AI, missions) is solid so nothing is lost. Multiplayer defaults to the match host’s options without interference from the conversion.

## Notes
- This is a planning document only. No code or repo changes are implied until explicitly requested.
- Code may be used or ported where it fits w1r-port's architecture, as the reuse rule above says. All behavior must still be validated against w1r.

## Credits / Acknowledgments

- **Warcraft I Remastered (w1r)** — functional baseline for all behavior, stats, AI, and conversion output.
- **OdinWar1 (guffzilla/war1)** — reference for reverse-engineered native AI logic (AI Reminder System, attack routes, focus, production priorities) and recovered data tables from classic war1. Relevant logic and code may be ported where it fits w1r-port’s architecture and is validated against w1r. Guffzilla gave Maxx444 permission on 2026-11-28 to use the source as we see fit; it has no licence file (see the reuse rule).
- **W2R Mod Loader** — runtime platform for playing converted w1r-port content inside Warcraft II Remastered.

---

*Draft for Maxx444/w2rML-w1r-port. Comparison and plan based on project TRACKER.md, plan docs, and prior review of OdinWar1 / guffzilla/war1.*
