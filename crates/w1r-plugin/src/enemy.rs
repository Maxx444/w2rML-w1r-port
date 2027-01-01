//! Warcraft I's computer player in the game (since 0.17.0). **This changes how the computer plays**, in
//! single player on the port's maps only, behind "Warcraft I Rules" and a box of its own on the card.
//!
//! What its sides decide is in `mind.rs`; this module tells it what stands on the map and gives its
//! orders to the game, with the routines the game's own computer gives its orders with. The sides
//! stay computer sides to the game. Its own computer is kept quiet for them by a few of its own
//! fields, written anew before each step: none of its groups, training, buildings or repairs. Its workers
//! still bring in gold and lumber by themselves.
//!
//! Which sides are taken is one set (`OWNED`), decided afresh whenever a map begins to load and empty
//! otherwise. While it is empty all three hooks pass everything on untouched, so that Warcraft II's own
//! maps are played as ever. Whatever is not as expected leaves the sides to the game's computer.

use crate::goals::{other_race, TWO_PLAYERS};
use crate::journal::{self, Area};
use crate::mind::{self, Cell, Mind, Order, Seen, Start, World};
use crate::reads;
use core::ffi::c_void;
use core::sync::atomic::{AtomicBool, AtomicPtr, AtomicU16, AtomicUsize, Ordering};
use std::collections::BTreeMap;
use std::sync::{Mutex, MutexGuard, TryLockError};
use w1_formats::mapdata::{Control, MapData};
use w1_formats::pud::stand_in;
use w2r_abi::*;

/// Warcraft II runs this many steps for one look of Warcraft I's computer (`mind::TICKS`): a man
/// there takes three times as many ticks for a cell.
const STEPS: u32 = mind::TICKS / 3;
/// An order the game does not take yet, from a worker in a mine, is tried again for so many steps.
const TRY_FOR: u32 = 3000;
/// A worker who went over to the other goods by himself is sent back at most once in so many steps.
const TURN_BACK: u32 = 300;
/// So many steps after a building was lost the game's computer may have sent the workers off.
const STAND: u32 = 3;
/// What repairs may cost a side in the step in which the game gives a price back.
const COINS: i64 = 10;
/// How often the log gets a line on how things stand.
const LINE_EVERY: u32 = 1500;

/// Warcraft II's orders, as the game numbers them.
const STOP: u8 = 2;
const MOVE: u8 = 3;
const ATTACK_MOVE: u8 = 4;
const INSIDE: u8 = 0x16;
const HARVEST: u8 = 0x17;
const REPAIR: u8 = 0x1B;
const BUILD: u8 = 0x1C;
const NONE: u8 = 0x3C;
/// With one of these as a unit's order the game takes no other.
const DEAF: [u8; 8] = [0, 1, INSIDE, 0x19, 0x1A, 0x24, 0x25, 0x39];

const FIRST_BUILDING: u8 = 58;
const GOLD_MINE: u8 = 92;
const W1_MINE: u8 = 50;

/// A living unit as the game has it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Man {
    /// Where its record is.
    record: usize,
    /// The game's number for it, no other's in the match.
    id: u32,
    at: (i16, i16),
    kind: u8,
    owner: u8,
    hp: u16,
    /// Trains, builds on or researches.
    busy: bool,
    /// A finished building.
    whole: bool,
    /// In a mine, a hall or a building.
    hidden: bool,
    order: u8,
    next: u8,
    /// A worker's: has something on him; digs (or else cuts).
    laden: bool,
    digs: bool,
    /// A mine's.
    gold: u16,
}

impl Man {
    fn building(&self) -> bool {
        (FIRST_BUILDING..GOLD_MINE).contains(&self.kind)
    }
    fn worker(&self) -> bool {
        matches!(self.kind, 2 | 3)
    }
    fn has(&self, order: u8) -> bool {
        self.order == order || self.next == order
    }
    fn stands(&self) -> bool {
        self.order == STOP && self.next == NONE
    }
    fn hears(&self) -> bool {
        !DEAF.contains(&self.order)
    }
    fn cell(&self) -> Cell {
        (self.at.0 as i32, self.at.1 as i32)
    }
}

/// What the module needs of the game. The tests have one of their own.
trait Game {
    /// All living units.
    fn men(&self) -> Vec<Man>;
    /// The unit in this record, if it is still that one and lives.
    fn again(&self, man: &Man) -> Option<Man>;
    /// Whether a computer runs this player.
    fn computer(&self, player: u8) -> bool;
    fn purse(&self, player: u8) -> (u32, u32);
    fn give(&self, player: u8, goods: (u32, u32));
    /// Whether the player has food for one more.
    fn food(&self, player: u8) -> bool;
    fn full(&self, kind: u8) -> u16;
    fn price(&self, kind: u8) -> (u32, u32);
    /// Keeps the game's own computer quiet for this player until the next step.
    fn hush(&self, player: u8);
    fn hush_man(&self, man: &Man);
    /// Hands the player back to the game's own computer.
    fn release(&self, player: u8);
    /// Gives an order; whether the game took it.
    fn order(&self, man: &Man, order: u8, at: (i16, i16), target: Option<&Man>) -> bool;
    fn train(&self, building: &Man, kind: u8) -> bool;
    /// Whether the building could stand there.
    fn site(&self, worker: &Man, kind: u8, at: (i16, i16)) -> bool;
    /// Sends a worker to build, and pays.
    fn build(&self, worker: &Man, kind: u8, at: (i16, i16)) -> Result<(), &'static str>;
    fn tree(&self, worker: &Man) -> Option<(i16, i16)>;
}

/// Warcraft I's type for one of Warcraft II's that came up in the match. Who stands on the map at the
/// start is known by the map's data file instead, which also tells Garona from a Grunt.
fn first_kind(w2_kind: u8) -> Option<u8> {
    Some(match w2_kind {
        0..=13 => w2_kind,
        16 | 17 => 25,
        24 => 14,
        50 => 15,
        55 => 26,
        56 => 28,
        57 => 21,
        58..=65 => w2_kind - 58 + 32,
        66 | 67 => w2_kind - 66 + 44,
        74 | 75 => w2_kind - 74 + 40,
        76 | 77 => w2_kind - 76 + 42,
        82 | 83 => w2_kind - 82 + 46,
        // what a hall grows into is still a hall; the last step is Warcraft I's castle
        88 | 89 => w2_kind - 88 + 40,
        90 | 91 => w2_kind - 90 + 48,
        GOLD_MINE => W1_MINE,
        _ => return None,
    })
}

fn second_kind(w1_kind: u8) -> Option<u8> {
    stand_in(w1_kind).map(|(kind, _, _)| kind)
}

/// Warcraft II's type for it, of the same race as the building or worker it comes from: the game turns
/// whatever a map holds into its owner's race.
fn second_kind_of(w1_kind: u8, like: &Man) -> Option<u8> {
    second_kind(w1_kind).map(|kind| other_race(kind).filter(|_| (kind ^ like.kind) & 1 != 0).unwrap_or(kind))
}

