//! How Warcraft I's computer plays (since 0.17.0): what its sides decide, without the game.
//!
//! Each mission has a table for its computer sides (`Plan`), the routes of their attacks, and what
//! they begin with. From these Warcraft I's computer keeps what the level gave it: it puts a lost
//! building back on its place, trains a lost man anew for the same post, and sends the others along the
//! routes in groups that grow. How each of it was read is in `docs/w1r-port-computer-player.md`; the
//! numbers here are from there.
//!
//! This module is given what stands on the map (`World`) and answers with orders. Units are in Warcraft I's types.
//! It looks once for every nine ticks of Warcraft I, which is when an idle unit there looks around.

use std::collections::BTreeMap;
use w1_formats::level::{Plan, Route};

/// Warcraft I's ticks between two looks.
pub const TICKS: u32 = 9;
/// An idle unit that was told something is not told again for so many looks.
const PATIENCE: u32 = 12;
/// A man is at a point of his route within so many cells.
const NEAR: i32 = 4;
/// A place where nothing could be built is tried again after so many ticks.
const SITE_WAIT: u32 = 255;
/// A building ordered that is not seen after so many ticks is ordered again.
const BUILD_WAIT: u32 = 1500;
const CENTRE_EVERY: u32 = 800;
/// A place on the map, in cells.
pub type Cell = (i32, i32);

const MINE: u8 = 50;

fn worker(kind: u8) -> bool {
    matches!(kind, 2 | 3)
}
fn caster(kind: u8) -> bool {
    matches!(kind, 10..=13)
}
fn siege(kind: u8) -> bool {
    matches!(kind, 4 | 5)
}
fn hall(kind: u8) -> bool {
    matches!(kind, 40 | 41)
}
fn castle(kind: u8) -> bool {
    matches!(kind, 48 | 49)
}
fn building(kind: u8) -> bool {
    (32..=49).contains(&kind)
}
/// The heroes, and the creatures only a level has: nobody trains them.
fn special(kind: u8) -> bool {
    matches!(kind, 14..=31)
}

/// How pressing it is to put a lost building back, and to repair one.
fn press(kind: u8) -> (u8, u8) {
    match kind {
        32 | 33 => (50, 45),
        34..=39 => (40, 35),
        40 | 41 => (120, 45),
        42..=47 => (20, 15),
        48 | 49 => (0, 50),
        _ => (0, 0),
    }
}

/// A unit or building on the map.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Seen {
    /// The same for as long as it lives, and no other's in the match.
    pub id: u32,
    /// Warcraft I's type.
    pub kind: u8,
    pub slot: u8,
    pub at: Cell,
    pub hp: u32,
    pub full: u32,
    /// Has nothing to do: stands, and for a building: is finished and trains nobody.
    pub idle: bool,
    /// A building that is not finished.
    pub raw: bool,
}

/// What there is to see for one look.
pub struct World<'a> {
    pub units: &'a [Seen],
    /// By slot.
    pub gold: [u32; 8],
    pub lumber: [u32; 8],
    /// Whether the side has food for one more.
    pub food: [bool; 8],
    /// Whether a building of this type could stand there, whoever works on it being gone.
    pub clear: &'a dyn Fn(u8, Cell) -> bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Order {
    Train { at: u32, kind: u8 },
    Build { by: u32, kind: u8, at: Cell },
    Repair { by: u32, what: u32 },
    Gold { by: u32, mine: u32 },
    Wood { by: u32 },
    /// Goes there and fights what he meets.
    Go { who: u32, to: Cell },
}

/// What a man is there for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Duty {
    /// Keeps his place.
    Post(Cell),
    /// Stays wherever he came out.
    Stay,
    /// On a route: goes to this point, or waits at the first one for the others.
    Route { route: usize, point: usize, waits: bool },
    /// Goes for the person's centre.
    Charge,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Job {
    /// A building in its place, as the order was given.
    Build { kind: u8, at: Cell, until: u32 },
    Repair { what: u32, until: u32 },
    Gold,
    Wood,
}

/// Something that was lost and is to be had again.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Note {
    kind: u8,
    /// A building's place, a man's post.
    at: Cell,
    /// Not before this tick.
    wait: u32,
}

/// What is remembered of one living unit.
#[derive(Clone, Copy, Debug)]
struct Known {
    kind: u8,
    slot: u8,
    at: Cell,
    /// To be had again when it is lost.
    keep: bool,
    duty: Duty,
    job: Option<Job>,
    /// A building's pause before it trains again, in looks.
    pause: u32,
    /// When it was last told something, in looks.
    told: u32,
}

