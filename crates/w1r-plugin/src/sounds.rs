//! Warcraft I's sounds in place of Warcraft II's, on the port's maps (since 0.13.0).
//!
//! **No sound is in the plugin, and no file of Warcraft II's is changed.** When the game asks for
//! one of its sounds, `instead` answers with the Warcraft I file to open in its place, as a path
//! under the player's own Warcraft I Remastered `x86\Data` folder (`briefing::w1_data`), or with
//! nothing, and then the game gets its own. Whether the port's map is loading, and single player,
//! is decided by the caller, as for the pictures.
//!
//! **Warcraft I's files are handed over as they are.** All of them are one channel, 11025 a second,
//! 8-bit. Warcraft II's are mostly 22050 and 16-bit, but it ships four game sounds of its own in
//! Warcraft I's form (`Gamesfx\Misc\WARTHOG.wav` among them, read 2026-12-30), so its sound
//! player takes that form. Not yet heard in a game.
//!
//! What the game asks for, seen in the lists of file reads of 2026-12-30: `Gamesfx\orc\owhat1.wav`,
//! `Gamesfx\misc\sword1.wav`, `Sfx\Button.wav`, `Music\ORC2_r.WAV`, `Speech\orc_1_1.wav`; `asked`
//! is given here in the form of `swap::normal` (lower case, forward slashes).
//!
//! Left out on purpose:
//! - **Music.** Warcraft I's is OGG, and the game asks for WAV. Converting needs an OGG decoder,
//!   which the port does not have yet.
//! - **Menu sounds** (`Sfx\Button.wav`, `Sfx\Menu.wav`): the menus are shared with Warcraft II.
//!   `MENU` names Warcraft I's two for the port's own screens.
//! - **Speech** (`Speech\...`): it belongs to Warcraft II's campaign. The port's briefing plays
//!   Warcraft I's own (`briefing_speech`, `victory_speech`, `defeat_speech`).

/// Warcraft I's sound effects and unit lines, under its `x86\Data`.
const SFX: &str = "sound/sfx/";
const SPEECH: &str = "sound/speech/";

/// Farms, lumber mills and gold mines: Warcraft I has no sound for them. The player chooses at the
/// first install of the port (Maxx444, 2026-12-30); Warcraft II's own is the default.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NoWarcraftISound {
    KeepWarcraftII,
    Quiet,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Choices {
    pub farm_mill_mine: NoWarcraftISound,
}

impl Default for Choices {
    fn default() -> Choices {
        Choices { farm_mill_mine: NoWarcraftISound::KeepWarcraftII }
    }
}

/// What the game gets in place of the sound it asked for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Instead {
    /// This file under Warcraft I's `x86\Data` (forward slashes).
    WarcraftI(String),
    /// Nothing to hear: the caller hands over a file of `silence()`.
    Quiet,
}

/// One of Warcraft II's voices, the unit it is heard from on the port's maps, and how many of
/// each kind of line it has. A folder that is not here keeps its own lines.
struct Voice {
    folder: &'static str,
    human: bool,
    /// The file names' stems: "what", "yes", "annoyed", "ready", "work done".
    what: &'static str,
    yes: &'static str,
    annoyed: &'static [&'static str],
    ready: &'static str,
    done: &'static str,
}

/// Read 2026-12-30 from Warcraft II's `Data\Gamesfx`. The shared Human and Orc voices, and the voices
/// of the units that stand in for Warcraft I's on the port's maps (`crates/w1r-port/src/unitart.rs`):
/// Peasant, Knight, Elven Archer, Mage (the Conjurer), Ogre (the Raider), Troll (the Spearman), Peon,
/// Death Knight (the Warlock). `Hdempis4-7` and `Odempis4-7` are more annoyed lines.
const VOICES: &[Voice] = &[
    Voice { folder: "human", human: true, what: "hwhat", yes: "hyessir", annoyed: &["hpissed", "hdempis"], ready: "hready", done: "hwrkdone" },
    Voice { folder: "peasant", human: true, what: "pswhat", yes: "psyessr", annoyed: &["pspissd"], ready: "psready", done: "pswrkdon" },
    Voice { folder: "knight", human: true, what: "knwhat", yes: "knyessr", annoyed: &["knpissd"], ready: "knready", done: "" },
    // the Paladin is the Cleric, the Ogre-Mage the Necrolyte (`w1_formats::pud::stand_in`)
    Voice { folder: "paladin", human: true, what: "pkwhat", yes: "pkyessr", annoyed: &["pkpissd"], ready: "pkready", done: "" },
    Voice { folder: "elves", human: true, what: "ewhat", yes: "eyessir", annoyed: &["epissed"], ready: "eready", done: "" },
    Voice { folder: "wizard", human: true, what: "wzwhat", yes: "wzyessr", annoyed: &["wzpissd"], ready: "wzready", done: "" },
    Voice { folder: "orc", human: false, what: "owhat", yes: "oyessir", annoyed: &["opissed", "odempis"], ready: "oready", done: "owrkdone" },
    Voice { folder: "ogre", human: false, what: "ogwhat", yes: "ogyessr", annoyed: &["ogpissd"], ready: "ogready", done: "" },
    Voice { folder: "ogremage", human: false, what: "omwhat", yes: "omyessr", annoyed: &["ompissd"], ready: "omready", done: "" },
    Voice { folder: "troll", human: false, what: "trwhat", yes: "tryessr", annoyed: &["trpissd"], ready: "trready", done: "" },
    Voice { folder: "peon", human: false, what: "", yes: "", annoyed: &[], ready: "pnready", done: "" },
    Voice { folder: "deathknt", human: false, what: "dkwhat", yes: "dkyessr", annoyed: &["dkpissd"], ready: "dkready", done: "" },
];