fn cell16(at: Cell) -> (i16, i16) {
    (at.0 as i16, at.1 as i16)
}

fn apart(a: Cell, b: Cell) -> i32 {
    (a.0 - b.0).abs().max((a.1 - b.1).abs())
}

/// An order that waits until the unit can be told.
#[derive(Clone, Copy, Debug)]
struct Ask {
    order: Order,
    until: u32,
}

/// A building that was paid for and is not begun.
#[derive(Clone, Copy, Debug)]
struct Paid {
    worker: Man,
    price: (u32, u32),
    kind: u8,
    at: (i16, i16),
    /// He had left the order at the last step, and whether the game had given the money back by then.
    left: Option<bool>,
}

/// What a worker was sent to fetch.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Errand {
    /// The mine, or the trees.
    mine: Option<u32>,
    since: u32,
}

#[derive(Default, Debug)]
struct Counts {
    trained: u32,
    refused: u32,
    builds: u32,
    builds_failed: u32,
    repairs: u32,
    sent: u32,
    turned_back: u32,
    stopped: u32,
    money_back: u32,
}

/// The computer sides of one match.
struct Ruler {
    mind: Mind,
    slots: Vec<u8>,
    /// Warcraft I's type of each who stood there at the start, by the game's number.
    kinds: BTreeMap<u32, u8>,
    steps: u32,
    asks: BTreeMap<u32, Ask>,
    errands: BTreeMap<u32, Errand>,
    paid: Vec<Paid>,
    /// Each side's money before the game's step, and its number of buildings and how long its workers
    /// are looked after since one was lost.
    purses: BTreeMap<u8, (u32, u32)>,
    houses: BTreeMap<u8, (usize, u32)>,
    /// Which building refused which type: said once.
    refusals: Vec<(u32, u8)>,
    counts: Counts,
    said: Vec<String>,
}

/// The sides of a level that Warcraft I's computer runs.
fn computer_sides(data: &MapData) -> Vec<u8> {
    data.sides.iter().filter(|s| s.control == Control::Computer && s.slot < 8).map(|s| s.slot).collect()
}

/// Whether Warcraft I's computer can play this level; why not otherwise. It only keeps what the level gives
/// it and never begins a town, so on a map for two people, where each has a worker, it would do nothing.
fn playable(data: &MapData) -> Result<(), &'static str> {
    if data.goal.is_some_and(|g| g.flags & TWO_PLAYERS != 0) {
        return Err("a map for two people, where each side begins with next to nothing: Warcraft I's computer never begins a town");
    }
    if data.plan.is_none() {
        return Err("the map's data file has no table for the computer: it was made by an older version of the converter, or the level's is not known");
    }
    Ok(())
}

/// Warcraft I's type of one who stands where the level has him. Where the player chose another race for the
/// side, the game has turned him into that race's.
fn kind_of(m: &Man, p: &w1_formats::mapdata::Placed) -> u8 {
    if m.kind != p.w2_kind && matches!(p.w1_kind, 0..=13 | 32..=49) { p.w1_kind ^ 1 } else { p.w1_kind }
}

fn prices(game: &dyn Game) -> [(u32, u32); 52] {
    std::array::from_fn(|kind| second_kind(kind as u8).filter(|k| *k < GOLD_MINE).map_or((0, 0), |k| game.price(k)))
}

fn is_placed(m: &Man, p: &w1_formats::mapdata::Placed) -> bool {
    (m.kind == p.w2_kind || Some(m.kind) == other_race(p.w2_kind)) && m.owner == p.slot && m.at == (p.at.0 as i16, p.at.1 as i16)
}

/// The units in Warcraft I's types. `free`: whether nothing keeps a man from being told something new.
fn seen(game: &dyn Game, men: &[Man], kinds: &BTreeMap<u32, u8>, free: impl Fn(&Man) -> bool) -> Vec<Seen> {
    let one = |m: &Man| {
        let kind = kinds.get(&m.id).copied().or_else(|| first_kind(m.kind))?;
        if m.kind == GOLD_MINE && m.gold == 0 {
            return None;
        }
        let idle = if m.building() { m.whole && !m.busy } else { free(m) };
        Some(Seen { id: m.id, kind, slot: m.owner, at: m.cell(), hp: m.hp as u32, full: game.full(m.kind) as u32, idle, raw: m.building() && !m.whole })
    };
    men.iter().filter_map(one).collect()
}

impl Ruler {
    /// Takes the sides, or says why not.
    fn new(game: &dyn Game, data: MapData, saved: bool) -> Result<(Ruler, String), String> {
        playable(&data)?;
        let plan = data.plan.ok_or("the map's data file has no table for the computer")?;
        let person = data.sides.iter().find(|s| s.control == Control::Person).map(|s| s.slot).ok_or("the level has no person")?;
        let slots: Vec<u8> = computer_sides(&data).into_iter().filter(|p| game.computer(*p)).collect();
        if slots.is_empty() {
            return Err("no computer plays one of the level's sides".to_string());
        }
        let men = game.men();
        let sure = || data.units.iter().filter(|p| !p.doubtful);
        let (there, listed) = (sure().filter(|p| men.iter().any(|m| is_placed(m, p))).count(), sure().count());
        if !saved && there * 4 < listed * 3 {
            return Err(format!("only {there} of {listed} units stand where the level has them"));
        }
        // a saved game is told by its mines, which never move: each that is left is one of the level's
        if saved && (!men.iter().any(|m| m.kind == GOLD_MINE) || men.iter().any(|m| m.kind == GOLD_MINE && !data.units.iter().any(|p| is_placed(m, p)))) {
            return Err("the saved game is not of this map".to_string());
        }
        let mut kinds = BTreeMap::new();
        let mut lost = Vec::new();
        if saved {
            let mut free: Vec<&Man> = men.iter().filter(|m| slots.contains(&m.owner) && !m.worker()).collect();
            for p in data.units.iter().filter(|p| p.keep && slots.contains(&p.slot)) {
                let post = (p.at.0 as i32, p.at.1 as i32);
                let fits = |m: &&Man| m.owner == p.slot && (m.kind == p.w2_kind || Some(m.kind) == other_race(p.w2_kind)) && (!m.building() || apart(m.cell(), post) <= 1);
                match free.iter().enumerate().filter(|(_, m)| fits(m)).min_by_key(|(_, m)| apart(m.cell(), post)).map(|(i, _)| i) {
                    Some(i) => {
                        let m = free.remove(i);
                        kinds.insert(m.id, kind_of(m, p));
                    }
                    None => lost.push((p.slot, p.w1_kind, post)),
                }
            }
        } else {
            for p in &data.units {
                if let Some(m) = men.iter().find(|m| is_placed(m, p)) {
                    kinds.insert(m.id, kind_of(m, p));
                }
            }
        }
        let line = format!(
            "Warcraft I's computer plays for {slots:?} against player {person}{}: {there} of {listed} units in their places, {} routes, allowed {:x}, pauses of the barracks {} and {}",
            if saved { format!(", taken up from a saved game with {} things lost; its groups begin small again", lost.len()) } else { String::new() },
            data.routes.len(),
            plan.allowed,
            plan.pauses[0],
            plan.pauses[1],
        );
        // only the first computer side's sizes are used, for all of them
        let group = data.attacks.iter().find(|(slot, _)| *slot == 1).or(data.attacks.first()).map_or((1, 1, 0), |(_, a)| (a.first, a.largest, a.growth));
        // in a saved game whoever has no post of the level's is taken for a new man, who draws his duty
        let posted: Vec<Seen> = seen(game, &men, &kinds, |_| true).into_iter().filter(|u| !saved || kinds.contains_key(&u.id) || matches!(u.kind, 2 | 3)).collect();
        let mind = Mind::new(Start {
            slots: slots.clone(),
            person,
            plan,
            routes: data.routes,
            flags: data.goal.map_or(0, |g| g.flags),
            group,
            prices: prices(game),
            seed: men.iter().fold(0x1994, |sum: u32, m| sum.rotate_left(5) ^ m.id),
            units: &posted,
            lost,
        });
        let ruler = Ruler {
            mind,
            slots,
            kinds,
            steps: 0,
            asks: BTreeMap::new(),
            errands: BTreeMap::new(),
            paid: Vec::new(),
            purses: BTreeMap::new(),
            houses: BTreeMap::new(),
            refusals: Vec::new(),
            counts: Counts::default(),
            said: Vec::new(),
        };
        Ok((ruler, line))
    }

