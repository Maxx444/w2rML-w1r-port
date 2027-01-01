//! Ends a match on one of the port's maps by Warcraft I's own rules (since 0.6.0). **This changes
//! a rule**, in single player on the port's maps only, and only behind "Warcraft I Rules".
//!
//! The rules are read out of Warcraft I Remastered's program (listed in the plugin's README), and what a
//! level asks for comes from the map data file beside the map (`W1 <level>.w1r`).
//!
//! How it is done: in single player Warcraft II keeps the check of the map's goal as a pointer,
//! runs it every fifty steps of the match, and ends the match by putting its own win or lose step
//! in the pointer's place (seen on 2026-12-29, `mission_log.rs`). At the start of a match the
//! plugin puts its own check there. That one judges by Warcraft I's rules and ends the match the
//! same way, with the game's own steps, so the Victory and Defeat screens are the game's.
//!
//! Whatever is not as expected leaves the game's own check in place: another build of the game,
//! no data file or one for another map, a goal that is not known, a saved game.

use crate::journal::{self, Area};
use crate::mission_log::{GOAL_CHECK_AT, LOSE_STEP, WIN_STEP};
use crate::objectives;
use core::sync::atomic::{AtomicBool, AtomicU8, AtomicUsize, Ordering};
use std::sync::Mutex;
use w1_formats::mapdata::{Control, Goal, MapData};
use w2r_abi::W2rHost;

pub(crate) const TUTORIAL: u8 = 0x01;
pub(crate) const DESTROY: u8 = 0x02;
pub(crate) const RESCUE: u8 = 0x04;
pub(crate) const LEAVE_ONE: u8 = 0x10;
pub(crate) const TWO_PLAYERS: u8 = 0x20;
pub(crate) const REACH_EXIT: u8 = 0x80;

/// The person is player 0 in every level, and Warcraft I looks at players 1 to 3 as the enemy.
const ME: usize = 0;
const PLAYERS: usize = 4;
/// Below this much gold (or lumber) Warcraft I takes a side that has nothing left to be beaten.
const ENOUGH: u32 = 400;

/// What the rules look at, at one moment.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Moment {
    /// Units and buildings of players 0 to 3, unfinished ones counted.
    pub men: [u16; PLAYERS],
    pub buildings: [u16; PLAYERS],
    /// All that follows is the person's own. Units in training and buildings going up.
    pub in_training: u16,
    pub going_up: u16,
    pub workers: u16,
    pub farms: u16,
    /// Finished barracks, churches, towers, halls and castles.
    pub houses: u16,
    pub hall: bool,
    pub gold: u32,
    pub lumber: u32,
    /// Units standing on an exit, and how many of those are the ones to rescue.
    pub at_exit: u16,
    pub rescued: u16,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Verdict {
    Won,
    Lost,
}

/// Whether the plugin knows how to judge a goal; the reason if not.
pub fn judged(goal: Option<Goal>) -> Result<Goal, &'static str> {
    match goal {
        None => Err("the level's goal is not known (a fan level)"),
        Some(g) if g.flags & TWO_PLAYERS != 0 => Err("a map for two players, which has no goal of its own"),
        Some(g) if g.flags & (TUTORIAL | DESTROY | RESCUE | LEAVE_ONE | REACH_EXIT) == 0 => Err("the level names no goal"),
        Some(g) => Ok(g),
    }
}

/// Warcraft I's check, in its order: first whether the person has lost, then whether he has won.
/// The tutorial has a check of its own, which looks at winning first.
pub fn judge(goal: Goal, m: &Moment) -> Option<Verdict> {
    if goal.flags & TUTORIAL != 0 {
        if m.farms >= 6 && m.houses >= 2 && m.hall {
            return Some(Verdict::Won);
        }
        return tutorial_lost(m).then_some(Verdict::Lost);
    }
    if lost(m) {
        return Some(Verdict::Lost);
    }
    let enemies = 1..PLAYERS;
    if goal.flags & LEAVE_ONE != 0 {
        if m.buildings[1] != 1 || enemies.clone().any(|p| m.men[p] != 0) {
            return None;
        }
    } else if goal.flags & DESTROY != 0 && enemies.clone().any(|p| m.men[p] != 0 || m.buildings[p] != 0) {
        return None;
    }
    if goal.flags & RESCUE != 0 {
        if m.rescued < goal.rescue_count {
            return None;
        }
    } else if goal.flags & REACH_EXIT != 0 && m.at_exit == 0 {
        return None;
    }
    Some(Verdict::Won)
}

/// Nothing left, nothing coming, and no way to get anything.
fn lost(m: &Moment) -> bool {
    if m.in_training != 0 || m.going_up != 0 {
        return false;
    }
    if m.men[ME] == 0 {
        return m.houses == 0 || m.gold < ENOUGH;
    }
    m.men[ME] == m.workers && !m.hall && (m.gold < ENOUGH || m.lumber < ENOUGH)
}

