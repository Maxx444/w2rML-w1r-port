# Warcraft I Port 0.21.1 ? 2027-01-02

This is the source checkpoint for the build used to report the Save and Load issue to Beau. The original installed DLL and the archived DLL both have SHA-256 `7a419762fecb11ce650c0535f8449f9d37e8aba8b2bbf13941328a31242db392`.

## What changed since 0.18.3

- 0.19.x integrated the Warcraft I choices into Music Version and connected campaign victories to the next briefing.
- 0.20.x starts a mission directly from its briefing, searches one folder deeper for campaign maps, and keeps Warcraft II campaigns from inheriting a previous map's graphics. Defeat offers Quit to Menu. The port's campaign progress remains separate.
- 0.21.0 returns campaign restarts to the briefing and restores Warcraft I terrain and units on saved-game loads. Music Version offers Classic, Remastered, Warcraft I Classic, Warcraft I Remastered and Random.
- 0.21.1 adds diagnostic logging only. It records menu list changes, file names and counts. The preceding window and elapsed time inform estimates of which input caused a refresh. The tracker does not directly observe folder reads.

## Reproduction and workaround

On game build 1.0.2.3117 with existing manual saves, start a fresh session and enter a mission without opening Save or Load. Try Alt+L and Alt+S, cancelling each. The manual saves are missing. Click Load in the game menu and cancel. Alt+L now lists the saves while Alt+S still omits them. Click Save and cancel to populate the other list. No save needs to be written. The issue reproduced with Hotkeys enabled and disabled.

Use each menu button separately. A stale Save list can suppress the overwrite warning. The report has been sent. Keep diagnostics enabled until a response and a verified fix. No shortcut fix is included. Review filenames before sharing logs.

## Verification and open issues

- Confirmed in play on 0.21.1: Alt+R and menu Restart return to the briefing, saved games restore Warcraft I graphics, and switching back to Warcraft II music works.
- Random queues the correct race on fresh starts. A Human match followed by an Orc 3 save queued human6 at 05:16:41. Recheck playlist selection after cross-race loads. Single-version mission repeats still need verification.
- Import adds missing wins independently for each race. It preserves existing wins and losses and backs up progress before writing changes.
- The campaign ends at the mission list. Opening cinematics, finales, new results screens and the experimental Slime conversion are outside this checkpoint.

## Build verification

From this workspace run `cargo build --release --locked -p w1r-plugin --target i686-pc-windows-msvc` and `cargo test --workspace --locked`. The recovered source passed 254 tests with 9 ignored. The rebuilt DLL matched the archived binary after excluding PE timestamps and the CodeView GUID and age. The distributed repository contains source, without game assets, generated maps, local diagnostics or DLLs.
