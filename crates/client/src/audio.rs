//! **Client audio**: 100%-safe, zero-dependency Rise of Nations sound-bank
//! loader, pure-Rust PCM16 WAV decoder/resampler, stereo software mixer, and
//! safe macOS playback backend (`/usr/bin/afplay`).
//!
//! Nothing from the user's install is embedded or committed: [`SoundBank::load`]
//! parses `Data/soundfiles.xml`, `Data/soundglobals.xml`, and `Data/sound.xml`
//! directly from `--install` at runtime. Headless runs (`--still`, `--headless`,
//! `--silhouette`, `--no-audio`, and all unit tests) keep audio silent and
//! never spawn a player process.

use rondata::commands::Command;
use rondata::recgame::Order;
use std::collections::HashMap;
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, Command as ProcessCommand, Stdio};
use std::sync::{Arc, Condvar, Mutex};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

/// Mixer output sample rate (44.1 kHz stereo 16-bit signed PCM).
#[cfg_attr(not(test), allow(dead_code))]
pub const OUT_RATE: u32 = 44_100;
/// Maximum simultaneous overlapping sound-effect voices in [`MixerState`].
#[cfg_attr(not(test), allow(dead_code))]
pub const MAX_VOICES: usize = 16;
/// Maximum simultaneous overlapping SFX processes in the safe `afplay` sink.
const MAX_AFPLAY_VOICES: usize = 8;

/// Decoded stereo 16-bit PCM clip resampled to [`OUT_RATE`].
#[cfg_attr(not(test), allow(dead_code))]
#[derive(Clone, Debug)]
pub struct SoundClip {
    /// Interleaved stereo samples (`[L0, R0, L1, R1, ...]`).
    pub samples: Vec<i16>,
}

/// Decode a standard RIFF/WAVE 16-bit linear PCM file (mono or stereo, any
/// positive sample rate) into interleaved 44.1 kHz stereo `i16`.
#[cfg_attr(not(test), allow(dead_code))]
pub fn decode_wav(bytes: &[u8]) -> Option<SoundClip> {
    if bytes.len() < 44 || &bytes[0..4] != b"RIFF" || &bytes[8..12] != b"WAVE" {
        return None;
    }
    let mut pos = 12usize;
    let mut format_tag = 0u16;
    let mut channels = 0u16;
    let mut sample_rate = 0u32;
    let mut bits_per_sample = 0u16;
    let mut data_slice: Option<&[u8]> = None;

    while pos + 8 <= bytes.len() {
        let id = &bytes[pos..pos + 4];
        let size = u32::from_le_bytes(bytes[pos + 4..pos + 8].try_into().ok()?) as usize;
        pos += 8;
        let end = pos.checked_add(size)?.min(bytes.len());
        if id == b"fmt " && end - pos >= 16 {
            format_tag = u16::from_le_bytes([bytes[pos], bytes[pos + 1]]);
            channels = u16::from_le_bytes([bytes[pos + 2], bytes[pos + 3]]);
            sample_rate = u32::from_le_bytes(bytes[pos + 4..pos + 8].try_into().ok()?);
            bits_per_sample = u16::from_le_bytes([bytes[pos + 14], bytes[pos + 15]]);
        } else if id == b"data" {
            data_slice = Some(&bytes[pos..end]);
            break;
        }
        // RIFF chunks are word-aligned (padded to even size).
        pos = end + (size & 1);
    }

    if format_tag != 1 || bits_per_sample != 16 || sample_rate == 0 || !(1..=2).contains(&channels)
    {
        return None;
    }
    let raw = data_slice?;
    let frame_bytes = usize::from(channels) * 2;
    let src_frames = raw.len() / frame_bytes;
    if src_frames == 0 {
        return None;
    }

    let read_stereo = |idx: usize| -> (i32, i32) {
        let off = idx * frame_bytes;
        let l = i32::from(i16::from_le_bytes([raw[off], raw[off + 1]]));
        let r = if channels == 2 {
            i32::from(i16::from_le_bytes([raw[off + 2], raw[off + 3]]))
        } else {
            l
        };
        (l, r)
    };

    if sample_rate == OUT_RATE {
        let mut samples = Vec::with_capacity(src_frames * 2);
        for i in 0..src_frames {
            let (l, r) = read_stereo(i);
            samples.push(l as i16);
            samples.push(r as i16);
        }
        return Some(SoundClip { samples });
    }

    let out_frames = ((src_frames as u64 * u64::from(OUT_RATE)) / u64::from(sample_rate)).max(1);
    let out_frames = usize::try_from(out_frames).ok()?;
    let mut samples = Vec::with_capacity(out_frames * 2);
    // 16.16 fixed-point linear interpolation across source frames.
    let step = ((u64::from(sample_rate) << 16) / u64::from(OUT_RATE)).max(1);
    let max_idx = src_frames - 1;
    let mut acc = 0u64;
    for _ in 0..out_frames {
        let i0 = ((acc >> 16) as usize).min(max_idx);
        let i1 = (i0 + 1).min(max_idx);
        // 64 bits: a full-scale step of 65,535 times a fraction of 65,535
        // is past an `i32`, and a debug build panics on it.
        let frac = i64::from((acc & 0xffff) as u32);
        let (l0, r0) = read_stereo(i0);
        let (l1, r1) = read_stereo(i1);
        let l = l0 + (((i64::from(l1 - l0) * frac) >> 16) as i32);
        let r = r0 + (((i64::from(r1 - r0) * frac) >> 16) as i32);
        samples.push(l.clamp(i32::from(i16::MIN), i32::from(i16::MAX)) as i16);
        samples.push(r.clamp(i32::from(i16::MIN), i32::from(i16::MAX)) as i16);
        acc += step;
    }
    Some(SoundClip { samples })
}

/// Extract the value of an XML attribute `name="..."` from an opening tag slice.
fn xml_attr<'a>(tag: &'a str, name: &str) -> Option<&'a str> {
    let needle = format!("{name}=\"");
    let start = tag.find(&needle)? + needle.len();
    let rest = &tag[start..];
    let end = rest.find('"')?;
    Some(&rest[..end])
}

/// Extract text inside `<TAG>...</TAG>` from a slice.
fn xml_elem<'a>(s: &'a str, name: &str) -> Option<&'a str> {
    let open = format!("<{name}>");
    let close = format!("</{name}>");
    let start = s.find(&open)? + open.len();
    let end = s[start..].find(&close)?;
    Some(s[start..start + end].trim())
}

