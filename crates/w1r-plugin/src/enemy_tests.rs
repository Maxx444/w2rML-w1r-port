use super::*;
use std::cell::{Cell as Held, RefCell};
use w1_formats::level::{AttackSize, Plan, Route, RoutePoint};
use w1_formats::mapdata::{Fingerprint, Goal, Placed, Race, Side};

/// A game that does what it is told at once, and writes it down.
#[derive(Default)]
struct Fake {
    computers: Vec<u8>,
    men: RefCell<Vec<Man>>,
    purse: Held<(u32, u32)>,
    told: RefCell<Vec<String>>,
    clear: Held<bool>,
    trains: Held<bool>,
    hushed: RefCell<Vec<u8>>,
    released: RefCell<Vec<u8>>,
}

impl Fake {
    fn told(&self) -> Vec<String> {
        core::mem::take(&mut *self.told.borrow_mut())
    }
    fn change(&self, id: u32, how: impl FnOnce(&mut Man)) {
        how(self.men.borrow_mut().iter_mut().find(|m| m.id == id).unwrap());
    }
    fn kill(&self, id: u32) {
        self.men.borrow_mut().retain(|m| m.id != id);
    }
}

impl Game for Fake {
    fn men(&self) -> Vec<Man> {
        self.men.borrow().clone()
    }
    fn again(&self, man: &Man) -> Option<Man> {
        self.men.borrow().iter().find(|m| m.id == man.id).copied()
    }
    fn computer(&self, player: u8) -> bool {
        self.computers.contains(&player)
    }
    fn purse(&self, _: u8) -> (u32, u32) {
        self.purse.get()
    }
    fn give(&self, player: u8, goods: (u32, u32)) {
        self.told.borrow_mut().push(format!("give {player} {goods:?}"));
        self.purse.set((self.purse.get().0 + goods.0, self.purse.get().1 + goods.1));
    }
    fn food(&self, _: u8) -> bool {
        true
    }
    fn full(&self, _: u8) -> u16 {
        100
    }
    fn price(&self, kind: u8) -> (u32, u32) {
        if kind < FIRST_BUILDING { (400, 0) } else { (500, 300) }
    }
    fn hush(&self, player: u8) {
        self.hushed.borrow_mut().push(player);
    }
    fn hush_man(&self, _: &Man) {}
    fn release(&self, player: u8) {
        self.released.borrow_mut().push(player);
    }
    fn order(&self, man: &Man, order: u8, at: (i16, i16), target: Option<&Man>) -> bool {
        self.told.borrow_mut().push(format!("{} order {order:x} {},{} {:?}", man.id, at.0, at.1, target.map(|t| t.id)));
        self.change(man.id, |m| (m.order, m.next, m.digs) = (order, NONE, target.is_some()));
        true
    }
    fn train(&self, building: &Man, kind: u8) -> bool {
        self.told.borrow_mut().push(format!("{} trains {kind}", building.id));
        self.trains.get()
    }
    fn site(&self, _: &Man, _: u8, _: (i16, i16)) -> bool {
        self.clear.get()
    }
    fn build(&self, worker: &Man, kind: u8, at: (i16, i16)) -> Result<(), &'static str> {
        self.told.borrow_mut().push(format!("{} builds {kind} {},{}", worker.id, at.0, at.1));
        let (gold, lumber) = self.purse.get();
        self.purse.set((gold - 500, lumber - 300));
        self.change(worker.id, |m| m.order = BUILD);
        Ok(())
    }
    fn tree(&self, _: &Man) -> Option<(i16, i16)> {
        Some((1, 2))
    }
}

fn man(id: u32, kind: u8, owner: u8, at: (i16, i16)) -> Man {
    Man { record: id as usize, id, at, kind, owner, hp: 100, busy: false, whole: kind >= FIRST_BUILDING, hidden: false, order: STOP, next: NONE, laden: false, digs: false, gold: if kind == GOLD_MINE { 5000 } else { 0 } }
}

