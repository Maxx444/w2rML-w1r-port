//! What the plugin decides, kept apart from the calls into the game so that it can be tested on
//! any computer: which map is a Warcraft I map, when the plugin would act, and how the things it
//! reads are written down.

/// The file name at the end of a path, with either kind of slash.
pub fn file_name(path: &str) -> &str {
    path.rsplit(['\\', '/']).next().unwrap_or(path)
}

/// True for a map the port's converter wrote. It names every map `W1 <level>.pud` (`W1 human01.pud`,
/// `W1 fan Lands End 3f2a.pud`), and that name is what the game is given to find the map by. A
/// later version will know its maps from a list the converter writes instead.
pub fn is_w1_map(path: &str) -> bool {
    let name = file_name(path).to_ascii_lowercase();
    name.starts_with("w1 ") && name.ends_with(".pud")
}

/// What the game loads its next map by (since 0.20.1). It has a number beside the chosen map's path, and the
/// path counts only where the number is none of its own maps': the campaigns' missions, the scenarios
/// that come with it, and the ones it plays by itself. For a mission it does not clear the path, which
/// then is still the last map's. So for one of those this gives a text that is no map's path.
pub fn held(number: u16, path: impl FnOnce() -> String) -> String {
    // the same bounds as in the game's routine `LoadMapFile`
    match number {
        0x4AF..=0x4B2 | 0x4C4..=0x4DF | 0x52C8..=0x52E3 | 0x53C6.. => format!("(the game's own map {number:#X})"),
        _ => path(),
    }
}

/// The text at the start of `bytes`, up to its first zero byte. Anything that is not a plain
/// printable character is shown as `?`, so a table that turns out not to be text does no harm.
pub fn text(bytes: &[u8]) -> String {
    bytes.iter().take_while(|&&b| b != 0).map(|&b| if (0x20..0x7F).contains(&b) { b as char } else { '?' }).collect()
}

/// What the plugin found at the start of a match.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Seen {
    /// The map's path as the game holds it, if it could be read.
    pub map: Option<String>,
    /// Whether other machines play in this match, if it could be read.
    pub networked: Option<bool>,
    /// The player's own switch on the options screen.
    pub enabled: bool,
}

impl Seen {
    pub fn w1_map(&self) -> bool {
        self.map.as_deref().is_some_and(is_w1_map)
    }

    /// The plugin acts only when everything is known to be right: the switch is on, the map is
    /// one of the port's, and the match is known to be single player. Anything unknown counts
    /// as a no.
    pub fn would_act(&self) -> bool {
        self.enabled && self.w1_map() && self.networked == Some(false)
    }

    /// One line for the log.
    pub fn line(&self) -> String {
        let map = match &self.map {
            Some(path) if path.is_empty() => "(no map path)".to_string(),
            Some(path) => format!("\"{}\"", file_name(path)),
            None => "(map path not readable)".to_string(),
        };
        let players = match self.networked {
            Some(true) => "multiplayer",
            Some(false) => "single player",
            None => "single player or not: not readable",
        };
        format!(
            "match start: map {map}, {}; {players}; switch {}; may act: {}",
            if self.w1_map() { "a Warcraft I map" } else { "not a Warcraft I map" },
            if self.enabled { "on" } else { "off" },
            if self.would_act() { "yes" } else { "no" },
        )
    }
}

/// What could be found of a Town Hall the map placed, at one moment of the match.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Hall {
    /// Units could not be listed at all, and why.
    Unlisted(&'static str),
    /// Units could be listed and no hall was among those the player may know about.
    Missing,
    Found { type_id: u32, owner: u32, hit_points: u32 },
}

/// One line for the log: what a hall's full hit points are in the game's table at this moment,
/// and what a hall standing on the map has. On one of the port's maps a Town Hall has 2500
/// (Warcraft I's); the game's own is 1200. Whether the two numbers are already Warcraft I's at
/// the start of a match tells how early a plugin would have to act to put Warcraft II's back.
pub fn hall_line(moment: &str, full: Option<u16>, hall: &Hall) -> String {
    let table = match full {
        Some(n) => format!("{n}"),
        None => "not readable".to_string(),
    };
    let placed = match hall {
        Hall::Unlisted(why) => format!("no unit can be listed ({why})"),
        Hall::Missing => "units can be listed, and no hall is among them".to_string(),
        Hall::Found { type_id, owner, hit_points } => format!("{hit_points} (unit type {type_id}, player {owner})"),
    };
    format!("hit points at {moment}: a hall's full hit points in the game's table: {table}; a hall standing on the map: {placed}")
}