/// Convert a Windows-style install-relative path (`.\sounds\foo.wav`) to a
/// real path under `install`, falling back to case-insensitive directory
/// matching so mixed-case files resolve reliably on case-sensitive volumes.
fn resolve_sound_path(install: &Path, raw: &str) -> Option<PathBuf> {
    let clean = raw
        .trim()
        .trim_start_matches(".\\")
        .trim_start_matches("./")
        .replace('\\', "/");
    if clean.is_empty() {
        return None;
    }
    let direct = install.join(&clean);
    if direct.is_file() {
        return Some(direct);
    }
    let mut cur = install.to_path_buf();
    for part in clean.split('/') {
        let candidate = cur.join(part);
        if candidate.exists() {
            cur = candidate;
            continue;
        }
        let lower = part.to_ascii_lowercase();
        let found = std::fs::read_dir(&cur).ok()?.find_map(|e| {
            let e = e.ok()?;
            (e.file_name().to_string_lossy().to_ascii_lowercase() == lower).then(|| e.path())
        })?;
        cur = found;
    }
    cur.is_file().then_some(cur)
}

/// Sound-bank manifest parsed from the user's Rise of Nations install.
#[derive(Clone, Debug, Default)]
pub struct SoundBank {
    install: PathBuf,
    /// Lowercase `SOUNDFILE` tag -> raw install-relative path.
    files: HashMap<String, String>,
    /// Uppercase `GLOBAL` key -> lowercase `SOUNDFILE` tag.
    globals: HashMap<String, String>,
    /// Full soundtrack playlist (`<TRACKS><FULLINTROS>`).
    pub music_tracks: Vec<String>,
    pub win_track: Option<String>,
    pub lose_track: Option<String>,
    #[cfg_attr(not(test), allow(dead_code))]
    cache: HashMap<String, Arc<SoundClip>>,
}

impl SoundBank {
    /// Parse `Data/soundfiles.xml`, `Data/soundglobals.xml`, and `Data/sound.xml`
    /// under `install`. Missing files degrade cleanly to an empty bank.
    pub fn load(install: &Path) -> Self {
        let mut bank = Self {
            install: install.to_path_buf(),
            ..Default::default()
        };
        if let Ok(text) = std::fs::read_to_string(install.join("Data/soundfiles.xml")) {
            for line in text.lines() {
                if line.contains("<SOUNDFILE")
                    && let (Some(tag), Some(file)) = (xml_attr(line, "tag"), xml_attr(line, "file"))
                {
                    bank.files
                        .insert(tag.trim().to_ascii_lowercase(), file.trim().to_string());
                }
            }
        }
        if let Ok(text) = std::fs::read_to_string(install.join("Data/soundglobals.xml")) {
            for chunk in text.split("<GLOBAL>").skip(1) {
                if let (Some(key), Some(sound)) = (xml_elem(chunk, "KEY"), xml_elem(chunk, "SOUND"))
                {
                    bank.globals
                        .insert(key.to_ascii_uppercase(), sound.to_ascii_lowercase());
                }
            }
        }
        if let Ok(text) = std::fs::read_to_string(install.join("Data/sound.xml")) {
            let parse_section = |section: &str| -> Vec<String> {
                let open = format!("<{section}>");
                let close = format!("</{section}>");
                let Some(start) = text.find(&open).map(|i| i + open.len()) else {
                    return Vec::new();
                };
                let Some(end) = text[start..].find(&close) else {
                    return Vec::new();
                };
                text[start..start + end]
                    .lines()
                    .filter(|l| l.contains("<SOUND"))
                    .filter_map(|l| xml_attr(l, "file").map(str::to_string))
                    .collect()
            };
            bank.music_tracks = parse_section("FULLINTROS");
            bank.win_track = parse_section("WIN").into_iter().next();
            bank.lose_track = parse_section("LOSE").into_iter().next();
        }
        bank
    }

    pub fn file_count(&self) -> usize {
        self.files.len()
    }

    #[cfg_attr(not(test), allow(dead_code))]
    pub fn global_count(&self) -> usize {
        self.globals.len()
    }

    /// Resolve a `GLOBAL` key (e.g. `"RALLY_POINT"`) or a direct `SOUNDFILE`
    /// tag (e.g. `"citizen_select"`) to its `.wav` path on disk.
    pub fn resolve_key(&self, key_or_tag: &str) -> Option<PathBuf> {
        let tag = self
            .globals
            .get(&key_or_tag.to_ascii_uppercase())
            .cloned()
            .unwrap_or_else(|| key_or_tag.to_ascii_lowercase());
        let rel = self.files.get(&tag)?;
        resolve_sound_path(&self.install, rel)
    }

    /// Resolve a raw install-relative track path (for music/victory/defeat).
    pub fn resolve_track(&self, raw_rel: &str) -> Option<PathBuf> {
        resolve_sound_path(&self.install, raw_rel)
    }

    /// Resolve and decode + cache a `GLOBAL` key or `SOUNDFILE` tag into PCM.
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn clip(&mut self, key_or_tag: &str) -> Option<Arc<SoundClip>> {
        let tag = self
            .globals
            .get(&key_or_tag.to_ascii_uppercase())
            .cloned()
            .unwrap_or_else(|| key_or_tag.to_ascii_lowercase());
        if let Some(hit) = self.cache.get(&tag) {
            return Some(Arc::clone(hit));
        }
        let rel = self.files.get(&tag)?;
        let path = resolve_sound_path(&self.install, rel)?;
        let bytes = std::fs::read(path).ok()?;
        let clip = Arc::new(decode_wav(&bytes)?);
        self.cache.insert(tag, Arc::clone(&clip));
        Some(clip)
    }

    /// Decode a raw install-relative track path into PCM.
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn track_clip(&self, raw_rel: &str) -> Option<Arc<SoundClip>> {
        let path = resolve_sound_path(&self.install, raw_rel)?;
        let bytes = std::fs::read(path).ok()?;
        Some(Arc::new(decode_wav(&bytes)?))
    }
}

/// Active playing voice inside [`MixerState`].
#[cfg_attr(not(test), allow(dead_code))]
struct Voice {
    clip: Arc<SoundClip>,
    cursor: usize,
    gain_q8: i32,
}

/// Pure-Rust stereo mixer combining SFX voices and a music track.
///
/// Tested headless and ready to feed a cross-platform PCM stream (e.g. `cpal`
/// or `rodio`) whenever a dependency is added; macOS interactive playback
/// currently uses the 100%-safe [`AfplaySink`] below so the workspace's
/// `-F unsafe-code` invariant stays intact with zero new crate dependencies.
#[cfg_attr(not(test), allow(dead_code))]
pub struct MixerState {
    voices: Vec<Voice>,
    music: Option<Voice>,
    pub sfx_gain_q8: i32,
    pub music_gain_q8: i32,
    pub muted: bool,
}

impl Default for MixerState {
    fn default() -> Self {
        Self {
            voices: Vec::with_capacity(MAX_VOICES),
            music: None,
            sfx_gain_q8: 200,  // ~0.78
            music_gain_q8: 90, // ~0.35 background bed
            muted: false,
        }
    }
}

