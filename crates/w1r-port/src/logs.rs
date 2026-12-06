//! Collects what a sitting of the game left behind, for reading afterwards.
//!
//! Since version 0.2.3 the port's plugin writes into a folder of its own in the Mod Loader's
//! `logs` folder (`logs\w1r-port`): a log for each launch of the game, named by its time
//! (`2026-12-06_00-01.log`), the launch's list of file reads beside it (`..._reads.log`), and a
//! file for each match (`match_<time>_<map>.log`). Past 10 MB a file goes on in `..._2.log`.
//! Before 0.2.3 it wrote into its data folder (`log.txt`, `probe.txt`, `reads.txt`). It also
//! writes a line or two into the loader's own log. `w1r-port logs` copies the files of the
//! latest launches and of the matches since, and picks the plugin's lines out of the loader's
//! log, into one dated folder under `out\logs`, with a short summary on top. It only reads the
//! loader's folders and changes nothing there.
//!
//! In everything it copies, the name of the Windows user in folder paths (`Users\<name>`) is
//! replaced by `<user>`, so that the folder can be handed to somebody else as it is.

use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

type AnyError = Box<dyn std::error::Error>;

/// The plugin's id: its folder under the loader's `plugins`, and the source of its log lines.
const PLUGIN: &str = "w1r-port";
/// What versions of the plugin before 0.2.3 wrote into its data folder, where it stays. These
/// are collected only while the plugin's log folder has no launch log yet.
const OLD_FILES: [&str; 4] = ["log.txt", "log-previous.txt", "probe.txt", "reads.txt"];
/// How a match file's name begins, and how the name of a launch's list of file reads ends.
const MATCH: &str = "match_";
const READS: &str = "_reads";
/// The loader's log, the older part first.
const LOADER_LOGS: [&str; 2] = ["w2r.1.log", "w2r.log"];
/// Stands in for the Windows user's name.
const USER: &str = "<user>";

/// A moment as the calendar has it, from seconds since 1970: year, month, day, hour, minute, second.
pub fn calendar(seconds: u64) -> (i64, i64, i64, u64, u64, u64) {
    let (days, rest) = (seconds / 86_400, seconds % 86_400);
    let z = days as i64 + 719_468;
    let era = z.div_euclid(146_097);
    let day_of_era = z.rem_euclid(146_097);
    let year_of_era = (day_of_era - day_of_era / 1460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let shifted_month = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * shifted_month + 2) / 5 + 1;
    let month = if shifted_month < 10 { shifted_month + 3 } else { shifted_month - 9 };
    let year = year_of_era + era * 400 + i64::from(month <= 2);
    (year, month, day, rest / 3600, rest % 3600 / 60, rest % 60)
}

/// `2026-12-03 14:25:07 UTC`
pub fn utc(seconds: u64) -> String {
    let (year, month, day, hour, minute, second) = calendar(seconds);
    format!("{year:04}-{month:02}-{day:02} {hour:02}:{minute:02}:{second:02} UTC")
}

/// The name of a collection's folder: `2026-12-03_142507Z`. Sorted by name they are sorted by time.
pub fn stamp(seconds: u64) -> String {
    let (year, month, day, hour, minute, second) = calendar(seconds);
    format!("{year:04}-{month:02}-{day:02}_{hour:02}{minute:02}{second:02}Z")
}

/// Replaces the Windows user's name in folder paths (`Users\name`, `Users/name`, and the doubled
/// backslash of an escaped path) by `<user>`, whatever the case. A longer name that only begins
/// the same way is left alone.
pub fn scrub(text: &str, names: &[String]) -> String {
    let mut out = text.to_string();
    for name in names.iter().filter(|name| !name.is_empty()) {
        for separator in ["\\\\", "\\", "/"] {
            let needle = format!("users{separator}{}", name.to_ascii_lowercase());
            let keep = "users".len() + separator.len();
            // lowering ASCII only keeps every byte where it was, so the places match
            let lower = out.to_ascii_lowercase();
            let mut scrubbed = String::with_capacity(out.len());
            let mut at = 0;
            while let Some(found) = lower[at..].find(&needle) {
                let (start, end) = (at + found, at + found + needle.len());
                let whole = lower[end..].chars().next().is_none_or(|next| !next.is_alphanumeric());
                if whole {
                    scrubbed.push_str(&out[at..start + keep]);
                    scrubbed.push_str(USER);
                } else {
                    scrubbed.push_str(&out[at..end]);
                }
                at = end;
            }
            scrubbed.push_str(&out[at..]);
            out = scrubbed;
        }
    }
    out
}

