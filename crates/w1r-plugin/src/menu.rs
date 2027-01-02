//! Warcraft I's campaigns in the main menu (since 0.11.0).
//!
//! Main Menu > Campaign first asks which game's: Warcraft II's opens the game's own screen,
//! untouched, and Warcraft I's opens the port's: the side, its twelve missions with the campaign's
//! lock (`campaign.rs`), and the mission's briefing with Start.
//!
//! **How.** The game draws its menus anew for every frame, each in a window it begins by name.
//! The hook on `BeginNamedWindow` lets the game begin the window of its campaign screen
//! (`campaign_select`), puts the port's own buttons in with the game's own routines, and then
//! tells the game the window needs nothing more. So the game's buttons are not drawn, its window
//! is ended as always, and nothing of it is changed. For Warcraft II's campaigns the hook only
//! passes on.
//!
//! **Starting a mission** (since 0.20.0 without the screen for custom scenarios in between, seq 446):
//! what a click on a map in that screen's list does is done here, and then the game's own routine for
//! its Start button is run with the button said to be pressed (the hook on `DrawMenuButton`). That one
//! sets up the single player match and goes on to it, from this screen as from that one. The match is
//! the same as one started there by hand, so Warcraft II's campaigns and their progress have no part in
//! it. What the other screen does when it opens is not needed: it fills its list, sets its choices back,
//! which are written over here (`as_the_map_has_it`), starts a row of random numbers that the match
//! starts anew, and sets the game speed to 6. Without that the match has the speed the player last had,
//! as Warcraft II's own missions.
//!
//! **After a victory** the score screen's Continue leads to the main menu. Its state has to be that one:
//! the game's outer loop knows none of the later screens, and for those it ends the program. So the
//! state is changed where the main menu would be drawn (the hook on `MainMenuScreen`), and nothing of
//! it is (`leads_on`). A briefing of Warcraft II's that was left goes the same way.
//!
//! **The defeat box** of the game has one button, Restart. On the port's maps (since 0.20.1, seq 463) and in
//! Warcraft II's campaigns (since 0.20.2, seq 482) Quit to Menu stands below it. Pressed, the game is told that
//! Restart was: its routine closes the box and goes to another screen, and that one is then the main menu's, as
//! for the same button in the match's menu.
//!
//! **Beginning a mission again** (since 0.20.2, seq 482) leads to its briefing, as in Warcraft II's campaigns:
//! from the score screen after a defeat, and at once from Restart in the match. The game itself has that only
//! for its own campaigns. A map like the port's it sends to the main menu, and the loader, or another plugin,
//! then has the same map loaded again. All of these ways are seen where the game goes from one state to
//! another (`goes`): the way ends at the main menu, and from there `leads_on` opens the briefing. The game's
//! Restart asks for an old setup screen on such a map. The loader changes that button, so that it asks for the
//! map's loading, as in the game's campaigns. Loading a saved game in a match asks for the same, and is not
//! touched: Restart is in the window `pause_menu`, and a saved game is chosen in another one (since 0.21.0,
//! seq 492). The hook is put
//! in anew when the main menu is first up, so that it is asked before those of the other plugins: one of them
//! keeps the match's setup at a restart, to put it back into the map that loads next.
//!
//! **A mission started on that screen by hand** (since 0.16.0) is played as the mission too, whatever
//! is chosen there (`player_starts`), but only one started from the port's own screens counts for the
//! campaign (`from_menu`). Both are Maxx444's choice of 2026-12-31.
//!
//! **Pictures** (since 0.13.0) are Warcraft I's own (`art.rs`), each drawn as the game draws its own on
//! this screen: a place is set as for a button, and the game's routine for a picture is called.
//! That routine has no name with the loader either (`picture_routine`). Where a picture is not
//! there, or not yet, the screen is laid out without it.
//!
//! **They look and act as Warcraft I's own menus** (since 0.14.0, asked for by Maxx444 on 2026-12-31).
//! What the mouse is on lights up, an emblem or a game's name also with its button. Those are
//! buttons of the game's too, drawn as a dark picture that is a lit one with the mouse on it; and
//! how the button drawn last stands to the mouse the game notes in its drawing context.
//!
//! The routine for Start has no name with the loader. It is used only at the place it has in the
//! known builds, and only if what is there is that routine (`start_routine`).

use crate::art::{Bar, Frame, Light, Picture};
use crate::campaign::{Mission, Progress, Side, Standing, MISSIONS};

/// Which of the port's screens is up in place of the game's campaign screen.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Screen {
    /// Warcraft I or Warcraft II.
    Games,
    /// Warcraft II's: the game's own screen.
    Theirs,
    Sides,
    Missions(Side),
    Briefing(Mission),
}

/// What a button does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Press {
    To(Screen),
    /// Back to the main menu.
    Leave,
    Start(Mission),
    /// Picks a mission in the list: its map and goals are shown beside it. The list stays where it
    /// is, this many missions down.
    Pick(Mission, usize),
    /// The list's first row is the mission after this many.
    From(usize),
    /// Nothing: the bar's thumb.
    Hold,
}

/// What the player did with the list of missions: which is picked, and how many are above the
/// first row. Until then the next mission is, and the list shows it.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct List {
    pub picked: Option<usize>,
    pub from: Option<usize>,
    /// How far down the bar's thumb is while the player drags it.
    pub pulled: Option<f32>,
}

/// A place on a screen, in the game's own measure: 2160 high, whatever the display has.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Place {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Text {
    /// The game's own words, in its language, by the name it has for them.
    Game(&'static str),
    Own(String),
}

/// What a text is written in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ink {
    /// On the game's parchment.
    Dark,
    /// On a dark ground.
    Light,
    Gold,
    White,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Part {
    /// Drawn before everything that lies over it.
    Picture(Place, Picture),
    /// A picture in nine pieces, as it is and lit: lit while the mouse is on what does this.
    Frame(Place, [Picture; 2], Option<Press>),
    /// A picture that is pressed as a button is, as it is and lit: lit with the mouse on it, or on
    /// a button before it that does the same.
    Sign(Place, [Picture; 2], Press),
    Title(Place, Text, Ink),
    /// A text over several lines.
    Story(Place, String, Ink),
    /// A text that rises from the bottom of its place to its top, seen only within it.
    Rising(Place, String, Ink),
    /// Greyed where there is nothing to press for; and whether it is the one picked, which has its
    /// words in gold.
    Button(Place, Text, Option<Press>, bool),
}

const HIGH: f32 = 120.0;
const BUTTON: f32 = 680.0;
/// A screen's height, in its measure.
const SCREEN: f32 = 2160.0;
/// The shapes of the pictures: how wide for how high.
const LOGO: f32 = 1.5;
const MAP: f32 = 1500.0 / 1100.0;
/// How many missions the list shows at once.
const ROWS: usize = 10;
/// A line of a text: the game's font is 81 high.
const LINE: f32 = 84.0;
/// The game leaves out a line that does not fit into its place whole, so the place it is told is this
/// much higher than the text needs.
pub const SPARE: f32 = 40.0;
/// The bar's track beside the list: its top, how long it is, and how long its thumb.
const TRACK_TOP: f32 = 728.0;
const TRACK: f32 = 1045.0;
const THUMB: f32 = 765.0;
/// How far the thumb goes for one row.
const NOTCH: f32 = (TRACK - THUMB) / (MISSIONS - ROWS) as f32;
const ROMAN: [&str; MISSIONS] = ["I", "II", "III", "IV", "V", "VI", "VII", "VIII", "IX", "X", "XI", "XII"];

/// The frame of a briefing's text, as Warcraft I has it (its `004D37B0`): how wide, its top and its height.
const SCROLL: f32 = 1920.0;
const SCROLL_TOP: f32 = 240.0;
const SCROLL_HIGH: f32 = 1680.0;
/// The text's place in it: its left and top, how much narrower it is than the frame, and its height.
const TEXT: [f32; 4] = [125.0, 225.0, 250.0, 1305.0];
/// How far the text rises in a second, and how far below its place's top it comes to rest.
const RISES: f32 = 25.0;
const RESTS: f32 = 80.0;

/// How far down its place a rising text is, this many seconds after its screen was opened.
pub fn risen(seconds: f32) -> f32 {
    RESTS + (TEXT[3] - RISES * seconds).max(0.0)
}

/// Which part of a picture that is too high for its place is shown: its top, middle or bottom, from
/// 0 to 1. The rooms are shown so that both faces are seen.
pub fn hangs(picture: Picture) -> f32 {
    match picture {
        // as Warcraft I's film of the room is, whose place it holds
        Picture::Room(_) => 0.5,
        _ => 0.5,
    }
}

/// How much of a picture is empty at its left, top, right and bottom, as a part of its size.
fn empty(picture: Picture) -> [f32; 4] {
    match picture {
        Picture::Logo | Picture::DarkLogo => [0.07, 0.23, 0.08, 0.17],
        Picture::TheirLogo | Picture::DarkTheirLogo => [0.05, 0.205, 0.05, 0.16],
        Picture::Emblem(Side::Human, _) => [0.065, 0.025, 0.11, 0.04],
        Picture::Emblem(Side::Orc, _) => [0.065, 0.115, 0.03, 0.13],
        _ => [0.0; 4],
    }
}

/// Of the place for a whole picture, the part where it has something to see.
fn seen(picture: Picture, at: Place) -> Place {
    let [left, top, right, bottom] = empty(picture);
    Place { x: at.x + at.w * left, y: at.y + at.h * top, w: at.w * (1.0 - left - right), h: at.h * (1.0 - top - bottom) }
}

/// The part of a picture of this size to show in a place: x, y, width and height.
pub fn shown(picture: Picture, size: (u32, u32), place: &Place) -> [u16; 4] {
    if empty(picture) == [0.0; 4] { part_of(size, place, hangs(picture)) } else { whole(picture, size) }
}

/// All of a picture of this size but what is empty.
fn whole(picture: Picture, size: (u32, u32)) -> [u16; 4] {
    let [left, top, right, bottom] = empty(picture);
    let (w, h) = (size.0 as f32, size.1 as f32);
    [w * left, h * top, w * (1.0 - left - right), h * (1.0 - top - bottom)].map(|n| n.round() as u16)
}

/// How wide a frame's edge is, in the pixels of its picture: the corners lie within it.
fn edge(picture: Picture) -> f32 {
    match picture {
        Picture::Frame(Frame::Goals) => 80.0,
        Picture::Frame(Frame::Scroll) => 100.0,
        Picture::Bar(..) => 40.0,
        _ => 72.0,
    }
}

/// A frame for a place: its corners as they are (smaller if the place is), its sides pulled long.
/// Each piece has a place, without a gap to the next, and the part of the picture for it.
pub fn nine(picture: Picture, size: (u32, u32), place: &Place) -> Vec<(Place, [u16; 4])> {
    let edge = edge(picture);
    let small = (place.w / size.0 as f32).min(place.h / size.1 as f32).min(1.0);
    let cuts = |from: f32, length: f32| [from, from + edge * small, from + length - edge * small, from + length].map(f32::round);
    let parts = |length: u32| [0.0, edge, length as f32 - edge, length as f32].map(|n| n as u16);
    let ((xs, ys), (us, vs)) = ((cuts(place.x, place.w), cuts(place.y, place.h)), (parts(size.0), parts(size.1)));
    (0..9).map(|n| (n % 3, n / 3)).map(|(i, j)| (Place { x: xs[i], y: ys[j], w: xs[i + 1] - xs[i], h: ys[j + 1] - ys[j] }, [us[i], vs[j], us[i + 1] - us[i], vs[j + 1] - vs[j]])).collect()
}

/// The thumb is dragged: how far down it was, and how far the mouse went since. Answers with how far
/// down it is now, and the list's place for it.
pub fn pull(above: f32, moved: f32) -> (f32, usize) {
    let now = (above + moved).clamp(0.0, TRACK - THUMB);
    (now, (now / NOTCH).round() as usize)
}

/// What turning the mouse's wheel does on a screen: up or down a row where there is one.
pub fn wheel(parts: &[Part], turned: f32) -> Option<Press> {
    let wanted = if turned > 0.0 { Bar::Up } else { Bar::Down };
    parts.iter().find_map(|part| match part {
        Part::Sign(_, [Picture::Bar(bar, _), _], press) if turned != 0.0 && *bar == wanted => Some(*press),
        _ => None,
    })
}

/// The part of a picture of this size that fills a place without being pulled out of shape, as x,
/// y, width and height.
pub fn part_of(size: (u32, u32), place: &Place, hangs: f32) -> [u16; 4] {
    let (w, h) = (size.0 as f32, size.1 as f32);
    let scale = (place.w / w).max(place.h / h);
    let (cut_w, cut_h) = ((place.w / scale).min(w), (place.h / scale).min(h));
    let [x, y, cut_w, cut_h] = [(w - cut_w) / 2.0, (h - cut_h) * hangs, cut_w, cut_h].map(|n| n.round() as u16);
    // rounded up twice it would end past the picture's edge
    [x.min(size.0 as u16 - cut_w), y.min(size.1 as u16 - cut_h), cut_w, cut_h]
}

/// What the screens tell besides pictures.
pub struct Told<'a> {
    pub progress: &'a Progress,
    /// The title, and the story and goals, of the mission whose briefing it is.
    pub briefing: Option<&'a (String, Vec<String>)>,
    /// The name of a mission's place, and its goals.
    pub place: &'a dyn Fn(Mission) -> Option<String>,
    pub goals: &'a dyn Fn(Mission) -> Vec<String>,
    pub list: List,
    /// The words for going back, for going on, and over the goals, in the game's language.
    pub back: &'a str,
    pub on: &'a str,
    pub objectives: &'a str,
    /// Why no mission can be started, if so.
    pub trouble: Option<&'a str>,
}

const NO_BRIEFING: &str = "The briefings need Warcraft I Remastered on this computer.";