#[cfg_attr(not(test), allow(dead_code))]
impl MixerState {
    pub fn play_sfx(&mut self, clip: Arc<SoundClip>) {
        if self.voices.len() >= MAX_VOICES {
            self.voices.remove(0);
        }
        self.voices.push(Voice {
            clip,
            cursor: 0,
            gain_q8: self.sfx_gain_q8,
        });
    }

    pub fn set_music(&mut self, clip: Arc<SoundClip>) {
        self.music = Some(Voice {
            clip,
            cursor: 0,
            gain_q8: self.music_gain_q8,
        });
    }

    pub fn music_finished(&self) -> bool {
        self.music
            .as_ref()
            .is_none_or(|m| m.cursor >= m.clip.samples.len())
    }

    /// Mix all active voices and music into interleaved stereo `out`.
    pub fn mix_into(&mut self, out: &mut [i16]) {
        out.fill(0);
        if self.muted {
            if let Some(m) = &mut self.music {
                m.cursor = (m.cursor + out.len()).min(m.clip.samples.len());
            }
            self.voices.clear();
            return;
        }
        let mut accum = vec![0i32; out.len()];
        if let Some(m) = &mut self.music {
            let avail = m.clip.samples.len().saturating_sub(m.cursor);
            let n = avail.min(out.len());
            for (dst, &src) in accum[..n]
                .iter_mut()
                .zip(&m.clip.samples[m.cursor..m.cursor + n])
            {
                *dst += (i32::from(src) * m.gain_q8) >> 8;
            }
            m.cursor += n;
        }
        for v in &mut self.voices {
            let avail = v.clip.samples.len().saturating_sub(v.cursor);
            let n = avail.min(out.len());
            for (dst, &src) in accum[..n]
                .iter_mut()
                .zip(&v.clip.samples[v.cursor..v.cursor + n])
            {
                *dst += (i32::from(src) * v.gain_q8) >> 8;
            }
            v.cursor += n;
        }
        self.voices.retain(|v| v.cursor < v.clip.samples.len());
        for (o, a) in out.iter_mut().zip(accum) {
            *o = a.clamp(i32::from(i16::MIN), i32::from(i16::MAX)) as i16;
        }
    }
}

/// Map a freshly issued gameplay [`Order`] to the corresponding RoN sound key/tag.
pub fn key_for_order(order: &Order) -> Option<&'static str> {
    for cmd in &order.2 {
        match cmd {
            Command::MoveTo { .. }
            | Command::MoveNear { .. }
            | Command::Follow { .. }
            | Command::Gather { .. }
            | Command::CityGather { .. }
            | Command::Repair { .. }
            | Command::Garrison { .. }
            | Command::Patrol { .. } => {
                return Some("FOLLOW_ACK");
            }
            Command::Attack { .. }
            | Command::SiegeAttack { .. }
            | Command::AttackGround { .. }
            | Command::Guard { .. } => return Some("GUARD_ACK"),
            Command::Build { .. } => return Some("BUILDING_DROPPED"),
            Command::GatherPoint { .. } => return Some("RALLY_POINT"),
            Command::Disband { .. } => return Some("DISBAND_COMPLETE"),
            Command::Pause { .. } => return Some("PAUSE"),
            Command::QueueUp { .. } | Command::Buy { .. } | Command::Sell { .. } => {
                return Some("TOP_MENU_BUTTON");
            }
            _ => {}
        }
    }
    None
}

/// Minimum interval between music-completion polls to the audio supervisor.
const MUSIC_QUERY_INTERVAL: Duration = Duration::from_millis(200);

/// Pipe-bound POSIX `/bin/sh` supervisor that owns all player child processes.
///
/// The client holds the sole write end of the supervisor's stdin pipe (created
/// with `FD_CLOEXEC` by `std::process::Command`). When the client exits for any
/// reason — normal drop, menu quit, window close, Escape, panic,
/// `std::process::exit`, `SIGTERM`, or uncatchable `SIGKILL` — the kernel closes
/// the pipe, the supervisor's `read` receives EOF immediately, and `cleanup`
/// kills and reaps every player child before exiting.
const SUPERVISOR_SCRIPT: &str = r#"
BIN="$1"
MAX="$2"
mpid=""
mgen=""
spids=""
cleaned=0

stop_children() {
    if [ -n "$mpid" ]; then
        kill -9 "$mpid" 2>/dev/null
    fi
    for p in $spids; do
        kill -9 "$p" 2>/dev/null
    done
    wait 2>/dev/null
    mpid=""
    spids=""
}

cleanup() {
    [ "$cleaned" -eq 1 ] && return
    cleaned=1
    stop_children
}

trap 'cleanup; exit 0' HUP INT TERM PIPE EXIT

reap_sfx() {
    keep=""
    for p in $spids; do
        if kill -0 "$p" 2>/dev/null; then
            keep="$keep $p"
        fi
    done
    spids="${keep# }"
}

while IFS= read -r cmd; do
    case "$cmd" in
        S)
            IFS= read -r vol || break
            IFS= read -r path || break
            reap_sfx
            if [ -n "$spids" ]; then
                set -- $spids
                while [ "$#" -ge "$MAX" ]; do
                    kill -9 "$1" 2>/dev/null
                    shift
                done
                spids="$*"
            fi
            "$BIN" -v "$vol" "$path" </dev/null >/dev/null 2>&1 &
            pid=$!
            spids="${spids:+$spids }$pid"
            printf 'S %s\n' "$pid"
            ;;
        M)
            IFS= read -r gen || break
            IFS= read -r vol || break
            IFS= read -r path || break
            if [ -n "$mpid" ]; then
                kill -9 "$mpid" 2>/dev/null
                wait "$mpid" 2>/dev/null
                mpid=""
            fi
            "$BIN" -v "$vol" "$path" </dev/null >/dev/null 2>&1 &
            mpid=$!
            mgen="$gen"
            printf 'M %s %s\n' "$gen" "$mpid"
            ;;
        X)
            stop_children
            printf 'X\n'
            ;;
        Q)
            if [ -n "$mpid" ]; then
                if ! kill -0 "$mpid" 2>/dev/null; then
                    wait "$mpid" 2>/dev/null
                    mpid=""
                    printf 'D %s\n' "$mgen"
                fi
            elif [ -n "$mgen" ]; then
                printf 'D %s\n' "$mgen"
            fi
            ;;
    esac
done
cleanup
"#;

#[derive(Default)]
struct SupervisorState {
    music_done_gen: u64,
    #[cfg(test)]
    spawned_pids: Vec<u32>,
}

/// 100%-safe playback backend using macOS `/usr/bin/afplay` behind a pipe-bound
/// supervisor so no player child can outlive the client under any exit path.
struct AfplaySink {
    supervisor: Child,
    stdin: Option<ChildStdin>,
    reader: Option<JoinHandle<()>>,
    track: Arc<(Mutex<SupervisorState>, Condvar)>,
    music_gen: u64,
    last_query: Option<Instant>,
    muted: bool,
}