fn tutorial_lost(m: &Moment) -> bool {
    if m.in_training != 0 || m.going_up != 0 {
        return false;
    }
    if m.hall {
        return m.workers == 0 && m.gold < ENOUGH;
    }
    m.workers == 0 || m.gold < ENOUGH || m.lumber < ENOUGH
}

// ---------------------------------------------------------------- the game's memory

/// Places in the game's program, counted from where it is loaded, the same in 1.0.2.3110 and
/// 1.0.2.3117. They have no name with the loader. Nothing is read there before `CODE` is found.
const MEN_AT: usize = 0x0051_B38C;
const BUILDINGS_AT: usize = 0x0051_B3AC;
const TRAINING_AT: usize = 0x0051_93F0;
const GOING_UP_AT: usize = 0x0051_9410;
/// The game's switches: 0x100 wins the match and 0x80 loses it (its own cheats).
const SWITCHES_AT: usize = 0x0051_B270;
/// For each unit type, which list of finished ones it is counted in (two bytes a player).
const LISTS_AT: usize = 0x004C_0B80;
/// The check the game chooses for a map that is not one of its own missions.
const CUSTOM_CHECK: usize = 0x000F_4820;

/// The game's own instructions that use those places.
const CODE: [(usize, &[u8], &[usize]); 7] = [
    (0x000F_4686, &[0x66, 0x8B, 0x04, 0x55], &[MEN_AT]),
    (0x000F_46A8, &[0x66, 0x39, 0x04, 0x55], &[BUILDINGS_AT]),
    (0x000F_4704, &[0x66, 0x83, 0x3C, 0x55], &[TRAINING_AT]),
    (0x000F_4713, &[0x66, 0x83, 0x3C, 0x55], &[GOING_UP_AT]),
    (0x000F_4937, &[0xF7, 0x05], &[SWITCHES_AT]),
    (0x000B_5ACA, &[0x8B, 0x0C, 0x85], &[LISTS_AT]),
    (0x000F_4A4E, &[0xB8], &[CUSTOM_CHECK]),
];

/// Warcraft II's types: what the converter makes of Warcraft I's, and what a hall grows into.
const WORKERS: [u8; 2] = [2, 3];
const FARMS: [u8; 2] = [58, 59];
const HALLS: [u8; 6] = [74, 75, 88, 89, 90, 91];
const OTHER_HOUSES: [u8; 6] = [60, 61, 62, 63, 64, 65];

/// A unit's record in the game's list.
const UNIT_BYTES: usize = 0x98;
const UNIT_X: usize = 0x18;
const UNIT_Y: usize = 0x1A;
const UNIT_STATE: usize = 0x1E;
const UNIT_KIND: usize = 0x27;
const UNIT_OWNER: usize = 0x2C;
/// The place's own number, which an empty place has as well.
const NUMBER_BYTES: core::ops::Range<usize> = 0x10..0x14;
/// Any of these in the state: dead, dying or gone.
const GONE: u8 = 7;
const MOST_UNITS: usize = 4096;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Unit {
    /// Its place in the game's list, which it keeps while it lives.
    place: usize,
    at: (u16, u16),
    kind: u8,
    owner: u8,
}

/// The living units in a copy of the game's list. The list has a fixed number of places (600, or
/// 1600 for the larger setting; `UnitCount` is that number), and the game empties them all when
/// it makes the list, so a place that was never used is told by holding nothing.
fn living(list: &[u8]) -> Vec<Unit> {
    let word = |u: &[u8], at: usize| u16::from_le_bytes([u[at], u[at + 1]]);
    list.as_chunks::<UNIT_BYTES>()
        .0
        .iter()
        .enumerate()
        .filter(|(_, u)| u[UNIT_STATE] & GONE == 0 && u.iter().enumerate().any(|(at, b)| *b != 0 && !NUMBER_BYTES.contains(&at)))
        .map(|(place, u)| Unit { place, at: (word(u, UNIT_X), word(u, UNIT_Y)), kind: u[UNIT_KIND], owner: u[UNIT_OWNER] })
        .collect()
}

/// Where the things are that the loader has names for, in this run of the game.
#[derive(Clone, Copy)]
struct Names {
    units: usize,
    unit_count: usize,
    gold: usize,
    lumber: usize,
}

fn number(at: usize) -> Option<u32> {
    Some(u32::from_le_bytes(crate::read_at(at, 4)?.try_into().ok()?))
}

fn word_of(at: usize, player: usize) -> Option<u16> {
    Some(u16::from_le_bytes(crate::read_at(at + player * 2, 2)?.try_into().ok()?))
}