pub struct Mind {
    slots: Vec<u8>,
    /// Who the computer sides are after.
    person: u8,
    plan: Plan,
    routes: Vec<Route>,
    flags: u8,
    /// How many go together now, the most, after how many groups one more, and how many since.
    group: u16,
    most: u16,
    growth: u16,
    sent: u16,
    /// Gold and lumber for each type.
    prices: [(u32, u32); 52],
    known: BTreeMap<u32, Known>,
    notes: Vec<(u8, Note)>,
    /// A side has lost something since it last had no man to train anew.
    grieves: [bool; 8],
    looks: u32,
    centre: Option<Cell>,
    /// The tick at which one man is sent off alone.
    alone_at: Option<u32>,
    chance: u32,
    /// What is worth a line in the log.
    pub said: Vec<String>,
}

fn apart(a: Cell, b: Cell) -> i32 {
    (a.0 - b.0).abs().max((a.1 - b.1).abs())
}

/// How a mission begins: what `Mind` is made of.
pub struct Start<'a> {
    pub slots: Vec<u8>,
    pub person: u8,
    pub plan: Plan,
    pub routes: Vec<Route>,
    pub flags: u8,
    /// First size, most, growth.
    pub group: (u16, u16, u16),
    pub prices: [(u32, u32); 52],
    pub seed: u32,
    /// Who stands at his post, and the buildings.
    pub units: &'a [Seen],
    /// What is lost already, where a saved game is taken up: slot, type, and place or post.
    pub lost: Vec<(u8, u8, Cell)>,
}

impl Mind {
    pub fn new(s: Start) -> Mind {
        let keep = |kind: u8| !worker(kind) && !castle(kind);
        let known = s.units.iter().filter(|u| s.slots.contains(&u.slot)).map(|u| (u.id, Known { kind: u.kind, slot: u.slot, at: u.at, keep: keep(u.kind), duty: Duty::Post(u.at), job: None, pause: 0, told: 0 })).collect();
        Mind {
            slots: s.slots,
            person: s.person,
            plan: s.plan,
            // one without a point leads nowhere
            routes: s.routes.into_iter().filter(|r| !r.points.is_empty()).collect(),
            flags: s.flags,
            group: s.group.0.max(1),
            most: s.group.1,
            growth: s.group.2,
            sent: 0,
            prices: s.prices,
            known,
            grieves: std::array::from_fn(|slot| s.lost.iter().any(|l| l.0 as usize == slot && !building(l.1))),
            notes: s.lost.into_iter().map(|(slot, kind, at)| (slot, Note { kind, at, wait: 0 })).collect(),
            looks: 0,
            centre: None,
            alone_at: (s.flags & 0xC4 != 0).then_some(6000),
            chance: s.seed,
            said: Vec::new(),
        }
    }

    /// Warcraft I's own dice.
    fn dice(&mut self, sides: u32) -> u32 {
        self.chance = self.chance.wrapping_mul(0x015A_4E35).wrapping_add(1);
        ((self.chance as i32 >> 16) as u32 & 0x7FFF) % sides
    }

    fn now(&self) -> u32 {
        self.looks * TICKS
    }

    /// Looks around once. The orders are to be given in their turn.
    pub fn look(&mut self, world: &World) -> Vec<Order> {
        self.looks += 1;
        let mut orders = Vec::new();
        if self.centre.is_none() || self.now() % CENTRE_EVERY < TICKS {
            self.centre = centre_of(world.units.iter().filter(|u| u.slot == self.person)).or(self.centre);
        }
        let living: BTreeMap<u32, &Seen> = world.units.iter().filter(|u| self.slots.contains(&u.slot)).map(|u| (u.id, u)).collect();
        self.lost(&living);
        self.come(&living);
        self.one_alone();
        let (mut gold, mut lumber) = (world.gold, world.lumber);
        for slot in self.slots.clone() {
            let mine: Vec<&Seen> = living.values().filter(|u| u.slot == slot).copied().collect();
            let purse = (&mut gold[slot as usize & 7], &mut lumber[slot as usize & 7]);
            self.train(&mine, world, purse, &mut orders);
            let purse = (&mut gold[slot as usize & 7], &mut lumber[slot as usize & 7]);
            self.work(&mine, world, purse, &mut orders);
        }
        self.march(&living, &mut orders);
        orders
    }