/// An orc base with its hall, farm, barracks and four Peons, a Grunt, and the person's hall.
fn level() -> (MapData, Fake) {
    let w1 = [(41, 1, (50, 10)), (33, 1, (54, 10)), (35, 1, (50, 15)), (3, 1, (47, 10)), (3, 1, (47, 11)), (3, 1, (47, 12)), (3, 1, (47, 13)), (1, 1, (45, 20)), (40, 0, (5, 50)), (50, 15, (58, 12))];
    let units: Vec<Placed> = w1
        .iter()
        .enumerate()
        .map(|(i, (kind, slot, at))| Placed { index: i as u16, slot: *slot, w1_kind: *kind, w2_kind: second_kind(*kind).unwrap(), at: *at, w1_at: *at, keep: !matches!(kind, 2 | 3 | 50) && *slot == 1, doubtful: false })
        .collect();
    let men = units.iter().map(|p| man(p.index as u32 + 1, p.w2_kind, p.slot, (p.at.0 as i16, p.at.1 as i16))).collect();
    let side = |slot, control, race| Side { slot, control, race, gold: 2000, lumber: 2000 };
    let mut pauses = [50; 16];
    (pauses[0], pauses[1]) = (5, 5);
    let data = MapData {
        level: "test".to_string(),
        pud: Fingerprint { length: 0, checksum: 0 },
        sides: vec![side(0, Control::Person, Race::Human), side(1, Control::Computer, Race::Orc)],
        goal: Some(Goal { flags: 2, rescue_count: 0 }),
        attacks: vec![(1, AttackSize { first: 1, largest: 6, growth: 3 })],
        plan: Some(Plan { allowed: 1, workers: 4, pauses, research: [0; 10] }),
        routes: vec![Route { chance: 100, points: vec![RoutePoint { units: 0, x: 40, y: 20 }, RoutePoint { units: 0, x: 20, y: 40 }] }],
        units,
        left_out: vec![],
        exits: vec![],
        doors: vec![],
    };
    (data, Fake { computers: vec![1], men: RefCell::new(men), purse: Held::new((2000, 2000)), clear: Held::new(true), trains: Held::new(true), ..Fake::default() })
}

fn ruler(data: MapData, game: &Fake) -> Ruler {
    Ruler::new(game, data, false).unwrap().0
}

fn steps(ruler: &mut Ruler, game: &Fake, count: u32) -> Vec<String> {
    let mut told = Vec::new();
    for _ in 0..count {
        ruler.before(game, false);
        ruler.after(game);
        told.extend(game.told());
    }
    told
}

#[test]
fn the_workers_are_sent_and_the_barracks_trains() {
    let (data, game) = level();
    let mut r = ruler(data, &game);
    let told = steps(&mut r, &game, STEPS);
    assert_eq!(told.iter().filter(|t| t.contains("order 17 58,12 Some(10)")).count(), 3, "{told:?}");
    assert_eq!(told.iter().filter(|t| t.contains("order 17 1,2 None")).count(), 1, "{told:?}");
    assert_eq!(*game.hushed.borrow(), [1, 1, 1], "the game's computer is kept quiet at every step, and for this side alone");
    let told = steps(&mut r, &game, STEPS * 10);
    assert!(told.contains(&"3 trains 1".to_string()), "{told:?}");
}

#[test]
fn held_still_it_gives_no_orders() {
    let (data, game) = level();
    let mut r = ruler(data, &game);
    for _ in 0..200 {
        r.before(&game, true);
        r.after(&game);
    }
    assert!(game.told().is_empty());
    assert_eq!(game.hushed.borrow().len(), 200);
}

#[test]
fn what_does_not_fit_is_left_to_the_game() {
    let (data, game) = level();
    assert!(Ruler::new(&game, MapData { plan: None, ..data.clone() }, false).is_err_and(|why| why.contains("no table")));
    let two = MapData { goal: Some(Goal { flags: TWO_PLAYERS, rescue_count: 0 }), ..data.clone() };
    assert!(Ruler::new(&game, two, false).is_err_and(|why| why.contains("two people")));
    let person = MapData { sides: data.sides.iter().map(|s| Side { slot: s.slot * 2, ..s.clone() }).collect(), ..data.clone() };
    assert!(Ruler::new(&game, person, false).is_err(), "no computer plays slot 2");
    game.men.borrow_mut().iter_mut().for_each(|m| m.at.0 += 1);
    assert!(Ruler::new(&game, data.clone(), false).is_err());
    assert!(Ruler::new(&game, data.clone(), true).is_err(), "nor is it a saved game of this map");
    assert!(begin(&game, data, false, Some(1)).is_err(), "the person is someone else");
}