/// What was read of one of the game's named tables, as text for the probe file: the name, how the
/// read went, and the bytes in rows of sixteen with their place in front.
pub fn dump(name: &str, outcome: &str, bytes: &[u8]) -> String {
    let mut out = format!("{name}: {outcome}, {} bytes\n", bytes.len());
    for (row, chunk) in bytes.chunks(16).enumerate() {
        let hex: Vec<String> = chunk.iter().map(|b| format!("{b:02X}")).collect();
        out.push_str(&format!("  {:04X}  {:<47}  {}\n", row * 16, hex.join(" "), text_row(chunk)));
    }
    out
}

/// How many cards the game's card table has: one a unit type (110) and ten more (the build menus
/// and the like). Read in the probe files of 2026-12-03 and 2026-12-05: the 120 entries end where
/// the table of card pictures begins.
pub const CARDS: usize = 120;
/// A card's entry in the table: how many buttons, and where they are.
pub const CARD_ENTRY_BYTES: usize = 8;
pub const BUTTON_BYTES: usize = 24;
/// No card seen has more than twelve buttons. An entry that claims more than this is taken to be
/// something else, and is not followed.
pub const MOST_BUTTONS: u32 = 32;

/// One card of the game's card table, with every entry that points at it. Unit types share
/// cards (the Footman's is also the Ballista's), so the buttons are written down once.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Card {
    pub buttons: u32,
    /// Where the buttons are, as the running game has it.
    pub at: u32,
    /// The entries that name this card, lowest first. Never empty.
    pub entries: Vec<usize>,
}

impl Card {
    /// False for an entry without buttons, or one whose numbers cannot be a card's.
    pub fn followed(&self) -> bool {
        self.buttons > 0 && self.buttons <= MOST_BUTTONS && self.at != 0
    }

    pub fn bytes(&self) -> usize {
        self.buttons as usize * BUTTON_BYTES
    }

    /// The head of the card's part of the probe file, in the shape `dump` takes: a name and what
    /// was read. `outcome` is how the read of its buttons went.
    pub fn head(&self, outcome: &str) -> (String, String) {
        let shared: Vec<String> = self.entries[1..].iter().map(|n| n.to_string()).collect();
        let also = if shared.is_empty() { String::new() } else { format!(", also the card of {}", shared.join(" ")) };
        (format!("Card {}", self.entries[0]), format!("{} buttons at 0x{:08X}{also}; {outcome}", self.buttons, self.at))
    }
}

/// The different cards in what was read of the card table, in the order they first appear.
/// Entries the read did not reach are left out.
pub fn cards(table: &[u8]) -> Vec<Card> {
    let mut found: Vec<Card> = Vec::new();
    for (n, entry) in table.as_chunks::<CARD_ENTRY_BYTES>().0.iter().take(CARDS).enumerate() {
        let buttons = u32::from_le_bytes([entry[0], entry[1], entry[2], entry[3]]);
        let at = u32::from_le_bytes([entry[4], entry[5], entry[6], entry[7]]);
        match found.iter_mut().find(|c| c.buttons == buttons && c.at == at) {
            Some(card) => card.entries.push(n),
            None => found.push(Card { buttons, at, entries: vec![n] }),
        }
    }
    found
}

fn text_row(chunk: &[u8]) -> String {
    chunk.iter().map(|&b| if (0x20..0x7F).contains(&b) { b as char } else { '.' }).collect()
}

/// How many looks the game keeps: one a unit type (110) and seventeen more, among them the
/// workers with a load. Traced in the game's program on 2026-12-05 (`docs/formats.md`, "How the
/// game keeps and picks a unit's look"); the probe is there to confirm it in a running game.
pub const LOOKS: usize = 127;
/// Places in the game's program, counted from where it is loaded: the same in builds
/// 1.0.2.2818, 1.0.2.3110 and 1.0.2.3117, the `plugin.json` names (every place in the program that
/// uses one of them was matched file against file on 2026-12-10 and again on 2026-12-16, and
/// the data part did not move). The table of the looks' sprites, four bytes each.
pub const LOOK_TABLE_AT: usize = 0x0051_D3B0;
/// Which file each look is, two bytes each: the looks that are the same on every tileset.
pub const COMMON_LOOKS_AT: usize = 0x0051_7208;
/// One byte: whether the looks of that list have been loaded in this run of the game.
pub const LOOKS_LOADED_AT: usize = 0x0051_D624;
/// Where the list of the tileset's own looks is, four bytes; nothing between matches.
pub const TILESET_LOOKS_AT: usize = 0x0051_D628;
/// A sprite file's head: how many frames, and the width and height of its canvas.
pub const SPRITE_HEAD_BYTES: usize = 6;