/// Whether a text has the shape of a time in a file's name: `2026-12-06_00-01`, or with the
/// seconds `2026-12-06_00-01-37`.
fn is_stamp(text: &str) -> bool {
    const SHAPE: &[u8] = b"dddd-dd-dd_dd-dd-dd";
    (text.len() == 16 || text.len() == 19) && text.bytes().zip(SHAPE).all(|(byte, shape)| if *shape == b'd' { byte.is_ascii_digit() } else { byte == *shape })
}

/// The launch's time in the name of one of the plugin's launch files: the launch's log
/// (`2026-12-06_00-01.log`), a later part of it (`..._2.log`) or its list of file reads
/// (`..._reads.log`). None for any other name.
pub fn launch_stamp(name: &str) -> Option<&str> {
    let stem = name.strip_suffix(".log")?;
    [19, 16].into_iter().filter_map(|length| stem.split_at_checked(length)).find_map(|(stamp, rest)| {
        let known_rest = rest.is_empty() || rest == READS || rest.strip_prefix('_').is_some_and(|part| !part.is_empty() && part.bytes().all(|b| b.is_ascii_digit()));
        (is_stamp(stamp) && known_rest).then_some(stamp)
    })
}

/// The time a match began, from its file's name: `match_2026-12-06_00-10-54_<map>.log`.
pub fn match_stamp(name: &str) -> Option<&str> {
    let stamp = name.strip_suffix(".log")?.strip_prefix(MATCH)?.get(..19)?;
    is_stamp(stamp).then_some(stamp)
}

/// Of the names in the plugin's log folder, those to collect, in the order of their names: the
/// files of the latest `most` launches (0 takes all) and the files of the matches begun since
/// the oldest of those launches. Without any launch log, every match file.
pub fn chosen(names: &[String], most: usize) -> Vec<String> {
    let mut launches: Vec<&str> = names.iter().filter_map(|name| launch_stamp(name)).collect();
    launches.sort_unstable();
    launches.dedup();
    if most > 0 && launches.len() > most {
        launches.drain(..launches.len() - most);
    }
    let oldest = launches.first().copied().unwrap_or("");
    let mut chosen: Vec<String> = names
        .iter()
        .filter(|name| launch_stamp(name).is_some_and(|stamp| launches.contains(&stamp)) || match_stamp(name).is_some_and(|stamp| stamp >= oldest))
        .cloned()
        .collect();
    chosen.sort_unstable();
    chosen
}

/// The files of the latest launch among the chosen: its log's parts in their order, and its
/// list of file reads.
pub fn latest_launch(chosen: &[String]) -> (Vec<&str>, Option<&str>) {
    let Some(latest) = chosen.iter().filter_map(|name| launch_stamp(name)).max() else { return (Vec::new(), None) };
    let of_it = || chosen.iter().map(String::as_str).filter(move |name| launch_stamp(name) == Some(latest));
    let reads = of_it().find(|name| name.ends_with("_reads.log"));
    let mut parts: Vec<&str> = of_it().filter(|name| !name.ends_with("_reads.log")).collect();
    // the first part has the shortest name; the later ones go by their number
    parts.sort_by_key(|name| (name.len(), *name));
    (parts, reads)
}

/// The names of the files in a folder; none if the folder is not there.
fn file_names(folder: &Path) -> Vec<String> {
    let Ok(entries) = fs::read_dir(folder) else { return Vec::new() };
    entries.flatten().filter(|entry| entry.file_type().is_ok_and(|kind| kind.is_file())).filter_map(|entry| entry.file_name().into_string().ok()).collect()
}

/// One line of the loader's log: `[07:56:05.068] INFO  host: text`.
#[derive(Debug, PartialEq, Eq)]
pub struct LoaderLine<'a> {
    pub time: &'a str,
    pub level: &'a str,
    /// Who speaks: a part of the loader (`host`, `load`) or a plugin's id. Empty if none is given.
    pub source: &'a str,
    pub text: &'a str,
}