    /// Before the game's step. With `still` the sides are held and told nothing.
    fn before(&mut self, game: &dyn Game, still: bool) {
        self.steps += 1;
        let men = game.men();
        self.slots.iter().for_each(|p| game.hush(*p));
        men.iter().filter(|m| self.slots.contains(&m.owner)).for_each(|m| game.hush_man(m));
        if still {
            return;
        }
        self.last_stand(game, &men);
        if self.steps.is_multiple_of(STEPS) {
            self.look(game, &men);
            self.fetch_what_he_should(&men);
        }
        self.give(game, &men);
        self.purses = self.slots.iter().map(|p| (*p, game.purse(*p))).collect();
        if self.steps.is_multiple_of(LINE_EVERY) {
            let c = &self.counts;
            self.said.push(format!("step {}: {}; {c:?}, {} orders wait", self.steps, self.mind.line(), self.asks.len()));
        }
    }

    /// When a side loses a building and has few left, the game's computer sends the workers at the person.
    /// Nothing here ever gives a worker a plain walk, so one who has it then is told to stop.
    fn last_stand(&mut self, game: &dyn Game, men: &[Man]) {
        for p in &self.slots {
            let now = men.iter().filter(|m| m.owner == *p && m.building()).count();
            let (was, left) = self.houses.get(p).copied().unwrap_or((now, 0));
            let left = if now < was { STAND } else { left };
            self.houses.insert(*p, (now, left.saturating_sub(1)));
            if left != 0 {
                for m in men.iter().filter(|m| m.owner == *p && m.worker() && m.has(MOVE) && m.hears()) {
                    self.counts.stopped += 1;
                    game.order(m, STOP, m.at, None);
                    self.errands.remove(&m.id);
                }
            }
        }
    }

    fn look(&mut self, game: &dyn Game, men: &[Man]) {
        // a worker the game put to work itself is free to be told what he is to fetch
        let works_unasked = |m: &Man| m.worker() && m.has(HARVEST) && !m.laden && !self.errands.contains_key(&m.id);
        let units = seen(game, men, &self.kinds, |m| !self.asks.contains_key(&m.id) && (m.stands() || works_unasked(m)));
        let slots = self.slots.clone();
        let of = |p: usize| slots.contains(&(p as u8)).then_some(p as u8);
        // the ground is judged for a worker, whose own cell does not count
        let clear = |kind: u8, at: Cell| {
            let worker = men.iter().filter(|m| slots.contains(&m.owner) && m.worker()).min_by_key(|m| (m.hidden, m.kind & 1 != kind & 1));
            worker.is_some_and(|worker| second_kind_of(kind, worker).is_some_and(|kind| game.site(worker, kind, cell16(at))))
        };
        let world = World {
            units: &units,
            gold: std::array::from_fn(|p| of(p).map_or(0, |p| game.purse(p).0)),
            lumber: std::array::from_fn(|p| of(p).map_or(0, |p| game.purse(p).1)),
            food: std::array::from_fn(|p| of(p).is_some_and(|p| game.food(p))),
            clear: &clear,
        };
        let orders = self.mind.look(&world);
        self.said.append(&mut self.mind.said);
        for order in orders {
            let who = match order {
                Order::Train { at, kind } => {
                    self.train(game, men, at, kind);
                    continue;
                }
                Order::Build { by, .. } | Order::Repair { by, .. } | Order::Gold { by, .. } | Order::Wood { by } => by,
                Order::Go { who, .. } => who,
            };
            self.errands.remove(&who);
            self.asks.insert(who, Ask { order, until: self.steps + TRY_FOR });
        }
    }

    fn train(&mut self, game: &dyn Game, men: &[Man], at: u32, kind: u8) {
        let Some(building) = men.iter().find(|m| m.id == at) else { return };
        let Some(w2_kind) = second_kind_of(kind, building) else { return };
        if game.train(building, w2_kind) {
            self.counts.trained += 1;
        } else {
            self.counts.refused += 1;
            if !self.refusals.contains(&(at, w2_kind)) {
                self.refusals.push((at, w2_kind));
                self.said.push(format!("the game does not let building {at} (type {}) of player {} train type {w2_kind}", building.kind, building.owner));
            }
        }
    }

    /// The game's computer lets a worker change between gold and lumber when he brings something in. He is
    /// sent back to what he was told, with empty hands and not too often.
    fn fetch_what_he_should(&mut self, men: &[Man]) {
        for m in men.iter().filter(|m| m.worker() && m.order == HARVEST && !m.laden) {
            if self.asks.contains_key(&m.id) {
                continue;
            }
            let Some(errand) = self.errands.get(&m.id).copied() else { continue };
            if errand.mine.is_some() == m.digs || self.steps < errand.since + TURN_BACK {
                continue;
            }
            let order = match errand.mine {
                Some(mine) if men.iter().any(|m| m.id == mine && m.gold != 0) => Order::Gold { by: m.id, mine },
                Some(_) => {
                    self.errands.remove(&m.id);
                    continue;
                }
                None => Order::Wood { by: m.id },
            };
            self.counts.turned_back += 1;
            self.asks.insert(m.id, Ask { order, until: self.steps + TRY_FOR });
        }
    }