/// The looks of a worker with a load, with the file number the trace says each has in the list.
pub const LOADED_WORKERS: [(usize, &str, u16); 4] =
    [(0x6E, "Peasant with lumber", 0x462), (0x6F, "Peon with lumber", 0x463), (0x70, "Peasant with gold", 0x464), (0x71, "Peon with gold", 0x465)];

/// A two-byte or four-byte number out of a table read whole; nothing if the table is too short.
fn word(table: &[u8], n: usize) -> Option<u16> {
    table.get(n * 2..n * 2 + 2).map(|b| u16::from_le_bytes([b[0], b[1]]))
}

pub fn pointer(table: &[u8], n: usize) -> Option<u32> {
    table.get(n * 4..n * 4 + 4).map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
}

/// What a list says of a look: no file, a file of its own, or the file of an earlier look.
fn listed(list: Option<&[u8]>, look: usize) -> String {
    match list.and_then(|l| word(l, look)) {
        None => "not read".to_string(),
        Some(0xFFFF) => "none".to_string(),
        Some(w) if w & 0x8000 != 0 => format!("0x{:03X} (shared with an earlier look)", w & 0x7FFF),
        Some(w) => format!("0x{w:03X}"),
    }
}

/// One line for a look that has a sprite: where the sprite is, what the two lists say of it,
/// and the sprite's head if it could be read.
pub fn look_line(look: usize, at: u32, common: Option<&[u8]>, tileset: Option<&[u8]>, head: Option<&[u8]>) -> String {
    let sprite = match head {
        Some(h) if h.len() >= SPRITE_HEAD_BYTES => {
            format!("{} frames of {} x {}", u16::from_le_bytes([h[0], h[1]]), u16::from_le_bytes([h[2], h[3]]), u16::from_le_bytes([h[4], h[5]]))
        }
        _ => "sprite not readable".to_string(),
    };
    format!("- look {look} (0x{look:02X}): sprite at 0x{at:08X}, {sprite}; file in the common list {}, in the tileset's {}\n", listed(common, look), listed(tileset, look))
}

