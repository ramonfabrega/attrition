//! The walker (`rondata::walk`): one row a game asked, each by its own file.
//!
//! `walk --install <root> --out <dir> [--threads <n>] [--without <rider>]… <ask>…`
//!
//! An ask is a file `rondata::walk::Ask` reads; its row is `<dir>/<stem>.row`.
//! With a rider left out the rows are measured and not kept: no reader would
//! take one. Exits 0 when every row was left, a red one among them or not.

use rondata::walk::{Ask, Front, RIDERS, Tables, leave, row};
use std::path::PathBuf;
use std::sync::{Arc, Mutex, OnceLock, atomic};

fn main() {
    if let Err(why) = run() {
        eprintln!("walk: {why}");
        std::process::exit(2);
    }
}

fn run() -> Result<(), String> {
    let (mut install, mut out) = (None, None);
    let (mut threads, mut without, mut asks) = (1_usize, Vec::new(), Vec::new());
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        let mut value = || args.next().ok_or(format!("{arg} names nothing"));
        match arg.as_str() {
            "--install" => install = Some(PathBuf::from(value()?)),
            "--out" => out = Some(PathBuf::from(value()?)),
            "--threads" => threads = value()?.parse().map_err(|e| format!("--threads: {e}"))?,
            "--without" => {
                let rider = value()?;
                if !RIDERS.contains(&rider.as_str()) {
                    return Err(format!("no rider {rider}: {RIDERS:?}"));
                }
                without.push(rider);
            }
            _ => asks.push(PathBuf::from(arg)),
        }
    }
    let install = install.ok_or("--install names no install")?;
    let out = out.ok_or("--out names no directory")?;
    let read = |path: PathBuf| {
        let text =
            std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        let name = path.file_stem().unwrap_or_default().to_string_lossy();
        Ask::parse(&name, &text)
    };
    let asks: Vec<Ask> = asks.into_iter().map(read).collect::<Result<_, _>>()?;
    let me = std::env::current_exe().map_err(|e| e.to_string())?;
    let front = Front::of(&me, &install)?;
    let loaded: OnceLock<Result<Arc<Tables>, String>> = OnceLock::new();
    let tables = || {
        loaded
            .get_or_init(|| Tables::load(&install).map(Arc::new))
            .clone()
    };
    let (next, wrong) = (atomic::AtomicUsize::new(0), Mutex::new(Vec::new()));
    std::thread::scope(|s| {
        for _ in 0..threads.clamp(1, asks.len().max(1)) {
            s.spawn(|| {
                while let Some(ask) = asks.get(next.fetch_add(1, atomic::Ordering::Relaxed)) {
                    let began = std::time::Instant::now();
                    let text = row(&front, &tables, ask, &without);
                    let end = text.lines().last().unwrap_or_default();
                    println!("{} {:.1} s: {end}", ask.name, began.elapsed().as_secs_f64());
                    let left = match without.is_empty() {
                        true => leave(&out.join(format!("{}.row", ask.name)), &text),
                        false => Ok(()),
                    };
                    if let Err(why) = left {
                        wrong.lock().expect("no panic holds it").push(why);
                    }
                }
            });
        }
    });
    let wrong = wrong.into_inner().expect("no panic holds it");
    match wrong.is_empty() {
        true => Ok(()),
        false => Err(wrong.join("; ")),
    }
}
