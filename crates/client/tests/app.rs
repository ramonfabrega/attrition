//! **P29: a person starts a game with no terminal** (item 5463,
//! `docs/PLAY.md`, `docs/CLIENT_INPUT.md` §100). The bundle is built by
//! `tools/build_app.py` from this build's client, in a directory of the
//! test's own; its launcher is started with no argument under a home of the
//! test's own, whose support directory remembers the test install; and a
//! drive (`ATTRITION_DRIVE`, the test's hand for a person's) presses Start
//! on the page the window opens on. The game is started, and the log and
//! the session's trace are under the support directory.
//!
//! It needs the install (`RON_INSTALL`) and a GPU device (the drive draws
//! the window's frames off-screen); without either it says `skipping:` and
//! why.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant};

fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// A bundle and a home of `tag`'s own, or `None` with a `skipping:` line.
struct Bench {
    root: PathBuf,
    support: PathBuf,
    drive: PathBuf,
    launch: Command,
}

fn bench(tag: &str) -> Option<Bench> {
    let Some(install) = std::env::var_os("RON_INSTALL").map(PathBuf::from) else {
        eprintln!("skipping: RON_INSTALL is not set");
        return None;
    };
    // A named install that is not there is a red (item 5503, parked 5489b).
    let exe = install.join("riseofnations.exe");
    assert!(exe.is_file(), "RON_INSTALL holds no {}", exe.display());
    let root = std::env::temp_dir().join(format!("attrition-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    let home = root.join("home");
    let bundle = root.join("Attrition.app");
    std::fs::create_dir_all(&home).expect("a scratch home");

    // The bundle, as the script builds it.
    let built = Command::new("python3")
        .arg(repo().join("tools/build_app.py"))
        .arg("--binary")
        .arg(env!("CARGO_BIN_EXE_client"))
        .arg("--out")
        .arg(&bundle)
        .output()
        .expect("python3 runs");
    assert!(
        built.status.success(),
        "build_app.py: {}",
        String::from_utf8_lossy(&built.stderr)
    );
    let plist = std::fs::read_to_string(bundle.join("Contents/Info.plist")).expect("Info.plist");
    assert!(
        plist.contains("<key>CFBundleExecutable</key>\n\t<string>Attrition</string>"),
        "the bundle's executable is its launcher"
    );
    let icns = std::fs::read(bundle.join("Contents/Resources/Attrition.icns")).expect("the icon");
    assert_eq!(&icns[..4], b"icns", "the icon is an icns");

    // The home remembers the install, as a first start's folder leaves it.
    let support = home.join("Library/Application Support/Attrition");
    std::fs::create_dir_all(&support).expect("support");
    std::fs::write(
        support.join("install.txt"),
        format!("{}\n", install.display()),
    )
    .expect("remembered");
    let drive = root.join("start.drive");
    let mut launch = Command::new(bundle.join("Contents/MacOS/Attrition"));
    launch
        .env("HOME", &home)
        .env("ATTRITION_DRIVE", &drive)
        .env_remove("RON_INSTALL")
        .env_remove("RON_SAVES_DIR")
        .env_remove("RON_SHOTS_DIR")
        .current_dir("/");
    Some(Bench {
        root,
        support,
        drive,
        launch,
    })
}

#[test]
fn a_game_starts_from_the_built_bundle_with_no_argument() {
    let Some(mut b) = bench("5463-p29") else {
        return;
    };
    // A person's Start on the page, the tip it opens on shut (item 5736),
    // and two seconds of the game.
    std::fs::write(&b.drive, "key Up\nkey Enter\nkey Escape\ntick 2000\n").expect("the drive");

    let mut child = b.launch.spawn().expect("the launcher runs");
    // A start that ignores the drive opens a window and waits for a person:
    // it is killed at the deadline, and fails.
    let deadline = Instant::now() + Duration::from_secs(600);
    let status = loop {
        if let Some(s) = child.try_wait().expect("the launcher waits") {
            break s;
        }
        if Instant::now() > deadline {
            let _ = child.kill();
            panic!("the bundle started with no argument did not end in 600 s: a window, no drive?");
        }
        std::thread::sleep(Duration::from_millis(200));
    };
    let log = std::fs::read_to_string(b.support.join("Logs/client.log")).unwrap_or_default();
    if !status.success() && log.contains("no adapter") {
        eprintln!("skipping: no GPU device for the drive's frames:\n{log}");
        let _ = std::fs::remove_dir_all(&b.root);
        return;
    }
    assert!(
        status.success(),
        "the bundle started with no argument exited {status}:\n{log}"
    );
    let last = log
        .lines()
        // `drive::run_file`'s state line, not `main`'s count of stills.
        .rfind(|l| l.starts_with("drive: ") && !l.ends_with(" stills"))
        .unwrap_or_else(|| panic!("the drive printed no end line:\n{log}"));
    let frame: u32 = last
        .strip_prefix("drive: frame ")
        .and_then(|r| r.split([',', ' ']).next())
        .and_then(|n| n.parse().ok())
        .unwrap_or_else(|| panic!("the window is not in a game at the drive's end: {last}"));
    assert!(
        frame > 1,
        "the game started on the page does not run: {last}"
    );
    assert!(
        b.support.join("Logs/session.json").is_file(),
        "the session's trace is not under the support directory"
    );
    let _ = std::fs::remove_dir_all(&b.root);
}

/// The recorded games under `support`, in name order.
fn recorded(support: &Path) -> Vec<PathBuf> {
    let mut out: Vec<PathBuf> = std::fs::read_dir(support.join("Recorded Games"))
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|e| e == "rcx"))
        .collect();
    out.sort();
    out
}