fn units_now(names: &Names) -> Option<Vec<Unit>> {
    let (list, count) = (number(names.units)? as usize, number(names.unit_count)? as usize);
    if list == 0 || count == 0 || count > MOST_UNITS {
        return None;
    }
    crate::read_at(list, count * UNIT_BYTES).map(|bytes| living(&bytes))
}

/// How many finished ones of these types the person has, each of the game's lists taken once.
fn finished(base: usize, kinds: &[u8]) -> Option<u16> {
    let mut lists = Vec::new();
    let mut sum = 0u16;
    for &kind in kinds {
        let list = number(base + LISTS_AT + kind as usize * 4)? as usize;
        if list != 0 && !lists.contains(&list) {
            lists.push(list);
            sum = sum.saturating_add(word_of(list, ME)?);
        }
    }
    Some(sum)
}

/// A unit to rescue, followed from the start of the match by its place in the game's list. Its
/// type alone does not tell it: Garona is one Grunt among others in Warcraft II.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Hero {
    unit: Unit,
    alive: bool,
}

/// Further than this between two looks is not one unit walking, but another in its place.
const MOST_STEPS: u16 = 24;

impl Hero {
    fn follow(&mut self, units: &[Unit]) {
        let near = |a: (u16, u16), b: (u16, u16)| a.0.abs_diff(b.0) <= MOST_STEPS && a.1.abs_diff(b.1) <= MOST_STEPS;
        let was = self.unit;
        let is_it = |u: &&Unit| u.place == was.place && u.kind == was.kind && (u.owner == was.owner || u.owner as usize == ME) && near(u.at, was.at);
        match units.iter().find(is_it) {
            Some(now) if self.alive => self.unit = *now,
            _ => self.alive = false,
        }
    }
}

/// Warcraft I counts Lothar and Garona as the ones to rescue.
const HEROES: [u8; 2] = [15, 18];

fn on_exit(unit: &Unit, exits: &[(u8, u8)]) -> bool {
    exits.iter().any(|e| (e.0 as u16, e.1 as u16) == unit.at)
}

/// The match the plugin judges.
struct Judging {
    base: usize,
    names: Names,
    goal: Goal,
    exits: Vec<(u8, u8)>,
    heroes: Vec<Hero>,
    /// The last moment written down, so that only changes are.
    said: Option<Moment>,
    /// What the Objectives box says (`objectives.rs`).
    lines: u8,
}

impl Judging {
    fn look(&mut self) -> Option<Moment> {
        let base = self.base;
        let mut m = Moment { in_training: word_of(base + TRAINING_AT, ME)?, going_up: word_of(base + GOING_UP_AT, ME)?, ..Moment::default() };
        for p in 0..PLAYERS {
            m.men[p] = word_of(base + MEN_AT, p)?;
            m.buildings[p] = word_of(base + BUILDINGS_AT, p)?;
        }
        m.workers = finished(base, &WORKERS)?;
        m.farms = finished(base, &FARMS)?;
        let halls = finished(base, &HALLS)?;
        m.hall = halls != 0;
        m.houses = finished(base, &OTHER_HOUSES)?.saturating_add(halls);
        m.gold = number(self.names.gold)?;
        m.lumber = number(self.names.lumber)?;
        if self.goal.flags & (RESCUE | REACH_EXIT) != 0 {
            let units = units_now(&self.names)?;
            let count = |n: usize| n.min(u16::MAX as usize) as u16;
            m.at_exit = count(units.iter().filter(|u| u.owner as usize == ME && on_exit(u, &self.exits)).count());
            for h in &mut self.heroes {
                let was = h.alive;
                h.follow(&units);
                if was && !h.alive {
                    say(&format!("the one to rescue is gone; last seen: {:?}", h.unit));
                }
            }
            m.rescued = count(self.heroes.iter().filter(|h| h.alive && h.unit.owner as usize == ME && on_exit(&h.unit, &self.exits)).count());
        }
        Some(m)
    }
}

static JUDGING: Mutex<Option<Judging>> = Mutex::new(None);
/// Whether the plugin's switch is on: turned off in a match, the game's own check judges again.
static WANTED: AtomicBool = AtomicBool::new(false);
/// The game's own check, and where the pointer to it is; 0 while the plugin's is not in.
static OWN_CHECK: AtomicUsize = AtomicUsize::new(0);
static POINTER_AT: AtomicUsize = AtomicUsize::new(0);

/// The Objectives lines of the match the plugin judges; 0 where it judges none.
static LINES: AtomicU8 = AtomicU8::new(0);

/// How the plugin ended the match, until the campaign has counted it: 1 won, 2 lost. What the
/// game's cheats end is not in it.
static OUTCOME: AtomicU8 = AtomicU8::new(0);