impl AfplaySink {
    fn open() -> Option<Self> {
        Self::open_with_bin(PathBuf::from("/usr/bin/afplay"))
    }

    fn open_with_bin(bin: PathBuf) -> Option<Self> {
        if !bin.is_file() || !Path::new("/bin/sh").is_file() {
            return None;
        }
        let mut supervisor = ProcessCommand::new("/bin/sh")
            .arg("-c")
            .arg(SUPERVISOR_SCRIPT)
            .arg("attrition-audio-supervisor")
            .arg(&bin)
            .arg(MAX_AFPLAY_VOICES.to_string())
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .ok()?;
        let stdin = supervisor.stdin.take()?;
        let stdout = supervisor.stdout.take()?;
        let track = Arc::new((Mutex::new(SupervisorState::default()), Condvar::new()));
        let reader_track = Arc::clone(&track);
        let reader = std::thread::Builder::new()
            .name("audio-supervisor-reader".into())
            .spawn(move || {
                let mut lines = BufReader::new(stdout).lines();
                while let Some(Ok(line)) = lines.next() {
                    let mut parts = line.split_whitespace();
                    match parts.next() {
                        Some("D") => {
                            if let Some(gen_val) = parts.next().and_then(|s| s.parse::<u64>().ok())
                                && let Ok(mut st) = reader_track.0.lock()
                            {
                                st.music_done_gen = st.music_done_gen.max(gen_val);
                                reader_track.1.notify_all();
                            }
                        }
                        #[cfg(test)]
                        Some("S") => {
                            if let Some(pid) = parts.next().and_then(|s| s.parse::<u32>().ok())
                                && let Ok(mut st) = reader_track.0.lock()
                            {
                                st.spawned_pids.push(pid);
                                reader_track.1.notify_all();
                            }
                        }
                        #[cfg(test)]
                        Some("M") => {
                            let _gen = parts.next();
                            if let Some(pid) = parts.next().and_then(|s| s.parse::<u32>().ok())
                                && let Ok(mut st) = reader_track.0.lock()
                            {
                                st.spawned_pids.push(pid);
                                reader_track.1.notify_all();
                            }
                        }
                        _ => {}
                    }
                }
            })
            .ok()?;
        Some(Self {
            supervisor,
            stdin: Some(stdin),
            reader: Some(reader),
            track,
            music_gen: 0,
            last_query: None,
            muted: false,
        })
    }

    fn send(&mut self, msg: &str) {
        if let Some(stdin) = &mut self.stdin
            && (stdin.write_all(msg.as_bytes()).is_err() || stdin.flush().is_err())
        {
            self.stdin = None;
        }
    }

    fn clean_path(path: &Path) -> Option<&str> {
        let s = path.to_str()?;
        (!s.is_empty() && !s.contains(['\n', '\r', '\0'])).then_some(s)
    }

    fn stop_all(&mut self) {
        if let Ok(mut st) = self.track.0.lock() {
            st.music_done_gen = st.music_done_gen.max(self.music_gen);
        }
        self.send("X\n");
    }

    fn play_sfx(&mut self, path: &Path) {
        if self.muted {
            return;
        }
        let Some(p) = Self::clean_path(path) else {
            return;
        };
        self.send(&format!("S\n0.75\n{p}\n"));
    }

    fn set_music(&mut self, path: &Path) {
        if self.muted {
            self.stop_all();
            return;
        }
        let Some(p) = Self::clean_path(path) else {
            return;
        };
        self.music_gen = self.music_gen.wrapping_add(1);
        let gen_val = self.music_gen;
        self.last_query = Some(Instant::now());
        self.send(&format!("M\n{gen_val}\n0.35\n{p}\n"));
    }

    fn music_finished(&mut self) -> bool {
        let done = self
            .track
            .0
            .lock()
            .is_ok_and(|st| st.music_done_gen >= self.music_gen);
        if done {
            return true;
        }
        let now = Instant::now();
        if self
            .last_query
            .is_none_or(|t| now.duration_since(t) >= MUSIC_QUERY_INTERVAL)
        {
            self.last_query = Some(now);
            self.send("Q\n");
        }
        false
    }

    fn toggle_mute(&mut self) -> bool {
        self.muted = !self.muted;
        if self.muted {
            self.stop_all();
        }
        self.muted
    }

    #[cfg(test)]
    fn supervisor_pid(&self) -> u32 {
        self.supervisor.id()
    }

    #[cfg(test)]
    fn wait_for_spawn_count(&self, count: usize, timeout: Duration) -> Vec<u32> {
        let deadline = Instant::now() + timeout;
        let Ok(mut st) = self.track.0.lock() else {
            return Vec::new();
        };
        while st.spawned_pids.len() < count {
            let Some(rem) = deadline.checked_duration_since(Instant::now()) else {
                break;
            };
            let Ok((guard, _)) = self.track.1.wait_timeout(st, rem) else {
                return Vec::new();
            };
            st = guard;
        }
        st.spawned_pids.clone()
    }
}

impl Drop for AfplaySink {
    fn drop(&mut self) {
        // Closing the stdin pipe delivers EOF to the supervisor, which kills
        // and reaps every player child before exiting.
        self.stdin.take();
        let _ = self.supervisor.wait();
        if let Some(reader) = self.reader.take() {
            let _ = reader.join();
        }
    }
}

/// High-level live audio engine owned by the windowed client.
pub struct AudioEngine {
    bank: SoundBank,
    sink: AfplaySink,
    track_idx: usize,
    last_ages: Option<i32>,
    endgame_played: bool,
}

impl AudioEngine {
    /// Open audio playback for `install`. Returns `None` if `enabled` is false,
    /// the install has no audio tables, or no platform playback sink exists.
    pub fn open(install: &Path, enabled: bool) -> Option<Self> {
        if !enabled {
            return None;
        }
        let bank = SoundBank::load(install);
        if bank.file_count() == 0 && bank.music_tracks.is_empty() {
            return None;
        }
        let sink = AfplaySink::open()?;
        Some(Self {
            bank,
            sink,
            track_idx: 0,
            last_ages: None,
            endgame_played: false,
        })
    }

    #[cfg(test)]
    fn with_bank_and_bin(bank: SoundBank, bin: PathBuf) -> Option<Self> {
        let sink = AfplaySink::open_with_bin(bin)?;
        Some(Self {
            bank,
            sink,
            track_idx: 0,
            last_ages: None,
            endgame_played: false,
        })
    }

    pub fn play_key(&mut self, key_or_tag: &str) {
        if let Some(path) = self.bank.resolve_key(key_or_tag) {
            self.sink.play_sfx(&path);
        }
    }

    pub fn on_order(&mut self, order: &Order) {
        if let Some(key) = key_for_order(order) {
            self.play_key(key);
        }
    }