    /// Who was there at the last look and is not any more.
    fn lost(&mut self, living: &BTreeMap<u32, &Seen>) {
        let gone: Vec<Known> = self.known.iter().filter(|(id, k)| living.get(id).is_none_or(|u| u.slot != k.slot)).map(|(_, k)| *k).collect();
        self.known.retain(|id, k| living.get(id).is_some_and(|u| u.slot == k.slot));
        for k in gone {
            if k.keep {
                let at = if let (false, Duty::Post(post)) = (building(k.kind), k.duty) { post } else { k.at };
                self.notes.push((k.slot, Note { kind: k.kind, at, wait: self.now() + if building(k.kind) { SITE_WAIT } else { 0 } }));
                self.grieves[k.slot as usize & 7] |= !building(k.kind);
            }
            if building(k.kind) {
                self.said.push(format!("player {} lost a building of type {} at {},{}: his fighters go for the person's centre", k.slot, k.kind, k.at.0, k.at.1));
                for other in self.known.values_mut().filter(|o| !building(o.kind) && !worker(o.kind) && !matches!(o.kind, 14..=18) && (castle(k.kind) || o.slot == k.slot)) {
                    (other.duty, other.told) = (Duty::Charge, 0);
                }
            }
        }
    }

    /// Who is new: a building in its place again, or a man who came out of one.
    fn come(&mut self, living: &BTreeMap<u32, &Seen>) {
        for (id, u) in living {
            if let Some(k) = self.known.get_mut(id) {
                if !building(k.kind) {
                    k.at = u.at;
                }
                continue;
            }
            let mut k = Known { kind: u.kind, slot: u.slot, at: u.at, keep: false, duty: Duty::Stay, job: None, pause: 0, told: 0 };
            if building(u.kind) {
                k.keep = !castle(u.kind);
                if let Some(n) = self.notes.iter().position(|(slot, n)| *slot == u.slot && n.kind == u.kind && apart(n.at, u.at) <= 1) {
                    self.notes.remove(n);
                }
            } else if !worker(u.kind) {
                (k.duty, k.keep) = self.duty_of(u);
                self.said.push(format!("player {} has a new man of type {}: {:?}", u.slot, u.kind, k.duty));
            }
            self.known.insert(*id, k);
        }
    }

    /// What a new man is for, and whether he is to be had again.
    fn duty_of(&mut self, u: &Seen) -> (Duty, bool) {
        if siege(u.kind) {
            return (self.draw(), false);
        }
        if special(u.kind) {
            return (Duty::Charge, false);
        }
        if self.flags & 1 != 0 {
            return (Duty::Stay, false);
        }
        let slot = u.slot as usize & 7;
        let grieved = self.grieves[slot];
        if grieved {
            self.grieves[slot] = self.notes.iter().any(|(s, n)| *s == u.slot && !building(n.kind));
        }
        let to_a_post = (self.dice(4) != 0) == grieved;
        let note = self.notes.iter().position(|(slot, n)| *slot == u.slot && n.kind == u.kind);
        match note.filter(|_| to_a_post) {
            Some(n) => (Duty::Post(self.notes.remove(n).1.at), true),
            None => (self.draw(), false),
        }
    }

    /// Draws a route by their chances.
    fn draw(&mut self) -> Duty {
        let mut left = self.dice(100) as i32;
        for (route, r) in self.routes.iter().enumerate() {
            if left <= r.chance as i32 {
                return Duty::Route { route, point: 0, waits: true };
            }
            left -= r.chance as i32;
        }
        Duty::Charge
    }

    /// Some missions also send one man off alone from time to time: always the first there is, so
    /// that while he lives nobody else goes, and when he has fallen the next one does (`00506DDE`).
    fn one_alone(&mut self) {
        if self.alone_at.is_none_or(|at| self.now() < at) {
            return;
        }
        self.alone_at = Some(self.now() + if self.flags & 0x84 != 0 { 350 } else { 6000 });
        let first = self.slots.first().copied();
        let fit = |k: &&mut Known| Some(k.slot) == first && !building(k.kind) && !worker(k.kind) && !matches!(k.kind, 14..=18);
        if let Some(k) = self.known.values_mut().find(fit).filter(|k| k.duty != Duty::Charge) {
            (k.duty, k.told) = (Duty::Charge, 0);
            self.said.push(format!("player {} sends a man of type {} off alone", k.slot, k.kind));
        }
    }