    /// Gives the orders that wait to whoever can hear them now.
    fn give(&mut self, game: &dyn Game, men: &[Man]) {
        let asks = core::mem::take(&mut self.asks);
        for (who, ask) in asks {
            let Some(man) = men.iter().find(|m| m.id == who) else { continue };
            // what he carries would be lost to him if he were sent for the other goods
            let brings = man.laden && matches!(ask.order, Order::Gold { .. } | Order::Wood { .. });
            if !man.hears() || brings {
                if self.steps < ask.until {
                    self.asks.insert(who, ask);
                }
                continue;
            }
            let found = |id: u32| men.iter().find(|m| m.id == id);
            let taken = match ask.order {
                Order::Go { to, .. } => {
                    self.counts.sent += 1;
                    game.order(man, ATTACK_MOVE, cell16(to), None)
                }
                Order::Gold { mine, .. } => found(mine).is_some_and(|m| {
                    self.errands.insert(who, Errand { mine: Some(mine), since: self.steps });
                    game.order(man, HARVEST, m.at, Some(m))
                }),
                Order::Wood { .. } => {
                    // noted also where no tree is found: the game then finds him something to do
                    self.errands.insert(who, Errand { mine: None, since: self.steps });
                    game.tree(man).is_some_and(|at| game.order(man, HARVEST, at, None))
                }
                Order::Repair { what, .. } => {
                    self.counts.repairs += 1;
                    found(what).is_some_and(|b| game.order(man, REPAIR, b.at, Some(b)))
                }
                Order::Build { kind, at, .. } => self.build(game, man, kind, cell16(at)),
                Order::Train { .. } => true,
            };
            if !taken && matches!(ask.order, Order::Go { .. }) && self.steps < ask.until {
                self.asks.insert(who, ask);
            }
        }
    }

    fn build(&mut self, game: &dyn Game, man: &Man, kind: u8, at: (i16, i16)) -> bool {
        let Some(kind) = second_kind_of(kind, man) else { return false };
        if self.paid.iter().any(|p| p.worker.id == man.id) {
            return false; // he is on his way to one that is paid for
        }
        match game.build(man, kind, at) {
            Ok(()) => {
                self.counts.builds += 1;
                self.paid.push(Paid { worker: *man, price: game.price(kind), kind, at, left: None });
                self.said.push(format!("player {} builds type {kind} at {},{}", man.owner, at.0, at.1));
                true
            }
            Err(why) => {
                self.counts.builds_failed += 1;
                self.said.push(format!("player {} cannot build type {kind} at {},{}: {why}", man.owner, at.0, at.1));
                false
            }
        }
    }

    /// After the game's step: what was paid for a building is given back where nobody builds it any more.
    /// The game gives it back itself where the ground was not clear on arrival, and only then.
    fn after(&mut self, game: &dyn Game) {
        if self.paid.is_empty() {
            return;
        }
        // what each side has gained in the game's step: each price given back is taken from it once
        let mut gained: BTreeMap<u8, (i64, i64)> = BTreeMap::new();
        for (p, was) in &self.purses {
            let now = game.purse(*p);
            gained.insert(*p, (now.0 as i64 - was.0 as i64 + COINS, now.1 as i64 - was.1 as i64 + COINS));
        }
        let (said, counts) = (&mut self.said, &mut self.counts);
        self.paid.retain_mut(|p| {
            let worker = game.again(&p.worker);
            if worker.is_some_and(|w| w.order == INSIDE) {
                return false;
            }
            if worker.is_some_and(|w| w.has(BUILD)) {
                p.left = None;
                return true;
            }
            let Some(back) = p.left else {
                // one step more: the game may only be between two orders
                let (gold, lumber) = (p.price.0 as i64, p.price.1 as i64);
                let gain = gained.entry(p.worker.owner).or_default();
                let back = gain.0 >= gold && gain.1 >= lumber;
                if back {
                    *gain = (gain.0 - gold, gain.1 - lumber);
                }
                p.left = Some(back);
                return true;
            };
            if !back {
                game.give(p.worker.owner, p.price);
                counts.money_back += 1;
            }
            said.push(format!(
                "type {} of player {} at {},{} was not begun ({}); its price {:?} was given back by {}",
                p.kind,
                p.worker.owner,
                p.at.0,
                p.at.1,
                if worker.is_some() { "the worker does something else" } else { "the worker is dead" },
                p.price,
                if back { "the game" } else { "the plugin" }
            ));
            false
        });
    }
}

// ---------------------------------------------------------------- the match

enum State {
    /// No map of the port's.
    Off,
    /// A map was loaded, and its units are looked at in the first step.
    Waits { data: Box<MapData>, saved: bool },
    Rules(Box<Ruler>),
}

static STATE: Mutex<State> = Mutex::new(State::Off);
/// The players that are taken, a bit for each.
static OWNED: AtomicU16 = AtomicU16::new(0);
/// Something is to be done before the next step.
static ACTS: AtomicBool = AtomicBool::new(false);
static WANTED: AtomicBool = AtomicBool::new(false);
/// The sides are held and told nothing, for a test.
static STILL: AtomicBool = AtomicBool::new(false);
static LOCAL_AT: AtomicUsize = AtomicUsize::new(0);

fn say(text: &str) {
    journal::match_note(Area::Match, &format!("computer: {text}"));
}

fn state() -> MutexGuard<'static, State> {
    STATE.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
}

fn leave(state: &mut State) {
    OWNED.store(0, Ordering::Release);
    ACTS.store(false, Ordering::Release);
    *state = State::Off;
}

/// The map's data, if the computer can play by it.
fn data_of(map: &str) -> Result<MapData, String> {
    if !map.is_ascii() || map.contains('?') {
        return Err("the map's path has letters the plugin cannot follow".to_string());
    }
    let path = std::path::Path::new(map);
    let text = std::fs::read_to_string(path.with_extension(w1_formats::mapdata::EXTENSION)).map_err(|_| "there is no map data file (.w1r) beside the map".to_string())?;
    let pud = std::fs::read(path).map_err(|_| "the map file could not be read".to_string())?;
    MapData::parse_for(&text, &pud).map_err(|e| e.to_string())
}

/// A map begins to load (`reads.rs`), before the game does anything for it. `ours`: one of the port's, in
/// single player, with "Warcraft I Rules" on. Everything is decided afresh. The answer is for the log.
pub fn map_begins(map: Option<&str>, saved: bool, ours: bool, single: bool) -> Option<String> {
    let mut state = state();
    leave(&mut state);
    if !hooked() || !single {
        return None;
    }
    let found = match map.filter(|_| ours && WANTED.load(Ordering::Acquire)) {
        None => Err(None),
        Some(map) => data_of(map).and_then(|data| playable(&data).map(|()| data).map_err(str::to_string)).map_err(Some),
    };
    match found {
        Ok(data) => {
            let sides = computer_sides(&data);
            if !saved {
                // the game's computer has its first turn before the first step, so these are taken now
                OWNED.store(sides.iter().fold(0, |all, p| all | 1 << p), Ordering::Release);
            }
            *state = State::Waits { data: Box::new(data), saved };
            ACTS.store(true, Ordering::Release);
            Some(format!("computer: Warcraft I's will play for {sides:?}"))
        }
        Err(why) => why.map(|why| format!("computer: the game's own plays this map: {why}")),
    }
}

