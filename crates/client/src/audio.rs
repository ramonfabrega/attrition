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

/// Pinned table lister counts for `docs/PLAY.md` row P24 against the shipped
/// Rise of Nations install (`docs/FORMATS.md`, "The sound tables").
#[cfg_attr(not(test), allow(dead_code))]
pub const SOUND_ORDER_VOICES: (usize, usize) = (284, 284);
#[cfg_attr(not(test), allow(dead_code))]
pub const SOUND_COMBAT_VOICES: (usize, usize) = (292, 292);
#[cfg_attr(not(test), allow(dead_code))]
pub const SOUND_BUILDING_VOICES: (usize, usize) = (57, 57);
#[cfg_attr(not(test), allow(dead_code))]
pub const SOUND_FILE_REFS: (usize, usize) = (8277, 8277);

/// The 23 `SoundTypeCat` categories matched by `SoundType::lookup_cat_index@0097fef0`
/// (`sound_type_cat_names`, `_dynamic_initializer_for__sound_type_cat_names__@00412bb0`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SoundTypeCat {
    Created,
    Select,
    MoveAck,
    AttackAck,
    PatrolAck,
    GarrisonAck,
    BuildAck,
    RepairAck,
    CastAck,
    FormAck,
    TransferAck,
    Attack,
    DoDamageUnit,
    DoDamageSiege,
    DoDamageBuilding,
    DoDamageCity,
    DoMissLand,
    DoMissOcean,
    Death,
    BuildOrRepair,
    ChopWood,
    MineOre,
    CarrierLanding,
}

impl SoundTypeCat {
    fn from_tag(tag: &str) -> Option<Self> {
        match tag.to_ascii_uppercase().as_str() {
            "CREATED" => Some(Self::Created),
            "SELECT" => Some(Self::Select),
            "MOVE_ACK" => Some(Self::MoveAck),
            "ATTACK_ACK" => Some(Self::AttackAck),
            "PATROL_ACK" => Some(Self::PatrolAck),
            "GARRISON_ACK" => Some(Self::GarrisonAck),
            "BUILD_ACK" => Some(Self::BuildAck),
            "REPAIR_ACK" => Some(Self::RepairAck),
            "CAST_ACK" => Some(Self::CastAck),
            "FORM_ACK" => Some(Self::FormAck),
            "TRANSFER_ACK" => Some(Self::TransferAck),
            "ATTACK" => Some(Self::Attack),
            "DO_DAMAGE_UNIT" => Some(Self::DoDamageUnit),
            "DO_DAMAGE_SIEGE" => Some(Self::DoDamageSiege),
            "DO_DAMAGE_BUILDING" => Some(Self::DoDamageBuilding),
            "DO_DAMAGE_CITY" => Some(Self::DoDamageCity),
            "DO_MISS_LAND" => Some(Self::DoMissLand),
            "DO_MISS_OCEAN" => Some(Self::DoMissOcean),
            "DEATH" => Some(Self::Death),
            "BUILD_OR_REPAIR" => Some(Self::BuildOrRepair),
            "CHOP_WOOD" => Some(Self::ChopWood),
            "MINE_ORE" => Some(Self::MineOre),
            "CARRIER_LANDING" => Some(Self::CarrierLanding),
            _ => None,
        }
    }
}

/// Remove `<!-- ... -->` XML comments so commented legacy blocks (such as the
/// nine `DEF_*` blocks in `soundtypes.xml` and the second `<TRACKS>` in
/// `sound.xml`) are ignored.
fn strip_xml_comments(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(start) = rest.find("<!--") {
        out.push_str(&rest[..start]);
        let after = &rest[start + 4..];
        let Some(end) = after.find("-->") else {
            return out;
        };
        rest = &after[end + 3..];
    }
    out.push_str(rest);
    out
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

/// Extract each record's `<GRAPH>` column in file order (`unitrules.xml`
/// `<UNIT>` or `buildingrules.xml` `<BUILDING>`), matching `UnitType::init`
/// (`0061ab50`) and `BuildType::init` (`00632340`) field `+0x9c`.
fn parse_rules_graphs(text: &str, record_tag: &str) -> Vec<String> {
    let clean = strip_xml_comments(text);
    let open = format!("<{record_tag}>");
    let close = format!("</{record_tag}>");
    let mut out = Vec::new();
    for chunk in clean.split(&open).skip(1) {
        let body = chunk.split(&close).next().unwrap_or(chunk);
        let graph = xml_elem(body, "GRAPH").unwrap_or("").trim();
        out.push(graph.to_ascii_uppercase());
    }
    out
}

/// Per-`<GRAPH>` map from `SoundTypeCat` to lowercase `SOUNDFILE` tags.
type SoundTypeMap = HashMap<String, HashMap<SoundTypeCat, Vec<String>>>;

/// Parse `Data/soundtypes.xml` top-level type entries (first match wins, as in
/// `XMLNode::get_element` called by `SoundType::init_sound_type@00980040`) and
/// collect every `<FILE file="..."/>` tag referenced anywhere in the file.
fn parse_soundtypes(text: &str) -> (SoundTypeMap, Vec<String>) {
    let clean = strip_xml_comments(text);
    let mut types: SoundTypeMap = HashMap::new();
    let mut all_refs: Vec<String> = Vec::new();
    let mut depth: usize = 0;
    let mut cur_type: Option<(String, bool)> = None;
    let mut cur_cat: Option<SoundTypeCat> = None;

    let bytes = clean.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        let Some(rel_lt) = clean[i..].find('<') else {
            break;
        };
        let lt = i + rel_lt;
        let Some(rel_gt) = clean[lt + 1..].find('>') else {
            break;
        };
        let gt = lt + 1 + rel_gt;
        i = gt + 1;

        let inner = clean[lt + 1..gt].trim();
        if inner.is_empty() || inner.starts_with('?') || inner.starts_with('!') {
            continue;
        }
        if inner.starts_with('/') {
            depth = depth.saturating_sub(1);
            if depth < 3 {
                cur_cat = None;
            }
            if depth < 2 {
                cur_type = None;
            }
            continue;
        }
        let self_closing = inner.ends_with('/');
        let tag_name = inner
            .trim_end_matches('/')
            .split_whitespace()
            .next()
            .unwrap_or("");
        if tag_name.is_empty() {
            continue;
        }

        if self_closing {
            if tag_name.eq_ignore_ascii_case("FILE")
                && let Some(file_tag) = xml_attr(inner, "file")
            {
                let lower = file_tag.trim().to_ascii_lowercase();
                if !lower.is_empty() {
                    all_refs.push(lower.clone());
                    if depth == 3
                        && let (Some((ty_key, true)), Some(cat)) = (&cur_type, cur_cat)
                        && let Some(entry) = types.get_mut(ty_key)
                    {
                        entry.entry(cat).or_default().push(lower);
                    }
                }
            }
            continue;
        }

        depth += 1;
        match depth {
            2 => {
                let key = tag_name.to_ascii_uppercase();
                let is_first = !types.contains_key(&key);
                if is_first {
                    types.insert(key.clone(), HashMap::new());
                }
                cur_type = Some((key, is_first));
                cur_cat = None;
            }
            3 => {
                cur_cat = SoundTypeCat::from_tag(tag_name);
            }
            _ => {}
        }
    }
    (types, all_refs)
}