/// Warcraft I's lines of each kind: five "what", two "yes" for the Human and four for the Orc,
/// three annoyed, one each of the rest. Where Warcraft II has more, the lines go round again.
fn line(human: bool, kind: &str, n: usize) -> String {
    let p = if human { 'h' } else { 'o' };
    let n = n.max(1) - 1;
    match kind {
        "what" => format!("{p}what{}", n % 5 + 1),
        "yes" => format!("{p}yessir{}", n % if human { 2 } else { 4 } + 1),
        "annoyed" => format!("{p}pissed{}", n % 3 + 1),
        other => format!("{p}{other}"),
    }
}

/// The number at the end of a stem, if `name` is `stem` and a number (`hwhat3` -> 3).
fn numbered(name: &str, stem: &str) -> Option<usize> {
    let rest = name.strip_prefix(stem)?;
    (!stem.is_empty() && !rest.is_empty() && rest.bytes().all(|b| b.is_ascii_digit())).then(|| rest.parse().ok()).flatten()
}

fn voice_line(folder: &str, name: &str) -> Option<String> {
    let v = VOICES.iter().find(|v| v.folder == folder)?;
    if let Some(n) = numbered(name, v.what) {
        return Some(line(v.human, "what", n));
    }
    if let Some(n) = numbered(name, v.yes) {
        return Some(line(v.human, "yes", n));
    }
    if let Some(n) = v.annoyed.iter().find_map(|stem| numbered(name, stem)) {
        return Some(line(v.human, "annoyed", n));
    }
    let single = [(v.ready, "ready"), (v.done, "wrkdone"), ("hdead", "dead"), ("odead", "dead"), ("hhelp1", "help1"), ("hhelp2", "help2"), ("ohelp1", "help1"), ("ohelp2", "help2")];
    single.iter().find(|(theirs, _)| !theirs.is_empty() && *theirs == name).map(|(_, kind)| line(v.human, kind, 1))
}

/// Weapons, spells and buildings with a Warcraft I sound: Warcraft II's file (folder and name under
/// `Gamesfx`) and Warcraft I's. Read 2026-12-30 from both games' folders.
const EFFECTS: &[(&str, &str)] = &[
    ("misc/sword1", "sword1"),
    ("misc/sword2", "sword2"),
    ("misc/sword3", "sword3"),
    // the chopping of trees: the same four recordings, compared sample by sample on 2026-12-30.
    // Warcraft II's `misc/axe`, the Troll's throw, has none in Warcraft I and stays
    ("misc/tree1", "axe1"),
    ("misc/tree2", "axe2"),
    ("misc/tree3", "axe3"),
    ("misc/tree4", "axe4"),
    ("misc/punch", "club"),
    // not the same recording, but the same thing: a building on fire
    ("misc/burning", "bonfire8"),
    ("misc/bowfire", "bowfire"),
    ("misc/bowhit", "bowhit"),
    ("misc/catapult", "catapult"),
    ("misc/thunk", "thunk"),
    ("misc/fireball", "fireball"),
    ("misc/firehit", "firehit"),
    ("misc/explode", "explode"),
    ("misc/constrct", "constrct"),
    ("misc/bldexpl1", "bldexpl1"),
    ("misc/bldexpl2", "bldexpl2"),
    ("misc/bldexpl3", "bldexpl3"),
    ("misc/error", "error"),
    ("spells/spell", "spell"),
    ("bldg/smith", "smith"),
    ("bldg/stables", "stables"),
    // the Ogre Mound stands in for the Kennel
    ("bldg/ogrecamp", "kennels"),
    ("bldg/hchant", "hchant"),
    ("bldg/ochant", "ochant"),
];