/// The match's outcome, once.
pub fn outcome() -> Option<Verdict> {
    match OUTCOME.swap(0, Ordering::AcqRel) {
        1 => Some(Verdict::Won),
        2 => Some(Verdict::Lost),
        _ => None,
    }
}

/// The box says Warcraft I's goal only while that is what decides the match.
fn tell() {
    objectives::show(if WANTED.load(Ordering::Acquire) { LINES.load(Ordering::Acquire) } else { 0 });
}

fn judging() -> std::sync::MutexGuard<'static, Option<Judging>> {
    JUDGING.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
}

fn say(text: &str) {
    journal::match_note(Area::Match, &format!("goals: {text}"));
}

/// The address of the plugin's check, for the log.
pub fn check_at() -> usize {
    check as unsafe extern "C" fn() as usize
}

/// Puts another check in the pointer's place, where the game reads it next.
fn put(at: usize) {
    let pointer = POINTER_AT.load(Ordering::Acquire);
    if pointer != 0 {
        // the place was found by the game's own instructions that write it (`begins`)
        unsafe { (pointer as *mut u32).write_volatile(at as u32) };
    }
}

/// The game's own check, asked in the plugin's place.
fn ask_own() {
    let own = OWN_CHECK.load(Ordering::Acquire);
    if own != 0 {
        // it takes nothing, and what it answers is not looked at where the game calls it
        let own: unsafe extern "C" fn() = unsafe { core::mem::transmute::<usize, unsafe extern "C" fn()>(own) };
        unsafe { own() };
    }
}

/// The check itself. The game calls it every fifty steps of the match, on its own thread, where
/// its own check would be called. Nothing in it can leave by a panic. If it cannot judge any more,
/// the game's own check is put back for the rest of the match: one of the two always judges.
unsafe extern "C" fn check() {
    let wanted = WANTED.load(Ordering::Acquire);
    match std::panic::catch_unwind(|| one_look(wanted)) {
        Ok(Ok(())) => {}
        Ok(Err(why)) => give_back(why),
        Err(_) => give_back("the plugin's check failed"),
    }
    if !wanted {
        ask_own();
    }
}

fn give_back(why: &str) {
    put(OWN_CHECK.load(Ordering::Acquire));
    LINES.store(0, Ordering::Release);
    tell();
    let _ = std::panic::catch_unwind(|| say(&format!("the game's own rules end this match from here on: {why}")));
}

fn one_look(wanted: bool) -> Result<(), &'static str> {
    let mut held = match JUDGING.try_lock() {
        Ok(held) => held,
        Err(std::sync::TryLockError::WouldBlock) => return Ok(()), // the next look is soon
        Err(std::sync::TryLockError::Poisoned(_)) => return Err("an earlier look failed"),
    };
    let j = held.as_mut().ok_or("there is no match to judge")?;
    let switches = number(j.base + SWITCHES_AT).ok_or("the game's switches could not be read")?;
    // looked at with the switch off as well, so that whoever is to be rescued is not lost sight of
    let m = j.look().ok_or("the match could not be read")?;
    let green = objectives::fulfilled(j.lines, j.goal, &m);
    if objectives::done(green) {
        say(&format!("fulfilled now: {}", if green == 0 { "nothing".to_string() } else { objectives::said(green) }));
    }
    if !wanted {
        return Ok(());
    }
    let verdict = match switches {
        s if s & 0x100 != 0 => Some(Verdict::Won),
        s if s & 0x80 != 0 => Some(Verdict::Lost),
        _ => judge(j.goal, &m),
    };
    if let Some(verdict) = verdict {
        put(j.base + if verdict == Verdict::Won { WIN_STEP } else { LOSE_STEP });
        let cheat = switches & 0x180 != 0;
        if !cheat {
            OUTCOME.store(if verdict == Verdict::Won { 1 } else { 2 }, Ordering::Release);
        }
        say(&format!("{} by {}: {m:?}", if verdict == Verdict::Won { "WON" } else { "LOST" }, if cheat { "the game's cheat" } else { "Warcraft I's rules" }));
    } else if j.said.as_ref().is_none_or(|s| s.buildings != m.buildings || s.at_exit != m.at_exit || s.rescued != m.rescued || s.hall != m.hall) {
        say(&format!("{m:?}"));
        j.said = Some(m);
    }
    Ok(())
}

/// The switch "Warcraft I Rules".
pub fn set(wanted: bool) {
    WANTED.store(wanted, Ordering::Release);
    tell();
}

/// The type that stands for this one with the other race. When the game loads a map it turns every
/// unit into its owner's race (two lists in its program, the same in all three builds): an Ogre on
/// a human side comes out a Knight. Its types go in pairs, human even and orc odd.
pub(crate) fn other_race(kind: u8) -> Option<u8> {
    matches!(kind, 0..=19 | 26..=33 | 36..=43 | 58..=91 | 96..=99).then_some(kind ^ 1)
}