/// The match is over.
pub fn match_ends() {
    let mut state = state();
    if let State::Rules(ruler) = &mut *state {
        say(&format!("at the end, step {}: {}; {:?}", ruler.steps, ruler.mind.line(), ruler.counts));
    }
    leave(&mut state);
}

fn begin(game: &dyn Game, data: MapData, saved: bool, local: Option<u8>) -> Result<(Ruler, String), String> {
    let person = data.sides.iter().find(|s| s.control == Control::Person).map(|s| s.slot);
    if person.is_none() || local != person {
        return Err("the person does not play the level's side".to_string());
    }
    Ruler::new(game, data, saved)
}

fn before_step(game: &dyn Game, state: &mut State, local: Option<u8>) {
    let now = core::mem::replace(state, State::Off);
    *state = match now {
        State::Waits { data, saved } => {
            let sides = computer_sides(&data);
            match begin(game, *data, saved, local) {
                Ok((ruler, line)) => {
                    say(&line);
                    journal::note(Area::Match, &format!("computer: {line}"));
                    OWNED.store(ruler.slots.iter().fold(0, |all, p| all | 1 << p), Ordering::Release);
                    State::Rules(Box::new(ruler))
                }
                Err(why) => {
                    say(&format!("the game's own plays this match: {why}"));
                    journal::note(Area::Match, &format!("computer: the game's own plays this match: {why}"));
                    let back = sides.into_iter().filter(|p| game.computer(*p));
                    back.for_each(|p| game.release(p));
                    State::Off
                }
            }
        }
        other => other,
    };
    if let State::Rules(ruler) = state {
        if WANTED.load(Ordering::Acquire) {
            ruler.before(game, STILL.load(Ordering::Acquire));
            ruler.said.drain(..).for_each(|line| say(&line));
        } else {
            ruler.slots.iter().for_each(|p| game.release(*p));
            say("switched off: the game's own computer plays on");
            *state = State::Off;
        }
    }
    if matches!(state, State::Off) {
        leave(state);
    }
}

fn after_step(game: &dyn Game, state: &mut State) {
    if let State::Rules(ruler) = state {
        ruler.after(game);
        ruler.said.drain(..).for_each(|line| say(&line));
    }
}

/// Does something with the match's state. If that fails the sides go back to the game's computer.
fn guarded(game: &dyn Game, act: impl FnOnce(&mut State)) {
    let mut held = match STATE.try_lock() {
        Ok(held) => held,
        Err(TryLockError::Poisoned(poisoned)) => poisoned.into_inner(),
        Err(TryLockError::WouldBlock) => return, // the next step is soon
    };
    if std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| act(&mut held))).is_err() {
        let owned = OWNED.load(Ordering::Acquire);
        leave(&mut held);
        let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            (0..8).filter(|p| owned & 1 << p != 0).for_each(|p| game.release(p));
            say("the plugin's part failed: the game's own computer plays on, and it may be weaker than usual");
        }));
    }
}

// ---------------------------------------------------------------- the game's memory

/// Places in the game's program, counted from where it is loaded, the same in 1.0.2.3110 and 1.0.2.3117.
/// Nothing is read, written or called there before `CODE` is found.
mod place {
    pub const ORDER_UNIT: usize = 0x000E_F640;
    pub const START_PRODUCTION: usize = 0x000A_D130;
    pub const CHECK_COST: usize = 0x000A_C920;
    pub const PAY: usize = 0x000A_D540;
    pub const CHECK_SITE: usize = 0x000D_C670;
    pub const BUILD_ORDER: usize = 0x000D_8900;
    pub const NEAREST_TREE: usize = 0x000E_AEF0;
    pub const UPDATE: usize = 0x000E_EEC0;
    pub const PASS: usize = 0x000C_D020;
    pub const LAUNCH: usize = 0x000C_C460;

    pub const UNITS: usize = 0x0051_C704;
    pub const UNIT_COUNT: usize = 0x0051_BFB8;
    pub const OWNERS: usize = 0x0051_8CAC;
    pub const GOLD: usize = 0x0051_9128;
    pub const LUMBER: usize = 0x0051_90E8;
    /// Two bytes a player: food there is, units, and those that eat nothing.
    pub const FOOD: usize = 0x0051_B50C;
    pub const EATERS: usize = 0x0051_B38C;
    pub const NO_EATERS: usize = 0x0051_B6AC;
    /// One byte a type: a tenth of the price.
    pub const GOLD_PRICE: usize = 0x0051_7980;
    pub const LUMBER_PRICE: usize = 0x0051_79F0;
    pub const FULL_HP: usize = 0x0051_77C0;
    /// One byte a type: the building that trains it.
    pub const TRAINER: usize = 0x0043_82B8;
    /// One byte: 0 lets a building train without the buildings Warcraft II asks for first.
    pub const ASKS_FOR_MORE: usize = 0x0051_B03D;
    pub const ORDERS: usize = 0x004C_1498;
    /// The game's computer: 0x30 bytes a player.
    pub const COMPUTER: usize = 0x0051_D650;
    /// How many workers are on their way to build each type: two bytes, 0x2F types a player.
    pub const ON_THE_WAY: usize = 0x0052_3218;
    /// How many repair: two bytes a player.
    pub const REPAIRING: usize = 0x0052_31F8;
}