    fn pay(&self, kind: u8, purse: &mut (&mut u32, &mut u32)) -> bool {
        let (gold, lumber) = self.prices[kind as usize];
        let can = *purse.0 >= gold && *purse.1 >= lumber;
        if can {
            *purse.0 -= gold;
            *purse.1 -= lumber;
        }
        can
    }

    /// The buildings that rest after each man they trained.
    fn train(&mut self, mine: &[&Seen], world: &World, mut purse: (&mut u32, &mut u32), orders: &mut Vec<Order>) {
        let count = |fits: &dyn Fn(u8) -> bool| mine.iter().filter(|u| !u.raw && fits(u.kind)).count();
        for u in mine.iter().filter(|u| building(u.kind) && u.idle && !u.raw) {
            let rest = match u.kind {
                34..=41 => self.plan.pauses[u.kind as usize - 34] as u32,
                _ => continue,
            };
            let Some(k) = self.known.get_mut(&u.id) else { continue };
            match k.pause {
                0 => {
                    k.pause = rest;
                    continue;
                }
                1 => k.pause = 0,
                _ => {
                    k.pause -= 1;
                    continue;
                }
            }
            let race = u.kind & 1;
            let kind = match u.kind {
                34 | 35 => self.soldier(world, race),
                // as many casters as farms, four of these counted at most
                36..=39 => (count(&caster) <= count(&|k| matches!(k, 32 | 33)).min(4)).then_some(if u.kind < 38 { 12 } else { 10 } + race),
                _ => (count(&worker) < self.plan.workers as usize).then_some(2 + race),
            };
            let Some(kind) = kind else { continue };
            if world.food[u.slot as usize & 7] && self.pay(kind, &mut purse) {
                orders.push(Order::Train { at: u.id, kind });
            }
        }
    }

    /// Whom a barracks trains: by lot among what the mission allows and the computer's buildings make possible.
    fn soldier(&mut self, world: &World, race: u8) -> Option<u8> {
        let have = |kind: u8| world.units.iter().any(|u| self.slots.contains(&u.slot) && !u.raw && u.kind & !1 == kind);
        let (mill, smith) = (have(42), have(46));
        let allowed = |bit: u32| self.plan.allowed & bit != 0;
        let lots = [(0, if allowed(0x01) { 4 } else { 0 }), (8, if allowed(0x10) && mill { 6 } else { 0 }), (4, if allowed(0x04) && smith { 2 } else { 0 }), (6, if allowed(0x08) && smith { 8 } else { 0 })];
        let all: u32 = lots.iter().map(|l| l.1).sum();
        let mut drawn = if all == 0 { return None } else { self.dice(all) };
        for (kind, lot) in lots {
            if drawn < lot {
                return Some(kind + race);
            }
            drawn -= lot;
        }
        None
    }

    fn work(&mut self, mine: &[&Seen], world: &World, mut purse: (&mut u32, &mut u32), orders: &mut Vec<Order>) {
        let now = self.now();
        let looks = self.looks;
        let workers: Vec<&Seen> = mine.iter().filter(|u| worker(u.kind)).copied().collect();
        let Some(slot) = workers.first().map(|u| u.slot) else { return };
        // whoever stands about is done with what he did; what was to be built is seen by then, or it failed
        for u in &workers {
            let Some(k) = self.known.get_mut(&u.id) else { continue };
            let over = match k.job {
                Some(Job::Build { until, .. } | Job::Repair { until, .. }) => now > until,
                _ => false,
            };
            if over || u.idle && looks > k.told + PATIENCE {
                k.job = None;
            }
        }
        let at_work = |known: &BTreeMap<u32, Known>, fits: &dyn Fn(Job) -> bool| workers.iter().filter(|u| known.get(&u.id).and_then(|k| k.job).is_some_and(fits)).count();
        let builds = |job: Job| matches!(job, Job::Build { .. } | Job::Repair { .. });
        let most = (workers.len() - 1) * 2 / 3;
        while at_work(&self.known, &builds) < most {
            // one with nothing to do first, then one who can be spared from the trees or the mine
            let free = |u: &&&Seen| self.known.get(&u.id).is_some_and(|k| !k.job.is_some_and(builds));
            let Some(by) = workers.iter().filter(free).min_by_key(|u| (!u.idle, self.known.get(&u.id).map(|k| k.job == Some(Job::Gold)))).map(|u| u.id) else { break };
            let Some((order, job)) = self.most_pressing(slot, by, mine, world, &mut purse) else { break };
            let Some(k) = self.known.get_mut(&by) else { break };
            (k.job, k.told) = (Some(job), looks);
            orders.push(order);
        }
        let halls: Vec<Cell> = mine.iter().filter(|u| hall(u.kind) && !u.raw).map(|u| u.at).collect();
        let Some(home) = halls.first().copied() else { return };
        let theirs = world.units.iter().find(|u| u.slot == self.person && hall(u.kind)).map(|u| u.at);
        for u in workers.iter().filter(|u| u.idle) {
            if self.known.get(&u.id).is_none_or(|k| k.job.is_some()) {
                continue;
            }
            let far = |m: &&Seen| apart(home, m.at) + apart(u.at, m.at) + theirs.map_or(0, |t| apart(t, m.at) / 4);
            let digs = at_work(&self.known, &|job| job == Job::Gold) < workers.len() - 1;
            let pit = world.units.iter().filter(|m| m.kind == MINE).min_by_key(far).filter(|_| digs);
            let (order, job) = match pit {
                Some(m) => (Order::Gold { by: u.id, mine: m.id }, Job::Gold),
                None => (Order::Wood { by: u.id }, Job::Wood),
            };
            if let Some(k) = self.known.get_mut(&u.id) {
                (k.job, k.told) = (Some(job), looks);
            }
            orders.push(order);
        }
    }