    /// Toggle mute and return the new mute state.
    pub fn toggle_mute(&mut self) -> bool {
        self.sink.toggle_mute()
    }

    /// Poll gameplay state transitions (age advance, victory/defeat, next music
    /// track) once per rendered frame.
    pub fn poll(&mut self, sim: &sim::Sim, player: sim::Player, playing: bool) {
        let end = sim.leader_endgame(player);
        if !self.endgame_played && (end.won || end.defeated_by >= 0) {
            self.endgame_played = true;
            let track = if end.won {
                self.bank.win_track.as_deref()
            } else {
                self.bank.lose_track.as_deref()
            };
            if let Some(rel) = track
                && let Some(path) = self.bank.resolve_track(rel)
            {
                self.sink.set_music(&path);
            }
            return;
        }
        if let Some(tech) = sim.tech.get(player as usize) {
            if let Some(prev) = self.last_ages
                && tech.ages > prev
            {
                self.play_key("AGE_ADVANCE_PLAYER");
            }
            self.last_ages = Some(tech.ages);
        }
        if playing
            && !self.sink.muted
            && !self.bank.music_tracks.is_empty()
            && self.sink.music_finished()
        {
            let rel = self.bank.music_tracks[self.track_idx % self.bank.music_tracks.len()].clone();
            self.track_idx = self.track_idx.wrapping_add(1);
            if let Some(path) = self.bank.resolve_track(&rel) {
                self.sink.set_music(&path);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make_wav(channels: u16, sample_rate: u32, pcm: &[i16]) -> Vec<u8> {
        let data_bytes = (pcm.len() * 2) as u32;
        let riff_size = 36 + data_bytes;
        let mut out = Vec::with_capacity(44 + data_bytes as usize);
        out.extend_from_slice(b"RIFF");
        out.extend_from_slice(&riff_size.to_le_bytes());
        out.extend_from_slice(b"WAVE");
        out.extend_from_slice(b"fmt ");
        out.extend_from_slice(&16u32.to_le_bytes());
        out.extend_from_slice(&1u16.to_le_bytes()); // PCM
        out.extend_from_slice(&channels.to_le_bytes());
        out.extend_from_slice(&sample_rate.to_le_bytes());
        let byte_rate = sample_rate * u32::from(channels) * 2;
        out.extend_from_slice(&byte_rate.to_le_bytes());
        let block_align = channels * 2;
        out.extend_from_slice(&block_align.to_le_bytes());
        out.extend_from_slice(&16u16.to_le_bytes());
        out.extend_from_slice(b"data");
        out.extend_from_slice(&data_bytes.to_le_bytes());
        for &s in pcm {
            out.extend_from_slice(&s.to_le_bytes());
        }
        out
    }

    #[test]
    fn decode_wav_handles_mono_resampling_and_stereo_passthrough() {
        let stereo = make_wav(2, OUT_RATE, &[1000, -1000, 2000, -2000]);
        let clip = decode_wav(&stereo).expect("valid stereo wav");
        assert_eq!(clip.samples, vec![1000, -1000, 2000, -2000]);

        let mono = make_wav(1, 22_050, &[0, 10_000, 20_000, 30_000]);
        let up = decode_wav(&mono).expect("valid mono wav");
        assert_eq!(up.samples.len(), 8 * 2);
        assert_eq!(up.samples[0], up.samples[1]);
        assert!(up.samples[2] > 0 && up.samples[2] < 10_000, "linear interp");

        assert!(decode_wav(b"not a wav").is_none());
    }

    #[test]
    fn mixer_combines_voices_clamps_and_respects_mute() {
        let mut mixer = MixerState {
            sfx_gain_q8: 256,
            music_gain_q8: 256,
            ..Default::default()
        };
        let loud = Arc::new(SoundClip {
            samples: vec![25_000, -25_000, 25_000, -25_000],
        });
        let bed = Arc::new(SoundClip {
            samples: vec![1_000, -1_000, 1_000, -1_000],
        });
        assert!(mixer.music_finished());
        mixer.set_music(Arc::clone(&bed));
        assert!(!mixer.music_finished());
        mixer.play_sfx(Arc::clone(&loud));
        mixer.play_sfx(Arc::clone(&loud));
        let mut buf = [0i16; 4];
        mixer.mix_into(&mut buf);
        assert_eq!(buf, [i16::MAX, i16::MIN, i16::MAX, i16::MIN]);
        assert!(mixer.voices.is_empty(), "finished voices pruned");
        assert!(mixer.music_finished(), "music reached end");

        mixer.muted = true;
        mixer.set_music(bed);
        mixer.play_sfx(loud);
        mixer.mix_into(&mut buf);
        assert_eq!(buf, [0, 0, 0, 0]);
        assert!(mixer.music_finished(), "muted music still advances cursor");
    }

    #[test]
    fn key_for_order_maps_gameplay_commands_to_global_keys() {
        let order = |cmd| (10, 1, vec![cmd]);
        assert_eq!(
            key_for_order(&order(Command::MoveTo {
                to_x: 100,
                to_y: 200,
                set_angle: 0,
                angle: 0,
                orders: 0,
                queued: 0,
                form: 0,
                width: 0,
                disembark: 0,
            })),
            Some("FOLLOW_ACK")
        );
        assert_eq!(
            key_for_order(&order(Command::Attack {
                ox: 2,
                whom: 1,
                ignore: 0,
                queued: 0,
            })),
            Some("GUARD_ACK")
        );
        assert_eq!(
            key_for_order(&order(Command::Build {
                x: 100,
                y: 200,
                x2: 100,
                y2: 200,
                build: 1,
                queued: 0,
            })),
            Some("BUILDING_DROPPED")
        );
        assert_eq!(
            key_for_order(&order(Command::GatherPoint {
                x: 100,
                y: 200,
                action: 0,
                add_to_end: 0,
            })),
            Some("RALLY_POINT")
        );
        assert_eq!(
            key_for_order(&order(Command::QueueUp { unit: 1, num: 1 })),
            Some("TOP_MENU_BUTTON")
        );
        assert_eq!(
            key_for_order(&order(Command::Pause { state: 1 })),
            Some("PAUSE")
        );
        assert_eq!(key_for_order(&(10, 1, vec![])), None);
    }

    #[test]
    fn sound_bank_loads_real_install_tables_and_decodes_clips() {
        let root = std::env::var_os("RON_INSTALL")
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from("../../game"));
        if !root.join("Data/soundfiles.xml").is_file() {
            println!(
                "skipping: no install at {} (set RON_INSTALL)",
                root.display()
            );
            return;
        }
        let mut bank = SoundBank::load(&root);
        assert!(bank.file_count() > 500, "soundfiles.xml loaded");
        assert!(bank.global_count() > 300, "soundglobals.xml loaded");
        assert!(bank.music_tracks.len() > 20, "sound.xml tracks loaded");
        assert!(bank.win_track.is_some());
        assert!(bank.lose_track.is_some());

        for key in [
            "RALLY_POINT",
            "BUILDING_DROPPED",
            "AGE_ADVANCE_PLAYER",
            "GUARD_ACK",
            "TOP_MENU_BUTTON",
        ] {
            assert!(
                bank.resolve_key(key).is_some(),
                "expected wav path for {key}"
            );
            let clip = bank
                .clip(key)
                .unwrap_or_else(|| panic!("expected clip for {key}"));
            assert!(!clip.samples.is_empty(), "non-empty PCM for {key}");
        }
        let win = bank.win_track.as_deref().expect("win track");
        assert!(bank.resolve_track(win).is_some(), "win track path resolves");
        let win_clip = bank.track_clip(win).expect("win track decodes");
        assert!(!win_clip.samples.is_empty(), "win track non-empty PCM");
    }

    fn pid_alive(pid: u32) -> bool {
        ProcessCommand::new("/bin/kill")
            .args(["-0", &pid.to_string()])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .is_ok_and(|s| s.success())
    }

    fn force_kill(pid: u32) {
        let _ = ProcessCommand::new("/bin/kill")
            .args(["-KILL", &pid.to_string()])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status();
    }

    fn wait_all_dead(pids: &[u32], timeout: Duration) -> Vec<u32> {
        let deadline = Instant::now() + timeout;
        loop {
            let alive: Vec<u32> = pids.iter().copied().filter(|&p| pid_alive(p)).collect();
            if alive.is_empty() || Instant::now() >= deadline {
                return alive;
            }
            std::thread::sleep(Duration::from_millis(20));
        }
    }

    struct TempAudioFixture {
        dir: PathBuf,
        player: PathBuf,
        wav: PathBuf,
    }

    impl TempAudioFixture {
        fn new(label: &str) -> Self {
            use std::os::unix::fs::PermissionsExt;
            let dir = std::env::temp_dir().join(format!(
                "attrition-p7-{label}-{}-{}",
                std::process::id(),
                Instant::now().elapsed().as_nanos()
            ));
            let _ = std::fs::remove_dir_all(&dir);
            std::fs::create_dir_all(&dir).expect("create temp audio dir");
            let player = dir.join("mock_player.sh");
            std::fs::write(&player, "#!/bin/sh\nexec /bin/sleep 30\n").expect("write mock player");
            std::fs::set_permissions(&player, std::fs::Permissions::from_mode(0o755))
                .expect("chmod mock player");
            let wav = dir.join("silence.wav");
            std::fs::write(&wav, make_wav(1, 8_000, &[0; 64])).expect("write wav");
            Self { dir, player, wav }
        }

        fn bank(&self) -> SoundBank {
            let mut files = HashMap::new();
            files.insert("follow_ack".into(), "silence.wav".into());
            let mut globals = HashMap::new();
            globals.insert("FOLLOW_ACK".into(), "follow_ack".into());
            SoundBank {
                install: self.dir.clone(),
                files,
                globals,
                music_tracks: vec!["silence.wav".into()],
                win_track: Some("silence.wav".into()),
                lose_track: Some("silence.wav".into()),
                cache: HashMap::new(),
            }
        }
    }

    impl Drop for TempAudioFixture {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.dir);
        }
    }

