# How Warcraft I's computer plays a mission

> [0.21.1 checkpoint](release-0.21.1.md) ? See the release notes for tested behavior and known issues. The design and research below retain their original scope.

Read from Warcraft I Remastered 1.0.0.2762 on 2026-12-31 (addresses in brackets) and from the 24 campaign
level files. "Seen in the code" throughout; nothing here was timed in a running game.

## The clock

- One game tick runs the planning routine (`00506C70`) once and then every unit's script (`0050A2F0`).
- A unit or building with nothing to do "thinks" when its script says so: **once every 9 ticks**
  (the idle state of every type, followed through `script.bin`: 223 thinks in 2000 ticks).
- To carry a time over to Warcraft II: a man crosses a cell in 40 to 47 ticks here and in 15 there, so
  **Warcraft II ticks = Warcraft I ticks / 3** keeps attacks and training in step with walking.

## Each level's table (the header, copied to `0070E7D8`)

| Offset | What the computer does with it |
|---|---|
| 0x00 | what may be trained: bit 0 Footman/Grunt, 2 catapult, 3 Knight/Raider, 4 Archer/Spearman |
| 0x04, 10 x 5 bytes | per research and player: FF never, 0 to come, 1 or more had. The last seven decide the spells the computer casts |
| 0x3A, 16 x u16 | **pause between two trainings**, in thinks, for building types 34 to 49 |
| 0x88, 5 bytes | who runs each player: 0 person, 1 computer, 2 nobody |
| 0x8E | flags. 01 the computer only defends; 40 sends one man every 6000 ticks; 04 or 80 the first after 6000 ticks, then one every 350. It is always the first fighter in the game's list, so nobody else goes while he lives (`00506DDE`) |
| 0x96, u16 per player | workers wanted (4 for each computer side in all missions) |
| 0xA2, 0xAC, 0xB6, 0xC0 | attack group: size at first, groups until it grows by one, count so far, most. **Only the first number of each is used, for all sides together** |

## Training (`004DB460`, `004DC7C0`, table `007064D8`)

A finished building counts its pause down by one a think; at 1 it trains if the side can pay and has food,
and the pause begins anew either way. All computer sides follow the same table.

Food is counted for the computer as for a person (`004EC890`, `004DE880`, `004DE930`): 4 for each farm, 1 for
the Town Hall. A side that starts at its limit trains nobody until it loses somebody, and sends no group
meanwhile: Human 3 starts with 15 of 17, and stands still once its two missing workers are there.

| Building | Trains |
|---|---|
| Barracks | by lot among what is allowed: Footman/Grunt 4, Archer/Spearman 6 (only with a Lumber Mill), catapult 2 and Knight/Raider 8 (both only with a Blacksmith). "With" means any computer side has one |
| Church, Temple | Cleric/Necrolyte, while the side has no more casters (all four kinds) than farms, counted up to 4 |
| Tower | Conjurer/Warlock, under the same limit |
| Town Hall | a worker while there are fewer than wanted |
| Lumber Mill, Stables, Blacksmith | the equipment upgrades, up to step 2 |

## Workers (`00506970`)

Each think an idle worker takes the first of these that applies:

1. **Rebuild or repair**, while fewer than two thirds of (workers - 1) do so. The choice is the highest of: a
   lost building to put back (Farm 50, Barracks/Church/Tower etc. 40, Town Hall 120, Mill/Stables/Smith 20) and
   a building below three quarters of its hit points (45, 35, 45, 15; castles 50). With under 200 gold and
   under 100 lumber only the Town Hall counts. A lost building is put back on its own cells; where they are not
   clear or it cannot be paid, it waits 255 ticks.
2. **Gold**, while fewer than (workers - 1) are at it. The mine nearest to the hall and to himself.
3. **Lumber**: so one of them always cuts wood. He searches in rings round the hall.

## Lost men and new men (`00506040`)