/// Whether this is the unit the data file names, at the start of a match.
fn is_placed(u: &Unit, p: &w1_formats::mapdata::Placed) -> bool {
    (u.kind == p.w2_kind || Some(u.kind) == other_race(p.w2_kind)) && u.owner == p.slot && u.at == (p.at.0 as u16, p.at.1 as u16)
}

/// The first few of the units that are not where the data file has them, for the log.
fn missing(data: &MapData, units: &[Unit]) -> String {
    let gone: Vec<String> = data.units.iter().filter(|p| !p.doubtful && !units.iter().any(|u| is_placed(u, p))).map(|p| format!("type {} of player {} at {},{}", p.w2_kind, p.slot, p.at.0, p.at.1)).collect();
    match gone.len() {
        0 => String::new(),
        n => format!(" (not there: {}{})", gone[..n.min(5)].join("; "), if n > 5 { "; ..." } else { "" }),
    }
}

/// The units the data file names that stand where it says, out of how many. In a match that has
/// just begun that is nearly all of them; in a saved game few are left in their places.
fn in_place(data: &MapData, units: &[Unit]) -> (usize, usize) {
    let listed = data.units.iter().filter(|u| !u.doubtful);
    let stands = |p: &&w1_formats::mapdata::Placed| units.iter().any(|u| is_placed(u, p));
    (listed.clone().filter(stands).count(), listed.count())
}

fn heroes(data: &MapData, units: &[Unit]) -> Vec<Hero> {
    let named = data.units.iter().filter(|u| HEROES.contains(&u.w1_kind));
    named
        .filter_map(|p| units.iter().find(|u| is_placed(u, p)))
        .map(|unit| Hero { unit: *unit, alive: true })
        .collect()
}

/// What stands in the way of judging this match, or everything that is needed for it.
fn prepare(h: &W2rHost, map: &str) -> Result<(Judging, String), String> {
    let base = crate::game_base();
    if !crate::mission_log::goal_places_known(base, crate::read_at) || !crate::mission_log::code_is_there(&CODE, base, crate::read_at) {
        return Err("this build of the game is not one whose check is known".to_string());
    }
    let pointer = base + GOAL_CHECK_AT;
    match number(pointer).map(|at| at as usize) {
        Some(at) if at == base + CUSTOM_CHECK => {}
        Some(at) => return Err(format!("the game judges by a check that is not the usual one ({:#X})", at.wrapping_sub(base))),
        None => return Err("the game's check could not be read".to_string()),
    }
    if !map.is_ascii() || map.contains('?') {
        return Err("the map's path has letters the plugin cannot follow".to_string());
    }
    let path = std::path::Path::new(map);
    let text = std::fs::read_to_string(path.with_extension(w1_formats::mapdata::EXTENSION)).map_err(|_| "there is no map data file (.w1r) beside the map".to_string())?;
    let pud = std::fs::read(path).map_err(|_| "the map file could not be read".to_string())?;
    let data = MapData::parse_for(&text, &pud).map_err(|e| e.to_string())?;
    let goal = judged(data.goal)?;
    if !data.sides.iter().any(|s| s.slot as usize == ME && s.control == Control::Person) || crate::read(h, crate::mission_log::LOCAL, 1).ok().map(|b| b[0] as usize) != Some(ME) {
        return Err("the person is not player 0 in this match".to_string());
    }
    let place = |name: &str| crate::address(h, name).ok_or_else(|| format!("the loader does not give {name}"));
    let names = Names { units: place("UnitArrayPtr")?, unit_count: place("UnitCount")?, gold: place("PlayerGold")?, lumber: place("PlayerLumber")? };
    let units = units_now(&names).ok_or("the game's units could not be read")?;
    let (there, listed) = in_place(&data, &units);
    let seen = format!("{there} of {listed} units stand where the level has them{}", missing(&data, &units));
    if there * 4 < listed * 3 {
        return Err(format!("{seen}, so this is a saved game or not this map"));
    }
    let heroes = heroes(&data, &units);
    if goal.flags & RESCUE != 0 && heroes.len() < goal.rescue_count as usize {
        return Err(format!("{seen}, but not the one to rescue"));
    }
    let line = format!("this match is judged by Warcraft I's rules: goal {:02x}, {} to rescue, {} exit cells; {seen}", goal.flags, goal.rescue_count, data.exits.len());
    let rescued: Vec<u8> = data.units.iter().map(|u| u.w1_kind).filter(|k| HEROES.contains(k)).collect();
    let lines = objectives::lines(goal, &rescued);
    let line = format!("{line}; the Objectives box: {}", objectives::said(lines));
    Ok((Judging { base, names, goal, exits: data.exits, heroes, said: None, lines }, line))
}

