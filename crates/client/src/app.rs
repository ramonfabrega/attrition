//! **The client as an app** (item 5463, `docs/CLIENT_INPUT.md` §100,
//! `docs/DECISIONS.md` entry 204): what `Attrition.app` does when a person
//! opens it, with no terminal and no flag.
//!
//! A start with no argument is the app's start. The install is found, not
//! typed ([`find_install`]): a path remembered under the support directory
//! ([`support_dir`], `~/Library/Application Support/Attrition`), then each
//! Steam library on the machine, then the Wine prefixes. With none, the
//! person is asked ([`ask_for_install`]): a dialog says what folder is
//! needed and takes one. The folder used is remembered. The game opens on
//! the lobby page, and its saves, screenshots and logs go under the support
//! directory.
//!
//! The no-install page is the system's dialog, not one of ours: our pages
//! are drawn in the install's own face, and with no install there is no
//! face to draw them in.
//!
//! The bundle itself is assembled by `tools/build_app.py`.

use super::{Args, kept, parse_from};
use std::path::{Path, PathBuf};

/// The environment variable a test hands a drive file through
/// (`docs/CLIENT_INPUT.md` §78's grammar): the app's start then runs that
/// file as `--drive` does, with no window, and never asks for a folder.
/// Ours, for the P29 test; a person's start never sets it.
pub const DRIVE_ENV: &str = "ATTRITION_DRIVE";

/// The file under [`support_dir`] that remembers the install's path.
pub const REMEMBERED: &str = "install.txt";

/// **The app's settings file** under [`support_dir`] (item 5472,
/// `docs/CLIENT_INPUT.md` §106): `KEY=VALUE` lines, as the original's
/// `rise2.ini` keeps its switches. Three keys are read: `StartConsole` and
/// `PlaybackContinue` (item 5639, §144), the original's own names, and
/// `CheatKeys`, ours for `Console::cheat_keys` (the original's key name is
/// not established, §70.4). Each is on at a value that is not 0; absent,
/// missing or unreadable, all are off.
pub const SETTINGS: &str = "settings.ini";

/// The command line's flags [`SETTINGS`]' text turns on: `--cheat-keys`,
/// `--start-console` and `--playback-continue`.
pub fn settings_flags(text: &str) -> Vec<String> {
    let on = |key: &str| {
        text.lines().any(|l| {
            l.split_once('=').is_some_and(|(k, v)| {
                k.trim().eq_ignore_ascii_case(key) && v.trim().parse::<i64>().is_ok_and(|n| n != 0)
            })
        })
    };
    [
        ("CheatKeys", "--cheat-keys"),
        ("StartConsole", "--start-console"),
        ("PlaybackContinue", "--playback-continue"),
    ]
    .into_iter()
    .filter(|(k, _)| on(k))
    .map(|(_, f)| f.to_string())
    .collect()
}

/// Where an install was found.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Source {
    /// The path [`REMEMBERED`] under the support directory names.
    Remembered,
    /// A folder under a Steam library's `steamapps/common`.
    Steam,
    /// A folder under a Wine prefix's `drive_c` (CrossOver's bottles too).
    Wine,
}

/// `$HOME`, the root every place below is under.
pub fn home() -> PathBuf {
    PathBuf::from(std::env::var_os("HOME").unwrap_or_default())
}

/// `~/Library/Application Support/Attrition`: the remembered install, the
/// saves, the screenshots and the logs.
pub fn support_dir(home: &Path) -> PathBuf {
    home.join("Library/Application Support/Attrition")
}

/// **An install**: the folder that holds `riseofnations.exe` and
/// `Data/rules.xml`, the first file the rules are read from.
pub fn is_install(dir: &Path) -> bool {
    dir.join("riseofnations.exe").is_file() && dir.join("Data/rules.xml").is_file()
}

/// The path remembered under `support`, if any (not checked).
pub fn remembered(support: &Path) -> Option<PathBuf> {
    let text = std::fs::read_to_string(support.join(REMEMBERED)).ok()?;
    let line = text.lines().next()?.trim();
    (!line.is_empty()).then(|| PathBuf::from(line))
}

/// Remember `install` under `support` for the next start.
pub fn remember(support: &Path, install: &Path) -> Result<(), String> {
    std::fs::create_dir_all(support).map_err(|e| format!("{}: {e}", support.display()))?;
    let path = support.join(REMEMBERED);
    std::fs::write(&path, format!("{}\n", install.display()))
        .map_err(|e| format!("{}: {e}", path.display()))
}

