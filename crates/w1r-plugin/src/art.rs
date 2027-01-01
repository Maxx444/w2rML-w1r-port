//! Warcraft I's own pictures on the port's menu screens (since 0.13.0): its logo, the sides'
//! emblems, its buttons, the war rooms and the missions' maps.
//!
//! **None of them is in the plugin, and nothing is copied.** They are read where they lie, out of
//! the player's own Warcraft I Remastered (`x86\Data`), and Warcraft II's logo beside them out
//! of the game's. Where a picture is in a bigger one, the game's own description (`.json`) says where.
//! Without Warcraft I on the computer the screens are as before, words and buttons.
//!
//! The files are big (Warcraft I's maps are 7510 x 5510, 165 MB as pixels, more than a 32-bit game
//! has to spare), so a thread of the plugin's reads them a row at a time and keeps only what is
//! shown, made smaller. A group of pictures is read when the screen before the one that shows them
//! is up. The thread calls nothing of the game's or the loader's; textures are made of its pictures
//! in `menu.rs`, on the game's thread, when they are first drawn.

use crate::campaign::{Mission, Side, MISSIONS, SIDES};
use std::io::{BufReader, Read};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::Mutex;
use w2r_formats::json::{self, Value};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Picture {
    /// The ground of every screen but the briefings'.
    Backdrop,
    /// The line under a heading.
    Banner,
    /// Warcraft I's name, and Warcraft II's.
    Logo,
    TheirLogo,
    /// A side's emblem, dark as it is, or lit as with the mouse on it.
    Emblem(Side, Light),
    /// The two names darkened: Warcraft I has no such pictures, so they are made of the others.
    DarkLogo,
    DarkTheirLogo,
    /// A button as it is, with the mouse on it, and pressed.
    Button(Look),
    /// The room the briefings are given in.
    Room(Side),
    Map(Mission),
    /// The frames of the list of missions, of what is told beside it, and of the goals. They are
    /// drawn in nine pieces, so that their edges keep their width (`menu::nine`).
    Frame(Frame),
    /// The bar beside the list.
    Bar(Bar, Light),
    /// A dark, see-through ground for words over a picture.
    Shade,
    /// Nothing to see: for a place that can be pressed.
    Clear,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Light {
    Dark,
    Lit,
}

pub const LIGHTS: [Light; 2] = [Light::Dark, Light::Lit];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Frame {
    List,
    Beside,
    Goals,
    /// Around a briefing's text.
    Scroll,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Bar {
    Up,
    Down,
    Track,
    Thumb,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Look {
    Normal,
    Under,
    Down,
}

pub const LOOKS: [Look; 3] = [Look::Normal, Look::Under, Look::Down];

/// Pictures that are read together.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Group {
    Signs,
    Maps,
    Room(Side),
}

#[derive(Clone, Debug, PartialEq)]
enum Store {
    /// Red, green, blue and how solid, for each pixel.
    Full(Vec<u8>),
    /// How solid only: a drawing in one colour. A quarter of the room.
    Lines(Vec<u8>),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Pixels {
    pub wide: u32,
    pub high: u32,
    store: Store,
}

/// The colour Warcraft I's maps are drawn in.
const LINES: [u8; 3] = [210, 210, 240];
const SHADE: [u8; 4] = [14, 10, 8, 200];

impl Pixels {
    /// The pixels as the game takes them.
    pub fn rgba(self) -> Vec<u8> {
        match self.store {
            Store::Full(rgba) => rgba,
            Store::Lines(solid) => solid.into_iter().flat_map(|a| [LINES[0], LINES[1], LINES[2], a]).collect(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rect {
    pub x: u32,
    pub y: u32,
    pub w: u32,
    pub h: u32,
}

/// How a piece is kept.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tone {
    AsItIs,
    /// As a drawing in one colour.
    Lines,
    /// Darkened, and with little colour.
    Dimmed,
}

/// A colour darkened as Warcraft I's emblems are without the mouse on them, though less, so that
/// the words can be read.
fn dimmed([r, g, b]: [u8; 3]) -> [u8; 3] {
    let grey = (u32::from(r) * 3 + u32::from(g) * 6 + u32::from(b)) / 10;
    [r, g, b].map(|colour| ((u32::from(colour) + grey) * 9 / 40) as u8)
}

/// A piece to cut out: where it is, how many of its pixels become one (across and down), and how
/// it is kept.
#[derive(Clone, Copy, Debug)]
pub struct Piece {
    pub from: Rect,
    pub shrink: u32,
    pub tone: Tone,
}

/// One piece while the rows go by.
struct Cutting {
    piece: Piece,
    wide: u32,
    high: u32,
    /// The colours, each times how solid it is, and how solid, summed up for the row being made.
    sums: Vec<[u32; 4]>,
    made: Vec<u8>,
}

impl Cutting {
    fn row(&mut self, y: u32, row: &[u8]) {
        let (Rect { x, y: top, .. }, n) = (self.piece.from, self.piece.shrink);
        if y < top || y >= top + self.high * n {
            return;
        }
        let row = &row[x as usize * 4..(x + self.wide * n) as usize * 4];
        for (pixels, sum) in row.chunks_exact(n as usize * 4).zip(&mut self.sums) {
            for p in pixels.as_chunks::<4>().0 {
                let a = u32::from(p[3]);
                for (sum, colour) in sum.iter_mut().zip(&p[..3]) {
                    *sum += u32::from(*colour) * a;
                }
                sum[3] += a;
            }
        }
        if (y - top) % n == n - 1 {
            for sum in &mut self.sums {
                let [r, g, b, a] = std::mem::take(sum);
                let solid = (a / (n * n)) as u8;
                let [r, g, b] = [r, g, b].map(|colour| colour.checked_div(a).unwrap_or(0) as u8);
                match self.piece.tone {
                    Tone::Lines => self.made.push(solid),
                    Tone::AsItIs => self.made.extend([r, g, b, solid]),
                    Tone::Dimmed => {
                        self.made.extend(dimmed([r, g, b]));
                        self.made.push(solid);
                    }
                }
            }
        }
    }
}

/// Cuts pieces out of a PNG of 8 bits a colour with transparency, a row at a time, and stops after
/// the last row that is wanted.
pub fn cut(file: impl Read + std::io::Seek, pieces: &[Piece], stop: &AtomicBool) -> Result<Vec<Pixels>, String> {
    let mut reader = png::Decoder::new(BufReader::with_capacity(1 << 18, file)).read_info().map_err(|why| why.to_string())?;
    let info = reader.info();
    if info.color_type != png::ColorType::Rgba || info.bit_depth != png::BitDepth::Eight || info.interlaced {
        return Err("it is not the kind of picture this version knows".to_string());
    }
    let size = (info.width, info.height);
    let mut cuttings = Vec::new();
    for piece in pieces {
        let (from, n) = (piece.from, piece.shrink);
        let inside = |at: u32, length: u32, most: u32| at.checked_add(length).is_some_and(|end| end <= most);
        if n == 0 || n > 16 || !inside(from.x, from.w, size.0) || !inside(from.y, from.h, size.1) || from.w < n || from.h < n {
            return Err("a picture is not where its description says".to_string());
        }
        let (wide, high) = (from.w / n, from.h / n);
        cuttings.push(Cutting { piece: *piece, wide, high, sums: vec![[0; 4]; wide as usize], made: Vec::with_capacity((wide * high) as usize * if piece.tone == Tone::Lines { 1 } else { 4 }) });
    }
    let last = pieces.iter().map(|p| p.from.y + p.from.h).max().unwrap_or(0);
    for y in 0..last {
        if stop.load(Ordering::Relaxed) {
            return Err("it was stopped".to_string());
        }
        let row = reader.next_row().map_err(|why| why.to_string())?.ok_or("it ends too early")?;
        cuttings.iter_mut().for_each(|cutting| cutting.row(y, row.data()));
    }
    Ok(cuttings.into_iter().map(|c| Pixels { wide: c.wide, high: c.high, store: if c.piece.tone == Tone::Lines { Store::Lines(c.made) } else { Store::Full(c.made) } }).collect())
}

/// Where a picture is inside a bigger one, by the description that lies beside it.
fn frame(description: &Value, name: &str) -> Option<Rect> {
    let at = description.get("frames")?.get(name)?.get("frame")?;
    let number = |key: &str| at.get(key)?.as_number()?.as_u64()?.try_into().ok();
    Some(Rect { x: number("x")?, y: number("y")?, w: number("w")?, h: number("h")? })
}

/// The size a PNG says it has.
fn size_of(file: &Path) -> Option<Rect> {
    let mut head = [0u8; 24];
    std::fs::File::open(file).ok()?.read_exact(&mut head).ok()?;
    let number = |at: usize| u32::from_be_bytes([head[at], head[at + 1], head[at + 2], head[at + 3]]);
    (head[12..16] == *b"IHDR").then(|| Rect { x: 0, y: 0, w: number(16), h: number(20) })
}

/// The pictures to read from one file: what each is, its name in the description, how much smaller.
type Wants = Vec<(Picture, String, u32)>;

/// The files of a group, in Warcraft I's folder of data and Warcraft II's.
fn files(group: Group, w1: &Path, w2: &Path) -> Vec<(PathBuf, Wants)> {
    match group {
        Group::Signs => {
            let emblem = |side: Side, light: Light| (Picture::Emblem(side, light), format!("factionlogo_{}{}", side.key(), if light == Light::Lit { "_hovered" } else { "" }), 2);
            let button = |look: Look| {
                let name = match look {
                    Look::Normal => "large",
                    Look::Under => "large_hovered",
                    Look::Down => "large_active",
                };
                (Picture::Button(look), name.to_string(), 1)
            };
            let frame = |frame: Frame, name: &str| (Picture::Frame(frame), name.to_string(), 1);
            let bar = |bar: Bar, light: Light, name: &str| (Picture::Bar(bar, light), format!("{name}{}", if light == Light::Lit { "_hovered" } else { "" }), 1);
            let mut widgets = LOOKS.map(button).to_vec();
            for light in LIGHTS {
                widgets.extend([bar(Bar::Up, light, "scroll_up"), bar(Bar::Down, light, "scroll_down"), bar(Bar::Thumb, light, "scrollbar_cursor")]);
            }
            widgets.push(bar(Bar::Track, Light::Dark, "scroll_v"));
            let mut graphics = vec![(Picture::Logo, "logo_main".into(), 2), (Picture::DarkLogo, "logo_main".into(), 2), (Picture::Banner, "title_banner".into(), 1)];
            graphics.extend(SIDES.into_iter().flat_map(|side| LIGHTS.map(|light| emblem(side, light))));
            graphics.extend([frame(Frame::List, "frame_small01"), frame(Frame::Beside, "frame_paper01"), frame(Frame::Goals, "frame_small03"), frame(Frame::Scroll, "frame_textscroll")]);
            vec![
                (w1.join("skins/Modern_Widgets.png"), widgets),
                (w1.join("skins/Modern_Graphics.png"), graphics),
                (w2.join("skins/Modern_Graphics.png"), vec![(Picture::TheirLogo, "logo_main".into(), 2), (Picture::DarkTheirLogo, "logo_main".into(), 2)]),
                (w1.join("hd/backgrounds/FE_Background.png"), vec![(Picture::Backdrop, String::new(), 2)]),
            ]
        }
        Group::Maps => {
            let maps = SIDES.into_iter().flat_map(|side| (1..=MISSIONS).map(move |number| Mission { side, number }));
            vec![(w1.join("skins/Maps.png"), maps.map(|m| (Picture::Map(m), format!("{}_m{}", m.side.key(), m.number), 2)).collect())]
        }
        // the whole picture: it has no description
        Group::Room(side) => vec![(w1.join(if side == Side::Human { "skins/hwaroom_hd.png" } else { "skins/owaroom_hd.png" }), vec![(Picture::Room(side), String::new(), 3)])],
    }
}

fn read(file: &Path, wants: &Wants, stop: &AtomicBool) -> Result<Vec<(Picture, Pixels)>, String> {
    let whole = wants.iter().all(|(_, name, _)| name.is_empty());
    let description = if whole {
        None
    } else {
        let bytes = std::fs::read(file.with_extension("json")).map_err(|_| "its description could not be read")?;
        Some(json::parse(bytes.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(&bytes)).map_err(|_| "its description could not be understood")?)
    };
    let mut pieces = Vec::new();
    for (picture, name, shrink) in wants {
        let from = match &description {
            Some(description) => frame(description, name).ok_or_else(|| format!("its description has no {name}"))?,
            None => size_of(file).ok_or("it could not be read")?,
        };
        let tone = match picture {
            Picture::Map(_) => Tone::Lines,
            Picture::DarkLogo | Picture::DarkTheirLogo => Tone::Dimmed,
            _ => Tone::AsItIs,
        };
        pieces.push(Piece { from, shrink: *shrink, tone });
    }
    let opened = std::fs::File::open(file).map_err(|_| "it could not be opened")?;
    Ok(wants.iter().map(|(picture, _, _)| *picture).zip(cut(opened, &pieces, stop)?).collect())
}

// ---------------------------------------------------------------- what is read, and when

static STOP: AtomicBool = AtomicBool::new(false);
static ON: AtomicBool = AtomicBool::new(false);
/// Counts up whenever other pictures are there than before, so that a screen is laid out again.
static STAGE: AtomicU32 = AtomicU32::new(0);
static ASKED: Mutex<Vec<Group>> = Mutex::new(Vec::new());
static READY: Mutex<Vec<(Picture, Pixels)>> = Mutex::new(Vec::new());
static THREADS: Mutex<Vec<std::thread::JoinHandle<()>>> = Mutex::new(Vec::new());

fn lock<T>(what: &'static Mutex<T>) -> std::sync::MutexGuard<'static, T> {
    what.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
}

fn say(text: &str) {
    crate::journal::note(crate::journal::Area::Plugin, text);
}

/// Whether the screens are to have pictures.
pub fn set(on: bool) {
    if ON.swap(on, Ordering::AcqRel) != on {
        STAGE.fetch_add(1, Ordering::AcqRel);
    }
}

pub fn on() -> bool {
    ON.load(Ordering::Acquire)
}

pub fn stage() -> u32 {
    STAGE.load(Ordering::Acquire)
}

/// Something about the pictures changed that a screen's layout goes by.
pub fn changed() {
    STAGE.fetch_add(1, Ordering::AcqRel);
}

/// Has a group read, once in a run of the game.
pub fn want(group: Group) {
    if !on() || STOP.load(Ordering::Acquire) {
        return;
    }
    {
        let mut asked = lock(&ASKED);
        if asked.contains(&group) {
            return;
        }
        asked.push(group);
    }
    let work = move || {
        let Some(w1) = crate::briefing::w1_data() else {
            return say("menu pictures: none, Warcraft I Remastered was not found on this computer");
        };
        let w2 = crate::game_folder().unwrap_or_default().join("Data");
        for (file, wants) in files(group, &w1, &w2) {
            let began = std::time::Instant::now();
            let name = file.file_name().unwrap_or_default().to_string_lossy().into_owned();
            match read(&file, &wants, &STOP) {
                Ok(read) => {
                    say(&format!("menu pictures: {} read from {name} in {} ms", read.len(), began.elapsed().as_millis()));
                    lock(&READY).extend(read);
                    changed();
                }
                Err(why) => say(&format!("menu pictures: none from {name}: {why}")),
            }
        }
    };
    let quiet = move || drop(std::panic::catch_unwind(work));
    if let Ok(thread) = std::thread::Builder::new().name("w1r-port pictures".into()).spawn(quiet) {
        lock(&THREADS).push(thread);
    }
}

/// Whether a picture is read and waits to be made a texture.
pub fn waits(picture: Picture) -> bool {
    matches!(picture, Picture::Shade | Picture::Clear) || lock(&READY).iter().any(|(it, _)| *it == picture)
}

/// Hands a picture's pixels over, for its texture. They are not kept.
pub fn take(picture: Picture) -> Option<Pixels> {
    let plain = |colour: [u8; 4]| Some(Pixels { wide: 4, high: 4, store: Store::Full(colour.repeat(16)) });
    match picture {
        Picture::Shade => return plain(SHADE),
        Picture::Clear => return plain([0; 4]),
        _ => {}
    }
    let mut ready = lock(&READY);
    let at = ready.iter().position(|(it, _)| *it == picture)?;
    Some(ready.swap_remove(at).1)
}

/// The plugin is going: the threads end first, since their program goes with it.
pub fn ends() {
    STOP.store(true, Ordering::Release);
    let threads: Vec<_> = lock(&THREADS).drain(..).collect();
    threads.into_iter().for_each(|thread| drop(thread.join()));
    lock(&READY).clear();
    // the plugin may be loaded again into the same run
    lock(&ASKED).clear();
    STOP.store(false, Ordering::Release);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A picture of 8 x 6: red grows across, green down, the right half see-through.
    fn png() -> Vec<u8> {
        let mut bytes = Vec::new();
        let mut encoder = png::Encoder::new(&mut bytes, 8, 6);
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_depth(png::BitDepth::Eight);
        let pixels: Vec<u8> = (0..6u8).flat_map(|y| (0..8u8).flat_map(move |x| [x * 10, y * 10, 7, if x < 4 { 255 } else { 0 }])).collect();
        encoder.write_header().unwrap().write_image_data(&pixels).unwrap();
        bytes
    }

    fn piece(x: u32, y: u32, w: u32, h: u32, shrink: u32, tone: Tone) -> Piece {
        Piece { from: Rect { x, y, w, h }, shrink, tone }
    }

    #[test]
    fn pieces_are_cut_out_and_made_smaller() {
        let go = AtomicBool::new(false);
        let cut = |pieces: &[Piece]| cut(std::io::Cursor::new(png()), pieces, &go);
        let made = cut(&[piece(1, 2, 2, 1, 1, Tone::AsItIs), piece(2, 0, 4, 5, 2, Tone::AsItIs), piece(2, 0, 4, 4, 4, Tone::Lines), piece(2, 4, 1, 1, 1, Tone::Dimmed)]).unwrap();
        assert_eq!(made[0].clone().rgba(), [10, 20, 7, 255, 20, 20, 7, 255]);
        // two by two: the mean, with a see-through pixel's colour left out; an odd row is dropped
        assert_eq!((made[1].wide, made[1].high), (2, 2));
        assert_eq!(made[1].clone().rgba(), [25, 5, 7, 255, 0, 0, 0, 0, 25, 25, 7, 255, 0, 0, 0, 0]);
        // half of it is solid
        assert_eq!(made[2].clone().rgba(), [210, 210, 240, 127]);
        // 20, 40, 7 is 30 as a grey: half way there, and less than half as bright
        assert_eq!(made[3].clone().rgba(), [11, 15, 8, 255]);
    }

    #[test]
    fn what_is_not_there_is_refused() {
        let go = AtomicBool::new(false);
        for wrong in [piece(4, 0, 5, 1, 1, Tone::AsItIs), piece(0, 6, 1, 1, 1, Tone::AsItIs), piece(u32::MAX, 0, 2, 1, 1, Tone::AsItIs), piece(0, 0, 1, 1, 2, Tone::AsItIs), piece(0, 0, 1, 1, 0, Tone::AsItIs)] {
            assert!(cut(std::io::Cursor::new(png()), &[wrong], &go).is_err(), "{wrong:?}");
        }
        assert!(cut(std::io::Cursor::new(b"not a picture".to_vec()), &[], &go).is_err());
        let half = png()[..60].to_vec();
        assert!(cut(std::io::Cursor::new(half), &[piece(0, 0, 8, 6, 1, Tone::AsItIs)], &go).is_err());
        let stopped = AtomicBool::new(true);
        assert!(cut(std::io::Cursor::new(png()), &[piece(0, 0, 8, 6, 1, Tone::AsItIs)], &stopped).is_err());
    }

    #[test]
    fn a_description_says_where() {
        let it = json::parse(br#"{"frames": {"sign": {"frame": {"x": 1, "y": 2, "w": 30, "h": 40}}, "odd": {"frame": {"x": -1, "y": 0, "w": 1, "h": 1}}}}"#).unwrap();
        assert_eq!(frame(&it, "sign"), Some(Rect { x: 1, y: 2, w: 30, h: 40 }));
        assert_eq!((frame(&it, "odd"), frame(&it, "none")), (None, None));
    }

    /// Reads every group from the installed games. `W1R_MENU_ART`: a folder to put them in, to look at.
    #[test]
    #[ignore = "needs both games on this computer"]
    fn the_installed_games_have_them_all() {
        let w1 = crate::briefing::w1_data().expect("Warcraft I");
        let w2 = PathBuf::from(std::env::var("W2R_DATA").expect("W2R_DATA").split(';').next().unwrap());
        let mut count = 0;
        for group in [Group::Signs, Group::Maps, Group::Room(Side::Human), Group::Room(Side::Orc)] {
            for (file, wants) in files(group, &w1, &w2) {
                let began = std::time::Instant::now();
                let read = read(&file, &wants, &STOP).unwrap_or_else(|why| panic!("{}: {why}", file.display()));
                eprintln!("{group:?}: {} pictures in {} ms", read.len(), began.elapsed().as_millis());
                for (picture, pixels) in read {
                    count += 1;
                    let (wide, high) = (pixels.wide, pixels.high);
                    let rgba = pixels.rgba();
                    assert_eq!(rgba.len(), (wide * high * 4) as usize);
                    assert!(rgba.iter().skip(3).step_by(4).any(|a| *a > 60), "{picture:?} is not empty");
                    if let Ok(folder) = std::env::var("W1R_MENU_ART") {
                        let name = format!("{picture:?}.png").replace(['(', ')', '{', '}', ':', ' ', ','], "_");
                        let mut encoder = png::Encoder::new(std::fs::File::create(Path::new(&folder).join(name)).unwrap(), wide, high);
                        encoder.set_color(png::ColorType::Rgba);
                        encoder.write_header().unwrap().write_image_data(&rgba).unwrap();
                    }
                }
            }
        }
        assert_eq!(count, (3 + 7) + (3 + 4 + 4) + 2 + 1 + 24 + 2);
    }
}