/// Whether every picture is there that a screen cannot do without.
fn dressed(screen: Screen, have: &dyn Fn(Picture) -> bool) -> bool {
    use Picture::*;
    let mut needs = crate::art::LOOKS.map(Button).to_vec();
    match screen {
        Screen::Theirs => return false,
        Screen::Games => needs.extend([Backdrop, Logo, DarkLogo, TheirLogo, DarkTheirLogo]),
        Screen::Sides => needs.extend([Backdrop, Logo].into_iter().chain(crate::campaign::SIDES.into_iter().flat_map(|side| crate::art::LIGHTS.map(|light| Emblem(side, light))))),
        Screen::Missions(_) => {
            needs.extend([Backdrop, Logo, Clear, Bar(self::Bar::Track, Light::Dark)]);
            needs.extend([self::Frame::List, self::Frame::Beside, self::Frame::Goals].map(Frame));
            needs.extend([self::Bar::Up, self::Bar::Down, self::Bar::Thumb].into_iter().flat_map(|bar| crate::art::LIGHTS.map(|light| Bar(bar, light))));
        }
        Screen::Briefing(mission) => needs.extend([self::Picture::Frame(self::Frame::Scroll), Room(mission.side)]),
    }
    needs.into_iter().all(have)
}

/// A screen's parts for a window of this width: with Warcraft I's pictures where those it needs
/// are there (`have`), and words and buttons on the game's parchment otherwise.
pub fn parts(screen: Screen, wide: f32, told: &Told, have: &dyn Fn(Picture) -> bool) -> Vec<Part> {
    if dressed(screen, have) { with_pictures(screen, wide, told, have) } else { plain(screen, wide, told) }
}

/// The game's name for the words on its way back.
const PREVIOUS: &str = "common_previous";

fn previous(middle: f32, press: Press) -> Part {
    Part::Button(Place { x: middle - 400.0, y: 1940.0, w: 800.0, h: HIGH }, Text::Game(PREVIOUS), Some(press), false)
}

#[cfg(any(target_arch = "x86", test))]
/// The screen after a mission that was won.
fn follows(after: crate::campaign::After) -> Screen {
    match after {
        crate::campaign::After::Mission(next) => Screen::Briefing(next),
        crate::campaign::After::All(side) => Screen::Missions(side),
    }
}

/// The states of the game that count for beginning a mission again: its menus, a match being set going, the
/// match, the score screen after a defeat, and what its Restart asks for on a map that is not of its campaigns.
#[cfg(any(target_arch = "x86", test))]
mod state {
    pub const MATCH: i32 = 3;
    pub const MENU: i32 = 4;
    pub const LOAD: i32 = 5;
    pub const DEFEAT: i32 = 7;
    pub const RESTART: i32 = 0xC;
}

/// The game asks to go from one state to another. Answers with the state to go to instead, and the mission whose
/// briefing is to come next. `again` is the one that was to come so far, and `played` tells which mission of the
/// campaign this match is, if it is one. `in_menu`: it is asked from the match's own menu, where only Restart
/// has a map loaded.
#[cfg(any(target_arch = "x86", test))]
fn goes(now: i32, asked: i32, in_menu: bool, again: Option<Mission>, played: impl FnOnce() -> Option<Mission>) -> (i32, Option<Mission>) {
    match (now, asked) {
        // the match is over: what it is left for counts, whatever was asked before
        (state::MATCH, state::DEFEAT) => (asked, played()),
        (state::MATCH, state::RESTART | state::LOAD) if asked == state::RESTART || in_menu => match played() {
            Some(mission) => (state::MENU, Some(mission)),
            None => (asked, None),
        },
        (state::MATCH, _) => (asked, None),
        // somebody has the map loaded again after all
        (_, state::MATCH) if again.is_some() => (state::MENU, again),
        _ => (asked, again),
    }
}

/// Whether a button of the game's own campaign screen is its way back, by its words. The game would go to
/// its main menu; the player came from the choice between the two games.
#[cfg(any(target_arch = "x86", test))]
fn goes_back(theirs: bool, pressed: bool, text: &[u8], previous: &[u8]) -> bool {
    theirs && pressed && !text.is_empty() && text == previous
}

fn start(middle: f32, mission: Mission, told: &Told) -> Part {
    Part::Button(Place { x: middle - 400.0, y: 1780.0, w: 800.0, h: HIGH }, Text::Game("customscenario_start"), told.trouble.is_none().then_some(Press::Start(mission)), false)
}

/// After Warcraft I's own menus (since 0.14.0): places as measured on pictures of them, in this
/// measure and for a display of 16:9, where the middle is at 1920.
fn with_pictures(screen: Screen, wide: f32, told: &Told, have: &dyn Fn(Picture) -> bool) -> Vec<Part> {
    let middle = wide / 2.0;
    let whole = Place { x: 0.0, y: 0.0, w: wide, h: SCREEN };
    let at = |x: f32, y: f32, w: f32| Place { x: x - w / 2.0, y, w, h: HIGH };
    let heading = |text: String, y: f32| Part::Title(at(middle, y, 2400.0), Text::Own(text), Ink::Gold);
    // a picture around a middle point, this wide, in its own shape; only where it has something to see
    let sign = |it: Picture, x: f32, y: f32, w: f32, shape: f32| seen(it, Place { x: x - w / 2.0, y: y - w / shape / 2.0, w, h: w / shape });
    let back = |x: f32, press: Press| Part::Button(at(x, 1940.0, 800.0), Text::Own(told.back.to_string()), Some(press), false);
    let mut parts = vec![Part::Picture(whole, if let Screen::Briefing(mission) = screen { Picture::Room(mission.side) } else { Picture::Backdrop })];
    match screen {
        Screen::Theirs => {}
        Screen::Games => {
            let apart = (wide / 4.0).min(830.0);
            let w = (2.0 * apart - 20.0).min(1500.0);
            if have(Picture::Banner) {
                parts.push(Part::Picture(Place { x: middle - 1050.0, y: 340.0, w: 2100.0, h: 149.0 }, Picture::Banner));
            }
            parts.push(heading("Choose Campaign".into(), 200.0));
            for (x, name, looks, to) in [(middle - apart, "Warcraft I", [Picture::DarkLogo, Picture::Logo], Screen::Sides), (middle + apart, "Warcraft II", [Picture::DarkTheirLogo, Picture::TheirLogo], Screen::Theirs)] {
                parts.push(Part::Button(at(x, 1450.0, 800.0), Text::Own(name.into()), Some(Press::To(to)), false));
                parts.push(Part::Sign(sign(looks[0], x, 960.0, w, LOGO), looks, Press::To(to)));
            }
            parts.push(back(middle, Press::Leave));
        }
        Screen::Sides => {
            let apart = (wide / 4.0).min(640.0);
            parts.push(Part::Picture(sign(Picture::Logo, middle, 304.0, 1500.0, LOGO), Picture::Logo));
            for (side, x, name) in [(Side::Orc, middle - apart, "orc_campaign"), (Side::Human, middle + apart, "human_campaign")] {
                let (to, looks) = (Press::To(Screen::Missions(side)), crate::art::LIGHTS.map(|light| Picture::Emblem(side, light)));
                parts.push(Part::Button(at(x, 1732.0, 980.0), Text::Game(name), Some(to), false));
                parts.push(Part::Sign(sign(looks[0], x, 1140.0, 1280.0, 1.0), looks, to));
            }
            parts.push(back(middle, Press::To(Screen::Games)));
        }
        Screen::Missions(side) => {
            // on a narrow display everything moves together
            let k = (wide / 3080.0).min(1.0);
            let place = |x: f32, y: f32, w: f32, h: f32| Place { x: middle + (x - 1920.0) * k, y, w: w * k, h };
            parts.push(Part::Picture(sign(Picture::Logo, middle, 217.0, 1204.0, LOGO), Picture::Logo));
            parts.push(Part::Frame(place(398.0, 453.0, 1597.0, 1472.0), [Picture::Frame(Frame::List); 2], None));
            parts.push(Part::Frame(place(2060.0, 453.0, 1368.0, 1455.0), [Picture::Frame(Frame::Beside); 2], None));
            let picked = Mission { side, number: told.list.picked.or(told.progress.next(side).map(|next| next.number)).unwrap_or(MISSIONS) };
            let from = told.list.from.unwrap_or(picked.number.saturating_sub(ROWS)).min(MISSIONS - ROWS);
            parts.push(Part::Title(place(480.0, 533.0, 1361.0, HIGH), Text::Game(if side == Side::Human { "human_campaign" } else { "orc_campaign" }), Ink::White));
            for row in 0..ROWS {
                let mission = Mission { side, number: from + row + 1 };
                let name = match (told.place)(mission) {
                    Some(name) => format!("{}. {name}", ROMAN[mission.number - 1]),
                    None => format!("Mission {}", mission.number),
                };
                let open = told.progress.standing(mission) != Standing::Locked;
                parts.push(Part::Button(place(480.0, 655.0 + 120.0 * row as f32, 1361.0, 116.0), Text::Own(name), open.then_some(Press::Pick(mission, from)), mission == picked));
            }
            // the bar: the arrows a row, and the free part of the track all the way
            let last = MISSIONS - ROWS;
            for (y, it, to) in [(653.0, Bar::Up, from.checked_sub(1)), (1780.0, Bar::Down, (from < last).then_some(from + 1))] {
                let looks = crate::art::LIGHTS.map(|light| Picture::Bar(it, light));
                let at = place(1846.0, y, 68.0, 68.0);
                parts.push(to.map_or(Part::Picture(at, looks[0]), |to| Part::Sign(at, looks, Press::From(to))));
            }
            let (top, long, thumb) = (TRACK_TOP, TRACK, THUMB);
            let above = told.list.pulled.unwrap_or(NOTCH * from as f32);
            parts.push(Part::Picture(place(1846.0, top, 68.0, long), Picture::Bar(Bar::Track, Light::Dark)));
            for (y, h, to) in [(top, above, 0), (top + above + thumb, long - thumb - above, last)] {
                if h > 0.0 {
                    parts.push(Part::Sign(place(1846.0, y, 68.0, h), [Picture::Clear; 2], Press::From(to)));
                }
            }
            let whole = place(1846.0, top + above, 68.0, thumb);
            parts.push(Part::Sign(whole, [Picture::Clear; 2], Press::Hold));
            parts.push(Part::Frame(whole, crate::art::LIGHTS.map(|light| Picture::Bar(Bar::Thumb, light)), Some(Press::Hold)));
            // the land of the mission that is picked, and what is to be done there
            if have(Picture::Map(picked)) {
                parts.push(Part::Picture(place(2112.0, 492.0, 1264.0, 1264.0 / MAP), Picture::Map(picked)));
            }
            parts.push(Part::Frame(place(2123.0, 1468.0, 1245.0, 372.0), [Picture::Frame(Frame::Goals); 2], None));
            let mut y = 1518.0;
            for (n, text) in [told.objectives.to_string()].into_iter().chain((told.goals)(picked)).enumerate() {
                // a letter is some 26 wide; a goal may need a second line
                let h = LINE * (text.chars().count() as f32 * 26.0 / (1155.0 * k)).ceil().max(1.0) + if n == 0 { 10.0 } else { 0.0 };
                parts.push(Part::Story(place(2172.0, y, 1155.0, h), text, Ink::White));
                y += h;
            }
            let across = |x: f32| middle + (x - 1920.0) * k;
            parts.push(back(across(1220.0), Press::To(Screen::Sides)));
            parts.push(Part::Button(at(across(2620.0), 1940.0, 800.0), Text::Game("customscenario_start"), Some(Press::To(Screen::Briefing(picked))), false));
        }
        Screen::Briefing(mission) => {
            // as Warcraft I's: the frame in the middle, the place's name in it, and the story rising below
            let (x, [left, top, less, high]) = (middle - SCROLL / 2.0, TEXT);
            parts.push(Part::Frame(Place { x, y: SCROLL_TOP, w: SCROLL, h: SCROLL_HIGH }, [Picture::Frame(Frame::Scroll); 2], None));
            let (title, story) = match told.briefing {
                Some((place, story)) => (place.clone(), story.first().cloned().unwrap_or_default()),
                None => (mission.name(), NO_BRIEFING.to_string()),
            };
            parts.push(Part::Title(Place { x, y: SCROLL_TOP + 75.0, w: SCROLL, h: HIGH }, Text::Own(title), Ink::White));
            let words = Place { x: x + left, y: SCROLL_TOP + top, w: SCROLL - less, h: high };
            match told.trouble {
                // what is wrong is there at once
                Some(why) => parts.push(Part::Story(words, why.to_string(), Ink::White)),
                None => parts.push(Part::Rising(words, story, Ink::White)),
            }
            // Warcraft I has no way back here; the player wants one
            parts.push(Part::Button(Place { x: 75.0, y: 1928.0, w: 955.0, h: HIGH }, Text::Own(told.back.to_string()), Some(Press::To(Screen::Missions(mission.side))), false));
            let press = told.trouble.is_none().then_some(Press::Start(mission));
            parts.push(Part::Button(Place { x: wide - 1030.0, y: 1928.0, w: 955.0, h: HIGH }, Text::Own(told.on.to_string()), press, false));
        }
    }
    parts
}