/// Whether the common list names the loaded workers' looks as the trace of the program says.
/// One line for the probe file.
pub fn loaded_workers_line(common: Option<&[u8]>) -> String {
    let Some(list) = common else {
        return "Loaded workers: the common list was not read, so nothing is confirmed.\n".to_string();
    };
    let mut wrong: Vec<String> = Vec::new();
    for (look, what, file) in LOADED_WORKERS {
        match word(list, look) {
            Some(w) if w & 0x7FFF == file => {}
            Some(w) => wrong.push(format!("look 0x{look:02X} ({what}) has file 0x{w:04X}, not 0x{file:03X}")),
            None => wrong.push(format!("look 0x{look:02X} ({what}) is past the end of the list")),
        }
    }
    if wrong.is_empty() {
        "Loaded workers: looks 0x6E to 0x71 have the files 0x462 to 0x465, as traced in the program.\n".to_string()
    } else {
        format!("Loaded workers: NOT as traced in the program: {}.\n", wrong.join("; "))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_ports_maps_are_known_by_name() {
        assert!(is_w1_map(r"C:\Games\Warcraft II\x86\Maps\0 Warcraft I port\W1 human01.pud"));
        assert!(is_w1_map("Maps/0 Warcraft I fan levels/w1 fan Lands End 3f2a.PUD"));
        assert!(is_w1_map("W1 one_f01 start 2.pud"));
        assert!(!is_w1_map(r"C:\Games\Warcraft II\x86\Maps\Garden of War.pud"));
        assert!(!is_w1_map(r"Maps\W1 notes.txt"));
        assert!(!is_w1_map(r"Maps\W1human01.pud"));
        assert!(!is_w1_map(""));
        // a folder called "W1 ..." does not make its maps Warcraft I maps
        assert!(!is_w1_map(r"Maps\W1 stuff\Garden of War.pud"));
    }

    /// A Warcraft II mission after one of the port's maps, whose path the game still holds (seq 463).
    #[test]
    fn a_path_left_from_the_match_before_is_not_the_map() {
        let left = || r"Maps\0 Warcraft I port\W1 orc03.pud".to_string();
        for own in [0x4AF, 0x4B2, 0x4C4, 0x4DF, 0x52C8, 0x52CF, 0x52E3, 0x53C6, 0x53CD, 0x53DD, u16::MAX] {
            let map = held(own, left);
            assert!(!is_w1_map(&map) && crate::campaign::Mission::of_map(&map).is_none(), "{own:#X}");
            assert!(!Seen { map: Some(map), networked: Some(false), enabled: true }.would_act());
        }
        for none in [0, 1, 0x4AE, 0x4B3, 0x4C3, 0x4E0, 0x52C7, 0x52E4, 0x53C5] {
            assert_eq!(held(none, left), left(), "{none:#X}");
        }
    }

    #[test]
    fn it_acts_only_when_everything_is_known_to_be_right() {
        let good = Seen { map: Some(r"Maps\W1 human01.pud".into()), networked: Some(false), enabled: true };
        assert!(good.would_act());
        assert!(!Seen { enabled: false, ..good.clone() }.would_act());
        assert!(!Seen { networked: Some(true), ..good.clone() }.would_act());
        assert!(!Seen { networked: None, ..good.clone() }.would_act());
        assert!(!Seen { map: Some(r"Maps\Garden of War.pud".into()), ..good.clone() }.would_act());
        assert!(!Seen { map: None, ..good.clone() }.would_act());
    }

    #[test]
    fn the_log_line_says_what_was_found() {
        let line = Seen { map: Some(r"Maps\0 Warcraft I port\W1 human01.pud".into()), networked: Some(false), enabled: true }.line();
        assert!(line.contains("\"W1 human01.pud\"") && line.contains("a Warcraft I map") && line.contains("may act: yes"), "{line}");
        let line = Seen { map: None, networked: None, enabled: true }.line();
        assert!(line.contains("not readable") && line.contains("may act: no"), "{line}");
        assert!(line.len() < 512, "a log line may be 512 bytes at most");
    }

    #[test]
    fn text_stops_at_the_first_zero_and_hides_what_is_not_text() {
        assert_eq!(text(b"Maps\\a.pud\0junk"), "Maps\\a.pud");
        assert_eq!(text(&[b'a', 0x01, b'b', 0xFF, 0, b'c']), "a?b?");
        assert_eq!(text(&[]), "");
    }

    #[test]
    fn the_hall_line_tells_the_three_cases_apart() {
        let found = hall_line("match start", Some(2500), &Hall::Found { type_id: 74, owner: 0, hit_points: 2500 });
        assert!(found.contains("table: 2500") && found.contains("2500 (unit type 74, player 0)"), "{found}");
        let early = hall_line("match start", Some(1200), &Hall::Unlisted("the game says no match is running"));
        assert!(early.contains("table: 1200") && early.contains("no unit can be listed (the game says no match is running)"), "{early}");
        let none = hall_line("the first frame", None, &Hall::Missing);
        assert!(none.contains("not readable") && none.contains("no hall is among them"), "{none}");
        assert!(found.len() < 512 && early.len() < 512);
    }

    #[test]
    fn a_dump_shows_rows_of_sixteen() {
        let bytes: Vec<u8> = (0..20).collect();
        let out = dump("AllowedUnits", "read", &bytes);
        let lines: Vec<&str> = out.lines().collect();
        assert_eq!(lines[0], "AllowedUnits: read, 20 bytes");
        assert!(lines[1].starts_with("  0000  00 01 02 03"));
        assert!(lines[2].starts_with("  0010  10 11 12 13"));
        assert_eq!(lines.len(), 3);
        assert_eq!(dump("Gone", "not found", &[]), "Gone: not found, 0 bytes\n");
    }

    fn entry(buttons: u32, at: u32) -> [u8; 8] {
        let mut e = [0u8; 8];
        e[..4].copy_from_slice(&buttons.to_le_bytes());
        e[4..].copy_from_slice(&at.to_le_bytes());
        e
    }

    #[test]
    fn shared_cards_are_listed_once_with_all_their_entries() {
        // entries 0 and 2 share a card, 1 has its own, 3 has no buttons, 4 cannot be a card
        let table: Vec<u8> = [entry(10, 0x0054_6BA0), entry(8, 0x0054_6F90), entry(10, 0x0054_6BA0), entry(0, 0), entry(70_000, 0x10)].concat();
        let found = cards(&table);
        assert_eq!(found.len(), 4);
        assert_eq!(found[0], Card { buttons: 10, at: 0x0054_6BA0, entries: vec![0, 2] });
        assert!(found[0].followed() && found[1].followed());
        assert_eq!(found[0].bytes(), 240);
        assert!(!found[2].followed(), "no buttons");
        assert!(!found[3].followed(), "more buttons than a card can have");
        assert_eq!(found[0].head("read"), ("Card 0".to_string(), "10 buttons at 0x00546BA0, also the card of 2; read".to_string()));
        assert_eq!(found[1].head("not readable"), ("Card 1".to_string(), "8 buttons at 0x00546F90; not readable".to_string()));
        // the part of the file a card gets reads like a table's
        let (name, outcome) = found[1].head("read");
        assert_eq!(dump(&name, &outcome, &[0; 4]).lines().next(), Some("Card 1: 8 buttons at 0x00546F90; read, 4 bytes"));
    }

    #[test]
    fn only_the_tables_own_entries_are_cards() {
        // a read that ends inside an entry, and one that runs on past the table
        assert_eq!(cards(&[1, 0, 0, 0, 5, 0]).len(), 0);
        let long: Vec<u8> = (0..CARDS as u32 + 30).flat_map(|n| entry(1, 0x1000 + n * 24)).collect();
        let found = cards(&long);
        assert_eq!(found.len(), CARDS);
        assert_eq!(found.last().map(|c| c.entries.clone()), Some(vec![CARDS - 1]));
    }

    fn list(words: &[(usize, u16)]) -> Vec<u8> {
        let mut out = vec![0xFFu8; LOOKS * 2];
        for (look, w) in words {
            out[look * 2..look * 2 + 2].copy_from_slice(&w.to_le_bytes());
        }
        out
    }

    #[test]
    fn a_look_is_written_with_its_sprite_and_what_the_lists_say() {
        let common = list(&[(2, 0x417), (0x70, 0x464), (0x71, 0x8464)]);
        let head = [65, 0, 72, 0, 72, 0];
        assert_eq!(
            look_line(0x70, 0x0A1B_2C3D, Some(&common), None, Some(&head)),
            "- look 112 (0x70): sprite at 0x0A1B2C3D, 65 frames of 72 x 72; file in the common list 0x464, in the tileset's not read\n"
        );
        let line = look_line(0x71, 0x10, Some(&common), Some(&common[..4]), None);
        assert!(line.contains("sprite not readable"), "{line}");
        assert!(line.contains("common list 0x464 (shared with an earlier look)"), "{line}");
        assert!(line.contains("in the tileset's not read"), "a list that ends early: {line}");
        assert!(look_line(5, 0x10, Some(&common), Some(&common), Some(&head[..4])).contains("sprite not readable; file in the common list none, in the tileset's none"));
        assert_eq!(pointer(&[1, 2, 3, 4, 5, 6, 7, 8], 1), Some(0x0807_0605));
        assert_eq!(pointer(&[1, 2, 3, 4, 5, 6, 7], 1), None);
    }

    #[test]
    fn the_loaded_workers_are_confirmed_only_when_all_four_match() {
        let right = list(&[(0x6E, 0x462), (0x6F, 0x463), (0x70, 0x464), (0x71, 0x8465)]);
        assert!(loaded_workers_line(Some(&right)).starts_with("Loaded workers: looks 0x6E to 0x71 have the files"));
        let wrong = list(&[(0x6E, 0x462), (0x6F, 0x463), (0x70, 0x464)]);
        let line = loaded_workers_line(Some(&wrong));
        assert!(line.contains("NOT as traced") && line.contains("look 0x71 (Peon with gold) has file 0xFFFF, not 0x465"), "{line}");
        assert!(loaded_workers_line(Some(&right[..0x70 * 2])).contains("look 0x70 (Peasant with gold) is past the end of the list"));
        assert!(loaded_workers_line(None).contains("nothing is confirmed"));
        // the four looks lie inside the table
        assert!(LOADED_WORKERS.iter().all(|(look, _, _)| *look < LOOKS));
    }
}