/// The `"path"` values of a Steam `libraryfolders.vdf`.
pub fn vdf_paths(text: &str) -> Vec<PathBuf> {
    text.lines()
        .filter_map(|l| {
            let rest = l.trim().strip_prefix("\"path\"")?.trim();
            let value = rest.strip_prefix('"')?.strip_suffix('"')?;
            Some(PathBuf::from(value.replace("\\\\", "\\")))
        })
        .collect()
}

/// The Steam libraries of the Mac's own Steam client: its own folder, then
/// every library its `libraryfolders.vdf` names, each once.
fn steam_libraries(home: &Path) -> Vec<PathBuf> {
    let steam = home.join("Library/Application Support/Steam");
    let mut out = vec![steam.clone()];
    if let Ok(text) = std::fs::read_to_string(steam.join("steamapps/libraryfolders.vdf")) {
        for p in vdf_paths(&text) {
            if !out.contains(&p) {
                out.push(p);
            }
        }
    }
    out
}

/// The Wine prefixes under `home`: `~/.wine`, every `~/wine*` folder, and
/// every CrossOver bottle, each in name order.
fn wine_prefixes(home: &Path) -> Vec<PathBuf> {
    let mut out = vec![home.join(".wine")];
    out.extend(children(home).into_iter().filter(|p| {
        p.file_name()
            .is_some_and(|n| n.to_string_lossy().starts_with("wine"))
    }));
    out.extend(children(
        &home.join("Library/Application Support/CrossOver/Bottles"),
    ));
    out
}

/// The folders directly under `dir`, in name order.
fn children(dir: &Path) -> Vec<PathBuf> {
    let mut out: Vec<PathBuf> = std::fs::read_dir(dir)
        .map(|it| {
            it.flatten()
                .map(|e| e.path())
                .filter(|p| p.is_dir())
                .collect()
        })
        .unwrap_or_default();
    out.sort();
    out
}

/// **The places looked in**, in order, with the source each stands for:
/// each is a folder whose children are tried as installs. The remembered
/// path is not among them; [`find_install`] tries it first.
pub fn places(home: &Path) -> Vec<(PathBuf, Source)> {
    let mut out: Vec<(PathBuf, Source)> = steam_libraries(home)
        .into_iter()
        .map(|lib| (lib.join("steamapps/common"), Source::Steam))
        .collect();
    for prefix in wine_prefixes(home) {
        let c = prefix.join("drive_c");
        for program_files in ["Program Files (x86)", "Program Files"] {
            let pf = c.join(program_files);
            out.push((pf.join("Steam/steamapps/common"), Source::Wine));
            out.push((pf.join("Microsoft Games"), Source::Wine));
            out.push((pf, Source::Wine));
        }
        out.push((c.join("GOG Games"), Source::Wine));
    }
    out
}

/// **The install, found**: the remembered path if it is still an install,
/// else the first install under [`places`], else none.
pub fn find_install(home: &Path) -> Option<(PathBuf, Source)> {
    if let Some(p) = remembered(&support_dir(home))
        && is_install(&p)
    {
        return Some((p, Source::Remembered));
    }
    places(home).into_iter().find_map(|(dir, source)| {
        children(&dir)
            .into_iter()
            .find(|p| is_install(p))
            .map(|p| (p, source))
    })
}

/// The no-install page's text: what folder is needed, where it was looked
/// for, and how to point at it.
pub fn no_install_text(home: &Path, refused: Option<&Path>) -> String {
    let mut text = String::new();
    if let Some(p) = refused {
        text.push_str(&format!(
            "{} holds no riseofnations.exe and Data/rules.xml.\n\n",
            p.display()
        ));
    }
    text.push_str(
        "Attrition plays with the files of Rise of Nations: Extended Edition, \
         sold on Steam. It needs the game's folder: the one that holds \
         riseofnations.exe and the Data folder.\n\nIt looked in the Steam \
         libraries and the Wine prefixes under ",
    );
    text.push_str(&home.display().to_string());
    text.push_str(" and found none. Choose the folder, and it is remembered for the next start.");
    text
}

/// One AppleScript string literal of `s`.
fn applescript_string(s: &str) -> String {
    format!("\"{}\"", s.replace('\\', "\\\\").replace('"', "\\\""))
}