    fn assert_dead_after_exit(label: &str, pids: &[u32]) {
        let survivors = wait_all_dead(pids, Duration::from_secs(3));
        for &p in &survivors {
            force_kill(p);
        }
        assert!(
            survivors.is_empty(),
            "{label}: sound child(ren) outlived the client: {survivors:?} (all tracked: {pids:?})"
        );
    }

    /// Child entrypoint re-executed by [`no_sound_outlives_the_client`] to test
    /// out-of-process exits (`drop`, `panic`, `exit1`, `signal`). No-op unless
    /// `ATTRITION_P7_MODE` is set.
    #[test]
    fn p7_child_entry() {
        let Ok(mode) = std::env::var("ATTRITION_P7_MODE") else {
            return;
        };
        let player = PathBuf::from(std::env::var("ATTRITION_P7_PLAYER").expect("player env"));
        let wav = PathBuf::from(std::env::var("ATTRITION_P7_WAV").expect("wav env"));
        let dir = wav.parent().expect("wav parent").to_path_buf();
        let mut files = HashMap::new();
        files.insert("follow_ack".into(), "silence.wav".into());
        let mut globals = HashMap::new();
        globals.insert("FOLLOW_ACK".into(), "follow_ack".into());
        let bank = SoundBank {
            install: dir,
            files,
            globals,
            music_tracks: vec!["silence.wav".into()],
            win_track: None,
            lose_track: None,
            cache: HashMap::new(),
        };
        let mut engine = AudioEngine::with_bank_and_bin(bank, player).expect("open audio engine");
        engine.play_key("FOLLOW_ACK");
        engine.sink.set_music(&wav);
        let spawned = engine.sink.wait_for_spawn_count(2, Duration::from_secs(5));
        assert_eq!(spawned.len(), 2, "expected sfx + music child pids");
        println!(
            "P7_PIDS {} {} {}",
            engine.sink.supervisor_pid(),
            spawned[0],
            spawned[1]
        );
        let _ = std::io::stdout().flush();
        // Wait for the parent test to confirm all three PIDs are alive before
        // we trigger the exit path (or get killed by a signal).
        let mut go = String::new();
        let _ = std::io::stdin().read_line(&mut go);
        match mode.as_str() {
            "drop" => {
                drop(engine);
            }
            "panic" => {
                panic!("simulated client panic while sound is playing");
            }
            "exit1" => {
                // Keep `engine` live across `process::exit(1)`, matching
                // `main.rs` on `run_app` / `recording.save` errors.
                std::process::exit(1);
            }
            "signal" => {
                std::thread::sleep(Duration::from_secs(30));
                drop(engine);
            }
            other => panic!("unknown ATTRITION_P7_MODE: {other}"),
        }
    }

