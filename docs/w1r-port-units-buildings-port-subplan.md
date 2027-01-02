# Draft: Units & Buildings Port for w1r-port

**Project:** Maxx444/w2rML-w1r-port (w1r-port)  
**Date:** 2026-11-29  
**Status:** Draft for review  
**Priority:** First subplan (before stats tables, AI, or missions)

## Standing, 2026-11-29: part DO IT NOW, part ONHOLD

Notes and questions went to Beau on 2026-11-29; his answer decides the single-player route.
The numbered list is in `TRACKER.md`, "Do it now".

- **DO IT NOW:** everything that serves any route. Seeing the first nine units in a game, the
  three left out (Ogre, Skeleton, Daemon), the units with only a stand-in, building art, the
  pictures of a loaded worker, weapon and building sounds, names and tooltips (phases 1, 3, 4
  without portraits, and 5).
- **PLUGIN** (the interim choice of 2026-11-29; `TRACKER.md`, "Do it now", list F): spells
  and upgrades (phase 6), and Warcraft I's own building requirements, starting with the
  Keep and Castle step taken away. Rules only: the plugin serves no pictures or sounds.
- **ONHOLD:** how the art reaches a single-player game, a building's size in the game
  (phase 2), portraits, and the final check (phase 7).

## Purpose

Replace the current Warcraft II stand-in units and buildings with real Warcraft I units and buildings inside Warcraft II Remastered, delivered through the W2R Mod Loader’s extension format (`.w2rx` or equivalent). That is the multiplayer (Arcade) route only: how the art reaches a single-player game is not chosen yet.

This is the largest remaining content gap. Correct building sizes also let the map writer stop shifting units off building footprints.

**Baseline rule:** All visual, size, name, and behavioral details must be checked against **w1r (Warcraft I Remastered)**.

## Scope (from TRACKER §5)