/// **The no-install page**: the system's dialog says what is needed and
/// takes a folder, until the folder taken is an install or the person
/// quits. Not run by any test (it needs a person).
pub fn ask_for_install(home: &Path) -> Result<PathBuf, String> {
    let mut refused: Option<PathBuf> = None;
    loop {
        let script = format!(
            "display dialog {} with title \"Attrition\" buttons {{\"Quit\", \"Choose Folder…\"}} \
             default button 2 cancel button 1 with icon caution\n\
             POSIX path of (choose folder with prompt {})",
            applescript_string(&no_install_text(home, refused.as_deref())),
            applescript_string("The Rise of Nations folder: the one holding riseofnations.exe"),
        );
        let out = std::process::Command::new("/usr/bin/osascript")
            .arg("-e")
            .arg(&script)
            .output()
            .map_err(|e| format!("osascript: {e}"))?;
        if !out.status.success() {
            return Err("no install chosen".into());
        }
        let chosen = PathBuf::from(String::from_utf8_lossy(&out.stdout).trim());
        if is_install(&chosen) {
            return Ok(chosen);
        }
        refused = Some(chosen);
    }
}

/// A message to the person in the system's alert, for a start that cannot
/// go on; the log has it too.
pub fn alert(message: &str) {
    eprintln!("client: {message}");
    if std::env::var_os(DRIVE_ENV).is_some() {
        return;
    }
    let _ = std::process::Command::new("/usr/bin/osascript")
        .arg("-e")
        .arg(format!(
            "display alert \"Attrition\" message {} as critical",
            applescript_string(message)
        ))
        .output();
}

/// Whether `argv` is the app's start: no argument, or only the process
/// serial number an older Finder hands a bundle (`-psn_…`).
pub fn is_app_start(argv: &[String]) -> bool {
    argv.iter().all(|a| a.starts_with("-psn_"))
}