/// The screens as they were before there were pictures.
fn plain(screen: Screen, wide: f32, told: &Told) -> Vec<Part> {
    let middle = wide / 2.0;
    let at = |x: f32, y: f32, w: f32| Place { x, y, w, h: HIGH };
    let title = |text: &str| Part::Title(at(middle - 1200.0, 330.0, 2400.0), Text::Own(text.to_string()), Ink::Dark);
    let pair = |left: Text, l: Press, right: Text, r: Press| [Part::Button(at(middle - 60.0 - BUTTON, 1000.0, BUTTON), left, Some(l), false), Part::Button(at(middle + 60.0, 1000.0, BUTTON), right, Some(r), false)];
    let mut parts = Vec::new();
    match screen {
        Screen::Theirs => {}
        Screen::Games => {
            parts.extend(pair(Text::Own("Warcraft I".into()), Press::To(Screen::Sides), Text::Own("Warcraft II".into()), Press::To(Screen::Theirs)));
            parts.push(previous(middle, Press::Leave));
        }
        Screen::Sides => {
            parts.push(title("Warcraft I"));
            parts.extend(pair(Text::Game("orc_campaign"), Press::To(Screen::Missions(Side::Orc)), Text::Game("human_campaign"), Press::To(Screen::Missions(Side::Human))));
            parts.push(previous(middle, Press::To(Screen::Games)));
        }
        Screen::Missions(side) => {
            parts.push(title(&format!("Warcraft I: {} campaign, {} of {} won", side.name(), told.progress.won(side), crate::campaign::MISSIONS)));
            for number in 1..=crate::campaign::MISSIONS {
                let mission = Mission { side, number };
                let (row, column) = ((number - 1) % 6, (number - 1) / 6);
                let place = at(middle + if column == 0 { -60.0 - 900.0 } else { 60.0 }, 620.0 + 190.0 * row as f32, 900.0);
                let (what, press) = match told.progress.standing(mission) {
                    Standing::Won => ("won", Some(Press::To(Screen::Briefing(mission)))),
                    Standing::Next => ("next", Some(Press::To(Screen::Briefing(mission)))),
                    Standing::Locked => ("locked", None),
                };
                parts.push(Part::Button(place, Text::Own(format!("Mission {number}: {what}")), press, false));
            }
            parts.push(previous(middle, Press::To(Screen::Sides)));
        }
        Screen::Briefing(mission) => {
            let name = mission.name();
            let (heading, story) = match told.briefing {
                Some((place, story)) => (format!("{name}: {place}"), story.clone()),
                None => (name, vec![NO_BRIEFING.to_string()]),
            };
            parts.push(title(&heading));
            let mut y = 520.0;
            for (n, text) in story.into_iter().enumerate() {
                // the story first, then a goal or two
                let h = if n == 0 { 820.0 } else { 150.0 };
                parts.push(Part::Story(Place { x: middle - 1200.0, y, w: 2400.0, h }, text, Ink::Dark));
                y += h;
            }
            if let Some(why) = told.trouble {
                parts.push(Part::Story(Place { x: middle - 1200.0, y: 1640.0, w: 2400.0, h: 120.0 }, why.to_string(), Ink::Dark));
            }
            parts.push(start(middle, mission, told));
            parts.push(previous(middle, Press::To(Screen::Missions(mission.side))));
        }
    }
    parts
}

#[cfg(target_arch = "x86")]
pub use game::{ends, from_menu, set, started_here};

#[cfg(not(target_arch = "x86"))]
pub fn set(_h: &w2r_abi::W2rHost, _wanted: bool) -> Option<Result<String, String>> {
    None
}
#[cfg(not(target_arch = "x86"))]
pub fn ends(_h: &w2r_abi::W2rHost) {}
#[cfg(not(target_arch = "x86"))]
pub fn started_here(_mission: Option<Mission>) -> bool {
    false
}
#[cfg(not(target_arch = "x86"))]
pub fn from_menu(_mission: Option<Mission>) -> bool {
    false
}

#[cfg(target_arch = "x86")]
mod game {
    use super::*;
    use crate::art::Group;
    use core::ffi::{c_char, c_void, CStr};
    use core::sync::atomic::{AtomicBool, AtomicPtr, Ordering};
    use std::ffi::CString;
    use std::path::{Path, PathBuf};
    use std::sync::Mutex;
    use w2r_abi::*;

    type BeginFn = unsafe extern "C" fn(*mut c_void, *const c_char, f32, f32, f32, f32, u32) -> i32;
    /// The answer is a C bool: only its low byte counts.
    type ButtonFn = unsafe extern "C" fn(*mut c_void, *const c_char) -> u32;
    type LabelFn = unsafe extern "C" fn(*mut c_void, *const c_char, i32);
    type StoryFn = unsafe extern "C" fn(*mut c_void, *const c_char, u32);
    /// The context, the group's name, and what it is to be without.
    type GroupFn = unsafe extern "C" fn(*mut c_void, *const c_char, u32) -> i32;
    type SpaceFn = unsafe extern "C" fn(*mut c_void, i32, f32, i32);
    type PlaceFn = unsafe extern "C" fn(*mut c_void, f32, f32, f32, f32);
    type ContextFn = unsafe extern "C" fn(*mut c_void);
    type WordsFn = unsafe extern "C" fn(*const c_char) -> *const c_char;
    /// The context, and a picture (`Shown`) by value, which is these four words.
    type PictureFn = unsafe extern "C" fn(*mut c_void, u32, u32, u32, u32);
    /// Where to put the texture, its width and height, its pixels, their format, and how it is made bigger.
    type TextureFn = unsafe extern "C" fn(*mut *mut Texture, i32, i32, *const c_void, i32, i32) -> *mut c_void;
    type StateFn = unsafe extern "C" fn(i32);
    type ScreenFn = unsafe extern "C" fn();
    type CheckMapFn = unsafe extern "C" fn(*const c_char) -> u32;
    /// The Start button's routine: an object whose second word says where to note the press.
    type StartFn = unsafe extern "thiscall" fn(*const StartButton);

    #[repr(C)]
    struct StartButton {
        unused: usize,
        pressed: *mut u8,
    }

    /// The game's texture, as its routine fills it in.
    #[repr(C)]
    struct Texture {
        wide: i32,
        high: i32,
        name: u32,
        format: i32,
        filter: i32,
    }
    const FORMAT_RGBA: i32 = 0;
    const FILTER_SMOOTH: i32 = 1;

    /// The game's routines and places the screens need, by the loader's names for them.
    #[derive(Clone, Copy)]
    struct Game {
        label: LabelFn,
        story: StoryFn,
        group_begin: GroupFn,
        group_end: ContextFn,
        space_begin: SpaceFn,
        space_end: ContextFn,
        place: PlaceFn,
        grey_begin: ContextFn,
        grey_end: ContextFn,
        words: WordsFn,
        to_state: StateFn,
        check_map: CheckMapFn,
        button: ButtonFn,
        start: StartFn,
        /// The two routines for pictures; without them there are none.
        pictures: Option<(PictureFn, TextureFn)>,
        setup: *mut u8,
        map_path: *mut u8,
        map_id: *mut u16,
        /// Set for a custom scenario, and cleared by the main menu.
        no_objectives: *mut u8,
        /// The state the game is in.
        state: *const u16,
    }
    // plain addresses in the game's program, used on its main thread only
    unsafe impl Send for Game {}

    const STATE_MENU: i32 = state::MENU;
    /// The campaign screen, as the main menu's own button for it goes to.
    const STATE_CAMPAIGN: i32 = 0x11;
    const STATE_DEFEAT: i32 = state::DEFEAT;
    /// The two buttons of the defeat box: x, y, width, height. The game has one, 120 high at 381, in a box of
    /// 1648 x 616 whose text ends at 330.
    const DEFEAT_ROWS: [[f32; 4]; 2] = [[200.0, 334.0, 1248.0, 96.0], [200.0, 442.0, 1248.0, 96.0]];
    /// What the Start button's routine goes on to, once the match is set up.
    const STATE_MATCH: i32 = 5;
    /// Where the Start button's routine is, from the beginning of the program.
    const START_AT: [usize; 2] = [0x0012_94F0, 0x0012_90B0];
    /// Where the routine for a picture is (builds 3117 and 3110, and 2818): the same code in all.
    const PICTURE_AT: [usize; 2] = [0x001A_F6A0, 0x001A_EEE0];
    const START_WORDS: &CStr = c"customscenario_start";

    /// Of the setup of a match (`PendingGameSetup`), what choosing a map clears, and what is set.
    const SETUP_CLEARED: usize = 0xEC;
    const SETUP_NAME: usize = 0x10;
    const SETUP_NAME_ROOM: usize = 0xDC;
    /// The setup screen's choices as bits: none of them is "as the map has it" for all.
    const SETUP_OPTIONS: usize = 0x08;
    const SETUP_OPPONENTS: usize = 0xEC;
    const SETUP_RACE: usize = 0xF0;
    const RACE_OF_THE_MAP: u8 = 2;
    const MAP_PATH_ROOM: usize = 0x104;

    /// The colour of the text a label is drawn in, in the game's drawing context.
    const TEXT_COLOUR: usize = 0x20C;
    const CENTRED: i32 = 0x12;
    /// A group without a bar to scroll it by.
    const NO_BAR: u32 = 0x20;
    /// The style of the buttons in the context: what they look like as they are, with the mouse on
    /// them, and pressed, eight words each: the kind, and for a picture its four (`words_of`).
    /// Then the edge's colour, two words not used here, and the words' colour, again for the three.
    /// The same place in the three builds, as are the next two.
    const BUTTON_STYLE: usize = 0x22C;
    const BUTTON_WORDS: usize = 30;
    const LOOK_WORDS: usize = 8;
    const WORDS_COLOURS: usize = 27;
    const A_PICTURE: u32 = 1;
    type Style = [u32; BUTTON_WORDS];
    /// How the button drawn last stands to the mouse, as bits: it is on it, or presses it.
    const BUTTON_STATE: usize = 0x2098;
    const UNDER_THE_MOUSE: u32 = 0x30;
    /// How far the mouse's wheel was turned since the last frame; up is more than nothing.
    const WHEEL: usize = 0x1D8;
    /// How far down the mouse is, in the measure the buttons' places are in; whether its left button
    /// is down, and whether that changed since the last frame.
    const MOUSE_Y: usize = 0x1C0;
    const MOUSE_DOWN: usize = 0x17C;
    const MOUSE_CHANGED: usize = 0x180;

    /// Red in the lowest byte, then green, blue and how solid.
    fn colour(ink: Ink) -> u32 {
        match ink {
            Ink::Dark => 0xFF_08_10_18,
            Ink::Light => 0xFF_C8_DC_EC,
            Ink::Gold => 0xFF_40_C8_FF,
            Ink::White => 0xFF_FF_FF_FF,
        }
    }

    static NEXT_BEGIN: AtomicPtr<c_void> = AtomicPtr::new(core::ptr::null_mut());
    /// Whether the window being filled is the game's own campaign screen, reached through the port's.
    static ON_THEIRS: AtomicBool = AtomicBool::new(false);
    static NEXT_BUTTON: AtomicPtr<c_void> = AtomicPtr::new(core::ptr::null_mut());
    static NEXT_STATE: AtomicPtr<c_void> = AtomicPtr::new(core::ptr::null_mut());
    static NEXT_MAIN: AtomicPtr<c_void> = AtomicPtr::new(core::ptr::null_mut());
    /// The screen for custom scenarios was the last of the game's screens, and no match was started since.
    static ON_CUSTOM: AtomicBool = AtomicBool::new(false);
    /// The Start button is to be found pressed: only while `launch` runs its routine.
    static PRESSED: AtomicBool = AtomicBool::new(false);
    /// The window being filled is the box of a match that is lost.
    static ON_DEFEAT: AtomicBool = AtomicBool::new(false);
    /// The window being filled is the match's menu.
    static ON_PAUSE: AtomicBool = AtomicBool::new(false);
    /// Quit to Menu was pressed there: until the game goes on, which it does at once.
    static QUITS: AtomicBool = AtomicBool::new(false);
    static HOOKS: Mutex<Vec<W2rHandle>> = Mutex::new(Vec::new());
    /// The hook on the way to another state, and whether it was put in anew since.
    static STATE_HOOK: Mutex<Option<W2rHandle>> = Mutex::new(None);
    static MOVED: AtomicBool = AtomicBool::new(false);
    /// The mission that is begun again: its briefing is next.
    static AGAIN: Mutex<Option<Mission>> = Mutex::new(None);
    static GAME: Mutex<Option<Game>> = Mutex::new(None);
    static MENU: Mutex<Menu> = Mutex::new(EMPTY);
    const EMPTY: Menu = Menu { screen: Screen::Games, list: List { picked: None, from: None, pulled: None }, drag: None, shown: None, since: None, leaves: None, started: None, last: None };

    /// The textures made so far, for as long as the game runs: by picture, where the game's texture is,
    /// or nothing where it would not make one.
    static TEXTURES: Mutex<Vec<(Picture, Option<usize>)>> = Mutex::new(Vec::new());

    struct Menu {
        screen: Screen,
        list: List,
        /// The bar's thumb is held: how far down it and the mouse were when it was taken.
        drag: Option<(f32, f32)>,
        /// The screen that is up, made once: the list, the window's width, the pictures there were, and
        /// its parts.
        shown: Option<(Screen, List, f32, u32, Vec<Part>)>,
        /// When the screen that is up was opened.
        since: Option<std::time::Instant>,
        /// The mission to start once the game's own background is back.
        leaves: Option<Mission>,
        /// The mission started from here last, until its match has begun.
        started: Option<Mission>,
        /// The same, until the player starts another match himself: a mission begun again counts as well.
        last: Option<Mission>,
    }