/// Warcraft II's sounds of the buildings Warcraft I has no sound for.
const NO_WARCRAFT_I: &[&str] = &["bldg/hfarm", "bldg/ofarm", "bldg/lumbmill", "bldg/mine"];

/// Warcraft I's two menu sounds, for the port's own screens: a button pressed, and a menu opening.
pub const MENU: [&str; 2] = ["sound/sfx/button.wav", "sound/sfx/menu.wav"];

/// What to open in place of `asked` (in the form of `swap::normal`), or `None` for the game's own.
pub fn instead(asked: &str, choices: &Choices) -> Option<Instead> {
    let rest = asked.strip_suffix(".wav")?;
    let at = rest.rfind("gamesfx/")?;
    let rest = &rest[at + "gamesfx/".len()..];
    let sfx = |name: &str| Some(Instead::WarcraftI(format!("{SFX}{name}.wav")));
    if NO_WARCRAFT_I.contains(&rest) {
        return (choices.farm_mill_mine == NoWarcraftISound::Quiet).then_some(Instead::Quiet);
    }
    if let Some((_, ours)) = EFFECTS.iter().find(|(theirs, _)| *theirs == rest) {
        return sfx(ours);
    }
    let (folder, name) = rest.split_once('/')?;
    voice_line(folder, name).and_then(|ours| sfx(&ours))
}

/// The spoken briefing of a mission (1 to 12), under Warcraft I's `x86\Data`. The 24 files are
/// named in Warcraft I's program in mission order; not yet heard with their briefings.
pub fn briefing_speech(human: bool, mission: usize) -> Option<String> {
    (1..=12).contains(&mission).then(|| format!("{SPEECH}{}sc{mission}8.wav", if human { "hum" } else { "orc" }))
}

/// Warcraft I has two victory lines a side; which one plays when is not read yet.
pub fn victory_speech(human: bool, which: u8) -> String {
    format!("{SPEECH}{}vic{}8.wav", if human { "hum" } else { "orc" }, which.clamp(1, 2))
}

pub fn defeat_speech(human: bool) -> String {
    format!("{SPEECH}{}lose8.wav", if human { "hum" } else { "orc" })
}