    /// What is to be put back or repaired first, if anything can be.
    fn most_pressing(&mut self, slot: u8, by: u32, mine: &[&Seen], world: &World, purse: &mut (&mut u32, &mut u32)) -> Option<(Order, Job)> {
        let now = self.now();
        loop {
            let poor = *purse.0 < 200 && *purse.1 < 100;
            let note = self.notes.iter().enumerate().filter(|(_, (s, n))| *s == slot && building(n.kind) && n.wait <= now && (!poor || hall(n.kind))).map(|(i, (_, n))| (press(n.kind).0, i)).max_by_key(|(p, i)| (*p, std::cmp::Reverse(*i)));
            let busy = |id: u32| self.known.values().any(|k| matches!(k.job, Some(Job::Repair { what, .. }) if what == id));
            let hurt = mine.iter().filter(|u| building(u.kind) && !u.raw && u.hp < u.full * 3 / 4 && (!poor || hall(u.kind)) && !busy(u.id)).max_by_key(|u| press(u.kind).1);
            let Some((_, i)) = note.filter(|(p, _)| hurt.is_none_or(|u| *p >= press(u.kind).1)) else {
                let u = hurt?;
                return Some((Order::Repair { by, what: u.id }, Job::Repair { what: u.id, until: now + BUILD_WAIT }));
            };
            let n = self.notes[i].1;
            if (world.clear)(n.kind, n.at) && self.pay(n.kind, purse) {
                self.notes[i].1.wait = now + BUILD_WAIT;
                return Some((Order::Build { by, kind: n.kind, at: n.at }, Job::Build { kind: n.kind, at: n.at, until: now + BUILD_WAIT }));
            }
            self.notes[i].1.wait = now + SITE_WAIT;
        }
    }

    /// The fighters: on their routes, at their posts, or after the person.
    fn march(&mut self, living: &BTreeMap<u32, &Seen>, orders: &mut Vec<Order>) {
        for route in 0..self.routes.len() {
            let here = self.routes[route].points[0];
            let here = (here.x as i32, here.y as i32);
            let there = |id: &u32, k: &Known| k.duty == (Duty::Route { route, point: 0, waits: true }) && living.get(id).is_some_and(|u| apart(u.at, here) <= NEAR);
            let count = self.known.iter().filter(|(id, k)| there(id, k)).count();
            if count < self.group as usize {
                continue;
            }
            for (_, k) in self.known.iter_mut().filter(|(id, k)| there(id, k)) {
                (k.duty, k.told) = (Duty::Route { route, point: 0, waits: false }, 0);
            }
            self.said.push(format!("{count} set out on route {}", route + 1));
            self.sent += 1;
            if self.sent == self.growth {
                self.sent = 0;
                if self.group < self.most {
                    self.group += 1;
                    self.said.push(format!("the next groups are {} strong", self.group));
                }
            }
        }
        let (routes, centre, looks) = (&self.routes, self.centre, self.looks);
        for (id, k) in &mut self.known {
            let Some(u) = living.get(id).filter(|_| !building(k.kind) && !worker(k.kind) && k.kind != MINE) else { continue };
            if let Duty::Route { route, point, waits: false } = k.duty {
                let points = &routes[route].points;
                let at = (points[point].x as i32, points[point].y as i32);
                if apart(u.at, at) <= NEAR {
                    let left = points.len() - 1 - point;
                    k.duty = match left {
                        0 => Duty::Charge,
                        // casters hang back at the last point but one
                        1 if caster(k.kind) => Duty::Post(u.at),
                        _ => Duty::Route { route, point: point + 1, waits: false },
                    };
                    k.told = 0;
                }
            }
            let to = match k.duty {
                Duty::Stay => None,
                Duty::Post(at) => Some(at).filter(|at| apart(*at, u.at) > 1),
                Duty::Route { route, point, .. } => routes[route].points.get(point).map(|p| (p.x as i32, p.y as i32)).filter(|at| apart(*at, u.at) > NEAR),
                Duty::Charge => centre.filter(|at| apart(*at, u.at) > 1),
            };
            // one who fights or walks is let be, unless he has just been given something else to do
            let ready = if k.told == 0 { true } else { u.idle && looks > k.told + PATIENCE };
            if let Some(to) = to.filter(|_| ready) {
                k.told = looks;
                orders.push(Order::Go { who: *id, to });
            }
        }
    }