/// Takes the farm away and waits until a worker is sent to put it back.
fn farm_lost(r: &mut Ruler, game: &Fake) -> u32 {
    steps(r, game, STEPS * 2);
    game.kill(2);
    let told = steps(r, game, 200);
    let built: Vec<&String> = told.iter().filter(|t| t.contains("builds")).collect();
    assert_eq!(built.len(), 1, "{told:?}");
    assert!(built[0].ends_with("builds 59 54,10"), "{built:?}");
    built[0].split(' ').next().unwrap().parse().unwrap()
}

#[test]
fn a_lost_building_is_put_back_and_the_money_is_kept_track_of() {
    // begun: the price is spent
    let (data, game) = level();
    let mut r = ruler(data.clone(), &game);
    let worker = farm_lost(&mut r, &game);
    game.change(worker, |m| (m.order, m.hidden) = (INSIDE, true));
    game.men.borrow_mut().push(Man { whole: false, ..man(50, 59, 1, (54, 10)) });
    assert!(!steps(&mut r, &game, 5).iter().any(|t| t.contains("give")));
    assert!(r.paid.is_empty());

    // the worker dies on the way: nobody else gives it back
    let (_, game) = level();
    let mut r = ruler(data.clone(), &game);
    let worker = farm_lost(&mut r, &game);
    game.kill(worker);
    let told = steps(&mut r, &game, 5);
    assert_eq!(told.iter().filter(|t| t.contains("give 1 (500, 300)")).count(), 1, "{told:?}");

    // the ground was not clear: the game gave it back in the same step
    let (_, game) = level();
    let mut r = ruler(data, &game);
    let worker = farm_lost(&mut r, &game);
    r.before(&game, false);
    game.change(worker, |m| m.order = STOP);
    game.purse.set((game.purse.get().0 + 500, game.purse.get().1 + 300));
    r.after(&game);
    game.told();
    assert!(!steps(&mut r, &game, 5).iter().any(|t| t.contains("give")));
}

#[test]
fn a_side_of_the_other_race_puts_its_buildings_back_too() {
    let (data, game) = level();
    // the player chose humans for the orc side
    game.men.borrow_mut().iter_mut().filter(|m| m.owner == 1).for_each(|m| m.kind ^= 1);
    let mut r = ruler(data, &game);
    steps(&mut r, &game, STEPS * 2);
    game.kill(2);
    let told = steps(&mut r, &game, 200);
    let built = told.iter().find(|t| t.contains("builds")).unwrap();
    assert!(built.ends_with("builds 58 54,10"), "{built}");
    let worker = built.split(' ').next().unwrap().parse().unwrap();
    game.change(worker, |m| m.order = INSIDE);
    game.men.borrow_mut().push(man(50, 58, 1, (54, 10)));
    steps(&mut r, &game, STEPS);
    assert!(r.mind.line().contains(" 0 notes"), "{}", r.mind.line());
}

/// Two Peons on their way to two buildings, each paid with 500 and 300.
fn two_builders() -> (Ruler, Fake) {
    let (data, game) = level();
    let mut r = ruler(data, &game);
    let men = game.men();
    let orc = |id: u32| men.iter().find(|m| m.id == id).unwrap();
    assert!(r.build(&game, orc(4), 33, (54, 10)) && r.build(&game, orc(5), 33, (54, 14)));
    assert!(!r.build(&game, orc(4), 33, (54, 10)), "never paid twice for one man");
    r.purses = [(1, game.purse(1))].into();
    game.told();
    (r, game)
}

#[test]
fn each_price_comes_back_once() {
    let gives = |r: &mut Ruler, game: &Fake| {
        (0..3).for_each(|_| r.after(game));
        game.told().iter().filter(|t| t.contains("give")).count()
    };
    let stop = |game: &Fake| [4, 5].into_iter().for_each(|id| game.change(id, |m| m.order = STOP));
    let gain = |game: &Fake, gold: u32, lumber: u32| game.purse.set((game.purse.get().0 + gold, game.purse.get().1 + lumber));
    // both are sent off in one step
    let (mut r, game) = two_builders();
    stop(&game);
    assert_eq!(gives(&mut r, &game), 2);
    // the game gives one back, less what a repair took, and the other man was sent off
    let (mut r, game) = two_builders();
    stop(&game);
    gain(&game, 499, 299);
    assert_eq!(gives(&mut r, &game), 1);
    // the game gives both back
    let (mut r, game) = two_builders();
    stop(&game);
    gain(&game, 1000, 600);
    assert_eq!(gives(&mut r, &game), 0);
}