/// The game's own instructions at those places and that use them (`mission_log::code_is_there`).
const CODE: [(usize, &[u8], &[usize]); 28] = [
    (place::ORDER_UNIT, &[0x55, 0x8B, 0xEC, 0x83, 0xEC, 0x08, 0x57, 0x8B, 0x7D, 0x08, 0x0F, 0xB6, 0x47, 0x2E, 0x80, 0xB8], &[0x0043_9C2C]),
    (place::START_PRODUCTION, &[0x55, 0x8B, 0xEC, 0x81, 0xEC, 0xCC, 0x00, 0x00, 0x00, 0xA1], &[0x0050_D6C0]),
    (place::CHECK_COST, &[0x55, 0x8B, 0xEC, 0x0F, 0xB6, 0x4D, 0x0C, 0x8B, 0x45, 0x08, 0x56, 0x0F, 0xB6, 0x70, 0x2C, 0x0F, 0xB6, 0x81], &[0x0051_7910]),
    (place::PAY, &[0x55, 0x8B, 0xEC, 0x8B, 0x4D, 0x08, 0xA1], &[0x0051_AAB4]),
    (place::PAY + 11, &[0x29, 0x04, 0x8D], &[place::GOLD]),
    (place::CHECK_SITE, &[0x55, 0x8B, 0xEC, 0x8A, 0x4D, 0x10, 0x8B, 0x55, 0x08, 0x8B, 0x45, 0x0C, 0x88, 0x4D, 0x08, 0x53, 0x8A, 0xD9, 0x85, 0xD2, 0x74, 0x77], &[]),
    (place::BUILD_ORDER, &[0x55, 0x8B, 0xEC, 0x56, 0x8B, 0x75, 0x08, 0x8D, 0x8E, 0x84, 0x00, 0x00, 0x00, 0x8B, 0x86, 0x80, 0x00, 0x00, 0x00, 0x89, 0x01, 0x0F, 0xB6, 0x46, 0x7F], &[]),
    (place::NEAREST_TREE, &[0x55, 0x8B, 0xEC, 0x8B, 0x45, 0x08, 0x56, 0x57, 0x8B, 0x7D, 0x0C, 0x8B, 0x50, 0x18, 0x8B, 0xC2, 0xC1, 0xE8, 0x10, 0x0F, 0xBF, 0xC8, 0x89, 0x17], &[]),
    // inside the three hooked routines, past what a hook changes
    (0x000E_EEC5, &[0x8B, 0x1D], &[place::UNIT_COUNT]),
    (0x000E_EECC, &[0x8B, 0x35], &[place::UNITS]),
    (0x000C_D02A, &[0xB9], &[place::OWNERS]),
    (0x000C_C476, &[0x80, 0x3D], &[0x0052_1BDD]),
    (0x000A_C93F, &[0x0F, 0xB6, 0x81], &[place::GOLD_PRICE]),
    (0x000A_C950, &[0x0F, 0xB6, 0x81], &[place::LUMBER_PRICE]),
    (0x000A_C97F, &[0x0F, 0xB7, 0x14, 0x75], &[place::FOOD]),
    (0x000A_C993, &[0x0F, 0xB7, 0x04, 0x75], &[place::NO_EATERS]),
    (0x000A_C99B, &[0x0F, 0xB7, 0x0C, 0x75], &[place::EATERS]),
    (0x000A_D4E6, &[0x8B, 0x04, 0x8D], &[place::GOLD]),
    (0x000A_D502, &[0x8B, 0x04, 0x8D], &[place::LUMBER]),
    (0x000A_CB7D, &[0x38, 0x88], &[place::TRAINER]),
    (0x000A_CB9A, &[0x38, 0x05], &[place::ASKS_FOR_MORE]),
    (0x000D_A1D8, &[0xFF, 0x34, 0x8D], &[place::ORDERS]),
    (0x000C_A725, &[0x81, 0xC6], &[place::COMPUTER]),
    (0x000C_A79E, &[0x81, 0xC6], &[place::COMPUTER]),
    (0x000D_A78A, &[0x0F, 0xB6, 0x90], &[place::COMPUTER + 0x22]),
    (0x000D_B281, &[0x66, 0x83, 0x3C, 0x45], &[place::ON_THE_WAY]),
    (0x000D_B487, &[0x66, 0x39, 0x04, 0x4D], &[place::REPAIRING]),
    (0x000B_E0F0, &[0x55, 0x8B, 0xEC, 0x83, 0xEC, 0x0C, 0x53, 0x57, 0x8B, 0x7D, 0x08, 0x8D, 0x9F, 0x84, 0x00, 0x00, 0x00, 0x8B, 0x87, 0x80, 0x00, 0x00, 0x00, 0x89, 0x03], &[]),
];

/// Parts of a unit's record.
mod part {
    pub const BYTES: usize = 0x98;
    pub const ID: usize = 0x14;
    pub const X: usize = 0x18;
    pub const Y: usize = 0x1A;
    pub const DOES: usize = 0x1C;
    pub const STATE: usize = 0x1E;
    pub const HP: usize = 0x22;
    pub const KIND: usize = 0x27;
    pub const OWNER: usize = 0x2C;
    pub const ORDER: usize = 0x2E;
    pub const NEXT: usize = 0x2F;
    /// What the game's computer means to do with it.
    pub const PURPOSE: usize = 0x5E;
    /// For a building that trains: how far it is. For one that does not: how long it has rested.
    pub const PROGRESS: usize = 0x6E;
    pub const LOAD: usize = 0x75;
    pub const BUILDS: usize = 0x7F;
    pub const BUILDS_AT: usize = 0x80;
    pub const MINE_GOLD: usize = 0x82;
}

const MOST_UNITS: usize = 4096;
/// More on their way than there can be, so that the game's workers never begin a hall or a farm by themselves.
const ENOUGH: u16 = 0x1000;

/// The running game, from where its program is loaded.
struct Live {
    base: usize,
}

/// # Safety
/// `at` is a place in the game's memory that `CODE` vouches for, or in a unit's record.
unsafe fn get<T: Copy>(at: usize) -> T {
    unsafe { (at as *const T).read_unaligned() }
}

/// # Safety
/// As `get`.
unsafe fn put<T>(at: usize, value: T) {
    unsafe { (at as *mut T).write_unaligned(value) }
}

impl Live {
    fn at(&self, place: usize) -> usize {
        self.base.wrapping_add(place)
    }

    fn records(&self) -> impl Iterator<Item = usize> {
        let (list, count) = unsafe { (get::<u32>(self.at(place::UNITS)) as usize, get::<u32>(self.at(place::UNIT_COUNT)) as usize) };
        let count = if list == 0 || count > MOST_UNITS { 0 } else { count };
        (0..count).map(move |n| list + n * part::BYTES)
    }

    fn man(record: usize) -> Option<Man> {
        unsafe {
            let (id, state): (u32, u16) = (get(record + part::ID), get(record + part::STATE));
            if id == 0 || state & 7 != 0 {
                return None;
            }
            let load: u8 = get(record + part::LOAD);
            let kind: u8 = get(record + part::KIND);
            Some(Man {
                record,
                id,
                at: (get(record + part::X), get(record + part::Y)),
                kind,
                owner: get(record + part::OWNER),
                hp: get(record + part::HP),
                busy: get::<u16>(record + part::DOES) & 0x10 != 0,
                whole: state & 0x80 != 0,
                hidden: state & 8 != 0,
                order: get(record + part::ORDER),
                next: get(record + part::NEXT),
                laden: load & 0x20 != 0,
                digs: load & 0x80 != 0,
                gold: if kind == GOLD_MINE { get(record + part::MINE_GOLD) } else { 0 },
            })
        }
    }

    /// Takes away what the game's computer means to do with the owned players' units.
    fn no_purpose(&self, owned: u16) {
        for record in self.records() {
            unsafe {
                let owner: u8 = get(record + part::OWNER);
                if owner < 8 && owned & 1 << owner != 0 && get::<u32>(record + part::ID) != 0 && get::<u16>(record + part::STATE) & 7 == 0 {
                    put(record + part::PURPOSE, 0u8);
                }
            }
        }
    }