/// Convert a Windows-style install-relative path (`.\sounds\foo.wav`) to a
/// real path under `install`, falling back to case-insensitive directory
/// matching and — as in `SoundFileLookup::init@0097eb60` (`String::get_file`
/// under `CAT_SOUNDS`) — looking up bare filenames under `sounds/`.
fn resolve_sound_path(install: &Path, raw: &str) -> Option<PathBuf> {
    let clean = raw
        .trim()
        .trim_start_matches(".\\")
        .trim_start_matches("./")
        .replace('\\', "/");
    if clean.is_empty() {
        return None;
    }
    let resolve_rel = |rel: &str| -> Option<PathBuf> {
        let direct = install.join(rel);
        if direct.is_file() {
            return Some(direct);
        }
        let mut cur = install.to_path_buf();
        for part in rel.split('/') {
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
    };
    if let Some(found) = resolve_rel(&clean) {
        return Some(found);
    }
    // `SoundFileLookup::init@0097eb60` strips to basename and looks under `sounds/`.
    let base = clean.rsplit('/').next().unwrap_or(&clean);
    resolve_rel(&format!("sounds/{base}"))
}

/// Sound-bank manifest parsed from the user's Rise of Nations install.
#[derive(Clone, Debug, Default)]
pub struct SoundBank {
    install: PathBuf,
    /// Lowercase `SOUNDFILE` tag -> raw install-relative path (first entry wins).
    files: HashMap<String, String>,
    /// Uppercase `GLOBAL` key -> lowercase `SOUNDFILE` tag.
    globals: HashMap<String, String>,
    /// Uppercase `<GRAPH>` tag -> per-category lowercase `SOUNDFILE` tags from
    /// `Data/soundtypes.xml` (`Types::load_sound_tables@00668b90`).
    sound_types: SoundTypeMap,
    /// Unit record index (`Unit.ty`) -> uppercase `<GRAPH>` from `Data/unitrules.xml`.
    unit_graphs: Vec<String>,
    /// Building record index (`Building.ty`) -> uppercase `<GRAPH>` from `Data/buildingrules.xml`.
    build_graphs: Vec<String>,
    /// Every `<FILE file="..."/>` tag encountered in `Data/soundtypes.xml` (for table lister).
    #[cfg_attr(not(test), allow(dead_code))]
    soundtype_file_refs: Vec<String>,
    /// Full soundtrack playlist (`<TRACKS><FULLINTROS>`).
    pub music_tracks: Vec<String>,
    pub win_track: Option<String>,
    pub lose_track: Option<String>,
    #[cfg_attr(not(test), allow(dead_code))]
    cache: HashMap<String, Arc<SoundClip>>,
}

impl SoundBank {
    /// Parse `Data/soundfiles.xml`, `Data/soundglobals.xml`, `Data/sound.xml`,
    /// `Data/soundtypes.xml`, `Data/unitrules.xml`, and `Data/buildingrules.xml`
    /// under `install`. Missing files degrade cleanly to an empty bank.
    pub fn load(install: &Path) -> Self {
        let mut bank = Self {
            install: install.to_path_buf(),
            ..Default::default()
        };
        if let Ok(raw) = std::fs::read_to_string(install.join("Data/soundfiles.xml")) {
            let text = strip_xml_comments(&raw);
            for line in text.lines() {
                if line.contains("<SOUNDFILE")
                    && let (Some(tag), Some(file)) = (xml_attr(line, "tag"), xml_attr(line, "file"))
                {
                    // `SoundFileLookup::find_index@0097e9f0` scans in order; first match wins.
                    bank.files
                        .entry(tag.trim().to_ascii_lowercase())
                        .or_insert_with(|| file.trim().to_string());
                }
            }
        }
        if let Ok(raw) = std::fs::read_to_string(install.join("Data/soundglobals.xml")) {
            let text = strip_xml_comments(&raw);
            for chunk in text.split("<GLOBAL>").skip(1) {
                if let (Some(key), Some(sound)) = (xml_elem(chunk, "KEY"), xml_elem(chunk, "SOUND"))
                {
                    bank.globals
                        .entry(key.to_ascii_uppercase())
                        .or_insert_with(|| sound.to_ascii_lowercase());
                }
            }
        }
        if let Ok(raw) = std::fs::read_to_string(install.join("Data/sound.xml")) {
            let text = strip_xml_comments(&raw);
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
        if let Ok(raw) = std::fs::read_to_string(install.join("Data/soundtypes.xml")) {
            let (types, refs) = parse_soundtypes(&raw);
            bank.sound_types = types;
            bank.soundtype_file_refs = refs;
        }
        if let Ok(raw) = std::fs::read_to_string(install.join("Data/unitrules.xml")) {
            bank.unit_graphs = parse_rules_graphs(&raw, "UNIT");
        }
        if let Ok(raw) = std::fs::read_to_string(install.join("Data/buildingrules.xml")) {
            bank.build_graphs = parse_rules_graphs(&raw, "BUILDING");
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

    /// Resolve a direct lowercase `SOUNDFILE` tag to its `.wav` path on disk.
    pub fn resolve_tag(&self, tag: &str) -> Option<PathBuf> {
        let rel = self.files.get(&tag.to_ascii_lowercase())?;
        resolve_sound_path(&self.install, rel)
    }

    /// `SOUNDFILE` tags registered for `unit_ty` (`Unit.ty`) under `cat` in
    /// `Data/soundtypes.xml`.
    pub fn unit_sound_tags(&self, unit_ty: usize, cat: SoundTypeCat) -> &[String] {
        let Some(graph) = self.unit_graphs.get(unit_ty) else {
            return &[];
        };
        self.type_sound_tags(graph, cat)
    }

    /// `SOUNDFILE` tags registered for `build_ty` (`Building.ty`) under `cat`
    /// in `Data/soundtypes.xml`.
    pub fn build_sound_tags(&self, build_ty: usize, cat: SoundTypeCat) -> &[String] {
        let Some(graph) = self.build_graphs.get(build_ty) else {
            return &[];
        };
        self.type_sound_tags(graph, cat)
    }

    /// `SOUNDFILE` tags registered for `<GRAPH>` name under `cat`.
    pub fn type_sound_tags(&self, graph: &str, cat: SoundTypeCat) -> &[String] {
        self.sound_types
            .get(&graph.to_ascii_uppercase())
            .and_then(|cats| cats.get(&cat))
            .map(Vec::as_slice)
            .unwrap_or(&[])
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

/// Independent PRNG for picking among multi-line voice/combat entries in
/// `SoundType::play@009805b0` (mirrors `SoundType::random`, completely isolated
/// from `sim::Sim::rng`).
struct VoiceRng(u64);

impl VoiceRng {
    const fn new() -> Self {
        Self(0x534f_554e_4454_5950)
    }

    fn next_usize(&mut self, len: usize) -> usize {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        (x as usize) % len
    }

    fn pick<'a>(&mut self, tags: &'a [String]) -> Option<&'a str> {
        if tags.is_empty() {
            return None;
        }
        let idx = self.next_usize(tags.len());
        Some(tags[idx].as_str())
    }
}

/// Map a unit order command to its `SoundTypeCat` voice acknowledgment
/// (`Console::execute_at_cursor@007c6630`, `Options::picked_spot@00721c40`,
/// `Options::exec@007188c0`, `Console::on_right_up@007cd3c0`).
fn voice_cat_for_order(order: &Order) -> Option<SoundTypeCat> {
    for cmd in &order.2 {
        match cmd {
            Command::MoveTo { .. }
            | Command::MoveNear { .. }
            | Command::Follow { .. }
            | Command::Gather { .. }
            | Command::CityGather { .. } => return Some(SoundTypeCat::MoveAck),
            Command::Attack { .. }
            | Command::SiegeAttack { .. }
            | Command::AttackGround { .. }
            | Command::Guard { .. } => return Some(SoundTypeCat::AttackAck),
            Command::Patrol { .. } => return Some(SoundTypeCat::PatrolAck),
            Command::Garrison { .. } => return Some(SoundTypeCat::GarrisonAck),
            Command::Build { .. } => return Some(SoundTypeCat::BuildAck),
            Command::Repair { .. } => return Some(SoundTypeCat::RepairAck),
            _ => {}
        }
    }
    None
}

/// The object a group order speaks through:
/// `GroupData::play_sound@0070d060`. A building group answers in
/// `list[0]`'s voice; any other in its leader's,
/// `GroupData::find_leader@0070ccb0`, which is
/// [`sim::Sim::group_find_leader`] (`docs/GROUPS.md` §4.4). A member
/// passes on `is_active`, `is_captain` and, on the first pass alone,
/// `is_on_map`; the lowest `FormData::type_cat@0072dfc0` leads, first on a
/// tie (`docs/PLAY.md` P28). Either way the speaker's `flags & 1` is asked
/// again before it plays. Each object number is `objects[who][o]`, the
/// newest object given it, alive or not, as `Sim::object_holding` reads it
/// between ticks: the walk, not the lookup, decides who is active. Run
/// against the original on run1164's packet (`docs/CLIENT_INPUT.md` §89).
///
/// The group's `buildings` byte is not in the order: ours takes a group
/// whose first object number is a building's (`[2000, 3000)`) as a
/// building group (§89.4).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Speaker {
    Unit(usize),
    Building(usize),
}

fn group_speaker(sim: &sim::Sim, who: i8, objects: &[i16]) -> Option<Speaker> {
    let owner = u8::try_from(who).ok()?;
    let &first = objects.first()?;
    if (2000..3000).contains(&first) {
        let b = sim
            .buildings
            .iter()
            .rposition(|b| b.owner == owner && b.index == first)?;
        return sim.buildings[b].alive.then_some(Speaker::Building(b));
    }
    let mut group = sim::groups::group::Group::stack(owner);
    group.list = objects
        .iter()
        .filter_map(|&o| {
            sim.units
                .iter()
                .rposition(|u| u.owner == owner && u.index == o)
        })
        .collect();
    let leader = sim.group_find_leader(&group)?;
    sim.units[leader].open().then_some(Speaker::Unit(leader))
}

/// `UnitTypeData::unit_flags` bit `0x40000` (siege), checked by
/// `Object::do_damage@0064a480:217` to choose `S_DO_DAMAGE_SIEGE` over
/// `S_DO_DAMAGE_UNIT`.
const UFLAG_SIEGE: u32 = 0x40000;

/// Camera geometry passed to [`AudioEngine::poll_in`] for
/// `SoundRef::localize_sound@0097f7e0` window culling.
#[derive(Clone, Copy, Debug)]
pub struct AudioListener {
    pub loc_x: f32,
    pub loc_y: f32,
    pub zoom_distance: f32,
    pub fixed_zoom_nearest: f32,
    pub scaled_screen_xs: i32,
}

impl AudioListener {
    /// Build a listener from the active camera, `Camera::fixed_zooms[6]`, and
    /// the current window size (falling back to [`crate::pinned_screen`]'s
    /// `scaled_xs` when headless).
    pub fn from_camera(
        camera: &render::Camera,
        fixed_zoom_nearest: f32,
        size: Option<(i32, i32)>,
    ) -> Self {
        Self {
            loc_x: camera.loc_x,
            loc_y: camera.loc_y,
            zoom_distance: camera.zoom_distance,
            fixed_zoom_nearest,
            scaled_screen_xs: size.map_or_else(|| crate::pinned_screen().scaled_xs, |s| s.0),
        }
    }

    /// Half-extents `(half_x, half_y)` of the camera-relative isometric window
    /// in `SoundRef::localize_sound@0097f7e0` (in rotated world units).
    ///
    /// At `scaled_screen_xs = 1920`, `zoom_distance = 20858.805`
    /// (`fixed_zooms[5]`), and `fixed_zooms[6] = 13905.87`, this gives
    /// `base = 23_040`, `half_x = 7_680`, and `half_y = 13_824`.
    pub fn half_extents(&self) -> Option<(i64, i64)> {
        // `___real_3c000000` = 1/128; `0xc00` = 3072.
        let screen_bins = (self.scaled_screen_xs as f32 * (1.0_f32 / 128.0_f32)) as i64;
        let zoom = self.zoom_distance as i64;
        let fixed_6 = self.fixed_zoom_nearest as i64;
        let denom = fixed_6.checked_mul(3)?;
        if screen_bins <= 0 || zoom <= 0 || denom <= 0 {
            return None;
        }
        let base = (screen_bins * zoom * 0x0c00) / denom;
        let half_x = base / 3;
        let half_y = (((base * 3) / 4) * 4) / 5;
        (half_x > 0 && half_y > 0).then_some((half_x, half_y))
    }

    /// Whether world position `pos` falls within `SoundRef::localize_sound@0097f7e0`'s
    /// camera window (`pan ∈ [-256, 256]` and `rot_y ∈ [-half_y, half_y]`).
    pub fn contains(&self, pos: sim::Pos) -> bool {
        let Some((half_x, half_y)) = self.half_extents() else {
            return false;
        };
        let dx = i64::from(pos.x) - (self.loc_x as i64);
        let dy = i64::from(pos.y) - (self.loc_y as i64);
        // `0x1bbd / 10000` = 7101 / 10000 ≈ sqrt(2)/2 (45° isometric rotation).
        let rot_x = ((dx - dy) * 7101) / 10_000;
        let rot_y = ((dx + dy) * 7101) / 10_000;
        let pan = (rot_x * 0x100) / half_x;
        (-0x100..=0x100).contains(&pan) && (-half_y..=half_y).contains(&rot_y)
    }
}

/// `SubObjectData::play_sound` vslot `+0x48` (`UnitData::is_seen@00607a60` /
/// `BuildData::is_seen@0062e1a0`) for the console's player (`param_2 == 0`).
fn combat_obj_seen(sim: &sim::Sim, obj: sim::combat::Obj, player: sim::Player) -> bool {
    if !sim.world.has_fog() || player >= 8 {
        return true;
    }
    match obj {
        sim::combat::Obj::Building(b) => {
            sim.buildings.get(b).is_some() && sim.build_is_seen(b, player)
        }
        sim::combat::Obj::Unit(u) => {
            let Some(un) = sim.units.get(u) else {
                return false;
            };
            if sim.unit_stealth_hides(u, player) {
                return false;
            }
            if un.owner == player || sim.world_sees(un.pos, player) {
                return true;
            }
            (un.visible & ((1u32 << (player & 31)) as u8)) != 0
        }
    }
}

/// Gate a localized combat sound on `is_seen` for `player` and, when a camera
/// listener is supplied, `SoundRef::localize_sound@0097f7e0`'s camera window.
fn combat_obj_audible(
    sim: &sim::Sim,
    obj: sim::combat::Obj,
    player: sim::Player,
    listener: Option<AudioListener>,
) -> bool {
    if !combat_obj_seen(sim, obj, player) {
        return false;
    }
    if let Some(listener) = listener {
        let pos = match obj {
            sim::combat::Obj::Unit(u) => sim.units.get(u).map(|un| un.pos),
            sim::combat::Obj::Building(b) => sim.buildings.get(b).map(|bd| bd.pos),
        };
        let Some(pos) = pos else {
            return false;
        };
        if !listener.contains(pos) {
            return false;
        }
    }
    true
}

/// High-level live audio engine owned by the windowed client.
pub struct AudioEngine {
    bank: SoundBank,
    sink: AfplaySink,
    voice_rng: VoiceRng,
    last_group: Option<(i8, Vec<i16>)>,
    last_hits_len: Option<usize>,
    last_death_frame: Option<i64>,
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
            voice_rng: VoiceRng::new(),
            last_group: None,
            last_hits_len: None,
            last_death_frame: None,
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
            voice_rng: VoiceRng::new(),
            last_group: None,
            last_hits_len: None,
            last_death_frame: None,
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

    fn play_tag(&mut self, tag: &str) -> bool {
        if let Some(path) = self.bank.resolve_tag(tag) {
            self.sink.play_sfx(&path);
            true
        } else {
            false
        }
    }

    fn play_tags(&mut self, tags: &[String]) -> bool {
        let Some(tag) = self.voice_rng.pick(tags).map(str::to_string) else {
            return false;
        };
        self.play_tag(&tag)
    }

    #[cfg_attr(not(test), allow(dead_code))]
    pub fn on_order(&mut self, order: &Order) {
        if let Some(key) = key_for_order(order) {
            self.play_key(key);
        }
    }

    /// Answer a freshly issued gameplay order with the speaking unit's own
    /// voice from `Data/soundtypes.xml` (`GroupData::play_sound@0070d060` +
    /// `GroupData::find_leader@0070ccb0`), falling back to the global order
    /// acknowledgment key when the order targets a building, UI command, or a
    /// unit type with no voice entry.
    pub fn on_order_in(&mut self, order: &Order, sim: &sim::Sim) {
        let mut active_group: Option<(i8, Vec<i16>)> = None;
        for cmd in &order.2 {
            if let Command::Group { who, objects } = cmd {
                if !objects.is_empty() {
                    let g = (*who, objects.clone());
                    self.last_group = Some(g.clone());
                    active_group = Some(g);
                } else if let Some((prev_who, prev_objs)) = &self.last_group
                    && *prev_who == *who
                {
                    active_group = Some((*prev_who, prev_objs.clone()));
                }
            }
        }
        if let Some(cat) = voice_cat_for_order(order)
            && let Some((who, objects)) = active_group
            && let Some(speaker) = group_speaker(sim, who, &objects)
        {
            let tags_of = |cat| match speaker {
                Speaker::Unit(u) => sim.units[u]
                    .ty
                    .map_or(&[][..], |ty| self.bank.unit_sound_tags(ty, cat)),
                Speaker::Building(b) => sim.buildings[b]
                    .ty
                    .map_or(&[][..], |ty| self.bank.build_sound_tags(ty, cat)),
            };
            let tags: Vec<String> = {
                let primary = tags_of(cat);
                if !primary.is_empty() {
                    primary.to_vec()
                } else if cat != SoundTypeCat::MoveAck {
                    tags_of(SoundTypeCat::MoveAck).to_vec()
                } else {
                    Vec::new()
                }
            };
            if self.play_tags(&tags) {
                return;
            }
        }
        if let Some(key) = key_for_order(order) {
            self.play_key(key);
        }
    }

    /// Toggle mute and return the new mute state.
    pub fn toggle_mute(&mut self) -> bool {
        self.sink.toggle_mute()
    }

    fn combat_tags_for_obj(
        &self,
        sim: &sim::Sim,
        obj: sim::combat::Obj,
        cat: SoundTypeCat,
    ) -> Vec<String> {
        match obj {
            sim::combat::Obj::Unit(idx) => sim
                .units
                .get(idx)
                .and_then(|u| u.ty)
                .map(|ty| self.bank.unit_sound_tags(ty, cat).to_vec())
                .unwrap_or_default(),
            sim::combat::Obj::Building(idx) => sim
                .buildings
                .get(idx)
                .and_then(|b| b.ty)
                .map(|ty| self.bank.build_sound_tags(ty, cat).to_vec())
                .unwrap_or_default(),
        }
    }

    fn poll_combat(
        &mut self,
        sim: &sim::Sim,
        player: sim::Player,
        listener: Option<AudioListener>,
    ) {
        let hits_len = sim.combat.hits.len();
        let prev_hits = match self.last_hits_len {
            Some(prev) if prev <= hits_len => prev,
            Some(_) => 0,
            None => {
                self.last_hits_len = Some(hits_len);
                let max_death = sim
                    .combat
                    .deaths
                    .iter()
                    .map(|d| d.first_frame)
                    .max()
                    .unwrap_or(-1);
                self.last_death_frame = Some(max_death);
                return;
            }
        };
        self.last_hits_len = Some(hits_len);

        let mut attack_played = false;
        let mut death_played = false;

        for hit in &sim.combat.hits[prev_hits..hits_len] {
            if !attack_played && combat_obj_audible(sim, hit.attacker, player, listener) {
                // Target category per `Object::do_damage@0064a480:200-227`.
                let dmg_cat = match hit.target {
                    sim::combat::Obj::Unit(idx) => {
                        let is_siege = sim
                            .units
                            .get(idx)
                            .and_then(|u| u.ty)
                            .and_then(|ty| sim.tables.unit_types.get(ty))
                            .is_some_and(|ut| (ut.cols.unit_flags & UFLAG_SIEGE) != 0);
                        if is_siege {
                            SoundTypeCat::DoDamageSiege
                        } else {
                            SoundTypeCat::DoDamageUnit
                        }
                    }
                    sim::combat::Obj::Building(idx) => {
                        let is_city = sim.buildings.get(idx).is_some_and(|b| b.city.is_some());
                        if is_city {
                            SoundTypeCat::DoDamageCity
                        } else {
                            SoundTypeCat::DoDamageBuilding
                        }
                    }
                };
                let mut tags = self.combat_tags_for_obj(sim, hit.attacker, dmg_cat);
                if tags.is_empty() {
                    tags = self.combat_tags_for_obj(sim, hit.attacker, SoundTypeCat::Attack);
                }
                if self.play_tags(&tags) {
                    attack_played = true;
                }
            }
            if !death_played && hit.killed && combat_obj_audible(sim, hit.target, player, listener)
            {
                let tags = self.combat_tags_for_obj(sim, hit.target, SoundTypeCat::Death);
                if self.play_tags(&tags) {
                    death_played = true;
                }
            }
            if attack_played && death_played {
                break;
            }
        }

        let prev_death_frame = self.last_death_frame.unwrap_or(-1);
        let mut max_death_frame = prev_death_frame;
        for d in &sim.combat.deaths {
            if d.first_frame > max_death_frame {
                max_death_frame = d.first_frame;
            }
            if !death_played
                && d.first_frame > prev_death_frame
                && let Ok(owner) = u8::try_from(d.who)
                && let Ok(o) = i16::try_from(d.o)
                && let Some(idx) = sim
                    .units
                    .iter()
                    .position(|u| u.owner == owner && u.index == o)
                && combat_obj_audible(sim, sim::combat::Obj::Unit(idx), player, listener)
                && let Some(ty) = sim.units[idx].ty
            {
                let tags = self.bank.unit_sound_tags(ty, SoundTypeCat::Death).to_vec();
                if self.play_tags(&tags) {
                    death_played = true;
                }
            }
        }
        self.last_death_frame = Some(max_death_frame);
    }

    fn poll_with_listener(
        &mut self,
        sim: &sim::Sim,
        player: sim::Player,
        playing: bool,
        listener: Option<AudioListener>,
    ) {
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
        self.poll_combat(sim, player, listener);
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

    /// Poll gameplay state transitions (combat hits/deaths, age advance,
    /// victory/defeat, next music track) once per rendered frame without a
    /// camera window (used by unit tests).
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn poll(&mut self, sim: &sim::Sim, player: sim::Player, playing: bool) {
        self.poll_with_listener(sim, player, playing, None);
    }

    /// Poll gameplay state transitions with the active camera window for
    /// `SoundRef::localize_sound@0097f7e0` combat sound culling.
    pub fn poll_in(
        &mut self,
        sim: &sim::Sim,
        player: sim::Player,
        playing: bool,
        listener: AudioListener,
    ) {
        self.poll_with_listener(sim, player, playing, Some(listener));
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
                ..Default::default()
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
            ..Default::default()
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
                ..Default::default()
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

        fn wait_for_suffix(&self, suffix: &str, timeout: Duration) -> Vec<String> {
            let deadline = Instant::now() + timeout;
            loop {
                let lines: Vec<String> = std::fs::read_to_string(&self.log)
                    .unwrap_or_default()
                    .lines()
                    .map(str::to_string)
                    .collect();
                if lines.iter().any(|l| l.ends_with(suffix)) || Instant::now() >= deadline {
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
            let want_rally = bank
                .resolve_key("RALLY_POINT")
                .expect("install has RALLY_POINT");

            // Select a player-0 unit and right-click open ground to mint MoveTo.
            let scene = d.app.world.runner.scene(Some(0));
            let unit = scene
                .units
                .iter()
                .find(|u| u.owner == 0 && u.health > 0)
                .expect("slot 0 has a live unit");
            let want_orders: Vec<String> = unit
                .ty
                .map(|ty| {
                    bank.unit_sound_tags(ty, SoundTypeCat::MoveAck)
                        .iter()
                        .filter_map(|t| bank.resolve_tag(t))
                        .map(|p| p.to_string_lossy().to_string())
                        .collect()
                })
                .filter(|v: &Vec<String>| !v.is_empty())
                .unwrap_or_else(|| {
                    vec![
                        bank.resolve_key("FOLLOW_ACK")
                            .expect("install has FOLLOW_ACK")
                            .to_string_lossy()
                            .to_string(),
                    ]
                });
            d.app.audio = AudioEngine::with_bank_and_bin(bank, fix.player.clone());
            assert!(d.app.audio.is_some(), "audio engine opened");

            d.app.input.selection = vec![unit.id];
            d.app.input.building = false;
            d.click(crate::MouseButton::Right, 960, 540);
            let lines = fix.wait_lines(1, Duration::from_secs(3));
            assert!(
                lines
                    .iter()
                    .any(|l| want_orders.iter().any(|w| l.ends_with(w))),
                "MoveTo order did not invoke player with one of {want_orders:?} (got {lines:?})"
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

    /// **P24** (`docs/PLAY.md`): a unit answers an order in its own voice from
    /// `Data/soundtypes.xml` (`Types::load_sound_tables@00668b90`,
    /// `GroupData::play_sound@0070d060`, `GroupData::find_leader@0070ccb0`),
    /// and a fight is heard (`Object::do_damage@0064a480`,
    /// `Object::fire_ammo@0064c8b0`, `Objects::kill_guy@00659410`).
    #[test]
    fn a_unit_answers_in_its_own_voice_and_a_fight_is_heard() {
        let root = std::env::var_os("RON_INSTALL")
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from("../../game"));
        let has_install = root.join("Data/soundtypes.xml").is_file();

        // 1. Table lister against the shipped install (`docs/FORMATS.md`,
        //    "The sound tables"): every declared voice/combat/building entry
        //    and every `<FILE>` ref resolves to an existing `.wav` on disk.
        if has_install {
            let bank = SoundBank::load(&root);
            assert_eq!(bank.unit_graphs.len(), 364, "unitrules.xml unit count");
            assert_eq!(
                bank.build_graphs.len(),
                129,
                "buildingrules.xml building count"
            );
            assert_eq!(bank.sound_types.len(), 339, "unique top-level soundtypes");

            let order_cats = [
                SoundTypeCat::MoveAck,
                SoundTypeCat::AttackAck,
                SoundTypeCat::PatrolAck,
                SoundTypeCat::GarrisonAck,
                SoundTypeCat::BuildAck,
                SoundTypeCat::RepairAck,
            ];
            let combat_cats = [
                SoundTypeCat::Attack,
                SoundTypeCat::DoDamageUnit,
                SoundTypeCat::DoDamageBuilding,
                SoundTypeCat::DoDamageSiege,
                SoundTypeCat::DoDamageCity,
                SoundTypeCat::Death,
            ];

            let mut order_total = 0usize;
            let mut order_ok = 0usize;
            let mut combat_total = 0usize;
            let mut combat_ok = 0usize;
            for ty in 0..bank.unit_graphs.len() {
                let acks: Vec<&str> = order_cats
                    .iter()
                    .flat_map(|&c| bank.unit_sound_tags(ty, c))
                    .map(String::as_str)
                    .collect();
                if !acks.is_empty() {
                    order_total += 1;
                    if acks.iter().all(|t| bank.resolve_tag(t).is_some()) {
                        order_ok += 1;
                    }
                }
                let fights: Vec<&str> = combat_cats
                    .iter()
                    .flat_map(|&c| bank.unit_sound_tags(ty, c))
                    .map(String::as_str)
                    .collect();
                if !fights.is_empty() {
                    combat_total += 1;
                    if fights.iter().all(|t| bank.resolve_tag(t).is_some()) {
                        combat_ok += 1;
                    }
                }
            }
            assert_eq!(
                (order_ok, order_total),
                SOUND_ORDER_VOICES,
                "unit order voices resolved against soundtypes.xml"
            );
            assert_eq!(
                (combat_ok, combat_total),
                SOUND_COMBAT_VOICES,
                "unit combat/death voices resolved against soundtypes.xml"
            );

            let mut bldg_total = 0usize;
            let mut bldg_ok = 0usize;
            for ty in 0..bank.build_graphs.len() {
                let g = &bank.build_graphs[ty];
                if let Some(cats) = bank.sound_types.get(g) {
                    bldg_total += 1;
                    if cats
                        .values()
                        .flatten()
                        .all(|t| bank.resolve_tag(t).is_some())
                    {
                        bldg_ok += 1;
                    }
                }
            }
            assert_eq!(
                (bldg_ok, bldg_total),
                SOUND_BUILDING_VOICES,
                "building soundtypes resolved against soundtypes.xml"
            );

            let refs_total = bank.soundtype_file_refs.len();
            let refs_ok = bank
                .soundtype_file_refs
                .iter()
                .filter(|t| bank.resolve_tag(t).is_some())
                .count();
            assert_eq!(
                (refs_ok, refs_total),
                SOUND_FILE_REFS,
                "every <FILE> reference in soundtypes.xml resolves to a wav on disk"
            );

            // 2. Distinct unit voices on orders + mixed-group leader selection
            //    (`GroupData::find_leader@0070ccb0`) + combat hits & deaths.
            let fix = RecordingPlayerFixture::new("p24-install");
            let loaded =
                rondata::load::load(&rondata::Install::new(&root)).expect("load install rules");
            let mut sim = loaded.sim(sim::Tuning::RON, sim::World::new(8, 8), 2);

            let citizen_ty = bank
                .unit_graphs
                .iter()
                .position(|g| g == "CITIZENS")
                .expect("CITIZENS in unitrules");
            let horse_ty = (0..bank.unit_graphs.len())
                .find(|&ty| {
                    bank.unit_sound_tags(ty, SoundTypeCat::MoveAck)
                        .iter()
                        .any(|t| t == "horsemove")
                })
                .expect("mounted unit with horsemove");
            let foot_ty = (0..bank.unit_graphs.len())
                .find(|&ty| {
                    !bank
                        .unit_sound_tags(ty, SoundTypeCat::DoDamageUnit)
                        .is_empty()
                        && !bank.unit_sound_tags(ty, SoundTypeCat::MoveAck).is_empty()
                        && sim::groups::form::type_cat(&sim.tables.unit_types[ty], ty, true)
                            < sim::groups::form::type_cat(
                                &sim.tables.unit_types[citizen_ty],
                                citizen_ty,
                                true,
                            )
                })
                .expect("melee combat foot unit");

            let resolve_set = |ty: usize, cat: SoundTypeCat| -> Vec<String> {
                bank.unit_sound_tags(ty, cat)
                    .iter()
                    .filter_map(|t| bank.resolve_tag(t))
                    .map(|p| p.to_string_lossy().to_string())
                    .collect()
            };
            let citizen_moves = resolve_set(citizen_ty, SoundTypeCat::MoveAck);
            let horse_moves = resolve_set(horse_ty, SoundTypeCat::MoveAck);
            let foot_moves = resolve_set(foot_ty, SoundTypeCat::MoveAck);
            let foot_attacks = resolve_set(foot_ty, SoundTypeCat::AttackAck);
            let foot_dmg = resolve_set(foot_ty, SoundTypeCat::DoDamageUnit);
            let citizen_deaths = resolve_set(citizen_ty, SoundTypeCat::Death);
            assert_ne!(
                citizen_moves, horse_moves,
                "Citizen and mounted unit must have distinct voices"
            );
            assert_ne!(
                citizen_moves, foot_moves,
                "Citizen and foot soldier must have distinct voices"
            );

            let u_cit = sim.add_unit(sim::Unit::new(0, 0, sim::Pos::new(100, 100), 40));
            sim.units[u_cit].ty = Some(citizen_ty);
            let u_horse = sim.add_unit(sim::Unit::new(0, 1, sim::Pos::new(120, 100), 100));
            sim.units[u_horse].ty = Some(horse_ty);
            let u_foot = sim.add_unit(sim::Unit::new(0, 2, sim::Pos::new(140, 100), 100));
            sim.units[u_foot].ty = Some(foot_ty);
            let u_enemy = sim.add_unit(sim::Unit::new(1, 0, sim::Pos::new(160, 100), 40));
            sim.units[u_enemy].ty = Some(citizen_ty);

            let mut engine =
                AudioEngine::with_bank_and_bin(bank, fix.player.clone()).expect("open p24 engine");
            let move_cmd = || Command::MoveTo {
                to_x: 300,
                to_y: 300,
                set_angle: 0,
                angle: 0,
                orders: 0,
                queued: 0,
                form: 0,
                width: 0,
                disembark: 0,
            };

            // Citizen answers in Citizen's voice.
            engine.on_order_in(
                &(
                    10,
                    0,
                    vec![
                        Command::Group {
                            who: 0,
                            objects: vec![0],
                        },
                        move_cmd(),
                    ],
                ),
                &sim,
            );
            let lines = fix.wait_lines(1, Duration::from_secs(3));
            let line = nth_line(&lines, 0, "Citizen's order");
            assert!(
                citizen_moves.iter().any(|p| line.ends_with(p)),
                "Citizen did not answer in its own voice: expected one of {citizen_moves:?}, got {line:?}"
            );

            // Mounted unit answers in its own (horse) voice.
            engine.on_order_in(
                &(
                    11,
                    0,
                    vec![
                        Command::Group {
                            who: 0,
                            objects: vec![1],
                        },
                        move_cmd(),
                    ],
                ),
                &sim,
            );
            let lines = fix.wait_lines(2, Duration::from_secs(3));
            let line = nth_line(&lines, 1, "the mounted unit's order");
            assert!(
                horse_moves.iter().any(|p| line.ends_with(p)),
                "Mounted unit did not answer in its own voice: expected one of {horse_moves:?}, got {line:?}"
            );

            // Mixed group [Citizen, Foot Soldier]: `find_leader` picks the
            // combat unit over the civilian.
            engine.on_order_in(
                &(
                    12,
                    0,
                    vec![
                        Command::Group {
                            who: 0,
                            objects: vec![0, 2],
                        },
                        move_cmd(),
                    ],
                ),
                &sim,
            );
            let lines = fix.wait_lines(3, Duration::from_secs(3));
            let line = nth_line(&lines, 2, "the mixed group's order");
            assert!(
                foot_moves.iter().any(|p| line.ends_with(p)),
                "Mixed group did not answer in leader's voice: expected one of {foot_moves:?}, got {line:?}"
            );

            // Repeated group (`objects: []`) + Attack uses `last_group` leader's ATTACK_ACK.
            engine.on_order_in(
                &(
                    13,
                    0,
                    vec![
                        Command::Group {
                            who: 0,
                            objects: vec![],
                        },
                        Command::Attack {
                            ox: 0,
                            whom: 1,
                            ignore: 0,
                            queued: 0,
                        },
                    ],
                ),
                &sim,
            );
            let lines = fix.wait_lines(4, Duration::from_secs(3));
            let line = nth_line(&lines, 3, "the repeated group's attack");
            assert!(
                foot_attacks.iter().any(|p| line.ends_with(p)),
                "Attack order on repeated group did not play leader ATTACK_ACK: expected one of {foot_attacks:?}, got {line:?}"
            );

            // Fight: initial poll silent; non-fatal hit plays attacker's DO_DAMAGE_UNIT;
            // fatal hit plays attacker's damage sound + dying unit's DEATH.
            engine.poll(&sim, 0, false);
            std::thread::sleep(Duration::from_millis(60));
            assert_eq!(
                fix.wait_lines(5, Duration::from_millis(20)).len(),
                4,
                "spurious combat sound before any hit"
            );

            sim.combat.hits.push(sim::combat::Hit {
                frame: 20,
                attacker: sim::combat::Obj::Unit(u_foot),
                target: sim::combat::Obj::Unit(u_enemy),
                damage: 10,
                dealt: sim::combat::Sixteenths { whole: 10, frac: 0 },
                splash: false,
                killed: false,
            });
            engine.poll(&sim, 0, false);
            let lines = fix.wait_lines(5, Duration::from_secs(3));
            let line = nth_line(&lines, 4, "the non-fatal hit");
            assert!(
                foot_dmg.iter().any(|p| line.ends_with(p)),
                "combat hit did not play attacker DO_DAMAGE_UNIT: expected one of {foot_dmg:?}, got {line:?}"
            );

            sim.combat.hits.push(sim::combat::Hit {
                frame: 25,
                attacker: sim::combat::Obj::Unit(u_foot),
                target: sim::combat::Obj::Unit(u_enemy),
                damage: 40,
                dealt: sim::combat::Sixteenths { whole: 40, frac: 0 },
                splash: false,
                killed: true,
            });
            engine.poll(&sim, 0, false);
            let lines = fix.wait_lines(7, Duration::from_secs(3));
            nth_line(&lines, 6, "the fatal blow's two sounds");
            assert!(
                lines[5..7]
                    .iter()
                    .any(|l| foot_dmg.iter().any(|p| l.ends_with(p))),
                "fatal blow did not play attacker damage sound: got {:?}",
                &lines[5..]
            );
            assert!(
                lines[5..7]
                    .iter()
                    .any(|l| citizen_deaths.iter().any(|p| l.ends_with(p))),
                "fatal blow did not play target DEATH sound: expected one of {citizen_deaths:?}, got {:?}",
                &lines[5..]
            );

            // A death no hit reports (`Objects::kill_guy@00659410` for a
            // unit attrition or a disband closes) plays the dead unit's
            // DEATH through `sim.combat.deaths`, once.
            sim.units[u_cit].health = 0;
            sim.combat.deaths.push(sim::combat::Death {
                impact: None,
                who: 0,
                o: 0,
                first_frame: 30,
                cur_anim: 0,
                life: None,
                figures: sim::combat::Figures::one(None),
            });
            engine.poll(&sim, 0, false);
            let lines = fix.wait_lines(8, Duration::from_secs(3));
            let line = nth_line(&lines, 7, "a death no hit reports");
            assert!(
                citizen_deaths.iter().any(|p| line.ends_with(p)),
                "a death record did not play the dead unit's DEATH: expected one of {citizen_deaths:?}, got {line:?}"
            );
            engine.poll(&sim, 0, false);
            std::thread::sleep(Duration::from_millis(60));
            assert_eq!(
                fix.wait_lines(9, Duration::from_millis(20)).len(),
                8,
                "a death record already heard played again"
            );
        } else {
            println!(
                "skipping: no install at {} (set RON_INSTALL) — running synthetic P24 check",
                root.display()
            );
            let fix = RecordingPlayerFixture::new("p24-synth");
            for name in ["cit_move.wav", "horse_move.wav", "sword_hit.wav", "die.wav"] {
                std::fs::write(fix.wav_dir.join(name), make_wav(1, 8_000, &[0; 32]))
                    .expect("write synth wav");
            }
            let mut bank = fix.synthetic_bank();
            bank.files.insert("cit_move".into(), "cit_move.wav".into());
            bank.files
                .insert("horse_move".into(), "horse_move.wav".into());
            bank.files
                .insert("sword_hit".into(), "sword_hit.wav".into());
            bank.files.insert("die".into(), "die.wav".into());
            bank.unit_graphs = vec!["CITIZENS".into(), "HORSE".into()];
            let mut cit_cats = HashMap::new();
            cit_cats.insert(SoundTypeCat::MoveAck, vec!["cit_move".into()]);
            cit_cats.insert(SoundTypeCat::Death, vec!["die".into()]);
            let mut horse_cats = HashMap::new();
            horse_cats.insert(SoundTypeCat::MoveAck, vec!["horse_move".into()]);
            horse_cats.insert(SoundTypeCat::DoDamageUnit, vec!["sword_hit".into()]);
            bank.sound_types.insert("CITIZENS".into(), cit_cats);
            bank.sound_types.insert("HORSE".into(), horse_cats);

            let mut sim = sim::Sim::new(sim::Tuning::RON, sim::World::new(8, 8), 2);
            sim.tables.unit_types = vec![
                sim::UnitType {
                    moves: 25,
                    ..Default::default()
                },
                sim::UnitType {
                    moves: 40,
                    ..Default::default()
                },
            ];
            let u0 = sim.add_unit(sim::Unit::new(0, 0, sim::Pos::new(100, 100), 40));
            sim.units[u0].ty = Some(0);
            let u1 = sim.add_unit(sim::Unit::new(0, 1, sim::Pos::new(120, 100), 100));
            sim.units[u1].ty = Some(1);
            let u2 = sim.add_unit(sim::Unit::new(1, 0, sim::Pos::new(140, 100), 40));
            sim.units[u2].ty = Some(0);

            let mut engine = AudioEngine::with_bank_and_bin(bank, fix.player.clone())
                .expect("open synth p24 engine");
            engine.on_order_in(
                &(
                    10,
                    0,
                    vec![
                        Command::Group {
                            who: 0,
                            objects: vec![1],
                        },
                        Command::MoveTo {
                            to_x: 200,
                            to_y: 200,
                            set_angle: 0,
                            angle: 0,
                            orders: 0,
                            queued: 0,
                            form: 0,
                            width: 0,
                            disembark: 0,
                        },
                    ],
                ),
                &sim,
            );
            let lines = fix.wait_lines(1, Duration::from_secs(3));
            let line = nth_line(&lines, 0, "the mounted unit's order");
            assert!(
                line.ends_with("horse_move.wav"),
                "expected horse_move.wav, got {line:?}"
            );
            engine.poll(&sim, 0, false);
            sim.combat.hits.push(sim::combat::Hit {
                frame: 15,
                attacker: sim::combat::Obj::Unit(u1),
                target: sim::combat::Obj::Unit(u2),
                damage: 40,
                dealt: sim::combat::Sixteenths { whole: 40, frac: 0 },
                splash: false,
                killed: true,
            });
            engine.poll(&sim, 0, false);
            let lines = fix.wait_lines(3, Duration::from_secs(3));
            nth_line(&lines, 2, "the fatal blow's two sounds");
            assert!(
                lines[1..3].iter().any(|l| l.ends_with("sword_hit.wav")),
                "the fatal blow did not play the attacker's hit: {lines:?}"
            );
            assert!(
                lines[1..3].iter().any(|l| l.ends_with("die.wav")),
                "the fatal blow did not play the target's DEATH: {lines:?}"
            );

            // A death no hit reports plays through `sim.combat.deaths`, once.
            sim.units[u0].health = 0;
            sim.combat.deaths.push(sim::combat::Death {
                impact: None,
                who: 0,
                o: 0,
                first_frame: 30,
                cur_anim: 0,
                life: None,
                figures: sim::combat::Figures::one(None),
            });
            engine.poll(&sim, 0, false);
            let lines = fix.wait_lines(4, Duration::from_secs(3));
            let line = nth_line(&lines, 3, "a death no hit reports");
            assert!(
                line.ends_with("die.wav"),
                "a death record did not play the dead unit's DEATH, got {line:?}"
            );
            engine.poll(&sim, 0, false);
            std::thread::sleep(Duration::from_millis(60));
            assert_eq!(
                fix.wait_lines(5, Duration::from_millis(20)).len(),
                4,
                "a death record already heard played again"
            );
        }
    }

    /// The `i`th line the recording player wrote, after checking that the
    /// log reached it: a missing line names what was expected rather than
    /// panicking on an index.
    fn nth_line<'a>(lines: &'a [String], i: usize, what: &str) -> &'a str {
        assert!(
            lines.len() > i,
            "{what}: expected at least {} played sounds, got {} ({lines:?})",
            i + 1,
            lines.len()
        );
        &lines[i]
    }

    /// **The original's speaker on run1164's packet** (item 5438,
    /// `docs/CLIENT_INPUT.md` §89): `GroupData::play_sound@0070d060` run
    /// under `step4.py` by `tools/recomp/find_leader.py`, the slot's select
    /// group poked to the case's members and nothing else, with
    /// `SubObjectData::play_sound_nonlocal@00662600` answering the object it
    /// was handed. Each row is `(who, members, the member whose voice plays)`,
    /// −1 where none does; every member's `flags`, `inside_up` and `o_up` are
    /// the packet's own. Slot 0's 0 (its Scout) and 3 are dead, their slots
    /// open; slot 1's 14 is a citizen inside 2006, 45, 50 and 68 planes
    /// parked in their airfields, 20 and 21 a battalion's figures under 19.
    const FIND_LEADER_RUN1164: [(i8, &[i16], i16); 28] = [
        (0, &[0, 1], 1),
        (0, &[3, 1], 1),
        (0, &[3, 0], -1),
        (0, &[0], -1),
        (0, &[0, 3, 2], 2),
        (1, &[14, 1], 1),
        (1, &[1, 14], 1),
        (1, &[14], 14),
        (1, &[14, 20], 14),
        (1, &[20, 19], 19),
        (1, &[20, 21], -1),
        (1, &[45, 115], 115),
        (1, &[45, 50], 45),
        (1, &[45, 68], 45),
        (1, &[68, 45], 68),
        (1, &[45, 14], 45),
        (1, &[14, 45], 45),
        (1, &[14, 20, 45, 1, 19, 88], 19),
        (1, &[19, 120, 34, 86, 88, 113, 47, 16, 76, 26, 43, 1], 34),
        (1, &[1, 43, 26, 76, 16, 47, 113, 88, 86, 34, 120, 19], 34),
        (1, &[26, 1], 26),
        (1, &[43, 1], 43),
        (1, &[76, 1], 76),
        (1, &[115, 19], 19),
        (1, &[86, 98, 120, 113], 120),
        (1, &[2006, 2000], 2006),
        (1, &[2000, 2006], 2000),
        (0, &[2001, 2000], 2001),
    ];

    /// **`FIND_LEADER_AGREED`**: of [`FIND_LEADER_RUN1164`]'s rows, those
    /// whose speaker ours names, on ours' walk of run1164's game at the
    /// packet's frame. Before item 5438 ours voiced units alone: 25, the
    /// three building groups silent.
    const FIND_LEADER_AGREED: (usize, usize) = (28, 28);

    /// **F34** (`docs/CLIENT_FIDELITY.md`): the member a group order speaks
    /// through, ours' [`group_speaker`] against the original's
    /// `play_sound` on run1164's packet, row for row.
    #[test]
    fn a_group_s_speaker_against_the_original_on_run1164() {
        let Some(r) = crate::input::tests::run1164_walk() else {
            return;
        };
        let sim = r.sim();
        let mut parted = Vec::new();
        let mut agreed = 0;
        for &(who, members, want) in &FIND_LEADER_RUN1164 {
            let got = match group_speaker(sim, who, members) {
                Some(Speaker::Unit(u)) => sim.units[u].index,
                Some(Speaker::Building(b)) => sim.buildings[b].index,
                None => -1,
            };
            if got == want {
                agreed += 1;
            } else {
                parted.push(format!(
                    "slot {who} {members:?}: the original {want}, ours {got}"
                ));
            }
        }
        assert_eq!(
            (agreed, FIND_LEADER_RUN1164.len()),
            FIND_LEADER_AGREED,
            "the rows ours parts on: {parted:#?}"
        );
    }

    /// **P28** (`docs/PLAY.md`): a group answers in the voice of the leader
    /// the original picks. `GroupData::find_leader@0070ccb0` passes a member
    /// on `SubObjectData::is_active@0046cda0` (`flags & 1`),
    /// `UnitData::is_captain@0046ceb0` (`o_up < 0`) and, on its first pass
    /// alone, `UnitData::is_on_map@0046ce30` (`inside_up`'s sign bit), and
    /// takes the lowest `FormData::type_cat@0072dfc0`, first on a tie. It
    /// never asks whether a type moves. Each group below is one where that
    /// walk and a walk on `moves` and `health` part.
    #[test]
    fn a_group_answers_in_the_voice_of_the_leader_the_original_picks() {
        let fix = RecordingPlayerFixture::new("p28");
        let graphs = ["COMMANDER", "SWORD", "CITIZEN", "SPEAR"];
        let mut bank = fix.synthetic_bank();
        for g in graphs {
            let key = format!("{}_move", g.to_lowercase());
            std::fs::write(
                fix.wav_dir.join(format!("{key}.wav")),
                make_wav(1, 8_000, &[0; 32]),
            )
            .expect("write p28 wav");
            bank.files.insert(key.clone(), format!("{key}.wav"));
            let mut cats = HashMap::new();
            cats.insert(SoundTypeCat::MoveAck, vec![key]);
            bank.sound_types.insert(g.into(), cats);
        }
        bank.unit_graphs = graphs.iter().map(|g| (*g).to_string()).collect();

        // Type 0 keys `FORM_CAT_COMMAND` (8), types 1 and 3 `FORM_CAT_FOOT`
        // (3), type 2 `FORM_CAT_CIVILIAN` (10). Type 1 does not move.
        let foot = |moves| sim::UnitType {
            moves,
            combat: sim::combat::Profile {
                attack: 5,
                obj_masks: sim::combat::mask::FOOT,
                ..Default::default()
            },
            ..Default::default()
        };
        let mut sim = sim::Sim::new(sim::Tuning::RON, sim::World::new(8, 8), 2);
        sim.tables.unit_types = vec![
            sim::UnitType {
                moves: 30,
                ..Default::default()
            },
            foot(0),
            sim::UnitType {
                moves: 25,
                combat: sim::combat::Profile {
                    obj_masks: sim::combat::mask::CIVILIAN,
                    ..Default::default()
                },
                ..Default::default()
            },
            foot(25),
        ];
        let cat = |ty: usize| sim::groups::form::type_cat(&sim.tables.unit_types[ty], ty, true);
        assert_eq!(
            [cat(0), cat(1), cat(2), cat(3)],
            [
                sim::groups::form::cat::FORM_CAT_COMMAND,
                sim::groups::form::cat::FORM_CAT_FOOT,
                sim::groups::form::cat::FORM_CAT_CIVILIAN,
                sim::groups::form::cat::FORM_CAT_FOOT,
            ],
            "the fixture's types key the categories the cases rest on"
        );
        let mut add = |o: i16, ty: usize| {
            let u = sim.add_unit(sim::Unit::new(
                0,
                o,
                sim::Pos::new(100 + 20 * i32::from(o), 100),
                40,
            ));
            sim.units[u].ty = Some(ty);
            u
        };
        // 0: a commander on the map. 1: a spearman garrisoned in building 0.
        // 2: a swordsman type that does not move, on the map. 3: a citizen.
        // 4: a spearman figure under captain 0 (not top-level). 5: a dead
        // spearman. 6: a second commander, garrisoned. 7: a spearman on the
        // map, keyed as the swordsman is.
        let u_cmd = add(0, 0);
        let u_garr = add(1, 3);
        add(2, 1);
        add(3, 2);
        let u_fig = add(4, 3);
        let u_dead = add(5, 3);
        let u_cmd2 = add(6, 0);
        add(7, 3);
        for u in [u_garr, u_cmd2] {
            sim.units[u].on_map = false;
            sim.units[u].inside = Some(0);
        }
        sim.units[u_fig].captain = false;
        sim.units[u_fig].o_up = Some(u_cmd);
        sim.units[u_dead].health = 0;

        let mut engine =
            AudioEngine::with_bank_and_bin(bank, fix.player.clone()).expect("open p28 engine");
        let mut played = 0usize;
        let mut hear = |objects: Vec<i16>, want: &str, why: &str| {
            engine.on_order_in(
                &(
                    10 + played as i32,
                    0,
                    vec![
                        Command::Group { who: 0, objects },
                        Command::MoveTo {
                            to_x: 300,
                            to_y: 300,
                            set_angle: 0,
                            angle: 0,
                            orders: 0,
                            queued: 0,
                            form: 0,
                            width: 0,
                            disembark: 0,
                        },
                    ],
                ),
                &sim,
            );
            played += 1;
            let lines = fix.wait_lines(played, Duration::from_secs(3));
            let line = nth_line(&lines, played - 1, why);
            assert!(
                line.ends_with(&format!("{want}_move.wav")),
                "{why}: expected {want}_move.wav, got {line:?}"
            );
        };
        // The garrisoned spearman keys lower, but the first pass asks
        // `is_on_map` and the commander is the only member on the map.
        hear(
            vec![1, 0],
            "commander",
            "a garrisoned member beside one on the map",
        );
        // A figure under a captain is not `is_captain`, whatever its key.
        hear(vec![4, 0], "commander", "a squad figure beside a captain");
        // A type that does not move is never asked about: it keys lowest.
        hear(
            vec![3, 2],
            "sword",
            "a type that does not move beside a citizen",
        );
        // Nothing on the map: the second pass drops `is_on_map`.
        hear(vec![6, 1], "spear", "every member garrisoned");
        // A dead member is not `is_active`.
        hear(vec![5, 3], "citizen", "a dead member beside a live one");
        // A tie goes to the first, either way round.
        hear(vec![2, 7], "sword", "a tie on the key, the swordsman first");
        hear(vec![7, 2], "spear", "a tie on the key, the spearman first");
    }

    /// **P27** (`docs/PLAY.md`): a fight is heard only where the original lets
    /// it be — the speaking object passes `is_seen` (`UnitData::is_seen@00607a60` /
    /// `BuildData::is_seen@0062e1a0`) for the console's player AND its world
    /// position lies inside `SoundRef::localize_sound@0097f7e0`'s camera window.
    #[test]
    fn a_fight_is_heard_only_where_seen_and_near_the_camera() {
        // 1. Pin `SoundRef::localize_sound@0097f7e0` window math at the pinned
        //    camera (`zoom_distance = 20858.805`, `fixed_zooms[6] = 13905.87`,
        //    `scaled_screen_xs = 1920`): `half_x = 7_680`, `half_y = 13_824`.
        let mut cam = crate::pinned_camera();
        cam.loc_x = 20_000.0;
        cam.loc_y = 20_000.0;
        let listener =
            AudioListener::from_camera(&cam, crate::PINNED_SPRITE_ZOOM.0, Some((1920, 1080)));
        assert_eq!(listener.half_extents(), Some((7_680, 13_824)));
        // Center is inside.
        assert!(listener.contains(sim::Pos::new(20_000, 20_000)));
        // Pure isometric horizontal (`dx = +d, dy = -d` => `rot_x ≈ 1.4202 * d`, `rot_y = 0`):
        // d = 5_400 => rot_x = 7_669 <= 7_680 (inside); d = 5_500 => rot_x = 7_811 (pan = 260, outside).
        assert!(listener.contains(sim::Pos::new(20_000 + 5_400, 20_000 - 5_400)));
        assert!(!listener.contains(sim::Pos::new(20_000 + 5_500, 20_000 - 5_500)));
        // Pure isometric vertical (`dx = +d, dy = +d` => `rot_x = 0`, `rot_y ≈ 1.4202 * d`):
        // d = 9_700 => rot_y = 13_775 <= 13_824 (inside); d = 9_800 => rot_y = 13_917 > 13_824 (outside).
        assert!(listener.contains(sim::Pos::new(20_000 + 9_700, 20_000 + 9_700)));
        assert!(!listener.contains(sim::Pos::new(20_000 + 9_800, 20_000 + 9_800)));

        // 2. End-to-end combat polling through `AudioEngine::poll_in` with fog.
        let fix = RecordingPlayerFixture::new("p27");
        for name in ["sword_hit.wav", "die.wav"] {
            std::fs::write(fix.wav_dir.join(name), make_wav(1, 8_000, &[0; 32]))
                .expect("write p27 wav");
        }
        let mut bank = fix.synthetic_bank();
        bank.files
            .insert("sword_hit".into(), "sword_hit.wav".into());
        bank.files.insert("die".into(), "die.wav".into());
        bank.unit_graphs = vec!["INFANTRY".into()];
        let mut cats = HashMap::new();
        cats.insert(SoundTypeCat::DoDamageUnit, vec!["sword_hit".into()]);
        cats.insert(SoundTypeCat::Death, vec!["die".into()]);
        bank.sound_types.insert("INFANTRY".into(), cats);

        let mut world = sim::World::new(120, 120);
        assert!(world.set_fog(vec![0u8; 120 * 120 * 4]), "install dark fog");
        let mut sim = sim::Sim::new(sim::Tuning::RON, world, 3);
        sim.tables.unit_types = vec![sim::UnitType {
            moves: 25,
            ..Default::default()
        }];

        let near = sim::Pos::new(20_000, 20_000);
        let far = sim::Pos::new(50_000, 20_000);
        let fog = sim::vision::UNITS_PER_FOG;
        // Light ONLY the far cell for player 0; leave `near` in fog for now.
        assert!(sim.world.set_seen(far.x / fog, far.y / fog, 1 << 0));

        // AI-vs-AI units at `near` (in fog for player 0).
        let ai_a = sim.add_unit(sim::Unit::new(1, 0, near, 100));
        sim.units[ai_a].ty = Some(0);
        let ai_b = sim.add_unit(sim::Unit::new(2, 0, near, 100));
        sim.units[ai_b].ty = Some(0);

        // Player-0 vs AI units at `far` (seen by player 0, far outside camera).
        let p0_far = sim.add_unit(sim::Unit::new(0, 0, far, 100));
        sim.units[p0_far].ty = Some(0);
        let ai_far = sim.add_unit(sim::Unit::new(1, 1, far, 100));
        sim.units[ai_far].ty = Some(0);

        let mut engine =
            AudioEngine::with_bank_and_bin(bank, fix.player.clone()).expect("open p27 engine");
        engine.poll_in(&sim, 0, false, listener);

        // Case A: fight right under the camera, but in unexplored fog -> silent.
        sim.combat.hits.push(sim::combat::Hit {
            frame: 10,
            attacker: sim::combat::Obj::Unit(ai_a),
            target: sim::combat::Obj::Unit(ai_b),
            damage: 100,
            dealt: sim::combat::Sixteenths {
                whole: 100,
                frac: 0,
            },
            splash: false,
            killed: true,
        });
        sim.combat.deaths.push(sim::combat::Death {
            impact: None,
            who: 2,
            o: 0,
            first_frame: 11,
            cur_anim: 0,
            life: None,
            figures: sim::combat::Figures::one(None),
        });
        engine.poll_in(&sim, 0, false, listener);
        // FIFO sentinel: the supervisor prints `S <pid>` synchronously in pipe
        // order, so once this sentinel is logged any earlier combat sounds have
        // already been spawned and counted.
        engine.play_key("FOLLOW_ACK");
        let lines = fix.wait_for_suffix("order.wav", Duration::from_secs(3));
        assert!(
            lines.iter().any(|l| l.ends_with("order.wav")),
            "P27 Case A sentinel did not flush (got {lines:?})"
        );
        let after_a = engine
            .sink
            .wait_for_spawn_count(1, Duration::from_secs(3))
            .len();
        assert_eq!(
            after_a, 1,
            "P27: fight in fog must stay silent (expected only the sentinel spawn, got {after_a}, lines={lines:?})"
        );

        // Case B: fight seen by player 0, but far off camera -> silent.
        sim.combat.hits.push(sim::combat::Hit {
            frame: 20,
            attacker: sim::combat::Obj::Unit(p0_far),
            target: sim::combat::Obj::Unit(ai_far),
            damage: 100,
            dealt: sim::combat::Sixteenths {
                whole: 100,
                frac: 0,
            },
            splash: false,
            killed: true,
        });
        sim.combat.deaths.push(sim::combat::Death {
            impact: None,
            who: 0,
            o: 0,
            first_frame: 21,
            cur_anim: 0,
            life: None,
            figures: sim::combat::Figures::one(None),
        });
        engine.poll_in(&sim, 0, false, listener);
        engine.play_key("RALLY_POINT");
        let lines = fix.wait_for_suffix("rally.wav", Duration::from_secs(3));
        assert!(
            lines.iter().any(|l| l.ends_with("rally.wav")),
            "P27 Case B sentinel did not flush (got {lines:?})"
        );
        let after_b = engine
            .sink
            .wait_for_spawn_count(2, Duration::from_secs(3))
            .len();
        assert_eq!(
            after_b, 2,
            "P27: fight far off camera must stay silent (expected only the two sentinels, got {after_b}, lines={lines:?})"
        );

        // Case C: light fog at `near` -> the same near-camera fight is heard,
        // even when preceded in the same tick by an off-camera hit.
        assert!(sim.world.set_seen(near.x / fog, near.y / fog, 1 << 0));
        sim.combat.hits.push(sim::combat::Hit {
            frame: 30,
            attacker: sim::combat::Obj::Unit(p0_far),
            target: sim::combat::Obj::Unit(ai_far),
            damage: 10,
            dealt: sim::combat::Sixteenths { whole: 10, frac: 0 },
            splash: false,
            killed: false,
        });
        sim.combat.hits.push(sim::combat::Hit {
            frame: 30,
            attacker: sim::combat::Obj::Unit(ai_a),
            target: sim::combat::Obj::Unit(ai_b),
            damage: 100,
            dealt: sim::combat::Sixteenths {
                whole: 100,
                frac: 0,
            },
            splash: false,
            killed: true,
        });
        engine.poll_in(&sim, 0, false, listener);
        let lines = fix.wait_lines(4, Duration::from_secs(3));
        assert!(
            lines.len() >= 4,
            "P27: seen near-camera fight must play hit and death (got {lines:?})"
        );
        assert!(
            lines.iter().any(|l| l.ends_with("sword_hit.wav")),
            "P27: seen near-camera hit missing sword_hit.wav (got {lines:?})"
        );
        assert!(
            lines.iter().any(|l| l.ends_with("die.wav")),
            "P27: seen near-camera fatal hit missing die.wav (got {lines:?})"
        );
    }
}
