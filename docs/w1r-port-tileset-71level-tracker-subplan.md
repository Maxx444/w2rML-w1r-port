# Draft: Tileset Edge-Case Checklist & 71-Level Conversion Tracker for w1r-port

> [0.21.1 checkpoint](release-0.21.1.md) ? See the release notes for tested behavior and known issues. The design and research below retain their original scope.

**Project:** Maxx444/w2rML-w1r-port (w1r-port)  
**Date:** 2026-11-29  
**Status:** Draft for review  
**Priority:** Sixth subplan (supporting / parallel work)

## Standing, 2026-11-29: DO IT NOW

None of this waits for Beau's answer (`TRACKER.md`, "Do it now", items 12 to 17): starting
more of the 187 maps, the blast next to rock, walls that break and dungeon doors, stacked
buildings (Maxx444 decides how), and the leftovers. Only one thing here is **ONHOLD**: terrain
painted by the loader for players, in place of files swapped on disk.

## Purpose

Finish the foundation work that is still open: remaining tileset and terrain edge cases, plus a clear tracker for converting all 71 official Warcraft I levels.

This work can proceed in parallel with unit ports, stats tables, and AI plugins. It does not block them, but cleaner terrain and a complete level set improve every later test.

**Baseline rule:** All visual and placement results must be checked against **w1r (Warcraft I Remastered)**.

## Scope

**Tileset / terrain edge cases (from TRACKER §2):**
- Rock table: a blast next to rock, verified in-game.
- Wall runs from level files, breakable walls, dungeon doors.
- Any remaining visual mismatches on forest, swamp, or dungeon after the current exports.

**71-level conversion tracker (from TRACKER §4):**
- **Built, 2026-11-28:** all 12 Human missions, all 12 Orc missions, the 4 demo levels, the test level and the 42 custom maps, with one map for each possible start: 187 maps, none failing. What remains is **playing** them: 6 of 71 played.
- Decision on the 4 demo levels and the test level.
- Stacked buildings still written as piles (game keeps only one); stacked men already spread.

## Review, 2026-11-29

*Reviewed 2026-11-29 against the working folder, the game tests of 2026-11-28/29, OdinWar1 and War1Edit (`docs/plan-review-2026-11-29.md`).*

- **A shipping rule found by a crash.** With Warcraft I's forest files in place of Warcraft
  II's, a **stock** forest map crashes when a tree is cut (twice on 2026-11-28; the routine at
  `0x4EB464` swaps a tree's tile for its stump). So Warcraft I terrain must be switched in per
  map, never left in place of a stock tileset. A plain file swap is for the test copy only.
- ~~**One more test:** cut a tree on a Warcraft I map.~~ Already seen on 2026-11-25, in HD and
  in classic graphics: workers cut trees and stumps appear (`TRACKER.md`, section 2).
- **Closed:** alternate starts are separate maps (`<level> start <n>`).
- **Doors and exits:** terrain markers 12 and 32 in the level's terrain file (War1Edit's
  names; to be confirmed in the program). Wall runs are placed; walls do not break yet. How a
  wall takes damage is described in `docs/references/war1edit-war1load-reference-2026-11-29.md`
  and has to be read in the program before it is built.

## Goal

- Every remaining terrain edge case either fixed or explicitly documented as matching w1r.
- A living checklist showing which of the 71 official levels convert cleanly, load in W2R, and have been played at least once.
- Stacked-building handling decided or deferred with a clear note.

## Architecture

- Converter continues to emit tileset files and PUDs.
- Edge-case fixes land in the tileset exporter or map writer as needed.
- Tracker lives in `TRACKER.md` (or a companion checklist) and is updated only after in-game or tool verification.

## Phased implementation

1. **Edge-case inventory**
   - List every open terrain item from TRACKER §2.
   - Reproduce each in a minimal test map or an official level that exhibits it.
   - Record the current visual result versus w1r.

2. **Rock table & walls**
   - Fix or confirm the rock-blast case.
   - Implement or document wall runs, breakable walls, and dungeon doors.
   - Validate in-game on the levels that use them.

3. **Stacked buildings**
   - Decide whether to spread, drop extras, or leave as-is for the units port to resolve.
   - Document the decision and any remaining food/placement impact.

4. **71-level sweep**
   - ~~Convert the remaining official levels in batches.~~ Done 2026-11-28: all 71 are built (187 maps). What remains is playing them (6 of 71 started) and the leftover terrain cases.
   - For each: confirm the tool writes a valid PUD, the map loads in W2R, and (where practical) play far enough to see terrain and starting units.
   - Update the tracker with date and verification method.

5. **Demo / test levels**
   - Decide keep, convert-for-reference, or skip.
   - Note the decision in the tracker.

## Validation plan

- Rock-blast and wall cases: side-by-side with w1r on the same level.
- At least one newly converted Human mission, one Orc mission, and one custom map loaded and briefly played in W2R.
- Tracker counts at the top of TRACKER.md updated whenever a level moves from “built” to “played.”

## Open questions

- Best way to handle stacked buildings without waiting for the full units port (spread, cull, or leave).
- ~~Whether alternate starts on custom maps need separate PUDs or a single map with notes.~~ Closed above: one map for each start.
- How much of the wall/door logic can live in the tileset export versus needing runtime help.
- Priority order inside the 71 (campaign first vs. custom maps that stress edge cases).

## Dependencies

- Mostly independent; can run in parallel with subplans 1–5.
- Cleaner terrain and a larger set of playable maps make unit, AI, and briefing tests easier.
- Stacked-building decision may be informed by the units & buildings port (real footprint sizes).

---

*Subplan for Maxx444/w2rML-w1r-port. Derived from TRACKER §§2 and 4 and the broader plan.*