    /// For the log: how things stand.
    pub fn line(&self) -> String {
        let count = |fits: &dyn Fn(&Known) -> bool| self.known.values().filter(|k| fits(k)).count();
        let men = |k: &Known| !building(k.kind) && !worker(k.kind);
        format!(
            "{} fighters ({} at posts, {} on routes, {} after the person), {} workers, {} buildings, {} notes of what was lost, groups of {}",
            count(&men),
            count(&|k| men(k) && matches!(k.duty, Duty::Post(_) | Duty::Stay)),
            count(&|k| men(k) && matches!(k.duty, Duty::Route { .. })),
            count(&|k| men(k) && k.duty == Duty::Charge),
            count(&|k| worker(k.kind)),
            count(&|k| building(k.kind)),
            self.notes.len(),
            self.group
        )
    }
}

/// The middle of the sixteenth of the map where the most of these are, a building counted for four.
fn centre_of<'a>(units: impl Iterator<Item = &'a Seen>) -> Option<Cell> {
    let mut weight = [0u32; 16];
    for u in units {
        let block = (u.at.0.clamp(0, 63) / 16 + u.at.1.clamp(0, 63) / 16 * 4) as usize;
        weight[block] += if building(u.kind) { 4 } else { 1 };
    }
    let most = (0..16).rev().max_by_key(|i| weight[*i]).filter(|i| weight[*i] != 0)?;
    Some(((most % 4) as i32 * 16 + 8, (most / 4) as i32 * 16 + 8))
}

#[cfg(test)]
mod tests {
    use super::*;
    use w1_formats::level::RoutePoint;

    fn seen(id: u32, kind: u8, slot: u8, at: Cell) -> Seen {
        Seen { id, kind, slot, at, hp: 100, full: 100, idle: true, raw: false }
    }

    fn plan() -> Plan {
        let mut pauses = [50; 16];
        (pauses[0], pauses[1]) = (10, 10);
        Plan { allowed: 0x1D, workers: 4, pauses, research: [0; 10] }
    }

    fn start(units: &[Seen], routes: Vec<Route>, flags: u8) -> Mind {
        Mind::new(Start { slots: vec![1], person: 0, plan: plan(), routes, flags, group: (2, 3, 2), prices: [(100, 0); 52], seed: 7, units, lost: vec![] })
    }

    fn route(points: &[(u8, u8)]) -> Route {
        Route { chance: 100, points: points.iter().map(|(x, y)| RoutePoint { units: 0, x: *x, y: *y }).collect() }
    }

    fn look(mind: &mut Mind, units: &[Seen]) -> Vec<Order> {
        look_with(mind, units, 1000, true)
    }

    fn look_with(mind: &mut Mind, units: &[Seen], gold: u32, clear: bool) -> Vec<Order> {
        mind.look(&World { units, gold: [gold; 8], lumber: [1000; 8], food: [true; 8], clear: &|_, _| clear })
    }

    /// A base: hall, farm, barracks, four Peons, a mine, and the person's hall.
    fn base() -> Vec<Seen> {
        let mut u = vec![seen(1, 41, 1, (50, 10)), seen(2, 33, 1, (54, 10)), seen(3, 35, 1, (50, 15)), seen(20, MINE, 15, (58, 12)), seen(30, 40, 0, (5, 50))];
        u.extend((0..4).map(|i| seen(10 + i, 3, 1, (48, 10 + i as i32))));
        u
    }

