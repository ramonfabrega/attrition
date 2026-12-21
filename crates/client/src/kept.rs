//! **A person's game is kept** (item 5500, `docs/CLIENT_INPUT.md` §114,
//! `docs/PLAY.md` P31): every game the window starts is written to a file
//! of its own while it runs and at whichever end it comes to, so a client
//! that is killed leaves one too.
//!
//! The original keeps its own under the profile's `RECORD_GAMES`:
//! `Game::run@00584590` calls `RecordGame::init_record@009537a0`, which
//! makes `<directory>\Playback - YYYY.MM.DD HH'MM'SS (Ddd).rcx` and lays
//! each command package down as it is processed. The bit, the name and
//! what the file holds are the original's here. The directory's place, the
//! rewriting, and never writing over a file that stands are ours: the
//! original streams its packages into one open file and compresses it when
//! the game closes, where ours writes the whole file beside the last one
//! and renames it, so that the file under the final name is always whole.
//!
//! No failure here stops a game or raises a dialog: it goes to the log,
//! and the next write tries again.

use crate::recording::Snapshot;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread::JoinHandle;

/// Frames between two writes of a running game: 13 s at Normal (67 ms a
/// frame, `pace::TIMINGS`) and 40 s at the slowest speed (200 ms).
pub const EVERY: i64 = 200;

/// The recorded games' directory beside the saves.
pub fn beside(saves: &Path) -> PathBuf {
    saves.parent().unwrap_or(saves).join("Recorded Games")
}

/// The original's name for a game started now, less its `.rcx`:
/// `String::time_stamp@00a1c6c0` with every part (−1), `.` between the
/// date's and `'` between the time's (`internal_strings.xml` 2788 and
/// 2789), the weekday's first three letters in brackets, after `Playback - `
/// (`translated_strings.xml` 3087). The local time is `/bin/date`'s, the
/// workspace being without `unsafe` and without a time zone of its own.
fn stamp() -> String {
    let out = std::process::Command::new("/bin/date")
        .env("LC_ALL", "C")
        .arg("+%Y.%m.%d %H'%M'%S (%a)")
        .output();
    let when = match out {
        Ok(o) if o.status.success() => String::from_utf8_lossy(&o.stdout).trim().to_string(),
        _ => std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.as_secs())
            .to_string(),
    };
    format!("Playback - {when}")
}

/// The file on disk: the name it asks for, and the path it got.
struct File {
    dir: PathBuf,
    stem: String,
    path: Option<PathBuf>,
    /// The last frame written.
    frame: i64,
}

impl File {
    /// `game` written whole beside the file, synced, then put under the
    /// final name: the first time by a hard link, which takes no name that
    /// stands, and from then on by a rename over this game's own file.
    fn write(&mut self, game: &Snapshot) -> Result<&Path, String> {
        let bytes = game.bytes()?;
        std::fs::create_dir_all(&self.dir).map_err(|e| format!("{}: {e}", self.dir.display()))?;
        let temp = self
            .dir
            .join(format!(".{}.{}.partial", self.stem, std::process::id()));
        let whole = std::fs::File::create(&temp).and_then(|mut f| {
            f.write_all(&bytes)?;
            f.sync_all()
        });
        let put = whole.map_err(|e| format!("{}: {e}", temp.display()));
        let put = put.and_then(|()| match &self.path {
            Some(own) => std::fs::rename(&temp, own)
                .map_err(|e| format!("{}: {e}", own.display()))
                .map(|()| own.clone()),
            None => self.claim(&temp),
        });
        // The rename has moved it; whatever else happened, it goes.
        let _ = std::fs::remove_file(&temp);
        let path = put?;
        self.frame = game.last;
        Ok(self.path.insert(path))
    }

    /// `temp` under the first free name.
    fn claim(&self, temp: &Path) -> Result<PathBuf, String> {
        let mut n = 1;
        loop {
            let to = self.dir.join(match n {
                1 => format!("{}.rcx", self.stem),
                n => format!("{} {n}.rcx", self.stem),
            });
            match std::fs::hard_link(temp, &to) {
                Ok(()) => return Ok(to),
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => n += 1,
                Err(e) => return Err(format!("{}: {e}", to.display())),
            }
        }
    }
}

/// A running game's file and the thread writing it.
pub struct Kept {
    file: Arc<Mutex<File>>,
    writer: Option<JoinHandle<()>>,
    /// The frame the next write is due on.
    due: i64,
}

impl Kept {
    /// A game starting now, kept under `dir`; nothing is written yet.
    pub fn new(dir: &Path) -> Kept {
        Kept::named(dir, stamp())
    }

    fn named(dir: &Path, stem: String) -> Kept {
        Kept {
            file: Arc::new(Mutex::new(File {
                dir: dir.to_owned(),
                stem,
                path: None,
                frame: 0,
            })),
            writer: None,
            due: 0,
        }
    }

    /// Whether a write is due on `frame`: [`EVERY`] frames since the last
    /// one began, and that one is over.
    pub fn is_due(&self, frame: i64) -> bool {
        frame >= self.due && self.writer.as_ref().is_none_or(JoinHandle::is_finished)
    }

    /// The game so far written on a thread of its own: the frame's thread
    /// hands over a copy of the orders and goes on.
    pub fn write(&mut self, game: Snapshot) {
        self.join();
        self.due = game.last + EVERY;
        let file = Arc::clone(&self.file);
        let spawned = std::thread::Builder::new()
            .name("kept game".into())
            .spawn(move || {
                let mut file = file.lock().unwrap_or_else(PoisonError::into_inner);
                let first = file.path.is_none();
                match file.write(&game) {
                    Ok(path) if first => println!("KEEPING this game: {}", path.display()),
                    Ok(_) => {}
                    Err(e) => eprintln!("keeping the game: {e}"),
                }
            });
        match spawned {
            Ok(h) => self.writer = Some(h),
            Err(e) => eprintln!("keeping the game: no thread: {e}"),
        }
    }

    fn join(&mut self) {
        if let Some(h) = self.writer.take()
            && h.join().is_err()
        {
            eprintln!("keeping the game: the writer panicked");
        }
    }

    /// The game over, written to its last frame. The file.
    pub fn close(mut self, game: &Snapshot) -> Result<PathBuf, String> {
        self.join();
        let mut file = self.file.lock().unwrap_or_else(PoisonError::into_inner);
        let path = file.write(game)?.to_owned();
        println!("KEPT through frame {}: {}", game.last, path.display());
        Ok(path)
    }

    #[cfg(test)]
    pub fn settled(&mut self) -> (Option<PathBuf>, i64) {
        self.join();
        let f = self.file.lock().unwrap();
        (f.path.clone(), f.frame)
    }
}

#[cfg(test)]
mod tests;