- What stood on the map at the start is kept: a lost one leaves a note with its type and post.
  Workers and the two castles leave none.
- A new man of a type that was lost takes the post in three cases of four while the side has notes
  (one of four otherwise); else he draws an attack route.
- Catapults always draw a route (but not in Human 12 and Orc 12 or the like, levels 7E and 7F).
- In a level with flag 01 a new man stays near where he came out.

## Attack routes (`00505F00`, `00505FC0`, `00506760`)

- A route is drawn by its chance. Without routes the man goes straight for the player's centre.
- He walks to the first point and waits. When as many wait on that route as the group is big, all go on
  together, point by point, each on his own once he is within 4 cells of a point.
- After the last point: for the player's centre. Casters stop at the last point but one.
- Each group sent counts one; after "growth" groups the size grows by one, up to the most.
- The player's centre is the 16 x 16 block of the map with the most in it, a building counting 4
  and a man 1. It is looked up anew every 800 ticks.

## Anger

When a computer side loses a building, **every fighter of it leaves his post and goes for the player's
centre** (`00509EBE`, `00506E29`). Castles: all three sides do.

## A fighter with nothing to do (`00506630`)

1. Attacks an enemy within 8 cells (4 if he only defends; catapults their range + 2).
2. Helps a building of his side that is being hit, within 30 cells of the hall: the enemy within 10 of it.
3. Goes for the player's centre if he is attacking; shuffles if he waits on a route; otherwise goes back to his post.

Casters (`00506260`) look at their magic first: Cleric 125 invisibility for a hurt Knight or Archer
(healing from 3), Necrolyte 125 unholy armor, 70 raise dead within 10 cells; Conjurer 255 elemental or
scorpions, 150 rain of fire; Warlock 255 daemon, 60 spiders, 50 poison cloud.

## The missions

Pauses are for barracks / temple / tower; "group" is first size, groups until it grows, most.

| Level | Pauses | Group | Flags |
|---|---|---|---|
| human01 | 200 / 500 / 500 | 1, 3, 6 | 01 |
| human02 | 400 / 500 / 500 | 1, 3, 6 | 42 |
| human03 | 400 / 800 / 500 | 1, 3, 6 | 02 |
| human04 | 400 / 500 / 500 | 1, 3, 6 | 04 |
| human05 | 370 / 740 / 500 | 1, 3, 6 | 02 |
| human06 | 340 / 680 / 800 | 1, 3, 7 | 02 |
| human07 | 310 / 620 / 760 | 2, 3, 8 | 02 |
| human08 | 400 / 500 / 500 | 2, 3, 9 | 02 |
| human09 | 600 / 1200 / 1600 | 2, 3, 9 | 02 |
| human10 | 400 / 600 / 600 | 2, 3, 9 | 02 |
| human11 | 600 / 1400 / 1800 | 2, 3, 10 | 02 |
| human12 | 1000 / 2400 / 2400 | 4, 2, 12 | 02 |
| orc01 | 1 / 500 / 500 | 1, 3, 6 | 01 |
| orc02 | 1 / 500 / 500 | 1, 3, 6 | 42 |
| orc03 | 400 / 1600 / 500 | 1, 3, 6 | 02 |
| orc04 | 1 / 500 / 500 | 1, 3, 6 | 02 |
| orc05 | 400 / 900 / 500 | 1, 3, 6 | 02 |
| orc06 | 340 / 680 / 800 | 1, 3, 7 | 12 |
| orc07 | 310 / 620 / 760 | 2, 3, 8 | 02 |
| orc08 | 1 / 500 / 500 | 2, 3, 9 | 06 |
| orc09 | 600 / 1200 / 1600 | 2, 3, 9 | 02 |
| orc10 | 700 / 650 / 850 | 2, 3, 9 | 02 |
| orc11 | 900 / 1400 / 1800 | 2, 3, 10 | 02 |
| orc12 | 1000 / 1800 / 3200 | 4, 2, 12 | 02 |