/// A match begins. `act`: the switch is on, the map is one of the port's, and it is single player.
/// The answer is for the log: whether the plugin judges the match, or why not.
pub fn match_begins(h: &W2rHost, act: bool, map: Option<&str>) -> Option<String> {
    match_ends();
    let map = map.filter(|_| act)?;
    let line = match prepare(h, map) {
        Err(why) => format!("the game's own rules end this match: {why}"),
        Ok((ready, line)) => {
            let base = ready.base;
            LINES.store(ready.lines, Ordering::Release);
            objectives::done(0);
            *judging() = Some(ready);
            OWN_CHECK.store(base + CUSTOM_CHECK, Ordering::Release);
            POINTER_AT.store(base + GOAL_CHECK_AT, Ordering::Release);
            put(check_at());
            tell();
            line
        }
    };
    say(&line);
    Some(line)
}

/// Whether the plugin judges the match that is being played.
pub fn judges() -> bool {
    POINTER_AT.load(Ordering::Acquire) != 0
}

/// The match is over, or the plugin goes: the game's own check is put back if the plugin's is in.
pub fn match_ends() {
    let pointer = POINTER_AT.load(Ordering::Acquire);
    if pointer != 0 && number(pointer).map(|at| at as usize) == Some(check_at()) {
        put(OWN_CHECK.load(Ordering::Acquire));
    }
    POINTER_AT.store(0, Ordering::Release);
    LINES.store(0, Ordering::Release);
    tell();
    *judging() = None;
}

#[cfg(test)]
mod tests {
    use super::*;

    fn goal(flags: u8, rescue_count: u16) -> Goal {
        Goal { flags, rescue_count }
    }

    /// A side that is doing well against one enemy.
    fn fine() -> Moment {
        Moment { men: [8, 5, 0, 0], buildings: [4, 3, 0, 0], workers: 3, farms: 2, houses: 2, hall: true, gold: 1000, lumber: 1000, ..Moment::default() }
    }

    #[test]
    fn destroy_the_enemy_asks_for_every_unit_and_building_of_all_three() {
        for flags in [0x02, 0x42] {
            assert_eq!(judge(goal(flags, 0), &fine()), None);
            assert_eq!(judge(goal(flags, 0), &Moment { men: [8, 0, 0, 0], ..fine() }), None);
            assert_eq!(judge(goal(flags, 0), &Moment { buildings: [4, 0, 0, 0], ..fine() }), None);
            assert_eq!(judge(goal(flags, 0), &Moment { men: [8, 0, 0, 1], buildings: [4, 0, 0, 0], ..fine() }), None);
            assert_eq!(judge(goal(flags, 0), &Moment { men: [8, 0, 0, 0], buildings: [4, 0, 0, 0], ..fine() }), Some(Verdict::Won));
        }
    }

    #[test]
    fn leave_one_building_is_won_with_exactly_one() {
        let left = |buildings| Moment { men: [8, 0, 0, 0], buildings: [4, buildings, 0, 0], ..fine() };
        assert_eq!(judge(goal(0x12, 0), &left(2)), None);
        assert_eq!(judge(goal(0x12, 0), &left(1)), Some(Verdict::Won));
        // the last one razed as well: Warcraft I does not call that won
        assert_eq!(judge(goal(0x12, 0), &left(0)), None);
        assert_eq!(judge(goal(0x12, 0), &Moment { men: [8, 1, 0, 0], ..left(1) }), None);
    }

    #[test]
    fn a_rescue_is_won_at_the_exit_and_with_the_enemy_gone_where_the_level_asks_it() {
        // someone else at the exit does not do; the enemy may live on in Human 4
        assert_eq!(judge(goal(0x04, 1), &Moment { at_exit: 3, ..fine() }), None);
        assert_eq!(judge(goal(0x04, 1), &Moment { at_exit: 1, rescued: 1, ..fine() }), Some(Verdict::Won));
        // in Orc 8 both are asked for
        assert_eq!(judge(goal(0x06, 1), &Moment { at_exit: 1, rescued: 1, ..fine() }), None);
        let clear = Moment { men: [8, 0, 0, 0], buildings: [0; 4], ..fine() };
        assert_eq!(judge(goal(0x06, 1), &clear), None);
        assert_eq!(judge(goal(0x06, 1), &Moment { at_exit: 1, rescued: 1, ..clear }), Some(Verdict::Won));
    }

    #[test]
    fn a_dungeon_is_won_by_anyone_at_the_exit() {
        assert_eq!(judge(goal(0x80, 0), &fine()), None);
        assert_eq!(judge(goal(0x80, 0), &Moment { at_exit: 1, ..fine() }), Some(Verdict::Won));
    }