    #[test]
    fn one_goes_alone_and_the_next_only_when_he_has_fallen() {
        let mut units = vec![seen(1, 1, 1, (40, 10)), seen(2, 1, 1, (42, 10)), seen(3, 1, 1, (44, 10)), seen(30, 40, 0, (5, 50))];
        let mut mind = start(&units, vec![], 4);
        let gone = |mind: &mut Mind, units: &[Seen]| {
            let orders: Vec<Order> = (0..1000).flat_map(|_| look(mind, units)).collect();
            (1..=3).filter(|id| orders.iter().any(|o| matches!(o, Order::Go { who, .. } if who == id))).collect::<Vec<u32>>()
        };
        assert_eq!(gone(&mut mind, &units), [1]);
        units.remove(0);
        assert_eq!(gone(&mut mind, &units), [2]);
    }

    #[test]
    fn workers_dig_and_one_cuts_wood() {
        let units = base();
        let mut mind = start(&units, vec![], 2);
        let orders = look(&mut mind, &units);
        assert_eq!(orders.iter().filter(|o| matches!(o, Order::Gold { mine: 20, .. })).count(), 3);
        assert_eq!(orders.iter().filter(|o| matches!(o, Order::Wood { .. })).count(), 1);
    }

    #[test]
    fn a_barracks_rests_between_two_men() {
        let units = base();
        let mut mind = start(&units, vec![], 2);
        let trained: Vec<usize> = (1..=25).filter(|_| look(&mut mind, &units).iter().any(|o| matches!(o, Order::Train { at: 3, kind: 1 }))).collect();
        // the pause is set at one look and is over ten later, as in the game; and Grunts only: there is neither mill nor smith
        assert_eq!(trained, [11, 22]);
        // the pause begins anew also where there is no money
        let mut poor = start(&units, vec![], 2);
        assert!((0..25).all(|_| !look_with(&mut poor, &units, 50, true).iter().any(|o| matches!(o, Order::Train { .. }))));
    }

    #[test]
    fn a_lost_building_is_put_back_on_its_place() {
        let mut units = base();
        let mut mind = start(&units, vec![], 2);
        look(&mut mind, &units);
        units.retain(|u| u.id != 2);
        let built = |orders: &[Order]| orders.iter().filter(|o| matches!(o, Order::Build { kind: 33, at: (54, 10), .. })).count();
        let first = (0..60).find(|_| built(&look(&mut mind, &units)) == 1).expect("the farm is ordered");
        assert!(first as u32 * TICKS >= SITE_WAIT - TICKS, "not at once: {first}");
        assert!((0..50).all(|_| built(&look(&mut mind, &units)) == 0), "ordered once");
        // once it stands there is nothing left to do
        units.push(seen(99, 33, 1, (54, 10)));
        assert!((0..400).all(|_| built(&look(&mut mind, &units)) == 0));
        // and where something is in the way it waits
        units.retain(|u| u.id != 99);
        assert!((0..100).all(|_| built(&look_with(&mut mind, &units, 1000, false)) == 0));
        assert!((0..60).any(|_| built(&look(&mut mind, &units)) == 1));
    }

    #[test]
    fn a_lost_building_makes_his_fighters_go_for_the_person() {
        let mut units = base();
        units.push(seen(40, 1, 1, (45, 20)));
        let mut mind = start(&units, vec![], 2);
        assert!(!look(&mut mind, &units).iter().any(|o| matches!(o, Order::Go { .. })));
        units.retain(|u| u.id != 2);
        assert!(look(&mut mind, &units).contains(&Order::Go { who: 40, to: (8, 56) }));
    }

    #[test]
    fn a_new_man_takes_a_lost_ones_post_or_a_route() {
        let mut units = base();
        units.extend((0..20).map(|i| seen(100 + i, 1, 1, (30, 5 + i as i32))));
        let mut mind = start(&units, vec![route(&[(40, 40), (10, 45)])], 2);
        look(&mut mind, &units);
        units.retain(|u| u.id < 100);
        look(&mut mind, &units);
        units.extend((0..20).map(|i| seen(200 + i, 1, 1, (50, 18))));
        look(&mut mind, &units);
        let posts = (200..220).filter(|id| matches!(mind.known[id].duty, Duty::Post((30, _)))).count();
        assert!((11..=18).contains(&posts), "three of four: {posts}");
        assert!((200..220).all(|id| mind.known[&id].keep == matches!(mind.known[&id].duty, Duty::Post(_))));
    }