#[test]
fn a_laden_worker_is_not_sent_for_goods() {
    let (data, game) = level();
    let mut r = ruler(data, &game);
    game.change(4, |m| m.laden = true);
    assert!(!steps(&mut r, &game, STEPS * 4).iter().any(|t| t.starts_with("4 ")));
    game.change(4, |m| m.laden = false);
    assert!(steps(&mut r, &game, 1).iter().any(|t| t.starts_with("4 order 17")));
}

#[test]
fn a_worker_in_the_mine_hears_his_order_when_he_comes_out() {
    let (data, game) = level();
    let mut r = ruler(data, &game);
    steps(&mut r, &game, STEPS);
    for id in 4..=7 {
        game.change(id, |m| (m.order, m.hidden) = (0x19, true));
    }
    game.kill(2);
    let told = steps(&mut r, &game, 200);
    assert!(!told.iter().any(|t| t.contains("builds")), "{told:?}");
    assert!(!r.asks.is_empty());
    for id in 4..=7 {
        game.change(id, |m| (m.order, m.hidden, m.laden) = (0x18, false, true));
    }
    let told = steps(&mut r, &game, 1);
    assert_eq!(told.iter().filter(|t| t.contains("builds 59 54,10")).count(), 1, "{told:?}");
}

#[test]
fn a_worker_keeps_to_what_he_was_sent_for() {
    let (data, game) = level();
    let mut r = ruler(data, &game);
    steps(&mut r, &game, STEPS);
    let cutter = r.errands.iter().find(|(_, e)| e.mine.is_none()).map(|(id, _)| *id).unwrap();
    game.change(cutter, |m| m.digs = true);
    assert!(!steps(&mut r, &game, TURN_BACK / 2).iter().any(|t| t.starts_with(&format!("{cutter} "))), "not at once");
    game.change(cutter, |m| m.laden = true);
    assert!(!steps(&mut r, &game, TURN_BACK).iter().any(|t| t.starts_with(&format!("{cutter} "))), "not with full hands");
    game.change(cutter, |m| m.laden = false);
    let told = steps(&mut r, &game, STEPS * 2);
    assert_eq!(told.iter().filter(|t| **t == format!("{cutter} order 17 1,2 None")).count(), 1, "{told:?}");
}

#[test]
fn workers_the_game_sends_off_when_a_building_falls_are_stopped() {
    let (data, game) = level();
    let mut r = ruler(data, &game);
    steps(&mut r, &game, STEPS);
    game.change(4, |m| m.order = MOVE);
    assert!(!steps(&mut r, &game, 3).iter().any(|t| t.starts_with("4 order 2 ")), "only then");
    game.kill(3);
    game.change(4, |m| m.order = MOVE);
    assert!(steps(&mut r, &game, 1).iter().any(|t| t.starts_with("4 order 2 ")));
}

#[test]
fn a_building_that_refuses_is_named_once() {
    let (data, game) = level();
    game.trains.set(false);
    let mut r = ruler(data, &game);
    steps(&mut r, &game, STEPS * 40);
    assert!(r.counts.refused > 1);
    assert_eq!(r.said.iter().filter(|s| s.contains("does not let building 3")).count(), 1);
}

#[test]
fn a_saved_game_is_taken_up_with_what_is_left() {
    let (data, game) = level();
    game.kill(2);
    game.kill(8);
    // one Grunt far from any post has his place now, and a second one is taken for new
    game.men.borrow_mut().extend([man(60, 1, 1, (20, 20)), man(61, 1, 1, (44, 20))]);
    let (mut r, line) = Ruler::new(&game, data, true).unwrap();
    assert!(line.contains("1 things lost"), "{line}");
    assert_eq!(r.kinds.get(&61), Some(&1));
    assert!(!r.kinds.contains_key(&60));
    let told = steps(&mut r, &game, 300);
    assert!(told.iter().any(|t| t.contains("builds 59 54,10")), "{told:?}");
    assert!(told.iter().any(|t| t.starts_with("60 order 4 40,20")), "{told:?}");
}