impl LoaderLine<'_> {
    pub fn parse(line: &str) -> Option<LoaderLine<'_>> {
        let (time, rest) = line.strip_prefix('[')?.split_once("] ")?;
        let (level, rest) = rest.split_once(' ')?;
        let rest = rest.trim_start();
        let (source, text) = match rest.split_once(':') {
            Some((source, text)) if !source.is_empty() && !source.contains(' ') => (source, text.trim_start()),
            _ => ("", rest),
        };
        Some(LoaderLine { time, level, source, text })
    }

    /// The line the loader writes when it has attached to a newly started game.
    pub fn starts_a_run(&self) -> bool {
        self.source == "host" && self.text.starts_with("===") && self.text.contains("attached")
    }
}

/// One run of the game as the loader's log has it.
#[derive(Debug, Default)]
pub struct Run {
    /// The loader's first line of the run; none if the log begins in the middle of a run.
    pub start: Option<String>,
    /// The lines about the plugin, and every error, in the log's order.
    pub kept: Vec<String>,
    /// How many of the kept lines are about the plugin.
    pub ours: usize,
}

/// Picks out of the loader's log the runs of the game in which the plugin is mentioned, and of
/// each the lines about the plugin and the errors of anybody. `most_runs` keeps only the latest
/// that many; 0 keeps all.
pub fn pick(log: &str, most_runs: usize) -> Vec<Run> {
    let mut runs: Vec<Run> = Vec::new();
    for line in log.lines() {
        let parsed = LoaderLine::parse(line);
        if parsed.as_ref().is_some_and(LoaderLine::starts_a_run) {
            runs.push(Run { start: Some(line.to_string()), ..Run::default() });
            continue;
        }
        if runs.is_empty() {
            runs.push(Run::default());
        }
        let run = runs.last_mut().expect("a run was just made sure of");
        let ours = line.contains(PLUGIN);
        let error = parsed.as_ref().is_some_and(|line| line.level.starts_with("ERR"));
        if ours {
            run.ours += 1;
        }
        if ours || error {
            run.kept.push(line.to_string());
        }
    }
    runs.retain(|run| run.ours > 0);
    if most_runs > 0 && runs.len() > most_runs {
        runs.drain(..runs.len() - most_runs);
    }
    runs
}

/// The picked runs as one text.
pub fn loader_text(runs: &[Run]) -> String {
    let mut out = String::from(
        "Picked out of the loader's log by `w1r-port logs`: for each run of the game in which the\n\
         plugin is mentioned, the loader's first line, every line about the plugin, and every error\n\
         of anybody. The times are the computer's own clock, as the loader writes them.\n",
    );
    for run in runs {
        out.push('\n');
        match &run.start {
            Some(start) => out.push_str(start),
            None => out.push_str("(the log begins in the middle of this run)"),
        }
        out.push('\n');
        for line in &run.kept {
            out.push_str(line);
            out.push('\n');
        }
    }
    out
}

/// The block of answers the plugin puts at the top of `reads.txt`, without the list after it.
pub fn answers_block(reads: &str) -> Option<&str> {
    let begins = reads.find("Answers first")?;
    let block = &reads[begins..];
    let ends = block.find("\nThe list. Columns:").unwrap_or(block.len());
    Some(block[..ends].trim_end())
}

/// The lines of the plugin's own log that are warnings.
pub fn warnings(log: &str) -> Vec<&str> {
    log.lines().filter(|line| line.contains("warning:")).collect()
}

/// The loader's root: as told, else `W2R_ROOT`, else the usual place under Saved Games.
pub fn root(told: Option<PathBuf>) -> Result<PathBuf, AnyError> {
    if let Some(told) = told {
        return Ok(told);
    }
    if let Some(set) = std::env::var_os("W2R_ROOT").filter(|set| !set.is_empty()) {
        return Ok(PathBuf::from(set));
    }
    let home = std::env::var_os("USERPROFILE").ok_or("USERPROFILE is not set, so the loader's folder cannot be found; give it with --root")?;
    Ok(PathBuf::from(home).join("Saved Games").join("Warcraft2Remastered").join("w2r"))
}

/// The names to scrub: the last part of the user's own folder, and the name Windows knows.
fn user_names() -> Vec<String> {
    let mut names = Vec::new();
    if let Some(home) = std::env::var_os("USERPROFILE") {
        if let Some(last) = Path::new(&home).file_name() {
            names.push(last.to_string_lossy().into_owned());
        }
    }
    if let Ok(name) = std::env::var("USERNAME") {
        if !names.iter().any(|known| known.eq_ignore_ascii_case(&name)) {
            names.push(name);
        }
    }
    names
}