    #[test]
    fn a_group_gathers_sets_out_and_ends_at_the_person() {
        let mut units = base();
        let mut mind = start(&units, vec![route(&[(40, 40), (10, 45)])], 2);
        look(&mut mind, &units);
        units.push(seen(50, 5, 1, (50, 18)));
        assert!(look(&mut mind, &units).contains(&Order::Go { who: 50, to: (40, 40) }));
        let put = |units: &mut Vec<Seen>, id: u32, at: Cell| units.iter_mut().find(|u| u.id == id).unwrap().at = at;
        put(&mut units, 50, (41, 41));
        assert!(!(0..40).any(|_| look(&mut mind, &units).iter().any(|o| matches!(o, Order::Go { .. }))), "he waits for a second one");
        units.push(seen(51, 5, 1, (39, 40)));
        let orders = look(&mut mind, &units);
        assert!(orders.contains(&Order::Go { who: 50, to: (10, 45) }) && orders.contains(&Order::Go { who: 51, to: (10, 45) }), "{orders:?}");
        put(&mut units, 50, (11, 46));
        assert!(look(&mut mind, &units).contains(&Order::Go { who: 50, to: (8, 56) }));
        assert_eq!((mind.group, mind.sent), (2, 1));
    }

    #[test]
    fn groups_grow_up_to_the_most() {
        let units = base();
        let mut mind = start(&units, vec![route(&[(40, 40), (10, 45)])], 2);
        for round in 0..8 {
            let mut now = units.clone();
            now.extend((0..3).map(|i| seen(1000 + round * 10 + i, 5, 1, (40, 40))));
            look(&mut mind, &now);
        }
        assert_eq!(mind.group, 3);
    }

    #[test]
    fn a_damaged_building_is_repaired_and_the_hall_first() {
        let mut units = base();
        let mut mind = start(&units, vec![], 2);
        look(&mut mind, &units);
        (units[0].hp, units[2].hp) = (70, 70);
        let orders = look(&mut mind, &units);
        let mended: Vec<u32> = orders.iter().filter_map(|o| if let Order::Repair { what, .. } = o { Some(*what) } else { None }).collect();
        // two of the four workers at most
        assert_eq!(mended, [1, 3]);
    }

    #[test]
    fn with_little_money_only_the_hall_counts() {
        let mut units = base();
        let mut mind = start(&units, vec![], 2);
        look(&mut mind, &units);
        units.retain(|u| u.id != 2);
        let any = (0..60).any(|_| mind.look(&World { units: &units, gold: [150; 8], lumber: [50; 8], food: [true; 8], clear: &|_, _| true }).iter().any(|o| matches!(o, Order::Build { .. })));
        assert!(!any);
    }

    #[test]
    fn the_tutorials_new_men_stay() {
        let mut units = base();
        let mut mind = start(&units, vec![route(&[(40, 40)])], 1);
        look(&mut mind, &units);
        units.push(seen(60, 1, 1, (50, 18)));
        assert!(!(0..50).any(|_| look(&mut mind, &units).iter().any(|o| matches!(o, Order::Go { who: 60, .. }))));
    }

    #[test]
    fn a_mission_that_sends_single_men_does() {
        let mut units = base();
        units.extend((0..3).map(|i| seen(70 + i, 1, 1, (45, 20 + i as i32))));
        let mut mind = start(&units, vec![], 0x42);
        let sent = (1..=1400u32).filter(|_| look(&mut mind, &units).iter().any(|o| matches!(o, Order::Go { .. }))).count();
        assert!(sent > 0);
        assert_eq!(mind.known.values().filter(|k| k.duty == Duty::Charge).count(), 1, "the first one lives, so nobody else goes");
    }

    #[test]
    fn the_lots_follow_what_is_allowed_and_built() {
        let mut units = base();
        units.extend([seen(4, 43, 1, (40, 10)), seen(5, 47, 1, (40, 14))]);
        let mut mind = start(&units, vec![], 2);
        let world = World { units: &units, gold: [0; 8], lumber: [0; 8], food: [true; 8], clear: &|_, _| true };
        let mut count = [0u32; 10];
        (0..2000).for_each(|_| count[mind.soldier(&world, 1).unwrap() as usize] += 1);
        for (kind, lot) in [(1, 4), (9, 6), (5, 2), (7, 8)] {
            assert!(count[kind].abs_diff(2000 * lot / 20) < 80, "{kind}: {count:?}");
        }
        mind.plan.allowed = 0;
        assert_eq!(mind.soldier(&world, 1), None);
    }
}