    fn run_child_exit_mode(fix: &TempAudioFixture, mode: &str, signal: Option<&str>) {
        let exe = std::env::current_exe().expect("current test binary");
        let mut child = ProcessCommand::new(exe)
            .args(["--exact", "audio::tests::p7_child_entry", "--nocapture"])
            .env("ATTRITION_P7_MODE", mode)
            .env("ATTRITION_P7_PLAYER", &fix.player)
            .env("ATTRITION_P7_WAV", &fix.wav)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .expect("spawn p7 child");

        let mut child_stdin = child.stdin.take().expect("child stdin");
        let stdout = child.stdout.take().expect("child stdout");
        let mut pids = None;
        for line in BufReader::new(stdout).lines().map_while(Result::ok) {
            if let Some(rest) = line.strip_prefix("P7_PIDS ") {
                let parsed: Vec<u32> = rest
                    .split_whitespace()
                    .filter_map(|s| s.parse().ok())
                    .collect();
                if parsed.len() == 3 {
                    pids = Some(parsed);
                    break;
                }
            }
        }
        let pids = pids.unwrap_or_else(|| {
            let _ = child.kill();
            let _ = child.wait();
            panic!("{mode}: child did not report P7_PIDS");
        });
        for &p in &pids {
            assert!(
                pid_alive(p),
                "{mode}: expected child pid {p} alive before client exit (pids {pids:?})"
            );
        }
        if let Some(sig) = signal {
            let status = ProcessCommand::new("/bin/kill")
                .args([sig, &child.id().to_string()])
                .status()
                .expect("send signal");
            assert!(status.success(), "{mode}: failed to send {sig}");
            drop(child_stdin);
        } else {
            let _ = child_stdin.write_all(b"GO\n");
            let _ = child_stdin.flush();
            drop(child_stdin);
        }
        let _ = child.wait();
        assert_dead_after_exit(&format!("{mode}{}", signal.unwrap_or("")), &pids);
    }