fn read_text(path: &Path) -> Option<String> {
    fs::read(path).ok().map(|bytes| String::from_utf8_lossy(&bytes).into_owned())
}

fn written(path: &Path) -> String {
    let moment = fs::metadata(path).and_then(|about| about.modified()).ok().and_then(|at| at.duration_since(UNIX_EPOCH).ok());
    moment.map_or_else(|| "at a time unknown".to_string(), |since| format!("last written {}", utc(since.as_secs())))
}

/// The version the installed plugin's `plugin.json` gives.
fn installed_version(folder: &Path) -> Option<String> {
    let manifest: serde_json::Value = serde_json::from_slice(&fs::read(folder.join("plugin.json")).ok()?).ok()?;
    manifest.get("version")?.as_str().map(str::to_string)
}

pub fn run(told_root: Option<PathBuf>, out: Option<PathBuf>, runs: usize) -> Result<(), AnyError> {
    let root = root(told_root)?;
    let names = user_names();
    let shown_root = scrub(&root.display().to_string(), &names);
    if !root.is_dir() {
        return Err(format!("the Mod Loader's folder is not there: {shown_root}. Give it with --root").into());
    }
    let plugin = root.join("plugins").join(PLUGIN);
    let data = plugin.join("data");
    let now = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |since| since.as_secs());

    let logs = root.join("logs");
    let own_folder = logs.join(PLUGIN);
    let listed = file_names(&own_folder);
    let picked_names = chosen(&listed, runs);
    let has_launch = picked_names.iter().any(|name| launch_stamp(name).is_some());
    // what an older version left in the data folder is taken only while there is no launch log
    let old = OLD_FILES.iter().filter(|_| !has_launch).map(|name| (name.to_string(), data.join(name)));
    let own: Vec<(String, PathBuf, Option<String>)> = picked_names
        .iter()
        .map(|name| (name.clone(), own_folder.join(name)))
        .chain(old)
        .map(|(name, path)| {
            let text = read_text(&path);
            (name, path, text)
        })
        .filter(|(_, _, text)| text.is_some())
        .collect();
    let mut loader_log = String::new();
    let mut loader_read = Vec::new();
    for name in LOADER_LOGS {
        if let Some(text) = read_text(&logs.join(name)) {
            loader_log.push_str(&text);
            if !loader_log.ends_with('\n') {
                loader_log.push('\n');
            }
            loader_read.push(name);
        }
    }
    let picked = pick(&loader_log, runs);

    let mut summary = String::new();
    writeln!(summary, "Collected {} by `w1r-port logs`, from {shown_root}.", utc(now))?;
    writeln!(summary, "The name of the Windows user in folder paths is replaced by {USER} in every file here.\n")?;
    match (plugin.is_dir(), installed_version(&plugin)) {
        (true, Some(version)) => writeln!(summary, "The plugin: installed, version {version}.")?,
        (true, None) => writeln!(summary, "The plugin: its folder is there, but its plugin.json could not be read.")?,
        (false, _) => writeln!(summary, "The plugin: not installed (the loader has no plugins\\{PLUGIN} folder).")?,
    }
    let which = if runs == 0 { "every launch".to_string() } else { format!("the latest {runs} launch(es)") };
    writeln!(summary, "\nIts own files (from logs\\{PLUGIN}: {which} and the matches since; those marked so are from plugins\\{PLUGIN}\\data):")?;
    for (name, path, text) in &own {
        let from = if path.starts_with(&data) { ", from the data folder" } else { "" };
        writeln!(summary, "  {name:<48} {} bytes, {}{from}", text.as_ref().map_or(0, String::len), written(path))?;
    }
    if own.is_empty() {
        writeln!(summary, "  none")?;
    }
    if listed.len() > picked_names.len() {
        writeln!(summary, "  {} other file(s) in logs\\{PLUGIN} were left there (older launches and their matches; --runs 0 takes all).", listed.len() - picked_names.len())?;
    }
    if !has_launch {
        writeln!(summary, "  No launch log: the plugin is older than 0.2.3, has not run, or its \"Debug Log\" switch is off (its card in the plugin manager).")?;
    }
    writeln!(summary, "\nThe loader's log ({}):", if loader_read.is_empty() { "not there".to_string() } else { loader_read.join(", ") })?;
    if picked.is_empty() {
        writeln!(summary, "  no line about the plugin: the loader has not loaded it, or its log has moved on since.")?;
    } else {
        let lines: usize = picked.iter().map(|run| run.kept.len()).sum();
        let ours: usize = picked.iter().map(|run| run.ours).sum();
        writeln!(summary, "  {lines} lines kept from {} run(s) of the game, {ours} of them about the plugin: see loader-log.txt.", picked.len())?;
    }
    let text_of = |wanted: &str| own.iter().find(|(name, _, _)| name == wanted).and_then(|(_, _, text)| text.as_deref());
    // the latest launch's log, all its parts; else the log an older version left
    let (log_parts, reads_name) = latest_launch(&picked_names);
    let own_log: Vec<&str> = if has_launch { log_parts.iter().filter_map(|name| text_of(name)).collect() } else { text_of("log.txt").into_iter().collect() };
    if !own_log.is_empty() {
        let warned: Vec<&str> = own_log.iter().flat_map(|log| warnings(log)).collect();
        writeln!(summary, "\nWarnings in the plugin's latest launch{}", if warned.is_empty() { ": none." } else { ":" })?;
        for line in warned {
            writeln!(summary, "  {}", scrub(line, &names))?;
        }
    }
    let reads = if has_launch { reads_name.and_then(text_of) } else { text_of("reads.txt") };
    match reads.map(answers_block) {
        Some(Some(block)) => writeln!(summary, "\n{}", scrub(block, &names))?,
        Some(None) => writeln!(summary, "\nThe list of file reads has no answers block at its top, so this version of the plugin did not write it.")?,
        None => writeln!(summary, "\nNo list of file reads in the latest launch: the watcher has not been on (\"Watch File Reads\" on the options screen, with \"Debug Log\" on the plugin's card on).")?,
    }

    let found_any = !own.is_empty() || !picked.is_empty();
    if !found_any {
        print!("{summary}");
        let next = if plugin.is_dir() { "Start the game once and run this again." } else { "Install the plugin, start the game once, and run this again." };
        println!("\nNothing to collect, so nothing was written. {next}");
        return Ok(());
    }

    let folder = out.unwrap_or_else(|| Path::new("out").join("logs").join(stamp(now)));
    fs::create_dir_all(&folder)?;
    for (name, _, text) in &own {
        if let Some(text) = text {
            fs::write(folder.join(name), scrub(text, &names))?;
        }
    }
    if !picked.is_empty() {
        fs::write(folder.join("loader-log.txt"), scrub(&loader_text(&picked), &names))?;
    }
    fs::write(folder.join("summary.txt"), &summary)?;
    print!("{summary}");
    println!("\nwrote {}", folder.display());
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const LOG: &str = "\
[06:47:05.388] INFO  host: === W2R Mod Loader host 2.15.1 attached, game base 0x004f0000, pid 27408 ===
[06:47:05.400] INFO  load: plugin w2r-hotkeys 1.4.0 loaded
[06:47:09.120] ERROR w2r-pathing: something failed
[07:56:05.068] INFO  host: === W2R Mod Loader host 2.15.3 attached, game base 0x004f0000, pid 17184 ===
[07:56:05.100] INFO  load: plugin w1r-port 0.2.0 loaded from C:\\Users\\Somebody\\Saved Games\\x
[07:56:05.101] INFO  w1r-port: Warcraft I Port 0.2.0 loaded: it looks and logs, and changes nothing
[07:56:06.000] DEBUG w2r-hotkeys: 12 keys bound
[07:56:07.000] ERROR host: a hook could not go in
[07:56:08.000] WARN  w1r-port: warning: the map path is not held
[08:30:00.000] INFO  host: === W2R Mod Loader host 2.15.3 attached, game base 0x004f0000, pid 300 ===
[08:30:01.000] INFO  w1r-port: Warcraft I Port 0.2.0 loaded: it looks and logs, and changes nothing
[08:40:00.000] INFO  host: === W2R Mod Loader host 2.15.3 attached, game base 0x004f0000, pid 301 ===
[08:40:01.000] INFO  load: plugin w2r-hotkeys 1.4.0 loaded
";

    #[test]
    fn a_moment_is_shown_as_the_calendar_has_it() {
        assert_eq!(utc(0), "1970-01-01 00:00:00 UTC");
        assert_eq!(utc(951_782_400), "2000-02-29 00:00:00 UTC");
        assert_eq!(utc(1_796_307_907), "2026-12-03 14:25:07 UTC");
        assert_eq!(stamp(1_796_307_907), "2026-12-03_142507Z");
        assert_eq!(stamp(1_798_761_600), "2027-01-01_000000Z");
        assert!(stamp(1_796_307_907) < stamp(1_796_307_908), "sorted by name is sorted by time");
    }

    #[test]
    fn the_users_name_is_taken_out_of_folder_paths_only() {
        let names = vec!["Somebody".to_string()];
        assert_eq!(scrub(r"C:\Users\Somebody\Saved Games\x", &names), r"C:\Users\<user>\Saved Games\x");
        assert_eq!(scrub(r"c:\users\SOMEBODY\a and C:/Users/somebody/b", &names), r"c:\users\<user>\a and C:/Users/<user>/b");
        assert_eq!(scrub(r#""C:\\Users\\Somebody\\x""#, &names), r#""C:\\Users\\<user>\\x""#);
        assert_eq!(scrub(r"C:\Users\Somebody", &names), r"C:\Users\<user>");
        // a longer name that begins the same, and the name outside a path, stay
        assert_eq!(scrub(r"C:\Users\Somebody2\x", &names), r"C:\Users\Somebody2\x");
        assert_eq!(scrub("Somebody played a map", &names), "Somebody played a map");
        // text that is not ASCII keeps its places
        assert_eq!(scrub(r"é C:\Users\Somebody\é", &names), r"é C:\Users\<user>\é");
        assert_eq!(scrub(r"C:\Users\Somebody\x", &[String::new()]), r"C:\Users\Somebody\x");
    }

    #[test]
    fn a_line_of_the_loaders_log_is_taken_apart() {
        let line = LoaderLine::parse("[07:56:05.101] INFO  w1r-port: Warcraft I Port 0.2.0 loaded: it looks").expect("a line");
        assert_eq!(line, LoaderLine { time: "07:56:05.101", level: "INFO", source: "w1r-port", text: "Warcraft I Port 0.2.0 loaded: it looks" });
        assert!(!line.starts_a_run());
        let start = LoaderLine::parse("[07:56:05.068] INFO  host: === W2R Mod Loader host 2.15.3 attached, game base 0x004f0000, pid 17184 ===").expect("a line");
        assert!(start.starts_a_run());
        let bare = LoaderLine::parse("[07:56:05.068] DEBUG no source here").expect("a line");
        assert_eq!((bare.level, bare.source, bare.text), ("DEBUG", "", "no source here"));
        assert!(LoaderLine::parse("not a log line").is_none());
    }

    #[test]
    fn the_runs_with_the_plugin_are_picked_with_its_lines_and_the_errors() {
        let runs = pick(LOG, 0);
        assert_eq!(runs.len(), 2, "the first and the last run do not mention the plugin");
        assert!(runs[0].start.as_deref().is_some_and(|start| start.contains("pid 17184")));
        assert_eq!((runs[0].kept.len(), runs[0].ours), (4, 3), "{:?}", runs[0].kept);
        assert!(runs[0].kept.iter().any(|line| line.contains("a hook could not go in")), "another's error in the run is kept");
        assert!(runs[0].kept.iter().all(|line| !line.contains("12 keys bound")));
        assert_eq!((runs[1].kept.len(), runs[1].ours), (1, 1));

        let latest = pick(LOG, 1);
        assert_eq!(latest.len(), 1);
        assert!(latest[0].start.as_deref().is_some_and(|start| start.contains("pid 300")));

        let headless = pick("[07:56:05.101] INFO  w1r-port: mid-run\n", 2);
        assert_eq!(headless.len(), 1);
        assert!(headless[0].start.is_none());
        assert!(loader_text(&headless).contains("(the log begins in the middle of this run)\n[07:56:05.101] INFO  w1r-port: mid-run\n"));
        assert!(pick("", 2).is_empty());
    }

    #[test]
    fn the_answers_block_is_cut_out_of_the_file_list() {
        let reads = "Warcraft I Port plugin 0.2.0\n\nAnswers first (worked out from the list below):\n- one\n    while loading: 3 files\n\nThe list. Columns: routine, ...\nSFileOpen\t1\n";
        assert_eq!(answers_block(reads), Some("Answers first (worked out from the list below):\n- one\n    while loading: 3 files"));
        assert_eq!(answers_block("Answers first:\n- all there is"), Some("Answers first:\n- all there is"));
        assert_eq!(answers_block("an older file\nSFileOpen\t1\n"), None);
    }

    #[test]
    fn the_plugins_files_are_known_by_their_names() {
        assert_eq!(launch_stamp("2026-12-06_00-01.log"), Some("2026-12-06_00-01"));
        assert_eq!(launch_stamp("2026-12-06_00-01_2.log"), Some("2026-12-06_00-01"));
        assert_eq!(launch_stamp("2026-12-06_00-01_reads.log"), Some("2026-12-06_00-01"));
        assert_eq!(launch_stamp("2026-12-06_00-01-37.log"), Some("2026-12-06_00-01-37"));
        assert_eq!(match_stamp("match_2026-12-06_00-10-54_Garden_of_war_BNE.log"), Some("2026-12-06_00-10-54"));
        assert_eq!(match_stamp("match_2026-12-06_00-10-54_Garden_of_war_BNE_2.log"), Some("2026-12-06_00-10-54"));
        for other in ["w2r.log", "notes.txt", "2026-12-06_00-01.txt", "2026-12-06_00-01_x.log", "2026-12-06.log", "match_.log", "match_2026-12-06_00-10_x.log", "log.txt"] {
            assert_eq!((launch_stamp(other), match_stamp(other)), (None, None), "{other}");
        }
        assert_eq!(launch_stamp("match_2026-12-06_00-10-54_x.log"), None);
        assert!(LOADER_LOGS.iter().all(|name| launch_stamp(name).is_none() && !OLD_FILES.contains(name)));
    }

    #[test]
    fn the_latest_launches_are_chosen_with_the_matches_since() {
        let names: Vec<String> = [
            "2026-12-04_20-00.log",
            "match_2026-12-04_20-10-00_Old.log",
            "2026-12-05_22-06.log",
            "2026-12-05_22-06_reads.log",
            "match_2026-12-05_22-30-10_A.log",
            "2026-12-06_00-01.log",
            "2026-12-06_00-01_2.log",
            "2026-12-06_00-01_10.log",
            "2026-12-06_00-01_reads.log",
            "match_2026-12-06_00-10-54_B.log",
            "match_2026-12-06_00-10-54_B_2.log",
            "notes.txt",
        ]
        .iter()
        .map(|name| name.to_string())
        .collect();
        let two = chosen(&names, 2);
        assert_eq!(two.len(), 9, "{two:?}");
        assert!(two.iter().all(|name| !name.contains("2026-12-04") && name != "notes.txt"));
        let one = chosen(&names, 1);
        assert_eq!(one, ["2026-12-06_00-01.log", "2026-12-06_00-01_10.log", "2026-12-06_00-01_2.log", "2026-12-06_00-01_reads.log", "match_2026-12-06_00-10-54_B.log", "match_2026-12-06_00-10-54_B_2.log"]);
        assert_eq!(chosen(&names, 0).len(), 11, "everything but the file that is not the plugin's");
        // the latest launch's log in the order of its parts, and its list of file reads
        assert_eq!(latest_launch(&two), (vec!["2026-12-06_00-01.log", "2026-12-06_00-01_2.log", "2026-12-06_00-01_10.log"], Some("2026-12-06_00-01_reads.log")));
        // match files alone are all taken, and nothing gives nothing
        let only: Vec<String> = vec!["match_2026-12-06_00-10-54_B.log".to_string(), "x.log".to_string()];
        assert_eq!(chosen(&only, 2), ["match_2026-12-06_00-10-54_B.log"]);
        assert_eq!(latest_launch(&only), (Vec::<&str>::new(), None));
        assert!(chosen(&[], 2).is_empty());
    }

    #[test]
    fn the_warnings_of_the_plugins_log_are_found() {
        let log = "    0.004  plugin  loaded\n    0.010  plugin  warning: a hook did not go in\n   12.000  match   match start\n";
        assert_eq!(warnings(log), vec!["    0.010  plugin  warning: a hook did not go in"]);
    }
}