/// The frame a recorded game closes on, the file read whole.
fn closes_on(path: &Path) -> i32 {
    let rec = rondata::recgame::read(path.to_str().expect("UTF-8"))
        .unwrap_or_else(|e| panic!("{} does not read: {e}", path.display()));
    assert!(rec.truncated.is_empty(), "{} is cut", path.display());
    rec.packages.last().expect("packages").frame
}

/// **P31: a person's game is kept** (item 5500, `docs/CLIENT_INPUT.md`
/// §114). The app started as above, twice. A game played for two seconds
/// and left with the client's own end leaves one file, closed on the
/// game's last frame. A client killed by SIGKILL in play leaves its file
/// too, whole, and less than a minute of play behind the kill.
#[test]
fn a_person_s_game_is_kept_at_its_end_and_when_the_client_is_killed() {
    let Some(mut b) = bench("5500-p31") else {
        return;
    };
    std::fs::write(&b.drive, "key Up\nkey Enter\nkey Escape\ntick 2000\n").expect("the drive");
    let status = b.launch.status().expect("the launcher runs");
    let log = || std::fs::read_to_string(b.support.join("Logs/client.log")).unwrap_or_default();
    if !status.success() && log().contains("no adapter") {
        eprintln!("skipping: no GPU device for the drive's frames");
        let _ = std::fs::remove_dir_all(&b.root);
        return;
    }
    assert!(status.success(), "exited {status}:\n{}", log());
    let kept = recorded(&b.support);
    assert_eq!(
        kept.len(),
        1,
        "a game played in the app and ended left these files: {kept:?}"
    );
    // Two seconds at the harness lobby's Normal, 67 ms a frame, from frame 1.
    let first = closes_on(&kept[0]);
    assert!((29..=32).contains(&first), "closed on {first}");
    let bytes = std::fs::read(&kept[0]).expect("the first game");

    // The second: a second of play a line, killed once 40 are played.
    let long = format!(
        "key Up\nkey Enter\nkey Escape\n{}",
        "tick 1000\n".repeat(4000)
    );
    std::fs::write(&b.drive, long).expect("the drive");
    let from = log().len();
    let mut child = b.launch.spawn().expect("the launcher runs");
    let deadline = Instant::now() + Duration::from_secs(600);
    let ticks = |s: &str| s.matches(" tick 1000\n").count() as i32;
    loop {
        std::thread::sleep(Duration::from_millis(100));
        if ticks(&log()[from..]) >= 90 {
            break;
        }
        assert!(
            child.try_wait().expect("the launcher waits").is_none() && Instant::now() < deadline,
            "the second game did not run 90 s of play:\n{}",
            &log()[from..]
        );
    }
    child.kill().expect("SIGKILL");
    child.wait().expect("reaped");
    let played = ticks(&log()[from..]) * 1000 / 67;
    let after = recorded(&b.support);
    assert_eq!(after.len(), 2, "the killed client's game: {after:?}");
    assert_eq!(
        std::fs::read(&kept[0]).expect("the first game"),
        bytes,
        "the second game wrote over the first"
    );
    // By path, never by order: a game begun in the first's own second is
    // named `… 2.rcx`, which sorts ahead of it.
    let second = after.iter().find(|p| **p != kept[0]).expect("the second");
    let second = closes_on(second);
    assert!(
        second <= played + 1 && (played - second) * 67 < 60_000,
        "killed near frame {played}, the file closes on {second}"
    );
    let _ = std::fs::remove_dir_all(&b.root);
}