    /// **P7** (`docs/PLAY.md`): no sound child outlives the client, whichever
    /// way it exits — the menu's quit, the window's close, Escape, a panic,
    /// `std::process::exit(1)`, `SIGTERM`, or `SIGKILL`.
    #[test]
    fn no_sound_outlives_the_client() {
        let fix = TempAudioFixture::new("exits");

        // 1. Out-of-process exits: normal drop, panic, process::exit(1), SIGTERM, SIGKILL.
        run_child_exit_mode(&fix, "drop", None);
        run_child_exit_mode(&fix, "panic", None);
        run_child_exit_mode(&fix, "exit1", None);
        run_child_exit_mode(&fix, "signal", Some("-TERM"));
        run_child_exit_mode(&fix, "signal", Some("-KILL"));

        // 2. In-process panic unwind with AudioEngine live.
        let unwind_pids = Arc::new(Mutex::new(Vec::new()));
        let unwind_out = Arc::clone(&unwind_pids);
        let res = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let mut engine =
                AudioEngine::with_bank_and_bin(fix.bank(), fix.player.clone()).expect("engine");
            engine.play_key("FOLLOW_ACK");
            let spawned = engine.sink.wait_for_spawn_count(1, Duration::from_secs(5));
            assert_eq!(spawned.len(), 1);
            assert!(pid_alive(spawned[0]), "player alive before unwind");
            *unwind_out.lock().unwrap() = vec![engine.sink.supervisor_pid(), spawned[0]];
            panic!("in-process unwind");
        }));
        assert!(res.is_err());
        let pids = unwind_pids.lock().unwrap().clone();
        assert_eq!(pids.len(), 2);
        assert_dead_after_exit("in-process unwind", &pids);

        // 3. Client App exit paths through the headless driver: Escape on the
        //    lobby page, the menu's QUIT, and window close (App dropped).
        if let Some(mut d) = crate::driven::Driver::page() {
            let mut engine =
                AudioEngine::with_bank_and_bin(fix.bank(), fix.player.clone()).expect("engine");
            engine.play_key("FOLLOW_ACK");
            let spawned = engine.sink.wait_for_spawn_count(1, Duration::from_secs(5));
            assert_eq!(spawned.len(), 1);
            let pids = [engine.sink.supervisor_pid(), spawned[0]];
            assert!(pid_alive(pids[1]), "player alive on lobby page");
            d.app.audio = Some(engine);
            d.key(crate::driven::named(crate::NamedKey::Escape));
            assert!(d.app.quit, "Escape on the lobby page asks to quit");
            drop(d);
            assert_dead_after_exit("Escape on lobby page", &pids);
        }
        if let Some(mut d) = crate::driven::Driver::game() {
            let mut engine =
                AudioEngine::with_bank_and_bin(fix.bank(), fix.player.clone()).expect("engine");
            engine.play_key("FOLLOW_ACK");
            let spawned = engine.sink.wait_for_spawn_count(1, Duration::from_secs(5));
            assert_eq!(spawned.len(), 1);
            let pids = [engine.sink.supervisor_pid(), spawned[0]];
            assert!(pid_alive(pids[1]), "player alive in game");
            d.app.audio = Some(engine);
            d.open_menu();
            let (x, y) = d.menu_button(crate::playfeel::MenuAction::Quit);
            d.click(crate::MouseButton::Left, x, y);
            assert!(d.app.quit, "menu QUIT asks to quit");
            drop(d);
            assert_dead_after_exit("menu QUIT", &pids);
        }
        if let Some(mut d) = crate::driven::Driver::game() {
            let mut engine =
                AudioEngine::with_bank_and_bin(fix.bank(), fix.player.clone()).expect("engine");
            engine.sink.set_music(&fix.wav);
            let spawned = engine.sink.wait_for_spawn_count(1, Duration::from_secs(5));
            assert_eq!(spawned.len(), 1);
            let pids = [engine.sink.supervisor_pid(), spawned[0]];
            assert!(pid_alive(pids[1]), "music alive before window close");
            d.app.audio = Some(engine);
            // WindowEvent::CloseRequested exits the event loop and drops App.
            drop(d);
            assert_dead_after_exit("window close", &pids);
        }
    }

    struct RecordingPlayerFixture {
        dir: PathBuf,
        player: PathBuf,
        log: PathBuf,
        wav_dir: PathBuf,
    }

    impl RecordingPlayerFixture {
        fn new(label: &str) -> Self {
            use std::os::unix::fs::PermissionsExt;
            let dir = std::env::temp_dir().join(format!(
                "attrition-audio-{label}-{}-{}",
                std::process::id(),
                Instant::now().elapsed().as_nanos()
            ));
            let _ = std::fs::remove_dir_all(&dir);
            std::fs::create_dir_all(&dir).expect("create temp dir");
            let log = dir.join("played.log");
            let player = dir.join("record_player.sh");
            let script = format!(
                "#!/bin/sh\nprintf '%s\\t%s\\t%s\\n' \"$1\" \"$2\" \"$3\" >> '{}'\n",
                log.display()
            );
            std::fs::write(&player, script).expect("write record player");
            std::fs::set_permissions(&player, std::fs::Permissions::from_mode(0o755))
                .expect("chmod record player");
            let wav_dir = dir.join("wavs");
            std::fs::create_dir_all(&wav_dir).expect("create wavs dir");
            for name in ["order.wav", "rally.wav", "age.wav"] {
                std::fs::write(wav_dir.join(name), make_wav(1, 8_000, &[0; 32]))
                    .expect("write dummy wav");
            }
            Self {
                dir,
                player,
                log,
                wav_dir,
            }
        }

        fn synthetic_bank(&self) -> SoundBank {
            let mut files = HashMap::new();
            files.insert("follow_ack".into(), "order.wav".into());
            files.insert("rally_point".into(), "rally.wav".into());
            files.insert("age_advance".into(), "age.wav".into());
            let mut globals = HashMap::new();
            globals.insert("FOLLOW_ACK".into(), "follow_ack".into());
            globals.insert("RALLY_POINT".into(), "rally_point".into());
            globals.insert("AGE_ADVANCE_PLAYER".into(), "age_advance".into());
            SoundBank {
                install: self.wav_dir.clone(),
                files,
                globals,
                music_tracks: Vec::new(),
                win_track: None,
                lose_track: None,
                cache: HashMap::new(),
            }
        }

        fn wait_lines(&self, count: usize, timeout: Duration) -> Vec<String> {
            let deadline = Instant::now() + timeout;
            loop {
                let lines: Vec<String> = std::fs::read_to_string(&self.log)
                    .unwrap_or_default()
                    .lines()
                    .map(str::to_string)
                    .collect();
                if lines.len() >= count || Instant::now() >= deadline {
                    return lines;
                }
                std::thread::sleep(Duration::from_millis(15));
            }
        }
    }

    impl Drop for RecordingPlayerFixture {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.dir);
        }
    }

    /// **P20** (`docs/PLAY.md`): an order issued in the window is heard through
    /// the audio engine's player sink, and reaching a new age plays
    /// `AGE_ADVANCE_PLAYER` once per age advance (and never spuriously on the
    /// initial frame).
    #[test]
    fn an_order_is_heard_and_an_age_reached() {
        let fix = RecordingPlayerFixture::new("p20");

        // 1. Order heard: prefer the real headless window driver and install
        //    sound bank; fall back to a synthetic bank when RON_INSTALL is absent.
        if let Some(mut d) = crate::driven::Driver::game() {
            let bank = SoundBank::load(&d.app.args.install);
            let want_order = bank
                .resolve_key("FOLLOW_ACK")
                .expect("install has FOLLOW_ACK");
            let want_rally = bank
                .resolve_key("RALLY_POINT")
                .expect("install has RALLY_POINT");
            d.app.audio = AudioEngine::with_bank_and_bin(bank, fix.player.clone());
            assert!(d.app.audio.is_some(), "audio engine opened");

            // Select a player-0 unit and right-click open ground to mint MoveTo.
            let scene = d.app.world.runner.scene(Some(0));
            let unit = scene
                .units
                .iter()
                .find(|u| u.owner == 0 && u.health > 0)
                .map(|u| u.id)
                .expect("slot 0 has a live unit");
            d.app.input.selection = vec![unit];
            d.app.input.building = false;
            d.click(crate::MouseButton::Right, 960, 540);
            let lines = fix.wait_lines(1, Duration::from_secs(3));
            assert!(
                lines
                    .iter()
                    .any(|l| l.ends_with(&want_order.to_string_lossy().to_string())),
                "MoveTo order did not invoke player with {} (got {lines:?})",
                want_order.display()
            );

            // Select player-0 city and right-click open ground to mint GatherPoint.
            let city = scene
                .buildings
                .iter()
                .find(|b| b.owner == 0)
                .map(|b| b.id)
                .expect("slot 0 has a city");
            d.app.input.selection = vec![city];
            d.app.input.building = true;
            let before = lines.len();
            d.click(crate::MouseButton::Right, 960, 540);
            let lines = fix.wait_lines(before + 1, Duration::from_secs(3));
            assert!(
                lines[before..]
                    .iter()
                    .any(|l| l.ends_with(&want_rally.to_string_lossy().to_string())),
                "GatherPoint order did not invoke player with {} (got {lines:?})",
                want_rally.display()
            );
        } else {
            let bank = fix.synthetic_bank();
            let want_order = bank.resolve_key("FOLLOW_ACK").expect("FOLLOW_ACK");
            let mut engine = AudioEngine::with_bank_and_bin(bank, fix.player.clone())
                .expect("open synthetic audio engine");
            engine.on_order(&(
                10,
                0,
                vec![Command::MoveTo {
                    to_x: 100,
                    to_y: 200,
                    set_angle: 0,
                    angle: 0,
                    orders: 0,
                    queued: 0,
                    form: 0,
                    width: 0,
                    disembark: 0,
                }],
            ));
            let lines = fix.wait_lines(1, Duration::from_secs(3));
            assert!(
                lines
                    .iter()
                    .any(|l| l.ends_with(&want_order.to_string_lossy().to_string())),
                "MoveTo order did not invoke player with {} (got {lines:?})",
                want_order.display()
            );
        }

        // 2. Age reached heard via `AudioEngine::poll`.
        let age_fix = RecordingPlayerFixture::new("p20-age");
        let root = std::env::var_os("RON_INSTALL")
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from("../../game"));
        let age_bank = if root.join("Data/soundfiles.xml").is_file() {
            SoundBank::load(&root)
        } else {
            age_fix.synthetic_bank()
        };
        let want_age = age_bank
            .resolve_key("AGE_ADVANCE_PLAYER")
            .expect("AGE_ADVANCE_PLAYER resolves");
        let mut engine = AudioEngine::with_bank_and_bin(age_bank, age_fix.player.clone())
            .expect("open age audio engine");
        let mut sim = sim::Sim::new(sim::Tuning::RON, sim::World::new(8, 8), 2);

        // Initial poll and repeat at the same age must stay silent.
        engine.poll(&sim, 0, false);
        engine.poll(&sim, 0, false);
        std::thread::sleep(Duration::from_millis(80));
        assert!(
            age_fix.wait_lines(1, Duration::from_millis(20)).is_empty(),
            "spurious age-advance sound before any age transition"
        );

        // Advancing from age 0 -> 1 plays AGE_ADVANCE_PLAYER once.
        sim.tech[0].ages = 1;
        engine.poll(&sim, 0, false);
        let lines = age_fix.wait_lines(1, Duration::from_secs(3));
        assert_eq!(lines.len(), 1, "expected 1 age sound, got {lines:?}");
        assert!(
            lines[0].ends_with(&want_age.to_string_lossy().to_string()),
            "age advance did not play {} (got {:?})",
            want_age.display(),
            lines[0]
        );

        // Same age again stays silent; advancing 1 -> 2 plays it a second time.
        engine.poll(&sim, 0, false);
        sim.tech[0].ages = 2;
        engine.poll(&sim, 0, false);
        let lines = age_fix.wait_lines(2, Duration::from_secs(3));
        assert_eq!(
            lines.len(),
            2,
            "expected 2 age sounds across two advances, got {lines:?}"
        );
        assert!(
            lines[1].ends_with(&want_age.to_string_lossy().to_string()),
            "second age advance did not play {} (got {:?})",
            want_age.display(),
            lines[1]
        );
    }
}