#[test]
fn types_go_there_and_back() {
    for kind in (0..=13).chain(32..=50) {
        assert_eq!(second_kind(kind).and_then(first_kind), Some(kind));
    }
    // a human type from an orc building comes out an orc's
    assert_eq!(second_kind_of(0, &man(1, 61, 1, (0, 0))), Some(1));
    assert_eq!(second_kind_of(12, &man(1, 62, 1, (0, 0))), Some(12));
    assert_eq!(second_kind_of(38, &man(1, 3, 1, (0, 0))), Some(65));
}

/// The match's state, from the loading of a map on, with the hooks out: nothing is ever taken.
#[test]
fn nothing_is_taken_without_the_hooks() {
    assert_eq!(map_begins(Some("x\\W1 human01.pud"), false, true, true), None);
    assert_eq!(OWNED.load(Ordering::Acquire), 0);
    assert!(!ACTS.load(Ordering::Acquire));
}

#[test]
fn a_fault_gives_the_sides_back() {
    let (data, game) = level();
    let mut state = State::Waits { data: Box::new(data), saved: false };
    WANTED.store(true, Ordering::Release);
    before_step(&game, &mut state, Some(0));
    assert!(matches!(state, State::Rules(_)));
    assert_eq!(OWNED.load(Ordering::Acquire), 2);
    WANTED.store(false, Ordering::Release);
    before_step(&game, &mut state, Some(0));
    assert!(matches!(state, State::Off));
    assert_eq!((OWNED.load(Ordering::Acquire), game.released.borrow().clone()), (0, vec![1]));
}

/// Places in a stretch of memory laid out as the game's, and its fields written and put back.
#[cfg(target_arch = "x86")]
#[test]
fn the_games_computer_is_kept_quiet_by_its_own_fields_alone() {
    let mut memory = vec![0u8; 0x54_0000];
    let live = Live { base: memory.as_mut_ptr() as usize };
    let mut list = vec![0u8; part::BYTES * 4];
    let list_at = list.as_mut_ptr() as usize;
    unsafe {
        put(live.at(place::UNITS), list_at as u32);
        put(live.at(place::UNIT_COUNT), 4u32);
        put(live.at(place::OWNERS) + 1, 1u8);
        // a barracks at rest, one that trains, a dead man; the fourth place was never used
        for (n, kind, does, state) in [(0, 60u8, 0u16, 0x80u16), (1, 60, 0x10, 0x80), (2, 0, 0, 1)] {
            let u = list_at + n * part::BYTES;
            put(u + part::ID, n as u32 + 7);
            put(u + part::KIND, kind);
            put(u + part::DOES, does);
            put(u + part::STATE, state);
            put(u + part::OWNER, 1u8);
            put(u + part::PROGRESS, 99u16);
            put(u + part::PURPOSE, 3u8);
        }
        put(live.at(place::COMPUTER) + 0x30 + 9, 1u8);
        put(live.at(place::COMPUTER) + 0x60 + 9, 1u8);
        put(live.at(place::GOLD) + 4, 700u32);
        put(live.at(place::GOLD_PRICE) + 60, 70u8);
    }
    let men = live.men();
    assert_eq!(men.iter().map(|m| m.id).collect::<Vec<_>>(), [7, 8]);
    assert!(live.computer(1) && !live.computer(2) && !live.computer(200));
    assert_eq!((live.purse(1), live.price(60)), ((700, 0), (700, 0)));
    let before = memory.clone();
    live.hush(1);
    men.iter().for_each(|m| live.hush_man(m));
    let field = |n: usize, at: usize| unsafe { get::<u16>(list_at + n * part::BYTES + at) };
    assert_eq!([0, 1, 2].map(|n| field(n, part::PROGRESS)), [0, 99, 99], "a building that trains keeps how far it is");
    assert_eq!([0, 1, 2].map(|n| field(n, part::PURPOSE) & 0xFF), [0, 0, 3]);
    let changed: Vec<usize> = (0..memory.len()).filter(|i| memory[*i] != before[*i]).collect();
    let computer = place::COMPUTER + 0x30;
    let words = live.on_the_way(1).map(|at| at - live.base + 1);
    let mut expected = vec![computer, computer + 9, place::REPAIRING + 3];
    expected.extend(words);
    expected.sort_unstable();
    assert_eq!(changed, expected, "player 1's fields, and no other's");
    unsafe { put(live.on_the_way(1)[0], ENOUGH - 1) };
    live.release(1);
    assert!(live.on_the_way(1).iter().all(|at| unsafe { get::<u16>(*at) } == 0));
    live.no_purpose(1 << 2);
    assert_eq!(field(2, part::PURPOSE), 3);
}