/// A WAV file of a tenth of a second of nothing, in Warcraft I's form, for `Instead::Quiet`.
pub fn silence() -> Vec<u8> {
    let samples = 1103u32;
    let mut out = Vec::with_capacity(44 + samples as usize);
    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&(36 + samples).to_le_bytes());
    out.extend_from_slice(b"WAVEfmt ");
    out.extend_from_slice(&16u32.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes()); // PCM
    out.extend_from_slice(&1u16.to_le_bytes()); // one channel
    out.extend_from_slice(&11025u32.to_le_bytes());
    out.extend_from_slice(&11025u32.to_le_bytes()); // bytes a second
    out.extend_from_slice(&1u16.to_le_bytes()); // bytes a sample
    out.extend_from_slice(&8u16.to_le_bytes());
    out.extend_from_slice(b"data");
    out.extend_from_slice(&samples.to_le_bytes());
    out.resize(44 + samples as usize, 0x80); // 8-bit silence is the middle value
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn w1(path: &str) -> Option<Instead> {
        Some(Instead::WarcraftI(path.to_string()))
    }

    #[test]
    fn voices_go_round_where_warcraft_ii_has_more() {
        let c = Choices::default();
        assert_eq!(instead("gamesfx/human/hwhat6.wav", &c), w1("sound/sfx/hwhat1.wav"));
        assert_eq!(instead("gamesfx/human/hyessir3.wav", &c), w1("sound/sfx/hyessir1.wav"));
        assert_eq!(instead("gamesfx/orc/oyessir3.wav", &c), w1("sound/sfx/oyessir3.wav"));
        assert_eq!(instead("gamesfx/orc/opissed7.wav", &c), w1("sound/sfx/opissed1.wav"));
        assert_eq!(instead("gamesfx/human/hdempis5.wav", &c), w1("sound/sfx/hpissed2.wav"));
        assert_eq!(instead("gamesfx/peasant/pswrkdon.wav", &c), w1("sound/sfx/hwrkdone.wav"));
        assert_eq!(instead("gamesfx/peon/pnready.wav", &c), w1("sound/sfx/oready.wav"));
        assert_eq!(instead("gamesfx/ogremage/omyessr3.wav", &c), w1("sound/sfx/oyessir3.wav"));
        assert_eq!(instead("gamesfx/paladin/pkwhat4.wav", &c), w1("sound/sfx/hwhat4.wav"));
        assert_eq!(instead("gamesfx/troll/trwhat2.wav", &c), w1("sound/sfx/owhat2.wav"));
        assert_eq!(instead("gamesfx/orc/ohelp2.wav", &c), w1("sound/sfx/ohelp2.wav"));
        assert_eq!(instead("gamesfx/human/hdead.wav", &c), w1("sound/sfx/hdead.wav"));
    }

    #[test]
    fn a_whole_path_and_a_short_one_answer_alike() {
        let c = Choices::default();
        let long = "c:/program files (x86)/warcraft ii remastered/x86/data/gamesfx/misc/sword2.wav";
        assert_eq!(instead(long, &c), instead("gamesfx/misc/sword2.wav", &c));
        assert_eq!(instead(long, &c), w1("sound/sfx/sword2.wav"));
    }

    #[test]
    fn sounds_warcraft_i_has_none_of_are_the_players_choice() {
        let keep = Choices::default();
        let quiet = Choices { farm_mill_mine: NoWarcraftISound::Quiet };
        for asked in ["gamesfx/bldg/hfarm.wav", "gamesfx/bldg/mine.wav", "gamesfx/bldg/lumbmill.wav"] {
            assert_eq!(instead(asked, &keep), None);
            assert_eq!(instead(asked, &quiet), Some(Instead::Quiet));
        }
    }

    #[test]
    fn the_axes_are_for_trees() {
        assert_eq!(instead("gamesfx/misc/tree3.wav", &Choices::default()), w1("sound/sfx/axe3.wav"));
        assert_eq!(instead("gamesfx/misc/axe.wav", &Choices::default()), None);
    }

    #[test]
    fn what_is_not_listed_stays_the_games_own() {
        let c = Choices::default();
        for asked in ["gamesfx/misc/thud.wav", "gamesfx/dwarf/dwhat1.wav", "gamesfx/human/hwhat.wav", "sfx/button.wav", "music/orc2_r.wav", "speech/orc_1_1.wav", "gamesfx/human/hwhat1.png"] {
            assert_eq!(instead(asked, &c), None, "{asked}");
        }
        assert_eq!(instead("gamesfx/bldg/ogrecamp.wav", &c), w1("sound/sfx/kennels.wav"));
    }

    #[test]
    fn speech_by_mission() {
        assert_eq!(briefing_speech(true, 10).as_deref(), Some("sound/speech/humsc108.wav"));
        assert_eq!(briefing_speech(false, 1).as_deref(), Some("sound/speech/orcsc18.wav"));
        assert_eq!(briefing_speech(true, 13), None);
        assert_eq!(victory_speech(false, 2), "sound/speech/orcvic28.wav");
        assert_eq!(defeat_speech(true), "sound/speech/humlose8.wav");
    }

    #[test]
    fn silence_is_a_wav_of_warcraft_is_form() {
        let s = silence();
        assert_eq!(&s[0..4], b"RIFF");
        assert_eq!(u32::from_le_bytes(s[4..8].try_into().unwrap()) as usize, s.len() - 8);
        assert_eq!(u32::from_le_bytes(s[24..28].try_into().unwrap()), 11025);
        assert!(s[44..].iter().all(|b| *b == 0x80));
    }

    /// Every Warcraft I file the table names is in the player's install.
    #[test]
    #[ignore = "needs Warcraft I Remastered on this computer"]
    fn every_file_named_is_there() {
        let data = std::path::Path::new(r"C:\Program Files (x86)\Warcraft I Remastered\x86\Data");
        let c = Choices::default();
        let mut asked: Vec<String> = Vec::new();
        for v in VOICES {
            for stem in [v.what, v.yes].into_iter().chain(v.annoyed.iter().copied()) {
                if !stem.is_empty() {
                    asked.extend((1..=7).map(|n| format!("gamesfx/{}/{stem}{n}.wav", v.folder)));
                }
            }
            asked.extend([v.ready, v.done].iter().filter(|s| !s.is_empty()).map(|s| format!("gamesfx/{}/{s}.wav", v.folder)));
        }
        asked.extend(EFFECTS.iter().map(|(t, _)| format!("gamesfx/{t}.wav")));
        for a in &asked {
            if let Some(Instead::WarcraftI(p)) = instead(a, &c) {
                assert!(data.join(&p).is_file(), "{a} -> {p}");
            }
        }
        for m in 1..=12 {
            for human in [true, false] {
                assert!(data.join(briefing_speech(human, m).unwrap()).is_file());
            }
        }
        for p in MENU.iter().map(|p| p.to_string()).chain([victory_speech(true, 1), victory_speech(false, 2), defeat_speech(true), defeat_speech(false)]) {
            assert!(data.join(&p).is_file(), "{p}");
        }
    }
}