    #[test]
    fn a_side_is_beaten_when_it_has_nothing_and_can_get_nothing() {
        let g = goal(0x02, 0);
        let no_men = Moment { men: [0, 5, 0, 0], workers: 0, ..fine() };
        assert_eq!(judge(g, &no_men), None, "a hall and gold: he can train");
        assert_eq!(judge(g, &Moment { gold: 399, ..no_men.clone() }), Some(Verdict::Lost));
        assert_eq!(judge(g, &Moment { gold: 399, in_training: 1, ..no_men.clone() }), None);
        assert_eq!(judge(g, &Moment { gold: 399, going_up: 1, ..no_men.clone() }), None);
        assert_eq!(judge(g, &Moment { houses: 0, hall: false, ..no_men }), Some(Verdict::Lost));
        // only workers left, and no hall
        let workers = Moment { men: [3, 5, 0, 0], hall: false, houses: 0, ..fine() };
        assert_eq!(judge(g, &workers), None, "he can build one");
        assert_eq!(judge(g, &Moment { lumber: 399, ..workers.clone() }), Some(Verdict::Lost));
        assert_eq!(judge(g, &Moment { lumber: 399, men: [4, 5, 0, 0], ..workers }), None, "one of the four can fight");
    }

    #[test]
    fn the_tutorial_is_won_by_building() {
        let g = goal(0x01, 0);
        assert_eq!(judge(g, &fine()), None);
        assert_eq!(judge(g, &Moment { farms: 6, ..fine() }), Some(Verdict::Won), "the enemy does not matter");
        assert_eq!(judge(g, &Moment { farms: 6, houses: 1, ..fine() }), None, "the hall alone is not enough");
        assert_eq!(judge(g, &Moment { workers: 0, gold: 399, ..fine() }), Some(Verdict::Lost));
        assert_eq!(judge(g, &Moment { workers: 0, ..fine() }), None);
        assert_eq!(judge(g, &Moment { hall: false, workers: 0, ..fine() }), Some(Verdict::Lost));
        assert_eq!(judge(g, &Moment { hall: false, ..fine() }), None);
    }

    #[test]
    fn only_known_goals_are_judged() {
        assert!(judged(None).is_err());
        assert!(judged(Some(goal(0x20, 0))).is_err());
        assert!(judged(Some(goal(0x40, 0))).is_err());
        for flags in [0x01, 0x02, 0x42, 0x04, 0x06, 0x12, 0x80] {
            assert!(judged(Some(goal(flags, 0))).is_ok());
        }
    }

    #[test]
    fn a_hero_is_followed_and_never_taken_for_another() {
        let start = Unit { place: 7, at: (53, 8), kind: 1, owner: 2 };
        let mut hero = Hero { unit: start, alive: true };
        let other = Unit { place: 8, at: (1, 1), kind: 1, owner: 0 };
        // he is freed and walks
        let freed = Unit { at: (50, 9), owner: 0, ..start };
        hero.follow(&[other, freed]);
        assert_eq!(hero, Hero { unit: freed, alive: true });
        // he dies, and a new Grunt gets his place in the list, far away or later
        let mut taken = hero;
        taken.follow(&[Unit { at: (5, 60), ..freed }]);
        assert!(!taken.alive);
        hero.follow(&[other]);
        assert!(!hero.alive);
        hero.follow(&[freed]);
        assert!(!hero.alive, "the dead stay dead");
    }

    #[test]
    fn a_unit_turned_into_its_owners_race_is_still_the_one() {
        let ogre = w1_formats::mapdata::Placed { index: 16, slot: 1, w1_kind: 19, w2_kind: 7, at: (18, 3), w1_at: (18, 3), keep: true, doubtful: false };
        let knight = Unit { place: 3, at: (18, 3), kind: 6, owner: 1 };
        assert!(is_placed(&knight, &ogre));
        assert!(is_placed(&Unit { kind: 7, ..knight }, &ogre));
        assert!(!is_placed(&Unit { kind: 8, ..knight }, &ogre));
        assert!(!is_placed(&Unit { owner: 0, ..knight }, &ogre));
        assert!(!is_placed(&Unit { at: (18, 4), ..knight }, &ogre));
        // a Critter, a Skeleton and a mine are of no race
        assert_eq!([57, 55, 92].map(other_race), [None; 3]);
    }