/// The places are right in the two newest builds of the game, and the oldest is left alone.
#[test]
#[ignore = "needs the game: W2R_EXES, a list of its programs with ; between"]
fn the_games_routines_are_where_they_should_be() {
    for exe in std::env::var("W2R_EXES").expect("W2R_EXES").split(';') {
        let file = std::fs::read(exe).unwrap();
        let word = |at: usize| u32::from_le_bytes(file[at..at + 4].try_into().unwrap()) as usize;
        let head = word(0x3C);
        let base = word(head + 24 + 28);
        let section = head + 24 + (word(head + 20) & 0xFFFF);
        let (from, on_disk) = (word(section + 12), word(section + 20));
        let read = |at: usize, len: usize| file.get(at.checked_sub(base + from)? + on_disk..)?.get(..len).map(<[u8]>::to_vec);
        let wrong: Vec<usize> = CODE.iter().filter(|one| !crate::mission_log::code_is_there(&[**one], base, read)).map(|one| one.0).collect();
        assert_eq!(wrong.is_empty(), !exe.contains("2818"), "{exe}: {wrong:x?}");
    }
}

/// Every map the converter made: the computer takes its sides and plays a while, with every
/// order carried out at once. `W1R_MAPS` names a folder of maps with data files that hold the plan.
#[test]
#[ignore = "needs the converted maps, which are not in the repository"]
fn every_mission_is_played() {
    let folder = std::env::var("W1R_MAPS").expect("W1R_MAPS");
    let (mut played, mut left) = (0, 0);
    for path in std::fs::read_dir(folder).unwrap().map(|e| e.unwrap().path()).filter(|p| p.extension().is_some_and(|e| e == "pud")) {
        let name = path.file_stem().unwrap().to_str().unwrap().to_string();
        let data = data_of(path.to_str().unwrap()).unwrap();
        if playable(&data).is_err() {
            assert!(name.starts_with("W1 two_") || name == "W1 test", "{name}");
            left += 1;
            continue;
        }
        played += 1;
        let sides = computer_sides(&data);
        let men = data.units.iter().map(|p| man(p.index as u32 + 1, p.w2_kind, p.slot, (p.at.0 as i16, p.at.1 as i16))).collect();
        let game = Fake { computers: vec![1, 2, 3], men: RefCell::new(men), purse: Held::new((50_000, 50_000)), clear: Held::new(true), trains: Held::new(true), ..Fake::default() };
        let (mut r, line) = Ruler::new(&game, data, false).unwrap();
        assert_eq!(r.slots, sides);
        let mut next = 10_000;
        for _ in 0..6_000 {
            r.before(&game, false);
            for told in game.told() {
                let words: Vec<&str> = told.split(' ').collect();
                let id: u32 = words[0].parse().unwrap_or(0);
                match words[1] {
                    "trains" => {
                        let from = game.again(&man(id, 0, 0, (0, 0))).unwrap();
                        next += 1;
                        game.men.borrow_mut().push(man(next, words[2].parse().unwrap(), from.owner, from.at));
                    }
                    "order" if words[2] == "4" => {
                        let at: Vec<i16> = words[3].split(',').map(|n| n.parse().unwrap()).collect();
                        game.change(id, |m| (m.at, m.order) = ((at[0], at[1]), STOP));
                    }
                    _ => {}
                }
            }
            r.after(&game);
        }
        println!("{name}: {line}\n    {}; {:?}", r.mind.line(), r.counts);
    }
    println!("played {played}, left to the game {left}");
    assert!(played >= 24 && left > 0);
}