/// **The app's arguments**: the install found (else asked for, unless a
/// test drives), remembered, and the page opened on it, with the saves,
/// screenshots, logs and session trace under the support directory.
pub fn args(home: &Path) -> Result<Args, String> {
    let support = support_dir(home);
    let drive = std::env::var_os(DRIVE_ENV).map(PathBuf::from);
    let install = match find_install(home) {
        Some((p, _)) => p,
        None if drive.is_some() => {
            return Err(format!(
                "no install found under {} (remembered, Steam, Wine)",
                home.display()
            ));
        }
        None => ask_for_install(home)?,
    };
    remember(&support, &install)?;
    let logs = support.join("Logs");
    std::fs::create_dir_all(&logs).map_err(|e| format!("{}: {e}", logs.display()))?;
    let path = |p: &Path| p.to_string_lossy().into_owned();
    let mut argv = vec![
        "--lobby".to_string(),
        "--install".into(),
        path(&install),
        "--logs".into(),
        path(&logs),
        "--saves".into(),
        path(&support.join("saves")),
        "--kept".into(),
        path(&kept::beside(&support.join("saves"))),
        "--screenshots".into(),
        path(&support.join("ScreenShots")),
        "--trace".into(),
        path(&logs.join("session.json")),
    ];
    let settings = std::fs::read_to_string(support.join(SETTINGS)).unwrap_or_default();
    argv.extend(settings_flags(&settings));
    if let Some(d) = drive {
        argv.push("--drive".into());
        argv.push(path(&d));
        argv.push("--no-audio".into());
    }
    parse_from(argv)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A fresh home of this test's own.
    fn home(tag: &str) -> PathBuf {
        let p = std::env::temp_dir().join(format!("attrition-5463-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&p);
        std::fs::create_dir_all(&p).expect("a scratch home");
        p
    }

    /// A folder that passes [`is_install`] at `dir`: two empty files.
    fn fake_install(dir: &Path) -> PathBuf {
        std::fs::create_dir_all(dir.join("Data")).expect("Data");
        std::fs::write(dir.join("riseofnations.exe"), b"").expect("exe");
        std::fs::write(dir.join("Data/rules.xml"), b"").expect("rules");
        dir.to_path_buf()
    }

    /// **The remembered path wins**, over a Steam library that holds a copy
    /// too; and a remembered path that is no longer an install is passed
    /// over for the next source.
    #[test]
    fn the_remembered_install_is_found_first() {
        let h = home("remembered");
        let mine = fake_install(&h.join("games/RoN"));
        let steam = fake_install(
            &h.join("Library/Application Support/Steam/steamapps/common/Rise of Nations"),
        );
        remember(&support_dir(&h), &mine).expect("remembered");
        assert_eq!(find_install(&h), Some((mine.clone(), Source::Remembered)));
        std::fs::remove_file(mine.join("riseofnations.exe")).expect("rm");
        assert_eq!(
            find_install(&h),
            Some((steam, Source::Steam)),
            "a remembered folder that is no install is passed over"
        );
        let _ = std::fs::remove_dir_all(&h);
    }

    /// **A Steam library**: the Mac client's own, and one its
    /// `libraryfolders.vdf` names elsewhere, whatever the game's folder is
    /// called.
    #[test]
    fn an_install_in_a_steam_library_is_found() {
        let h = home("steam");
        let steamapps = h.join("Library/Application Support/Steam/steamapps");
        std::fs::create_dir_all(&steamapps).expect("steamapps");
        let elsewhere = h.join("Volumes/Games/SteamLibrary");
        std::fs::write(
            steamapps.join("libraryfolders.vdf"),
            format!(
                "\"libraryfolders\"\n{{\n\t\"0\"\n\t{{\n\t\t\"path\"\t\t\"{}\"\n\t}}\n\t\"1\"\n\t{{\n\t\t\"path\"\t\t\"{}\"\n\t\t\"label\"\t\t\"\"\n\t}}\n}}\n",
                h.join("Library/Application Support/Steam").display(),
                elsewhere.display()
            ),
        )
        .expect("vdf");
        std::fs::create_dir_all(elsewhere.join("steamapps/common/Another Game")).expect("other");
        let ron = fake_install(&elsewhere.join("steamapps/common/Rise of Nations"));
        assert_eq!(find_install(&h), Some((ron, Source::Steam)));
        let _ = std::fs::remove_dir_all(&h);
    }

    /// **A Wine prefix**: a Windows Steam under `~/wine-ron`, and a
    /// CrossOver bottle's copy where Microsoft's installer put it.
    #[test]
    fn an_install_in_a_wine_prefix_is_found() {
        let h = home("wine");
        let bottle = fake_install(&h.join(
            "Library/Application Support/CrossOver/Bottles/ron/drive_c/Program Files (x86)/Microsoft Games/Rise of Nations",
        ));
        assert_eq!(find_install(&h), Some((bottle, Source::Wine)));
        let prefix = fake_install(
            &h.join("wine-ron/drive_c/Program Files (x86)/Steam/steamapps/common/Rise of Nations"),
        );
        assert_eq!(
            find_install(&h),
            Some((prefix, Source::Wine)),
            "~/wine-* is read before CrossOver's bottles"
        );
        let _ = std::fs::remove_dir_all(&h);
    }

    /// **None**: a home with no install anywhere finds none, and a folder
    /// with `Data/` but no `riseofnations.exe` is not one.
    #[test]
    fn a_home_with_no_install_finds_none() {
        let h = home("none");
        assert_eq!(find_install(&h), None);
        let half = h.join("Library/Application Support/Steam/steamapps/common/Rise of Nations");
        std::fs::create_dir_all(half.join("Data")).expect("Data");
        std::fs::write(half.join("Data/rules.xml"), b"").expect("rules");
        assert_eq!(find_install(&h), None, "Data/ alone is no install");
        let text = no_install_text(&h, Some(&half));
        assert!(text.contains("riseofnations.exe") && text.contains("holds no"));
        let _ = std::fs::remove_dir_all(&h);
    }

    /// **The settings file turns the two switches on** (item 5472, §106):
    /// a value not 0 is on, 0 or a word is off, the key's case is free, and
    /// an empty file turns on nothing.
    #[test]
    fn the_settings_file_turns_the_switches_on() {
        assert_eq!(settings_flags(""), Vec::<String>::new());
        assert_eq!(
            settings_flags("StartConsole=1\nCheatKeys = 1\n"),
            ["--cheat-keys", "--start-console"]
        );
        assert_eq!(
            settings_flags("cheatkeys=2\nStartConsole=0"),
            ["--cheat-keys"]
        );
        assert_eq!(
            settings_flags("CheatKeys=yes\nStartConsole"),
            Vec::<String>::new()
        );
        assert_eq!(
            settings_flags("PlaybackContinue=2"),
            ["--playback-continue"]
        );
        assert!(settings_flags("PlaybackContinue=0").is_empty());
        let flags = settings_flags("CheatKeys=1\nStartConsole=1");
        let mut argv = vec!["--lobby".to_string()];
        argv.extend(flags);
        let a = parse_from(argv).expect("the flags parse");
        assert!(a.cheat_keys && a.start_console);
        let a = parse_from(vec!["--lobby".to_string()]).expect("no flag parses");
        assert!(
            !a.cheat_keys && !a.start_console,
            "the switches are off by default"
        );
    }

    /// **No argument is the app's start**, and the Finder's `-psn_` is no
    /// argument; any flag is the command line's.
    #[test]
    fn no_argument_is_the_app_s_start() {
        assert!(is_app_start(&[]));
        assert!(is_app_start(&["-psn_0_12345".into()]));
        assert!(!is_app_start(&["--lobby".into()]));
    }
}