    #[test]
    fn the_games_list_is_read_without_the_dead() {
        let mut list = vec![0u8; UNIT_BYTES * 4 + 5];
        for (place, state) in [(0, 0x80), (1, 0x81), (2, 0)] {
            let u = &mut list[place * UNIT_BYTES..][..UNIT_BYTES];
            (u[UNIT_X], u[UNIT_Y], u[UNIT_STATE], u[UNIT_KIND], u[UNIT_OWNER]) = (10 + place as u8, 20, state, 58, 1);
        }
        // a place never used holds its own number and nothing else
        list[3 * UNIT_BYTES + 0x10..][..4].copy_from_slice(&0x8000_0003u32.to_le_bytes());
        let units = living(&list);
        assert_eq!(units.iter().map(|u| u.place).collect::<Vec<_>>(), [0, 2]);
        assert_eq!(units[1], Unit { place: 2, at: (12, 20), kind: 58, owner: 1 });
    }

    /// Every map the converter made, by its real data file: which are judged, and that a level with
    /// somebody to rescue names enough of them, and one with an exit has exits.
    /// `W1R_MAPS=<folder> cargo test -p w1r-plugin -- --ignored real_maps`
    #[test]
    #[ignore = "needs the converted maps, which are not in the repository"]
    fn the_real_maps_can_be_judged() {
        let folder = std::env::var("W1R_MAPS").expect("W1R_MAPS names the folder");
        let mut kinds = std::collections::BTreeMap::new();
        for entry in std::fs::read_dir(folder).unwrap() {
            let path = entry.unwrap().path();
            if path.extension().is_none_or(|e| e != "pud") {
                continue;
            }
            let text = std::fs::read_to_string(path.with_extension(w1_formats::mapdata::EXTENSION)).unwrap();
            let data = MapData::parse_for(&text, &std::fs::read(&path).unwrap()).unwrap();
            let kind = match judged(data.goal) {
                Err(why) => why.to_string(),
                Ok(goal) => {
                    // as the match begins: the units the map itself holds, start locations left out
                    let pud = w1_formats::pud::Pud::parse(&std::fs::read(&path).unwrap()).unwrap();
                    let word = |u: &[u8], at: usize| u16::from_le_bytes([u[at], u[at + 1]]);
                    let units: Vec<Unit> = pud.get(b"UNIT").unwrap().as_chunks::<8>().0.iter().enumerate()
                        .filter(|(_, u)| !matches!(u[4], 94 | 95))
                        // each turned into its owner's race, as the game does it
                        .map(|(place, u)| {
                            let orc = pud.get(b"SIDE").unwrap()[u[5] as usize] == 1;
                            let kind = other_race(u[4]).filter(|_| (u[4] % 2 == 1) != orc).unwrap_or(u[4]);
                            Unit { place, at: (word(u, 0), word(u, 2)), kind, owner: u[5] }
                        })
                        .collect();
                    let (there, listed) = in_place(&data, &units);
                    assert!(there == listed && listed > 0 && listed * 4 >= units.len() * 3, "{path:?}: {there} of {listed}, the map holds {}", units.len());
                    assert!(goal.flags & (RESCUE | REACH_EXIT) == 0 || !data.exits.is_empty(), "{path:?}");
                    assert!(goal.flags & RESCUE == 0 || heroes(&data, &units).len() >= goal.rescue_count as usize && goal.rescue_count > 0, "{path:?}");
                    assert!(data.sides.iter().any(|s| s.slot == 0 && s.control == Control::Person), "{path:?}");
                    format!("goal {:02x}", goal.flags)
                }
            };
            *kinds.entry(kind).or_insert(0) += 1;
        }
        println!("{kinds:?}");
    }

    /// The pointer goes in and comes out, and the check leaves it alone where it cannot look.
    #[cfg(target_arch = "x86")]
    #[test]
    fn the_games_own_check_is_put_back() {
        static ASKED: AtomicUsize = AtomicUsize::new(0);
        unsafe extern "C" fn own() {
            ASKED.fetch_add(1, Ordering::Relaxed);
        }
        let own_at = own as unsafe extern "C" fn() as usize;
        let mut pointer = own_at as u32;
        POINTER_AT.store(&raw mut pointer as usize, Ordering::Release);
        OWN_CHECK.store(own_at, Ordering::Release);
        put(check_at());
        let now = || unsafe { (&raw const pointer).read_volatile() } as usize;
        assert_eq!(now(), check_at());
        // switched off: the game's own is asked
        set(false);
        unsafe { check() };
        put(check_at());
        assert_eq!(ASKED.load(Ordering::Relaxed), 1);
        set(true);
        unsafe { check() };
        assert_eq!((ASKED.load(Ordering::Relaxed), now()), (1, own_at), "it cannot judge, so the game's own is back");
        put(check_at());
        match_ends();
        assert_eq!(now(), own_at);
        // a step the game or the plugin has put there is left
        pointer = 5;
        POINTER_AT.store(&raw mut pointer as usize, Ordering::Release);
        match_ends();
        assert_eq!(unsafe { (&raw const pointer).read_volatile() }, 5);
        set(false);
    }
}