    fn lock<T>(what: &'static Mutex<T>) -> std::sync::MutexGuard<'static, T> {
        what.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    fn say(text: &str) {
        crate::journal::note(crate::journal::Area::Plugin, text);
    }

    /// The Start button's routine, if one of the known places has it: it begins by asking for the
    /// button's words.
    fn start_routine() -> Option<usize> {
        let begins = crate::reads::game_begins();
        START_AT.into_iter().map(|at| begins + at).find(|at| {
            // push esi; push <words>; mov esi, ecx; call
            let Some(code) = crate::read_at(*at, 9) else { return false };
            let words = u32::from_le_bytes([code[2], code[3], code[4], code[5]]) as usize;
            let wanted = START_WORDS.to_bytes_with_nul();
            code[..2] == [0x56, 0x68] && code[6..] == [0x8B, 0xF1, 0xE8] && crate::read_at(words, wanted.len()).as_deref() == Some(wanted)
        })
    }

    /// The game's routine for a picture, if one of the known places has it.
    fn picture_routine() -> Option<usize> {
        let begins = crate::reads::game_begins();
        PICTURE_AT.into_iter().map(|at| begins + at).find(|at| crate::read_at(*at, 0x72).is_some_and(|code| is_picture_routine(&code)))
    }

    /// Its beginning, and further in the picture handed on with a colour, without the addresses.
    pub fn is_picture_routine(code: &[u8]) -> bool {
        const BEGINS: [u8; 7] = [0x55, 0x8B, 0xEC, 0x83, 0xEC, 0x18, 0xA1];
        // xor eax, ebp; ...; cmp [context], 0; je; mov eax, [context]; cmp [eax + 3D28h], 0
        const THEN: [u8; 21] = [0x33, 0xC5, 0x89, 0x45, 0xFC, 0x83, 0x7D, 0x08, 0x00, 0x74, 0x1E, 0x8B, 0x45, 0x08, 0x83, 0xB8, 0x28, 0x3D, 0x00, 0x00, 0x00];
        // push ecx; lea edx, [picture]; push edx; sub esp, 10h
        const HANDS_ON: [u8; 8] = [0x51, 0x8D, 0x55, 0x0C, 0x52, 0x83, 0xEC, 0x10];
        let at = |place: usize, wanted: &[u8]| code.get(place..place + wanted.len()) == Some(wanted);
        at(0, &BEGINS) && at(11, &THEN) && at(0x58, &[0x8B, 0x0D]) && at(0x5E, &HANDS_ON)
    }

    fn find(h: &W2rHost) -> Result<Game, String> {
        let at = |name: &str| crate::address(h, name).ok_or_else(|| format!("the loader has no {name}"));
        let start = start_routine().ok_or("the Start button's routine is not where this version knows it")?;
        // each by the shape the loader gives for the name; the two without one were checked just now
        let pictures = picture_routine().zip(crate::address(h, "CreateGameTexture")).map(|(picture, texture)| unsafe { (core::mem::transmute::<usize, PictureFn>(picture), core::mem::transmute::<usize, TextureFn>(texture)) });
        unsafe {
            Ok(Game {
                label: core::mem::transmute::<usize, LabelFn>(at("DrawLabel")?),
                story: core::mem::transmute::<usize, StoryFn>(at("DrawWrappedLabel")?),
                group_begin: core::mem::transmute::<usize, GroupFn>(at("BeginNamedGroup")?),
                group_end: core::mem::transmute::<usize, ContextFn>(at("EndGroup")?),
                space_begin: core::mem::transmute::<usize, SpaceFn>(at("LayoutSpaceBegin")?),
                space_end: core::mem::transmute::<usize, ContextFn>(at("LayoutSpaceEnd")?),
                place: core::mem::transmute::<usize, PlaceFn>(at("OverrideNextRect")?),
                grey_begin: core::mem::transmute::<usize, ContextFn>(at("DisableBegin")?),
                grey_end: core::mem::transmute::<usize, ContextFn>(at("DisableEnd")?),
                words: core::mem::transmute::<usize, WordsFn>(at("LookupLocalized")?),
                to_state: core::mem::transmute::<usize, StateFn>(at("TransitionGameState")?),
                check_map: core::mem::transmute::<usize, CheckMapFn>(at("ValidateMapFile")?),
                button: core::mem::transmute::<usize, ButtonFn>(at("DrawMenuButton")?),
                start: core::mem::transmute::<usize, StartFn>(start),
                pictures,
                setup: at("PendingGameSetup")? as *mut u8,
                map_path: at("SelectedMapPath")? as *mut u8,
                map_id: at("SelectedMapId")? as *mut u16,
                no_objectives: at("HudNoObjectives")? as *mut u8,
                state: at("GameStateCurrent")? as *const u16,
            })
        }
    }

    /// Puts the screens in or takes them out. The answer is for the log; nothing where nothing changed.
    pub fn set(h: &W2rHost, wanted: bool) -> Option<Result<String, String>> {
        if !wanted {
            return (!lock(&HOOKS).is_empty()).then(|| {
                ends(h);
                Ok("menu: Main Menu > Campaign is the game's own again".to_string())
            });
        }
        if !lock(&HOOKS).is_empty() {
            return None;
        }
        let trouble = |why: String| Some(Err(format!("menu: Main Menu > Campaign stays the game's own: {why}")));
        let game = match find(h) {
            Ok(game) => game,
            Err(why) => return trouble(why),
        };
        *lock(&GAME) = Some(game);
        let hooks: [(&str, *mut c_void, &AtomicPtr<c_void>); 2] =
            [("DrawMenuButton", button_hook as ButtonFn as *mut c_void, &NEXT_BUTTON), ("BeginNamedWindow", begin_hook as BeginFn as *mut c_void, &NEXT_BEGIN)];
        for (name, detour, next) in hooks {
            match crate::reads::hook(h, name, detour, next) {
                Ok(handle) => lock(&HOOKS).push(handle),
                Err(why) => {
                    ends(h);
                    return trouble(format!("could not hook {name}: {why}"));
                }
            }
        }
        // without this one the menus work, and a mission started by hand goes by that screen's choices
        let by_hand = match hook_state(h) {
            Ok(()) => String::new(),
            Err(why) => format!("; a mission started from Custom Scenario goes by the choices there, and one begun again has no briefing: could not hook TransitionGameState: {why}"),
        };
        // without this one the main menu is seen for a moment after a victory
        let direct = match crate::reads::hook(h, "MainMenuScreen", main_menu_hook as ScreenFn as *mut c_void, &NEXT_MAIN) {
            Ok(handle) => {
                lock(&HOOKS).push(handle);
                String::new()
            }
            Err(why) => format!("; the main menu is seen for a moment after a victory: could not hook MainMenuScreen: {why}"),
        };
        let pictures = if game.pictures.is_some() { "" } else { "; without pictures, since a routine they need is not where this version knows it" };
        let back = crate::w2back::begins();
        Some(Ok(format!("menu: Main Menu > Campaign asks for Warcraft I or Warcraft II{pictures}{by_hand}{direct}; {back}")))
    }

    fn hook_state(h: &W2rHost) -> Result<(), &'static str> {
        let handle = crate::reads::hook(h, "TransitionGameState", state_hook as StateFn as *mut c_void, &NEXT_STATE)?;
        *lock(&STATE_HOOK) = Some(handle);
        Ok(())
    }

    fn unhook_state(h: &W2rHost) -> bool {
        let Some(handle) = lock(&STATE_HOOK).take() else { return false };
        if unsafe { (h.hook_remove)(h.token, handle) } != W2R_OK {
            *lock(&STATE_HOOK) = Some(handle);
            return false;
        }
        // what needs this hook looks here whether it is in
        NEXT_STATE.store(core::ptr::null_mut(), Ordering::Release);
        true
    }

    /// The main menu is up for the first time, and every plugin is loaded: the newest hook is asked first.
    fn first_in_line(h: &W2rHost) {
        if MOVED.swap(true, Ordering::AcqRel) || !unhook_state(h) {
            return;
        }
        if let Err(why) = hook_state(h) {
            say(&format!("menu: a mission begun again has no briefing, and the defeat box no Quit to Menu: could not hook TransitionGameState again: {why}"));
        }
    }

    /// Takes the hooks out.
    pub fn ends(h: &W2rHost) {
        unhook_state(h);
        MOVED.store(false, Ordering::Release);
        *lock(&AGAIN) = None;
        for handle in lock(&HOOKS).drain(..).rev() {
            unsafe { (h.hook_remove)(h.token, handle) };
        }
        crate::room::ends();
        crate::w2back::ends();
        crate::campaign::goes_on(); // not to be done later
        *lock(&GAME) = None;
        *lock(&MENU) = EMPTY;
    }

    /// Whether the match that begins on this mission was started here, where its briefing was read.
    pub fn started_here(mission: Option<Mission>) -> bool {
        let started = lock(&MENU).started.take();
        started.is_some() && started == mission
    }

    /// Whether the match that begins on this mission was started from the port's screens, now or when
    /// it was first begun. Only such a match counts for the campaign.
    pub fn from_menu(mission: Option<Mission>) -> bool {
        mission.is_some() && lock(&MENU).last == mission
    }

    /// The map's file: in the game's folder of maps, in a folder in it, or in a folder in one of those, so that
    /// the port's maps can be sorted into folders.
    fn map_file(mission: Mission) -> Result<PathBuf, String> {
        let maps = crate::game_folder().ok_or("the game's folder could not be found")?.join("Maps");
        let found = find_map(&maps, &format!("{}.pud", mission.map())).map_err(|_| "the game's folder of maps could not be read")?;
        found.ok_or(format!("The map \"{}\" is not in the game's Maps folder.", mission.map()))
    }

    fn find_map(maps: &Path, name: &str) -> std::io::Result<Option<PathBuf>> {
        let folders = |of: &Path| -> std::io::Result<Vec<PathBuf>> {
            Ok(std::fs::read_dir(of)?.flatten().map(|entry| entry.path()).filter(|path| path.is_dir()).collect())
        };
        let mut all = folders(maps)?;
        // one that cannot be read has none
        let deeper: Vec<PathBuf> = all.iter().flat_map(|folder| folders(folder).unwrap_or_default()).collect();
        all.extend(deeper);
        all.push(maps.to_path_buf());
        // the same one every time, should there be two
        Ok(all.into_iter().map(|folder| folder.join(name)).filter(|file| file.is_file()).min())
    }

    /// A map's path as the game can take it.
    fn map_path(mission: Mission) -> Result<CString, String> {
        let file = map_file(mission)?;
        let path = file.to_str().filter(|path| path.len() < MAP_PATH_ROOM).ok_or("The path to the map is too long.")?;
        CString::new(path).map_err(|_| "The path to the map cannot be used.".to_string())
    }

    unsafe extern "C" fn button_hook(context: *mut c_void, text: *const c_char) -> u32 {
        if PRESSED.load(Ordering::Acquire) {
            return 1;
        }
        let next = NEXT_BUTTON.load(Ordering::Acquire);
        if next.is_null() {
            return 0;
        }
        let next = unsafe { core::mem::transmute::<*mut c_void, ButtonFn>(next) };
        // Continue in a briefing of Warcraft II's gets a way back beside it
        let briefing = std::panic::catch_unwind(|| {
            let game = (*lock(&GAME))?;
            let tools = crate::w2back::Tools { place: game.place, words: game.words, to_state: game.to_state, button: game.button };
            unsafe { crate::w2back::button(context, text, &tools, next) }
        });
        if let Ok(Some(answer)) = briefing {
            return answer;
        }
        if let Ok(Some(answer)) = std::panic::catch_unwind(|| unsafe { defeat_button(context, text, next) }) {
            return answer;
        }
        let answer = unsafe { next(context, text) };
        if answer & 0xFF == 0 || text.is_null() || !ON_THEIRS.load(Ordering::Acquire) {
            return answer;
        }
        let back = std::panic::catch_unwind(|| {
            let Some(game) = *lock(&GAME) else { return false };
            let name = CString::new(PREVIOUS).unwrap_or_default();
            let words = unsafe { (game.words)(name.as_ptr()) };
            if words.is_null() || !goes_back(true, true, unsafe { CStr::from_ptr(text) }.to_bytes(), unsafe { CStr::from_ptr(words) }.to_bytes()) {
                return false;
            }
            lock(&MENU).screen = Screen::Games;
            true
        });
        // told that it is not pressed, the game stays on this screen, which is ours from the next frame on
        if back.unwrap_or(false) { 0 } else { answer }
    }

    /// The game draws the button of its defeat box, on one of the port's maps or in a campaign: draws it and another below it,
    /// and answers for it. For any other button there is no answer, and nothing was drawn.
    ///
    /// # Safety
    ///
    /// On the game's main thread, with the game's context and words, and `next` the button routine.
    unsafe fn defeat_button(context: *mut c_void, text: *const c_char, next: ButtonFn) -> Option<u32> {
        // without the hook on the way to another screen the second button could do nothing
        if text.is_null() || !ON_DEFEAT.load(Ordering::Acquire) || NEXT_STATE.load(Ordering::Acquire).is_null() {
            return None;
        }
        let game = (*lock(&GAME))?;
        // the game's own Continue tells its campaigns from all else by this, too
        let campaign = unsafe { game.no_objectives.read_volatile() } == 0;
        if !campaign && !crate::swap::port_match() {
            return None;
        }
        let answer = unsafe { with_quit(&game, context, text, next) };
        if QUITS.load(Ordering::Acquire) {
            say("menu: Quit to Menu is pressed after the defeat");
        }
        answer
    }

    /// The same once it is known to be that box.
    unsafe fn with_quit(game: &Game, context: *mut c_void, text: *const c_char, next: ButtonFn) -> Option<u32> {
        let word = |name: &CStr| {
            let words = unsafe { (game.words)(name.as_ptr()) };
            (!words.is_null()).then(|| unsafe { CStr::from_ptr(words) }.to_owned())
        };
        if word(c"defeat_btn")?.as_c_str() != unsafe { CStr::from_ptr(text) } {
            return None;
        }
        let quit = word(c"quittomenu")?;
        let put = |[x, y, w, h]: [f32; 4]| unsafe { (game.place)(context, x, y, w, h) };
        put(DEFEAT_ROWS[0]);
        let again = unsafe { next(context, text) };
        put(DEFEAT_ROWS[1]);
        let quits = unsafe { (game.button)(context, quit.as_ptr()) } & 0xFF != 0;
        if again & 0xFF != 0 || !quits {
            return Some(again);
        }
        QUITS.store(true, Ordering::Release);
        Some(1)
    }

    /// The game goes from one of its screens to another, or to a match.
    unsafe extern "C" fn state_hook(state: i32) {
        // told that Restart is pressed, the game goes to the defeat's score screen
        let quits = QUITS.swap(false, Ordering::AcqRel) && state & 0xFFFF == STATE_DEFEAT;
        let state = if quits { STATE_MENU } else { state };
        let state = std::panic::catch_unwind(|| (*lock(&GAME)).map_or(state, |game| unsafe { begins_again(&game, state) })).unwrap_or(state);
        // the routine looks at the lower half only
        if state & 0xFFFF == STATE_MATCH && ON_CUSTOM.swap(false, Ordering::AcqRel) && !PRESSED.load(Ordering::Acquire) {
            let _ = std::panic::catch_unwind(|| {
                let Some(game) = *lock(&GAME) else { return };
                if let Some(mission) = unsafe { player_starts(&game) } {
                    say(&format!("menu: {} is started from Custom Scenario: it is played as the mission, and does not count for the campaign", mission.name()));
                }
            });
        }
        let next = NEXT_STATE.load(Ordering::Acquire);
        if !next.is_null() {
            unsafe { core::mem::transmute::<*mut c_void, StateFn>(next)(state) }
        }
    }

    /// Where the game goes instead, should this be a way to begin a mission of the campaign again.
    ///
    /// # Safety
    ///
    /// On the game's main thread, with the places in `game` the game's own.
    unsafe fn begins_again(game: &Game, asked: i32) -> i32 {
        let now = i32::from(unsafe { game.state.read_volatile() });
        let before = *lock(&AGAIN);
        let in_menu = ON_PAUSE.load(Ordering::Acquire);
        let (to, again) = goes(now, asked & 0xFFFF, in_menu, before, || unsafe { played(game) });
        *lock(&AGAIN) = again;
        if now == STATE_MATCH && crate::swap::port_match() {
            say(&format!("menu: the match is left for state {}{}, and goes to {to}; to begin again: {again:?}", asked & 0xFFFF, if in_menu { " from its menu" } else { "" }));
        }
        if now == STATE_DEFEAT && to == STATE_MENU && again.is_some() {
            // the main menu would clear it next; the loader then sees no map that it would start again
            unsafe { game.no_objectives.write_volatile(0) };
        }
        if to == asked & 0xFFFF { asked } else { to }
    }

    /// The mission that is played, if it was started from the port's screens.
    unsafe fn played(game: &Game) -> Option<Mission> {
        let mission = unsafe { chosen(game) }.filter(|_| crate::swap::port_match());
        mission.filter(|_| from_menu(mission))
    }

    /// The mission whose map is chosen, or is played.
    unsafe fn chosen(game: &Game) -> Option<Mission> {
        let text = |from: *const u8, room: usize| {
            let bytes = unsafe { core::slice::from_raw_parts(from, room) };
            String::from_utf8_lossy(bytes.split(|b| *b == 0).next().unwrap_or_default()).into_owned()
        };
        // one of the game's own maps has a number, and the path is then another map's
        let number = unsafe { game.map_id.read_unaligned() };
        Mission::of_map(&crate::logic::held(number, || text(game.map_path, MAP_PATH_ROOM)))
    }

    /// The player has pressed Start on the screen for custom scenarios, and the game has just put his
    /// choices there into the match's setup. If the map is one of the missions, they give way to what the map has.
    ///
    /// # Safety
    ///
    /// On the game's main thread, with the places in `game` the game's own.
    unsafe fn player_starts(game: &Game) -> Option<Mission> {
        {
            let mut menu = lock(&MENU);
            (menu.started, menu.last) = (None, None);
        }
        let mission = unsafe { chosen(game) }?;
        unsafe { as_the_map_has_it(game) };
        Some(mission)
    }

    /// Sets the choices of the setup screen to what the map has: its own units, sides and rules.
    unsafe fn as_the_map_has_it(game: &Game) {
        unsafe {
            game.setup.add(SETUP_OPTIONS).cast::<u32>().write_unaligned(0);
            game.setup.add(SETUP_OPPONENTS).write(0);
            game.setup.add(SETUP_RACE).write(RACE_OF_THE_MAP);
        }
    }

    unsafe extern "C" fn begin_hook(context: *mut c_void, name: *const c_char, x: f32, y: f32, w: f32, h: f32, flags: u32) -> i32 {
        let next = NEXT_BEGIN.load(Ordering::Acquire);
        if next.is_null() {
            return 0;
        }
        let answer = unsafe { core::mem::transmute::<*mut c_void, BeginFn>(next)(context, name, x, y, w, h, flags) };
        if name.is_null() {
            return answer;
        }
        ON_THEIRS.store(false, Ordering::Release);
        ON_PAUSE.store(answer != 0 && unsafe { CStr::from_ptr(name) } == c"pause_menu", Ordering::Release);
        ON_DEFEAT.store(answer != 0 && unsafe { CStr::from_ptr(name) } == c"defeat", Ordering::Release);
        if let Some(h) = crate::host() {
            crate::music::tick(h);
        }
        crate::w2back::window(unsafe { CStr::from_ptr(name) }.to_bytes(), w, answer != 0);
        crate::musicrow::window(unsafe { CStr::from_ptr(name) }.to_bytes());
        crate::savelist::window(unsafe { CStr::from_ptr(name) }.to_bytes());
        let ours = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match unsafe { CStr::from_ptr(name) }.to_bytes() {
            b"main_menu" => {
                if let Some(h) = crate::host() {
                    first_in_line(h);
                }
                main_menu();
                answer != 0 && unsafe { leads_on() }.is_some()
            }
            b"campaign_select" if answer != 0 => campaign_window(context, w),
            b"custom_scenario" if answer != 0 => {
                ON_CUSTOM.store(true, Ordering::Release);
                false
            }
            _ => false,
        }));
        // told that the window is not to be filled, the game goes on to end it
        if ours.unwrap_or(false) { 0 } else { answer }
    }

    /// The game is about to draw its main menu. Where that only lies on the way to another screen, nothing
    /// of it is drawn, and the next frame is that screen's.
    unsafe extern "C" fn main_menu_hook() {
        let led = std::panic::catch_unwind(|| {
            let Some(screen) = (unsafe { leads_on() }) else { return false };
            main_menu();
            lock(&MENU).screen = screen;
            if let Some(game) = *lock(&GAME) {
                unsafe { game.no_objectives.write_volatile(0) };
            }
            if let Some(h) = crate::host() {
                // the main menu would have started its song
                crate::music::instead_of_the_main_menu(h, if let Screen::Briefing(mission) = screen { Some(mission.side) } else { None });
            }
            true
        });
        let next = NEXT_MAIN.load(Ordering::Acquire);
        if !led.unwrap_or(false) && !next.is_null() {
            unsafe { core::mem::transmute::<*mut c_void, ScreenFn>(next)() }
        }
    }

    /// Whether the main menu is only on the way: to the briefing of a mission that is begun again; after a mission
    /// of the campaign that was won to the next one's briefing, or after the last to the side's missions; and from a briefing of Warcraft II's that was left to
    /// its missions, from where Previous leads to Warcraft II's campaigns. If so, goes there.
    ///
    /// # Safety
    ///
    /// On the game's main thread, in the main menu's state.
    unsafe fn leads_on() -> Option<Screen> {
        let game = (*lock(&GAME))?;
        let screen = if unsafe { crate::w2back::main_menu() } {
            Screen::Theirs
        } else {
            // both are told once
            let (again, after) = (lock(&AGAIN).take(), crate::campaign::goes_on());
            let screen = again.map(Screen::Briefing).or(after.map(follows))?;
            say(&format!("menu: {} on to {screen:?}", if again.is_some() { "to begin again" } else { "after the victory" }));
            unsafe { (game.to_state)(STATE_CAMPAIGN) };
            screen
        };
        lock(&MENU).screen = screen;
        Some(screen)
    }

    /// The main menu is up: no match is played, no briefing is read, and what the next screens
    /// and the next match need is made ready.
    fn main_menu() {
        ON_CUSTOM.store(false, Ordering::Release);
        {
            let mut menu = lock(&MENU);
            (menu.screen, menu.list, menu.drag, menu.shown, menu.leaves) = (Screen::Games, List::default(), None, None, None);
        }
        crate::swap::match_ends();
        crate::room::stops();
        aloud(None);
        music(crate::music::Screen::Menu);
        if let Some(line) = crate::host().and_then(crate::naming::ready) {
            say(&line);
        }
        if lock(&GAME).is_some_and(|game| game.pictures.is_some()) {
            crate::art::want(Group::Signs);
        }
    }

    fn music(screen: crate::music::Screen) {
        if let Some(h) = crate::host() {
            crate::music::screen(h, screen);
        }
    }

    fn aloud(mission: Option<Mission>) {
        if let Some(line) = crate::hearing::briefing(mission.filter(|_| crate::hearing::reads_aloud())) {
            say(&line);
        }
    }

    /// Reads what the screens after this one show.
    fn ahead(screen: Screen) {
        match screen {
            Screen::Sides => crate::art::want(Group::Maps),
            Screen::Missions(side) => crate::art::want(Group::Room(side)),
            _ => {}
        }
    }

    /// The game's campaign screen has begun its window: fills it, unless Warcraft II's is wanted.
    fn campaign_window(context: *mut c_void, wide: f32) -> bool {
        let Some(game) = *lock(&GAME) else { return false };
        let (screen, list, leaves) = {
            let mut menu = lock(&MENU);
            (menu.screen, menu.list, menu.leaves.take())
        };
        if let Some(mission) = leaves {
            start(&game, mission);
        }
        if screen == Screen::Theirs {
            ON_THEIRS.store(true, Ordering::Release);
            return false;
        }
        // taken out while it is drawn: the game's routines may come back to the hooks
        let before = lock(&MENU).shown.take();
        if before.as_ref().is_none_or(|(of, ..)| *of != screen) {
            say(&format!("menu: shows {screen:?}, {wide} wide"));
            lock(&MENU).since = Some(std::time::Instant::now());
        }
        let stage = crate::art::stage();
        let kept = before.filter(|(of, was, at, had, _)| *of == screen && *was == list && *at == wide && *had == stage);
        let (.., parts) = kept.unwrap_or_else(|| (screen, list, wide, stage, make(&game, screen, list, wide)));
        if game.pictures.is_some() {
            ahead(screen);
        }
        // in the frame between its end and the match it is not begun again
        let briefing = match screen {
            Screen::Briefing(mission) if leaves.is_none() => Some(mission),
            _ => None,
        };
        aloud(briefing);
        music(match briefing {
            Some(mission) => crate::music::Screen::Briefing(mission.side),
            None if leaves.is_none() => crate::music::Screen::Menu,
            None => crate::music::Screen::Match,
        });
        // the film goes where the still picture of the room is, which is not drawn over it
        let films = match briefing.filter(|_| parts.iter().any(|part| matches!(part, Part::Picture(_, Picture::Room(_))))) {
            Some(mission) => unsafe { crate::room::plays(mission.side) },
            None => {
                crate::room::stops();
                false
            }
        };
        let (held, since) = {
            let menu = lock(&MENU);
            (menu.drag, menu.since)
        };
        let seconds = since.map_or(0.0, |since| since.elapsed().as_secs_f32());
        let (press, on_thumb) = unsafe { draw(&game, context, &parts, held.is_some(), films, seconds) };
        let press = press.filter(|_| leaves.is_none());
        let mouse = |at: usize| unsafe { context.cast::<u8>().add(at).cast::<u32>().read_unaligned() };
        let measure = |at: usize| Some(f32::from_bits(mouse(at))).filter(|n| n.is_finite()).unwrap_or(0.0);
        let (down, y) = (mouse(MOUSE_DOWN) != 0, measure(MOUSE_Y));
        // while the thumb is held nothing else is pressed, nor by letting go of it
        let press = if held.is_some() { None } else { press.or_else(|| wheel(&parts, measure(WHEEL))) };
        match held {
            Some((above, from_y)) if down => {
                let (above, from) = pull(above, y - from_y);
                let mut menu = lock(&MENU);
                (menu.list.pulled, menu.list.from) = (Some(above), Some(from));
            }
            Some(_) => {
                let mut menu = lock(&MENU);
                (menu.drag, menu.list.pulled) = (None, None);
            }
            None if on_thumb && down && mouse(MOUSE_CHANGED) != 0 => {
                let thumb = parts.iter().find_map(|part| if let Part::Sign(at, _, Press::Hold) = part { Some(at.y - TRACK_TOP) } else { None });
                lock(&MENU).drag = thumb.map(|above| (above, y));
            }
            None => {}
        }
        lock(&MENU).shown = Some((screen, list, wide, stage, parts));
        match press {
            None | Some(Press::Hold) => {}
            Some(Press::To(to)) => {
                let mut menu = lock(&MENU);
                menu.screen = to;
                // each side's list begins anew; from a briefing it is as it was left
                if screen == Screen::Sides {
                    menu.list = List::default();
                }
            }
            Some(Press::Pick(mission, from)) => {
                say(&format!("menu: {} is picked", mission.name()));
                lock(&MENU).list = List { picked: Some(mission.number), from: Some(from), pulled: None };
            }
            Some(Press::From(from)) => lock(&MENU).list.from = Some(from),
            Some(Press::Leave) => unsafe { (game.to_state)(STATE_MENU) },
            Some(Press::Start(mission)) => {
                aloud(None);
                crate::room::stops();
                say(&format!("menu: {} is started", mission.name()));
                lock(&MENU).leaves = Some(mission);
            }
        }
        true
    }

    /// Whether a picture can be shown: read, and not refused by the game.
    fn have(game: &Game, picture: Picture) -> bool {
        if game.pictures.is_none() || !crate::art::on() {
            return false;
        }
        match lock(&TEXTURES).iter().find(|(it, _)| *it == picture) {
            Some((_, made)) => made.is_some(),
            None => crate::art::waits(picture),
        }
    }

    /// The game's texture of a picture, made when it is first drawn.
    ///
    /// # Safety
    ///
    /// On the game's main thread, while it draws.
    unsafe fn texture(create: TextureFn, picture: Picture) -> Option<*mut Texture> {
        if let Some((_, made)) = lock(&TEXTURES).iter().find(|(it, _)| *it == picture) {
            return made.map(|at| at as *mut Texture);
        }
        let pixels = crate::art::take(picture)?;
        let (wide, high) = (pixels.wide as i32, pixels.high as i32);
        let rgba = pixels.rgba();
        let mut made: *mut Texture = core::ptr::null_mut();
        unsafe { create(&mut made, wide, high, rgba.as_ptr().cast(), FORMAT_RGBA, FILTER_SMOOTH) };
        // the game answers with a texture even where the display's driver made none
        let good = !made.is_null() && unsafe { (*made).name } != 0;
        lock(&TEXTURES).push((picture, good.then_some(made as usize)));
        if !good {
            say(&format!("menu pictures: the game made no texture of {picture:?}"));
            crate::art::changed();
        }
        good.then_some(made)
    }

    fn make(game: &Game, screen: Screen, list: List, wide: f32) -> Vec<Part> {
        let progress = crate::campaign::progress();
        let mission = if let Screen::Briefing(mission) = screen { Some(mission) } else { None };
        let briefing = mission.zip(crate::host()).and_then(|(mission, h)| crate::briefing::of(h, mission).ok());
        let briefing = briefing.map(|b| (b.title, [vec![b.text], b.goals].concat()));
        let trouble = mission.and_then(|mission| map_path(mission).err()).or_else(|| progress.as_ref().err().cloned());
        let of = |mission| crate::briefing::of(crate::host()?, mission).ok();
        let back = crate::host().and_then(|h| crate::briefing::with_texts(h, |texts| texts.get("global_back").cloned()).ok().flatten());
        let on = crate::host().and_then(|h| crate::briefing::with_texts(h, |texts| texts.get("global_continue").cloned()).ok().flatten());
        let objectives = unsafe { words(game, "objectives_header") };
        let told = Told {
            progress: &progress.unwrap_or_default(),
            briefing: briefing.as_ref(),
            place: &|mission| of(mission).map(|b| b.title),
            goals: &|mission| of(mission).map(|b| b.goals).unwrap_or_default(),
            list,
            back: back.as_deref().unwrap_or("Back"),
            on: on.as_deref().unwrap_or("Continue"),
            objectives: &objectives.to_string_lossy(),
            trouble: trouble.as_deref(),
        };
        parts(screen, wide, &told, &|picture| have(game, picture))
    }

    /// The game's own words for a name; the name where it has none.
    ///
    /// # Safety
    ///
    /// On the game's main thread.
    unsafe fn words(game: &Game, name: &str) -> CString {
        let name = CString::new(name).unwrap_or_default();
        let words = unsafe { (game.words)(name.as_ptr()) };
        if words.is_null() { name } else { unsafe { CStr::from_ptr(words) }.to_owned() }
    }

    /// Draws the parts with the game's routines. Answers with the button that was pressed, and whether the
    /// mouse is on the bar's thumb. `held`: the thumb is held, and lit wherever the mouse is. `films`: the
    /// room is there already, as a film. `seconds`: how long the screen has been up.
    ///
    /// # Safety
    ///
    /// On the game's main thread, in a window that has been begun and holds nothing yet.
    unsafe fn draw(game: &Game, context: *mut c_void, parts: &[Part], held: bool, films: bool, seconds: f32) -> (Option<Press>, bool) {
        let own = |text: &str| CString::new(text.replace('\0', " ")).unwrap_or_default();
        let text = |text: &Text| match text {
            Text::Own(words) => own(words),
            Text::Game(name) => unsafe { words(game, name) },
        };
        let place = |p: &Place| unsafe { (game.place)(context, p.x, p.y, p.w, p.h) };
        let mut pressed = None;
        // what the buttons drawn so far do that have the mouse on them
        let mut under: Vec<Press> = if held { vec![Press::Hold] } else { Vec::new() };
        let style = unsafe { context.cast::<u8>().add(BUTTON_STYLE) }.cast::<Style>();
        let theirs = unsafe { style.read_unaligned() };
        // Warcraft I's buttons are the game's own with other pictures, for as long as this draws
        let pictures = parts.iter().any(|part| matches!(part, Part::Picture(..)));
        let buttons = pictures.then(|| unsafe { dressed_in(game, &theirs, crate::art::LOOKS.map(Picture::Button)) }).flatten();
        let button = |words: &CStr, at: &Place| unsafe {
            let state = context.cast::<u8>().add(BUTTON_STATE).cast::<u32>();
            // the game leaves it as it was for a button that cannot be seen
            state.write_unaligned(0);
            place(at);
            let now = (game.button)(context, words.as_ptr()) & 0xFF != 0;
            (now, state.read_unaligned() & UNDER_THE_MOUSE != 0)
        };
        unsafe {
            (game.space_begin)(context, 1, 0.0, 1000);
            for part in parts {
                match part {
                    Part::Picture(_, Picture::Room(_)) if films => {}
                    Part::Picture(at, picture) => {
                        let Some((show, create)) = game.pictures else { continue };
                        let Some(texture) = texture(create, *picture) else { continue };
                        let [a, b, c, d] = words_of(texture, |size| shown(*picture, size, at));
                        place(at);
                        show(context, a, b, c, d);
                    }
                    Part::Frame(at, [dark, lit], press) => {
                        let Some((show, create)) = game.pictures else { continue };
                        let picture = if press.is_some_and(|press| under.contains(&press)) { *lit } else { *dark };
                        let Some(texture) = texture(create, picture) else { continue };
                        let size = ((*texture).wide as u32, (*texture).high as u32);
                        for (at, part) in nine(picture, size, at) {
                            let [a, b, c, d] = words_of(texture, |_| part);
                            place(&at);
                            show(context, a, b, c, d);
                        }
                    }
                    Part::Sign(at, [dark, lit], press) => {
                        let now = if under.contains(press) { *lit } else { *dark };
                        let Some(dress) = dressed_in(game, &theirs, [now, *lit, *lit]) else { continue };
                        style.write_unaligned(dress);
                        let (now, on_it) = button(c" ", at);
                        style.write_unaligned(theirs);
                        if on_it {
                            under.push(*press);
                        }
                        if now && pressed.is_none() {
                            pressed = Some(*press);
                        }
                    }
                    Part::Title(at, words, ink) => {
                        let place_of_colour = context.cast::<u8>().add(TEXT_COLOUR).cast::<u32>();
                        let before = place_of_colour.read_unaligned();
                        place_of_colour.write_unaligned(colour(*ink));
                        place(at);
                        (game.label)(context, text(words).as_ptr(), CENTRED);
                        place_of_colour.write_unaligned(before);
                    }
                    Part::Story(at, words, ink) => {
                        place(&Place { h: at.h + SPARE, ..*at });
                        (game.story)(context, own(words).as_ptr(), colour(*ink));
                    }
                    Part::Rising(at, words, ink) => {
                        // the game's own way: a group shows nothing outside its place
                        place(at);
                        if (game.group_begin)(context, c"w1r_story".as_ptr(), NO_BAR) != 0 {
                            (game.space_begin)(context, 1, 0.0, 1000);
                            place(&Place { x: 0.0, y: risen(seconds), w: at.w, h: at.h + SPARE });
                            (game.story)(context, own(words).as_ptr(), colour(*ink));
                            (game.space_end)(context);
                            (game.group_end)(context);
                        }
                    }
                    Part::Button(at, words, press, picked) => {
                        let words = text(words);
                        if let Some(mut dress) = buttons {
                            if *picked {
                                dress[WORDS_COLOURS] = colour(Ink::Gold);
                            }
                            style.write_unaligned(dress);
                        }
                        if press.is_none() {
                            (game.grey_begin)(context);
                        }
                        let (now, on_it) = button(&words, at);
                        if press.is_none() {
                            (game.grey_end)(context);
                        }
                        style.write_unaligned(theirs);
                        if on_it {
                            under.extend(*press);
                        }
                        if now && pressed.is_none() {
                            pressed = *press;
                        }
                    }
                }
            }
            (game.space_end)(context);
        }
        (pressed, under.contains(&Press::Hold))
    }

    /// A picture as the game's routines take it, in four words: the texture, its size, and the part
    /// of it to show, two numbers a word.
    ///
    /// # Safety
    ///
    /// `texture` is one of the game's.
    unsafe fn words_of(texture: *mut Texture, part: impl Fn((u32, u32)) -> [u16; 4]) -> [u32; 4] {
        let size = unsafe { ((*texture).wide as u32, (*texture).high as u32) };
        let [x, y, w, h] = part(size).map(u32::from);
        [texture as usize as u32, size.0 | size.1 << 16, x | y << 16, w | h << 16]
    }

    /// The style the game draws its buttons by, with these pictures for a button as it is, with the
    /// mouse on it, and pressed, and the colours Warcraft I's buttons have their words in.
    ///
    /// # Safety
    ///
    /// As `draw`.
    unsafe fn dressed_in(game: &Game, theirs: &Style, looks: [Picture; 3]) -> Option<Style> {
        let (_, create) = game.pictures?;
        let mut ours = *theirs;
        for (look, item) in looks.into_iter().zip(ours.as_chunks_mut::<LOOK_WORDS>().0) {
            // a colour, a picture, or one with edges: anything else is not the style this knows
            if item[0] > 2 {
                return None;
            }
            let texture = unsafe { texture(create, look) }?;
            item[0] = A_PICTURE;
            item[1..5].copy_from_slice(&unsafe { words_of(texture, |size| whole(look, size)) });
        }
        ours[WORDS_COLOURS..].copy_from_slice(&[Ink::White, Ink::Gold, Ink::Gold].map(colour));
        Some(ours)
    }

    /// Starts a mission. If that cannot be, its briefing stays.
    fn start(game: &Game, mission: Mission) {
        match map_path(mission).and_then(|path| unsafe { launch(game, mission, &path) }) {
            Ok(()) => {
                let mut menu = lock(&MENU);
                (menu.started, menu.last) = (Some(mission), Some(mission));
            }
            Err(why) => say(&format!("menu: {} could not be started: {why}", mission.name())),
        }
    }

    /// Chooses the map as a click in the game's list does, and presses Start.
    ///
    /// # Safety
    ///
    /// On the game's main thread, on one of the game's screens before a match.
    unsafe fn launch(game: &Game, mission: Mission, path: &CStr) -> Result<(), String> {
        unsafe {
            if (game.check_map)(path.as_ptr()) & 0xFF == 0 {
                return Err("the game does not take the map".to_string());
            }
            core::ptr::write_bytes(game.setup, 0, SETUP_CLEARED);
            game.map_id.write_unaligned(0);
            put(game.map_path, MAP_PATH_ROOM, path.to_bytes());
            game.setup.write(1);
            put(game.setup.add(SETUP_NAME), SETUP_NAME_ROOM, mission.map().as_bytes());
            let mut noted = 0u8;
            PRESSED.store(true, Ordering::Release);
            (game.start)(&StartButton { unused: 0, pressed: &mut noted });
            PRESSED.store(false, Ordering::Release);
            if noted == 0 {
                return Err("the game's Start did nothing".to_string());
            }
            // that took over whatever was last chosen on that screen: here all is as the map has it
            as_the_map_has_it(game);
        }
        Ok(())
    }

    /// Writes a text and its end; it fits, or is cut.
    unsafe fn put(to: *mut u8, room: usize, text: &[u8]) {
        let length = text.len().min(room - 1);
        unsafe {
            core::ptr::copy_nonoverlapping(text.as_ptr(), to, length);
            to.add(length).write(0);
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn a_map_is_found_in_a_folder_in_the_ports_folder() {
            let maps = std::env::temp_dir().join(format!("w1r-maps-{}", std::process::id()));
            let campaign = maps.join("0 port").join("Campaign");
            std::fs::create_dir_all(campaign.join("deeper")).unwrap();
            std::fs::write(campaign.join("W1 human01.pud"), "").unwrap();
            std::fs::write(campaign.join("deeper").join("W1 human02.pud"), "").unwrap();
            std::fs::write(maps.join("W1 human03.pud"), "").unwrap();
            let find = |name: &str| find_map(&maps, name).unwrap();
            let found = [find("W1 human01.pud"), find("W1 human02.pud"), find("W1 human03.pud")];
            // with two of them it is still one
            std::fs::write(maps.join("0 port").join("W1 human01.pud"), "").unwrap();
            let both = find("W1 human01.pud");
            std::fs::remove_dir_all(&maps).unwrap();
            assert_eq!(found, [Some(campaign.join("W1 human01.pud")), None, Some(maps.join("W1 human03.pud"))]);
            assert!(both.is_some());
            assert!(find_map(&maps, "W1 human01.pud").is_err());
        }

        /// The routine for a picture is at one known place in each game program there is here.
        #[test]
        #[ignore = "needs the game: W2R_EXES, a list of its programs with ; between"]
        fn the_picture_routine_is_where_it_should_be() {
            for exe in std::env::var("W2R_EXES").expect("W2R_EXES").split(';') {
                let file = std::fs::read(exe).unwrap();
                let word = |at: usize| u32::from_le_bytes(file[at..at + 4].try_into().unwrap()) as usize;
                let head = word(0x3C);
                let section = head + 24 + (word(head + 20) & 0xFFFF);
                let (from, on_disk) = (word(section + 12), word(section + 20));
                let found = PICTURE_AT.iter().filter(|at| is_picture_routine(&file[**at - from + on_disk..][..0x72])).count();
                assert_eq!(found, 1, "{exe}");
            }
            assert!(!is_picture_routine(&[0x55, 0x8B]));
        }

        /// What is read and changed in the game's drawing context is where its own routines for a button
        /// and for the wheel have it, in each game program there is here.
        #[test]
        #[ignore = "needs the game: W2R_EXES, a list of its programs with ; between"]
        fn the_context_has_its_parts_where_they_should_be() {
            // mov ecx, [style]; mov edx, [ecx + ..]; mov [colour], edx: the words' colour with the mouse on it
            const UNDER: [u8; 9] = [0x8B, 0x4D, 0x18, 0x8B, 0x51, 0x70, 0x89, 0x55, 0xEC];
            const DOWN: [u8; 9] = [0x8B, 0x4D, 0x18, 0x8B, 0x51, 0x74, 0x89, 0x55, 0xEC];
            const NORMAL: [u8; 9] = [0x8B, 0x45, 0x18, 0x8B, 0x48, 0x6C, 0x89, 0x4D, 0xEC];
            assert_eq!([NORMAL[5], UNDER[5], DOWN[5]].map(usize::from), [0, 1, 2].map(|n| (WORDS_COLOURS + n) * 4));
            // add eax, <the state>; push eax; call
            let state = [&[0x05][..], &(BUTTON_STATE as u32).to_le_bytes(), &[0x50, 0xE8]].concat();
            for exe in std::env::var("W2R_EXES").expect("W2R_EXES").split(';') {
                let file = std::fs::read(exe).unwrap();
                let count = |wanted: &[u8]| file.windows(wanted.len()).filter(|at| at == &wanted).count();
                for (name, wanted) in [("normal", &NORMAL[..]), ("under", &UNDER), ("down", &DOWN), ("state", &state)] {
                    assert!(count(wanted) > 0, "{name} in {exe}");
                }
                // movss xmm, [any + <the wheel>]
                for place in [WHEEL, MOUSE_Y] {
                    assert!(file.windows(8).any(|at| at[..3] == [0xF3, 0x0F, 0x10] && at[4..] == (place as u32).to_le_bytes()), "{place:X} in {exe}");
                }
                // mov eax, [context + button * 16 + <down>]; pop ebp; ret, and at a frame's start
                // mov [context + button * 16 + <changed>], 0
                assert!(count(&[&[0x8B, 0x84, 0x01][..], &(MOUSE_DOWN as u32).to_le_bytes(), &[0x5D, 0xC3]].concat()) > 0, "down in {exe}");
                assert!(count(&[&[0xC7, 0x84, 0x10][..], &(MOUSE_CHANGED as u32).to_le_bytes(), &[0; 4]].concat()) > 0, "changed in {exe}");
            }
        }

        static MATCH: Mutex<[u8; 0x100]> = Mutex::new([0xAA; 0x100]);

        unsafe extern "C" fn yes(_: *const c_char) -> u32 {
            0xFFFF_FF01
        }
        unsafe extern "C" fn no(_: *const c_char) -> u32 {
            0xFFFF_FF00
        }
        unsafe extern "C" fn nothing(_: *mut c_void) {}
        unsafe extern "C" fn label(_: *mut c_void, _: *const c_char, _: i32) {}
        unsafe extern "C" fn story(_: *mut c_void, _: *const c_char, _: u32) {}
        unsafe extern "C" fn group(_: *mut c_void, _: *const c_char, _: u32) -> i32 {
            0
        }
        unsafe extern "C" fn space(_: *mut c_void, _: i32, _: f32, _: i32) {}
        unsafe extern "C" fn place(_: *mut c_void, _: f32, _: f32, _: f32, _: f32) {}
        unsafe extern "C" fn words(name: *const c_char) -> *const c_char {
            name
        }
        unsafe extern "C" fn state(_: i32) {}
        /// As the game's: asks the button, and only then notes the press.
        unsafe extern "thiscall" fn start(it: *const StartButton) {
            if unsafe { button_hook(core::ptr::null_mut(), c"Start".as_ptr()) } & 0xFF != 0 {
                unsafe { *(*it).pressed = 1 };
            }
        }

        #[test]
        fn a_mission_is_set_up_as_the_map_has_it() {
            let mut setup = MATCH.lock().unwrap();
            let (mut path, mut id, mut flag, mut now) = ([0xAAu8; MAP_PATH_ROOM], 7u16, 1u8, 7u16);
            let mut game = Game {
                label,
                story,
                group_begin: group,
                group_end: nothing,
                space_begin: space,
                space_end: nothing,
                place,
                grey_begin: nothing,
                grey_end: nothing,
                words,
                to_state: state,
                check_map: no,
                button: button_hook,
                start,
                pictures: None,
                setup: setup.as_mut_ptr(),
                map_path: path.as_mut_ptr(),
                map_id: &mut id,
                no_objectives: &mut flag,
                state: &raw const now,
            };
            let mission = Mission { side: Side::Orc, number: 3 };
            assert!(unsafe { launch(&game, mission, c"C:\\Maps\\W1 orc03.pud") }.is_err());
            assert_eq!((setup[0], id), (0xAA, 7), "a map the game refuses changes nothing");
            game.check_map = yes;
            assert_eq!(unsafe { launch(&game, mission, c"C:\\Maps\\W1 orc03.pud") }, Ok(()));
            assert!(!PRESSED.load(Ordering::Acquire));
            assert_eq!((id, &path[..22]), (0, &b"C:\\Maps\\W1 orc03.pud\0\xAA"[..]));
            assert_eq!((setup[0], &setup[0x10..0x1A]), (1, &b"W1 orc03\0\0"[..]));
            assert_eq!((&setup[8..12], setup[0xEC], setup[0xF0], setup[0xED]), (&[0; 4][..], 0, 2, 0xAA));

            // started by hand: a mission gives up the choices made there, and no longer counts
            lock(&MENU).last = Some(mission);
            assert!(from_menu(Some(mission)) && !from_menu(None));
            let chosen = |setup: &mut [u8; 0x100]| {
                setup[8..12].fill(7);
                (setup[0xEC], setup[0xF0]) = (3, 1);
            };
            chosen(&mut setup);
            assert_eq!(unsafe { player_starts(&game) }, Some(mission));
            assert_eq!((&setup[8..12], setup[0xEC], setup[0xF0]), (&[0; 4][..], 0, 2));
            assert!(!from_menu(Some(mission)));
            // one of the game's own maps, with the path of the match before still there
            id = 0x53CD;
            game.map_id = &mut id;
            chosen(&mut setup);
            assert_eq!(unsafe { player_starts(&game) }, None);
            assert_eq!((&setup[8..12], setup[0xEC], setup[0xF0]), (&[7; 4][..], 3, 1));
            id = 0;
            game.map_id = &mut id;
            // any other map is as it was chosen
            path[..14].copy_from_slice(b"C:\\Maps\\a.pud\0");
            chosen(&mut setup);
            assert_eq!(unsafe { player_starts(&game) }, None);
            assert_eq!((&setup[8..12], setup[0xEC], setup[0xF0]), (&[7; 4][..], 3, 1));

            // the defeat box: Restart as it was, and a second button that leads to the main menu instead
            use core::sync::atomic::AtomicI32;
            static DOWN: AtomicI32 = AtomicI32::new(0);
            static WENT: AtomicI32 = AtomicI32::new(0);
            unsafe extern "C" fn itself(name: *const c_char) -> *const c_char {
                name
            }
            /// 1: Restart is pressed; 2: the other.
            unsafe extern "C" fn box_button(_: *mut c_void, text: *const c_char) -> u32 {
                let number = if unsafe { CStr::from_ptr(text) } == c"defeat_btn" { 1 } else { 2 };
                0xAB00 | u32::from(DOWN.load(Ordering::Relaxed) == number)
            }
            unsafe extern "C" fn goes_to(state: i32) {
                WENT.store(state, Ordering::Relaxed);
            }
            (game.words, game.button) = (itself, box_button);
            let none = core::ptr::null_mut();
            let before = NEXT_STATE.swap(goes_to as StateFn as *mut c_void, Ordering::AcqRel);
            assert_eq!(unsafe { with_quit(&game, none, c"Continue".as_ptr(), box_button) }, None);
            // (the button, whether the box is told it was pressed, and where the game's 7 then leads)
            for (down, told, to) in [(0, 0, 7), (1, 1, 7), (2, 1, 4), (1, 1, 7)] {
                DOWN.store(down, Ordering::Relaxed);
                assert_eq!(unsafe { with_quit(&game, none, c"defeat_btn".as_ptr(), box_button) }.map(|answer| answer & 0xFF), Some(told));
                unsafe { state_hook(STATE_DEFEAT) };
                assert_eq!(WENT.load(Ordering::Relaxed), to, "button {down}");
            }
            NEXT_STATE.store(before, Ordering::Release);

            // after the defeat the loader is to see no map to start again; in the match the flag stays
            ON_PAUSE.store(false, Ordering::Release);
            for (at, asked, again, to, left) in [(7, 4, Some(mission), 4, 0), (7, 4, None, 4, 1), (5, 3, Some(mission), 4, 1), (5, 3, None, 3, 1), (3, 7, None, 7, 1), (3, 12, None, 12, 1), (3, 5, None, 5, 1)] {
                (flag, now) = (1, at);
                (game.no_objectives, game.state) = (&mut flag, &raw const now);
                *lock(&AGAIN) = again;
                // no match on a map of the port's is played here, so nothing begins again by itself
                assert_eq!(unsafe { begins_again(&game, asked) }, to, "{at} to {asked}");
                assert_eq!((unsafe { game.no_objectives.read() }, lock(&AGAIN).take()), (left, again), "{at} to {asked}");
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::goals::Verdict;

    const WIDE: f32 = 3840.0;
    const FIRST: Mission = Mission { side: Side::Human, number: 1 };

    fn made(screen: Screen, wide: f32, progress: &Progress, trouble: Option<&str>, pictures: bool) -> Vec<Part> {
        listed(screen, wide, progress, trouble, pictures, List::default())
    }

    fn listed(screen: Screen, wide: f32, progress: &Progress, trouble: Option<&str>, pictures: bool, list: List) -> Vec<Part> {
        let story = ("A place".to_string(), vec!["What happened.".to_string(), "-A goal".into(), "-Another".into()]);
        let place = |mission: Mission| (mission.number != 2).then(|| format!("Place {}", mission.number));
        let goals = |_| vec!["-A goal".to_string(), "-Another".into()];
        parts(screen, wide, &Told { progress, briefing: Some(&story), place: &place, goals: &goals, list, back: "Back", on: "Continue", objectives: "Goals", trouble }, &|_| pictures)
    }

    fn buttons(parts: &[Part]) -> Vec<(Text, Option<Press>)> {
        parts.iter().filter_map(|part| if let Part::Button(_, text, press, _) = part { Some((text.clone(), *press)) } else { None }).collect()
    }

    #[test]
    fn their_way_back_is_told_from_their_other_buttons() {
        assert!(goes_back(true, true, b"Zurueck", b"Zurueck"));
        assert!(!goes_back(true, true, b"Orcs", b"Zurueck"));
        assert!(!goes_back(true, false, b"Zurueck", b"Zurueck"), "not pressed");
        assert!(!goes_back(false, true, b"Zurueck", b"Zurueck"), "another screen's");
        assert!(!goes_back(true, true, b"", b""));
    }

    /// Each way the game, the loader and other plugins have to begin a map again, from state to state.
    #[test]
    fn a_mission_begun_again_has_its_briefing() {
        let asks = |in_menu: bool, played: Option<Mission>, asked: &[(i32, i32)]| {
            let (mut again, mut went) = (None, Vec::new());
            for (now, to) in asked {
                let (to, next) = goes(*now, *to, in_menu, again, || played);
                again = next;
                went.push(to);
            }
            (went, again)
        };
        let way = |played, asked: &[(i32, i32)]| asks(false, played, asked);
        let first = Some(FIRST);
        // the defeat box's Restart or a surrender, then Continue: as the game has it, and with the loader, which
        // makes 5 of the 4, so that the game asks for the match next
        assert_eq!(way(first, &[(3, 7), (7, 4)]), (vec![7, 4], first));
        assert_eq!(way(first, &[(3, 7), (7, 4), (5, 3)]), (vec![7, 4, 4], first));
        // Restart in the match; and where a plugin makes 5 of a 7, no score screen
        assert_eq!(way(first, &[(3, 12)]), (vec![4], first));
        assert_eq!(way(first, &[(3, 7), (5, 3)]), (vec![7, 4], first));
        // and with the loader, which has Restart ask for the map's loading (seq 492)
        assert_eq!(asks(true, first, &[(3, 5)]), (vec![4], first));
        assert_eq!(asks(true, first, &[(3, 12)]), (vec![4], first));
        // out of the same menu to the main menu or to Windows, and a surrender
        for (other, again) in [(4, None), (2, None), (7, first)] {
            assert_eq!(asks(true, first, &[(3, other)]), (vec![other], again));
        }
        assert_eq!(asks(true, None, &[(3, 5), (5, 3)]), (vec![5, 3], None));
        // a saved game that is loaded is played on
        assert_eq!(way(first, &[(3, 5), (5, 3)]), (vec![5, 3], None));
        // a saved game is loaded, the match is won, or left for the menu or for Windows
        for other in [5, 6, 4, 2] {
            assert_eq!(way(first, &[(3, other)]), (vec![other], None));
        }
        // Warcraft II's missions, other maps, and a mission started by hand go as they always did
        assert_eq!(way(None, &[(3, 7), (7, 5), (5, 3), (3, 12), (12, 5), (5, 3), (3, 5), (5, 3)]), (vec![7, 5, 3, 12, 5, 3, 5, 3], None));
    }

    #[test]
    fn a_victory_leads_to_the_next_briefing() {
        use crate::campaign::After;
        assert_eq!(follows(After::Mission(FIRST)), Screen::Briefing(FIRST));
        assert_eq!(follows(After::All(Side::Orc)), Screen::Missions(Side::Orc));
    }

    #[test]
    fn every_screen_leads_on_and_back() {
        let p = Progress::default();
        for pictures in [false, true] {
            let of = |screen| buttons(&made(screen, WIDE, &p, None, pictures)).into_iter().filter_map(|(_, press)| press).collect::<Vec<_>>();
            assert_eq!(of(Screen::Games), [Press::To(Screen::Sides), Press::To(Screen::Theirs), Press::Leave]);
            assert_eq!(of(Screen::Sides), [Press::To(Screen::Missions(Side::Orc)), Press::To(Screen::Missions(Side::Human)), Press::To(Screen::Games)]);
            let begin = Press::To(Screen::Briefing(FIRST));
            let missions: &[Press] = if pictures { &[Press::Pick(FIRST, 0), Press::To(Screen::Sides), begin] } else { &[begin, Press::To(Screen::Sides)] };
            assert_eq!(of(Screen::Missions(Side::Human)), missions);
            let back = Press::To(Screen::Missions(Side::Human));
            let briefing: &[Press] = if pictures { &[back, Press::Start(FIRST)] } else { &[Press::Start(FIRST), back] };
            assert_eq!(of(Screen::Briefing(FIRST)), briefing);
            // where the mission cannot be started there is always a way back
            let stuck = buttons(&made(Screen::Briefing(FIRST), WIDE, &p, Some("no map"), pictures));
            assert!(stuck.iter().any(|(_, press)| *press == Some(back)) && !stuck.iter().any(|(_, press)| *press == Some(Press::Start(FIRST))));
            assert!(made(Screen::Theirs, WIDE, &p, None, pictures).is_empty());
        }
    }

    #[test]
    fn locked_missions_cannot_be_pressed() {
        let mut p = Progress::default();
        p.record(Mission { side: Side::Orc, number: 1 }, Verdict::Won);
        let own = |text: &str| Text::Own(text.into());
        for (pictures, names, rows) in [(false, ["Mission 1: won", "Mission 2: next", "Mission 3: locked"], 12), (true, ["I. Place 1", "Mission 2", "III. Place 3"], 10)] {
            let missions = buttons(&made(Screen::Missions(Side::Orc), WIDE, &p, None, pictures));
            assert_eq!(missions.len(), rows + if pictures { 2 } else { 1 });
            assert_eq!(missions.iter().filter(|(_, press)| press.is_none()).count(), rows - 2);
            for ((is, press), (name, open)) in missions.iter().zip(names.into_iter().zip([true, true, false])) {
                assert_eq!((is, press.is_some()), (&own(name), open));
            }
        }
    }

    /// The story comes in from below, rises evenly and comes to rest under the name; the longest there is
    /// (779 letters, in German, some 26 wide each) is then to be seen whole.
    #[test]
    fn a_story_rises_and_rests() {
        let high = TEXT[3];
        assert!(risen(0.0) >= high, "nothing of it is seen at first");
        assert!((risen(10.0) - risen(11.0) - RISES).abs() < 0.01);
        assert_eq!((risen(high / RISES), risen(1e6)), (RESTS, RESTS));
        let parts = made(Screen::Briefing(FIRST), WIDE, &Progress::default(), None, true);
        let Some(Part::Rising(at, text, _)) = parts.iter().find(|part| matches!(part, Part::Rising(..))) else { panic!("{parts:?}") };
        assert_eq!((text.as_str(), at.h), ("What happened.", high));
        let lines = (779.0 * 26.0 / (at.w - 150.0)).ceil();
        assert!(RESTS + lines * 81.0 <= high, "{lines} lines");
    }

    /// The list shows ten missions and moves by a row; what is picked is what Start Game starts.
    #[test]
    fn the_list_moves_and_a_mission_is_picked() {
        let mut p = Progress::default();
        let orc = |number| Mission { side: Side::Orc, number };
        for number in 1..=11 {
            p.record(orc(number), Verdict::Won);
        }
        let of = |list| listed(Screen::Missions(Side::Orc), WIDE, &p, None, true, list);
        let rows = |parts: &[Part]| {
            let rows: Vec<_> = parts.iter().filter_map(|part| if let Part::Button(_, _, Some(Press::Pick(m, from)), picked) = part { Some((m.number, *from, *picked)) } else { None }).collect();
            assert_eq!(rows.len(), 10);
            (rows[0].0, rows[0].1, rows.iter().find(|row| row.2).map(|row| row.0))
        };
        let starts = |parts: &[Part], number| buttons(parts).contains(&(Text::Game("customscenario_start"), Some(Press::To(Screen::Briefing(orc(number))))));
        // the next one is shown at first, at the end of the list
        let last = of(List::default());
        assert_eq!(rows(&last), (3, 2, Some(12)));
        assert!(starts(&last, 12));
        assert_eq!((wheel(&last, 1.0), wheel(&last, -1.0), wheel(&last, 0.0)), (Some(Press::From(1)), None, None));
        let between = of(List { picked: Some(1), from: Some(1), pulled: None });
        assert_eq!(rows(&between), (2, 1, None));
        assert!(starts(&between, 1));
        assert_eq!((wheel(&between, 1.0), wheel(&between, -1.0)), (Some(Press::From(0)), Some(Press::From(2))));
        // with all won the last is
        p.record(orc(12), Verdict::Won);
        assert!(starts(&listed(Screen::Missions(Side::Orc), WIDE, &p, None, true, List::default()), 12));
        assert_eq!(wheel(&made(Screen::Games, WIDE, &p, None, true), 1.0), None);
    }

    #[test]
    fn the_thumb_is_dragged() {
        assert_eq!(pull(0.0, 0.0), (0.0, 0));
        assert_eq!(pull(0.0, 60.0), (60.0, 0));
        assert_eq!(pull(0.0, 80.0), (80.0, 1));
        assert_eq!(pull(NOTCH, NOTCH), (2.0 * NOTCH, MISSIONS - ROWS));
        // it stops at the ends, however far the mouse goes
        assert_eq!((pull(0.0, 5000.0), pull(NOTCH, -5000.0)), ((TRACK - THUMB, 2), (0.0, 0)));
        // and is drawn where the mouse has it, not at a row's place
        let list = List { picked: Some(1), from: Some(0), pulled: Some(60.0) };
        let parts = listed(Screen::Missions(Side::Orc), WIDE, &Progress::default(), None, true, list);
        assert!(parts.iter().any(|part| matches!(part, Part::Frame(at, _, Some(Press::Hold)) if at.y == TRACK_TOP + 60.0)));
    }

    /// The game leaves out a line that does not fit whole: 81 high, as its font is. Goals were left out so.
    #[test]
    fn every_text_has_room_for_its_lines() {
        for wide in [2700.0, WIDE] {
            for (screen, texts) in [(Screen::Missions(Side::Orc), 3), (Screen::Briefing(FIRST), 1)] {
                let places: Vec<Place> = made(screen, wide, &Progress::default(), None, true).into_iter().filter_map(|part| if let Part::Story(at, ..) | Part::Rising(at, ..) = part { Some(at) } else { None }).collect();
                assert_eq!(places.len(), texts);
                assert!(places.iter().all(|at| at.h >= 82.0 && at.h + SPARE >= 82.0 * (at.h / LINE).floor() + 8.0), "{places:?}");
            }
        }
    }

    /// Each emblem and each name lights up with its button, and does the same.
    #[test]
    fn a_sign_goes_with_a_button_before_it() {
        for (screen, count) in [(Screen::Games, 2), (Screen::Sides, 2)] {
            let parts = made(screen, WIDE, &Progress::default(), None, true);
            let mut seen = 0;
            for (n, part) in parts.iter().enumerate() {
                if let Part::Sign(_, [dark, lit], press) = part {
                    seen += 1;
                    assert_ne!(dark, lit);
                    assert!(parts[..n].iter().any(|before| matches!(before, Part::Button(_, _, Some(does), _) if does == press)));
                }
            }
            assert_eq!(seen, count);
        }
    }

    #[test]
    fn a_frame_keeps_its_corners() {
        let of = |w, h| nine(Picture::Frame(Frame::List), (248, 248), &Place { x: 10.4, y: 20.0, w, h });
        let big = of(1000.0, 500.0);
        assert_eq!((big[0].0, big[0].1), (Place { x: 10.0, y: 20.0, w: 72.0, h: 72.0 }, [0, 0, 72, 72]));
        assert_eq!((big[4].0, big[4].1), (Place { x: 82.0, y: 92.0, w: 856.0, h: 356.0 }, [72, 72, 104, 104]));
        assert_eq!(big[8].1, [176, 176, 72, 72]);
        // no gap between two pieces, and small places have small corners
        for pieces in [big, of(124.0, 300.0)] {
            for row in pieces.chunks(3) {
                assert!(row.windows(2).all(|two| two[0].0.x + two[0].0.w == two[1].0.x && two[1].0.w > 0.0));
            }
        }
        assert_eq!(of(124.0, 300.0)[0].0.h, 36.0);
    }

    #[test]
    fn a_mission_without_its_map_cannot_be_started() {
        for pictures in [false, true] {
            let it = made(Screen::Briefing(FIRST), WIDE, &Progress::default(), Some("no map"), pictures);
            let on = if pictures { Text::Own("Continue".into()) } else { Text::Game("customscenario_start") };
            assert!(buttons(&it).contains(&(on, None)));
            assert!(it.iter().any(|part| matches!(part, Part::Story(_, text, _) if text == "no map")));
        }
    }

    #[test]
    fn a_screen_without_one_of_its_pictures_is_plain() {
        let p = Progress::default();
        let told = Told { progress: &p, briefing: None, place: &|_| None, goals: &|_| Vec::new(), list: List::default(), back: "Back", on: "Continue", objectives: "Goals", trouble: None };
        for (screen, missing) in [(Screen::Games, Picture::TheirLogo), (Screen::Sides, Picture::Emblem(Side::Orc, Light::Dark)), (Screen::Missions(Side::Orc), Picture::Frame(Frame::Goals)), (Screen::Briefing(FIRST), Picture::Room(Side::Human))] {
            assert_eq!(parts(screen, WIDE, &told, &|it| it != missing), plain(screen, WIDE, &told));
        }
        // one that is only an ornament is left out
        assert_eq!(parts(Screen::Games, WIDE, &told, &|it| it != Picture::Banner).len() + 1, parts(Screen::Games, WIDE, &told, &|_| true).len());
    }

    #[test]
    fn a_picture_fills_its_place_in_its_own_shape() {
        let place = |w, h| Place { x: 0.0, y: 0.0, w, h };
        assert_eq!(part_of((2000, 1248), &place(2000.0, 1248.0), 0.5), [0, 0, 2000, 1248]);
        assert_eq!(part_of((2000, 1248), &place(4000.0, 2000.0), 0.5), [0, 124, 2000, 1000]);
        assert_eq!(part_of((2000, 1248), &place(4000.0, 2000.0), 1.0), [0, 248, 2000, 1000]);
        assert_eq!(part_of((2000, 1000), &place(500.0, 500.0), 0.0), [500, 0, 1000, 1000]);
    }

    /// Writes the screens' parts down, with Warcraft I's own texts, for a drawing of them to look at.
    #[test]
    #[ignore = "needs Warcraft I on this computer, and W1R_MENU_PARTS: the file to write"]
    fn the_screens_written_down() {
        let Ok(file) = std::env::var("W1R_MENU_PARTS") else { return };
        let mut p = Progress::default();
        for number in 1..=4 {
            p.record(Mission { side: Side::Human, number }, Verdict::Won);
        }
        let mut out = String::new();
        for screen in [Screen::Games, Screen::Sides, Screen::Missions(Side::Human), Screen::Missions(Side::Orc), Screen::Briefing(Mission { side: Side::Human, number: 4 }), Screen::Briefing(Mission { side: Side::Orc, number: 10 })] {
            let of = |mission| crate::briefing::usual(mission);
            let briefing = if let Screen::Briefing(mission) = screen { of(mission).map(|b| (b.title, [vec![b.text], b.goals].concat())) } else { None };
            // the orcs' list at its end, to see both
            let list = List { picked: None, from: (screen == Screen::Missions(Side::Orc)).then_some(2), pulled: None };
            out += &format!("screen\t{screen:?}\n");
            for part in parts(screen, WIDE, &Told { progress: &p, briefing: briefing.as_ref(), place: &|m| of(m).map(|b| b.title), goals: &|m| of(m).map(|b| b.goals).unwrap_or_default(), list, back: "Back", on: "Continue", objectives: "Objectives", trouble: None }, &|_| true) {
                let words = |text| if let Text::Own(text) = text { text } else { format!("{text:?}") };
                let (at, kind, what) = match part {
                    Part::Frame(at, its, press) => (at, format!("frame {} {press:?}", edge(its[0])), format!("{:?}|{:?}", its[0], its[1])),
                    Part::Sign(at, its, press) => (at, format!("sign {press:?}"), format!("{:?}|{:?}", its[0], its[1])),
                    Part::Picture(at, it) => (at, format!("picture {}", hangs(it)), format!("{it:?}")),
                    Part::Title(at, text, ink) => (at, format!("title {ink:?}"), words(text)),
                    Part::Story(at, text, ink) => (at, format!("story {ink:?}"), text),
                    Part::Rising(at, text, ink) => (at, format!("rising {ink:?}"), text),
                    Part::Button(at, text, press, picked) => (at, format!("button {} {picked} {press:?}", press.is_some()), words(text)),
                };
                out += &format!("{kind}\t{}\t{}\t{}\t{}\t{what}\n", at.x, at.y, at.w, at.h);
            }
        }
        std::fs::write(file, out).unwrap();
    }

    #[test]
    fn nothing_lies_over_anything_else() {
        // the narrowest and a wide display
        for wide in [2700.0, WIDE, 5120.0] {
            for (screen, pictures) in [Screen::Games, Screen::Sides, Screen::Missions(Side::Orc), Screen::Briefing(FIRST)].into_iter().flat_map(|screen| [(screen, false), (screen, true)]) {
                let parts = made(screen, wide, &Progress::default(), Some("no map"), pictures);
                assert_eq!(matches!(parts[0], Part::Picture(..)), pictures, "{screen:?}");
                // pictures come first where words lie over them, and those words are not dark
                let dark = parts.iter().any(|part| matches!(part, Part::Title(_, _, Ink::Dark) | Part::Story(_, _, Ink::Dark)));
                assert!(!(pictures && dark), "{screen:?}");
                let places: Vec<Place> = parts
                    .into_iter()
                    .filter_map(|part| match part {
                        // between the emblems, whose upper corners are empty
                        Part::Picture(_, Picture::Logo) if screen == Screen::Sides => None,
                        // grounds for what lies over them
                        Part::Picture(_, Picture::Backdrop | Picture::Room(_) | Picture::Shade | Picture::Bar(Bar::Track, _)) | Part::Frame(..) => None,
                        Part::Picture(at, _) | Part::Sign(at, ..) | Part::Title(at, ..) | Part::Story(at, ..) | Part::Rising(at, ..) | Part::Button(at, ..) => Some(at),
                    })
                    .collect();
                for (n, a) in places.iter().enumerate() {
                    assert!(a.x >= 0.0 && a.x + a.w <= wide && a.y >= 0.0 && a.y + a.h <= SCREEN, "{screen:?} {a:?}");
                    for b in &places[n + 1..] {
                        assert!(a.x + a.w <= b.x || b.x + b.w <= a.x || a.y + a.h <= b.y || b.y + b.h <= a.y, "{screen:?} {pictures} {wide} {a:?} {b:?}");
                    }
                }
            }
        }
    }
}