- Warcraft I unit art (HD and classic)
- Warcraft I building art at Warcraft I sizes (Town Hall 3×3, Blacksmith 2×2, etc.)
- Names, tooltips, portraits
- Sounds
- Spells and summoned creatures with timed life
- Upgrades
- Warcraft I balance switch (un-parked 2026-11-30: one module of the port's plugin)
- (Needs Beau) Terrain art delivered by the loader instead of disk swaps
- **Warcraft I's own building requirements** (added 2026-11-29). Decided by Maxx444: the Keep
  and Castle step is taken away altogether, so a Town Hall is enough as in Warcraft I. That
  means the upgrade buttons off the halls (a map's allowed list) together with Warcraft II's
  requirements lifted (the loader, or a plugin of ours through the tables the loader names).
  **PLUGIN**: it is the first rule of the port's interim plugin. See `docs/formats.md`,
  "The Keep and Castle step"

## Review, 2026-11-29: what is already known

*Reviewed 2026-11-29 against the working folder, the game tests of 2026-11-28/29, OdinWar1 and War1Edit (`docs/plan-review-2026-11-29.md`).*

- **Decided (Maxx444, 2026-11-28).** Units **replace** the stock Warcraft II ones (the loader
  renames and redraws a stock unit): the maps, the computer's scripts and the buttons all name
  stock units. Buildings get Warcraft I's size and the cells Warcraft I gives them. Both games'
  units in one match is a separate project.
- **Decided (Maxx444, 2026-11-29): the extension route is not the way for single player.** An
  extension runs only in an Arcade game, which is multiplayer; it keeps its uses there for now.
  Single player needs a different approach, **not chosen yet**. Where this plan says "delivered
  through the extension", read that as the multiplayer route only. The converted art, the frame
  order, the voice lists and the numbers carry over to whatever the single-player route is.
- **First batch built, untested in the game (2026-11-29).** Nine units with a true Warcraft II
  counterpart: Footman, Peasant, Knight, Archer, Lothar, Grunt, Peon and both Catapults (the
  Human one takes the Ballista's place and throws the Catapult's stone). The loader's
  tool packs them and reads them back; none has been seen in a game.
- **The extension format is known and tried.** A unit entry has `slot`, `name`, `like`, `art`,
  `art_eras`, `train`, `hotkey`; numbers go in `rules.units`; sounds are replaced by game path.
  `w2r-loader extensions pack` builds the package and `check` reads it back.
  `w1r-port unit footman` writes one; it was seen in an Arcade game on 2026-11-29.
- **Limits met in the game.**
  - No field changes a building's footprint. Until a hook or a loader field exists, the map
    writer has to keep placing by the stand-in's size.
  - No field sets a unit's portrait. A new unit in a free number keeps that number's hero
    portrait and voice (number 20 is Alleria's). So free numbers are for creatures where that
    is bearable; a portrait per unit is on the list for Beau.
  - Rules apply only in Arcade games. A plain single-player game did not carry the extension.
- **Sounds are simpler than they look.** Warcraft I has one voice per race (Human: five "what",
  two "yes", three annoyed). Replacing Warcraft II's shared Human and Orc sets does every unit
  at once. The loader accepts Warcraft I's 8-bit 11 kHz files.
- **The frame order comes from the two games' unit scripts** (done 2026-11-29,
  `crates/w1r-port/src/unitscript.rs`). The Footman's first order, read by eye, had walking
  rows 9 and 11 the wrong way round. Every unit converted since is lined up by the tool.

## Stand-ins to change (a suggestion, 2026-11-29: needs review, not built)

**Status: suggestion only.** Nothing here is decided. It needs Maxx444's review, and two of its
points need a look in the game first (marked below).

**Since this was written (note added 2026-12-01).** Maxx444 decided on 2026-11-30 that
stand-ins keep off the unit numbers the Mod Loader counts as free (20-25, 34-37, 44, 46-48,
54), so that all of them stay for the project that puts both games' units in one match. That
rules out three numbers proposed below: Grom Hellscream (25), Danath (46) and Korgath
Bladefist (47). It also means Medivh has to move off Khadgar (24), which the "Keep" list
below still names. Read from the maps' own unit data the same day: Warcraft II's Daemon has
a flyer's movement class, so "believed to fly" below is settled by the data, though not yet
seen in a game. A revised table is to be drawn up from the units outside the free list
(`TRACKER.md`, "Do it now", item 23). Everything else in this section stands as proposed.

The converter turns each Warcraft I unit type into a Warcraft II unit (`stand_in` in
`crates/w1-formats/src/pud.rs`). Checked against the levels and Warcraft II's `unitdata.dat` on
2026-11-29, five groups should change before the units port gives each stand-in its art. Maxx444
asked for this to go into the plans only; the table in the code is unchanged.

**The rule:** every Warcraft I type that is on a map gets a Warcraft II number of its own, a
monster gets a body that fights on the ground, and a unit a mission goal names gets a number
nothing else uses.

| Warcraft I unit | Stand-in now | Problem | Proposed |
|---|---|---|---|
| Ogre (type 19) | Ogre | The Raider (type 7) is also Ogre, and `orc04` (4 Raiders, 19 Ogres) and `orc08` have both: one look and one set of numbers for two units | A melee type of its own, such as Korgath Bladefist (47). The Raider keeps Ogre: it must be trainable at the Orc barracks |
| Spider, Slime, Scorpion (21, 22, 24) | Critter | Three types on one stand-in (all three are on `orc08`). The Critter is Warcraft II's harmless animal: 5 hit points and no damage in stock data. Whether it fights once the map gives it Warcraft I's numbers has **not been seen in a game** | A fighting ground type each, such as Attack Peon (17), Danath (46), Uther (52) |
| Fire Elemental, Water Elemental (23, 31) | Daemon | Three types on one stand-in; `human08` has four Fire Elementals and the Daemon together. Warcraft II's Daemon is believed to fly, which would take it over dungeon walls and out of reach of melee units: **to check in a game** | Ground types of their own, and one for the Daemon (28) too if it does fly |
| Griselda, Garona (17, 18) | Grunt | Mission targets ("kill Griselda and her minions", "save Garona") that look and count like any Grunt, so a goal check cannot find them | A hero number each, such as Grom Hellscream (25) and Zuljin (53). Lothar and Medivh already have their own |
| Cleric, Necrolyte (12, 13) | Paladin, Ogre-Mage | In Warcraft II these are the upgraded Knight and Ogre. The converter borrows the stock upgrade rules and does not switch that research off, so researching it on a converted map would turn every Knight into the Cleric's stand-in, and every Raider into the Necrolyte's | Keep the pairing (it gives the Cleric Heal and Holy Vision) and have the converter switch those two upgrades off in each map |

**Keep:** Human Catapult as Ballista, Spearman as Troll Axethrower, Conjurer as Mage, Warlock as
Death Knight, Medivh as Khadgar, Brigand as Attack Peasant, and all the buildings. Wounded as
Peasant is not ideal (a rescued Peasant can build and repair) but `human04` starts with no
gold; low priority.

**Before deciding:**

- Three of the numbers proposed here (25, 46, 47) are among those the Mod Loader counts as free
  for new units (20-25, 34-37, 44, 46-48, 54). As stand-ins they are stock types, which is what
  the port wants, but each one used here is one fewer for a project that adds units beside
  Warcraft II's.
- Maps sent to other players may only carry unit numbers the loader's check allows; 25, 46, 47,
  52 and 53 are allowed, and so is 17.
- The exact pick matters little, because the art is replaced in this port anyway. What matters
  is the rule above.
- Two things need a game: does a Critter with Warcraft I's numbers fight, and does the Daemon
  fly.
- Clerics and Necrolytes can only be placed, not trained: Warcraft II's Church and Altar train
  nothing, and an extension cannot give a stock unit a new place to be trained. How they are
  trained is an open question of this sub-plan.

## Goal

A converted map loads in W2R and shows authentic W1 units and buildings:
- Correct sprites / models for both graphics modes
- Correct footprint sizes so placement is exact
- Correct names, tooltips, and portraits
- Basic sounds and the most important spells/upgrades working

Everything else (full AI, briefings, multiplayer) can follow once units are real.

## Architecture

- Converter continues to write `.pud` files with unit type IDs that the port maps to W1 units.
- A Mod Loader extension (or data pack) supplies:
  - Art assets (sprites, portraits)
  - Metadata (names, tooltips, sizes, sounds, spells)
- Map writer reads the port’s declared building sizes and places units without the current stand-in size workarounds.

## Phased implementation

1. **Inventory & mapping**
   - Confirm the full unit/building list (types 0–51 already named in the converter).
   - Map each W1 type to a W2R extension entry.
   - Record footprint sizes from w1r.

2. **Sizes & placement**
   - Feed real building sizes back into the map writer.
   - Keep the current "move men off building ground" workaround until a building's footprint can really be changed in the game (no extension field does it today). Remove it only then.
   - Validate on a few official maps (Human mission 1, Lands End, etc.).

3. **Art pipeline (HD first; classic comes from it)**
   - Read the frame order from the game's unit script first (see the review above).
   - Build the HD sheet and its team-colour masks from Warcraft I Remastered's own HD art.
   - Classic costs nothing extra: the loader's `pack` makes the classic sprite from the HD sheet.
   - Keep assets out of the repo; deliver via the extension or install step.

4. **Names, tooltips, portraits**
   - Replace stock W2R strings with W1 names and tooltips.
   - Wire portraits.

5. **Sounds**
   - Select / attack / death / building sounds.
   - Match w1r where practical.

6. **Spells & upgrades (minimal set)**
   - Timed summons and the most visible spells.
   - Key upgrades.
   - Full spell suite can expand later.

7. **Integration & validation**
   - Load a converted map in W2R with the extension active.
   - Confirm units look, name, and size correctly.
   - Confirm the map writer no longer needs stand-in size adjustments.

## Validation plan

- Pick 3–5 official levels that show a representative mix of units and buildings.
- Compare screenshots / in-game appearance against w1r.
- Check footprint: a Town Hall occupies 3×3, a Blacksmith 2×2, etc.
- Document any remaining stand-in workarounds that can be removed.

## Open questions

- ~~Exact Mod Loader extension format details.~~ Answered: see the review above. Still open: whether a redrawn building can change its size, and how a unit gets a portrait.
- Source of art assets: extraction from w1r files vs. recreation. Must stay legal and out of the public repo.
- How many spells/upgrades are required for a first playable pass vs. later completeness.
- Whether classic and HD can share the same metadata and only swap art packs.

## Dependencies

- Foundation maps already convert and load (mostly done).
- Feeds directly into the next subplan (unit stats / priorities), because real unit IDs and sizes must exist before stats tables are finalized.

---

*Subplan for Maxx444/w2rML-w1r-port. Derived from TRACKER §5 and the broader plan.*