    /// The two types of building a worker of the game's computer begins by himself: a hall, a farm.
    fn on_the_way(&self, player: u8) -> [usize; 4] {
        [74, 75, 58, 59].map(|kind| self.at(place::ON_THE_WAY) + (player as usize * 0x2F + kind - 0x3A) * 2)
    }

    fn order_with(&self, man: &Man, handler: usize, order: u8, at: (i16, i16), target: usize) -> bool {
        type OrderUnit = unsafe extern "C" fn(usize, i32, i32, usize, usize);
        if handler == 0 || at.0 < 0 || at.1 < 0 {
            return false;
        }
        unsafe {
            core::mem::transmute::<usize, OrderUnit>(self.at(place::ORDER_UNIT))(man.record, at.0 as i32, at.1 as i32, target, handler);
            get::<u8>(man.record + part::NEXT) == order || get::<u8>(man.record + part::ORDER) == order
        }
    }
}

fn packed(at: (i16, i16)) -> u32 {
    at.0 as u16 as u32 | (at.1 as u16 as u32) << 16
}

impl Game for Live {
    fn men(&self) -> Vec<Man> {
        self.records().filter_map(Live::man).collect()
    }

    fn again(&self, man: &Man) -> Option<Man> {
        self.records().find(|r| *r == man.record).and_then(Live::man).filter(|now| now.id == man.id)
    }

    fn computer(&self, player: u8) -> bool {
        player < 8 && unsafe { get::<u8>(self.at(place::OWNERS) + player as usize) } == 1
    }

    fn purse(&self, player: u8) -> (u32, u32) {
        let of = |place: usize| unsafe { get::<i32>(self.at(place) + player as usize * 4) }.max(0) as u32;
        (of(place::GOLD), of(place::LUMBER))
    }

    fn give(&self, player: u8, goods: (u32, u32)) {
        for (place, more) in [(place::GOLD, goods.0), (place::LUMBER, goods.1)] {
            let at = self.at(place) + player as usize * 4;
            unsafe { put(at, get::<u32>(at).wrapping_add(more)) };
        }
    }

    fn food(&self, player: u8) -> bool {
        let of = |place: usize| unsafe { get::<u16>(self.at(place) + player as usize * 2) } as i32;
        of(place::FOOD) > of(place::EATERS) - of(place::NO_EATERS)
    }

    fn full(&self, kind: u8) -> u16 {
        unsafe { get(self.at(place::FULL_HP) + kind as usize * 2) }
    }

    fn price(&self, kind: u8) -> (u32, u32) {
        let of = |place: usize| unsafe { get::<u8>(self.at(place) + kind as usize) } as u32 * 10;
        (of(place::GOLD_PRICE), of(place::LUMBER_PRICE))
    }

    fn hush(&self, player: u8) {
        let record = self.at(place::COMPUTER) + player as usize * 0x30;
        unsafe {
            put(record, 2u32); // its script waits
            for at in [9, 0xA, 0xB, 0x22] {
                put(record + at, 0u8); // no group by land, sea or air; nothing to build
            }
            self.on_the_way(player).into_iter().for_each(|at| put(at, ENOUGH));
            put(self.at(place::REPAIRING) + player as usize * 2, ENOUGH);
        }
    }

    fn hush_man(&self, man: &Man) {
        unsafe {
            put(man.record + part::PURPOSE, 0u8);
            // while it trains this is how far it is, and is never touched
            if man.building() && man.whole && !man.busy {
                put(man.record + part::PROGRESS, 0u16);
            }
        }
    }

    fn release(&self, player: u8) {
        unsafe {
            let counts = self.on_the_way(player).into_iter().chain([self.at(place::REPAIRING) + player as usize * 2]);
            counts.filter(|at| get::<u16>(*at) >= ENOUGH / 2).for_each(|at| put(at, 0u16));
        }
    }

    fn order(&self, man: &Man, order: u8, at: (i16, i16), target: Option<&Man>) -> bool {
        let handler = unsafe { get::<u32>(self.at(place::ORDERS) + order as usize * 4) } as usize;
        self.order_with(man, handler, order, at, target.map_or(0, |t| t.record))
    }

    /// The game's routine asks that the building be the one that trains this type, and for the other
    /// buildings Warcraft II wants first. Warcraft I trains a Cleric in a church and a Knight without stables: for
    /// the length of the call the building passes for the one that trains it, and nothing more is asked for.
    fn train(&self, building: &Man, kind: u8) -> bool {
        type Start = unsafe extern "C" fn(usize, u32, u32) -> i32;
        if kind >= FIRST_BUILDING || !building.building() || !building.whole || building.busy {
            return false;
        }
        unsafe {
            let trainer: u8 = get(self.at(place::TRAINER) + kind as usize);
            if !(FIRST_BUILDING..GOLD_MINE).contains(&trainer) {
                return false;
            }
            let (kind_at, more_at) = (building.record + part::KIND, self.at(place::ASKS_FOR_MORE));
            let more: u8 = get(more_at);
            put(kind_at, trainer);
            put(more_at, 0u8);
            let began = core::mem::transmute::<usize, Start>(self.at(place::START_PRODUCTION))(building.record, kind as u32, 0);
            put(more_at, more);
            put(kind_at, building.kind);
            began != 0
        }
    }

    fn site(&self, worker: &Man, kind: u8, at: (i16, i16)) -> bool {
        type Check = unsafe extern "C" fn(usize, u32, u32) -> u32;
        // the answer is two bytes
        at.0 >= 0 && at.1 >= 0 && unsafe { core::mem::transmute::<usize, Check>(self.at(place::CHECK_SITE))(worker.record, packed(at), kind as u32) } & 0xFFFF == 0
    }

    fn build(&self, worker: &Man, kind: u8, at: (i16, i16)) -> Result<(), &'static str> {
        type Cost = unsafe extern "C" fn(usize, u32) -> usize;
        type Pay = unsafe extern "C" fn(u32);
        unsafe {
            // it also puts the price where the paying below finds it: nothing may come between
            if core::mem::transmute::<usize, Cost>(self.at(place::CHECK_COST))(worker.record, kind as u32) != 0 {
                return Err("it cannot be paid");
            }
            if !self.site(worker, kind, at) {
                return Err("the ground is not clear");
            }
            put(worker.record + part::BUILDS_AT, packed(at));
            put(worker.record + part::BUILDS, kind);
            if !self.order_with(worker, self.at(place::BUILD_ORDER), BUILD, at, 0) {
                return Err("the worker does not take the order");
            }
            core::mem::transmute::<usize, Pay>(self.at(place::PAY))(worker.owner as u32);
        }
        Ok(())
    }

    fn tree(&self, worker: &Man) -> Option<(i16, i16)> {
        type Nearest = unsafe extern "C" fn(usize, *mut u32) -> i32;
        let mut at = [0u32; 2];
        let found = unsafe { core::mem::transmute::<usize, Nearest>(self.at(place::NEAREST_TREE))(worker.record, at.as_mut_ptr()) };
        (found != 0).then_some((at[0] as i16, (at[0] >> 16) as i16))
    }
}

