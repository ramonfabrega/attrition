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

#[test]
fn a_game_starts_from_the_built_bundle_with_no_argument() {
    let Some(install) = std::env::var_os("RON_INSTALL").map(PathBuf::from) else {
        eprintln!("skipping: RON_INSTALL is not set");
        return;
    };
    if !install.join("riseofnations.exe").is_file() {
        eprintln!("skipping: {} holds no riseofnations.exe", install.display());
        return;
    }
    let root = std::env::temp_dir().join(format!("attrition-5463-p29-{}", std::process::id()));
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
    // A person's Start on the page, and two seconds of the game.
    let drive = root.join("start.drive");
    std::fs::write(&drive, "key Up\nkey Enter\ntick 2000\n").expect("the drive");

    let mut child = Command::new(bundle.join("Contents/MacOS/Attrition"))
        .env("HOME", &home)
        .env("ATTRITION_DRIVE", &drive)
        .env_remove("RON_INSTALL")
        .env_remove("RON_SAVES_DIR")
        .env_remove("RON_SHOTS_DIR")
        .current_dir("/")
        .spawn()
        .expect("the launcher runs");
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
    let log = std::fs::read_to_string(support.join("Logs/client.log")).unwrap_or_default();
    if !status.success() && log.contains("no adapter") {
        eprintln!("skipping: no GPU device for the drive's frames:\n{log}");
        let _ = std::fs::remove_dir_all(&root);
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
        support.join("Logs/session.json").is_file(),
        "the session's trace is not under the support directory"
    );
    let _ = std::fs::remove_dir_all(&root);
}
