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
use std::path::{Path, PathBuf};
use std::process::{Child, Command as ProcessCommand, Stdio};
use std::sync::Arc;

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

/// 100%-safe playback backend using macOS `/usr/bin/afplay`.
struct AfplaySink {
    bin: PathBuf,
    sfx: Vec<Child>,
    music: Option<Child>,
    muted: bool,
}

impl AfplaySink {
    fn open() -> Option<Self> {
        let bin = PathBuf::from("/usr/bin/afplay");
        bin.is_file().then(|| Self {
            bin,
            sfx: Vec::with_capacity(MAX_AFPLAY_VOICES),
            music: None,
            muted: false,
        })
    }

    fn spawn(&self, path: &Path, volume: &str) -> Option<Child> {
        ProcessCommand::new(&self.bin)
            .arg("-v")
            .arg(volume)
            .arg(path)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .ok()
    }

    fn reap(&mut self) {
        self.sfx
            .retain_mut(|child| matches!(child.try_wait(), Ok(None)));
        if let Some(child) = &mut self.music
            && !matches!(child.try_wait(), Ok(None))
        {
            self.music = None;
        }
    }

    fn stop_all(&mut self) {
        for mut child in self.sfx.drain(..) {
            let _ = child.kill();
            let _ = child.wait();
        }
        if let Some(mut child) = self.music.take() {
            let _ = child.kill();
            let _ = child.wait();
        }
    }

    fn play_sfx(&mut self, path: &Path) {
        if self.muted {
            return;
        }
        self.reap();
        if self.sfx.len() >= MAX_AFPLAY_VOICES {
            let mut oldest = self.sfx.remove(0);
            let _ = oldest.kill();
            let _ = oldest.wait();
        }
        if let Some(child) = self.spawn(path, "0.75") {
            self.sfx.push(child);
        }
    }

    fn set_music(&mut self, path: &Path) {
        if let Some(mut prev) = self.music.take() {
            let _ = prev.kill();
            let _ = prev.wait();
        }
        if self.muted {
            return;
        }
        self.music = self.spawn(path, "0.35");
    }

    fn music_finished(&mut self) -> bool {
        self.reap();
        self.music.is_none()
    }

    fn toggle_mute(&mut self) -> bool {
        self.muted = !self.muted;
        if self.muted {
            self.stop_all();
        }
        self.muted
    }
}

impl Drop for AfplaySink {
    fn drop(&mut self) {
        self.stop_all();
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
}