// ---------------------------------------------------------------- the hooks

const UPDATE: &str = "UnitsUpdate";
const PASS: &str = "AiPassB";
const LAUNCH: &str = "AiLaunchGroup";

type Plain = unsafe extern "C" fn();
type Launch = unsafe extern "C" fn(u32) -> u32;

static NEXT_UPDATE: AtomicPtr<c_void> = AtomicPtr::new(core::ptr::null_mut());
static NEXT_PASS: AtomicPtr<c_void> = AtomicPtr::new(core::ptr::null_mut());
static NEXT_LAUNCH: AtomicPtr<c_void> = AtomicPtr::new(core::ptr::null_mut());
static BASE: AtomicUsize = AtomicUsize::new(0);
static HOOKS: Mutex<Vec<W2rHandle>> = Mutex::new(Vec::new());
static HOOKED: AtomicBool = AtomicBool::new(false);

fn hooked() -> bool {
    HOOKED.load(Ordering::Acquire)
}

/// The players that are taken and that a computer runs in this match.
fn owned_now(live: &Live) -> u16 {
    let owned = OWNED.load(Ordering::Acquire);
    if owned == 0 {
        return 0;
    }
    (0..8).filter(|p| owned & 1 << p != 0 && live.computer(*p)).fold(0, |all, p| all | 1 << p)
}

/// One step of all units. The game calls it once a step, after its computer's turn.
unsafe extern "C" fn update() {
    let live = Live { base: BASE.load(Ordering::Acquire) };
    let acts = ACTS.load(Ordering::Acquire);
    if acts {
        let local = crate::read_at(LOCAL_AT.load(Ordering::Acquire), 1).map(|b| b[0]);
        guarded(&live, |state| before_step(&live, state, local));
    }
    let next = NEXT_UPDATE.load(Ordering::Acquire);
    if !next.is_null() {
        unsafe { core::mem::transmute::<*mut c_void, Plain>(next)() };
    }
    if acts && ACTS.load(Ordering::Acquire) {
        guarded(&live, |state| after_step(&live, state));
    }
}

/// The game's computer goes over its units and what it means to do with them.
unsafe extern "C" fn pass() {
    let live = Live { base: BASE.load(Ordering::Acquire) };
    let owned = owned_now(&live);
    if owned != 0 {
        live.no_purpose(owned);
    }
    let next = NEXT_PASS.load(Ordering::Acquire);
    if !next.is_null() {
        unsafe { core::mem::transmute::<*mut c_void, Plain>(next)() };
    }
}

/// The game's computer sends a group off for a player.
unsafe extern "C" fn launch(player: u32) -> u32 {
    let live = Live { base: BASE.load(Ordering::Acquire) };
    let next = NEXT_LAUNCH.load(Ordering::Acquire);
    // the game looks at the lowest byte alone
    let player_bit = 1u16.checked_shl(player & 0xFF).unwrap_or(0);
    if next.is_null() || owned_now(&live) & player_bit != 0 {
        return 0;
    }
    unsafe { core::mem::transmute::<*mut c_void, Launch>(next)(player) }
}

/// Whether Warcraft I's computer may play, and whether it only holds its sides. Puts the hooks in or takes
/// them out. Nothing where there is nothing to say.
pub fn set(h: &W2rHost, wanted: bool, still: bool) -> Option<Result<String, String>> {
    STILL.store(still, Ordering::Release);
    WANTED.store(wanted, Ordering::Release);
    let mut held = HOOKS.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    if wanted && held.is_empty() {
        return Some(put_in(h, &mut held).map_err(|why| {
            take_out(h, &mut held);
            format!("computer: the game's own plays the port's maps too: {why}")
        }));
    }
    // in a match they stay until the sides are given back, which the next step does
    if !wanted && !held.is_empty() && !ACTS.load(Ordering::Acquire) {
        take_out(h, &mut held);
        return Some(if held.is_empty() { Ok("computer: the hooks are taken out".to_string()) } else { Err("computer: a hook could not be taken out".to_string()) });
    }
    None
}

/// Whether the module needs to hear of each map that loads.
pub fn wanted() -> bool {
    hooked()
}

/// The plugin goes: the sides are given back, and the hooks come out.
pub fn ends(h: &W2rHost) {
    WANTED.store(false, Ordering::Release);
    if hooked() {
        let live = Live { base: BASE.load(Ordering::Acquire) };
        let owned = owned_now(&live);
        (0..8).filter(|p| owned & 1 << p != 0).for_each(|p| live.release(p));
    }
    leave(&mut state());
    take_out(h, &mut HOOKS.lock().unwrap_or_else(|poisoned| poisoned.into_inner()));
}

fn take_out(h: &W2rHost, held: &mut Vec<W2rHandle>) {
    HOOKED.store(false, Ordering::Release);
    held.retain(|made| unsafe { (h.hook_remove)(h.token, *made) } != W2R_OK);
}

fn put_in(h: &W2rHost, held: &mut Vec<W2rHandle>) -> Result<String, String> {
    if !cfg!(target_arch = "x86") {
        return Err("only in the 32-bit game".to_string());
    }
    let base = crate::game_base();
    if !crate::mission_log::code_is_there(&CODE, base, crate::read_at) {
        return Err("this build of the game is not one whose computer is known".to_string());
    }
    let local = crate::address(h, crate::mission_log::LOCAL).ok_or_else(|| format!("the loader does not give {}", crate::mission_log::LOCAL))?;
    for (name, known) in [(UPDATE, place::UPDATE), (PASS, place::PASS), (LAUNCH, place::LAUNCH)] {
        match crate::address(h, name) {
            Some(at) if at == base + known => {}
            Some(at) => return Err(format!("the loader puts {name} {:#X} into the game's program, and this version knows it at {known:#X}", at.wrapping_sub(base))),
            None => return Err(format!("the loader does not give {name}")),
        }
    }
    LOCAL_AT.store(local, Ordering::Release);
    BASE.store(base, Ordering::Release);
    for (name, detour, next) in [(PASS, pass as Plain as *mut c_void, &NEXT_PASS), (LAUNCH, launch as Launch as *mut c_void, &NEXT_LAUNCH), (UPDATE, update as Plain as *mut c_void, &NEXT_UPDATE)] {
        held.push(reads::hook(h, name, detour, next).map_err(|why| format!("{name}: {why}"))?);
    }
    HOOKED.store(true, Ordering::Release);
    Ok("computer: on the port's maps the computer sides play as Warcraft I's do, where the map's data file says how".to_string())
}

#[cfg(test)]
#[path = "enemy_tests.rs"]
mod tests;
