# Draft: Campaign Briefings & Cinematics for w1r-port

> [0.21.1 checkpoint](release-0.21.1.md) ? See the release notes for tested behavior and known issues. The design and research below retain their original scope.

**Project:** Maxx444/w2rML-w1r-port (w1r-port)  
**Date:** 2026-11-29  
**Status:** Draft for review  
**Priority:** Fifth subplan (after units port, stats tables, reminder/rebuild, and attack routes)

## Standing, 2026-11-29: ONHOLD, except the inventory

- **DO IT NOW:** phase 1, the inventory. The goal kind, rescue count and objective text of all
  24 missions by one command, and the door and exit markers confirmed in the program and
  written into the maps (`TRACKER.md`, "Do it now", items 18 and 19).
- **PLUGIN** (the interim choice of 2026-11-29; `TRACKER.md`, "Do it now", list F, item
  26): a goal that ends a single-player mission. The inventory is done (`w1r-port goals`),
  and the plugin can read the goal byte and the rescue count from the file the converter
  writes for each map. What the game does for each goal bit still has to be read in the
  program before it is copied.
- **ONHOLD:** the briefing screen and the campaign order, which depend on Beau's answer to
  the notes of 2026-11-29.

## Purpose

Encode Warcraft I campaign mission goals, briefings, and cinematics so a converted campaign can be played in order inside Warcraft II Remastered with the original presentation layer.

Briefings and cinematics sit on top of converted maps. They do not block unit or AI work and can be authored once maps load cleanly.

**Baseline rule:** All text, timing, and presentation must be checked against **w1r (Warcraft I Remastered)**.

## Scope

- Mission goals (example: Human mission 1 — build 6 farms and a barracks).
- Briefings (pre-mission text and any associated portraits or stills).
- Cinematics / cutscenes where they exist in the original campaign.
- Victory and defeat conditions that are not already expressed by the map itself.
- Ordering so all 24 campaign missions can be played in sequence.

Out of scope for the first pass: full voice-over recreation, multiplayer lobby changes, or custom map briefings.

## Review, 2026-11-29

*Reviewed 2026-11-29 against the working folder, the game tests of 2026-11-28/29, OdinWar1 and War1Edit (`docs/plan-review-2026-11-29.md`).*

- **The inventory can be a command.** Every level file holds its objective text (its offset is
  at 0x94) and its goal flags (0x8E: 01 tutorial, 02 destroy, 04 rescue, 80 reach the exit)
  with a rescue count (0x92). **Done 2026-11-29:** `w1r-port goals` prints
  every mission's goal kind, rescue count and text, and the goal byte fits all 24 missions and
  all 71 levels. What the game does for each bit is still War1Edit's description, not yet read
  in the program.
- **Name the blocker.** Triggers run only in Arcade games; a plain single-player game ignores
  them. So goals in a single-player campaign need either a change by Beau or our own plugin
  (the loader knows `MissionWon` and `MissionLost` by name).
- **Exits and doors** are terrain markers in the level's terrain file (32 and 12). The rescue
  and exit goals need them written into the map.
- Later, as Maxx444 has said: upscaled cutscene videos, once a complete port exists.

## Goal

A player can start the Human or Orc campaign in W2R, see the correct briefing, play the converted map, and advance to the next mission when the goal is met.

## Architecture

- Converter or a companion tool writes a campaign definition (JSON, TOML, or Mod Loader data pack) that lists missions in order, each with:
  - Map file reference
  - Goal description / win condition
  - Briefing text (and optional portrait or image references)
  - Optional cinematic script or asset list
- A Mod Loader plugin or extension (or the loader’s own campaign support, if available) presents the briefing before the map loads and checks the goal during play.
- Assets (portraits, stills) stay out of the public repo and are delivered via the install step or extension.

## Phased implementation

1. **Inventory**
   - List all 24 campaign missions with their official goals and briefings from w1r.
   - Note which missions have distinct cinematics versus text-only briefings.
   - Record the exact win/lose conditions that are not already in the map data.

2. **Data format**
   - Design a simple campaign file the converter or a packaging step can emit.
   - Include mission order, map reference, goal text, briefing text, and optional asset references.

3. **Briefing presentation**
   - Implement the minimal UI or loader hook that shows the briefing before the map starts.
   - Confirm it works for at least Human mission 1.

4. **Goal checking**
   - Add runtime checks (plugin or map triggers, whichever is lighter) for the most common goals (build N of X, destroy Y, rescue Z).
   - Advance to the next mission on success.

5. **Cinematics (optional first pass)**
   - For missions that have them, add stills or short sequences.
   - Full animated cinematics can follow later.

6. **Packaging**
   - Bundle the campaign definition with the converted maps and unit extension so it can be installed as a data pack or total conversion.

## Validation plan

- Play Human mission 1 end-to-end in W2R: briefing appears, map loads, goal is recognized, next mission is offered.
- Spot-check 2–3 more missions (including one with a cinematic if available) against w1r.
- Confirm mission order matches the original campaign.

## Open questions

- Does the W2R Mod Loader already expose campaign or briefing hooks, or must we build a small presentation plugin?
- Best place for briefing text and goal data: sidecar files next to maps, a single campaign manifest, or inside the `.w2rx` extension?
- How much of the original cinematic assets can be legally extracted/recreated and delivered outside the repo?
- Whether goal checking should live in the same AI plugin or in a lighter mission-specific plugin.

## Fog of war (campaign)

Fog of war first applies to campaign / single-player play.

Optionally add a one-time prompt at total-conversion install:
- “Keep current W2R fog”
- “Prefer w1r-style while conversion is active”

If the prompt is not yet built or fails, fall back to the player’s current W2R fog setting. Detailed w1r-style fog parity is deferred. Multiplayer games ignore this choice and use the match host’s options.

## Future goals

- If feasible, upscale cinematics and briefing artwork (higher-resolution stills, cleaner portraits, or modest animation improvements) while keeping the original composition and timing. This is optional and only after the baseline presentation matches w1r.

## Dependencies

- Foundation maps must load and be playable (mostly done).
- Units & buildings port improves presentation but is not strictly required for text briefings.
- Does not depend on reminder/rebuild or attack routes; those improve the computer opponent but are orthogonal to the briefing layer.
- Feeds the eventual packaging / total-conversion step.

---

*Subplan for Maxx444/w2rML-w1r-port. Derived from TRACKER §6 and the broader plan.*
