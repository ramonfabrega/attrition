//! The walker (`rondata::walk`): one row a game asked, each by its own file.
//!
//! `walk --install <root> --out <dir> [--threads <n>] [--limit <s>] [--times]
//! [--keep] [--without <rider>]… <ask>…`
//!
//! An ask is a file `rondata::walk::Ask` reads; its row is `<dir>/<stem>.row`.
//! With a rider left out it is `<stem>.part`, which no reader asks for. With `--keep` a
//! row that stands whole under its ask's head is left and said to be kept.
//! `--times` prints what each rider and each line of the sums took. A
//! game past `--limit` seconds (900) is red and the others go on; a walk that
//! aborts takes the run with it, whose exit says so, and leaves no row. Exits 0 when every row was left, a red one among them or not.

use rondata::walk::{Ask, Front, RIDERS, Tables, Walked, leave, let_go, row};
use std::path::PathBuf;
use std::sync::{Arc, Mutex, PoisonError, atomic, mpsc};
use std::time::{Duration, Instant};

fn main() {
    if let Err(why) = run() {
        eprintln!("walk: {why}");
        std::process::exit(2);
    }
}

fn run() -> Result<(), String> {
    let (mut install, mut out) = (None, None);
    let (mut threads, mut without, mut asks) = (1_usize, Vec::new(), Vec::new());
    let (mut limit, mut times, mut keep) = (Duration::from_secs(900), false, false);
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        let mut value = || args.next().ok_or(format!("{arg} names nothing"));
        match arg.as_str() {
            "--install" => install = Some(PathBuf::from(value()?)),
            "--out" => out = Some(PathBuf::from(value()?)),
            "--limit" => {
                let seconds = value()?.parse().map_err(|e| format!("--limit: {e}"))?;
                limit = Duration::from_secs(seconds);
            }
            "--times" => times = true,
            "--keep" => keep = true,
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
    let mut asks: Vec<Ask> = asks.into_iter().map(read).collect::<Result<_, _>>()?;
    let me = std::env::current_exe().map_err(|e| e.to_string())?;
    let front = Front::of(&me, &install)?;
    if keep {
        asks.retain(|ask| {
            let row = std::fs::read_to_string(out.join(format!("{}.row", ask.name)));
            let stands = row.is_ok_and(|row| front.keeps(ask, &row));
            if stands {
                println!("{} kept", ask.name);
            }
            !stands
        });
    }
    let without = Arc::new(without);
    let walks = Arc::new(Walks {
        next: atomic::AtomicUsize::new(0),
        loaded: Mutex::new(None),
        asks,
        front,
        install,
    });
    let (left, done) = mpsc::channel();
    let start = || {
        let (walks, without, left) = (walks.clone(), without.clone(), left.clone());
        std::thread::spawn(move || walks.work(&without, &left));
    };
    (0..threads.clamp(1, walks.asks.len().max(1))).for_each(|_| start());
    // A game is on the clock from its start; one past `limit` is red, its thread
    // is left where it hangs, and another takes the rest.
    let mut running: Vec<Option<Instant>> = vec![None; walks.asks.len()];
    let mut open = walks.asks.len();
    let mut spent: Vec<(String, Duration)> = Vec::new();
    while open > 0 {
        let (i, walked) = match done.recv_timeout(Duration::from_millis(500)) {
            Ok(Did::Began(i)) => {
                running[i] = Some(Instant::now());
                continue;
            }
            Ok(Did::Left(i, walked)) => (i, walked),
            Err(_) => {
                let late = |t: &Option<Instant>| t.is_some_and(|t| t.elapsed() > limit);
                let Some(i) = running.iter().position(late) else {
                    continue;
                };
                start();
                let why = format!("the walk is past {} s", limit.as_secs());
                let row = let_go(&walks.front, &walks.asks[i], &why);
                (
                    i,
                    Walked {
                        row,
                        spent: Vec::new(),
                    },
                )
            }
        };
        // A walk let go may still come to its end.
        let Some(began) = running[i].take() else {
            continue;
        };
        open -= 1;
        let name = &walks.asks[i].name;
        let end = walked.row.lines().last().unwrap_or_default();
        println!("{name} {:.1} s: {end}", began.elapsed().as_secs_f64());
        for (part, d) in walked.spent {
            match spent.iter_mut().find(|s| s.0 == part) {
                Some(s) => s.1 += d,
                None => spent.push((part, d)),
            }
        }
        // A part's name is no row's: it is for an eye, and no reader asks for it.
        let kind = if without.is_empty() { "row" } else { "part" };
        leave(&out.join(format!("{name}.{kind}")), &walked.row)?;
    }
    if times {
        for (part, d) in spent {
            println!("spent {part} {:.2}", d.as_secs_f64());
        }
    }
    Ok(())
}

/// A run's games, taken in turn.
struct Walks {
    next: atomic::AtomicUsize,
    /// Once they open: a load that failed is no answer for the games behind it.
    loaded: Mutex<Option<Arc<Tables>>>,
    asks: Vec<Ask>,
    front: Front,
    install: PathBuf,
}

/// What a thread says of a game.
enum Did {
    Began(usize),
    Left(usize, Walked),
}

impl Walks {
    fn work(&self, without: &[String], left: &mpsc::Sender<Did>) {
        let tables = || {
            let mut loaded = self.loaded.lock().unwrap_or_else(PoisonError::into_inner);
            if loaded.is_none() {
                *loaded = Some(Arc::new(Tables::load(&self.install)?));
            }
            Ok(loaded.clone().expect("just loaded"))
        };
        loop {
            let i = self.next.fetch_add(1, atomic::Ordering::Relaxed);
            let Some(ask) = self.asks.get(i) else {
                return;
            };
            // The run is over when nobody hears it.
            if left.send(Did::Began(i)).is_err() {
                return;
            }
            let walked = row(&self.front, &tables, ask, without);
            if left.send(Did::Left(i, walked)).is_err() {
                return;
            }
        }
    }
}
