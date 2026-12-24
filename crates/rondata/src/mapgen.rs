//! **Map generation's reader** (`docs/MAPGEN.md` §3, §15): a start dump's
//! cells packed into the `WData` bytes `World::walk_data@006b5cf0`'s part 5
//! walks, so that `sim::mapgen`'s port can be checked against the setup
//! trace's own Adler-32 at every phase's checkpoint.
//!
//! A start dump's `WORLD` block sits past the `CONSTANTS` and type tables,
//! 15 MB into a file, and the frames after it run to gigabytes; [`start_head`]
//! reads a file only to the end of that block, and the crate's own
//! [`Log::parse`] reads what it returns.

use crate::gamelog::{CellDump, Log, WorldChecksum, world_cells};
use sim::mapgen::map_resources::{Footprint, GOODY_TYPE, Inputs as ResourceInputs, NO_TYPE, Row};
use sim::mapgen::terrain_groups::{CliffTemplate, Group, Inputs, Template, TilesetGroups};
use sim::mapgen::{Adler32, WCell};
use std::io::{self, BufRead, BufReader};
use std::path::Path;

pub mod lakes;
pub mod mesa;

/// `land_key[]`, the names a cell's level-2 line prints, in index order.
pub const LAND_KEY: [&str; 4] = ["BASELAND", "SANDY", "OCEAN", "NONE"];

/// One dumped cell as its `WData`, or `None` for a terrain name outside
/// [`LAND_KEY`]. Every field is stored at the width `types.txt` gives it,
/// so a dumped value outside that width wraps as the original's store does.
pub fn wcell(c: &CellDump<'_>) -> Option<WCell> {
    Some(WCell {
        flags: c.flags as u16,
        land: LAND_KEY.iter().position(|k| *k == c.land)? as i8,
        land_sub: c.land_sub as u8,
        region: c.region as i16,
        region2: c.region2 as i16,
        down: c.down as i16,
        down_who: c.down_who as i16,
        val: c.val as u8,
        goods: c.goods as u8,
        light: c.light as u8,
        who: c.who as i8,
        who2: c.who2 as i8,
        blocked: c.blocked as u8,
        bad: c.bad as u8,
        solid: c.solid as i8,
        was_seen: c.was_seen as u8,
    })
}

/// Part 5 of a dumped grid: every cell's walked bytes, in dump order
/// (`wdata[0..size]`, row-major), as one Adler-32.
pub fn cell_part(cells: &[WCell]) -> u32 {
    let mut s = Adler32::default();
    for c in cells {
        s.feed(&c.walked());
    }
    s.sum()
}

/// A file's text up to the end of its first `WORLD` block — the preamble's
/// setup trace, `GAME INFO`, and the start dump's grid. `None` when the
/// preamble carries no `World` line (no setup trace at
/// `check_all_level ≥ 14`), which is most of the archive and is decided in
/// its first few thousand lines. A file with no `WORLD` before its first
/// frame is returned to that frame.
pub fn start_head(path: &Path) -> io::Result<Option<String>> {
    let mut r = BufReader::with_capacity(1 << 20, crate::capture::open(path)?);
    let mut out = String::new();
    let mut line = Vec::new();
    let mut in_preamble = true;
    let mut traced = false;
    let mut world: Option<usize> = None;
    loop {
        line.clear();
        if r.read_until(b'\n', &mut line)? == 0 {
            break;
        }
        let text = String::from_utf8_lossy(&line);
        let body = text.trim_start();
        let indent = text.len() - body.len();
        let body = body.trim_end();
        if in_preamble && body.starts_with("BEGIN ") {
            if !traced {
                return Ok(None);
            }
            in_preamble = false;
        }
        if in_preamble && body.starts_with("World ") {
            traced = true;
        }
        if let Some(w) = world {
            if !body.is_empty() && indent <= w {
                break;
            }
        } else if body == "BEGIN WORLD" {
            world = Some(indent);
        } else if body.starts_with("BEGIN FRAME") {
            break;
        }
        out.push_str(&text);
    }
    Ok(traced.then_some(out))
}

/// What one file's head holds for the falsifier: its setup trace, the
/// start grid, and the lobby the generator read.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct StartGrid {
    /// `(file, line, seed, parts)` per record — [`WorldChecksum`], owned.
    pub checksums: Vec<(String, i64, u32, [u32; 16])>,
    /// The start dump's cells; `None` when the head has no `WORLD` grid.
    pub cells: Option<Vec<WCell>>,
    /// Dumped cells whose terrain names no [`LAND_KEY`] entry, which
    /// [`StartGrid::cells`] leaves out.
    pub unnamed: usize,
    pub xs: i32,
    pub ys: i32,
    /// The start dump's `World.seed` (+0x7c), which `Setup::build_game` draws
    /// before `Map::make` and every `Fractal` of map generation is seeded
    /// from.
    pub seed: i32,
    /// `GAMEINFO`'s `MAP_STYLE` (`MapStyleIndex`: Great Sahara 7).
    pub style: i64,
    /// The `PLAYER` blocks under `GAMEINFO`: the nation count `Map::make`
    /// takes as its first argument.
    pub nations: i32,
    /// `GAMEINFO`'s `MAP_SIZE`, the category `Map::get_player_overage`
    /// reads.
    pub map_size: i64,
}

impl StartGrid {
    /// The record at `file`:`line`, the first if the trace prints it twice.
    pub fn at(&self, file: &str, line: i64) -> Option<&(String, i64, u32, [u32; 16])> {
        self.checksums
            .iter()
            .find(|(f, l, _, _)| f == file && *l == line)
    }
}

/// Reads [`start_head`]'s text into a [`StartGrid`].
pub fn start_grid(head: &str) -> StartGrid {
    let log = Log::parse(head);
    let checksums = log
        .world_checksums()
        .iter()
        .map(|c: &WorldChecksum<'_>| (c.file.to_string(), c.line, c.seed, c.parts))
        .collect();
    let mut g = StartGrid {
        checksums,
        ..StartGrid::default()
    };
    let Some(init) = log.initial() else {
        return g;
    };
    let int = |k: &str| {
        init.game_info
            .iter()
            .find(|(f, _)| *f == k)
            .and_then(|(_, v)| v.trim().parse::<i64>().ok())
    };
    g.style = int("MAP_STYLE").unwrap_or(-1);
    g.map_size = int("MAP_SIZE").unwrap_or(-1);
    g.nations = init.players.len() as i32;
    let world_int = |k: &str| {
        init.world
            .iter()
            .find(|(f, _)| *f == k)
            .and_then(|(_, v)| v.trim().parse::<i32>().ok())
            .unwrap_or(0)
    };
    g.xs = world_int("xs");
    g.ys = world_int("ys");
    g.seed = world_int("seed");
    let dumped = world_cells(&init.world);
    if !dumped.is_empty() {
        let cells: Vec<WCell> = dumped.iter().filter_map(wcell).collect();
        g.unnamed = dumped.len() - cells.len();
        g.cells = Some(cells);
    }
    g
}

/// What `TerrainGroups::init_tileset_data@006a61f0` reads for
/// `fill_fertile` (`docs/MAPGEN.md` §6): the tileset's `CLUMP_FACTOR`, the
/// `Fractal`'s smoothing, and one `BASELAND` frequency per base tile.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Fertility {
    pub tileset: String,
    pub clump_factor: i32,
    pub baseland: Vec<i32>,
}

/// [`Fertility`] for the style whose file is `mapstyles/<style_file>`, from
/// the install at `root`; `None` when the style's `TILECHANCE` list is not a
/// single entry (the tileset is then `init_map_data`'s draw, §4) or a file
/// is missing. The frequencies are `default.xml`'s `TILESET_DATA` entry for
/// the tileset, `frequency_0..` on its `baseland` `LANDKEY`, one per `BASE`
/// under the tileset's `BASELAND` in `Data/tilesets.xml`; the style file's
/// own entry, if it has one, is read over it as the second call reads it —
/// a frequency it leaves out becomes −1, `get_attrib_num`'s default.
pub fn fertility(root: &Path, style_file: &str) -> Option<Fertility> {
    let chances = tile_chances(root, style_file)?;
    let [(only, _)] = &chances[..] else {
        return None;
    };
    fertility_of(root, style_file, only)
}

/// The style file's `TILECHANCE` list, `(type, chance)` in file order.
pub fn tile_chances(root: &Path, style_file: &str) -> Option<Vec<(String, i32)>> {
    let text = std::fs::read_to_string(root.join(format!("mapstyles/{style_file}"))).ok()?;
    let style = roxmltree::Document::parse(&text).ok()?;
    style
        .descendants()
        .filter(|n| n.has_tag_name("TILECHANCE"))
        .map(|n| {
            let chance = n.attribute("chance").and_then(|v| v.trim().parse().ok());
            Some((n.attribute("type")?.to_string(), chance.unwrap_or(-1)))
        })
        .collect()
}

/// **The style's tileset, recovered from the seed at `map.cpp` 7805**
/// (`docs/MAPGEN.md` §4): the style file's `init_map_data` draw is the
/// setup path's second-last before 7805 (`base_edge`'s is the last), so the
/// word it left is the 7805 seed stepped back once. It takes the first
/// `TILECHANCE` whose running total is at least `r % T`, `r` the draw's
/// `Random::get(0, 0xffff)`. `None` when the list has one entry or none (no
/// draw). It takes the chosen name to be an available tileset: the second
/// draw an unavailable one makes would put this draw one step further back,
/// and this reader cannot see the available list (parked 3819b).
pub fn tileset_before(chances: &[(String, i32)], seed_7805: u32) -> Option<String> {
    let total: i32 = chances.iter().map(|c| c.1).sum();
    if chances.len() < 2 || total < 2 {
        return None;
    }
    // The step back: `seed = seed·0x19660d + 0x3c6ef35f`, inverted.
    let word = seed_7805.wrapping_sub(0x3c6ef35f).wrapping_mul(INV_19660D);
    let r = ((((word & 0xffff) * 0xffff) >> 16) as i32) % total;
    let mut run = 0;
    chances.iter().find_map(|(name, c)| {
        run += c;
        (r <= run).then(|| name.clone())
    })
}

/// `0x19660d`'s inverse modulo 2³², `game_random`'s step taken backward.
const INV_19660D: u32 = 0xfee0_58c5;

/// [`Fertility`] for `tileset` under the style `mapstyles/<style_file>`.
pub fn fertility_of(root: &Path, style_file: &str, tileset: &str) -> Option<Fertility> {
    let read = |rel: &str| std::fs::read_to_string(root.join(rel)).ok();
    let style_text = read(&format!("mapstyles/{style_file}"))?;
    let style = roxmltree::Document::parse(&style_text).ok()?;
    let tileset = tileset.to_string();
    let sets_text = read("Data/tilesets.xml")?;
    let sets = roxmltree::Document::parse(&sets_text).ok()?;
    let set = sets.descendants().find(|n| {
        n.has_tag_name("TILESET")
            && n.attribute("name")
                .is_some_and(|v| v.eq_ignore_ascii_case(&tileset))
    })?;
    let clump_factor = set
        .descendants()
        .find(|n| n.has_tag_name("CLUMP_FACTOR"))
        .and_then(|n| n.attribute("value")?.trim().parse().ok())
        .unwrap_or(-1);
    let tiles = set
        .descendants()
        .find(|n| n.has_tag_name("BASELAND"))?
        .children()
        .filter(|n| n.has_tag_name("BASE"))
        .count();
    let mut baseland = vec![0; tiles];
    let default_text = read("mapstyles/default.xml")?;
    let default = roxmltree::Document::parse(&default_text).ok()?;
    for doc in [&default, &style] {
        let Some(entry) = doc
            .descendants()
            .find(|n| n.has_tag_name("TILESET_DATA"))
            .and_then(|d| {
                d.children()
                    .find(|n| n.tag_name().name().eq_ignore_ascii_case(&tileset))
            })
        else {
            continue;
        };
        for key in entry.children().filter(|n| {
            n.has_tag_name("LANDKEY")
                && n.attribute("name")
                    .is_some_and(|v| v.eq_ignore_ascii_case("baseland"))
        }) {
            for (i, f) in baseland.iter_mut().enumerate() {
                *f = key
                    .attribute(format!("frequency_{i}").as_str())
                    .and_then(|v| v.trim().parse().ok())
                    .unwrap_or(-1);
            }
        }
    }
    Some(Fertility {
        tileset,
        clump_factor,
        baseland,
    })
}

/// One setup draw of `game_random`, as a draw-site trace records it: the
/// return address into the drawing function, normalised to
/// [`crate::trace::IMAGE_BASE`], and the word **before** the step.
pub type SetupDraw = (u32, u32);

/// Every `game_random` draw of a draw-site trace's **setup path**, in order
/// — the records before its first `FRAME` (`crate::trace`'s format). A trace
/// runs to gigabytes and map generation is in its first few megabytes, so
/// this reads records only until that `FRAME` and never parses the rest.
/// `None` for a file that is not a trace.
pub fn setup_draws(path: &Path) -> io::Result<Option<Vec<SetupDraw>>> {
    use crate::trace::{IMAGE_BASE, RVA_GAME_RANDOM};
    use std::io::Read;
    let mut r = BufReader::with_capacity(1 << 20, std::fs::File::open(path)?);
    let mut rec = [0u8; 32];
    if r.read_exact(&mut rec).is_err() || &rec[..4] != b"RONT" {
        return Ok(None);
    }
    crate::trace::log::streamed("setup", path, &rec);
    let word = |b: &[u8; 32], i: usize| u32::from_le_bytes([b[i], b[i + 1], b[i + 2], b[i + 3]]);
    let base = word(&rec, 8);
    let norm = |va: u32| va.wrapping_sub(base).wrapping_add(IMAGE_BASE);
    let mut out = Vec::new();
    while r.read_exact(&mut rec).is_ok() {
        match word(&rec, 0) {
            2 => break,
            1 | 3 if norm(word(&rec, 8)) == IMAGE_BASE + RVA_GAME_RANDOM => {
                out.push((norm(word(&rec, 4)), word(&rec, 12)));
            }
            _ => {}
        }
    }
    Ok(Some(out))
}

/// **`Map::scale_number@006a0320`**: an XML count, its leading integer
/// scaled by the word after the first space. A negative value is per
/// nation (`−v · mult`); `SCALE` scales by the map's width and `AREA` by
/// its area, each against `standard`, `rules.xml`'s Standard map size
/// (`map_sizes` record 3); any other word (`min`, `mindist`, …) leaves the
/// value as written. `SCALEWATER` and `SCALELAND` take a float path no
/// Great Sahara group reaches, and are refused.
pub fn scale_number(s: &str, mult: i32, xs: i32, size: i32, standard: i32) -> Option<i32> {
    let mut v = leading_int(s);
    if v < 0 {
        v = -(v * mult);
    }
    let suffix = s.find(' ').map_or("", |i| s[i..].trim_start_matches(' '));
    let by = |v: i32, n: i32, b: i32| {
        if v < 1 {
            0
        } else {
            ((b / 2 + n * v) / b).max(1)
        }
    };
    Some(match suffix.to_ascii_uppercase().as_str() {
        "AREA" => by(v, size, standard * standard),
        "SCALE" => by(v, xs, standard),
        "SCALEWATER" | "SCALELAND" => return None,
        _ => v,
    })
}

/// `String::convert_int`: the leading integer, sign included; 0 when there
/// is none.
fn leading_int(s: &str) -> i32 {
    let t = s.trim_start();
    let neg = t.starts_with('-');
    let digits: String = t
        .trim_start_matches(['-', '+'])
        .chars()
        .take_while(char::is_ascii_digit)
        .collect();
    let v: i32 = digits.parse().unwrap_or(0);
    if neg { -v } else { v }
}

/// `rules.xml`'s `mapsizes` record 3, the size `scale_number` measures
/// against (`*(map_sizes.list.data + 0x144)`: stride 0x58, value at +0x3c).
pub fn standard_map_size(root: &Path) -> Option<i32> {
    let text = std::fs::read_to_string(root.join("Data/rules.xml")).ok()?;
    let doc = roxmltree::Document::parse(&text).ok()?;
    let sizes = doc
        .descendants()
        .find(|n| n.has_tag_name("CATEGORIES") && n.attribute("id") == Some("mapsizes"))?;
    let rec = sizes
        .children()
        .filter(|n| n.has_tag_name("CATEGORY"))
        .nth(3)?;
    rec.children()
        .find(|n| n.has_tag_name("DATA"))?
        .text()?
        .trim()
        .parse()
        .ok()
}

/// **`TerrainGroups::init_terrain_data@006a6540`** on the style file's
/// `TERRAIN_GROUPS` (`docs/MAPGEN.md` §7): one [`Group`] per kept
/// `GROUPENTRY`, in document order. The style file's list replaces
/// `default.xml`'s, which is read only when the style has none. `None`
/// for an entry this reader does not take: a map-size condition, a land-key
/// type, or a float-scaled count.
pub fn terrain_groups(
    root: &Path,
    style_file: &str,
    xs: i32,
    ys: i32,
    mult: i32,
) -> Option<Vec<Group>> {
    let standard = standard_map_size(root)?;
    let read = |rel: &str| std::fs::read_to_string(root.join(rel)).ok();
    let style_text = read(&format!("mapstyles/{style_file}"))?;
    let default_text = read("mapstyles/default.xml")?;
    let style = roxmltree::Document::parse(&style_text).ok()?;
    let default = roxmltree::Document::parse(&default_text).ok()?;
    fn list<'a, 'i>(d: &'a roxmltree::Document<'i>) -> Option<roxmltree::Node<'a, 'i>> {
        d.root_element()
            .children()
            .find(|n| n.has_tag_name("TERRAIN_GROUPS"))
    }
    let list = list(&style).or_else(|| list(&default))?;
    let mut out = Vec::new();
    for e in list.children().filter(|n| n.has_tag_name("GROUPENTRY")) {
        let attr = |k: &str| e.attribute(k).unwrap_or("");
        let num = |k: &str| e.attribute(k).map_or(-1, leading_int);
        let scaled = |k: &str| scale_number(attr(k), mult, xs, xs * ys, standard);
        let space = |k: &str| scaled(k).map(|v| v.clamp(0, 0x40));
        let kind = match attr("type").to_ascii_lowercase().as_str() {
            "trees" => 4,
            "mountains" => 5,
            "rocks" => 6,
            "oil" | "sea oil" => 7,
            "cliffs" => 8,
            _ => return None,
        };
        let pattern = match attr("pattern") {
            "player" => 0,
            "continent" => 1,
            "world" => 2,
            "nonplayer" => 3,
            "corner" => 4,
            _ => return None,
        };
        let size = |k: &str| if kind == 5 { Some(num(k)) } else { scaled(k) };
        let (min_oil, max_oil) = if kind == 6 {
            (num("min_oil"), num("max_oil"))
        } else {
            (0, 0)
        };
        out.push(Group {
            kind,
            chance: num("chance"),
            grouping: num("grouping"),
            min_clumps: scaled("min_clumps")?,
            max_clumps: scaled("max_clumps")?,
            pattern,
            min_size: size("min_size")?,
            max_size: size("max_size")?,
            start_min: scaled("city_keep_away")?,
            start_max: scaled("city_stay_near")?.min(0x40),
            forest_space: space("forest_space")?,
            mount_space: space("mount_space")?,
            rock_space: space("rock_space")?,
            coast_space: space("coast_space")?,
            cent_min: scaled("cent_keep_away")?,
            cent_max: scaled("cent_stay_near")?.min(0x40),
            edge_min: scaled("edge_keep_away")?,
            edge_max: scaled("edge_stay_near")?.min(0x40),
            corner_min: scaled("corner_keep_away")?,
            corner_max: scaled("corner_stay_near")?.min(0x40),
            min_oil,
            max_oil,
            // `init_terrain_data@006a6540`: a cliff group's `cliff_face`,
            // −1 (absent) read as 0.
            cliff_face: if kind == 8 {
                num("cliff_face").max(0)
            } else {
                0
            },
        });
    }
    Some(out)
}

/// The goods `resourcerules.xml` lists, in record order (the good index):
/// name, footprint, `RANDOM_RARE_DROP`, and `PREQ0`.
fn goods_table(root: &Path) -> Option<Vec<(String, Footprint, bool, String)>> {
    let text = std::fs::read_to_string(root.join("Data/resourcerules.xml")).ok()?;
    let doc = roxmltree::Document::parse(&text).ok()?;
    let out = doc
        .descendants()
        .filter(|n| n.has_tag_name("RESOURCE"))
        .map(|r| {
            let text = |k: &str| {
                r.children()
                    .find(|n| n.has_tag_name(k))
                    .and_then(|n| n.text())
                    .unwrap_or("")
                    .trim()
                    .to_string()
            };
            let num = |k: &str| text(k).parse::<i32>().unwrap_or(0);
            (
                text("NAME"),
                Footprint {
                    x_size: num("X_SIZE").max(1),
                    y_size: num("Y_SIZE").max(1),
                    block: num("BLOCK") != 0,
                },
                num("RANDOM_RARE_DROP") != 0,
                text("PREQ0"),
            )
        })
        .collect();
    Some(out)
}

/// Each good's footprint, by good index (`resourcerules.xml` record
/// order): what `GoodTypeData::snap_center@0066fcb0` centres a placed
/// good by (`crate::diff::lay_map_objects`).
pub(crate) fn good_footprints(root: &Path) -> Option<Vec<Footprint>> {
    Some(goods_table(root)?.into_iter().map(|g| g.1).collect())
}

/// The ages from Gunpowder on: a good whose `PREQ0` names one is a late
/// good (`ObjectTypeData::get_age` ≥ 3, `ResourceDivvyPool::add_good`).
pub(crate) const LATE_AGES: [&str; 5] = [
    "Gunpowder Age",
    "Enlightenment Age",
    "Industrial Age",
    "Modern Age",
    "Information Age",
];

/// **What `Map::place_resources@0068f4f0` reads** (`docs/MAPGEN.md` §8): the
/// `BONUSES`, `FISH ` and `GOODIES` sections — the style file's where it has
/// the section, even empty, else `default.xml`'s (the style's key `FISH `
/// keeps its trailing space, which the lookup ignores) — each `BONUS` row
/// resolved as the ladder reads it; the divvy pool's lists (goods 6..49 with
/// `RANDOM_RARE_DROP`, the ocean's goods to the water list with Fish ten
/// times, the rest early or late by `PREQ0`'s age); the footprints; and
/// `default.xml`'s `LAND_<c>` rare lists. `None` for a row this reader does
/// not take: a float-scaled count.
pub fn resource_inputs(
    root: &Path,
    style_file: &str,
    xs: i32,
    ys: i32,
    nations: i32,
) -> Option<ResourceInputs> {
    let standard = standard_map_size(root)?;
    let read = |rel: &str| std::fs::read_to_string(root.join(rel)).ok();
    let style_text = read(&format!("mapstyles/{style_file}"))?;
    let default_text = read("mapstyles/default.xml")?;
    let style = roxmltree::Document::parse(&style_text).ok()?;
    let default = roxmltree::Document::parse(&default_text).ok()?;
    let goods = goods_table(root)?;
    let good_key = |name: &str| {
        goods
            .iter()
            .position(|g| g.0.eq_ignore_ascii_case(name))
            .map(|i| i as i32)
    };
    let mut lands: Vec<Vec<i32>> = Vec::new();
    for land in default.descendants().filter(|n| {
        n.tag_name()
            .name()
            .strip_prefix("LAND_")
            .is_some_and(|k| k.parse::<usize>().is_ok())
    }) {
        let c: usize = land.tag_name().name()[5..].parse().ok()?;
        if lands.len() <= c {
            lands.resize(c + 1, Vec::new());
        }
        lands[c] = land
            .descendants()
            .filter(|n| n.has_tag_name("RARE"))
            .filter_map(|n| good_key(n.attribute("name")?))
            .collect();
    }
    let ocean = lands.get(2).cloned().unwrap_or_default();
    let (mut early, mut late, mut water) = (Vec::new(), Vec::new(), Vec::new());
    for (g, (_, _, drop, preq)) in goods.iter().enumerate().take(0x32).skip(6) {
        if !drop {
            continue;
        }
        let g = g as i32;
        if ocean.contains(&g) {
            water.extend(std::iter::repeat_n(g, if g == 6 { 10 } else { 1 }));
        } else if LATE_AGES.iter().any(|a| a.eq_ignore_ascii_case(preq)) {
            late.push(g);
        } else {
            early.push(g);
        }
    }
    let section = |style_key: &str, default_key: &str| {
        let find = |d: &'_ roxmltree::Document<'_>, k: &str| {
            d.root_element()
                .children()
                .find(|n| n.has_tag_name(k.trim_end()))
                .map(|n| n.range())
        };
        find(&style, style_key)
            .map(|r| (true, r))
            .or_else(|| find(&default, default_key).map(|r| (false, r)))
    };
    let mut sections = Vec::new();
    let mut pattern = 0;
    for (sk, dk) in [
        ("BONUSES", "BONUSES"),
        ("FISH ", "FISH"),
        ("GOODIES", "GOODIES"),
    ] {
        let mut rows = Vec::new();
        if let Some((in_style, range)) = section(sk, dk) {
            let doc = if in_style { &style } else { &default };
            let node = doc.descendants().find(|n| n.range() == range)?;
            for e in node.children().filter(|n| n.has_tag_name("BONUS")) {
                let attr = |k: &str| e.attribute(k).unwrap_or("");
                let num = |k: &str| e.attribute(k).map_or(-1, leading_int);
                let scaled = |k: &str| scale_number(attr(k), nations, xs, xs * ys, standard);
                let ty = attr("type");
                let (ty, kind) = match good_key(ty) {
                    Some(g) => (g, 0),
                    None if ty.eq_ignore_ascii_case("Random") => (NO_TYPE, 1),
                    None if ty.len() >= 5 && ty[..5].eq_ignore_ascii_case("Goody") => {
                        (GOODY_TYPE, 0)
                    }
                    None if ty.eq_ignore_ascii_case("Early") => (NO_TYPE, 2),
                    None if ty.eq_ignore_ascii_case("Late") => (NO_TYPE, 3),
                    None => continue,
                };
                pattern = match attr("pattern") {
                    "player" => 0,
                    "continent" => 1,
                    "world" => 2,
                    "nonplayer" => 3,
                    "corner" => 4,
                    _ => pattern,
                };
                rows.push(Row {
                    ty,
                    kind,
                    chance: num("chance"),
                    group: num("group"),
                    pattern,
                    saturate: num("saturate").max(0),
                    numrare: scaled("numrare")?,
                    player_keep_away: num("player_keep_away"),
                    player_stay_near: scaled("player_stay_near")?,
                    spacing: scaled("spacing")?.max(1),
                    group_spacing: scaled("group_spacing")?.max(1),
                    center_keep_away: scaled("center_keep_away")?,
                    center_stay_near: scaled("center_stay_near")?,
                    edge_keep_away: scaled("edge_keep_away")?,
                    edge_stay_near: scaled("edge_stay_near")?,
                    corner_keep_away: scaled("corner_keep_away")?,
                    corner_stay_near: scaled("corner_stay_near")?,
                });
            }
        }
        sections.push(rows);
    }
    Some(ResourceInputs {
        sections,
        early,
        late,
        water,
        goods: goods.iter().map(|g| g.1).collect(),
        lands,
    })
}

/// The tileset's `TERRAINGROUP` numbers `place_all` reads, for the style's
/// one tileset ([`fertility`]'s), and `num_tiles[0]`, its `BASELAND` count.
pub fn tileset_groups(root: &Path, tileset: &str) -> Option<TilesetGroups> {
    let text = std::fs::read_to_string(root.join("Data/tilesets.xml")).ok()?;
    let doc = roxmltree::Document::parse(&text).ok()?;
    let set = doc.descendants().find(|n| {
        n.has_tag_name("TILESET")
            && n.attribute("name")
                .is_some_and(|v| v.eq_ignore_ascii_case(tileset))
    })?;
    let group = set.children().find(|n| n.has_tag_name("TERRAINGROUP"))?;
    let value = |k: &str| {
        group
            .children()
            .find(|n| n.has_tag_name(k))
            .and_then(|n| n.attribute("value")?.trim().parse().ok())
            .unwrap_or(-1)
    };
    let count = |land: &str| {
        set.children()
            .find(|n| n.has_tag_name(land))
            .map_or(0, |l| {
                l.children().filter(|n| n.has_tag_name("BASE")).count() as i32
            })
    };
    set.children().find(|n| n.has_tag_name("BASELAND"))?;
    let base_tiles = count("BASELAND");
    Some(TilesetGroups {
        bush_clump_prob: value("BUSH_CLUMP_PROB"),
        mnt_rock_clump_prob: value("MOUNTAIN_ROCK_CLUMP_PROB"),
        mnt_fringe_tree_prob: value("MOUNTAIN_FRINGE_TREE_PROB"),
        base_tiles,
        coastal_tiles: count("COASTAL"),
        ocean_tiles: count("OCEAN"),
        forest_base: value("FOREST_BASE"),
        forest_growth_prob: value("FOREST_GROWTH_PROB"),
        mountain_base: value("MOUNTAIN_BASE"),
        mountain_growth_prob: value("MOUNTAIN_GROWTH_PROB"),
        coast_base: value("COAST_BASE"),
        coast_growth_prob: value("COAST_GROWTH_PROB"),
        riverbase: set
            .attribute("riverbase")
            .and_then(|v| v.trim().parse().ok())
            .unwrap_or(0),
        weatherbase: set
            .attribute("weatherbase")
            .and_then(|v| v.trim().parse().ok())
            .unwrap_or(-1),
    })
}

/// A [`crate::mountains`] template as `place_all` lays it: its tiles, the
/// cells holding them in first-appearance order of the tile scan (`mount_wx`
/// /`_wy`, `tx >> 2`), and its solid cells.
pub fn group_template(t: &sim::economy::gather::MountainTemplate) -> Template {
    let mut cells = Vec::new();
    for &(tx, ty) in &t.tiles {
        let c = (tx.div_euclid(4), ty.div_euclid(4));
        if !cells.contains(&c) {
            cells.push(c);
        }
    }
    Template {
        tiles: t.tiles.clone(),
        cells,
        solid: t.solid.clone(),
    }
}

/// Everything `place_all` reads from the install for `style_file` on an
/// `xs × ys` map: the groups, the sixteen templates, and the tileset's
/// numbers.
pub fn place_all_inputs(
    root: &Path,
    style_file: &str,
    xs: i32,
    ys: i32,
    map_style: i32,
) -> Option<Inputs> {
    let fert = fertility(root, style_file)?;
    place_all_inputs_of(root, style_file, &fert.tileset, xs, ys, map_style)
}

/// [`place_all_inputs`] on a named tileset of the style's: a style with
/// several `TILECHANCE`s draws one ([`tileset_before`]).
pub fn place_all_inputs_of(
    root: &Path,
    style_file: &str,
    tileset: &str,
    xs: i32,
    ys: i32,
    map_style: i32,
) -> Option<Inputs> {
    let templates = crate::mountains::templates(&crate::Install::new(root))
        .iter()
        .map(group_template)
        .collect();
    Some(Inputs {
        groups: terrain_groups(root, style_file, xs, ys, 1)?,
        templates,
        cliffs: cliff_templates(root)?,
        tileset: tileset_groups(root, tileset)?,
        map_style,
    })
}

/// A TGA's width and its pixels as `[byte 0, alpha]` of the engine's texel,
/// **top row first**: the uncompressed (2) and run-length (10) true-colour
/// kinds at 32 bits, which are all `terrain art/cliffs/` holds, each row
/// flipped when the descriptor's origin is the bottom (bit 5 clear). `None`
/// for any other. The engine's `PF_32` texel is RGBA, so the byte
/// `init_templates` reads first is the file's red, its byte 2 (BGRA): read
/// as byte 0, the blue, 4,365 of run1493's 58,081 start heights part by
/// one or two steps of 480/255, and as byte 2 none does (item 3890,
/// `docs/MAPGEN.md` §18.3).
pub fn tga_rows(bytes: &[u8]) -> Option<(i32, Vec<[u8; 2]>)> {
    let head = bytes.get(..18)?;
    let (kind, bpp, desc) = (head[2], head[16], head[17]);
    let w = usize::from(u16::from_le_bytes([head[12], head[13]]));
    let h = usize::from(u16::from_le_bytes([head[14], head[15]]));
    if bpp != 32 || !(kind == 2 || kind == 10) || head[1] != 0 {
        return None;
    }
    let mut at = 18 + usize::from(head[0]);
    let mut px = Vec::with_capacity(w * h);
    let texel = |at: &mut usize| -> Option<[u8; 2]> {
        let t = bytes.get(*at..*at + 4)?;
        *at += 4;
        Some([t[2], t[3]])
    };
    while px.len() < w * h {
        if kind == 2 {
            px.push(texel(&mut at)?);
            continue;
        }
        let c = *bytes.get(at)?;
        at += 1;
        let run = usize::from(c & 0x7f) + 1;
        if c & 0x80 != 0 {
            let t = texel(&mut at)?;
            px.extend(std::iter::repeat_n(t, run));
        } else {
            for _ in 0..run {
                px.push(texel(&mut at)?);
            }
        }
    }
    px.truncate(w * h);
    if desc & 0x20 == 0 {
        px = px.chunks(w).rev().flatten().copied().collect();
    }
    Some((w as i32, px))
}

/// **`CliffsOut::init_templates@008a71a0`**'s templates: every
/// `Data/Cliffs.xml` `CLIFFS/CLIFF` in document order, its `path` texture's
/// width the size index and its cell mask [`sim::mapgen::terrain_groups::cliff_cells`],
/// its `orientation` the facing (`docs/MAPGEN.md` §18.3).
pub fn cliff_templates(root: &Path) -> Option<Vec<CliffTemplate>> {
    let text = std::fs::read_to_string(root.join("Data/Cliffs.xml")).ok()?;
    let doc = roxmltree::Document::parse(&text).ok()?;
    let mut out = Vec::new();
    for e in doc
        .root_element()
        .children()
        .filter(|n| n.has_tag_name("CLIFFS"))
        .flat_map(|n| n.children())
        .filter(|n| n.has_tag_name("CLIFF"))
    {
        let path = e.attribute("path")?;
        let bytes = std::fs::read(root.join(path.trim_start_matches("./"))).ok()?;
        let (w, px) = tga_rows(&bytes)?;
        out.push(CliffTemplate {
            size: sim::mapgen::terrain_groups::cliff_size_index(w),
            facing: e.attribute("orientation").map_or(-1, leading_int),
            cells: sim::mapgen::terrain_groups::cliff_cells(w, &px),
            heights: sim::mapgen::cliffs::template_heights(&px),
        });
    }
    Some(out)
}

/// The draws of `Map::make` in a draw-site trace from `place_all` on: from
/// the first `Mountains::randomize_mountains` draw through the last
/// `World::compute_val@006b0350` draw of `compute_all_vals` (`docs/MAPGEN.md`
/// §2: `place_all`, its tail at 7861..7870, `place_resources` and the
/// values, with nothing drawing between them). Reads only that far. `None`
/// for a file that is not a trace, or whose setup path never reaches
/// `compute_all_vals`.
pub fn make_draws(path: &Path) -> io::Result<Option<Vec<SetupDraw>>> {
    use crate::trace::{IMAGE_BASE, RVA_GAME_RANDOM};
    use std::io::Read;
    let mut r = BufReader::with_capacity(1 << 16, std::fs::File::open(path)?);
    let mut rec = [0u8; 32];
    if r.read_exact(&mut rec).is_err() || &rec[..4] != b"RONT" {
        return Ok(None);
    }
    crate::trace::log::streamed("setup", path, &rec);
    let word = |b: &[u8; 32], i: usize| u32::from_le_bytes([b[i], b[i + 1], b[i + 2], b[i + 3]]);
    let base = word(&rec, 8);
    let norm = |va: u32| va.wrapping_sub(base).wrapping_add(IMAGE_BASE);
    let mut out = Vec::new();
    while r.read_exact(&mut rec).is_ok() {
        match word(&rec, 0) {
            2 => return Ok(None),
            1 | 3 if norm(word(&rec, 8)) == IMAGE_BASE + RVA_GAME_RANDOM => {
                let site = norm(word(&rec, 4));
                let val = (0x006b_0350..0x006b_07f0).contains(&site);
                if !val && out.last().is_some_and(|&(s, _)| COMPUTE_VAL.contains(&s)) {
                    return Ok(Some(out));
                }
                if !out.is_empty() || (0x0089_ca70..0x0089_cb50).contains(&site) {
                    out.push((site, word(&rec, 12)));
                }
            }
            _ => {}
        }
    }
    Ok(out
        .last()
        .is_some_and(|&(s, _)| COMPUTE_VAL.contains(&s))
        .then_some(out))
}

/// `World::compute_val@006b0350`'s extent: the values' draw site.
const COMPUTE_VAL: std::ops::Range<u32> = 0x006b_0350..0x006b_07f0;

/// A [`make_draws`] segment up to the values: through `place_resources`, to
/// the first `World::compute_val` draw.
pub fn resources_part(seg: &[SetupDraw]) -> &[SetupDraw] {
    let end = seg
        .iter()
        .position(|&(s, _)| COMPUTE_VAL.contains(&s))
        .unwrap_or(seg.len());
    &seg[..end]
}

/// **`LandData::make`** of each `Land` record (`docs/MAPGEN.md` §9):
/// `rules.xml`'s `LANDS`, in file order, each `MAKE` slot's `type` as its
/// `TypeIndex` — `Food` 0, `Timber` 1, `Wealth` 2, `Knowledge` 3, `Metal` 4,
/// `Oil` 5 (the `enums/TypeIndex.txt` values) and `none` `TYPE_NONE` (−1).
/// `None` for a land with other than four slots, or a type outside these.
pub fn land_makes(root: &Path) -> Option<sim::mapgen::map_values::LandMakes> {
    let text = std::fs::read_to_string(root.join("Data/rules.xml")).ok()?;
    let doc = roxmltree::Document::parse(&text).ok()?;
    let lands = doc.descendants().find(|n| n.has_tag_name("LANDS"))?;
    lands
        .children()
        .filter(|n| n.has_tag_name("LAND"))
        .map(|land| {
            let slots: Vec<i32> = land
                .children()
                .filter(|n| n.has_tag_name("MAKE"))
                .map(|m| match m.attribute("type")?.trim() {
                    "Food" => Some(0),
                    "Timber" => Some(1),
                    "Wealth" => Some(2),
                    "Knowledge" => Some(3),
                    "Metal" => Some(4),
                    "Oil" => Some(5),
                    "none" => Some(-1),
                    _ => None,
                })
                .collect::<Option<_>>()?;
            slots.try_into().ok()
        })
        .collect()
}

/// **`Map::sea_map`**, as `Map::init_map_data@0069f250` reads it: the
/// style's `MAP/SEA_MAP` `value`, −1 (`Map::Map@006a06e0`'s) when the
/// style has none (`docs/MAPGEN.md` §10). `None` when the file is missing
/// or the value is not a number.
pub fn sea_map(root: &Path, style_file: &str) -> Option<i32> {
    let text = std::fs::read_to_string(root.join(format!("mapstyles/{style_file}"))).ok()?;
    let doc = roxmltree::Document::parse(&text).ok()?;
    match doc.descendants().find(|n| n.has_tag_name("SEA_MAP")) {
        Some(n) => n.attribute("value")?.trim().parse().ok(),
        None => Some(-1),
    }
}

/// **The style's six territory limits**, as `Map::init_map_data@0069f250`
/// reads them (lines 552–792 of the export; item 4196): each of
/// `PLAYER_TERRITORY_{BASE,CIVIC,CITY}_HARD_LIMIT` and
/// `COLONIZED_TERRITORY_{BASE,CIVIC,CITY}_HARD_LIMIT` the file names
/// writes its own `Map` field (`player_territory_limit{,_civic,_city}`,
/// `colonized_territory_limit{,_civic,_city}`), and one it does not name
/// leaves the field on the rules' `TERRITORY_LIMIT_*`. In that order;
/// `None` for a tag the file does not carry. Nile Delta and Sea Power name
/// the player triple (48/8/8), New World all six (44/4/4, 32/4/4); no
/// other shipped style names any.
pub fn territory_limits(root: &Path, style_file: &str) -> Option<[Option<i32>; 6]> {
    let text = std::fs::read_to_string(root.join(format!("mapstyles/{style_file}"))).ok()?;
    let doc = roxmltree::Document::parse(&text).ok()?;
    let tag = |name: &str| {
        doc.descendants()
            .find(|n| n.has_tag_name(name))
            .and_then(|n| n.attribute("value")?.trim().parse().ok())
    };
    Some([
        tag("PLAYER_TERRITORY_BASE_HARD_LIMIT"),
        tag("PLAYER_TERRITORY_CIVIC_HARD_LIMIT"),
        tag("PLAYER_TERRITORY_CITY_HARD_LIMIT"),
        tag("COLONIZED_TERRITORY_BASE_HARD_LIMIT"),
        tag("COLONIZED_TERRITORY_CIVIC_HARD_LIMIT"),
        tag("COLONIZED_TERRITORY_CITY_HARD_LIMIT"),
    ])
}

/// **`Map::river_thresh`**, as `Map::init_map_data@0069f250` reads it:
/// `RIVER_THRESHOLD`'s `value` in the style, else in `default.xml`, else
/// `Map::Map@006a06e0`'s 30 (`docs/MAPGEN.md` §10). `None` when a file is
/// missing or a value is not a number.
pub fn river_thresh(root: &Path, style_file: &str) -> Option<i32> {
    let mut thresh = sim::mapgen::map_rivers::RIVER_THRESH_UNSET;
    for file in ["default.xml", style_file] {
        let text = std::fs::read_to_string(root.join(format!("mapstyles/{file}"))).ok()?;
        let doc = roxmltree::Document::parse(&text).ok()?;
        if let Some(n) = doc
            .descendants()
            .find(|n| n.has_tag_name("RIVER_THRESHOLD"))
        {
            thresh = n.attribute("value")?.trim().parse().ok()?;
        }
    }
    Some(thresh)
}

/// **The `RIVER` elements `Map::make_rivers@00692fb0` hands to
/// `make_riverlist`**: those of the style's `RIVERLIST` when it has one,
/// even empty, else `default.xml`'s (`docs/MAPGEN.md` §10), each attribute
/// as `XMLElement::get_attrib_num` reads it — the leading integer, so
/// `"12 SCALE"` is 12 and `make_rivers` does the scaling, −1 when absent.
/// `None` when a file is missing or neither has a `RIVERLIST`.
pub fn river_list(root: &Path, style_file: &str) -> Option<Vec<sim::mapgen::map_rivers::River>> {
    for file in [style_file, "default.xml"] {
        let text = std::fs::read_to_string(root.join(format!("mapstyles/{file}"))).ok()?;
        let doc = roxmltree::Document::parse(&text).ok()?;
        if let Some(n) = doc.descendants().find(|n| n.has_tag_name("RIVERLIST")) {
            let num = |r: &roxmltree::Node, a: &str| r.attribute(a).map_or(-1, leading_int);
            return Some(
                n.children()
                    .filter(|c| c.has_tag_name("RIVER"))
                    .map(|r| sim::mapgen::map_rivers::River {
                        start_range: num(&r, "start_range"),
                        end_range: num(&r, "end_range"),
                        river_length: num(&r, "river_length"),
                        river_min_length: num(&r, "river_min_length"),
                        river_valley: num(&r, "river_valley"),
                        river_wide: num(&r, "river_wide"),
                        river_med: num(&r, "river_med"),
                        river_twist: num(&r, "river_twist"),
                        river_flags: num(&r, "river_flags"),
                    })
                    .collect(),
            );
        }
    }
    None
}

/// Every stock style's `SEA_MAP` under the install's `mapstyles/`, −1 for
/// a style without one.
pub fn sea_maps(root: &Path) -> Option<std::collections::BTreeSet<i32>> {
    std::fs::read_dir(root.join("mapstyles"))
        .ok()?
        .filter_map(|e| e.ok()?.file_name().into_string().ok())
        .filter(|n| n.ends_with(".xml"))
        .map(|n| sea_map(root, &n))
        .collect()
}

/// **The `Map` fields Great Lakes' mask reads** (`docs/MAPGEN.md` §5,
/// `sim::mapgen::map_lakes::LakeStyle`), as `Map::Map@006a06e0` and the two
/// `Map::init_map_data@0069f250` calls leave them: `AVOID_CENTER`,
/// `AVOID_CONTINENT` (at least `rules.xml`'s `MIN_CONTINENT_SPACING`) and
/// `AVOID_EDGE_0..3` from `default.xml`, then the style's file over them,
/// each `scalevalue` through [`scale_number`]. `base_edge` is the lobby's
/// draw, `start_land` unit type 349's `max_range` quartered and rounded up,
/// and the allowance [`overage_allowance`]'s. `None` when a file is
/// missing or a value takes the float path.
pub fn lake_style(
    root: &Path,
    style_file: &str,
    (xs, ys, nations, map_size): (i32, i32, i32, i64),
    base_edge: i32,
    max_range_349: i32,
) -> Option<sim::mapgen::map_lakes::LakeStyle> {
    let standard = standard_map_size(root)?;
    let rules = std::fs::read_to_string(root.join("Data/rules.xml")).ok()?;
    let rules = roxmltree::Document::parse(&rules).ok()?;
    let spacing = leading_int(
        rules
            .descendants()
            .find(|n| n.has_tag_name("MIN_CONTINENT_SPACING"))?
            .attribute("value")?,
    );
    let (mut center, mut continent, mut edge) = (0xc, 6, [0; 4]);
    for file in ["default.xml", style_file] {
        let text = std::fs::read_to_string(root.join(format!("mapstyles/{file}"))).ok()?;
        let doc = roxmltree::Document::parse(&text).ok()?;
        let scaled = |tag: &str| -> Option<Option<i32>> {
            match doc.descendants().find(|n| n.has_tag_name(tag)) {
                None => Some(None),
                Some(n) => Some(Some(scale_number(
                    n.attribute("scalevalue")?,
                    nations,
                    xs,
                    xs * ys,
                    standard,
                )?)),
            }
        };
        if let Some(v) = scaled("AVOID_CENTER")? {
            center = v;
        }
        if let Some(v) = scaled("AVOID_CONTINENT")? {
            continent = v.max(spacing);
        }
        for (i, e) in edge.iter_mut().enumerate() {
            if let Some(v) = scaled(&format!("AVOID_EDGE_{i}"))? {
                *e = v;
            }
        }
    }
    let q = max_range_349 >> 2;
    Some(sim::mapgen::map_lakes::LakeStyle {
        avoid_center: center,
        avoid_continent: continent,
        avoid_edge: edge,
        base_edge,
        standard,
        start_land: if max_range_349 & 3 == 0 { q } else { q + 1 },
        overage_allowance: overage_allowance(map_size),
    })
}

/// **`Map::get_player_overage@0068b280`**'s nations per map size:
/// Tiny and Small 2, then 3, 4, 6, and 8 past them.
pub fn overage_allowance(map_size: i64) -> i32 {
    match map_size {
        0 | 1 => 2,
        2 => 3,
        3 => 4,
        4 => 6,
        _ => 8,
    }
}

/// `base_edge`, when the style leaves it −1: `Map::make`'s `r % 4`, the
/// setup path's last draw before `map.cpp` 7805, recovered from the seed
/// that draw left (`docs/MAPGEN.md` §4).
pub fn base_edge_before(seed_7805: u32) -> i32 {
    ((((seed_7805 & 0xffff) * 0xffff) >> 16) % 4) as i32
}

/// The `make_continents` segment of a Great Lakes setup path: from its
/// first `MapGreatLakes::make_continents` draw, every draw whose site is
/// that function, `Map::grow_region`, `Map::large_stamp` or
/// `Map::grow_valid` (`docs/MAPGEN.md` §5), up to the first that is none.
pub fn lakes_part(setup: &[SetupDraw]) -> &[SetupDraw] {
    let gl = 0x0069_9e40..0x0069_a650;
    let growers = 0x0069_c600..0x0069_d3f0;
    let Some(from) = setup.iter().position(|(s, _)| gl.contains(s)) else {
        return &[];
    };
    let len = setup[from..]
        .iter()
        .position(|(s, _)| !gl.contains(s) && !growers.contains(s))
        .unwrap_or(setup.len() - from);
    &setup[from..from + len]
}

/// The `make_continents` segment of an East Indies setup path: from its
/// first `MapEastIndies::make_continents` draw, every draw whose site is
/// that function, `Map::grow_region`, `Map::large_stamp` or
/// `Map::grow_valid` (`docs/MAPGEN.md` §5), up to the first that is none.
pub fn islands_part(setup: &[SetupDraw]) -> &[SetupDraw] {
    let ei = 0x0069_7540..0x0069_7dd0;
    let growers = 0x0069_c600..0x0069_d3f0;
    let Some(from) = setup.iter().position(|(s, _)| ei.contains(s)) else {
        return &[];
    };
    let len = setup[from..]
        .iter()
        .position(|(s, _)| !ei.contains(s) && !growers.contains(s))
        .unwrap_or(setup.len() - from);
    &setup[from..from + len]
}

/// The `make_continents` segment of a Southwest Mesa setup path: every
/// draw whose site is `MapSouthwestMesa::make_continents@0069bb20`
/// (`docs/MAPGEN.md` §5, item 3869), which calls no drawing function, from
/// the first to the first that is not.
pub fn mesa_part(setup: &[SetupDraw]) -> &[SetupDraw] {
    let mesa = 0x0069_bb20..0x0069_bf70;
    let Some(from) = setup.iter().position(|(s, _)| mesa.contains(s)) else {
        return &[];
    };
    let len = setup[from..]
        .iter()
        .position(|(s, _)| !mesa.contains(s))
        .unwrap_or(setup.len() - from);
    &setup[from..from + len]
}

/// The `make_continents` segment of an Old World setup path: every draw
/// whose site is `MapOldWorld::make_continents@0069c0e0` (`docs/MAPGEN.md`
/// §25, item 3944), Great Sahara's listing at another address, from the
/// first to the first that is not.
pub fn old_world_part(setup: &[SetupDraw]) -> &[SetupDraw] {
    let ow = 0x0069_c0e0..0x0069_c260;
    let Some(from) = setup.iter().position(|(s, _)| ow.contains(s)) else {
        return &[];
    };
    let len = setup[from..]
        .iter()
        .position(|(s, _)| !ow.contains(s))
        .unwrap_or(setup.len() - from);
    &setup[from..from + len]
}

/// The `make_continents` segment of an Amazon Basin setup path: every draw
/// whose site is `MapAmazonBasin::make_continents@0069be00`
/// (`docs/MAPGEN.md` §26, item 3945), Great Sahara's listing at another
/// address, from the first to the first that is not.
pub fn amazon_basin_part(setup: &[SetupDraw]) -> &[SetupDraw] {
    let ab = 0x0069_be00..0x0069_bf70;
    let Some(from) = setup.iter().position(|(s, _)| ab.contains(s)) else {
        return &[];
    };
    let len = setup[from..]
        .iter()
        .position(|(s, _)| !ab.contains(s))
        .unwrap_or(setup.len() - from);
    &setup[from..from + len]
}

/// The `make_continents` segment of a Himalayas setup path: every draw
/// whose site is `MapHimalayas::make_continents@0069bc90` (`docs/MAPGEN.md`
/// §27, item 3946), Great Sahara's listing at another address, from the
/// first to the first that is not.
pub fn himalayas_part(setup: &[SetupDraw]) -> &[SetupDraw] {
    let hi = 0x0069_bc90..0x0069_be00;
    let Some(from) = setup.iter().position(|(s, _)| hi.contains(s)) else {
        return &[];
    };
    let len = setup[from..]
        .iter()
        .position(|(s, _)| !hi.contains(s))
        .unwrap_or(setup.len() - from);
    &setup[from..from + len]
}

/// The `make_continents` segment of a Mediterranean setup path: from its
/// first `MapMediterranean::make_continents@0069add0` draw, every draw whose
/// site is that function, `Map::grow_region`, `Map::large_stamp` or
/// `Map::grow_valid` (`docs/MAPGEN.md` §29, item 3948), up to the first that
/// is none.
pub fn mediterranean_part(setup: &[SetupDraw]) -> &[SetupDraw] {
    let me = 0x0069_add0..0x0069_b650;
    let growers = 0x0069_c600..0x0069_d3f0;
    let Some(from) = setup.iter().position(|(s, _)| me.contains(s)) else {
        return &[];
    };
    let len = setup[from..]
        .iter()
        .position(|(s, _)| !me.contains(s) && !growers.contains(s))
        .unwrap_or(setup.len() - from);
    &setup[from..from + len]
}

/// The `make_continents` segment of an African Watering Hole setup path:
/// from its first `MapAfricanWateringHole::make_continents@0069b650` draw,
/// every draw whose site is that function, `Map::grow_region`,
/// `Map::large_stamp` or `Map::grow_valid` (`docs/MAPGEN.md` §28, item
/// 3947), up to the first that is none.
pub fn watering_hole_part(setup: &[SetupDraw]) -> &[SetupDraw] {
    let awh = 0x0069_b650..0x0069_bb20;
    let growers = 0x0069_c600..0x0069_d3f0;
    let Some(from) = setup.iter().position(|(s, _)| awh.contains(s)) else {
        return &[];
    };
    let len = setup[from..]
        .iter()
        .position(|(s, _)| !awh.contains(s) && !growers.contains(s))
        .unwrap_or(setup.len() - from);
    &setup[from..from + len]
}

/// The `make_continents` segment of an Australian Outback setup path:
/// from its first `MapAustralianOutback::make_continents@0069a650` draw,
/// every draw whose site is that function, `Map::grow_region`,
/// `Map::large_stamp` or `Map::grow_valid` (`docs/MAPGEN.md` §30, item
/// 3949), up to the first that is none.
pub fn outback_part(setup: &[SetupDraw]) -> &[SetupDraw] {
    let ao = 0x0069_a650..0x0069_add0;
    let growers = 0x0069_c600..0x0069_d3f0;
    let Some(from) = setup.iter().position(|(s, _)| ao.contains(s)) else {
        return &[];
    };
    let len = setup[from..]
        .iter()
        .position(|(s, _)| !ao.contains(s) && !growers.contains(s))
        .unwrap_or(setup.len() - from);
    &setup[from..from + len]
}

/// The `make_continents` segment of a New World setup path: from its
/// first `MapNewWorld::make_continents@006984d0` draw, every draw whose
/// site is that function, `Map::grow_region`, `Map::large_stamp` or
/// `Map::grow_valid` (`docs/MAPGEN.md` §31, item 3950), up to the first
/// that is none.
pub fn new_world_part(setup: &[SetupDraw]) -> &[SetupDraw] {
    let nw = 0x0069_84d0..0x0069_8b60;
    let growers = 0x0069_c600..0x0069_d3f0;
    let Some(from) = setup.iter().position(|(s, _)| nw.contains(s)) else {
        return &[];
    };
    let len = setup[from..]
        .iter()
        .position(|(s, _)| !nw.contains(s) && !growers.contains(s))
        .unwrap_or(setup.len() - from);
    &setup[from..from + len]
}

/// The `make_continents` segment of a Sea Power setup path: from its
/// first `MapSeaPower::make_continents@00696080` draw, every draw whose
/// site is that function, `Map::grow_region`, `Map::large_stamp` or
/// `Map::grow_valid` (`docs/MAPGEN.md` §33, item 3952), up to the first that
/// is none.
pub fn sea_power_part(setup: &[SetupDraw]) -> &[SetupDraw] {
    let sp = 0x0069_6080..0x0069_6640;
    let growers = 0x0069_c600..0x0069_d3f0;
    let Some(from) = setup.iter().position(|(s, _)| sp.contains(s)) else {
        return &[];
    };
    let len = setup[from..]
        .iter()
        .position(|(s, _)| !sp.contains(s) && !growers.contains(s))
        .unwrap_or(setup.len() - from);
    &setup[from..from + len]
}

/// The `make_continents` segment of a Nile Delta setup path: from its
/// first `MapNileDelta::make_continents@00695bf0` draw, every draw whose
/// site is that function, `Map::grow_region`, `Map::large_stamp` or
/// `Map::grow_valid` (`docs/MAPGEN.md` §34, item 3953), up to the first
/// that is none.
pub fn nile_delta_part(setup: &[SetupDraw]) -> &[SetupDraw] {
    let nd = 0x0069_5bf0..0x0069_6080;
    let growers = 0x0069_c600..0x0069_d3f0;
    let Some(from) = setup.iter().position(|(s, _)| nd.contains(s)) else {
        return &[];
    };
    let len = setup[from..]
        .iter()
        .position(|(s, _)| !nd.contains(s) && !growers.contains(s))
        .unwrap_or(setup.len() - from);
    &setup[from..from + len]
}

/// The `make_continents` segment of a British Isles setup path: from its
/// first `MapBritishIsles::make_continents@00695130` draw, every draw whose
/// site is that function, `Map::grow_region`, `Map::large_stamp`,
/// `Map::grow_valid` or `Map::place_start_in_region@0068ac00`
/// (`docs/MAPGEN.md` §37, item 4211), up to the first that is none.
pub fn british_isles_part(setup: &[SetupDraw]) -> &[SetupDraw] {
    let bi = 0x0069_5130..0x0069_5bf0;
    let growers = 0x0069_c600..0x0069_d3f0;
    let starts = 0x0068_ac00..0x0068_ae50;
    let Some(from) = setup.iter().position(|(s, _)| bi.contains(s)) else {
        return &[];
    };
    let len = setup[from..]
        .iter()
        .position(|(s, _)| !bi.contains(s) && !growers.contains(s) && !starts.contains(s))
        .unwrap_or(setup.len() - from);
    &setup[from..from + len]
}

/// The `make_continents` segment of a Warring States setup path: from its
/// first `MapWarringStates::make_continents@00698b60` draw, every draw whose
/// site is that function, `Map::grow_region`, `Map::large_stamp`,
/// `Map::grow_valid` or `Map::fill_cont@0068a960` (`docs/MAPGEN.md` §37,
/// item 4211), up to the first that is none.
pub fn warring_states_part(setup: &[SetupDraw]) -> &[SetupDraw] {
    let ws = 0x0069_8b60..0x0069_9e40;
    let growers = 0x0069_c600..0x0069_d3f0;
    let fill = 0x0068_a960..0x0068_ac00;
    let Some(from) = setup.iter().position(|(s, _)| ws.contains(s)) else {
        return &[];
    };
    let len = setup[from..]
        .iter()
        .position(|(s, _)| !ws.contains(s) && !growers.contains(s) && !fill.contains(s))
        .unwrap_or(setup.len() - from);
    &setup[from..from + len]
}

/// The `make_continents` segment of a Colonial Powers setup path: from
/// its first `MapColonialPowers::make_continents@00697dd0` draw, every
/// draw whose site is that function, `Map::grow_region`,
/// `Map::large_stamp` or `Map::grow_valid` (`docs/MAPGEN.md` §32, item
/// 3951), up to the first that is none.
pub fn colonial_part(setup: &[SetupDraw]) -> &[SetupDraw] {
    let cp = 0x0069_7dd0..0x0069_84d0;
    let growers = 0x0069_c600..0x0069_d3f0;
    let Some(from) = setup.iter().position(|(s, _)| cp.contains(s)) else {
        return &[];
    };
    let len = setup[from..]
        .iter()
        .position(|(s, _)| !cp.contains(s) && !growers.contains(s))
        .unwrap_or(setup.len() - from);
    &setup[from..from + len]
}

/// The `place_all` prefix of a [`make_draws`] segment: up to its first
/// draw of the tail — `TerrainGroups::nubify_forest@006a93b0` or, when no
/// run of forest draws one (Great Lakes' team lobby), the first
/// `change_*_base` (to `fix_transitions@006a9f70`).
pub fn place_all_part(seg: &[SetupDraw]) -> &[SetupDraw] {
    let end = seg
        .iter()
        .position(|&(s, _)| (0x006a_93b0..0x006a_9f70).contains(&s))
        .unwrap_or(seg.len());
    &seg[..end]
}

#[cfg(test)]
mod tests {
    use super::mesa::{MesaAt894, MesaLobby, regions_of};
    use super::*;
    use crate::diff::MAPGEN;
    use sim::combat::Rng;
    use sim::mapgen::adler_rewrite;
    use sim::mapgen::map_resources::place_resources;
    use sim::mapgen::map_rivers::{Phase, make_rivers};
    use sim::mapgen::map_values::{adjust_for_blocking, compute_all_vals};
    use sim::mapgen::terrain_groups::{
        Draws, change_bases, check_player_forest, nubify_forest, place_all,
    };
    use sim::mapgen::terrain_init::{
        HalfLand, PART4_LEN, PART4_SEA_MAP_AT, Unported, WORLD_SEA_MAP_BEFORE, coord, coord_flags,
        sea_map_after_make, terrain_init_without_heights,
    };
    use sim::mapgen::{
        Fractal, MapGrid, Regions, fertile_partitions, great_sahara_make_continents,
    };
    // Each cache below is read by many tests of one process: `Shared`
    // credits every reader with the fill's fixture requests (item 4216).
    use crate::testenv::Shared;

    mod east_west;

    /// [`super::mesa`]'s chain on a kept file: `None` when its setup trace
    /// does not reach 7805.
    fn southwest_mesa_at_7859(root: &Path, g: &StartGrid) -> Option<(MapGrid, Draws)> {
        Some(super::mesa::southwest_mesa_at_7859(
            root,
            &MesaLobby::of(g)?,
        ))
    }

    fn southwest_mesa_at_7927(root: &Path, g: &StartGrid) -> Option<(MapGrid, Draws)> {
        Some(super::mesa::southwest_mesa_at_7927(
            root,
            &MesaLobby::of(g)?,
        ))
    }

    fn southwest_mesa_at_7945(root: &Path, g: &StartGrid) -> Option<(MapGrid, Draws)> {
        Some(super::mesa::southwest_mesa_at_7945(
            root,
            &MesaLobby::of(g)?,
        ))
    }

    fn southwest_mesa_at_894(root: &Path, g: &StartGrid) -> Option<MesaAt894> {
        Some(super::mesa::southwest_mesa_at_894(root, &MesaLobby::of(g)?))
    }

    /// Every kept dump's [`StartGrid`], read once for the tests below: the
    /// archive's files whose preamble carries the setup trace. `None` on a
    /// machine without the archive.
    fn archive() -> Option<&'static [(String, StartGrid)]> {
        static ALL: Shared<Option<Vec<(String, StartGrid)>>> = Shared::new();
        ALL.get_or_init(|| {
            let names = filed_names(|n| n.starts_with("gamelog") && n.ends_with(".txt"))?;
            let paths: Vec<(String, String)> = names
                .into_iter()
                .filter_map(|n| Some((crate::testenv::dump(&n)?, n)))
                .collect();
            let chunk = paths.len().div_ceil(4).max(1);
            let mut out: Vec<(String, StartGrid)> = std::thread::scope(|s| {
                let hands: Vec<_> = paths
                    .chunks(chunk)
                    .map(|part| {
                        s.spawn(move || {
                            part.iter()
                                .filter_map(|(p, n)| {
                                    let head = start_head(Path::new(p)).ok()??;
                                    Some((n.clone(), start_grid(&head)))
                                })
                                .collect::<Vec<_>>()
                        })
                    })
                    .collect();
                hands
                    .into_iter()
                    .flat_map(|h| h.join().expect("a sweep thread"))
                    .collect()
            });
            out.sort_by(|a, b| a.0.cmp(&b.0));
            Some(out)
        })
        .as_deref()
    }

    /// The records from `setup.cpp` 1240 on: the checkpoints after which the
    /// setup path writes no cell (`docs/MAPGEN.md` §3).
    fn after_setup(g: &StartGrid) -> &[(String, i64, u32, [u32; 16])] {
        let from = g
            .checksums
            .iter()
            .position(|(f, l, _, _)| f == "setup.cpp" && *l == 1240)
            .unwrap_or(g.checksums.len());
        &g.checksums[from..]
    }

    /// **§3's identity, pinned** (item 3776): on every kept file whose
    /// setup trace reaches `setup.cpp` 1240 and whose head holds a start
    /// grid, the packed grid's Adler-32 is part 5 of every record from 1240
    /// on. A file that parts is named with its cell count and both sums;
    /// the file count is a floor at [`MAPGEN`]'s.
    #[test]
    fn the_cell_part_is_the_packed_start_dump() {
        let Some(all) = archive() else {
            eprintln!("skipped: no kept dumps on this machine");
            return;
        };
        let mut both = 0;
        let mut parted = Vec::new();
        for (name, g) in all {
            let (Some(cells), false) = (&g.cells, after_setup(g).is_empty()) else {
                continue;
            };
            assert_eq!(g.unnamed, 0, "{name}: a cell names no `land_key` terrain");
            both += 1;
            let ours = cell_part(cells);
            if let Some((f, l, _, p)) = after_setup(g).iter().find(|(_, _, _, p)| p[5] != ours) {
                parted.push(format!(
                    "{name}: {} cells, ours {ours} against {} at {f} {l}",
                    cells.len(),
                    p[5]
                ));
            }
        }
        assert!(
            parted.is_empty(),
            "{} of {both} files part:\n{}",
            parted.len(),
            parted.join("\n")
        );
        // A floor, not a count: every capture a lane files moves `both`,
        // and none of them should turn this red (parked 3776b).
        assert!(
            both >= MAPGEN.checksum_of && MAPGEN.checksum == MAPGEN.checksum_of,
            "{both} files carry both, under the pinned {} of {}: a kept dump \
             went missing, or the pin moved",
            MAPGEN.checksum,
            MAPGEN.checksum_of
        );
    }

    /// **Great Sahara's mask at `map.cpp` 7807** (`docs/MAPGEN.md` §5, §15
    /// step 1): from the seed the trace prints at 7805, the port's four draws
    /// land on 7807's seed, its start ring on part 2 and its grid on part 5,
    /// on every Great Sahara file that carries both checkpoints. The files
    /// reduce to the generator runs §2 lists — 2 and 3 nations on one seed.
    #[test]
    fn great_sahara_s_mask_is_the_traced_7807() {
        let Some(all) = archive() else {
            eprintln!("skipped: no kept dumps on this machine");
            return;
        };
        let mut files = 0;
        let mut runs = std::collections::BTreeSet::new();
        for (name, g) in all.iter().filter(|(_, g)| g.style == 7) {
            let (Some(before), Some(after)) = (g.at("map.cpp", 7805), g.at("map.cpp", 7807)) else {
                continue;
            };
            assert!(g.xs > 0 && g.nations > 0, "{name}: no grid size or nations");
            let mut grid = MapGrid::new(g.xs, g.ys);
            let mut rng = Rng::new(before.2);
            great_sahara_make_continents(&mut grid, g.nations, &mut rng);
            let ours = (rng.seed, grid.start_part(), grid.cell_part());
            let theirs = (after.2, after.3[2], after.3[5]);
            assert_eq!(
                ours, theirs,
                "{name}: (seed, part 2, part 5) at 7807, ours against theirs; \
                 {} nations on {}×{}, starts {:?} {:?}",
                g.nations, g.xs, g.ys, grid.starts[0].list, grid.starts[1].list
            );
            files += 1;
            runs.insert((before.2, g.nations, g.xs));
        }
        eprintln!("7807: {files} Great Sahara files, generator runs {runs:?}");
        let pinned = MAPGEN
            .styles
            .iter()
            .find(|s| s.map == "GreatSahara")
            .expect("MAPGEN's GreatSahara row");
        assert_eq!(
            pinned.ported, GREAT_SAHARA_CHECKED,
            "a Great Sahara phase was ported or lost: re-pin `floors::MAPGEN` \
             and the handoff's `Mapgen:` line"
        );
        assert!(
            files > 0 && runs.len() >= 2,
            "the 7807 check reached {files} files and {} generator runs",
            runs.len()
        );
    }

    /// **Great Sahara's zero-draw passes, 7835 to 7854** (`docs/MAPGEN.md`
    /// §6, §15 step 2): from 7807's grid, `Map::make`'s next four
    /// checkpoints, each against every Great Sahara file that carries them,
    /// in order, so the first that parts names its pass — 7835 after
    /// `Regions::clear_all`, `find_all` and `fix_diag_land`; 7843 after
    /// `make_coastlines`; 7846 after the region pair again; 7854 after
    /// `fill_fertile` over `Fractal::init` on the world seed and the
    /// tileset's partitions, read from the install. No draw: the seed must
    /// hold at 7807's through all four.
    #[test]
    fn great_sahara_s_zero_draw_passes_are_the_traced_7835_to_7854() {
        let Some(all) = archive() else {
            eprintln!("skipped: no kept dumps on this machine");
            return;
        };
        let Some(root) = crate::testenv::install_root() else {
            eprintln!("skipped: no install on this machine");
            return;
        };
        let fert = fertility(Path::new(&root), "SAHARA.xml").expect("SAHARA.xml's one tileset");
        let partitions = fertile_partitions(&fert.baseland);
        let mut files = 0;
        for (name, g) in all.iter().filter(|(_, g)| g.style == 7) {
            let Some(before) = g.at("map.cpp", 7805) else {
                continue;
            };
            let marks: Vec<_> = [7807, 7835, 7843, 7846, 7854]
                .iter()
                .map(|&l| g.at("map.cpp", l))
                .collect();
            if marks.iter().any(Option::is_none) {
                continue;
            }
            let mut grid = MapGrid::new(g.xs, g.ys);
            let mut rng = Rng::new(before.2);
            great_sahara_make_continents(&mut grid, g.nations, &mut rng);
            let mut regions = Regions::default();
            let check = |grid: &MapGrid, line: i64, pass: &str| {
                let (_, _, seed, p) = g.at("map.cpp", line).expect("checked above");
                assert_eq!(
                    (rng.seed, grid.start_part(), grid.cell_part()),
                    (*seed, p[2], p[5]),
                    "{name}: (seed, part 2, part 5) at {line}, after {pass}, ours against theirs"
                );
            };
            regions.clear_all(&mut grid);
            regions.find_all(&mut grid);
            grid.fix_diag_land();
            check(&grid, 7835, "the regions and fix_diag_land");
            grid.make_coastlines();
            check(&grid, 7843, "make_coastlines");
            regions.clear_all(&mut grid);
            regions.find_all(&mut grid);
            check(&grid, 7846, "the regions again");
            let fractal = Fractal::init(g.xs, g.ys, fert.clump_factor, 0, g.seed as u32);
            grid.fill_fertile(&fractal, &partitions);
            check(&grid, 7854, "fill_fertile");
            files += 1;
        }
        eprintln!("7835..7854: {files} Great Sahara files, tileset {fert:?}");
        assert!(files > 0, "the 7854 check reached no file");
    }

    /// **`find_all`'s labels on every start grid** (`docs/MAPGEN.md` §6):
    /// a start dump's `region` is the last region pair's (7927 → 7937) on
    /// every cell but the half-land, whose `region` `Terrain::mark_halfwater`
    /// writes after it. Relabelling the dumped cells with
    /// [`Regions::find_all`] gives every cell back whole — `region2`
    /// included — on every start grid but [`HALF_LAND_REORDERS`]'s, where a
    /// half-land row that was open water at 7937 puts an island ahead of
    /// another in the scan and swaps land regions 1 and 2. The dump cannot
    /// say which half-land cells were land at 7937, so those two are named,
    /// and any other file that parts fails.
    #[test]
    fn find_all_relabels_every_start_grid() {
        let Some(all) = archive() else {
            eprintln!("skipped: no kept dumps on this machine");
            return;
        };
        let mut checked = 0;
        let mut parted = Vec::new();
        let mut styles = std::collections::BTreeMap::new();
        for (name, g) in all {
            let Some(cells) = &g.cells else { continue };
            if g.xs * g.ys != cells.len() as i32 {
                continue;
            }
            let mut grid = MapGrid::new(g.xs, g.ys);
            grid.cells = cells.clone();
            let mut regions = Regions::default();
            regions.clear_all(&mut grid);
            regions.find_all(&mut grid);
            checked += 1;
            *styles.entry(g.style).or_insert(0) += 1;
            let wrong: Vec<_> = (0..cells.len())
                .filter(|&i| grid.cells[i] != cells[i])
                .collect();
            if let Some(&i) = wrong.first() {
                let (x, y) = (i as i32 % g.xs, i as i32 / g.xs);
                parted.push((
                    name.as_str(),
                    format!(
                        "{name} (style {}): {} cells, first ({x}, {y}) ours {:?} theirs {:?}",
                        g.style,
                        wrong.len(),
                        (grid.cells[i].region, grid.cells[i].region2),
                        (cells[i].region, cells[i].region2)
                    ),
                ));
            }
        }
        eprintln!("relabelled {checked} start grids, by style {styles:?}");
        let unexplained: Vec<_> = parted
            .iter()
            .filter(|(n, _)| !HALF_LAND_REORDERS.contains(n))
            .map(|(_, why)| why.as_str())
            .collect();
        assert!(
            unexplained.is_empty(),
            "{} of {checked} part:\n{}",
            unexplained.len(),
            unexplained.join("\n")
        );
        assert!(
            checked >= MAPGEN.checksum_of,
            "{checked} start grids relabelled, under the pinned {}",
            MAPGEN.checksum_of
        );
    }

    /// **Great Sahara's groups as `init_terrain_data` parses them** for a
    /// 60×60 map (`docs/MAPGEN.md` §7): every `SCALE` count is `(35 + 60v) /
    /// 70`, mountain sizes are unscaled, and the patterns are `continent`,
    /// `player` and `world` — reader A's table, row by row.
    #[test]
    fn great_sahara_s_groups_parse_as_read() {
        let Some(root) = crate::testenv::install_root() else {
            eprintln!("skipped: no install on this machine");
            return;
        };
        let root = Path::new(&root);
        assert_eq!(standard_map_size(root), Some(70));
        let groups = terrain_groups(root, "SAHARA.xml", 60, 60, 1).expect("SAHARA.xml's groups");
        // kind, clumps, pattern, size, start min/max, forest, mount, rock,
        // coast, cent min/max, edge max, oil.
        type Row = (
            i32,
            (i32, i32),
            i32,
            (i32, i32),
            (i32, i32),
            [i32; 4],
            (i32, i32),
            i32,
            (i32, i32),
        );
        let rows: [Row; 11] = [
            (
                4,
                (2, 2),
                1,
                (14, 21),
                (8, 0),
                [3, 0, 1, 1],
                (0, 4),
                0,
                (0, 0),
            ),
            (
                4,
                (1, 2),
                0,
                (3, 4),
                (2, 4),
                [1, 2, 1, 1],
                (0, 0),
                0,
                (0, 0),
            ),
            (
                4,
                (2, 2),
                0,
                (5, 7),
                (8, 14),
                [2, 1, 1, 1],
                (0, 0),
                0,
                (0, 0),
            ),
            (
                4,
                (3, 3),
                2,
                (5, 7),
                (15, 0),
                [3, 1, 1, 1],
                (10, 0),
                0,
                (0, 0),
            ),
            (
                4,
                (15, 21),
                2,
                (1, 2),
                (15, 0),
                [3, 1, 1, 1],
                (10, 0),
                13,
                (0, 0),
            ),
            (
                5,
                (1, 1),
                0,
                (2, 2),
                (6, 7),
                [0, 4, 0, 1],
                (0, 0),
                0,
                (0, 0),
            ),
            (
                5,
                (1, 1),
                0,
                (2, 2),
                (10, 16),
                [0, 4, 0, 1],
                (0, 0),
                0,
                (0, 0),
            ),
            (
                5,
                (3, 4),
                1,
                (2, 2),
                (6, 0),
                [3, 4, 1, 1],
                (0, 0),
                0,
                (0, 0),
            ),
            (
                5,
                (3, 3),
                1,
                (3, 3),
                (10, 0),
                [3, 4, 1, 1],
                (0, 9),
                0,
                (0, 0),
            ),
            (
                6,
                (1, 2),
                0,
                (3, 3),
                (3, 7),
                [1, 1, 10, 1],
                (0, 0),
                0,
                (1, 2),
            ),
            (
                6,
                (3, 5),
                0,
                (3, 5),
                (8, 24),
                [1, 1, 10, 1],
                (0, 0),
                0,
                (1, 2),
            ),
        ];
        assert_eq!(groups.len(), rows.len());
        for (i, (g, r)) in groups.iter().zip(rows).enumerate() {
            let ours: Row = (
                g.kind,
                (g.min_clumps, g.max_clumps),
                g.pattern,
                (g.min_size, g.max_size),
                (g.start_min, g.start_max),
                [g.forest_space, g.mount_space, g.rock_space, g.coast_space],
                (g.cent_min, g.cent_max),
                g.edge_max,
                (g.min_oil, g.max_oil),
            );
            assert_eq!(ours, r, "group {i}");
            assert_eq!(
                (g.chance, g.grouping, g.edge_min, g.corner_min, g.corner_max),
                (100, 0, 0, 0, 0)
            );
        }
        let fert = fertility(root, "SAHARA.xml").expect("one tileset");
        let ts = tileset_groups(root, &fert.tileset).expect("GS_Desert");
        assert_eq!(
            (
                ts.bush_clump_prob,
                ts.mnt_rock_clump_prob,
                ts.mnt_fringe_tree_prob
            ),
            (60, 50, 40)
        );
        let inputs = place_all_inputs(root, "SAHARA.xml", 60, 60, 7).expect("the inputs");
        assert_eq!(inputs.templates.len(), 16);
        assert!(inputs.templates.iter().all(|t| !t.tiles.is_empty()));
    }

    /// The kept dumps' directory, as [`archive`] reads it.
    fn gamelog_dir() -> String {
        std::env::var("RON_GAMELOG_DIR").unwrap_or_else(|_| {
            let home = std::env::var("HOME").unwrap_or_default();
            format!("{home}/ron-data/AppData/Roaming/Microsoft Games/Rise of Nations/Logs")
        })
    }

    /// The names under [`gamelog_dir`] that `wanted` accepts and this
    /// tree's corpus holds, sorted: a capture another worktree filed and
    /// this tree's `docs/RUNS.md` does not head is skipped and named
    /// ([`crate::corpus`]), so it moves no count or census here. `None`
    /// without the archive.
    ///
    /// **A trace log gone cold is listed under its own name** (item
    /// 5048): `rontrace-<run>.log.sums` whose log no longer stands is
    /// `rontrace-<run>.log` here, and [`crate::testenv::dump`] hands that
    /// name out as the sums file, whose head serves [`setup_draws`] and
    /// [`make_draws`]. A sums file beside a standing log is its own name.
    fn filed_names(wanted: impl Fn(&str) -> bool) -> Option<Vec<String>> {
        let dir = gamelog_dir();
        let listed =
            crate::corpus::listed(Path::new(&dir), crate::corpus::Ledger::of_tree(), |p| {
                p.file_name()
                    .and_then(|n| n.to_str())
                    .is_some_and(|n| wanted(&cold_name(Path::new(&dir), n)))
            });
        listed.ok().map(|l| {
            let mut names: Vec<String> = l
                .kept
                .iter()
                .map(|n| cold_name(Path::new(&dir), n))
                .collect();
            names.sort();
            names.dedup();
            names
        })
    }

    /// `name` as [`filed_names`] lists it: a trace log's sums file whose
    /// log does not stand in `dir` is the log's name.
    fn cold_name(dir: &Path, name: &str) -> String {
        match name.strip_suffix(".sums") {
            Some(log) if crate::testenv::is_trace_log(log) && !dir.join(log).is_file() => {
                log.to_owned()
            }
            _ => name.to_owned(),
        }
    }

    /// The walk lists a cold log by its own name and a hot log's sums file
    /// by its own (item 5048).
    #[test]
    fn a_cold_trace_log_is_listed_by_its_own_name() {
        let dir = std::env::temp_dir().join(format!("walk-5048-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("rontrace-run2.log"), b"").unwrap();
        let got = [
            "rontrace-run1.log.sums",
            "rontrace-run2.log.sums",
            "rontrace-run1.ranges.sums",
            "gamelog-run1-x.txt",
        ]
        .map(|n| cold_name(&dir, n));
        let _ = std::fs::remove_dir_all(&dir);
        assert_eq!(
            got,
            [
                "rontrace-run1.log",
                "rontrace-run2.log.sums",
                "rontrace-run1.ranges.sums",
                "gamelog-run1-x.txt"
            ]
        );
    }

    /// The Great Sahara traces whose `place_all` segment the stream check
    /// walks: a floor, as [`MAPGEN`]'s file counts are.
    const PLACE_ALL_TRACES: usize = 280;

    /// One Great Sahara generator run, as the archive's files key it: the
    /// seed at 7805, the nations and the size, with the world seed.
    type GsRun = (u32, i32, i32, i32, i32);

    /// Each Great Sahara run's grid and stream as they stand at 7854 — 3798's
    /// chain, which its own test pins.
    fn great_sahara_at_7854(run: GsRun, fert: &Fertility) -> (MapGrid, Rng) {
        let (seed, nations, xs, ys, world) = run;
        let mut grid = MapGrid::new(xs, ys);
        let mut rng = Rng::new(seed);
        great_sahara_make_continents(&mut grid, nations, &mut rng);
        let mut regions = Regions::default();
        regions.clear_all(&mut grid);
        regions.find_all(&mut grid);
        grid.fix_diag_land();
        grid.make_coastlines();
        regions.clear_all(&mut grid);
        regions.find_all(&mut grid);
        let fractal = Fractal::init(xs, ys, fert.clump_factor, 0, world as u32);
        grid.fill_fertile(&fractal, &fertile_partitions(&fert.baseland));
        (grid, rng)
    }

    /// Every kept draw-site trace's `Map::make` segment from `place_all` on
    /// ([`make_draws`]), read once. `None` without the archive.
    fn make_traces() -> Option<&'static [(String, Vec<SetupDraw>)]> {
        type Segments = Vec<(String, Vec<SetupDraw>)>;
        static ALL: Shared<Option<Segments>> = Shared::new();
        ALL.get_or_init(|| {
            let names = filed_names(|n| n.starts_with("rontrace-") && n.ends_with(".log"))?;
            let paths: Vec<(String, String)> = names
                .into_iter()
                .filter_map(|n| Some((crate::testenv::dump(&n)?, n)))
                .collect();
            let chunk = paths.len().div_ceil(4).max(1);
            let mut out: Vec<(String, Vec<SetupDraw>)> = std::thread::scope(|s| {
                let hands: Vec<_> = paths
                    .chunks(chunk)
                    .map(|part| {
                        s.spawn(move || {
                            part.iter()
                                .filter_map(|(p, n)| {
                                    Some((n.clone(), make_draws(Path::new(p)).ok()??))
                                })
                                .collect::<Vec<_>>()
                        })
                    })
                    .collect();
                hands
                    .into_iter()
                    .flat_map(|h| h.join().expect("a sweep thread"))
                    .collect()
            });
            out.sort_by(|a, b| a.0.cmp(&b.0));
            Some(out)
        })
        .as_deref()
    }

    /// The first index where two draw streams part, by site or by word, and
    /// the shorter length when one is a prefix of the other.
    fn first_parting(ours: &[SetupDraw], theirs: &[SetupDraw]) -> Option<usize> {
        let n = ours.len().min(theirs.len());
        (0..n)
            .find(|&i| ours[i] != theirs[i])
            .or((ours.len() != theirs.len()).then_some(n))
    }

    /// The archive's Great Sahara generator runs and the files of each.
    fn great_sahara_runs(
        all: &[(String, StartGrid)],
    ) -> std::collections::BTreeMap<GsRun, Vec<&StartGrid>> {
        let mut runs: std::collections::BTreeMap<GsRun, Vec<&StartGrid>> = Default::default();
        for (_, g) in all.iter().filter(|(_, g)| g.style == 7) {
            if let Some(before) = g.at("map.cpp", 7805) {
                runs.entry((before.2, g.nations, g.xs, g.ys, g.seed))
                    .or_default()
                    .push(g);
            }
        }
        runs
    }

    /// The traces that are Great Sahara's: a gamelog of the trace's run names
    /// the map. Other styles (Himalayas, the click-free Amazon) enter
    /// `place_all` on the same seed and part at the ladder, by their own
    /// groups.
    fn sahara_traces(
        traces: &'static [(String, Vec<SetupDraw>)],
    ) -> Vec<&'static (String, Vec<SetupDraw>)> {
        let gamelogs: Vec<String> = filed_names(|_| true).unwrap_or_default();
        let sahara = |trace: &str| {
            let run = trace
                .trim_start_matches("rontrace-")
                .trim_end_matches(".log");
            gamelogs.iter().any(|g| {
                g.strip_prefix("gamelog-")
                    .and_then(|g| g.strip_prefix(run))
                    .is_some_and(|rest| rest.starts_with('-') && rest.contains("greatsahara"))
            })
        };
        traces.iter().filter(|(n, _)| sahara(n)).collect()
    }

    /// Each Great Sahara trace's phase (`cut` of its segment) against the
    /// ported streams that open on its seed: the trace passes when it is one
    /// run's stream whole. Returns the nation counts met and how often, and
    /// each parting trace named with its first parted draw — site and word,
    /// both sides.
    fn stream_partings(
        traces: &[&(String, Vec<SetupDraw>)],
        ported: &[(GsRun, Vec<SetupDraw>)],
        cut: fn(&[SetupDraw]) -> &[SetupDraw],
    ) -> (std::collections::BTreeMap<i32, usize>, Vec<String>) {
        let mut met = std::collections::BTreeMap::new();
        let mut parted = Vec::new();
        for (name, seg) in traces.iter().map(|t| (&t.0, cut(&t.1))) {
            let opens: Vec<_> = ported
                .iter()
                .filter(|(_, log)| log.first().map(|x| x.1) == seg.first().map(|x| x.1))
                .collect();
            if opens.is_empty() {
                parted.push(format!(
                    "{name}: opens on {:?}, no run's 7854 seed",
                    seg.first()
                ));
                continue;
            }
            let partings: Vec<_> = opens
                .iter()
                .map(|(run, log)| (run, log, first_parting(log, seg)))
                .collect();
            if let Some((run, _, _)) = partings.iter().find(|(_, _, p)| p.is_none()) {
                *met.entry(run.1).or_insert(0) += 1;
                continue;
            }
            let (run, log, at) = partings
                .iter()
                .max_by_key(|(_, _, p)| *p)
                .map(|(r, l, p)| (r, l, p.expect("parted")))
                .expect("a candidate");
            let site = |v: &[SetupDraw]| v.get(at).map(|&(s, w)| format!("{s:#x} word {w:#x}"));
            parted.push(format!(
                "{name}: {} nations, draw {at} of ours {} / theirs {}: ours {:?}, theirs {:?}",
                run.1,
                log.len(),
                seg.len(),
                site(log),
                site(seg)
            ));
        }
        parted.sort();
        (met, parted)
    }

    /// The partings, a dozen named, as a test failure says them.
    fn say_partings(parted: &[String]) -> String {
        parted
            .iter()
            .take(12)
            .cloned()
            .collect::<Vec<_>>()
            .join("\n")
    }

    /// One run's grid and stream through `place_all` (7859).
    fn great_sahara_at_7859(run: GsRun, fert: &Fertility, root: &Path) -> (MapGrid, Draws) {
        let (mut grid, rng) = great_sahara_at_7854(run, fert);
        let inputs = place_all_inputs(root, "SAHARA.xml", run.2, run.3, 7).expect("the inputs");
        let mut d = Draws::new(rng.seed);
        place_all(&mut grid, &mut d, &inputs);
        (grid, d)
    }

    /// The checkpoint's `(seed, parts 2, 5, 6)` on every file of `run`
    /// that carries `line`, against ours; the files checked.
    fn at_checkpoint(
        runs: &std::collections::BTreeMap<GsRun, Vec<&StartGrid>>,
        run: &GsRun,
        line: i64,
        grid: &MapGrid,
        d: &Draws,
    ) -> usize {
        let mut files = 0;
        for g in &runs[run] {
            let Some((_, _, seed, p)) = g.at("map.cpp", line) else {
                continue;
            };
            assert_eq!(
                (
                    d.rng.seed,
                    grid.start_part(),
                    grid.cell_part(),
                    grid.tile_part()
                ),
                (*seed, p[2], p[5], p[6]),
                "(seed, parts 2, 5, 6) at {line} on a {}-nation file, ours against theirs",
                run.1
            );
            files += 1;
        }
        files
    }

    /// **`place_all` on Great Sahara, draw for draw** (`docs/MAPGEN.md` §7,
    /// §15 step 3): from each generator run's 7854 grid and seed, the port's
    /// tagged stream against every kept trace whose `place_all` segment
    /// opens on that seed, site by site — the first parting names its draw
    /// site and so its sub-pass. The 2- and 3-player runs enter on one
    /// seed and one grid, so a trace passes when it is one run's stream
    /// whole; both runs must be met. Then seed and parts 2, 5 and 6 at
    /// 7859 on every Great Sahara file that carries it.
    #[test]
    fn great_sahara_s_place_all_is_the_traced_stream_and_7859() {
        let (Some(all), Some(traces)) = (archive(), make_traces()) else {
            eprintln!("skipped: no kept dumps on this machine");
            return;
        };
        let Some(root) = crate::testenv::install_root() else {
            eprintln!("skipped: no install on this machine");
            return;
        };
        let root = Path::new(&root);
        let fert = fertility(root, "SAHARA.xml").expect("SAHARA.xml's one tileset");
        let runs = great_sahara_runs(all);
        let ported: Vec<(GsRun, MapGrid, Draws)> = runs
            .keys()
            .map(|&run| {
                let (grid, d) = great_sahara_at_7859(run, &fert, root);
                (run, grid, d)
            })
            .collect();
        let sahara = sahara_traces(traces);
        let logs: Vec<_> = ported.iter().map(|(r, _, d)| (*r, d.log.clone())).collect();
        let (met, parted) = stream_partings(&sahara, &logs, place_all_part);
        assert!(
            parted.is_empty(),
            "{} Great Sahara traces part from the port's place_all (met whole: {met:?}):\n{}",
            parted.len(),
            say_partings(&parted)
        );
        assert!(
            met.len() >= 2 && sahara.len() >= PLACE_ALL_TRACES,
            "the place_all stream met {met:?} nation counts on {} Great Sahara \
             traces, under the pinned {PLACE_ALL_TRACES}; 2 and 3 are both kept",
            sahara.len()
        );
        let mut files = 0;
        for (run, grid, d) in &ported {
            // What the parts below are checking: every kind of write this
            // phase makes reaches the grid, oil included (the OIL goods
            // object `set_oil_at` makes walks no part; `goods` stays 0).
            let count = |bit: u16| grid.cells.iter().filter(|c| c.flags & bit != 0).count();
            let placed = [0x20, 0x10, 0x8, 0x800].map(count);
            eprintln!(
                "{} nations: forest, mountain, rock, oil cells {placed:?}",
                run.1
            );
            assert!(
                placed.iter().all(|&n| n > 0),
                "a kind placed nothing: {placed:?}"
            );
            assert!(grid.cells.iter().all(|c| c.goods == 0));
            files += at_checkpoint(&runs, run, 7859, grid, d);
        }
        eprintln!("place_all: traces met whole {met:?}; 7859 on {files} files");
        assert!(files > 0, "the 7859 check reached no file");
    }

    /// The groups' phase of a [`make_draws`] segment: `place_all` and its
    /// tail, to the first draw outside `TerrainGroups`, `TerrainGroup` and
    /// `Mountains` — `Map::place_resources`' first.
    fn groups_part(seg: &[SetupDraw]) -> &[SetupDraw] {
        let end = seg
            .iter()
            .position(|&(s, _)| {
                !(0x006a_0000..0x006b_0000).contains(&s) && !(0x0089_0000..0x008a_0000).contains(&s)
            })
            .unwrap_or(seg.len());
        &seg[..end]
    }

    /// **Step 3's tail on Great Sahara** (`docs/MAPGEN.md` §7, §15 step 3,
    /// item 3805): `check_player_forest` (7861), `nubify_forest` (7865) and
    /// the base passes with `fix_transitions` (7870), after the port's
    /// `place_all` — the stream draw for draw against every Great Sahara
    /// trace through the last groups draw, and seed and parts 2, 5 and 6 at
    /// each of the three checkpoints on every file that carries it.
    #[test]
    fn great_sahara_s_group_tail_is_the_traced_stream_and_7861_to_7870() {
        let (Some(all), Some(traces)) = (archive(), make_traces()) else {
            eprintln!("skipped: no kept dumps on this machine");
            return;
        };
        let Some(root) = crate::testenv::install_root() else {
            eprintln!("skipped: no install on this machine");
            return;
        };
        let root = Path::new(&root);
        let fert = fertility(root, "SAHARA.xml").expect("SAHARA.xml's one tileset");
        let ts = tileset_groups(root, &fert.tileset).expect("GS_Desert");
        assert_eq!(
            (
                ts.forest_base,
                ts.forest_growth_prob,
                ts.mountain_base,
                ts.mountain_growth_prob,
                ts.coast_base,
                ts.coast_growth_prob
            ),
            (3, 30, 2, 30, 3, 30),
            "GS_Desert's bases and growth chances, as tilesets.xml writes them"
        );
        let runs = great_sahara_runs(all);
        let mut logs = Vec::new();
        let mut files = [0; 3];
        for &run in runs.keys() {
            let (mut grid, mut d) = great_sahara_at_7859(run, &fert, root);
            check_player_forest(&mut grid, sim::core::tuning::Tuning::RON.city_center_radius);
            files[0] += at_checkpoint(&runs, &run, 7861, &grid, &d);
            nubify_forest(&mut grid, &mut d);
            files[1] += at_checkpoint(&runs, &run, 7865, &grid, &d);
            change_bases(&mut grid, &mut d, &ts);
            files[2] += at_checkpoint(&runs, &run, 7870, &grid, &d);
            logs.push((run, d.log));
        }
        let sahara = sahara_traces(traces);
        let (met, parted) = stream_partings(&sahara, &logs, groups_part);
        assert!(
            parted.is_empty(),
            "{} Great Sahara traces part from the port's groups and tail (met whole: {met:?}):\n{}",
            parted.len(),
            say_partings(&parted)
        );
        assert!(
            met.len() >= 2 && sahara.len() >= PLACE_ALL_TRACES,
            "the groups' stream met {met:?} nation counts on {} traces",
            sahara.len()
        );
        eprintln!("group tail: traces met whole {met:?}; 7861, 7865, 7870 on {files:?} files");
        assert!(
            files.iter().all(|&n| n > 0),
            "a checkpoint reached no file: {files:?}"
        );
    }

    /// **Resources on Great Sahara** (`docs/MAPGEN.md` §8, §15 step 4, item
    /// 3805): from each run's 7870 grid (the groups and their tail), nothing
    /// moves through 7877 and 7880, then `Map::place_resources` — the whole
    /// stream from `place_all` to `compute_all_vals`, draw for draw against
    /// every Great Sahara trace, and seed and parts 2, 5 and 6 at 7927 on
    /// every file that carries it.
    #[test]
    fn great_sahara_s_resources_are_the_traced_stream_and_7927() {
        let (Some(all), Some(traces)) = (archive(), make_traces()) else {
            eprintln!("skipped: no kept dumps on this machine");
            return;
        };
        let Some(root) = crate::testenv::install_root() else {
            eprintln!("skipped: no install on this machine");
            return;
        };
        let root = Path::new(&root);
        let fert = fertility(root, "SAHARA.xml").expect("SAHARA.xml's one tileset");
        let ts = tileset_groups(root, &fert.tileset).expect("GS_Desert");
        let runs = great_sahara_runs(all);
        let mut logs = Vec::new();
        let mut files = [0; 3];
        let mut placed = Vec::new();
        for &run in runs.keys() {
            let (mut grid, mut d) = great_sahara_at_7859(run, &fert, root);
            check_player_forest(&mut grid, sim::core::tuning::Tuning::RON.city_center_radius);
            nubify_forest(&mut grid, &mut d);
            change_bases(&mut grid, &mut d, &ts);
            files[0] += at_checkpoint(&runs, &run, 7877, &grid, &d);
            files[1] += at_checkpoint(&runs, &run, 7880, &grid, &d);
            let inputs =
                resource_inputs(root, "SAHARA.xml", run.2, run.3, run.1).expect("the rows");
            let n = place_resources(&mut grid, &mut d, &inputs, run.1);
            placed.push((run.1, n));
            files[2] += at_checkpoint(&runs, &run, 7927, &grid, &d);
            logs.push((run, d.log));
        }
        let sahara = sahara_traces(traces);
        let (met, parted) = stream_partings(&sahara, &logs, resources_part);
        assert!(
            parted.is_empty(),
            "{} Great Sahara traces part from the port's resources (met whole: {met:?}):\n{}",
            parted.len(),
            say_partings(&parted)
        );
        assert!(
            met.len() >= 2 && sahara.len() >= PLACE_ALL_TRACES,
            "the resources' stream met {met:?} nation counts on {} traces",
            sahara.len()
        );
        eprintln!(
            "resources: placed {placed:?}; traces met whole {met:?}; 7877, 7880, 7927 on {files:?} files"
        );
        assert!(
            files.iter().all(|&n| n > 0),
            "a checkpoint reached no file: {files:?}"
        );
    }

    /// One run's grid and stream through `place_resources` (7927), the chain
    /// the tests above pin.
    fn great_sahara_at_7927(
        run: GsRun,
        fert: &Fertility,
        ts: &TilesetGroups,
        root: &Path,
    ) -> (MapGrid, Draws) {
        let (mut grid, mut d) = great_sahara_at_7859(run, fert, root);
        check_player_forest(&mut grid, sim::core::tuning::Tuning::RON.city_center_radius);
        nubify_forest(&mut grid, &mut d);
        change_bases(&mut grid, &mut d, ts);
        let inputs = resource_inputs(root, "SAHARA.xml", run.2, run.3, run.1).expect("the rows");
        place_resources(&mut grid, &mut d, &inputs, run.1);
        (grid, d)
    }

    /// **Values on Great Sahara** (`docs/MAPGEN.md` §9, §15 step 5, item
    /// 3807): from each run's 7927 grid, `World::adjust_for_blocking` — seed
    /// and parts 2, 5 and 6 at 7937 — then `World::compute_all_vals`: the
    /// whole stream from `place_all` through the last value draw, draw for
    /// draw against every Great Sahara trace, one draw a cell, and seed and
    /// parts 2, 5 and 6 at 7945 on every file that carries it.
    #[test]
    fn great_sahara_s_values_are_the_traced_stream_and_7937_and_7945() {
        let (Some(all), Some(traces)) = (archive(), make_traces()) else {
            eprintln!("skipped: no kept dumps on this machine");
            return;
        };
        let Some(root) = crate::testenv::install_root() else {
            eprintln!("skipped: no install on this machine");
            return;
        };
        let root = Path::new(&root);
        let fert = fertility(root, "SAHARA.xml").expect("SAHARA.xml's one tileset");
        let ts = tileset_groups(root, &fert.tileset).expect("GS_Desert");
        let makes = land_makes(root).expect("rules.xml's LANDS");
        assert_eq!(
            makes[..2],
            [[3, 0, -1, -1], [-1; 4]],
            "Land makes Knowledge and Food, Sandy nothing"
        );
        let runs = great_sahara_runs(all);
        let mut logs = Vec::new();
        let mut files = [0; 2];
        for &run in runs.keys() {
            let (mut grid, mut d) = great_sahara_at_7927(run, &fert, &ts, root);
            let inputs = place_all_inputs(root, "SAHARA.xml", run.2, run.3, 7).expect("inputs");
            let mut regions = regions_of(&grid);
            let was = grid.clone();
            adjust_for_blocking(&mut grid, &mut regions, &inputs.templates);
            // What 7937 checks: every kind of write reaches the grid.
            let cells = |bit: u16| grid.cells.iter().filter(|c| c.flags & bit != 0).count();
            let tiles = |bit: u16| grid.tiles.iter().filter(|&&m| m & bit != 0).count();
            let changed = (0..grid.cells.len())
                .filter(|&i| grid.cells[i].flags & 0x10 != was.cells[i].flags & 0x10)
                .count();
            let wrote = [cells(0x200), tiles(0x8000), tiles(0x38), changed];
            eprintln!(
                "{} nations: 0x200 cells, 0x8000 and 0x38 tiles, dead spots {wrote:?}",
                run.1
            );
            assert!(
                wrote[..3].iter().all(|&n| n > 0),
                "a mark wrote nothing: {wrote:?}"
            );
            files[0] += at_checkpoint(&runs, &run, 7937, &grid, &d);
            let before = d.log.len();
            compute_all_vals(&mut grid, &mut d, &makes);
            assert_eq!(
                d.log.len() - before,
                grid.cells.iter().filter(|c| !c.is_ocean()).count(),
                "one draw a non-water cell"
            );
            let vals: std::collections::BTreeSet<u8> = grid.cells.iter().map(|c| c.val).collect();
            let goods: std::collections::BTreeSet<u8> =
                grid.cells.iter().map(|c| c.goods).collect();
            eprintln!(
                "{} nations: vals {}..={}, goods {goods:x?}",
                run.1,
                vals.first().unwrap(),
                vals.last().unwrap()
            );
            files[1] += at_checkpoint(&runs, &run, 7945, &grid, &d);
            logs.push((run, d.log));
        }
        let sahara = sahara_traces(traces);
        let (met, parted) = stream_partings(&sahara, &logs, |s| s);
        assert!(
            parted.is_empty(),
            "{} Great Sahara traces part from the port's values (met whole: {met:?}):\n{}",
            parted.len(),
            say_partings(&parted)
        );
        assert!(
            met.len() >= 2 && sahara.len() >= PLACE_ALL_TRACES,
            "the values' stream met {met:?} nation counts on {} traces",
            sahara.len()
        );
        eprintln!("values: traces met whole {met:?}; 7937, 7945 on {files:?} files");
        assert!(
            files.iter().all(|&n| n > 0),
            "a checkpoint reached no file: {files:?}"
        );
    }

    /// `Map::make`'s tail on every traced file: part 4 at `setup.cpp` 734 is
    /// part 4 at 7945 with `sea_map` rewritten from −1 to one stock style's
    /// `SEA_MAP`, and nothing else moved; the files checked.
    fn sea_map_steps(
        all: &[(String, StartGrid)],
        styles: &std::collections::BTreeSet<i32>,
    ) -> usize {
        let mut files = 0;
        for (name, g) in all {
            let (Some(before), Some(after)) = (g.at("map.cpp", 7945), g.at("setup.cpp", 734))
            else {
                continue;
            };
            let to = |v: i32| {
                adler_rewrite(
                    before.3[4],
                    PART4_LEN,
                    PART4_SEA_MAP_AT,
                    &WORLD_SEA_MAP_BEFORE.to_le_bytes(),
                    &v.to_le_bytes(),
                )
            };
            assert!(
                styles.iter().any(|&v| to(v) == after.3[4]),
                "{name}: part 4 at 734 ({:#x}) is no `SEA_MAP` write over 7945's ({:#x})",
                after.3[4],
                before.3[4]
            );
            files += 1;
        }
        files
    }

    /// The records `Terrain::init` without heights reaches, after
    /// `Map::make`: `setup.cpp` 734 through `map.cpp` 5012, in trace order.
    fn terrain_init_records(g: &StartGrid) -> &[(String, i64, u32, [u32; 16])] {
        let from = g
            .checksums
            .iter()
            .position(|(f, l, _, _)| f == "setup.cpp" && *l == 734);
        let to = g
            .checksums
            .iter()
            .position(|(f, l, _, _)| f == "map.cpp" && *l == 5012);
        match (from, to) {
            (Some(a), Some(b)) if a <= b => &g.checksums[a..=b],
            _ => &[],
        }
    }

    /// **`Terrain::init` without heights on Great Sahara** (`docs/MAPGEN.md`
    /// §10, §15 step 6, item 3809): from each run's 7945 grid, `Map::make`'s
    /// `sea_map` write — part 4 at 734, on every traced file of every style
    /// as one stock `SEA_MAP`, and on Great Sahara as `SAHARA.xml`'s — then
    /// `generate_land_lists`' flags, `check_and_set_halfland`'s height-free
    /// passes and `convert_beach_to_sandy`. No cell opens the half-land
    /// gate, so no height is read; and seed and parts 2, 5, 6 and 10–13 at
    /// every record from 734 to 5012 are ours on every file.
    #[test]
    fn great_sahara_s_terrain_init_without_heights_is_734_to_5012() {
        let Some(all) = archive() else {
            eprintln!("skipped: no kept dumps on this machine");
            return;
        };
        let Some(root) = crate::testenv::install_root() else {
            eprintln!("skipped: no install on this machine");
            return;
        };
        let root = Path::new(&root);
        let styles = sea_maps(root).expect("the stock styles' SEA_MAP");
        let stepped = sea_map_steps(all, &styles);
        assert!(stepped >= SEA_MAP_FILES, "734 checked on {stepped} files");
        let fert = fertility(root, "SAHARA.xml").expect("SAHARA.xml's one tileset");
        let ts = tileset_groups(root, &fert.tileset).expect("GS_Desert");
        let makes = land_makes(root).expect("rules.xml's LANDS");
        let sea = sea_map(root, "SAHARA.xml").expect("SAHARA.xml's SEA_MAP");
        assert_eq!(sea, 0, "Great Sahara's SEA_MAP");
        let runs = great_sahara_runs(all);
        let (mut files, mut records) = (0, 0);
        for &run in runs.keys() {
            let (mut grid, mut d) = great_sahara_at_7927(run, &fert, &ts, root);
            let inputs = place_all_inputs(root, "SAHARA.xml", run.2, run.3, 7).expect("inputs");
            let mut regions = regions_of(&grid);
            adjust_for_blocking(&mut grid, &mut regions, &inputs.templates);
            compute_all_vals(&mut grid, &mut d, &makes);
            let (sea_map, coord, half) = terrain_init_without_heights(&mut grid, sea)
                .unwrap_or_else(|u| panic!("{} nations: an unported arm: {u:?}", run.1));
            let count = |bit: u16| coord.iter().filter(|&&f| f & bit != 0).count();
            eprintln!(
                "{} nations: CoordInfo 0x20 {} cells, gated (0x84) {}",
                run.1,
                count(coord::COASTAL),
                count(coord::GATE_MASK)
            );
            let parts = half.parts().expect("empty half-land lists");
            for g in &runs[&run] {
                let (Some(before), Some(after)) = (g.at("map.cpp", 7945), g.at("setup.cpp", 734))
                else {
                    continue;
                };
                assert_eq!(
                    adler_rewrite(
                        before.3[4],
                        PART4_LEN,
                        PART4_SEA_MAP_AT,
                        &WORLD_SEA_MAP_BEFORE.to_le_bytes(),
                        &sea_map.to_le_bytes()
                    ),
                    after.3[4],
                    "part 4 at 734 on a {}-nation file",
                    run.1
                );
                let reached = terrain_init_records(g);
                assert!(!reached.is_empty(), "a file with 734 and no 5012");
                for (f, l, seed, p) in reached {
                    assert_eq!(
                        (
                            d.rng.seed,
                            grid.start_part(),
                            grid.cell_part(),
                            grid.tile_part(),
                            parts
                        ),
                        (*seed, p[2], p[5], p[6], [p[10], p[11], p[12], p[13]]),
                        "(seed, parts 2, 5, 6, 10–13) at {f} {l} on a {}-nation file",
                        run.1
                    );
                    assert_eq!(p[4], after.3[4], "part 4 moved after 734, at {f} {l}");
                    records += 1;
                }
                files += 1;
            }
        }
        eprintln!(
            "terrain init: 734 on {stepped} files; GS 734..5012 on {files} files, {records} records"
        );
        assert!(
            files >= MAPGEN_GS_FILES,
            "734..5012 reached {files} Great Sahara files"
        );
    }

    /// The records `Map::make_rivers` prints: `map.cpp` 5012 through 5118,
    /// in trace order.
    fn river_records(g: &StartGrid) -> &[(String, i64, u32, [u32; 16])] {
        let find = |line: i64| {
            g.checksums
                .iter()
                .position(|(f, l, _, _)| f == "map.cpp" && *l == line)
        };
        match (find(5012), find(5118)) {
            (Some(a), Some(b)) if a <= b => &g.checksums[a..=b],
            _ => &[],
        }
    }

    /// **Rivers on Great Sahara** (`docs/MAPGEN.md` §10, §15 step 8, item
    /// 3811): from each run's 5012 grid (step 6's), `Map::make_rivers` —
    /// `make_riverbeds`' sources under `SAHARA.xml`'s threshold, the 0x1000
    /// clear, `SAHARA.xml`'s empty `RIVERLIST`, the 0x2000/0x2 clear and
    /// `Regions::find_all` — and seed and parts 2, 5, 6 and 10–13 at every
    /// record from 5012 to 5118 are ours on every file, the records being
    /// exactly the five lines the port prints. No draw: the seed holds.
    #[test]
    fn great_sahara_s_rivers_are_5012_to_5118() {
        let Some(all) = archive() else {
            eprintln!("skipped: no kept dumps on this machine");
            return;
        };
        let Some(root) = crate::testenv::install_root() else {
            eprintln!("skipped: no install on this machine");
            return;
        };
        let root = Path::new(&root);
        let fert = fertility(root, "SAHARA.xml").expect("SAHARA.xml's one tileset");
        let ts = tileset_groups(root, &fert.tileset).expect("GS_Desert");
        let makes = land_makes(root).expect("rules.xml's LANDS");
        let sea = sea_map(root, "SAHARA.xml").expect("SAHARA.xml's SEA_MAP");
        let thresh = river_thresh(root, "SAHARA.xml").expect("RIVER_THRESHOLD");
        let rivers = river_list(root, "SAHARA.xml").expect("a RIVERLIST");
        assert_eq!(
            (thresh, rivers.len()),
            (8, 0),
            "default.xml's threshold, SAHARA.xml's empty list"
        );
        let standard = standard_map_size(root).expect("the Standard map size");
        let city_radius = sim::core::tuning::Tuning::RON.city_center_radius;
        let runs = great_sahara_runs(all);
        let (mut files, mut records) = (0, 0);
        for &run in runs.keys() {
            let (mut grid, mut d) = great_sahara_at_7927(run, &fert, &ts, root);
            let inputs = place_all_inputs(root, "SAHARA.xml", run.2, run.3, 7).expect("inputs");
            let mut regions = regions_of(&grid);
            adjust_for_blocking(&mut grid, &mut regions, &inputs.templates);
            compute_all_vals(&mut grid, &mut d, &makes);
            let (_, _, half) = terrain_init_without_heights(&mut grid, sea)
                .unwrap_or_else(|u| panic!("{} nations: an unported arm: {u:?}", run.1));
            let parts = half.parts().expect("empty half-land lists");
            let mut regions = regions_of(&grid);
            let mut ours = Vec::new();
            let phase = Phase {
                thresh,
                city_radius,
                rivers: &rivers,
                standard,
                seed: run.4 as u32,
                nations: run.1,
            };
            let beds = make_rivers(&mut grid, &mut regions, &phase, &mut d, |l, g, d| {
                ours.push((
                    l,
                    (
                        d.rng.seed,
                        g.start_part(),
                        g.cell_part(),
                        g.tile_part(),
                        parts,
                    ),
                ))
            });
            eprintln!("{} nations: {} river sources {beds:?}", run.1, beds.len());
            assert!(
                !beds.is_empty(),
                "no source: the original prints 5076 on Great Sahara"
            );
            for g in &runs[&run] {
                let reached = river_records(g);
                assert!(
                    !reached.is_empty(),
                    "a Great Sahara file without 5012..5118"
                );
                let lines: Vec<i64> = reached.iter().map(|r| r.1).collect();
                let printed: Vec<i64> = ours.iter().map(|o| o.0).collect();
                assert_eq!(lines, printed, "the records make_rivers prints");
                for ((f, l, seed, p), (_, o)) in reached.iter().zip(&ours) {
                    assert_eq!(
                        *o,
                        (*seed, p[2], p[5], p[6], [p[10], p[11], p[12], p[13]]),
                        "(seed, parts 2, 5, 6, 10–13) at {f} {l} on a {}-nation file",
                        run.1
                    );
                    assert_eq!(p[4], reached[0].3[4], "part 4 moved at {f} {l}");
                    records += 1;
                }
                files += 1;
            }
        }
        eprintln!("rivers: GS 5012..5118 on {files} files, {records} records");
        assert!(
            files >= MAPGEN_GS_FILES,
            "5012..5118 reached {files} Great Sahara files"
        );
    }

    /// A file's prefix up to its first `FRAME`: the setup trace and the
    /// start-of-game `DUMP_ALL` dump, closed with the frame header
    /// `IndexedCapture::read_replay_setup` closes it with.
    fn start_prefix(path: &Path) -> Option<String> {
        use std::io::BufRead;
        let mut r = std::io::BufReader::with_capacity(1 << 20, crate::capture::open(path).ok()?);
        let mut out = String::new();
        let mut line = Vec::new();
        loop {
            line.clear();
            if r.read_until(b'\n', &mut line).ok()? == 0 {
                break;
            }
            let text = String::from_utf8_lossy(&line);
            if text.trim_start().starts_with("BEGIN FRAME") {
                break;
            }
            out.push_str(&text);
        }
        out.push_str(" BEGIN FRAME 0\n");
        Some(out)
    }

    /// **The heights on Great Sahara** (`docs/MAPGEN.md` §10, §15 step 7,
    /// item 3812): from each run's 5118 grid (step 8's), `generate_land` —
    /// the two fractals on `World.seed` and twice it, `land_height` — and
    /// `adjust_for_mountains`' displacements; then each file's own start
    /// roster stood up on that grid through the harness's
    /// `terraform_for_building` (`diff::setup::start_of_game`). Every
    /// vertex of every Great Sahara start dump that prints the grid is
    /// ours, to the print: the one single that prints so, since every
    /// height there is over 16.
    #[test]
    fn great_sahara_s_heights_are_the_start_dump_s_grid() {
        let Some(all) = archive() else {
            eprintln!("skipped: no kept dumps on this machine");
            return;
        };
        let Some(root) = crate::testenv::install_root() else {
            eprintln!("skipped: no install on this machine");
            return;
        };
        let root = Path::new(&root);
        let install = crate::Install::new(root);
        let fert = fertility(root, "SAHARA.xml").expect("SAHARA.xml's one tileset");
        let ts = tileset_groups(root, &fert.tileset).expect("GS_Desert");
        let makes = land_makes(root).expect("rules.xml's LANDS");
        let sea = sea_map(root, "SAHARA.xml").expect("SAHARA.xml's SEA_MAP");
        let thresh = river_thresh(root, "SAHARA.xml").expect("RIVER_THRESHOLD");
        let rivers = river_list(root, "SAHARA.xml").expect("a RIVERLIST");
        let meshes = crate::mountains::meshes(&install);
        let city_radius = sim::core::tuning::Tuning::RON.city_center_radius;
        let mut grids: std::collections::BTreeMap<GsRun, Vec<sim::num::single::Single>> =
            Default::default();
        for &run in great_sahara_runs(all).keys() {
            let (mut grid, mut d) = great_sahara_at_7927(run, &fert, &ts, root);
            let inputs = place_all_inputs(root, "SAHARA.xml", run.2, run.3, 7).expect("inputs");
            let mut regions = regions_of(&grid);
            adjust_for_blocking(&mut grid, &mut regions, &inputs.templates);
            compute_all_vals(&mut grid, &mut d, &makes);
            let (_, mut coord, _) = terrain_init_without_heights(&mut grid, sea)
                .unwrap_or_else(|u| panic!("{} nations: an unported arm: {u:?}", run.1));
            let mut regions = regions_of(&grid);
            let phase = Phase {
                thresh,
                city_radius,
                rivers: &rivers,
                standard: standard_map_size(root).expect("the Standard map size"),
                seed: run.4 as u32,
                nations: run.1,
            };
            make_rivers(&mut grid, &mut regions, &phase, &mut d, |_, _, _| {});
            let z = sim::mapgen::map_heights::heights(
                &grid,
                &mut coord,
                run.4 as u32,
                &inputs.templates,
                &meshes,
            )
            .unwrap_or_else(|u| panic!("{} nations: an unported arm: {u:?}", run.1));
            eprintln!(
                "{} nations: {} mountains raise the grid",
                run.1,
                grid.mountains.len()
            );
            grids.insert(run, z);
        }
        let loaded = crate::load::load(&install).expect("the install's tables");
        let (mut files, mut vertices) = (0, 0);
        let mut parted = Vec::new();
        for (name, g) in all.iter().filter(|(_, g)| g.style == 7) {
            let Some(before) = g.at("map.cpp", 7805) else {
                continue;
            };
            let Some(z) = grids.get(&(before.2, g.nations, g.xs, g.ys, g.seed)) else {
                continue;
            };
            let Some(prefix) = crate::testenv::dump(name).and_then(|p| start_prefix(Path::new(&p)))
            else {
                continue;
            };
            let log = crate::gamelog::Log::parse(&prefix);
            let Some(init) = log.initial() else {
                continue;
            };
            if init.heights.is_empty() {
                continue;
            }
            crate::diff::PRE_ROSTER_HEIGHTS.with(|h| *h.borrow_mut() = Some(z.clone()));
            drop(crate::diff::build_sim(
                &loaded,
                &init,
                sim::core::tuning::Tuning::RON,
            ));
            let ours = crate::diff::POST_ROSTER_HEIGHTS
                .with(|h| h.borrow_mut().take())
                .expect("the roster stood on the generated grid");
            assert_eq!(ours.len(), init.heights.len(), "{name}: the grid's size");
            let w = (4 * g.xs + 1) as usize;
            let bad: Vec<usize> = (0..ours.len())
                .filter(|&i| !ours[i].prints_as(init.heights[i]))
                .collect();
            if let Some(&i) = bad.first() {
                parted.push(format!(
                    "{name}: {} of {} vertices part, the first ({}, {}) ours {} against {}",
                    bad.len(),
                    ours.len(),
                    i % w,
                    i / w,
                    ours[i].0,
                    init.heights[i]
                ));
            }
            files += 1;
            vertices += ours.len();
        }
        eprintln!("heights: GS start grids on {files} files, {vertices} vertices");
        assert!(
            parted.is_empty(),
            "{} of {files} files part:\n{}",
            parted.len(),
            parted.join("\n")
        );
        assert!(
            files >= MAPGEN_GS_HEIGHT_FILES,
            "the heights reached {files} Great Sahara start grids"
        );
    }

    /// The traced Great Sahara files whose start dump prints the height
    /// grid: a floor.
    const MAPGEN_GS_HEIGHT_FILES: usize = 47;

    /// The traced files carrying both 7945 and 734, every style: a floor
    /// (511 on 2026-11-03).
    const SEA_MAP_FILES: usize = 511;

    /// The Great Sahara files carrying both 7945 and 734: a floor.
    const MAPGEN_GS_FILES: usize = 105;

    /// The start grids whose half-land reorders `find_all`'s scan: the fuzz
    /// lobby's East Indies (seed 424242), 106 cells of land regions 1 and 2
    /// swapped from (31, 2).
    const HALF_LAND_REORDERS: [&str; 2] = [
        "gamelog-fuzz-424242-early.txt",
        "gamelog-fuzz-424242-heights.txt",
    ];

    /// One Great Lakes generator run, as the archive's files key it: the
    /// seed at 7805, the nations, the size and `MAP_SIZE`.
    type GlRun = (u32, i32, i32, i32, i64);

    /// The archive's Great Lakes generator runs (`MAP_STYLE` 14) and how
    /// many files carry each.
    fn great_lakes_runs(all: &[(String, StartGrid)]) -> std::collections::BTreeMap<GlRun, usize> {
        let mut runs = std::collections::BTreeMap::new();
        for (_, g) in all.iter().filter(|(_, g)| g.style == 14 && g.xs > 0) {
            if let Some(before) = g.at("map.cpp", 7805) {
                *runs
                    .entry((before.2, g.nations, g.xs, g.ys, g.map_size))
                    .or_insert(0) += 1;
            }
        }
        runs
    }

    /// Unit type 349's `max_range`, `check_player_land`'s ring before it is
    /// quartered, from the install's rules.
    fn max_range_349(root: &Path) -> i32 {
        let loaded = crate::load::load(&crate::Install::new(root)).expect("the rules load");
        let i = loaded.unit_of_type_index(349).expect("type 349 is a unit");
        loaded.unit_types[i].combat.max_range
    }

    /// One Great Lakes run's mask from the seed at 7805: the grid, the
    /// recorded stream and the map fields it leaves.
    fn great_lakes_at_7807(
        root: &Path,
        run: GlRun,
        range: i32,
    ) -> (MapGrid, Draws, sim::mapgen::map_lakes::LakeMap) {
        let (seed, nations, xs, ys, map_size) = run;
        let style = lake_style(
            root,
            "GREATLAKES.xml",
            (xs, ys, nations, map_size),
            base_edge_before(seed),
            range,
        )
        .expect("Great Lakes' style");
        let mut grid = MapGrid::new(xs, ys);
        let mut draws = Draws::new(seed);
        let map = sim::mapgen::map_lakes::great_lakes_make_continents(
            &mut grid, nations, style, &mut draws,
        )
        .expect("a lobby inside its allowance");
        (grid, draws, map)
    }

    /// The traces a gamelog of whose run names `word` in its file name.
    fn traces_of(word: &str) -> Vec<String> {
        let names: Vec<String> = filed_names(|_| true).unwrap_or_default();
        let mut out: Vec<String> = names
            .iter()
            .filter(|n| n.starts_with("rontrace-") && n.ends_with(".log"))
            .filter(|t| {
                let run = t.trim_start_matches("rontrace-").trim_end_matches(".log");
                names.iter().any(|g| {
                    g.strip_prefix("gamelog-")
                        .and_then(|g| g.strip_prefix(run))
                        .is_some_and(|rest| rest.starts_with('-') && rest.contains(word))
                })
            })
            .cloned()
            .collect();
        out.sort();
        out
    }

    /// Every Great Lakes trace's `make_continents` segment ([`lakes_part`]
    /// of its setup path), read once.
    fn lake_traces() -> &'static [(String, Vec<SetupDraw>)] {
        static ALL: Shared<Vec<(String, Vec<SetupDraw>)>> = Shared::new();
        ALL.get_or_init(|| {
            let paths: Vec<(String, String)> = traces_of("greatlakes")
                .into_iter()
                .filter_map(|n| Some((crate::testenv::dump(&n)?, n)))
                .collect();
            let chunk = paths.len().div_ceil(4).max(1);
            let mut out: Vec<(String, Vec<SetupDraw>)> = std::thread::scope(|s| {
                let hands: Vec<_> = paths
                    .chunks(chunk)
                    .map(|part| {
                        s.spawn(move || {
                            part.iter()
                                .filter_map(|(p, n)| {
                                    let setup = setup_draws(Path::new(p)).ok()??;
                                    Some((n.clone(), lakes_part(&setup).to_vec()))
                                })
                                .collect::<Vec<_>>()
                        })
                    })
                    .collect();
                hands
                    .into_iter()
                    .flat_map(|h| h.join().expect("a sweep thread"))
                    .collect()
            });
            out.sort_by(|a, b| a.0.cmp(&b.0));
            out
        })
    }

    /// The Great Lakes traces the stream check walks: a floor.
    const LAKE_TRACES: usize = 222;

    /// **Great Lakes' mask, draw for draw** (`docs/MAPGEN.md` §5, §15 step
    /// 1): every Great Lakes trace's `make_continents` segment is, site and
    /// word, the stream the port draws from its first word on the run whose
    /// seed it opens on.
    #[test]
    fn great_lakes_s_mask_is_the_traced_stream() {
        let (Some(all), Some(root)) = (archive(), crate::testenv::install_root()) else {
            eprintln!("skipped: no kept dumps or no install on this machine");
            return;
        };
        let root = Path::new(&root);
        let range = max_range_349(root);
        let runs = great_lakes_runs(all);
        let ported: Vec<(GlRun, Vec<SetupDraw>)> = runs
            .keys()
            .map(|&run| (run, great_lakes_at_7807(root, run, range).1.log))
            .collect();
        let traces = lake_traces();
        let mut walked = 0;
        let mut parted = Vec::new();
        for (name, seg) in traces.iter().filter(|(_, s)| !s.is_empty()) {
            let opens: Vec<_> = ported
                .iter()
                .filter(|(_, log)| log.first().map(|x| x.1) == seg.first().map(|x| x.1))
                .collect();
            if opens.is_empty() {
                parted.push(format!(
                    "{name}: opens on {:?}, no run's 7805 seed",
                    seg.first()
                ));
                continue;
            }
            walked += 1;
            let best = opens
                .iter()
                .map(|(run, log)| (run, log, first_parting(log, seg)))
                .max_by_key(|(_, _, p)| p.unwrap_or(usize::MAX));
            if let Some((run, log, Some(at))) = best {
                let site = |v: &[SetupDraw]| v.get(at).map(|&(s, w)| format!("{s:#x} word {w:#x}"));
                parted.push(format!(
                    "{name}: run {run:?}, draw {at} of ours {} / theirs {}: ours {:?}, theirs {:?}",
                    log.len(),
                    seg.len(),
                    site(log),
                    site(seg)
                ));
            }
        }
        eprintln!(
            "Great Lakes mask: {walked} traces walked of {} read, runs {:?}",
            traces.len(),
            ported.iter().map(|(r, l)| (r, l.len())).collect::<Vec<_>>()
        );
        assert!(
            parted.is_empty(),
            "{} part:\n{}",
            parted.len(),
            say_partings(&parted)
        );
        assert!(
            walked >= LAKE_TRACES,
            "the stream check walked {walked} traces"
        );
    }

    /// The Great Lakes files carrying 7805 and 7807: a floor.
    const LAKE_FILES: usize = 185;

    /// **Great Lakes' mask at `map.cpp` 7807** (`docs/MAPGEN.md` §5, §15
    /// step 1): from the seed at 7805, the port lands on 7807's seed, part 2
    /// and part 5 on every Great Lakes file that carries both.
    #[test]
    fn great_lakes_s_mask_is_the_traced_7807() {
        let (Some(all), Some(root)) = (archive(), crate::testenv::install_root()) else {
            eprintln!("skipped: no kept dumps or no install on this machine");
            return;
        };
        let root = Path::new(&root);
        let range = max_range_349(root);
        let mut files = 0;
        let mut parted = Vec::new();
        for (name, g) in all.iter().filter(|(_, g)| g.style == 14) {
            if g.xs <= 0 {
                eprintln!("{name}: no grid size in its head");
                continue;
            }
            let (Some(before), Some(after)) = (g.at("map.cpp", 7805), g.at("map.cpp", 7807)) else {
                continue;
            };
            let run = (before.2, g.nations, g.xs, g.ys, g.map_size);
            let (grid, draws, _) = great_lakes_at_7807(root, run, range);
            let ours = (draws.rng.seed, grid.start_part(), grid.cell_part());
            let theirs = (after.2, after.3[2], after.3[5]);
            if ours != theirs {
                parted.push(format!(
                    "{name}: run {run:?}: (seed, part 2, part 5) ours {ours:?} against theirs \
                     {theirs:?}; starts {:?} {:?}",
                    grid.starts[0].list, grid.starts[1].list
                ));
            }
            files += 1;
        }
        eprintln!(
            "7807: {files} Great Lakes files, runs {:?}",
            great_lakes_runs(all)
        );
        assert!(
            parted.is_empty(),
            "{} part:\n{}",
            parted.len(),
            say_partings(&parted)
        );
        assert!(files >= LAKE_FILES, "the 7807 check reached {files} files");
        let pinned = MAPGEN
            .styles
            .iter()
            .find(|s| s.map == "GreatLakes")
            .expect("MAPGEN's GreatLakes row");
        assert_eq!(
            pinned.ported, GREAT_LAKES_CHECKED,
            "a Great Lakes phase was ported or lost: re-pin `floors::MAPGEN` \
             and the handoff's `Mapgen:` line"
        );
    }

    /// **The tileset draw, stepped back from 7805** (`docs/MAPGEN.md` §4):
    /// Great Lakes' generator run leaves 2,726,892,157 at 7805 and
    /// 87,628,868 at `setup.cpp` 716, three steps before it; the second of
    /// those three leaves 2,332,836,374, whose `r` is 16,917 and `r % 100`
    /// 17 — the running total reaches it at `early_autumn`'s 20.
    #[test]
    fn the_tileset_is_the_draw_before_base_edge() {
        let chances: Vec<(String, i32)> = [
            ("autumn", 10),
            ("early_autumn", 10),
            ("late_autumn", 10),
            ("Dirty_2", 10),
            ("Dirty", 10),
            ("Snowy", 10),
            ("m_steppe", 10),
            ("m_steppe_2", 5),
            ("m_steppe_3", 5),
            ("arctic", 5),
            ("jungle", 5),
            ("sw_desert", 5),
            ("gs_desert", 5),
        ]
        .iter()
        .map(|&(n, c)| (n.to_string(), c))
        .collect();
        let mut rng = Rng::new(87_628_868);
        rng.get(0, 0xffff);
        rng.get(0, 0xffff);
        assert_eq!(rng.seed, 2_332_836_374);
        rng.get(0, 0xffff);
        assert_eq!(rng.seed, 2_726_892_157);
        assert_eq!(
            tileset_before(&chances, 2_726_892_157).as_deref(),
            Some("early_autumn")
        );
        assert_eq!(tileset_before(&chances[..1], 2_726_892_157), None);
    }

    /// What [`zero_draw_walk`] found: how many files carried each of 7835,
    /// 7843, 7846 and 7854, the fertility each run drew, the partings, and
    /// per run the land and sea regions `find_all` opened at 7835 and 7846.
    struct ZeroDrawWalk {
        carried: [usize; 4],
        tilesets: std::collections::BTreeSet<String>,
        parted: Vec<String>,
        regions: std::collections::BTreeMap<GlRun, [(usize, usize); 2]>,
    }

    /// The land and sea regions `find_all` left: records 1..0x40 and
    /// 0x41..0x80 with cells.
    fn region_counts(regions: &Regions) -> (usize, usize) {
        let open = |r: std::ops::Range<usize>| r.filter(|&k| regions.count[k] > 0).count();
        (open(1..0x40), open(0x41..0x80))
    }

    /// **The zero-draw passes, 7835 to 7854** (`docs/MAPGEN.md` §6), on
    /// every file of `style` that carries 7805 and 7807: from the port's
    /// 7807 grid (`at_7807`), every checkpoint a file carries is checked,
    /// in order, and the first that parts is named.
    fn zero_draw_walk(
        all: &[(String, StartGrid)],
        root: &Path,
        style: i64,
        style_file: &str,
        at_7807: impl Fn(GlRun) -> (MapGrid, Draws),
    ) -> ZeroDrawWalk {
        let chances = tile_chances(root, style_file).expect("the style's tilesets");
        let mut walk = ZeroDrawWalk {
            carried: [0; 4],
            tilesets: Default::default(),
            parted: Vec::new(),
            regions: Default::default(),
        };
        for (name, g) in all.iter().filter(|(_, g)| g.style == style && g.xs > 0) {
            let (Some(before), Some(_)) = (g.at("map.cpp", 7805), g.at("map.cpp", 7807)) else {
                continue;
            };
            let run = (before.2, g.nations, g.xs, g.ys, g.map_size);
            // A one-entry `TILECHANCE` list draws nothing (§4): its one
            // tileset, as Great Sahara's and Southwest Mesa's.
            let fert = match tileset_before(&chances, before.2) {
                Some(tileset) => fertility_of(root, style_file, &tileset),
                None => fertility(root, style_file),
            }
            .expect("its fertility");
            walk.tilesets.insert(format!("{}: {fert:?}", fert.tileset));
            let partitions = fertile_partitions(&fert.baseland);
            let (mut grid, draws) = at_7807(run);
            let seed = draws.rng.seed;
            let mut regions = Regions::default();
            let (carried, parted) = (&mut walk.carried, &mut walk.parted);
            let mut check = |grid: &MapGrid, k: usize, line: i64, pass: &str| -> bool {
                let Some((_, _, s, p)) = g.at("map.cpp", line) else {
                    return true;
                };
                carried[k] += 1;
                let ours = (seed, grid.start_part(), grid.cell_part());
                let theirs = (*s, p[2], p[5]);
                if ours != theirs {
                    parted.push(format!(
                        "{name}: {line}, after {pass}: (seed, part 2, part 5) ours {ours:?} \
                         against theirs {theirs:?}"
                    ));
                    return false;
                }
                true
            };
            regions.clear_all(&mut grid);
            regions.find_all(&mut grid);
            let first = region_counts(&regions);
            grid.fix_diag_land();
            if !check(&grid, 0, 7835, "the regions and fix_diag_land") {
                continue;
            }
            grid.make_coastlines();
            if !check(&grid, 1, 7843, "make_coastlines") {
                continue;
            }
            regions.clear_all(&mut grid);
            regions.find_all(&mut grid);
            walk.regions.insert(run, [first, region_counts(&regions)]);
            if !check(&grid, 2, 7846, "the regions again") {
                continue;
            }
            let fractal = Fractal::init(g.xs, g.ys, fert.clump_factor, 0, g.seed as u32);
            grid.fill_fertile(&fractal, &partitions);
            check(&grid, 3, 7854, "fill_fertile");
        }
        walk
    }

    /// **Great Lakes' zero-draw passes, 7835 to 7854** (`docs/MAPGEN.md`
    /// §6, §15 step 2): from 7807's grid ([`great_lakes_at_7807`]), the same
    /// four checkpoints as Great Sahara's, on every Great Lakes file that
    /// carries them — the first diff of `fix_diag_land`, `make_coastlines`'
    /// `fix_lakes` and thinning, and `find_all`'s sea labels and `region2`,
    /// which Great Sahara's all-land mask cannot reach.
    #[test]
    fn great_lakes_s_zero_draw_passes_are_the_traced_7835_to_7854() {
        let (Some(all), Some(root)) = (archive(), crate::testenv::install_root()) else {
            eprintln!("skipped: no kept dumps or no install on this machine");
            return;
        };
        let root = Path::new(&root);
        let range = max_range_349(root);
        let walk = zero_draw_walk(all, root, 14, "GREATLAKES.xml", |run| {
            let (grid, draws, _) = great_lakes_at_7807(root, run, range);
            (grid, draws)
        });
        eprintln!(
            "7835, 7843, 7846, 7854: {:?} Great Lakes files, tilesets {:?}, regions {:?}",
            walk.carried, walk.tilesets, walk.regions
        );
        assert!(
            walk.parted.is_empty(),
            "{} part:\n{}",
            walk.parted.len(),
            say_partings(&walk.parted)
        );
        assert!(
            walk.carried.iter().all(|&n| n >= LAKE_FILES),
            "the checkpoints reached {:?} files",
            walk.carried
        );
    }

    /// One East Indies generator run, keyed as [`GlRun`] is.
    type EiRun = GlRun;

    /// The archive's East Indies generator runs (`MAP_STYLE` 18) and how
    /// many files carry each.
    fn east_indies_runs(all: &[(String, StartGrid)]) -> std::collections::BTreeMap<EiRun, usize> {
        let mut runs = std::collections::BTreeMap::new();
        for (_, g) in all.iter().filter(|(_, g)| g.style == 18 && g.xs > 0) {
            if let Some(before) = g.at("map.cpp", 7805) {
                *runs
                    .entry((before.2, g.nations, g.xs, g.ys, g.map_size))
                    .or_insert(0) += 1;
            }
        }
        runs
    }

    /// One East Indies run's mask from the seed at 7805: the grid, the
    /// recorded stream and what the mask leaves.
    fn east_indies_at_7807(
        root: &Path,
        run: EiRun,
        range: i32,
    ) -> (MapGrid, Draws, sim::mapgen::map_east_indies::IslandMap) {
        let (seed, nations, xs, ys, map_size) = run;
        let style = lake_style(
            root,
            "EASTINDIES.xml",
            (xs, ys, nations, map_size),
            base_edge_before(seed),
            range,
        )
        .expect("East Indies' style");
        let mut grid = MapGrid::new(xs, ys);
        let mut draws = Draws::new(seed);
        let map = sim::mapgen::map_east_indies::east_indies_make_continents(
            &mut grid, nations, style, &mut draws,
        )
        .expect("a lobby inside its allowance");
        (grid, draws, map)
    }

    /// The traces of the runs an East Indies file belongs to: a run whose
    /// kept file is `MAP_STYLE` 18 (whatever its name says — run1016's
    /// does not say), or whose gamelog's name says `eastindies`.
    fn east_indies_trace_names(all: &[(String, StartGrid)]) -> Vec<String> {
        let run_of = |g: &str| -> Option<String> {
            let rest = g.strip_prefix("gamelog-")?;
            Some(rest.split('-').next()?.to_string())
        };
        let mut runs: std::collections::BTreeSet<String> = all
            .iter()
            .filter(|(_, g)| g.style == 18)
            .filter_map(|(n, _)| run_of(n))
            .collect();
        let names: Vec<String> = filed_names(|_| true).unwrap_or_default();
        for n in names.iter().filter(|n| n.contains("eastindies")) {
            if let Some(r) = run_of(n) {
                runs.insert(r);
            }
        }
        let mut out: Vec<String> = names
            .iter()
            .filter(|n| n.starts_with("rontrace-") && n.ends_with(".log"))
            .filter(|t| runs.contains(t.trim_start_matches("rontrace-").trim_end_matches(".log")))
            .cloned()
            .collect();
        out.sort();
        out
    }

    /// Every East Indies trace's `make_continents` segment
    /// ([`islands_part`] of its setup path), read once; a trace whose
    /// segment is empty is not East Indies after all, and is dropped.
    fn island_traces(all: &[(String, StartGrid)]) -> &'static [(String, Vec<SetupDraw>)] {
        static ALL: Shared<Vec<(String, Vec<SetupDraw>)>> = Shared::new();
        ALL.get_or_init(|| {
            let paths: Vec<(String, String)> = east_indies_trace_names(all)
                .into_iter()
                .filter_map(|n| Some((crate::testenv::dump(&n)?, n)))
                .collect();
            let chunk = paths.len().div_ceil(4).max(1);
            let mut out: Vec<(String, Vec<SetupDraw>)> = std::thread::scope(|s| {
                let hands: Vec<_> = paths
                    .chunks(chunk)
                    .map(|part| {
                        s.spawn(move || {
                            part.iter()
                                .filter_map(|(p, n)| {
                                    let setup = setup_draws(Path::new(p)).ok()??;
                                    let seg = islands_part(&setup);
                                    (!seg.is_empty()).then(|| (n.clone(), seg.to_vec()))
                                })
                                .collect::<Vec<_>>()
                        })
                    })
                    .collect();
                hands
                    .into_iter()
                    .flat_map(|h| h.join().expect("a sweep thread"))
                    .collect()
            });
            out.sort_by(|a, b| a.0.cmp(&b.0));
            out
        })
    }

    /// The East Indies traces the stream check walks: a floor.
    const ISLAND_TRACES: usize = 418;

    /// **East Indies' mask, draw for draw** (`docs/MAPGEN.md` §5, §15 step
    /// 1): every East Indies trace's `make_continents` segment is, site and
    /// word, the stream the port draws from its first word on the run whose
    /// seed it opens on.
    #[test]
    fn east_indies_s_mask_is_the_traced_stream() {
        let (Some(all), Some(root)) = (archive(), crate::testenv::install_root()) else {
            eprintln!("skipped: no kept dumps or no install on this machine");
            return;
        };
        let root = Path::new(&root);
        let range = max_range_349(root);
        let runs = east_indies_runs(all);
        let ported: Vec<(
            EiRun,
            Vec<SetupDraw>,
            sim::mapgen::map_east_indies::IslandMap,
        )> = runs
            .keys()
            .map(|&run| {
                let (_, d, m) = east_indies_at_7807(root, run, range);
                (run, d.log, m)
            })
            .collect();
        let traces = island_traces(all);
        let mut walked = 0;
        let mut parted = Vec::new();
        for (name, seg) in traces {
            let opens: Vec<_> = ported
                .iter()
                .filter(|(_, log, _)| log.first().map(|x| x.1) == seg.first().map(|x| x.1))
                .collect();
            if opens.is_empty() {
                parted.push(format!(
                    "{name}: opens on {:?}, no run's 7805 seed",
                    seg.first()
                ));
                continue;
            }
            walked += 1;
            let best = opens
                .iter()
                .map(|(run, log, _)| (run, log, first_parting(log, seg)))
                .max_by_key(|(_, _, p)| p.unwrap_or(usize::MAX));
            if let Some((run, log, Some(at))) = best {
                let site = |v: &[SetupDraw]| v.get(at).map(|&(s, w)| format!("{s:#x} word {w:#x}"));
                parted.push(format!(
                    "{name}: run {run:?}, draw {at} of ours {} / theirs {}: ours {:?}, theirs {:?}",
                    log.len(),
                    seg.len(),
                    site(log),
                    site(seg)
                ));
            }
        }
        eprintln!(
            "East Indies mask: {walked} traces walked of {} read, runs {:?}",
            traces.len(),
            ported
                .iter()
                .map(|(r, l, m)| (r, l.len(), m.restarts, m.islands))
                .collect::<Vec<_>>()
        );
        assert!(
            parted.is_empty(),
            "{} part:\n{}",
            parted.len(),
            say_partings(&parted)
        );
        assert!(
            walked >= ISLAND_TRACES,
            "the stream check walked {walked} traces"
        );
    }

    /// The East Indies files carrying 7805 and 7807: a floor.
    const ISLAND_FILES: usize = 202;

    /// **Warring States' mask, draw for draw** (`docs/MAPGEN.md` §37, item
    /// 4211): run1122's trace (`cover=1`, no setup trace in its preamble, so
    /// no file of the archive) against the port from the segment's first
    /// word, on its lobby as `GAMEINFO` prints it — Small (60×60, the start
    /// harness's extent, diff-backed), two seats on team 8 — every draw's
    /// site and word ([`warring_states_part`]).
    #[test]
    fn warring_states_s_mask_is_the_traced_stream() {
        let (Some(path), Some(root)) = (
            crate::testenv::dump("rontrace-run1122.log"),
            crate::testenv::install_root(),
        ) else {
            eprintln!("skipped: no kept dumps or no install on this machine");
            return;
        };
        let root = Path::new(&root);
        let setup = setup_draws(Path::new(&path))
            .expect("a readable trace")
            .expect("a trace");
        let seg = warring_states_part(&setup);
        let &(_, seed) = seg.first().expect("run1122 holds Warring States' draws");
        let (n, nations, map_size) = (60, 2, 2);
        let style = lake_style(
            root,
            "WARRINGSTATES.xml",
            (n, n, nations, map_size),
            base_edge_before(seed),
            max_range_349(root),
        )
        .expect("the style's `Map` fields");
        let mut teams = [None; 8];
        teams[0] = Some(8);
        teams[1] = Some(8);
        let mut grid = MapGrid::new(n, n);
        let mut d = Draws::new(seed);
        let m = sim::mapgen::map_warring_states::warring_states_make_continents(
            &mut grid, nations, &teams, style, &mut d,
        );
        eprintln!(
            "run1122: {} draws theirs, {} ours, {m:?}",
            seg.len(),
            d.log.len()
        );
        let parted = stream_parts("run1122", "the mask", &d.log, seg);
        assert!(parted.is_none(), "{}", parted.unwrap_or_default());
        assert!(m.is_ok(), "the port refused: {m:?}");
    }

    /// **British Isles' mask, draw for draw** (`docs/MAPGEN.md` §37, item
    /// 4211): on every British Isles start dump whose run kept a draw-site
    /// trace, the port run from the trace's first `make_continents` word
    /// draws the trace's segment ([`british_isles_part`]), site and word.
    /// Run1127 carries no checkpoint, so the stream's first word stands in
    /// for 7805's seed; run316's 7805 is checked by the start harness.
    #[test]
    fn british_isles_s_mask_is_the_traced_stream() {
        let (Some(all), Some(root)) = (archive(), crate::testenv::install_root()) else {
            eprintln!("skipped: no kept dumps or no install on this machine");
            return;
        };
        let root = Path::new(&root);
        let range = max_range_349(root);
        let run_of = |n: &str| {
            n.strip_prefix("gamelog-")
                .and_then(|r| r.split('-').next())
                .map(str::to_string)
        };
        let mut walked: Vec<(String, Vec<SetupDraw>)> = Vec::new();
        for (name, g) in all.iter().filter(|(_, g)| g.style == 22 && g.xs > 0) {
            let Some(run) = run_of(name) else { continue };
            let Some(path) = crate::testenv::dump(&format!("rontrace-{run}.log")) else {
                continue;
            };
            let setup = setup_draws(Path::new(&path))
                .expect("a readable trace")
                .expect("a trace");
            let seg = british_isles_part(&setup);
            let Some(&(_, seed)) = seg.first() else {
                panic!("{name}: the trace holds no British Isles draw");
            };
            let style = lake_style(
                root,
                "BRITISHISLES.xml",
                (g.xs, g.ys, g.nations, g.map_size),
                base_edge_before(seed),
                range,
            )
            .expect("the style's `Map` fields");
            let mut grid = MapGrid::new(g.xs, g.ys);
            let mut d = Draws::new(seed);
            let m = sim::mapgen::map_british_isles::british_isles_make_continents(
                &mut grid, g.nations, style, &mut d,
            )
            .expect("a lobby the port carries");
            eprintln!("{name}: {} draws, {m:?}", seg.len());
            let parted = stream_parts(name, "the mask", &d.log, seg);
            assert!(parted.is_none(), "{}", parted.unwrap_or_default());
            walked.push((run, d.log));
        }
        // A British Isles capture with no setup trace in its preamble
        // (run1127) is not in the archive; its trace's segment is held to the
        // walked stream that opens on the same word — the same lobby's map.
        let names = filed_names(|n| n.starts_with("gamelog-") && n.contains("britishisles"))
            .unwrap_or_default();
        let mut lent = 0;
        for name in names {
            let Some(run) = run_of(&name) else { continue };
            if walked.iter().any(|(r, _)| *r == run) {
                continue;
            }
            let Some(path) = crate::testenv::dump(&format!("rontrace-{run}.log")) else {
                continue;
            };
            let setup = setup_draws(Path::new(&path))
                .expect("a readable trace")
                .expect("a trace");
            let seg = british_isles_part(&setup);
            let (_, ours) = walked
                .iter()
                .find(|(_, log)| log.first() == seg.first())
                .unwrap_or_else(|| panic!("{name}: no walked stream opens on {:x?}", seg.first()));
            let parted = stream_parts(&name, "the mask", ours, seg);
            assert!(parted.is_none(), "{}", parted.unwrap_or_default());
            lent += 1;
        }
        eprintln!("British Isles mask: {} walked, {lent} lent", walked.len());
        assert!(
            walked.len() + lent >= 2,
            "the mask checked {} traces",
            walked.len() + lent
        );
    }

    /// **East Indies' mask at `map.cpp` 7807** (`docs/MAPGEN.md` §5, §15
    /// step 1): from the seed at 7805, the port lands on 7807's seed, part
    /// 2 and part 5 on every East Indies file that carries both.
    #[test]
    fn east_indies_s_mask_is_the_traced_7807() {
        let (Some(all), Some(root)) = (archive(), crate::testenv::install_root()) else {
            eprintln!("skipped: no kept dumps or no install on this machine");
            return;
        };
        let root = Path::new(&root);
        let range = max_range_349(root);
        let mut files = 0;
        let mut parted = Vec::new();
        for (name, g) in all.iter().filter(|(_, g)| g.style == 18) {
            if g.xs <= 0 {
                eprintln!("{name}: no grid size in its head");
                continue;
            }
            let (Some(before), Some(after)) = (g.at("map.cpp", 7805), g.at("map.cpp", 7807)) else {
                continue;
            };
            let run = (before.2, g.nations, g.xs, g.ys, g.map_size);
            let (grid, draws, _) = east_indies_at_7807(root, run, range);
            let ours = (draws.rng.seed, grid.start_part(), grid.cell_part());
            let theirs = (after.2, after.3[2], after.3[5]);
            if ours != theirs {
                parted.push(format!(
                    "{name}: run {run:?}: (seed, part 2, part 5) ours {ours:?} against theirs \
                     {theirs:?}; starts {:?} {:?}",
                    grid.starts[0].list, grid.starts[1].list
                ));
            }
            files += 1;
        }
        eprintln!(
            "7807: {files} East Indies files, runs {:?}",
            east_indies_runs(all)
        );
        assert!(
            parted.is_empty(),
            "{} part:\n{}",
            parted.len(),
            say_partings(&parted)
        );
        assert!(
            files >= ISLAND_FILES,
            "the 7807 check reached {files} files"
        );
        let pinned = MAPGEN
            .styles
            .iter()
            .find(|s| s.map == "EastIndies")
            .expect("MAPGEN's EastIndies row");
        assert_eq!(
            pinned.ported, EAST_INDIES_CHECKED,
            "an East Indies phase was ported or lost: re-pin `floors::MAPGEN` \
             and the handoff's `Mapgen:` line"
        );
    }

    /// Each Great Lakes run's grid and stream through `place_all` (7859),
    /// from 7807 ([`great_lakes_at_7807`]) and 3819's passes: the file's
    /// world seed feeds the fractal, and the tileset is the one drawn before
    /// `base_edge` ([`tileset_before`]).
    fn great_lakes_at_7859(
        root: &Path,
        g: &StartGrid,
        run: GlRun,
        range: i32,
    ) -> (MapGrid, Draws, String) {
        let chances = tile_chances(root, "GREATLAKES.xml").expect("GREATLAKES.xml's tilesets");
        let tileset = tileset_before(&chances, run.0).expect("a drawn tileset");
        let fert = fertility_of(root, "GREATLAKES.xml", &tileset).expect("its fertility");
        let (mut grid, draws, _) = great_lakes_at_7807(root, run, range);
        let mut regions = Regions::default();
        regions.clear_all(&mut grid);
        regions.find_all(&mut grid);
        grid.fix_diag_land();
        grid.make_coastlines();
        regions.clear_all(&mut grid);
        regions.find_all(&mut grid);
        let fractal = Fractal::init(g.xs, g.ys, fert.clump_factor, 0, g.seed as u32);
        grid.fill_fertile(&fractal, &fertile_partitions(&fert.baseland));
        // The regions `place_all`'s region patterns list (more than five
        // cells): land 1..0x40, water 0x40..0x7f — the lake oil's list.
        let mut sizes = std::collections::BTreeMap::<i16, usize>::new();
        for c in &grid.cells {
            *sizes.entry(c.region).or_default() += 1;
        }
        let listed = |r: std::ops::Range<i16>| {
            sizes
                .iter()
                .filter(|&(k, &n)| r.contains(k) && n > 5)
                .count()
        };
        eprintln!(
            "{} nations: {} land and {} water regions over five cells",
            run.1,
            listed(1..0x40),
            listed(0x40..0x7f)
        );
        let inputs = place_all_inputs_of(root, "GREATLAKES.xml", &tileset, run.2, run.3, 14)
            .expect("Great Lakes' place_all inputs");
        let mut d = Draws::new(draws.rng.seed);
        place_all(&mut grid, &mut d, &inputs);
        (grid, d, tileset)
    }

    /// **`place_all` on Great Lakes, draw for draw** (`docs/MAPGEN.md` §7,
    /// §15 step 3): from the 7854 grid 3819 checks, the port's tagged stream
    /// against every Great Lakes trace's `place_all` segment
    /// ([`place_all_part`] of [`make_draws`]), site and word, then seed,
    /// part 2 and part 5 at 7859 on every Great Lakes file that carries it —
    /// the first run of the water arms: the lake-oil group's water regions,
    /// the coast spacing against lakes, and `drop_tile`'s COAST rewrite.
    #[test]
    fn great_lakes_s_place_all_is_the_traced_stream_and_7859() {
        let (Some(all), Some(traces), Some(root)) =
            (archive(), make_traces(), crate::testenv::install_root())
        else {
            eprintln!("skipped: no kept dumps or no install on this machine");
            return;
        };
        let root = Path::new(&root);
        let range = max_range_349(root);
        let mut ported: std::collections::BTreeMap<GlRun, (MapGrid, Draws, String)> =
            Default::default();
        for (_, g) in all.iter().filter(|(_, g)| g.style == 14 && g.xs > 0) {
            let Some(before) = g.at("map.cpp", 7805) else {
                continue;
            };
            let run = (before.2, g.nations, g.xs, g.ys, g.map_size);
            ported
                .entry(run)
                .or_insert_with(|| great_lakes_at_7859(root, g, run, range));
        }
        // The team lobby (run1077's, a human and two computers) logs no
        // checksum and so no start grid; its setup path is the 2-nation
        // run's to 7805, and `place_all` is the first reader of the count.
        let two: Vec<(GlRun, StartGrid)> = all
            .iter()
            .filter(|(_, g)| g.style == 14 && g.xs > 0 && g.nations == 2)
            .filter_map(|(_, g)| {
                Some((
                    (g.at("map.cpp", 7805)?.2, 3, g.xs, g.ys, g.map_size),
                    g.clone(),
                ))
            })
            .take(1)
            .collect();
        for (run, g) in &two {
            ported
                .entry(*run)
                .or_insert_with(|| great_lakes_at_7859(root, g, *run, range));
        }
        let names = traces_of("greatlakes");
        let lakes: Vec<_> = traces
            .iter()
            .filter(|(n, _)| names.binary_search(n).is_ok())
            .collect();
        let logs: Vec<(GsRun, Vec<SetupDraw>)> = ported
            .iter()
            .map(|(r, (_, d, _))| ((r.0, r.1, r.2, r.3, 0), d.log.clone()))
            .collect();
        let (met, parted) = stream_partings(&lakes, &logs, place_all_part);
        eprintln!(
            "Great Lakes place_all: {} traces with a segment, met whole {met:?}, runs {:?}",
            lakes.len(),
            ported
                .iter()
                .map(|(r, (_, d, t))| (r, d.log.len(), t))
                .collect::<Vec<_>>()
        );
        assert!(
            parted.is_empty(),
            "{} Great Lakes traces part from the port's place_all:\n{}",
            parted.len(),
            say_partings(&parted)
        );
        assert!(
            lakes.len() >= LAKE_PLACE_ALL_TRACES,
            "the place_all stream walked {} Great Lakes traces",
            lakes.len()
        );
        let mut files = 0;
        let mut parted = Vec::new();
        for (name, g) in all.iter().filter(|(_, g)| g.style == 14 && g.xs > 0) {
            let (Some(before), Some((_, _, seed, p))) =
                (g.at("map.cpp", 7805), g.at("map.cpp", 7859))
            else {
                continue;
            };
            let run = (before.2, g.nations, g.xs, g.ys, g.map_size);
            let (grid, d, _) = &ported[&run];
            let ours = (d.rng.seed, grid.start_part(), grid.cell_part());
            let theirs = (*seed, p[2], p[5]);
            if ours != theirs {
                parted.push(format!(
                    "{name}: 7859 (seed, part 2, part 5) ours {ours:?} against theirs {theirs:?}"
                ));
            }
            files += 1;
        }
        for (run, (grid, _, _)) in &ported {
            let count = |bit: u16| grid.cells.iter().filter(|c| c.flags & bit != 0).count();
            eprintln!(
                "{run:?}: forest, mountain, rock, oil cells {:?}",
                [0x20, 0x10, 0x8, 0x800].map(count)
            );
        }
        eprintln!("7859: {files} Great Lakes files");
        assert!(
            parted.is_empty(),
            "{} part:\n{}",
            parted.len(),
            say_partings(&parted)
        );
        assert!(files >= LAKE_FILES, "the 7859 check reached {files} files");
    }

    /// **Step 3's tail on Great Lakes** (`docs/MAPGEN.md` §7, §15 step 3):
    /// `nubify_forest` (7865) and the base passes with `fix_transitions`
    /// (7870) after the port's `place_all`, 7861 between them — the stream
    /// draw for draw against every Great Lakes trace through the last groups
    /// draw, both lobbies, then seed, part 2 and part 5 at each checkpoint on
    /// every file that carries it. `change_coast_base`'s first run: Great
    /// Sahara has no COAST cell.
    #[test]
    fn great_lakes_s_group_tail_is_the_traced_stream_and_7861_to_7870() {
        let (Some(all), Some(traces), Some(root)) =
            (archive(), make_traces(), crate::testenv::install_root())
        else {
            eprintln!("skipped: no kept dumps or no install on this machine");
            return;
        };
        let root = Path::new(&root);
        let range = max_range_349(root);
        let mut runs: std::collections::BTreeMap<GlRun, (&StartGrid, Vec<&StartGrid>)> =
            Default::default();
        for (_, g) in all.iter().filter(|(_, g)| g.style == 14 && g.xs > 0) {
            let Some(before) = g.at("map.cpp", 7805) else {
                continue;
            };
            let run = (before.2, g.nations, g.xs, g.ys, g.map_size);
            runs.entry(run).or_insert((g, Vec::new())).1.push(g);
            // The team lobby's 3-nation run (no start grid of its own).
            runs.entry((run.0, 3, run.2, run.3, run.4))
                .or_insert((g, Vec::new()));
        }
        let mut logs = Vec::new();
        let mut files = [0usize; 3];
        let mut parted = Vec::new();
        let mut coast = 0;
        for (run, (g0, gs)) in &runs {
            let (mut grid, mut d, tileset) = great_lakes_at_7859(root, g0, *run, range);
            let ts = tileset_groups(root, &tileset).expect("the drawn tileset's groups");
            coast += grid.cells.iter().filter(|c| c.flags & 4 != 0).count();
            let mut check = |grid: &MapGrid, d: &Draws, k: usize, line: i64| {
                for g in gs {
                    let Some((_, _, seed, p)) = g.at("map.cpp", line) else {
                        continue;
                    };
                    files[k] += 1;
                    let ours = (d.rng.seed, grid.start_part(), grid.cell_part());
                    if ours != (*seed, p[2], p[5]) {
                        parted.push(format!(
                            "{run:?} at {line}: (seed, part 2, part 5) ours {ours:?} against \
                             theirs {:?}",
                            (*seed, p[2], p[5])
                        ));
                        return;
                    }
                }
            };
            check_player_forest(&mut grid, sim::core::tuning::Tuning::RON.city_center_radius);
            check(&grid, &d, 0, 7861);
            nubify_forest(&mut grid, &mut d);
            check(&grid, &d, 1, 7865);
            change_bases(&mut grid, &mut d, &ts);
            check(&grid, &d, 2, 7870);
            let by = |r: std::ops::Range<u32>| d.log.iter().filter(|(s, _)| r.contains(s)).count();
            let passes = [
                by(0x006a_93b0..0x006a_9a60),
                by(0x006a_9a60..0x006a_9c10),
                by(0x006a_9c10..0x006a_9dc0),
                by(0x006a_9dc0..0x006a_9f70),
                by(0x006a_1f30..0x006a_2320),
            ];
            eprintln!(
                "{} nations: nubify_forest, change_forest/mountain/coast_base, \
                 nubify_transitions draws {passes:?}",
                run.1
            );
            assert!(passes[3] > 0, "change_coast_base drew nothing: {passes:?}");
            logs.push(((run.0, run.1, run.2, run.3, 0), d.log));
        }
        let names = traces_of("greatlakes");
        let lakes: Vec<_> = traces
            .iter()
            .filter(|(n, _)| names.binary_search(n).is_ok())
            .collect();
        let (met, stream) = stream_partings(&lakes, &logs, groups_part);
        eprintln!(
            "Great Lakes group tail: met whole {met:?}, lengths {:?}; 7861, 7865, 7870 on \
             {files:?} files; {coast} COAST cells entering",
            logs.iter().map(|(r, l)| (r.1, l.len())).collect::<Vec<_>>()
        );
        assert!(
            stream.is_empty(),
            "{} Great Lakes traces part from the port's groups and tail:\n{}",
            stream.len(),
            say_partings(&stream)
        );
        assert!(
            parted.is_empty(),
            "{} part:\n{}",
            parted.len(),
            say_partings(&parted)
        );
        assert!(
            lakes.len() >= LAKE_PLACE_ALL_TRACES && files.iter().all(|&n| n >= LAKE_FILES),
            "the tail walked {} traces and {files:?} files",
            lakes.len()
        );
    }

    /// **Resources on Great Lakes** (`docs/MAPGEN.md` §8, §15 step 4, item
    /// 3826): from each run's 7870 grid (3822's chain), nothing moves through
    /// 7877 and 7880, then `Map::place_resources` — the whole stream from
    /// `place_all` to `compute_all_vals`, draw for draw against every Great
    /// Lakes trace, both lobbies, then seed, part 2 and part 5 at 7877, 7880
    /// and 7927 on every file that carries it. The first run of the water
    /// arms: the style's `FISH ` row is a `world` Fish over the lakes.
    #[test]
    fn great_lakes_s_resources_are_the_traced_stream_and_7927() {
        let (Some(all), Some(traces), Some(root)) =
            (archive(), make_traces(), crate::testenv::install_root())
        else {
            eprintln!("skipped: no kept dumps or no install on this machine");
            return;
        };
        let root = Path::new(&root);
        let range = max_range_349(root);
        let mut runs: std::collections::BTreeMap<GlRun, (&StartGrid, Vec<&StartGrid>)> =
            Default::default();
        for (_, g) in all.iter().filter(|(_, g)| g.style == 14 && g.xs > 0) {
            let Some(before) = g.at("map.cpp", 7805) else {
                continue;
            };
            let run = (before.2, g.nations, g.xs, g.ys, g.map_size);
            runs.entry(run).or_insert((g, Vec::new())).1.push(g);
            // The team lobby's 3-nation run (no start grid of its own).
            runs.entry((run.0, 3, run.2, run.3, run.4))
                .or_insert((g, Vec::new()));
        }
        let mut logs = Vec::new();
        let mut files = [0usize; 3];
        let mut parted = Vec::new();
        let mut placed = Vec::new();
        for (run, (g0, gs)) in &runs {
            let (mut grid, mut d, tileset) = great_lakes_at_7859(root, g0, *run, range);
            let ts = tileset_groups(root, &tileset).expect("the drawn tileset's groups");
            check_player_forest(&mut grid, sim::core::tuning::Tuning::RON.city_center_radius);
            nubify_forest(&mut grid, &mut d);
            change_bases(&mut grid, &mut d, &ts);
            let mut check = |grid: &MapGrid, d: &Draws, k: usize, line: i64| {
                for g in gs {
                    let Some((_, _, seed, p)) = g.at("map.cpp", line) else {
                        continue;
                    };
                    files[k] += 1;
                    let ours = (
                        d.rng.seed,
                        grid.start_part(),
                        grid.cell_part(),
                        grid.tile_part(),
                    );
                    if ours != (*seed, p[2], p[5], p[6]) {
                        parted.push(format!(
                            "{run:?} at {line}: (seed, parts 2, 5, 6) ours {ours:?} against \
                             theirs {:?}",
                            (*seed, p[2], p[5], p[6])
                        ));
                        return;
                    }
                }
            };
            check(&grid, &d, 0, 7877);
            check(&grid, &d, 1, 7880);
            let inputs = resource_inputs(root, "GREATLAKES.xml", run.2, run.3, run.1)
                .expect("Great Lakes' rows");
            let n = place_resources(&mut grid, &mut d, &inputs, run.1);
            check(&grid, &d, 2, 7927);
            let fish = grid.goods.iter().flatten().filter(|g| g.0 == 6).count();
            placed.push((run.1, n, fish));
            logs.push(((run.0, run.1, run.2, run.3, 0), d.log));
        }
        let names = traces_of("greatlakes");
        let lakes: Vec<_> = traces
            .iter()
            .filter(|(n, _)| names.binary_search(n).is_ok())
            .collect();
        let (met, stream) = stream_partings(&lakes, &logs, resources_part);
        eprintln!(
            "Great Lakes resources: placed (nations, objects, fish) {placed:?}; met whole {met:?}, \
             lengths {:?}; 7877, 7880, 7927 on {files:?} files",
            logs.iter().map(|(r, l)| (r.1, l.len())).collect::<Vec<_>>()
        );
        assert!(
            stream.is_empty(),
            "{} Great Lakes traces part from the port's resources:\n{}",
            stream.len(),
            say_partings(&stream)
        );
        assert!(
            parted.is_empty(),
            "{} part:\n{}",
            parted.len(),
            say_partings(&parted)
        );
        assert!(
            placed.iter().all(|&(_, _, fish)| fish > 0),
            "a run placed no Fish: {placed:?}"
        );
        assert!(
            lakes.len() >= LAKE_PLACE_ALL_TRACES && files.iter().all(|&n| n >= LAKE_FILES),
            "the resources walked {} traces and {files:?} files",
            lakes.len()
        );
    }

    /// **Values on Great Lakes** (`docs/MAPGEN.md` §9, §15 step 5, item
    /// 3830): from each run's 7927 grid (3826's chain),
    /// `World::adjust_for_blocking` — seed and parts 2, 5 and 6 at 7937 —
    /// then `World::compute_all_vals`: the whole stream from `place_all`
    /// through the last value draw, draw for draw against every Great Lakes
    /// trace, both lobbies, then seed and parts 2, 5 and 6 at 7945 on every
    /// file that carries it. The first run of the water arms Great Sahara
    /// cannot part: open water draws nothing, the water count and its two
    /// factors, and the region-size factors over the lakes.
    #[test]
    fn great_lakes_s_values_are_the_traced_stream_and_7937_and_7945() {
        let (Some(all), Some(traces), Some(root)) =
            (archive(), make_traces(), crate::testenv::install_root())
        else {
            eprintln!("skipped: no kept dumps or no install on this machine");
            return;
        };
        let root = Path::new(&root);
        let range = max_range_349(root);
        let makes = land_makes(root).expect("rules.xml's LANDS");
        let mut runs: std::collections::BTreeMap<GlRun, (&StartGrid, Vec<&StartGrid>)> =
            Default::default();
        for (_, g) in all.iter().filter(|(_, g)| g.style == 14 && g.xs > 0) {
            let Some(before) = g.at("map.cpp", 7805) else {
                continue;
            };
            let run = (before.2, g.nations, g.xs, g.ys, g.map_size);
            runs.entry(run).or_insert((g, Vec::new())).1.push(g);
            // The team lobby's 3-nation run (no start grid of its own).
            runs.entry((run.0, 3, run.2, run.3, run.4))
                .or_insert((g, Vec::new()));
        }
        let mut logs = Vec::new();
        let mut files = [0usize; 2];
        let mut parted = Vec::new();
        let mut wrote = Vec::new();
        for (run, (g0, gs)) in &runs {
            let (mut grid, mut d, tileset) = great_lakes_at_7859(root, g0, *run, range);
            let ts = tileset_groups(root, &tileset).expect("the drawn tileset's groups");
            nubify_forest(&mut grid, &mut d);
            change_bases(&mut grid, &mut d, &ts);
            let inputs = resource_inputs(root, "GREATLAKES.xml", run.2, run.3, run.1)
                .expect("Great Lakes' rows");
            place_resources(&mut grid, &mut d, &inputs, run.1);
            let mut check = |grid: &MapGrid, d: &Draws, k: usize, line: i64| {
                for g in gs {
                    let Some((_, _, seed, p)) = g.at("map.cpp", line) else {
                        continue;
                    };
                    files[k] += 1;
                    let ours = (
                        d.rng.seed,
                        grid.start_part(),
                        grid.cell_part(),
                        grid.tile_part(),
                    );
                    if ours != (*seed, p[2], p[5], p[6]) {
                        parted.push(format!(
                            "{run:?} at {line}: (seed, parts 2, 5, 6) ours {ours:?} against \
                             theirs {:?}",
                            (*seed, p[2], p[5], p[6])
                        ));
                        return;
                    }
                }
            };
            let groups = place_all_inputs_of(root, "GREATLAKES.xml", &tileset, run.2, run.3, 14)
                .expect("Great Lakes' place_all inputs");
            // What the arms Great Sahara cannot part would need here: an
            // ocean cell on the map's border (the 0x2000 edge), a `SANDY`
            // cell (`wet`'s land 1), the coast cells' own `land` (record 3
            // over it), and a rough coast cell (the square's exemption).
            let border = grid
                .cells
                .iter()
                .enumerate()
                .filter(|&(i, c)| {
                    let (x, y) = (i as i32 % grid.xs, i as i32 / grid.xs);
                    c.is_ocean() && (x == 0 || y == 0 || x == grid.xs - 1 || y == grid.ys - 1)
                })
                .count();
            let sandy = grid.cells.iter().filter(|c| c.land == 1).count();
            let coast_lands: std::collections::BTreeSet<i8> = grid
                .cells
                .iter()
                .filter(|c| c.flags & sim::mapgen::terrain_groups::flag::COAST != 0)
                .map(|c| c.land)
                .collect();
            let rough_coast = grid
                .cells
                .iter()
                .filter(|c| {
                    c.flags & sim::mapgen::terrain_groups::flag::COAST != 0
                        && (c.flags & 0x70 != 0
                            || (c.flags & sim::mapgen::terrain_groups::flag::ROCK == 0
                                && (c.land == 4 || c.land == 5)))
                })
                .count();
            eprintln!(
                "{} nations at 7927: border ocean {border}, sandy {sandy}, coast lands \
                 {coast_lands:?}, rough coast {rough_coast}",
                run.1
            );
            let mut regions = regions_of(&grid);
            adjust_for_blocking(&mut grid, &mut regions, &groups.templates);
            check(&grid, &d, 0, 7937);
            let before = d.log.len();
            compute_all_vals(&mut grid, &mut d, &makes);
            let dry = grid.cells.iter().filter(|c| !c.is_ocean()).count();
            assert_eq!(d.log.len() - before, dry, "one draw a non-water cell");
            // The water arms reach the grid: a dry cell with water in its
            // rings, and a cell in a region under a sixteenth of the map.
            let size = grid.xs * grid.ys;
            let mut region_size = [0i32; 0x80];
            for c in &grid.cells {
                region_size[c.region as usize] += 1;
            }
            let small = grid
                .cells
                .iter()
                .filter(|c| !c.is_ocean() && region_size[c.region as usize] < size / 16)
                .count();
            // A coast cell counts no food (record 3); a dry cell whose
            // rings hold four or fewer food slots is where that shows.
            let lean = grid
                .cells
                .iter()
                .filter(|c| !c.is_ocean() && c.goods & 1 == 0)
                .count();
            wrote.push((run.1, dry, small, lean));
            check(&grid, &d, 1, 7945);
            logs.push(((run.0, run.1, run.2, run.3, 0), d.log));
        }
        let names = traces_of("greatlakes");
        let lakes: Vec<_> = traces
            .iter()
            .filter(|(n, _)| names.binary_search(n).is_ok())
            .collect();
        let (met, stream) = stream_partings(&lakes, &logs, |s| s);
        eprintln!(
            "Great Lakes values: (nations, value draws, small-region cells, foodless cells) \
             {wrote:?}; met whole {met:?}; 7937, 7945 on {files:?} files"
        );
        assert!(
            stream.is_empty(),
            "{} Great Lakes traces part from the port's values:\n{}",
            stream.len(),
            say_partings(&stream)
        );
        assert!(
            parted.is_empty(),
            "{} part:\n{}",
            parted.len(),
            say_partings(&parted)
        );
        assert!(
            met.len() >= 2
                && lakes.len() >= LAKE_PLACE_ALL_TRACES
                && files.iter().all(|&n| n >= LAKE_FILES),
            "the values met {met:?} on {} traces and {files:?} files",
            lakes.len()
        );
    }

    /// Each Great Lakes run's grid and stream at `map.cpp` 7945, after
    /// `compute_all_vals`: [`great_lakes_at_7859`] and the chain 3822, 3826
    /// and 3830 check, in their order.
    fn great_lakes_at_7945(
        root: &Path,
        g: &StartGrid,
        run: GlRun,
        range: i32,
        makes: &sim::mapgen::map_values::LandMakes,
    ) -> (MapGrid, Draws) {
        let (mut grid, mut d, tileset) = great_lakes_at_7859(root, g, run, range);
        let ts = tileset_groups(root, &tileset).expect("the drawn tileset's groups");
        nubify_forest(&mut grid, &mut d);
        change_bases(&mut grid, &mut d, &ts);
        let inputs = resource_inputs(root, "GREATLAKES.xml", run.2, run.3, run.1)
            .expect("Great Lakes' rows");
        place_resources(&mut grid, &mut d, &inputs, run.1);
        let groups = place_all_inputs_of(root, "GREATLAKES.xml", &tileset, run.2, run.3, 14)
            .expect("Great Lakes' place_all inputs");
        let mut regions = regions_of(&grid);
        adjust_for_blocking(&mut grid, &mut regions, &groups.templates);
        compute_all_vals(&mut grid, &mut d, makes);
        (grid, d)
    }

    /// The records `Terrain::init` prints before `check_and_set_halfland`'s
    /// return: `setup.cpp` 734 through `Terrain.cpp` 706, in trace order.
    fn before_halfland_records(g: &StartGrid) -> &[(String, i64, u32, [u32; 16])] {
        let from = g
            .checksums
            .iter()
            .position(|(f, l, _, _)| f == "setup.cpp" && *l == 734);
        let to = g
            .checksums
            .iter()
            .position(|(f, l, _, _)| f == "Terrain.cpp" && *l == 706);
        match (from, to) {
            (Some(a), Some(b)) if a <= b => &g.checksums[a..=b],
            _ => &[],
        }
    }

    /// **`Terrain::init` without heights on Great Lakes** (`docs/MAPGEN.md`
    /// §10, §15 step 6, item 3832): from each run's 7945 grid
    /// ([`great_lakes_at_7945`]), `Map::make`'s `sea_map` write —
    /// `GREATLAKES.xml`'s 1, part 4 at 734 — and seed and parts 2, 5, 6 and
    /// 10–13 at every record from 734 to 706 on every Great Lakes file. Then
    /// the half-land gate opens: `generate_land_lists`' flags gate the lake
    /// shore, the port refuses `_wcoord`'s body by name (a corner height
    /// against −30.0f decides it, step 7's), and every cell the start dump
    /// prints `HALFLAND` — set only by `mark_halfwater`, which only a gated
    /// cell reaches — is one the port gates. 720, where parts 5, 6 and 10–12
    /// move, is the first record the port does not reach.
    #[test]
    fn great_lakes_s_terrain_init_is_734_to_706_and_its_gate() {
        let (Some(all), Some(root)) = (archive(), crate::testenv::install_root()) else {
            eprintln!("skipped: no kept dumps or no install on this machine");
            return;
        };
        let root = Path::new(&root);
        let range = max_range_349(root);
        let makes = land_makes(root).expect("rules.xml's LANDS");
        let sea = sea_map(root, "GREATLAKES.xml").expect("GREATLAKES.xml's SEA_MAP");
        assert_eq!(sea, 1, "Great Lakes' SEA_MAP");
        let mut runs: std::collections::BTreeMap<GlRun, (&StartGrid, Vec<&StartGrid>)> =
            Default::default();
        for (_, g) in all.iter().filter(|(_, g)| g.style == 14 && g.xs > 0) {
            let Some(before) = g.at("map.cpp", 7805) else {
                continue;
            };
            let run = (before.2, g.nations, g.xs, g.ys, g.map_size);
            runs.entry(run).or_insert((g, Vec::new())).1.push(g);
        }
        // Every Great Lakes file with the span, and those without the start
        // grid or the 7805 record a run is keyed on.
        let carried: Vec<&str> = all
            .iter()
            .filter(|(_, g)| g.style == 14 && !before_halfland_records(g).is_empty())
            .filter(|(_, g)| g.xs == 0 || g.at("map.cpp", 7805).is_none())
            .map(|(n, _)| n.as_str())
            .collect();
        eprintln!(
            "734..706 on {} files no run keys: {carried:?}",
            carried.len()
        );
        let (mut files, mut records, mut dumps) = (0, 0, 0);
        for (run, (g0, gs)) in &runs {
            let (mut grid, d) = great_lakes_at_7945(root, g0, *run, range, &makes);
            let coord = coord_flags(&grid);
            let gated: Vec<usize> = (0..coord.len())
                .filter(|&i| coord[i] & coord::GATE_MASK != 0)
                .collect();
            let count = |bit: u16| coord.iter().filter(|&&f| f & bit != 0).count();
            eprintln!(
                "{} nations: CoordInfo NONE {}, 0x4 {}, 0x20 {}, OCEAN {}, shallow (0x80) {}; \
                 gated (0x84) {}",
                run.1,
                count(coord::NONE_CELL),
                count(coord::GATE_HALF),
                count(coord::COASTAL),
                count(coord::OCEAN),
                count(coord::SHALLOW),
                gated.len()
            );
            let parts = HalfLand::default().parts().expect("the lists start empty");
            let ours = (
                d.rng.seed,
                grid.start_part(),
                grid.cell_part(),
                grid.tile_part(),
                parts,
            );
            for g in gs {
                let (Some(before), Some(after)) = (g.at("map.cpp", 7945), g.at("setup.cpp", 734))
                else {
                    continue;
                };
                assert_eq!(
                    adler_rewrite(
                        before.3[4],
                        PART4_LEN,
                        PART4_SEA_MAP_AT,
                        &WORLD_SEA_MAP_BEFORE.to_le_bytes(),
                        &sea_map_after_make(WORLD_SEA_MAP_BEFORE, sea).to_le_bytes()
                    ),
                    after.3[4],
                    "part 4 at 734 on a {}-nation file",
                    run.1
                );
                let reached = before_halfland_records(g);
                assert!(!reached.is_empty(), "a file with 734 and no 706");
                for (f, l, seed, p) in reached {
                    assert_eq!(
                        ours,
                        (*seed, p[2], p[5], p[6], [p[10], p[11], p[12], p[13]]),
                        "(seed, parts 2, 5, 6, 10–13) at {f} {l} on a {}-nation file",
                        run.1
                    );
                    assert_eq!(p[4], after.3[4], "part 4 moved after 734, at {f} {l}");
                    records += 1;
                }
                // 720 is `check_and_set_halfland`'s return: the first record
                // a height decides, and it moves on every file.
                let at720 = g.at("Terrain.cpp", 720).expect("720 after 706");
                assert_ne!(
                    (at720.3[5], at720.3[6]),
                    (ours.2, ours.3),
                    "720 stood still on a Great Lakes file"
                );
                files += 1;
                if let Some(cells) = &g.cells {
                    let half: Vec<usize> = (0..cells.len())
                        .filter(|&i| cells[i].flags & 0x100 != 0)
                        .collect();
                    let outside: Vec<(i32, i32)> = half
                        .iter()
                        .filter(|&&i| coord[i] & coord::GATE_MASK == 0)
                        .map(|&i| (i as i32 % grid.xs, i as i32 / grid.xs))
                        .collect();
                    assert!(
                        !half.is_empty() && outside.is_empty(),
                        "{} of the start dump's {} HALFLAND cells are not gated: {outside:?}",
                        outside.len(),
                        half.len()
                    );
                    dumps += 1;
                }
            }
            match terrain_init_without_heights(&mut grid, sea) {
                Err(Unported::HalfLand(cells)) => assert_eq!(cells.len(), gated.len()),
                other => {
                    panic!("the gate opens on Great Lakes, and `_wcoord` is refused: {other:?}")
                }
            }
        }
        eprintln!(
            "terrain init: GL 734..706 on {files} files, {records} records; the gate holds the \
             start dump's HALFLAND on {dumps} files"
        );
        assert!(
            files >= LAKE_FILES && dumps >= LAKE_FILES,
            "734..706 reached {files} Great Lakes files, the gate {dumps}"
        );
    }

    /// **The heights on Great Lakes, against the start dump's grid**
    /// (`docs/MAPGEN.md` §10, §15 step 7, item 3835): from each run's 7945
    /// grid ([`great_lakes_at_7945`]) and its `CoordInfo` flags,
    /// `generate_land` with its shore blend and smoothing,
    /// `build_coastal_data`, the oil cells' terraform and
    /// `adjust_for_mountains`, then each file's own roster stood on that
    /// grid as Great Sahara's is. `make_rivers` is refused on Great Lakes
    /// (its `RIVERLIST`), so the troughs it carves are not ours: a vertex
    /// within a cell of a river cell (`0x1000` on the start dump) is
    /// counted apart, and every other vertex is compared.
    #[test]
    fn great_lakes_s_heights_are_the_start_dump_s_grid_off_the_rivers() {
        let (Some(all), Some(root)) = (archive(), crate::testenv::install_root()) else {
            eprintln!("skipped: no kept dumps or no install on this machine");
            return;
        };
        let root = Path::new(&root);
        let install = crate::Install::new(root);
        let range = max_range_349(root);
        let makes = land_makes(root).expect("rules.xml's LANDS");
        let meshes = crate::mountains::meshes(&install);
        let loaded = crate::load::load(&install).expect("the install's tables");
        let mut runs: std::collections::BTreeMap<GlRun, Vec<&str>> = Default::default();
        for (name, g) in all.iter().filter(|(_, g)| g.style == 14 && g.xs > 0) {
            let Some(before) = g.at("map.cpp", 7805) else {
                continue;
            };
            runs.entry((before.2, g.nations, g.xs, g.ys, g.map_size))
                .or_default()
                .push(name);
        }
        let (mut files, mut vertices, mut beside) = (0, 0, 0);
        let (mut half_files, mut half_cells) = (0, 0);
        let mut parted = Vec::new();
        for (run, names) in &runs {
            let g0 = &all.iter().find(|(n, _)| n == names[0]).expect("a file").1;
            let (grid, _) = great_lakes_at_7945(root, g0, *run, range, &makes);
            let (_, _, tileset) = great_lakes_at_7859(root, g0, *run, range);
            let groups = place_all_inputs_of(root, "GREATLAKES.xml", &tileset, run.2, run.3, 14)
                .expect("Great Lakes' place_all inputs");
            let mut coord = coord_flags(&grid);
            let f = sim::mapgen::map_heights::fractals(grid.xs, grid.ys, g0.seed as u32);
            let mut z = sim::mapgen::map_heights::generate_land(&grid, &coord, &f);
            sim::mapgen::map_heights::build_coastal_data(&grid, &mut coord, &mut z, g0.seed as u32);
            // The 720 decision: each gated cell's water sub-tiles on these
            // heights, against the start dump's HALFLAND.
            let water: Vec<u32> = (0..grid.cells.len() as i32)
                .map(|i| {
                    sim::mapgen::map_heights::water_subtiles(&grid, &z, i % grid.xs, i / grid.xs)
                })
                .collect();
            sim::mapgen::map_heights::create_doobers(&grid, &mut z);
            sim::mapgen::map_heights::adjust_for_mountains(
                &grid,
                &mut z,
                &groups.templates,
                &meshes,
            );
            let gate = coord_flags(&grid);
            let ours_half: Vec<usize> = (0..grid.cells.len())
                .filter(|&i| gate[i] & coord::GATE_MASK != 0 && (1..16).contains(&water[i]))
                .collect();
            for name in names {
                let g = &all.iter().find(|(n, _)| n == name).expect("a file").1;
                if let Some(cells) = &g.cells {
                    let theirs: Vec<usize> = (0..cells.len())
                        .filter(|&i| cells[i].flags & 0x100 != 0)
                        .collect();
                    assert_eq!(
                        ours_half, theirs,
                        "{name}: the gated cells with 1–15 water sub-tiles at 706 are not the \
                         start dump's HALFLAND"
                    );
                    half_files += 1;
                    half_cells += theirs.len();
                }
                let Some(prefix) =
                    crate::testenv::dump(name).and_then(|p| start_prefix(Path::new(&p)))
                else {
                    continue;
                };
                let log = crate::gamelog::Log::parse(&prefix);
                let Some(init) = log.initial() else {
                    continue;
                };
                if init.heights.is_empty() {
                    continue;
                }
                let Some(cells) = &all.iter().find(|(n, _)| n == name).expect("a file").1.cells
                else {
                    continue;
                };
                crate::diff::PRE_ROSTER_HEIGHTS.with(|h| *h.borrow_mut() = Some(z.clone()));
                drop(crate::diff::build_sim(
                    &loaded,
                    &init,
                    sim::core::tuning::Tuning::RON,
                ));
                let ours = crate::diff::POST_ROSTER_HEIGHTS
                    .with(|h| h.borrow_mut().take())
                    .expect("the roster stood on the generated grid");
                assert_eq!(ours.len(), init.heights.len(), "{name}: the grid's size");
                let w = 4 * grid.xs + 1;
                let river = |vx: i32, vy: i32| {
                    let (cx, cy) = (vx / 4, vy / 4);
                    (-2..=2).any(|dy| {
                        (-2..=2).any(|dx| {
                            let (u, v) = (cx + dx, cy + dy);
                            u >= 0
                                && v >= 0
                                && u < grid.xs
                                && v < grid.ys
                                && cells[(v * grid.xs + u) as usize].flags & 0x1000 != 0
                        })
                    })
                };
                let mut bad = Vec::new();
                for (i, v) in ours.iter().enumerate() {
                    let (vx, vy) = (i as i32 % w, i as i32 / w);
                    if river(vx, vy) {
                        beside += 1;
                        continue;
                    }
                    vertices += 1;
                    if !v.prints_as(init.heights[i]) {
                        bad.push(i);
                    }
                }
                if let Some(&i) = bad.first() {
                    let (vx, vy) = (i as i32 % w, i as i32 / w);
                    let c = &grid.cells[((vy / 4).min(grid.ys - 1) * grid.xs
                        + (vx / 4).min(grid.xs - 1))
                        as usize];
                    parted.push(format!(
                        "{name}: {} of {} vertices part, the first ({vx}, {vy}) (land {}, flags \
                         {:#x}, coord {:#x}) ours {:#x} {} against {}",
                        bad.len(),
                        ours.len(),
                        c.land,
                        c.flags,
                        coord[((vy / 4).min(grid.ys - 1) * grid.xs + (vx / 4).min(grid.xs - 1))
                            as usize],
                        ours[i].0,
                        f32::from_bits(ours[i].0),
                        init.heights[i]
                    ));
                }
                files += 1;
            }
        }
        eprintln!(
            "heights: GL start grids on {files} files, {vertices} vertices off the rivers, \
             {beside} beside them; HALFLAND cell-exact on {half_files} files, {half_cells} cells"
        );
        assert!(
            half_files >= LAKE_FILES && files >= MAPGEN_GL_HEIGHT_FILES,
            "HALFLAND reached {half_files} Great Lakes files, the heights {files}"
        );
        assert!(
            parted.is_empty(),
            "{} of {files} files part:\n{}",
            parted.len(),
            parted.join("\n")
        );
    }

    /// **Great Lakes' half-land at 720, and the records to 5012**
    /// (`docs/MAPGEN.md` §10, §15 steps 6 and 7, item 3843): from each run's
    /// 7945 grid and its 706 heights (`generate_land`, `build_coastal_data`),
    /// `_wcoord`'s body on every gated cell — `clear_halfland_wcoord`, the
    /// region scan, `mark_halfwater`, `move_ocean_goody`, the dry arm's 0x4
    /// spread and its queue, `verify_land` — then the coast, the relabel and
    /// the 0x80 tail: seed and parts 5, 6 and 10–13 at `Terrain.cpp` 720.
    /// Then `create_doobers`' rock clear (738), nothing through 815, and
    /// `convert_beach_to_sandy` (`map.cpp` 5012), at every record from 720
    /// to 5012 on every Great Lakes file.
    #[test]
    fn great_lakes_s_halfland_is_720_to_5012() {
        let (Some(all), Some(root)) = (archive(), crate::testenv::install_root()) else {
            eprintln!("skipped: no kept dumps or no install on this machine");
            return;
        };
        let root = Path::new(&root);
        let range = max_range_349(root);
        let makes = land_makes(root).expect("rules.xml's LANDS");
        let mut runs: std::collections::BTreeMap<GlRun, Vec<&StartGrid>> = Default::default();
        for (_, g) in all.iter().filter(|(_, g)| g.style == 14 && g.xs > 0) {
            let Some(before) = g.at("map.cpp", 7805) else {
                continue;
            };
            runs.entry((before.2, g.nations, g.xs, g.ys, g.map_size))
                .or_default()
                .push(g);
        }
        let (mut files, mut records, mut at5012, mut parted) = (0, 0, 0, Vec::new());
        for (run, gs) in &runs {
            let (mut grid, d) = great_lakes_at_7945(root, gs[0], *run, range, &makes);
            let (_, _, tileset) = great_lakes_at_7859(root, gs[0], *run, range);
            let ts = tileset_groups(root, &tileset).expect("the drawn tileset's groups");
            let mut coord = coord_flags(&grid);
            let f = sim::mapgen::map_heights::fractals(grid.xs, grid.ys, gs[0].seed as u32);
            let mut z = sim::mapgen::map_heights::generate_land(&grid, &coord, &f);
            sim::mapgen::map_heights::build_coastal_data(
                &grid,
                &mut coord,
                &mut z,
                gs[0].seed as u32,
            );
            let combo = sim::mapgen::halfland::Combo {
                coast_base: ts.coast_base,
                num_tiles: [
                    Some(ts.base_tiles),
                    Some(ts.coastal_tiles),
                    Some(ts.ocean_tiles),
                    None,
                ],
            };
            let mut depth = 0;
            let lists = sim::mapgen::terrain_init::check_and_set_halfland_heights(
                &mut grid, &mut coord, &z, combo, &mut depth,
            )
            .unwrap_or_else(|e| panic!("{} nations: {e:?}", run.1));
            let p = lists.parts().expect("the lists' walk");
            let lists_parts = [p[0], p[1], p[2], p[3]];
            let state = |g: &MapGrid| (d.rng.seed, g.cell_part(), g.tile_part(), lists_parts);
            let s720 = state(&grid);
            sim::mapgen::halfland::create_doobers_flags(&mut grid);
            let s738 = state(&grid);
            let beach = sim::mapgen::halfland::Pass::new(&mut grid, &mut coord, &z, combo)
                .with_depth(depth)
                .convert_beach_to_sandy()
                .unwrap_or_else(|e| panic!("{} nations, the beach: {e:?}", run.1));
            let s5012 = state(&grid);
            eprintln!(
                "{} nations: {} half-land cells listed, {beach} beach cells, verify_land depth \
                 {depth}; 720 {s720:?}, 738 {s738:?}, 5012 {s5012:?}",
                run.1,
                lists.locs.len()
            );
            for g in gs {
                let (Some(from), Some(to)) = (
                    g.checksums
                        .iter()
                        .position(|(f, l, _, _)| f == "Terrain.cpp" && *l == 720),
                    g.checksums
                        .iter()
                        .position(|(f, l, _, _)| f == "map.cpp" && *l == 5012),
                ) else {
                    continue;
                };
                for (f, l, seed, p) in &g.checksums[from..=to] {
                    let ours = match (f.as_str(), *l) {
                        ("Terrain.cpp", 720) => s720,
                        ("map.cpp", 5012) => {
                            at5012 += 1;
                            s5012
                        }
                        _ => s738,
                    };
                    let theirs = (*seed, p[5], p[6], [p[10], p[11], p[12], p[13]]);
                    if ours != theirs {
                        parted.push(format!(
                            "{} nations, {f} {l}: ours {ours:?} theirs {theirs:?}",
                            run.1
                        ));
                    }
                    records += 1;
                }
                files += 1;
            }
        }
        eprintln!(
            "halfland: GL 720..5012 on {files} files, {records} records, 5012 on {at5012}; {} part",
            parted.len()
        );
        assert!(
            parted.is_empty(),
            "seed and parts 5, 6, 10–13 part at {} of {records} records:\n{}",
            parted.len(),
            parted[..parted.len().min(20)].join("\n")
        );
        assert!(
            files >= LAKE_FILES && at5012 >= LAKE_FILES,
            "720 reached {files} Great Lakes files, 5012 {at5012}"
        );
    }

    /// Every Great Lakes trace's river draws: the draws of its setup path
    /// straight after the values' last (`World::compute_val`), as long as
    /// each is `make_riverlist`'s or `astar_river`'s. Read once.
    fn lake_river_traces() -> &'static [(String, Vec<SetupDraw>)] {
        static ALL: Shared<Vec<(String, Vec<SetupDraw>)>> = Shared::new();
        ALL.get_or_init(|| {
            let paths: Vec<(String, String)> = traces_of("greatlakes")
                .into_iter()
                .filter_map(|n| Some((crate::testenv::dump(&n)?, n)))
                .collect();
            let chunk = paths.len().div_ceil(4).max(1);
            let mut out: Vec<(String, Vec<SetupDraw>)> = std::thread::scope(|s| {
                let hands: Vec<_> = paths
                    .chunks(chunk)
                    .map(|part| {
                        s.spawn(move || {
                            part.iter()
                                .filter_map(|(p, n)| {
                                    let setup = setup_draws(Path::new(p)).ok()??;
                                    let last =
                                        setup.iter().rposition(|d| COMPUTE_VAL.contains(&d.0))?;
                                    let rivers: Vec<SetupDraw> = setup[last + 1..]
                                        .iter()
                                        .take_while(|d| {
                                            d.0 == sim::mapgen::map_rivers::site::SPREAD
                                                || d.0 == sim::mapgen::map_rivers::site::PRICE
                                        })
                                        .copied()
                                        .collect();
                                    Some((n.clone(), rivers))
                                })
                                .collect::<Vec<_>>()
                        })
                    })
                    .collect();
                hands
                    .into_iter()
                    .flat_map(|h| h.join().expect("a sweep thread"))
                    .collect()
            });
            out.sort_by(|a, b| a.0.cmp(&b.0));
            out
        })
    }

    /// The Great Lakes traces that carry river draws: a floor (222 on
    /// 2026-11-05, 209 of one run's 173 draws and 13 of another's 62).
    const LAKE_RIVER_TRACES: usize = 222;

    /// **Rivers on Great Lakes** (`docs/MAPGEN.md` §10, §15 step 8, item
    /// 3845): from each run's 5012 grid (the walk of
    /// [`great_lakes_s_halfland_is_720_to_5012`]) and its stream at 7945,
    /// `Map::make_rivers` under `default.xml`'s threshold and
    /// `GREATLAKES.xml`'s one `RIVER` — `make_riverlist` and
    /// `astar_river`. First the river draws, site and word, against every
    /// trace that carries them, on the run whose stream they open on; then
    /// seed and parts 2, 5, 6 and 10–13 at every record from 5012 to 5118 on
    /// every Great Lakes file, the records being exactly the lines the port
    /// prints, part 4 held. Each checkpoint's file count is printed first.
    #[test]
    fn great_lakes_s_rivers_are_5012_to_5118() {
        let (Some(all), Some(root)) = (archive(), crate::testenv::install_root()) else {
            eprintln!("skipped: no kept dumps or no install on this machine");
            return;
        };
        let root = Path::new(&root);
        let range = max_range_349(root);
        let makes = land_makes(root).expect("rules.xml's LANDS");
        let thresh = river_thresh(root, "GREATLAKES.xml").expect("RIVER_THRESHOLD");
        let rivers = river_list(root, "GREATLAKES.xml").expect("a RIVERLIST");
        let standard = standard_map_size(root).expect("the Standard map size");
        assert_eq!(
            (thresh, rivers.len(), standard),
            (8, 1, 70),
            "default.xml's threshold, GREATLAKES.xml's one RIVER"
        );
        let city_radius = sim::core::tuning::Tuning::RON.city_center_radius;
        let mut runs: std::collections::BTreeMap<GlRun, (&StartGrid, Vec<&StartGrid>)> =
            Default::default();
        let mut carried: std::collections::BTreeMap<i64, usize> = Default::default();
        for (_, g) in all.iter().filter(|(_, g)| g.style == 14 && g.xs > 0) {
            let Some(before) = g.at("map.cpp", 7805) else {
                continue;
            };
            for l in [5012, 5014, 5076, 5116, 5118] {
                if g.at("map.cpp", l).is_some() {
                    *carried.entry(l).or_default() += 1;
                }
            }
            let run = (before.2, g.nations, g.xs, g.ys, g.map_size);
            runs.entry(run).or_insert((g, Vec::new())).1.push(g);
            // The team lobby's 3-nation run (no start grid of its own): its
            // draws only, as the values' check walks it.
            runs.entry((run.0, 3, run.2, run.3, run.4))
                .or_insert((g, Vec::new()));
        }
        let traces = lake_river_traces();
        let with: Vec<&(String, Vec<SetupDraw>)> =
            traces.iter().filter(|(_, s)| !s.is_empty()).collect();
        eprintln!(
            "rivers: GL files carrying each make_rivers line {carried:?}; {} of {} traces carry \
             river draws",
            with.len(),
            traces.len()
        );
        let (mut files, mut records, mut parted) = (0, 0, Vec::new());
        let mut logs: Vec<(GsRun, Vec<SetupDraw>)> = Vec::new();
        for (run, (g0, gs)) in &runs {
            let (mut grid, mut d) = great_lakes_at_7945(root, g0, *run, range, &makes);
            let (_, _, tileset) = great_lakes_at_7859(root, g0, *run, range);
            let ts = tileset_groups(root, &tileset).expect("the drawn tileset's groups");
            let mut coord = coord_flags(&grid);
            let f = sim::mapgen::map_heights::fractals(grid.xs, grid.ys, g0.seed as u32);
            let mut z = sim::mapgen::map_heights::generate_land(&grid, &coord, &f);
            sim::mapgen::map_heights::build_coastal_data(&grid, &mut coord, &mut z, g0.seed as u32);
            let combo = sim::mapgen::halfland::Combo {
                coast_base: ts.coast_base,
                num_tiles: [
                    Some(ts.base_tiles),
                    Some(ts.coastal_tiles),
                    Some(ts.ocean_tiles),
                    None,
                ],
            };
            let mut depth = 0;
            let lists = sim::mapgen::terrain_init::check_and_set_halfland_heights(
                &mut grid, &mut coord, &z, combo, &mut depth,
            )
            .unwrap_or_else(|e| panic!("{} nations: {e:?}", run.1));
            let p = lists.parts().expect("the lists' walk");
            let lists_parts = [p[0], p[1], p[2], p[3]];
            sim::mapgen::halfland::create_doobers_flags(&mut grid);
            sim::mapgen::halfland::Pass::new(&mut grid, &mut coord, &z, combo)
                .with_depth(depth)
                .convert_beach_to_sandy()
                .unwrap_or_else(|e| panic!("{} nations, the beach: {e:?}", run.1));
            let mut regions = regions_of(&grid);
            let phase = Phase {
                thresh,
                city_radius,
                rivers: &rivers,
                standard,
                seed: g0.seed as u32,
                nations: run.1,
            };
            let before = d.log.len();
            let mut ours = Vec::new();
            let mut wrote = (0, 0);
            let beds = make_rivers(&mut grid, &mut regions, &phase, &mut d, |l, g, d| {
                if l == 5076 {
                    let n = |b: u16| g.cells.iter().filter(|c| c.flags & b != 0).count();
                    wrote = (
                        n(sim::mapgen::map_rivers::bit::PATH),
                        n(sim::mapgen::map_rivers::bit::BANK),
                    );
                }
                ours.push((
                    l,
                    (
                        d.rng.seed,
                        g.start_part(),
                        g.cell_part(),
                        g.tile_part(),
                        lists_parts,
                    ),
                ))
            });
            let drawn = d.log[before..].to_vec();
            eprintln!(
                "{} nations ({}×{}): {} river sources, {} river draws, at 5076 {} path and {} \
                 bank cells",
                run.1,
                run.2,
                run.3,
                beds.len(),
                drawn.len(),
                wrote.0,
                wrote.1
            );
            logs.push(((run.0, run.1, run.2, run.3, 0), drawn));
            for g in gs {
                let reached = river_records(g);
                if reached.is_empty() {
                    continue;
                }
                let lines: Vec<i64> = reached.iter().map(|r| r.1).collect();
                let printed: Vec<i64> = ours.iter().map(|o| o.0).collect();
                assert_eq!(lines, printed, "the records make_rivers prints");
                for ((f, l, seed, p), (_, o)) in reached.iter().zip(&ours) {
                    let theirs = (*seed, p[2], p[5], p[6], [p[10], p[11], p[12], p[13]]);
                    if *o != theirs {
                        parted.push(format!(
                            "{} nations, {f} {l}: ours {o:?} theirs {theirs:?}",
                            run.1
                        ));
                    }
                    assert_eq!(p[4], reached[0].3[4], "part 4 moved at {f} {l}");
                    records += 1;
                }
                files += 1;
            }
        }
        let (met, stream) = stream_partings(&with, &logs, |s| s);
        eprintln!(
            "rivers: GL draws met whole {met:?} on {} traces; 5012..5118 on {files} files, \
             {records} records; {} part",
            with.len(),
            parted.len()
        );
        assert!(
            stream.is_empty(),
            "{} Great Lakes traces part from the port's river draws:\n{}",
            stream.len(),
            say_partings(&stream)
        );
        assert!(
            parted.is_empty(),
            "(seed, parts 2, 5, 6, 10–13) part at {} of {records} records:\n{}",
            parted.len(),
            parted[..parted.len().min(20)].join("\n")
        );
        assert!(
            met.len() >= 2 && with.len() >= LAKE_RIVER_TRACES && files >= LAKE_FILES,
            "the draws met {met:?} on {} traces, 5012..5118 {files} Great Lakes files",
            with.len()
        );
    }

    /// One Great Lakes run carried to `Terrain.cpp` 894: the 5012 walk of
    /// [`great_lakes_s_rivers_are_5012_to_5118`] with the oil cells'
    /// terraform (738) on the 706 heights, `make_rivers`, the troughs
    /// (`sim::mapgen::map_troughs::calculate_all`) and `adjust_for_mountains`;
    /// `Cliffs::init`'s slope arm is asserted inert. Returns the grid, the
    /// heights, the stream, parts 10–13 and what the troughs made.
    fn great_lakes_at_894(
        root: &Path,
        g0: &StartGrid,
        run: GlRun,
        range: i32,
        makes: &sim::mapgen::map_values::LandMakes,
    ) -> (
        MapGrid,
        Vec<sim::num::single::Single>,
        Draws,
        [u32; 4],
        sim::mapgen::map_troughs::Troughs,
    ) {
        let install = crate::Install::new(root);
        let meshes = crate::mountains::meshes(&install);
        let thresh = river_thresh(root, "GREATLAKES.xml").expect("RIVER_THRESHOLD");
        let rivers = river_list(root, "GREATLAKES.xml").expect("a RIVERLIST");
        let standard = standard_map_size(root).expect("the Standard map size");
        let (mut grid, mut d) = great_lakes_at_7945(root, g0, run, range, makes);
        let (_, _, tileset) = great_lakes_at_7859(root, g0, run, range);
        let ts = tileset_groups(root, &tileset).expect("the drawn tileset's groups");
        let groups = place_all_inputs_of(root, "GREATLAKES.xml", &tileset, run.2, run.3, 14)
            .expect("Great Lakes' place_all inputs");
        let mut coord = coord_flags(&grid);
        let f = sim::mapgen::map_heights::fractals(grid.xs, grid.ys, g0.seed as u32);
        let mut z = sim::mapgen::map_heights::generate_land(&grid, &coord, &f);
        sim::mapgen::map_heights::build_coastal_data(&grid, &mut coord, &mut z, g0.seed as u32);
        let combo = sim::mapgen::halfland::Combo {
            coast_base: ts.coast_base,
            num_tiles: [
                Some(ts.base_tiles),
                Some(ts.coastal_tiles),
                Some(ts.ocean_tiles),
                None,
            ],
        };
        let mut depth = 0;
        let lists = sim::mapgen::terrain_init::check_and_set_halfland_heights(
            &mut grid, &mut coord, &z, combo, &mut depth,
        )
        .unwrap_or_else(|e| panic!("{} nations: {e:?}", run.1));
        let p = lists.parts().expect("the lists' walk");
        sim::mapgen::halfland::create_doobers_flags(&mut grid);
        sim::mapgen::map_heights::create_doobers(&grid, &mut z);
        sim::mapgen::halfland::Pass::new(&mut grid, &mut coord, &z, combo)
            .with_depth(depth)
            .convert_beach_to_sandy()
            .unwrap_or_else(|e| panic!("{} nations, the beach: {e:?}", run.1));
        // `convert_beach`' own `verify_land` depth is not returned; the
        // beach pass's refusal past 500 would have said so.
        let mut regions = regions_of(&grid);
        let phase = Phase {
            thresh,
            city_radius: sim::core::tuning::Tuning::RON.city_center_radius,
            rivers: &rivers,
            standard,
            seed: g0.seed as u32,
            nations: run.1,
        };
        make_rivers(&mut grid, &mut regions, &phase, &mut d, |_, _, _| {});
        let troughs = sim::mapgen::map_troughs::calculate_all(
            &mut grid,
            &mut coord,
            &mut z,
            ts.riverbase,
            combo,
            depth,
            None,
        )
        .unwrap_or_else(|e| panic!("{} nations, the troughs: {e:?}", run.1));
        sim::mapgen::map_heights::adjust_for_mountains(&grid, &mut z, &groups.templates, &meshes);
        assert_eq!(
            sim::mapgen::map_heights::slope_tiles(&grid).len(),
            0,
            "a Great Lakes cell flagged 0x40 reaches the slope arm"
        );
        (grid, z, d, [p[0], p[1], p[2], p[3]], troughs)
    }

    /// **The troughs on Great Lakes** (`docs/MAPGEN.md` §10, §15 step 8,
    /// item 3850): from each run's 5118 grid ([`great_lakes_at_894`]),
    /// seed and parts 2, 5, 6 and 10–13 at `Terrain.cpp` 894 on every
    /// Great Lakes file that prints it, part 4 held.
    #[test]
    fn great_lakes_s_troughs_are_894() {
        let (Some(all), Some(root)) = (archive(), crate::testenv::install_root()) else {
            eprintln!("skipped: no kept dumps or no install on this machine");
            return;
        };
        let root = Path::new(&root);
        let range = max_range_349(root);
        let makes = land_makes(root).expect("rules.xml's LANDS");
        let mut runs: std::collections::BTreeMap<GlRun, Vec<&StartGrid>> = Default::default();
        for (_, g) in all.iter().filter(|(_, g)| g.style == 14 && g.xs > 0) {
            let Some(before) = g.at("map.cpp", 7805) else {
                continue;
            };
            runs.entry((before.2, g.nations, g.xs, g.ys, g.map_size))
                .or_default()
                .push(g);
        }
        let (mut files, mut parted) = (0, Vec::new());
        for (run, gs) in &runs {
            let (grid, _, d, lists, troughs) = great_lakes_at_894(root, gs[0], *run, range, &makes);
            eprintln!(
                "{} nations: sections per river {:?}, {} cells newly 0x1000, oil moved {:?}",
                run.1, troughs.sections, troughs.river_cells, troughs.moved
            );
            let ours = (
                d.rng.seed,
                grid.start_part(),
                grid.cell_part(),
                grid.tile_part(),
                lists,
            );
            for g in gs {
                let Some((_, _, seed, p)) = g.at("Terrain.cpp", 894) else {
                    continue;
                };
                let theirs = (*seed, p[2], p[5], p[6], [p[10], p[11], p[12], p[13]]);
                if ours != theirs {
                    parted.push(format!(
                        "{} nations: ours {ours:?} theirs {theirs:?}",
                        run.1
                    ));
                }
                files += 1;
            }
        }
        eprintln!(
            "troughs: 894 on {files} Great Lakes files; {} part",
            parted.len()
        );
        assert!(
            parted.is_empty(),
            "(seed, parts 2, 5, 6, 10–13) part at 894 on {} of {files} files:\n{}",
            parted.len(),
            parted[..parted.len().min(20)].join("\n")
        );
        assert!(files >= LAKE_FILES, "894 reached {files} Great Lakes files");
    }

    /// **The heights on Great Lakes, every vertex** (`docs/MAPGEN.md` §10,
    /// §15 step 8, item 3850): [`great_lakes_at_894`]'s heights, each
    /// file's own roster stood on them as Great Sahara's is, against the
    /// start dump's grid; and the 0x1000 cells against the start dump's.
    #[test]
    fn great_lakes_s_heights_are_the_start_dump_s_grid() {
        let (Some(all), Some(root)) = (archive(), crate::testenv::install_root()) else {
            eprintln!("skipped: no kept dumps or no install on this machine");
            return;
        };
        let root = Path::new(&root);
        let install = crate::Install::new(root);
        let range = max_range_349(root);
        let makes = land_makes(root).expect("rules.xml's LANDS");
        let loaded = crate::load::load(&install).expect("the install's tables");
        let mut runs: std::collections::BTreeMap<GlRun, Vec<&str>> = Default::default();
        for (name, g) in all.iter().filter(|(_, g)| g.style == 14 && g.xs > 0) {
            let Some(before) = g.at("map.cpp", 7805) else {
                continue;
            };
            runs.entry((before.2, g.nations, g.xs, g.ys, g.map_size))
                .or_default()
                .push(name);
        }
        let (mut files, mut vertices, mut river_files) = (0, 0, 0);
        let mut parted = Vec::new();
        for (run, names) in &runs {
            let g0 = &all.iter().find(|(n, _)| n == names[0]).expect("a file").1;
            let (grid, z, _, _, _) = great_lakes_at_894(root, g0, *run, range, &makes);
            for name in names {
                let g = &all.iter().find(|(n, _)| n == name).expect("a file").1;
                let Some(cells) = &g.cells else {
                    continue;
                };
                let river = |cs: &[WCell]| -> Vec<usize> {
                    (0..cs.len())
                        .filter(|&i| cs[i].flags & 0x1000 != 0)
                        .collect()
                };
                let theirs_river: Vec<usize> = (0..cells.len())
                    .filter(|&i| cells[i].flags & 0x1000 != 0)
                    .collect();
                if river(&grid.cells) != theirs_river {
                    parted.push(format!(
                        "{name}: the 0x1000 cells, ours {} theirs {}",
                        river(&grid.cells).len(),
                        theirs_river.len()
                    ));
                }
                river_files += 1;
                let Some(prefix) =
                    crate::testenv::dump(name).and_then(|p| start_prefix(Path::new(&p)))
                else {
                    continue;
                };
                let log = crate::gamelog::Log::parse(&prefix);
                let Some(init) = log.initial() else {
                    continue;
                };
                if init.heights.is_empty() {
                    continue;
                }
                crate::diff::PRE_ROSTER_HEIGHTS.with(|h| *h.borrow_mut() = Some(z.clone()));
                drop(crate::diff::build_sim(
                    &loaded,
                    &init,
                    sim::core::tuning::Tuning::RON,
                ));
                let ours = crate::diff::POST_ROSTER_HEIGHTS
                    .with(|h| h.borrow_mut().take())
                    .expect("the roster stood on the generated grid");
                assert_eq!(ours.len(), init.heights.len(), "{name}: the grid's size");
                let w = 4 * grid.xs + 1;
                let bad: Vec<usize> = (0..ours.len())
                    .filter(|&i| !ours[i].prints_as(init.heights[i]))
                    .collect();
                vertices += ours.len();
                if let Some(&i) = bad.first() {
                    let (vx, vy) = (i as i32 % w, i as i32 / w);
                    parted.push(format!(
                        "{name}: {} of {} vertices part, the first ({vx}, {vy}) ours {:#x} {} \
                         against {}",
                        bad.len(),
                        ours.len(),
                        ours[i].0,
                        f32::from_bits(ours[i].0),
                        init.heights[i]
                    ));
                }
                files += 1;
            }
        }
        eprintln!(
            "heights: GL start grids on {files} files, {vertices} vertices; the 0x1000 cells on \
             {river_files} files"
        );
        assert!(
            parted.is_empty(),
            "{} part:\n{}",
            parted.len(),
            parted[..parted.len().min(30)].join("\n")
        );
        assert!(
            files >= MAPGEN_GL_HEIGHT_FILES && river_files >= LAKE_FILES,
            "the heights reached {files} Great Lakes files, the 0x1000 cells {river_files}"
        );
    }

    /// The Great Lakes start dumps that print the height grid: a floor
    /// (45 on 2026-11-04).
    const MAPGEN_GL_HEIGHT_FILES: usize = 45;

    /// The Great Lakes traces whose `place_all` segment the stream check
    /// walks: a floor.
    const LAKE_PLACE_ALL_TRACES: usize = 222;

    /// **East Indies' zero-draw passes, 7835 to 7854** (`docs/MAPGEN.md`
    /// §6, §15 step 2): from 7807's grid ([`east_indies_at_7807`]), Great
    /// Lakes' four checkpoints on every East Indies file that carries them —
    /// an archipelago, many land regions in one sea, where Great Lakes is
    /// one land round its lakes.
    #[test]
    fn east_indies_s_zero_draw_passes_are_the_traced_7835_to_7854() {
        let (Some(all), Some(root)) = (archive(), crate::testenv::install_root()) else {
            eprintln!("skipped: no kept dumps or no install on this machine");
            return;
        };
        let root = Path::new(&root);
        let range = max_range_349(root);
        let walk = zero_draw_walk(all, root, 18, "EASTINDIES.xml", |run| {
            let (grid, draws, _) = east_indies_at_7807(root, run, range);
            (grid, draws)
        });
        eprintln!(
            "7835, 7843, 7846, 7854: {:?} East Indies files, tilesets {:?}, regions {:?}",
            walk.carried, walk.tilesets, walk.regions
        );
        assert!(
            walk.parted.is_empty(),
            "{} part:\n{}",
            walk.parted.len(),
            say_partings(&walk.parted)
        );
        assert!(
            walk.carried.iter().all(|&n| n >= ISLAND_FILES),
            "the checkpoints reached {:?} files",
            walk.carried
        );
    }

    /// Each East Indies run's grid and stream through `place_all` (7859),
    /// from 7807 ([`east_indies_at_7807`]) and 3825's passes, as
    /// [`great_lakes_at_7859`] is: the file's world seed feeds the fractal,
    /// and the tileset is the one drawn before `base_edge`.
    fn east_indies_at_7859(
        root: &Path,
        g: &StartGrid,
        run: EiRun,
        range: i32,
    ) -> (MapGrid, Draws, String) {
        let chances = tile_chances(root, "EASTINDIES.xml").expect("EASTINDIES.xml's tilesets");
        let tileset = tileset_before(&chances, run.0).expect("a drawn tileset");
        let fert = fertility_of(root, "EASTINDIES.xml", &tileset).expect("its fertility");
        let (mut grid, draws, _) = east_indies_at_7807(root, run, range);
        let mut regions = Regions::default();
        regions.clear_all(&mut grid);
        regions.find_all(&mut grid);
        grid.fix_diag_land();
        grid.make_coastlines();
        regions.clear_all(&mut grid);
        regions.find_all(&mut grid);
        let fractal = Fractal::init(g.xs, g.ys, fert.clump_factor, 0, g.seed as u32);
        grid.fill_fertile(&fractal, &fertile_partitions(&fert.baseland));
        let mut sizes = std::collections::BTreeMap::<i16, usize>::new();
        for c in &grid.cells {
            *sizes.entry(c.region).or_default() += 1;
        }
        let listed = |r: std::ops::Range<i16>| {
            sizes
                .iter()
                .filter(|&(k, &n)| r.contains(k) && n > 5)
                .count()
        };
        let inputs = place_all_inputs_of(root, "EASTINDIES.xml", &tileset, run.2, run.3, 18)
            .expect("East Indies' place_all inputs");
        eprintln!(
            "{run:?} on {tileset}: {} land and {} water regions over five cells; groups \
             (kind, pattern, clumps, coast_space) {:?}",
            listed(1..0x40),
            listed(0x40..0x7f),
            inputs
                .groups
                .iter()
                .map(|g| (
                    g.kind,
                    g.pattern,
                    (g.min_clumps, g.max_clumps),
                    g.coast_space
                ))
                .collect::<Vec<_>>()
        );
        let mut d = Draws::new(draws.rng.seed);
        place_all(&mut grid, &mut d, &inputs);
        (grid, d, tileset)
    }

    /// Every East Indies run in the archive, keyed by its 7805 seed, with
    /// the files that carry it.
    fn east_indies_files(
        all: &[(String, StartGrid)],
    ) -> std::collections::BTreeMap<EiRun, Vec<&StartGrid>> {
        let mut runs: std::collections::BTreeMap<EiRun, Vec<&StartGrid>> = Default::default();
        for (_, g) in all.iter().filter(|(_, g)| g.style == 18 && g.xs > 0) {
            if let Some(before) = g.at("map.cpp", 7805) {
                runs.entry((before.2, g.nations, g.xs, g.ys, g.map_size))
                    .or_default()
                    .push(g);
            }
        }
        runs
    }

    /// The East Indies traces with a `Map::make` segment
    /// ([`east_indies_trace_names`] against [`make_traces`]).
    fn east_indies_make_traces(
        all: &[(String, StartGrid)],
        traces: &'static [(String, Vec<SetupDraw>)],
    ) -> Vec<&'static (String, Vec<SetupDraw>)> {
        let names = east_indies_trace_names(all);
        traces
            .iter()
            .filter(|(n, _)| names.binary_search(n).is_ok())
            .collect()
    }

    /// **`place_all` on East Indies, draw for draw** (`docs/MAPGEN.md` §7,
    /// §15 step 3): from the 7854 grid 3825 checks, the port's tagged stream
    /// against every East Indies trace's `place_all` segment, site and word,
    /// then seed, part 2 and part 5 at 7859 on every East Indies file that
    /// carries it — an archipelago: a dozen islands in one sea, where Great
    /// Lakes is one land round its lakes.
    #[test]
    fn east_indies_s_place_all_is_the_traced_stream_and_7859() {
        let (Some(all), Some(traces), Some(root)) =
            (archive(), make_traces(), crate::testenv::install_root())
        else {
            eprintln!("skipped: no kept dumps or no install on this machine");
            return;
        };
        let root = Path::new(&root);
        let range = max_range_349(root);
        let runs = east_indies_files(all);
        let ported: std::collections::BTreeMap<EiRun, (MapGrid, Draws, String)> = runs
            .iter()
            .map(|(run, gs)| (*run, east_indies_at_7859(root, gs[0], *run, range)))
            .collect();
        let islands = east_indies_make_traces(all, traces);
        let logs: Vec<(GsRun, Vec<SetupDraw>)> = ported
            .iter()
            .map(|(r, (_, d, _))| ((r.0, r.1, r.2, r.3, 0), d.log.clone()))
            .collect();
        let (met, parted) = stream_partings(&islands, &logs, place_all_part);
        eprintln!(
            "East Indies place_all: {} traces with a segment, met whole {met:?}, runs {:?}",
            islands.len(),
            ported
                .iter()
                .map(|(r, (_, d, t))| (r, d.log.len(), t))
                .collect::<Vec<_>>()
        );
        assert!(
            parted.is_empty(),
            "{} East Indies traces part from the port's place_all:\n{}",
            parted.len(),
            say_partings(&parted)
        );
        assert!(
            islands.len() >= ISLAND_PLACE_ALL_TRACES,
            "the place_all stream walked {} East Indies traces",
            islands.len()
        );
        let mut files = 0;
        let mut parted = Vec::new();
        for (run, gs) in &runs {
            let (grid, d, _) = &ported[run];
            for g in gs {
                let Some((_, _, seed, p)) = g.at("map.cpp", 7859) else {
                    continue;
                };
                let ours = (d.rng.seed, grid.start_part(), grid.cell_part());
                let theirs = (*seed, p[2], p[5]);
                if ours != theirs {
                    parted.push(format!(
                        "{run:?}: 7859 (seed, part 2, part 5) ours {ours:?} against theirs \
                         {theirs:?}"
                    ));
                }
                files += 1;
            }
        }
        for (run, (grid, _, _)) in &ported {
            let count = |bit: u16| grid.cells.iter().filter(|c| c.flags & bit != 0).count();
            eprintln!(
                "{run:?}: forest, mountain, rock, oil cells {:?}",
                [0x20, 0x10, 0x8, 0x800].map(count)
            );
        }
        eprintln!("7859: {files} East Indies files");
        assert!(
            parted.is_empty(),
            "{} part:\n{}",
            parted.len(),
            say_partings(&parted)
        );
        assert!(
            files >= ISLAND_FILES,
            "the 7859 check reached {files} files"
        );
    }

    /// **Step 3's tail on East Indies** (`docs/MAPGEN.md` §7, §15 step 3):
    /// `nubify_forest` (7865) and the base passes with `fix_transitions`
    /// (7870) after the port's `place_all`, 7861 between them, as
    /// [`great_lakes_s_group_tail_is_the_traced_stream_and_7861_to_7870`]
    /// takes them: the stream through the last groups draw on every East
    /// Indies trace, then seed, part 2 and part 5 at each checkpoint on
    /// every file that carries it. Every island is shore.
    #[test]
    fn east_indies_s_group_tail_is_the_traced_stream_and_7861_to_7870() {
        let (Some(all), Some(traces), Some(root)) =
            (archive(), make_traces(), crate::testenv::install_root())
        else {
            eprintln!("skipped: no kept dumps or no install on this machine");
            return;
        };
        let root = Path::new(&root);
        let range = max_range_349(root);
        let runs = east_indies_files(all);
        let mut logs = Vec::new();
        let mut files = [0usize; 3];
        let mut parted = Vec::new();
        for (run, gs) in &runs {
            let (mut grid, mut d, tileset) = east_indies_at_7859(root, gs[0], *run, range);
            let ts = tileset_groups(root, &tileset).expect("the drawn tileset's groups");
            let coast = grid.cells.iter().filter(|c| c.flags & 4 != 0).count();
            let mut check = |grid: &MapGrid, d: &Draws, k: usize, line: i64| {
                for g in gs {
                    let Some((_, _, seed, p)) = g.at("map.cpp", line) else {
                        continue;
                    };
                    files[k] += 1;
                    let ours = (d.rng.seed, grid.start_part(), grid.cell_part());
                    if ours != (*seed, p[2], p[5]) {
                        parted.push(format!(
                            "{run:?} at {line}: (seed, part 2, part 5) ours {ours:?} against \
                             theirs {:?}",
                            (*seed, p[2], p[5])
                        ));
                        return;
                    }
                }
            };
            let forest = grid.cells.iter().filter(|c| c.flags & 0x20 != 0).count();
            check_player_forest(&mut grid, sim::core::tuning::Tuning::RON.city_center_radius);
            let patched = grid.cells.iter().filter(|c| c.flags & 0x20 != 0).count() - forest;
            check(&grid, &d, 0, 7861);
            nubify_forest(&mut grid, &mut d);
            check(&grid, &d, 1, 7865);
            change_bases(&mut grid, &mut d, &ts);
            check(&grid, &d, 2, 7870);
            let by = |r: std::ops::Range<u32>| d.log.iter().filter(|(s, _)| r.contains(s)).count();
            let passes = [
                by(0x006a_93b0..0x006a_9a60),
                by(0x006a_9a60..0x006a_9c10),
                by(0x006a_9c10..0x006a_9dc0),
                by(0x006a_9dc0..0x006a_9f70),
                by(0x006a_1f30..0x006a_2320),
            ];
            eprintln!(
                "{run:?} on {tileset} ({coast} COAST cells, {patched} forest cells patched): nubify_forest, \
                 change_forest/mountain/coast_base, nubify_transitions draws {passes:?}"
            );
            logs.push(((run.0, run.1, run.2, run.3, 0), d.log));
        }
        let islands = east_indies_make_traces(all, traces);
        let (met, stream) = stream_partings(&islands, &logs, groups_part);
        eprintln!(
            "East Indies group tail: met whole {met:?}, lengths {:?}; 7861, 7865, 7870 on \
             {files:?} files",
            logs.iter().map(|(r, l)| (r.0, l.len())).collect::<Vec<_>>()
        );
        assert!(
            stream.is_empty(),
            "{} East Indies traces part from the port's groups and tail:\n{}",
            stream.len(),
            say_partings(&stream)
        );
        assert!(
            parted.is_empty(),
            "{} part:\n{}",
            parted.len(),
            say_partings(&parted)
        );
        assert!(
            islands.len() >= ISLAND_PLACE_ALL_TRACES && files.iter().all(|&n| n >= ISLAND_FILES),
            "the tail walked {} traces and {files:?} files",
            islands.len()
        );
    }

    /// **East Indies' resources, draw for draw** (`docs/MAPGEN.md` §8, §15
    /// step 4): from the 7870 grid
    /// [`east_indies_s_group_tail_is_the_traced_stream_and_7861_to_7870`]
    /// checks, `place_resources` against every East Indies trace's
    /// resources segment, site and word, then seed and parts 2, 5 and 6 at
    /// 7877, 7880 and 7927 on every file that carries them. The first map
    /// with Whales and `nonplayer` rows: an archipelago's dozen islands in
    /// one sea.
    #[test]
    fn east_indies_s_resources_are_the_traced_stream_and_7927() {
        let (Some(all), Some(traces), Some(root)) =
            (archive(), make_traces(), crate::testenv::install_root())
        else {
            eprintln!("skipped: no kept dumps or no install on this machine");
            return;
        };
        let root = Path::new(&root);
        let range = max_range_349(root);
        let runs = east_indies_files(all);
        let mut logs = Vec::new();
        let mut files = [0usize; 3];
        let mut parted = Vec::new();
        let mut placed = Vec::new();
        for (run, gs) in &runs {
            let (mut grid, mut d, tileset) = east_indies_at_7859(root, gs[0], *run, range);
            let ts = tileset_groups(root, &tileset).expect("the drawn tileset's groups");
            check_player_forest(&mut grid, sim::core::tuning::Tuning::RON.city_center_radius);
            nubify_forest(&mut grid, &mut d);
            change_bases(&mut grid, &mut d, &ts);
            let mut check = |grid: &MapGrid, d: &Draws, k: usize, line: i64| {
                for g in gs {
                    let Some((_, _, seed, p)) = g.at("map.cpp", line) else {
                        continue;
                    };
                    files[k] += 1;
                    let ours = (
                        d.rng.seed,
                        grid.start_part(),
                        grid.cell_part(),
                        grid.tile_part(),
                    );
                    if ours != (*seed, p[2], p[5], p[6]) {
                        parted.push(format!(
                            "{run:?} at {line}: (seed, parts 2, 5, 6) ours {ours:?} against \
                             theirs {:?}",
                            (*seed, p[2], p[5], p[6])
                        ));
                        return;
                    }
                }
            };
            check(&grid, &d, 0, 7877);
            check(&grid, &d, 1, 7880);
            let inputs = resource_inputs(root, "EASTINDIES.xml", run.2, run.3, run.1)
                .expect("East Indies' rows");
            let n = place_resources(&mut grid, &mut d, &inputs, run.1);
            check(&grid, &d, 2, 7927);
            let mut kinds = std::collections::BTreeMap::<i32, usize>::new();
            for g in grid.goods.iter().flatten() {
                *kinds.entry(g.0).or_default() += 1;
            }
            use sim::mapgen::map_resources::site;
            let sites = [
                site::LADDER,
                site::GET_EARLY,
                site::GET_LATE,
                site::GET_WATER,
                site::FIND_AVAIL,
                site::PLAYER_RING,
                site::REGION_START,
            ]
            .map(|s| d.log.iter().filter(|x| x.0 == s).count());
            eprintln!(
                "{run:?}: ladder, get_early, get_late, get_water, find_avail_regions, player \
                 ring, region start draws {sites:?}"
            );
            placed.push((run.0, n, kinds));
            logs.push(((run.0, run.1, run.2, run.3, 0), d.log));
        }
        let islands = east_indies_make_traces(all, traces);
        let (met, stream) = stream_partings(&islands, &logs, resources_part);
        eprintln!(
            "East Indies resources: placed (seed, objects, goods by kind) {placed:?}; met whole \
             {met:?}, lengths {:?}; 7877, 7880, 7927 on {files:?} files",
            logs.iter().map(|(r, l)| (r.0, l.len())).collect::<Vec<_>>()
        );
        assert!(
            stream.is_empty(),
            "{} East Indies traces part from the port's resources:\n{}",
            stream.len(),
            say_partings(&stream)
        );
        assert!(
            parted.is_empty(),
            "{} part:\n{}",
            parted.len(),
            say_partings(&parted)
        );
        assert!(
            placed
                .iter()
                .all(|(_, _, k)| k.get(&0x1f).is_some_and(|&w| w > 0)),
            "a run placed no Whales: {placed:?}"
        );
        assert!(
            islands.len() >= ISLAND_PLACE_ALL_TRACES && files.iter().all(|&n| n >= ISLAND_FILES),
            "the resources walked {} traces and {files:?} files",
            islands.len()
        );
    }

    /// **Values on East Indies** (`docs/MAPGEN.md` §9, §15 step 5, item
    /// 3840): from each run's 7927 grid (3831's chain),
    /// `World::adjust_for_blocking` — seed and parts 2, 5 and 6 at 7937 —
    /// then `World::compute_all_vals`: the whole stream from `place_all`
    /// through the last value draw, draw for draw against every East Indies
    /// trace, then seed and parts 2, 5 and 6 at 7945 on every file that
    /// carries it. An archipelago: open sea on the map's border and a dozen
    /// islands, so the arms Great Lakes could not part (3830a) meet the
    /// grid here, and the test prints each one's reach.
    #[test]
    fn east_indies_s_values_are_the_traced_stream_and_7937_and_7945() {
        let (Some(all), Some(traces), Some(root)) =
            (archive(), make_traces(), crate::testenv::install_root())
        else {
            eprintln!("skipped: no kept dumps or no install on this machine");
            return;
        };
        let root = Path::new(&root);
        let range = max_range_349(root);
        let makes = land_makes(root).expect("rules.xml's LANDS");
        let runs = east_indies_files(all);
        let mut logs = Vec::new();
        let mut files = [0usize; 2];
        let mut parted = Vec::new();
        let mut reach = Vec::new();
        for (run, gs) in &runs {
            let (mut grid, mut d, tileset) = east_indies_at_7859(root, gs[0], *run, range);
            let ts = tileset_groups(root, &tileset).expect("the drawn tileset's groups");
            check_player_forest(&mut grid, sim::core::tuning::Tuning::RON.city_center_radius);
            nubify_forest(&mut grid, &mut d);
            change_bases(&mut grid, &mut d, &ts);
            let inputs = resource_inputs(root, "EASTINDIES.xml", run.2, run.3, run.1)
                .expect("East Indies' rows");
            place_resources(&mut grid, &mut d, &inputs, run.1);
            let mut check = |grid: &MapGrid, d: &Draws, k: usize, line: i64| {
                for g in gs {
                    let Some((_, _, seed, p)) = g.at("map.cpp", line) else {
                        continue;
                    };
                    files[k] += 1;
                    let ours = (
                        d.rng.seed,
                        grid.start_part(),
                        grid.cell_part(),
                        grid.tile_part(),
                    );
                    if ours != (*seed, p[2], p[5], p[6]) {
                        parted.push(format!(
                            "{run:?} at {line}: (seed, parts 2, 5, 6) ours {ours:?} against \
                             theirs {:?}",
                            (*seed, p[2], p[5], p[6])
                        ));
                        return;
                    }
                }
            };
            let groups = place_all_inputs_of(root, "EASTINDIES.xml", &tileset, run.2, run.3, 18)
                .expect("East Indies' place_all inputs");
            // 3830a's arms, measured on the 7927 grid: border ocean (the
            // 0x2000 edge), `SANDY` cells (`wet`'s land 1), the coast
            // cells' own `land` (record 3 over it), a rough coast cell
            // (the square's exemption) and ocean oil (record 7).
            let border = grid
                .cells
                .iter()
                .enumerate()
                .filter(|&(i, c)| {
                    let (x, y) = (i as i32 % grid.xs, i as i32 / grid.xs);
                    c.is_ocean() && (x == 0 || y == 0 || x == grid.xs - 1 || y == grid.ys - 1)
                })
                .count();
            let sandy = grid.cells.iter().filter(|c| c.land == 1).count();
            let coast_lands: std::collections::BTreeSet<i8> = grid
                .cells
                .iter()
                .filter(|c| c.flags & sim::mapgen::terrain_groups::flag::COAST != 0)
                .map(|c| c.land)
                .collect();
            let rough_coast = grid
                .cells
                .iter()
                .filter(|c| {
                    c.flags & sim::mapgen::terrain_groups::flag::COAST != 0
                        && (c.flags & 0x70 != 0
                            || (c.flags & sim::mapgen::terrain_groups::flag::ROCK == 0
                                && (c.land == 4 || c.land == 5)))
                })
                .count();
            let sea_oil = grid
                .cells
                .iter()
                .filter(|c| c.is_ocean() && c.flags & sim::mapgen::terrain_groups::flag::OIL != 0)
                .count();
            let mut regions = regions_of(&grid);
            let labels: Vec<i16> = grid.cells.iter().map(|c| c.region).collect();
            adjust_for_blocking(&mut grid, &mut regions, &groups.templates);
            // The re-run `find_all`: cells whose label it changed.
            let relabelled = grid
                .cells
                .iter()
                .zip(&labels)
                .filter(|(c, r)| c.region != **r)
                .count();
            check(&grid, &d, 0, 7937);
            let before = d.log.len();
            compute_all_vals(&mut grid, &mut d, &makes);
            let dry = grid.cells.iter().filter(|c| !c.is_ocean()).count();
            assert_eq!(d.log.len() - before, dry, "one draw a non-water cell");
            // The region-size factors: dry cells under each threshold.
            let size = grid.xs * grid.ys;
            let mut region_size = [0i32; 0x80];
            for c in &grid.cells {
                region_size[c.region as usize] += 1;
            }
            let under = [size / 128, size / 64, size / 16].map(|t| {
                grid.cells
                    .iter()
                    .filter(|c| !c.is_ocean() && region_size[c.region as usize] < t)
                    .count()
            });
            // The largest `val` a cell under each threshold keeps: where it
            // is 0 the factor's step truncates to the same byte either way.
            let top = [size / 128, size / 64, size / 16].map(|t| {
                grid.cells
                    .iter()
                    .filter(|c| !c.is_ocean() && region_size[c.region as usize] < t)
                    .map(|c| c.val)
                    .max()
                    .unwrap_or(0)
            });
            let lean = grid
                .cells
                .iter()
                .filter(|c| !c.is_ocean() && c.goods & 1 == 0)
                .count();
            reach.push((
                run.0,
                border,
                sandy,
                coast_lands,
                rough_coast,
                sea_oil,
                relabelled,
                under,
                top,
                lean,
                dry,
            ));
            check(&grid, &d, 1, 7945);
            logs.push(((run.0, run.1, run.2, run.3, 0), d.log));
        }
        let islands = east_indies_make_traces(all, traces);
        let (met, stream) = stream_partings(&islands, &logs, |s| s);
        eprintln!(
            "East Indies values: (seed, border ocean, sandy, coast lands, rough coast, sea oil, \
             relabelled, dry cells under size/128, /64, /16, their largest val, foodless, value draws) {reach:?}; \
             met whole {met:?}; 7937, 7945 on {files:?} files"
        );
        assert!(
            stream.is_empty(),
            "{} East Indies traces part from the port's values:\n{}",
            stream.len(),
            say_partings(&stream)
        );
        assert!(
            parted.is_empty(),
            "{} part:\n{}",
            parted.len(),
            say_partings(&parted)
        );
        assert!(
            islands.len() >= ISLAND_PLACE_ALL_TRACES && files.iter().all(|&n| n >= ISLAND_FILES),
            "the values walked {} traces and {files:?} files",
            islands.len()
        );
    }

    /// Each East Indies run's grid and stream at `map.cpp` 7945: 3840's
    /// chain from [`east_indies_at_7859`], in its order, as
    /// [`great_lakes_at_7945`] is Great Lakes'.
    fn east_indies_at_7945(
        root: &Path,
        g: &StartGrid,
        run: EiRun,
        range: i32,
        makes: &sim::mapgen::map_values::LandMakes,
    ) -> (MapGrid, Draws, String) {
        let (mut grid, mut d, tileset) = east_indies_at_7859(root, g, run, range);
        let ts = tileset_groups(root, &tileset).expect("the drawn tileset's groups");
        check_player_forest(&mut grid, sim::core::tuning::Tuning::RON.city_center_radius);
        nubify_forest(&mut grid, &mut d);
        change_bases(&mut grid, &mut d, &ts);
        let inputs = resource_inputs(root, "EASTINDIES.xml", run.2, run.3, run.1)
            .expect("East Indies' rows");
        place_resources(&mut grid, &mut d, &inputs, run.1);
        let groups = place_all_inputs_of(root, "EASTINDIES.xml", &tileset, run.2, run.3, 18)
            .expect("East Indies' place_all inputs");
        let mut regions = regions_of(&grid);
        adjust_for_blocking(&mut grid, &mut regions, &groups.templates);
        compute_all_vals(&mut grid, &mut d, makes);
        (grid, d, tileset)
    }

    /// **`Terrain::init` without heights on East Indies** (`docs/MAPGEN.md`
    /// §10, §15 step 6, item 3844): Great Lakes' check (3832) on the
    /// archipelago. From each run's 7945 grid ([`east_indies_at_7945`]),
    /// `EASTINDIES.xml`'s `SEA_MAP` 3 at part 4 of 734, and seed and parts
    /// 2, 5, 6 and 10–13 at every record from 734 to 706 on every East
    /// Indies file; then the half-land gate, which an archipelago opens on
    /// every island's shore, refused by name, and every cell the start
    /// dump prints `HALFLAND` gated. The parts each record from 7945 to
    /// `setup.cpp` 884 moves are tabulated per file first.
    #[test]
    fn east_indies_s_terrain_init_is_734_to_706_and_its_gate() {
        let (Some(all), Some(root)) = (archive(), crate::testenv::install_root()) else {
            eprintln!("skipped: no kept dumps or no install on this machine");
            return;
        };
        let root = Path::new(&root);
        let range = max_range_349(root);
        let makes = land_makes(root).expect("rules.xml's LANDS");
        let sea = sea_map(root, "EASTINDIES.xml").expect("EASTINDIES.xml's SEA_MAP");
        assert_eq!(sea, 3, "East Indies' SEA_MAP");
        // The disk: the parts each record from 7945 to 884 moves, as a
        // pattern, and how many East Indies files carry each record.
        let mut patterns: std::collections::BTreeMap<Vec<String>, usize> = Default::default();
        let mut carry: std::collections::BTreeMap<(String, i64), usize> = Default::default();
        for (_, g) in all.iter().filter(|(_, g)| g.style == 18) {
            let Some(from) = g
                .checksums
                .iter()
                .position(|(f, l, _, _)| f == "map.cpp" && *l == 7945)
            else {
                continue;
            };
            let mut pat = Vec::new();
            for w in g.checksums[from..].windows(2) {
                let (a, b) = (&w[0], &w[1]);
                *carry.entry((b.0.clone(), b.1)).or_default() += 1;
                let moved: Vec<usize> = (0..16).filter(|&k| a.3[k] != b.3[k]).collect();
                pat.push(format!(
                    "{} {}{}: {moved:?}",
                    b.0,
                    b.1,
                    if a.2 != b.2 { " (seed)" } else { "" }
                ));
                if b.0 == "setup.cpp" && b.1 == 884 {
                    break;
                }
            }
            *patterns.entry(pat).or_default() += 1;
        }
        for (pat, n) in &patterns {
            eprintln!("{n} East Indies files move, from 7945: {}", pat.join("; "));
        }
        eprintln!("East Indies files carrying each record after 7945: {carry:?}");
        let runs = east_indies_files(all);
        let (mut files, mut records, mut dumps) = (0, 0, 0);
        for (run, gs) in &runs {
            let (mut grid, d, _) = east_indies_at_7945(root, gs[0], *run, range, &makes);
            let coord = coord_flags(&grid);
            let gated: Vec<usize> = (0..coord.len())
                .filter(|&i| coord[i] & coord::GATE_MASK != 0)
                .collect();
            let count = |bit: u16| coord.iter().filter(|&&f| f & bit != 0).count();
            eprintln!(
                "{run:?}: CoordInfo NONE {}, 0x4 {}, 0x20 {}, OCEAN {}, shallow (0x80) {}; \
                 gated (0x84) {}",
                count(coord::NONE_CELL),
                count(coord::GATE_HALF),
                count(coord::COASTAL),
                count(coord::OCEAN),
                count(coord::SHALLOW),
                gated.len()
            );
            // 3832b's arms on the archipelago: the cells' own `land` 1 and
            // 3, world 0x4 without 0x400 and the reverse, and the shallow
            // cells only the 5×5 ring's outer sixteen reach.
            let lands = |l: i8| grid.cells.iter().filter(|c| c.land == l).count();
            let only = |a: u16, b: u16| {
                grid.cells
                    .iter()
                    .filter(|c| c.flags & a != 0 && c.flags & b == 0)
                    .count()
            };
            let outer = (0..grid.cells.len())
                .filter(|&i| {
                    let (x, y) = (i as i32 % grid.xs, i as i32 / grid.xs);
                    let shore = |dx: i32, dy: i32| {
                        let (u, v) = (x + dx, y + dy);
                        u >= 0 && v >= 0 && u < grid.xs && v < grid.ys && {
                            let c = &grid.cells[(v * grid.xs + u) as usize];
                            c.flags & 0x4 != 0 || c.land == 3
                        }
                    };
                    coord[i] & coord::SHALLOW != 0
                        && !sim::world::MOVE_49[1..9]
                            .iter()
                            .any(|&(dx, dy)| shore(dx, dy))
                })
                .count();
            eprintln!(
                "{run:?}: land 1 {}, land 3 {}; world 0x4 without 0x400 {}, 0x400 without 0x4 {}; \
                 shallow by the outer ring alone {outer}",
                lands(1),
                lands(3),
                only(0x4, 0x400),
                only(0x400, 0x4)
            );
            let parts = HalfLand::default().parts().expect("the lists start empty");
            let ours = (
                d.rng.seed,
                grid.start_part(),
                grid.cell_part(),
                grid.tile_part(),
                parts,
            );
            for g in gs {
                let (Some(before), Some(after)) = (g.at("map.cpp", 7945), g.at("setup.cpp", 734))
                else {
                    continue;
                };
                assert_eq!(
                    adler_rewrite(
                        before.3[4],
                        PART4_LEN,
                        PART4_SEA_MAP_AT,
                        &WORLD_SEA_MAP_BEFORE.to_le_bytes(),
                        &sea_map_after_make(WORLD_SEA_MAP_BEFORE, sea).to_le_bytes()
                    ),
                    after.3[4],
                    "part 4 at 734 on {run:?}"
                );
                let reached = before_halfland_records(g);
                assert!(!reached.is_empty(), "a file with 734 and no 706");
                for (f, l, seed, p) in reached {
                    assert_eq!(
                        ours,
                        (*seed, p[2], p[5], p[6], [p[10], p[11], p[12], p[13]]),
                        "(seed, parts 2, 5, 6, 10–13) at {f} {l} on {run:?}"
                    );
                    assert_eq!(p[4], after.3[4], "part 4 moved after 734, at {f} {l}");
                    records += 1;
                }
                let at720 = g.at("Terrain.cpp", 720).expect("720 after 706");
                assert_ne!(
                    (at720.3[5], at720.3[6]),
                    (ours.2, ours.3),
                    "720 stood still on an East Indies file"
                );
                files += 1;
                if let Some(cells) = &g.cells {
                    let half: Vec<usize> = (0..cells.len())
                        .filter(|&i| cells[i].flags & 0x100 != 0)
                        .collect();
                    let outside: Vec<(i32, i32)> = half
                        .iter()
                        .filter(|&&i| coord[i] & coord::GATE_MASK == 0)
                        .map(|&i| (i as i32 % grid.xs, i as i32 / grid.xs))
                        .collect();
                    assert!(
                        !half.is_empty() && outside.is_empty(),
                        "{} of the start dump's {} HALFLAND cells are not gated: {outside:?}",
                        outside.len(),
                        half.len()
                    );
                    dumps += 1;
                }
            }
            match terrain_init_without_heights(&mut grid, sea) {
                Err(Unported::HalfLand(cells)) => assert_eq!(cells.len(), gated.len()),
                other => {
                    panic!("the gate opens on East Indies, and `_wcoord` is refused: {other:?}")
                }
            }
        }
        eprintln!(
            "terrain init: EI 734..706 on {files} files, {records} records; the gate holds the \
             start dump's HALFLAND on {dumps} files"
        );
        assert!(
            files >= ISLAND_FILES && dumps >= ISLAND_FILES,
            "734..706 reached {files} East Indies files, the gate {dumps}"
        );
    }

    /// **The heights on East Indies, against the start dump's grid**
    /// (`docs/MAPGEN.md` §10, §15 step 7, item 3844): Great Lakes' check
    /// (3835) on the archipelago, whose shore blend runs round every
    /// island. `EASTINDIES.xml`'s `RIVERLIST` is empty, so no vertex is set
    /// apart: every vertex of every start dump that prints the grid is
    /// compared, and the gated cells with 1–15 water sub-tiles at 706 are
    /// the start dump's `HALFLAND`, cell for cell.
    #[test]
    fn east_indies_s_heights_are_the_start_dump_s_grid() {
        let (Some(all), Some(root)) = (archive(), crate::testenv::install_root()) else {
            eprintln!("skipped: no kept dumps or no install on this machine");
            return;
        };
        let root = Path::new(&root);
        let install = crate::Install::new(root);
        let range = max_range_349(root);
        let makes = land_makes(root).expect("rules.xml's LANDS");
        let meshes = crate::mountains::meshes(&install);
        let loaded = crate::load::load(&install).expect("the install's tables");
        let mut runs: std::collections::BTreeMap<EiRun, Vec<&str>> = Default::default();
        for (name, g) in all.iter().filter(|(_, g)| g.style == 18 && g.xs > 0) {
            let Some(before) = g.at("map.cpp", 7805) else {
                continue;
            };
            runs.entry((before.2, g.nations, g.xs, g.ys, g.map_size))
                .or_default()
                .push(name);
        }
        let (mut files, mut vertices) = (0, 0);
        let (mut half_files, mut half_cells) = (0, 0);
        let mut parted = Vec::new();
        for (run, names) in &runs {
            let g0 = &all.iter().find(|(n, _)| n == names[0]).expect("a file").1;
            let (grid, _, tileset) = east_indies_at_7945(root, g0, *run, range, &makes);
            let groups = place_all_inputs_of(root, "EASTINDIES.xml", &tileset, run.2, run.3, 18)
                .expect("East Indies' place_all inputs");
            let mut coord = coord_flags(&grid);
            let f = sim::mapgen::map_heights::fractals(grid.xs, grid.ys, g0.seed as u32);
            let mut z = sim::mapgen::map_heights::generate_land(&grid, &coord, &f);
            sim::mapgen::map_heights::build_coastal_data(&grid, &mut coord, &mut z, g0.seed as u32);
            let water: Vec<u32> = (0..grid.cells.len() as i32)
                .map(|i| {
                    sim::mapgen::map_heights::water_subtiles(&grid, &z, i % grid.xs, i / grid.xs)
                })
                .collect();
            sim::mapgen::map_heights::create_doobers(&grid, &mut z);
            sim::mapgen::map_heights::adjust_for_mountains(
                &grid,
                &mut z,
                &groups.templates,
                &meshes,
            );
            let gate = coord_flags(&grid);
            let ours_half: Vec<usize> = (0..grid.cells.len())
                .filter(|&i| gate[i] & coord::GATE_MASK != 0 && (1..16).contains(&water[i]))
                .collect();
            let tally = |pred: &dyn Fn(u32) -> bool| {
                (0..grid.cells.len())
                    .filter(|&i| gate[i] & coord::GATE_MASK != 0 && pred(water[i]))
                    .count()
            };
            eprintln!(
                "{run:?}: gated cells dry {}, all water {}, half {}",
                tally(&|w| w == 0),
                tally(&|w| w == 16),
                ours_half.len()
            );
            for name in names {
                let g = &all.iter().find(|(n, _)| n == name).expect("a file").1;
                if let Some(cells) = &g.cells {
                    let theirs: Vec<usize> = (0..cells.len())
                        .filter(|&i| cells[i].flags & 0x100 != 0)
                        .collect();
                    assert_eq!(
                        ours_half, theirs,
                        "{name}: the gated cells with 1–15 water sub-tiles at 706 are not the \
                         start dump's HALFLAND"
                    );
                    half_files += 1;
                    half_cells += theirs.len();
                }
                let Some(prefix) =
                    crate::testenv::dump(name).and_then(|p| start_prefix(Path::new(&p)))
                else {
                    continue;
                };
                let log = crate::gamelog::Log::parse(&prefix);
                let Some(init) = log.initial() else {
                    continue;
                };
                if init.heights.is_empty() {
                    continue;
                }
                crate::diff::PRE_ROSTER_HEIGHTS.with(|h| *h.borrow_mut() = Some(z.clone()));
                drop(crate::diff::build_sim(
                    &loaded,
                    &init,
                    sim::core::tuning::Tuning::RON,
                ));
                let ours = crate::diff::POST_ROSTER_HEIGHTS
                    .with(|h| h.borrow_mut().take())
                    .expect("the roster stood on the generated grid");
                assert_eq!(ours.len(), init.heights.len(), "{name}: the grid's size");
                let w = 4 * grid.xs + 1;
                let bad: Vec<usize> = (0..ours.len())
                    .filter(|&i| !ours[i].prints_as(init.heights[i]))
                    .collect();
                vertices += ours.len();
                if let Some(&i) = bad.first() {
                    let (vx, vy) = (i as i32 % w, i as i32 / w);
                    let at =
                        ((vy / 4).min(grid.ys - 1) * grid.xs + (vx / 4).min(grid.xs - 1)) as usize;
                    parted.push(format!(
                        "{name}: {} of {} vertices part, the first ({vx}, {vy}) (land {}, flags \
                         {:#x}, coord {:#x}) ours {:#x} {} against {}",
                        bad.len(),
                        ours.len(),
                        grid.cells[at].land,
                        grid.cells[at].flags,
                        coord[at],
                        ours[i].0,
                        f32::from_bits(ours[i].0),
                        init.heights[i]
                    ));
                }
                files += 1;
            }
        }
        eprintln!(
            "heights: EI start grids on {files} files, {vertices} vertices; HALFLAND cell-exact \
             on {half_files} files, {half_cells} cells"
        );
        assert!(
            parted.is_empty(),
            "{} of {files} files part:\n{}",
            parted.len(),
            parted.join("\n")
        );
        assert!(
            half_files >= ISLAND_FILES && files >= MAPGEN_EI_HEIGHT_FILES,
            "HALFLAND reached {half_files} East Indies files, the heights {files}"
        );
    }

    /// **East Indies' half-land at 720, and the records to 5012**
    /// (`docs/MAPGEN.md` §10, §15 step 6, item 3844): East Indies' walk
    /// (3843) on the archipelago's 7945 grid ([`east_indies_at_7945`]) and
    /// its 706 heights, where the gate opens round every island — seed and
    /// parts 5, 6 and 10–13 at every record from `Terrain.cpp` 720 to
    /// `map.cpp` 5012 on every East Indies file.
    #[test]
    fn east_indies_s_halfland_is_720_to_5012() {
        let (Some(all), Some(root)) = (archive(), crate::testenv::install_root()) else {
            eprintln!("skipped: no kept dumps or no install on this machine");
            return;
        };
        let root = Path::new(&root);
        let range = max_range_349(root);
        let makes = land_makes(root).expect("rules.xml's LANDS");
        let mut runs: std::collections::BTreeMap<EiRun, Vec<&StartGrid>> = Default::default();
        for (_, g) in all.iter().filter(|(_, g)| g.style == 18 && g.xs > 0) {
            let Some(before) = g.at("map.cpp", 7805) else {
                continue;
            };
            runs.entry((before.2, g.nations, g.xs, g.ys, g.map_size))
                .or_default()
                .push(g);
        }
        let (mut files, mut records, mut at5012, mut parted) = (0, 0, 0, Vec::new());
        for (run, gs) in &runs {
            let (mut grid, d, tileset) = east_indies_at_7945(root, gs[0], *run, range, &makes);
            let ts = tileset_groups(root, &tileset).expect("the drawn tileset's groups");
            let mut coord = coord_flags(&grid);
            let f = sim::mapgen::map_heights::fractals(grid.xs, grid.ys, gs[0].seed as u32);
            let mut z = sim::mapgen::map_heights::generate_land(&grid, &coord, &f);
            sim::mapgen::map_heights::build_coastal_data(
                &grid,
                &mut coord,
                &mut z,
                gs[0].seed as u32,
            );
            let combo = sim::mapgen::halfland::Combo {
                coast_base: ts.coast_base,
                num_tiles: [
                    Some(ts.base_tiles),
                    Some(ts.coastal_tiles),
                    Some(ts.ocean_tiles),
                    None,
                ],
            };
            let mut depth = 0;
            let lists = sim::mapgen::terrain_init::check_and_set_halfland_heights(
                &mut grid, &mut coord, &z, combo, &mut depth,
            )
            .unwrap_or_else(|e| panic!("{} nations: {e:?}", run.1));
            let p = lists.parts().expect("the lists' walk");
            let lists_parts = [p[0], p[1], p[2], p[3]];
            let state = |g: &MapGrid| (d.rng.seed, g.cell_part(), g.tile_part(), lists_parts);
            let s720 = state(&grid);
            sim::mapgen::halfland::create_doobers_flags(&mut grid);
            let s738 = state(&grid);
            let beach = sim::mapgen::halfland::Pass::new(&mut grid, &mut coord, &z, combo)
                .with_depth(depth)
                .convert_beach_to_sandy()
                .unwrap_or_else(|e| panic!("{} nations, the beach: {e:?}", run.1));
            let s5012 = state(&grid);
            eprintln!(
                "{} nations: {} half-land cells listed, {beach} beach cells, verify_land depth \
                 {depth}; 720 {s720:?}, 738 {s738:?}, 5012 {s5012:?}",
                run.1,
                lists.locs.len()
            );
            for g in gs {
                let (Some(from), Some(to)) = (
                    g.checksums
                        .iter()
                        .position(|(f, l, _, _)| f == "Terrain.cpp" && *l == 720),
                    g.checksums
                        .iter()
                        .position(|(f, l, _, _)| f == "map.cpp" && *l == 5012),
                ) else {
                    continue;
                };
                for (f, l, seed, p) in &g.checksums[from..=to] {
                    let ours = match (f.as_str(), *l) {
                        ("Terrain.cpp", 720) => s720,
                        ("map.cpp", 5012) => {
                            at5012 += 1;
                            s5012
                        }
                        _ => s738,
                    };
                    let theirs = (*seed, p[5], p[6], [p[10], p[11], p[12], p[13]]);
                    if ours != theirs {
                        parted.push(format!(
                            "{} nations, {f} {l}: ours {ours:?} theirs {theirs:?}",
                            run.1
                        ));
                    }
                    records += 1;
                }
                files += 1;
            }
        }
        eprintln!(
            "halfland: EI 720..5012 on {files} files, {records} records, 5012 on {at5012}; {} part",
            parted.len()
        );
        assert!(
            parted.is_empty(),
            "seed and parts 5, 6, 10–13 part at {} of {records} records:\n{}",
            parted.len(),
            parted[..parted.len().min(20)].join("\n")
        );
        assert!(
            files >= ISLAND_FILES && at5012 >= ISLAND_FILES,
            "720 reached {files} East Indies files, 5012 {at5012}"
        );
    }

    /// **Rivers on East Indies** (`docs/MAPGEN.md` §10, §15 step 8, item
    /// 3846): Great Sahara's check (3811) on the archipelago. From each
    /// run's 5012 grid (the walk of [`east_indies_s_halfland_is_720_to_5012`]),
    /// `Map::make_rivers` under `default.xml`'s threshold and
    /// `EASTINDIES.xml`'s empty `RIVERLIST` — seed and parts 2, 5, 6 and
    /// 10–13 at every record from 5012 to 5118 on every East Indies file,
    /// the records being exactly the lines the port prints, part 4 held.
    /// Each checkpoint's file count is printed first. No draw: the seed
    /// holds.
    #[test]
    fn east_indies_s_rivers_are_5012_to_5118() {
        let (Some(all), Some(root)) = (archive(), crate::testenv::install_root()) else {
            eprintln!("skipped: no kept dumps or no install on this machine");
            return;
        };
        let root = Path::new(&root);
        let range = max_range_349(root);
        let makes = land_makes(root).expect("rules.xml's LANDS");
        let thresh = river_thresh(root, "EASTINDIES.xml").expect("RIVER_THRESHOLD");
        let rivers = river_list(root, "EASTINDIES.xml").expect("a RIVERLIST");
        let standard = standard_map_size(root).expect("the Standard map size");
        assert_eq!(
            (thresh, rivers.len()),
            (8, 0),
            "default.xml's threshold, EASTINDIES.xml's empty list"
        );
        let city_radius = sim::core::tuning::Tuning::RON.city_center_radius;
        let mut runs: std::collections::BTreeMap<EiRun, Vec<&StartGrid>> = Default::default();
        let mut carried: std::collections::BTreeMap<i64, usize> = Default::default();
        for (_, g) in all.iter().filter(|(_, g)| g.style == 18 && g.xs > 0) {
            let Some(before) = g.at("map.cpp", 7805) else {
                continue;
            };
            for l in [5012, 5014, 5076, 5116, 5118] {
                if g.at("map.cpp", l).is_some() {
                    *carried.entry(l).or_default() += 1;
                }
            }
            runs.entry((before.2, g.nations, g.xs, g.ys, g.map_size))
                .or_default()
                .push(g);
        }
        eprintln!("rivers: EI files carrying each make_rivers line {carried:?}");
        let (mut files, mut records, mut parted) = (0, 0, Vec::new());
        for (run, gs) in &runs {
            let (mut grid, mut d, tileset) = east_indies_at_7945(root, gs[0], *run, range, &makes);
            let ts = tileset_groups(root, &tileset).expect("the drawn tileset's groups");
            let mut coord = coord_flags(&grid);
            let f = sim::mapgen::map_heights::fractals(grid.xs, grid.ys, gs[0].seed as u32);
            let mut z = sim::mapgen::map_heights::generate_land(&grid, &coord, &f);
            sim::mapgen::map_heights::build_coastal_data(
                &grid,
                &mut coord,
                &mut z,
                gs[0].seed as u32,
            );
            let combo = sim::mapgen::halfland::Combo {
                coast_base: ts.coast_base,
                num_tiles: [
                    Some(ts.base_tiles),
                    Some(ts.coastal_tiles),
                    Some(ts.ocean_tiles),
                    None,
                ],
            };
            let mut depth = 0;
            let lists = sim::mapgen::terrain_init::check_and_set_halfland_heights(
                &mut grid, &mut coord, &z, combo, &mut depth,
            )
            .unwrap_or_else(|e| panic!("{} nations: {e:?}", run.1));
            let p = lists.parts().expect("the lists' walk");
            let lists_parts = [p[0], p[1], p[2], p[3]];
            sim::mapgen::halfland::create_doobers_flags(&mut grid);
            sim::mapgen::halfland::Pass::new(&mut grid, &mut coord, &z, combo)
                .with_depth(depth)
                .convert_beach_to_sandy()
                .unwrap_or_else(|e| panic!("{} nations, the beach: {e:?}", run.1));
            let mut regions = regions_of(&grid);
            let mut ours = Vec::new();
            let phase = Phase {
                thresh,
                city_radius,
                rivers: &rivers,
                standard,
                seed: gs[0].seed as u32,
                nations: run.1,
            };
            let beds = make_rivers(&mut grid, &mut regions, &phase, &mut d, |l, g, d| {
                ours.push((
                    l,
                    (
                        d.rng.seed,
                        g.start_part(),
                        g.cell_part(),
                        g.tile_part(),
                        lists_parts,
                    ),
                ))
            });
            eprintln!("{} nations: {} river sources {beds:?}", run.1, beds.len());
            for g in gs {
                let reached = river_records(g);
                if reached.is_empty() {
                    continue;
                }
                let lines: Vec<i64> = reached.iter().map(|r| r.1).collect();
                let printed: Vec<i64> = ours.iter().map(|o| o.0).collect();
                assert_eq!(lines, printed, "the records make_rivers prints");
                for ((f, l, seed, p), (_, o)) in reached.iter().zip(&ours) {
                    let theirs = (*seed, p[2], p[5], p[6], [p[10], p[11], p[12], p[13]]);
                    if *o != theirs {
                        parted.push(format!(
                            "{} nations, {f} {l}: ours {o:?} theirs {theirs:?}",
                            run.1
                        ));
                    }
                    assert_eq!(p[4], reached[0].3[4], "part 4 moved at {f} {l}");
                    records += 1;
                }
                files += 1;
            }
        }
        eprintln!(
            "rivers: EI 5012..5118 on {files} files, {records} records; {} part",
            parted.len()
        );
        assert!(
            parted.is_empty(),
            "(seed, parts 2, 5, 6, 10–13) part at {} of {records} records:\n{}",
            parted.len(),
            parted[..parted.len().min(20)].join("\n")
        );
        assert!(
            files >= ISLAND_FILES,
            "5012..5118 reached {files} East Indies files"
        );
    }

    /// [`east_indies_at_894`]'s answer: the grid, the heights, the stream,
    /// parts 10–13, the troughs and the slope arm's tiles.
    type EiAt894 = (
        MapGrid,
        Vec<sim::num::single::Single>,
        Draws,
        [u32; 4],
        sim::mapgen::map_troughs::Troughs,
        Vec<(i32, i32)>,
    );

    /// One East Indies run carried to `Terrain.cpp` 894 (item 3851): the
    /// 5118 walk of [`east_indies_s_rivers_are_5012_to_5118`] with the oil
    /// cells' terraform (738) on the 706 heights, `make_rivers`, the
    /// troughs (`sim::mapgen::map_troughs::calculate_all`, which `RIVERLIST`'s
    /// emptiness leaves with nothing to calculate) and
    /// `adjust_for_mountains`. Returns the grid, the heights, the stream,
    /// parts 10–13, what the troughs made and the tiles `Cliffs::init`'s
    /// slope arm would be handed.
    fn east_indies_at_894(
        root: &Path,
        g0: &StartGrid,
        run: EiRun,
        range: i32,
        makes: &sim::mapgen::map_values::LandMakes,
    ) -> EiAt894 {
        let install = crate::Install::new(root);
        let meshes = crate::mountains::meshes(&install);
        let thresh = river_thresh(root, "EASTINDIES.xml").expect("RIVER_THRESHOLD");
        let rivers = river_list(root, "EASTINDIES.xml").expect("a RIVERLIST");
        let standard = standard_map_size(root).expect("the Standard map size");
        let (mut grid, mut d, tileset) = east_indies_at_7945(root, g0, run, range, makes);
        let ts = tileset_groups(root, &tileset).expect("the drawn tileset's groups");
        let groups = place_all_inputs_of(root, "EASTINDIES.xml", &tileset, run.2, run.3, 18)
            .expect("East Indies' place_all inputs");
        let mut coord = coord_flags(&grid);
        let f = sim::mapgen::map_heights::fractals(grid.xs, grid.ys, g0.seed as u32);
        let mut z = sim::mapgen::map_heights::generate_land(&grid, &coord, &f);
        sim::mapgen::map_heights::build_coastal_data(&grid, &mut coord, &mut z, g0.seed as u32);
        let combo = sim::mapgen::halfland::Combo {
            coast_base: ts.coast_base,
            num_tiles: [
                Some(ts.base_tiles),
                Some(ts.coastal_tiles),
                Some(ts.ocean_tiles),
                None,
            ],
        };
        let mut depth = 0;
        let lists = sim::mapgen::terrain_init::check_and_set_halfland_heights(
            &mut grid, &mut coord, &z, combo, &mut depth,
        )
        .unwrap_or_else(|e| panic!("{} nations: {e:?}", run.1));
        let p = lists.parts().expect("the lists' walk");
        sim::mapgen::halfland::create_doobers_flags(&mut grid);
        sim::mapgen::map_heights::create_doobers(&grid, &mut z);
        sim::mapgen::halfland::Pass::new(&mut grid, &mut coord, &z, combo)
            .with_depth(depth)
            .convert_beach_to_sandy()
            .unwrap_or_else(|e| panic!("{} nations, the beach: {e:?}", run.1));
        let mut regions = regions_of(&grid);
        let phase = Phase {
            thresh,
            city_radius: sim::core::tuning::Tuning::RON.city_center_radius,
            rivers: &rivers,
            standard,
            seed: g0.seed as u32,
            nations: run.1,
        };
        make_rivers(&mut grid, &mut regions, &phase, &mut d, |_, _, _| {});
        let troughs = sim::mapgen::map_troughs::calculate_all(
            &mut grid,
            &mut coord,
            &mut z,
            ts.riverbase,
            combo,
            depth,
            None,
        )
        .unwrap_or_else(|e| panic!("{} nations, the troughs: {e:?}", run.1));
        sim::mapgen::map_heights::adjust_for_mountains(&grid, &mut z, &groups.templates, &meshes);
        let slope = sim::mapgen::map_heights::slope_tiles(&grid);
        (grid, z, d, [p[0], p[1], p[2], p[3]], troughs, slope)
    }

    /// **East Indies at 894** (`docs/MAPGEN.md` §10, §15 step 8, item
    /// 3851): from each run's 5118 grid ([`east_indies_at_894`]), seed and
    /// parts 2, 5, 6 and 10–13 at `Terrain.cpp` 894 on every East Indies
    /// file that prints it, part 4 held; no river, no trough, and no tile
    /// for `Cliffs::init`'s slope arm.
    #[test]
    fn east_indies_s_tail_is_894() {
        let (Some(all), Some(root)) = (archive(), crate::testenv::install_root()) else {
            eprintln!("skipped: no kept dumps or no install on this machine");
            return;
        };
        let root = Path::new(&root);
        let range = max_range_349(root);
        let makes = land_makes(root).expect("rules.xml's LANDS");
        let mut runs: std::collections::BTreeMap<EiRun, Vec<&StartGrid>> = Default::default();
        for (_, g) in all.iter().filter(|(_, g)| g.style == 18 && g.xs > 0) {
            let Some(before) = g.at("map.cpp", 7805) else {
                continue;
            };
            runs.entry((before.2, g.nations, g.xs, g.ys, g.map_size))
                .or_default()
                .push(g);
        }
        let (mut files, mut parted) = (0, Vec::new());
        for (run, gs) in &runs {
            let (grid, _, d, lists, troughs, slope) =
                east_indies_at_894(root, gs[0], *run, range, &makes);
            eprintln!(
                "{} nations: sections {:?}, {} cells newly 0x1000, oil moved {:?}, {} slope tiles",
                run.1,
                troughs.sections,
                troughs.river_cells,
                troughs.moved,
                slope.len()
            );
            assert!(
                troughs.sections.is_empty() && slope.is_empty(),
                "{} nations: a trough or a slope tile on East Indies",
                run.1
            );
            let ours = (
                d.rng.seed,
                grid.start_part(),
                grid.cell_part(),
                grid.tile_part(),
                lists,
            );
            for g in gs {
                let Some((_, _, seed, p)) = g.at("Terrain.cpp", 894) else {
                    continue;
                };
                let theirs = (*seed, p[2], p[5], p[6], [p[10], p[11], p[12], p[13]]);
                if ours != theirs {
                    parted.push(format!(
                        "{} nations: ours {ours:?} theirs {theirs:?}",
                        run.1
                    ));
                }
                let Some((_, _, _, p5118)) = g.at("map.cpp", 5118) else {
                    continue;
                };
                assert_eq!(p[4], p5118[4], "part 4 moved between 5118 and 894");
                files += 1;
            }
        }
        eprintln!(
            "tail: 894 on {files} East Indies files; {} part",
            parted.len()
        );
        assert!(
            parted.is_empty(),
            "(seed, parts 2, 5, 6, 10–13) part at 894 on {} of {files} files:\n{}",
            parted.len(),
            parted[..parted.len().min(20)].join("\n")
        );
        assert!(
            files >= ISLAND_FILES,
            "894 reached {files} East Indies files"
        );
    }

    /// **The heights on East Indies at 894, every vertex** (`docs/MAPGEN.md`
    /// §10, §15 step 8, item 3851): [`east_indies_at_894`]'s heights — the
    /// half-land, the beach and the rivers' pass in their places — each
    /// file's own roster stood on them, against the start dump's grid; and
    /// the start dump's 0x1000 and 0x40 cells, which an archipelago with
    /// an empty `RIVERLIST` carries none of.
    #[test]
    fn east_indies_s_heights_at_894_are_the_start_dump_s_grid() {
        let (Some(all), Some(root)) = (archive(), crate::testenv::install_root()) else {
            eprintln!("skipped: no kept dumps or no install on this machine");
            return;
        };
        let root = Path::new(&root);
        let install = crate::Install::new(root);
        let range = max_range_349(root);
        let makes = land_makes(root).expect("rules.xml's LANDS");
        let loaded = crate::load::load(&install).expect("the install's tables");
        let mut runs: std::collections::BTreeMap<EiRun, Vec<&str>> = Default::default();
        for (name, g) in all.iter().filter(|(_, g)| g.style == 18 && g.xs > 0) {
            let Some(before) = g.at("map.cpp", 7805) else {
                continue;
            };
            runs.entry((before.2, g.nations, g.xs, g.ys, g.map_size))
                .or_default()
                .push(name);
        }
        let (mut files, mut vertices, mut cell_files) = (0, 0, 0);
        let (mut river, mut slope) = (0, 0);
        let mut parted = Vec::new();
        for (run, names) in &runs {
            let g0 = &all.iter().find(|(n, _)| n == names[0]).expect("a file").1;
            let (grid, z, _, _, _, _) = east_indies_at_894(root, g0, *run, range, &makes);
            for name in names {
                let g = &all.iter().find(|(n, _)| n == name).expect("a file").1;
                let Some(cells) = &g.cells else {
                    continue;
                };
                let flagged = |cs: &[WCell], f: u16| -> Vec<usize> {
                    (0..cs.len()).filter(|&i| cs[i].flags & f != 0).collect()
                };
                river += flagged(cells, 0x1000).len();
                slope += flagged(cells, 0x40).len();
                if flagged(&grid.cells, 0x1000) != flagged(cells, 0x1000) {
                    parted.push(format!(
                        "{name}: the 0x1000 cells, ours {} theirs {}",
                        flagged(&grid.cells, 0x1000).len(),
                        flagged(cells, 0x1000).len()
                    ));
                }
                cell_files += 1;
                let Some(prefix) =
                    crate::testenv::dump(name).and_then(|p| start_prefix(Path::new(&p)))
                else {
                    continue;
                };
                let log = crate::gamelog::Log::parse(&prefix);
                let Some(init) = log.initial() else {
                    continue;
                };
                if init.heights.is_empty() {
                    continue;
                }
                crate::diff::PRE_ROSTER_HEIGHTS.with(|h| *h.borrow_mut() = Some(z.clone()));
                drop(crate::diff::build_sim(
                    &loaded,
                    &init,
                    sim::core::tuning::Tuning::RON,
                ));
                let ours = crate::diff::POST_ROSTER_HEIGHTS
                    .with(|h| h.borrow_mut().take())
                    .expect("the roster stood on the generated grid");
                assert_eq!(ours.len(), init.heights.len(), "{name}: the grid's size");
                let w = 4 * grid.xs + 1;
                let bad: Vec<usize> = (0..ours.len())
                    .filter(|&i| !ours[i].prints_as(init.heights[i]))
                    .collect();
                vertices += ours.len();
                if let Some(&i) = bad.first() {
                    let (vx, vy) = (i as i32 % w, i as i32 / w);
                    parted.push(format!(
                        "{name}: {} of {} vertices part, the first ({vx}, {vy}) ours {:#x} {} \
                         against {}",
                        bad.len(),
                        ours.len(),
                        ours[i].0,
                        f32::from_bits(ours[i].0),
                        init.heights[i]
                    ));
                }
                files += 1;
            }
        }
        eprintln!(
            "heights: EI start grids at 894 on {files} files, {vertices} vertices; the cells on \
             {cell_files} files, {river} theirs 0x1000, {slope} theirs 0x40"
        );
        assert!(
            parted.is_empty(),
            "{} part:\n{}",
            parted.len(),
            parted[..parted.len().min(30)].join("\n")
        );
        assert_eq!(
            (river, slope),
            (0, 0),
            "an East Indies start dump's 0x1000 or 0x40 cell"
        );
        assert!(
            files >= MAPGEN_EI_HEIGHT_FILES && cell_files >= ISLAND_FILES,
            "the heights reached {files} East Indies files, the cells {cell_files}"
        );
    }

    /// The East Indies start dumps that print the height grid: a floor
    /// (56 on 2026-11-04, 57 on 2026-11-05).
    const MAPGEN_EI_HEIGHT_FILES: usize = 57;

    /// The East Indies traces whose `place_all` segment the stream check
    /// walks: a floor.
    const ISLAND_PLACE_ALL_TRACES: usize = 418;

    /// The Southwest Mesa files carrying 7805 and 7807, and the traces whose
    /// mask segment the stream check walks: floors (run1493, item 3869).
    const MESA_FILES: usize = 1;
    const MESA_TRACES: usize = 1;

    /// The §15 phases this module checks on Southwest Mesa: the mask (7807),
    /// the zero-draw passes (7835..7854, item 3872), `place_all` with
    /// the cliffs (7859, item 3875), and its tail and the resources
    /// (7861..7927, item 3878), the values (7937, 7945, item 3882), and
    /// `Terrain::init` without heights (734..5012, item 3885), the rivers
    /// (5012..5118, item 3888), and the heights with `Cliffs::init` (894,
    /// item 3890).
    const SOUTHWEST_MESA_CHECKED: i64 = 8;

    /// One Southwest Mesa file at 7807: its name, 7805's seed, ours and
    /// theirs as `(seed, part 2, part 5)`, and the words our draws step from.
    type MesaRun = (String, u32, (u32, u32, u32), (u32, u32, u32), Vec<u32>);

    /// Every Southwest Mesa file's 7807 run, ported: `(file, 7805's
    /// record, 7807's record, our grid, our draws as (site-less) words)`.
    fn mesa_at_7807(all: &[(String, StartGrid)]) -> Vec<MesaRun> {
        let mut out = Vec::new();
        for (name, g) in all.iter().filter(|(_, g)| g.style == 10) {
            let (Some(before), Some(after)) = (g.at("map.cpp", 7805), g.at("map.cpp", 7807)) else {
                continue;
            };
            assert!(g.xs > 0 && g.nations > 0, "{name}: no grid size or nations");
            let mut grid = MapGrid::new(g.xs, g.ys);
            let mut rng = Rng::new(before.2);
            // The words before each draw: the trace's record holds the word
            // a draw steps from, so stepping a twin by one roll per draw
            // walks them.
            let mut twin = Rng::new(before.2);
            let start_dist =
                sim::mapgen::southwest_mesa_make_continents(&mut grid, g.nations, &mut rng);
            assert_eq!(start_dist, (g.xs / 16).max(4), "{name}: `start_dist`");
            let mut words = Vec::new();
            while twin.seed != rng.seed && words.len() < 64 {
                words.push(twin.seed);
                twin.roll();
            }
            out.push((
                name.clone(),
                before.2,
                (rng.seed, grid.start_part(), grid.cell_part()),
                (after.2, after.3[2], after.3[5]),
                words,
            ));
        }
        out
    }

    /// **Southwest Mesa's mask at `map.cpp` 7807** (`docs/MAPGEN.md` §5,
    /// §15 step 1, item 3869): from the seed at 7805, the port lands on
    /// 7807's seed, part 2 and part 5 on every Southwest Mesa file that
    /// carries both — run1493, the default lobby at `--map 10`.
    #[test]
    fn southwest_mesa_s_mask_is_the_traced_7807() {
        let Some(all) = archive() else {
            eprintln!("skipped: no kept dumps on this machine");
            return;
        };
        let runs = mesa_at_7807(all);
        let parted: Vec<String> = runs
            .iter()
            .filter(|(_, _, ours, theirs, _)| ours != theirs)
            .map(|(n, _, ours, theirs, _)| {
                format!(
                    "{n}: (seed, part 2, part 5) at 7807, ours {ours:?} against theirs {theirs:?}"
                )
            })
            .collect();
        eprintln!(
            "7807: {} Southwest Mesa files, (7805 seed, ours, theirs) {:?}",
            runs.len(),
            runs.iter().map(|r| (r.1, r.2, r.3)).collect::<Vec<_>>()
        );
        assert!(
            parted.is_empty(),
            "{} part:\n{}",
            parted.len(),
            say_partings(&parted)
        );
        assert!(
            runs.len() >= MESA_FILES,
            "the 7807 check reached {} files",
            runs.len()
        );
        let pinned = MAPGEN
            .styles
            .iter()
            .find(|s| s.map == "SouthwestMesa")
            .expect("MAPGEN's SouthwestMesa row");
        assert_eq!(
            pinned.ported, SOUTHWEST_MESA_CHECKED,
            "a Southwest Mesa phase was ported or lost: re-pin `floors::MAPGEN` \
             and the handoff's `Mapgen:` line"
        );
    }

    /// **Southwest Mesa's mask, draw for draw** (`docs/MAPGEN.md` §5, §15
    /// step 1, item 3869): each Southwest Mesa trace's `make_continents`
    /// segment ([`mesa_part`]) opens on a Mesa file's 7805 seed and is, word
    /// for word, the four the port draws — every site inside
    /// `MapSouthwestMesa::make_continents`, none of Great Sahara's.
    #[test]
    fn southwest_mesa_s_mask_is_the_traced_stream() {
        let Some(all) = archive() else {
            eprintln!("skipped: no kept dumps on this machine");
            return;
        };
        let runs = mesa_at_7807(all);
        let run_of = |n: &str| {
            n.strip_prefix("gamelog-")
                .and_then(|r| r.split('-').next())
                .map(str::to_string)
        };
        let mut walked = 0;
        let mut parted = Vec::new();
        for (name, seed, _, _, words) in &runs {
            let Some(run) = run_of(name) else { continue };
            let trace = format!("rontrace-{run}.log");
            let Some(path) = crate::testenv::dump(&trace) else {
                parted.push(format!("{name}: no {trace} on disk"));
                continue;
            };
            let setup = setup_draws(Path::new(&path))
                .expect("a readable trace")
                .expect("a trace");
            let seg = mesa_part(&setup);
            let theirs: Vec<u32> = seg.iter().map(|&(_, w)| w).collect();
            if seg.first().map(|x| x.1) != Some(*seed) || &theirs != words {
                parted.push(format!(
                    "{trace}: ours {:x?} from 7805's {seed:#x}, theirs {seg:x?}",
                    words
                ));
            }
            walked += 1;
            eprintln!(
                "{trace}: {} mask draws, sites {:x?}",
                seg.len(),
                seg.iter().map(|x| x.0).collect::<Vec<_>>()
            );
        }
        assert!(
            parted.is_empty(),
            "{} part:\n{}",
            parted.len(),
            say_partings(&parted)
        );
        assert!(
            walked >= MESA_TRACES,
            "the stream check walked {walked} traces"
        );
    }

    /// **Southwest Mesa's zero-draw passes, 7835 to 7854** (`docs/MAPGEN.md`
    /// §6, §15 step 2, item 3872): from the port's 7807 grid
    /// ([`southwest_mesa_make_continents`] on 7805's seed), Great Lakes'
    /// four checkpoints on every Southwest Mesa file that carries them —
    /// run1493's one, under its one tileset `SW_desert`.
    #[test]
    fn southwest_mesa_s_zero_draw_passes_are_the_traced_7835_to_7854() {
        let (Some(all), Some(root)) = (archive(), crate::testenv::install_root()) else {
            eprintln!("skipped: no kept dumps or no install on this machine");
            return;
        };
        let root = Path::new(&root);
        let walk = zero_draw_walk(all, root, 10, "SOUTHWESTMESA.xml", |run| {
            let (seed, nations, xs, ys, _) = run;
            let mut grid = MapGrid::new(xs, ys);
            let mut draws = Draws::new(seed);
            sim::mapgen::southwest_mesa_make_continents(&mut grid, nations, &mut draws.rng);
            (grid, draws)
        });
        eprintln!(
            "7835, 7843, 7846, 7854: {:?} Southwest Mesa files, tilesets {:?}, regions {:?}",
            walk.carried, walk.tilesets, walk.regions
        );
        assert!(
            walk.parted.is_empty(),
            "{} part:\n{}",
            walk.parted.len(),
            say_partings(&walk.parted)
        );
        assert!(
            walk.carried.iter().all(|&n| n >= MESA_FILES),
            "the checkpoints reached {:?} files",
            walk.carried
        );
    }

    /// **`place_all` on Southwest Mesa, draw for draw** (`docs/MAPGEN.md`
    /// §7, §15 step 3, §18.3, item 3875): the port's tagged stream against
    /// run1493's `place_all` segment ([`place_all_part`] of [`make_draws`]),
    /// site and word, then seed, part 2 and part 5 at 7859 — the first
    /// chain whose groups hold cliffs.
    #[test]
    fn southwest_mesa_s_place_all_is_the_traced_stream_and_7859() {
        let (Some(all), Some(root)) = (archive(), crate::testenv::install_root()) else {
            eprintln!("skipped: no kept dumps or no install on this machine");
            return;
        };
        let root = Path::new(&root);
        let run_of = |n: &str| {
            n.strip_prefix("gamelog-")
                .and_then(|r| r.split('-').next())
                .map(str::to_string)
        };
        let (mut walked, mut files) = (0, 0);
        let mut parted = Vec::new();
        for (name, g) in all.iter().filter(|(_, g)| g.style == 10 && g.xs > 0) {
            let Some((grid, d)) = southwest_mesa_at_7859(root, g) else {
                continue;
            };
            if let Some(trace) = run_of(name).map(|r| format!("rontrace-{r}.log"))
                && let Some(path) = crate::testenv::dump(&trace)
                && let Some(seg) = make_draws(Path::new(&path)).expect("a readable trace")
            {
                let seg = place_all_part(&seg);
                walked += 1;
                if let Some(at) = first_parting(&d.log, seg) {
                    let say = |v: &[SetupDraw]| {
                        v.get(at.saturating_sub(2)..(at + 3).min(v.len()))
                            .map(|w| format!("{w:x?}"))
                    };
                    parted.push(format!(
                        "{trace}: draw {at} of ours {} / theirs {}: ours {:?}, theirs {:?}",
                        d.log.len(),
                        seg.len(),
                        say(&d.log),
                        say(seg)
                    ));
                }
            }
            eprintln!(
                "{name}: {} draws, cliffs (x, y, size, template) {:?}, cliff cells {}",
                d.log.len(),
                grid.cliffs,
                grid.cells.iter().filter(|c| c.flags & 0x40 != 0).count()
            );
            if let Some((_, _, seed, p)) = g.at("map.cpp", 7859) {
                files += 1;
                let ours = (d.rng.seed, grid.start_part(), grid.cell_part());
                let theirs = (*seed, p[2], p[5]);
                eprintln!("{name}: 7859 (seed, part 2, part 5) ours {ours:?}, theirs {theirs:?}");
                if ours != theirs {
                    parted.push(format!(
                        "{name}: 7859 (seed, part 2, part 5) ours {ours:?} against theirs \
                         {theirs:?}"
                    ));
                }
            }
        }
        eprintln!("Southwest Mesa place_all: {walked} traces, 7859 on {files} files");
        assert!(
            parted.is_empty(),
            "{} part:\n{}",
            parted.len(),
            say_partings(&parted)
        );
        assert!(
            walked >= MESA_TRACES && files >= MESA_FILES,
            "the place_all check walked {walked} traces and {files} files"
        );
    }

    /// **Southwest Mesa's group tail and resources, 7861 to 7927**
    /// (`docs/MAPGEN.md` §7, §8, §15 steps 3 and 4, item 3878): from the
    /// port's 7859 grid ([`southwest_mesa_at_7859`], the cliffs placed),
    /// `check_player_forest` (7861), `nubify_forest` (7865), the base
    /// passes with `fix_transitions` (7870), nothing through 7877 and
    /// 7880, then `place_resources` (7927) — seed and parts 2, 5 and 6 at
    /// each of the six checkpoints on every Southwest Mesa file, and the
    /// stream from the tail's first draw to the first `compute_val` draw,
    /// site and word, against run1493's [`make_draws`] segment.
    #[test]
    fn southwest_mesa_s_tail_and_resources_are_the_traced_stream_and_7861_to_7927() {
        let (Some(all), Some(root)) = (archive(), crate::testenv::install_root()) else {
            eprintln!("skipped: no kept dumps or no install on this machine");
            return;
        };
        let root = Path::new(&root);
        let fert = fertility(root, "SOUTHWESTMESA.xml").expect("its fertility");
        let ts = tileset_groups(root, &fert.tileset).expect("SW_desert's groups");
        let run_of = |n: &str| {
            n.strip_prefix("gamelog-")
                .and_then(|r| r.split('-').next())
                .map(str::to_string)
        };
        let (mut walked, mut files) = (0, [0usize; 6]);
        let mut parted = Vec::new();
        for (name, g) in all.iter().filter(|(_, g)| g.style == 10 && g.xs > 0) {
            let Some((mut grid, mut d)) = southwest_mesa_at_7859(root, g) else {
                continue;
            };
            let from = d.log.len();
            let mut check = |grid: &MapGrid, d: &Draws, k: usize, line: i64| {
                let Some((_, _, seed, p)) = g.at("map.cpp", line) else {
                    return;
                };
                files[k] += 1;
                let ours = (
                    d.rng.seed,
                    grid.start_part(),
                    grid.cell_part(),
                    grid.tile_part(),
                );
                let theirs = (*seed, p[2], p[5], p[6]);
                eprintln!("{name}: {line} (seed, parts 2, 5, 6) ours {ours:?}, theirs {theirs:?}");
                if ours != theirs {
                    parted.push(format!(
                        "{name} at {line}: (seed, parts 2, 5, 6) ours {ours:?} against theirs \
                         {theirs:?}"
                    ));
                }
            };
            // `check_player_forest`'s count: each start's city disc, rings 0
            // to `city_center_radius / 4 − 1`, in FOREST cells — three or
            // more and the start takes no patch.
            let t = sim::units::think::scout::circle::table();
            let k = (sim::core::tuning::Tuning::RON.city_center_radius / 4 - 1) as usize;
            let discs: Vec<usize> = (0..grid.starts[0].list.len())
                .map(|s| {
                    let (x0, y0) = (grid.starts[0].list[s], grid.starts[1].list[s]);
                    (t.radius[0]..t.radius[k])
                        .map(|i| {
                            (
                                x0 + i32::from(t.x[i as usize]),
                                y0 + i32::from(t.y[i as usize]),
                            )
                        })
                        .filter(|&(x, y)| {
                            x >= 0
                                && y >= 0
                                && x < grid.xs
                                && y < grid.ys
                                && grid.cells[(y * grid.xs + x) as usize].flags & 0x20 != 0
                        })
                        .count()
                })
                .collect();
            let forest = grid.cells.iter().filter(|c| c.flags & 0x20 != 0).count();
            check_player_forest(&mut grid, sim::core::tuning::Tuning::RON.city_center_radius);
            let patched = grid.cells.iter().filter(|c| c.flags & 0x20 != 0).count() - forest;
            check(&grid, &d, 0, 7861);
            nubify_forest(&mut grid, &mut d);
            check(&grid, &d, 1, 7865);
            change_bases(&mut grid, &mut d, &ts);
            check(&grid, &d, 2, 7870);
            let tail = d.log.len() - from;
            eprintln!("{name}: the starts' city discs hold {discs:?} FOREST cells at 7859");
            // What the tail's and the resources' inert arms would decide on
            // (item 3878's mutants): the cliff cells and how many of them
            // are unblocked, `land` 2, 0x1000, ocean, COAST, and class-1
            // tiles.
            let count = |p: &dyn Fn(&sim::mapgen::WCell) -> bool| {
                grid.cells.iter().filter(|c| p(c)).count()
            };
            eprintln!(
                "{name} at 7870: cliff cells {}, unblocked {}; land 2 {}, 0x1000 {}, ocean {}, \
                 COAST {}; class-1 tiles {}",
                count(&|c| c.flags & 0x40 != 0),
                count(&|c| c.flags & 0x40 != 0 && c.blocked == 0),
                count(&|c| c.land == 2),
                count(&|c| c.flags & 0x1000 != 0),
                count(&|c| c.is_ocean()),
                count(&|c| c.flags & 4 != 0),
                grid.tiles.iter().filter(|&&t| t & 3 == 1).count()
            );
            check(&grid, &d, 3, 7877);
            check(&grid, &d, 4, 7880);
            let inputs = resource_inputs(root, "SOUTHWESTMESA.xml", g.xs, g.ys, g.nations)
                .expect("Southwest Mesa's rows");
            eprintln!(
                "{name}: the rows' edge_keep_away {:?}",
                inputs
                    .sections
                    .iter()
                    .map(|s| s.iter().map(|r| r.edge_keep_away).collect::<Vec<_>>())
                    .collect::<Vec<_>>()
            );
            let n = place_resources(&mut grid, &mut d, &inputs, g.nations);
            check(&grid, &d, 5, 7927);
            let mut kinds = std::collections::BTreeMap::<i32, usize>::new();
            for x in grid.goods.iter().flatten() {
                *kinds.entry(x.0).or_default() += 1;
            }
            eprintln!(
                "{name} on {}: {patched} forest cells patched, {tail} tail draws, {} resource \
                 draws, {n} objects, goods by kind {kinds:?}",
                fert.tileset,
                d.log.len() - from - tail
            );
            if let Some(trace) = run_of(name).map(|r| format!("rontrace-{r}.log"))
                && let Some(path) = crate::testenv::dump(&trace)
                && let Some(seg) = make_draws(Path::new(&path)).expect("a readable trace")
            {
                walked += 1;
                let seg = resources_part(&seg);
                let theirs = &seg[place_all_part(seg).len()..];
                let ours = &d.log[from..];
                if let Some(at) = first_parting(ours, theirs) {
                    let say = |v: &[SetupDraw]| {
                        v.get(at.saturating_sub(2)..(at + 3).min(v.len()))
                            .map(|w| format!("{w:x?}"))
                    };
                    parted.push(format!(
                        "{trace}: tail and resources draw {at} of ours {} / theirs {}: ours \
                         {:?}, theirs {:?}",
                        ours.len(),
                        theirs.len(),
                        say(ours),
                        say(theirs)
                    ));
                }
            }
        }
        eprintln!("Southwest Mesa 7861..7927: {walked} traces, checkpoints on {files:?} files");
        assert!(
            parted.is_empty(),
            "{} part:\n{}",
            parted.len(),
            say_partings(&parted)
        );
        assert!(
            walked >= MESA_TRACES && files.iter().all(|&n| n >= MESA_FILES),
            "the tail walked {walked} traces and {files:?} files"
        );
    }

    /// **Values on Southwest Mesa** (`docs/MAPGEN.md` §9, §15 step 5, item
    /// 3882): from the port's 7927 grid ([`southwest_mesa_at_7927`]),
    /// `World::adjust_for_blocking` — seed and parts 2, 5 and 6 at 7937 —
    /// then `World::compute_all_vals`, one draw a non-water cell: the whole
    /// stream from `place_all` through the last value draw against
    /// run1493's [`make_draws`] segment, site and word, then seed and parts
    /// 2, 5 and 6 at 7945. The first values over cliff cells (0x40), so the
    /// test prints what a cliff decides on: the 0x40 cells, their 0x200
    /// ring, and the tiles of theirs a filled `cliff_mining_data` would
    /// give the 0x8000 bit (empty before `Cliffs::init`, §9).
    #[test]
    fn southwest_mesa_s_values_are_the_traced_stream_and_7937_and_7945() {
        let (Some(all), Some(root)) = (archive(), crate::testenv::install_root()) else {
            eprintln!("skipped: no kept dumps or no install on this machine");
            return;
        };
        let root = Path::new(&root);
        let makes = land_makes(root).expect("rules.xml's LANDS");
        let run_of = |n: &str| {
            n.strip_prefix("gamelog-")
                .and_then(|r| r.split('-').next())
                .map(str::to_string)
        };
        let (mut walked, mut files) = (0, [0usize; 2]);
        let mut parted = Vec::new();
        for (name, g) in all.iter().filter(|(_, g)| g.style == 10 && g.xs > 0) {
            let Some((mut grid, mut d)) = southwest_mesa_at_7927(root, g) else {
                continue;
            };
            let records = [7937, 7945].map(|line| {
                g.checksums
                    .iter()
                    .filter(|(f, l, _, _)| f == "map.cpp" && *l == line)
                    .count()
            });
            eprintln!("{name}: records at 7937, 7945: {records:?}");
            let mut check = |grid: &MapGrid, d: &Draws, k: usize, line: i64| {
                for (_, _, seed, p) in g
                    .checksums
                    .iter()
                    .filter(|(f, l, _, _)| f == "map.cpp" && *l == line)
                {
                    files[k] += 1;
                    let ours = (
                        d.rng.seed,
                        grid.start_part(),
                        grid.cell_part(),
                        grid.tile_part(),
                    );
                    let theirs = (*seed, p[2], p[5], p[6]);
                    eprintln!(
                        "{name}: {line} (seed, parts 2, 5, 6) ours {ours:?}, theirs {theirs:?}"
                    );
                    if ours != theirs {
                        parted.push(format!(
                            "{name} at {line}: (seed, parts 2, 5, 6) ours {ours:?} against \
                             theirs {theirs:?}"
                        ));
                    }
                }
            };
            let inputs = place_all_inputs(root, "SOUTHWESTMESA.xml", g.xs, g.ys, 10)
                .expect("Southwest Mesa's place_all inputs");
            let mut regions = regions_of(&grid);
            let was = grid.clone();
            let labels: Vec<i16> = grid.cells.iter().map(|c| c.region).collect();
            adjust_for_blocking(&mut grid, &mut regions, &inputs.templates);
            let cells = |bit: u16| grid.cells.iter().filter(|c| c.flags & bit != 0).count();
            let tiles = |bit: u16| grid.tiles.iter().filter(|&&m| m & bit != 0).count();
            let dead = (0..grid.cells.len())
                .filter(|&i| grid.cells[i].flags & 0x10 != was.cells[i].flags & 0x10)
                .count();
            let relabelled = grid
                .cells
                .iter()
                .zip(&labels)
                .filter(|(c, r)| c.region != **r)
                .count();
            // The 0x40 cells' tiles a filled cliff list would mark: gather
            // access (`has_gather_access(−1, 0, 1)`'s mask test and an open
            // neighbour) and no 0x8000 yet.
            let (txs, _) = grid.tile_dims();
            let gather = |m: u16| m & 0x30 == 0x30 || m & 3 == 2 || m & 3 == 1;
            let cliff_tiles: Vec<usize> = (0..grid.cells.len())
                .filter(|&i| grid.cells[i].flags & 0x40 != 0)
                .flat_map(|i| {
                    let (x, y) = (i as i32 % grid.xs, i as i32 / grid.xs);
                    (0..16).map(move |k| ((4 * y + k / 4) * txs + 4 * x + k % 4) as usize)
                })
                .collect();
            let cliff_gather = cliff_tiles
                .iter()
                .filter(|&&t| gather(grid.tiles[t]) && grid.tiles[t] & 0x8000 == 0)
                .count();
            eprintln!(
                "{name} at 7937: cliff cells {}, 0x200 cells {}, 0x8000 tiles {}, 0x38 tiles {}, \
                 0x2000 tiles {}, dead spots {dead}, relabelled {relabelled}; cliff tiles {}, \
                 their gather-mask tiles without 0x8000 {cliff_gather}",
                cells(0x40),
                cells(0x200),
                tiles(0x8000),
                tiles(0x38),
                tiles(0x2000),
                cliff_tiles.len()
            );
            // The placed ranges' tiles `Mountains::set_edge_flags` reads:
            // how many hold 0x8000, and how many of those lie in a forest
            // cell, which the forest pass marks again.
            let range_tiles: Vec<usize> = grid
                .mountains
                .iter()
                .flat_map(|&(mx, my, r)| {
                    inputs.templates[r]
                        .tiles
                        .iter()
                        .map(move |&(tx, ty)| ((ty + 4 * my) * txs + tx + 4 * mx) as usize)
                })
                .collect();
            let range_marked = range_tiles
                .iter()
                .filter(|&&t| grid.tiles[t] & 0x8000 != 0)
                .count();
            let range_in_forest = range_tiles
                .iter()
                .filter(|&&t| {
                    let (tx, ty) = (t as i32 % txs, t as i32 / txs);
                    grid.tiles[t] & 0x8000 != 0
                        && grid.cells[((ty / 4) * grid.xs + tx / 4) as usize].flags & 0x20 != 0
                })
                .count();
            eprintln!(
                "{name} at 7937: {} placed ranges, {} range tiles, {range_marked} with 0x8000, \
                 {range_in_forest} of those in a forest cell",
                grid.mountains.len(),
                range_tiles.len()
            );
            check(&grid, &d, 0, 7937);
            // `compute_val`'s food slots per dry cell (`get_land(…, 1)`'s
            // record over rings 3 and 4, a 0x1000 centre tile skipped): the
            // fewest, and the cells at exactly 5, where `> 4` and `> 5` part.
            let record = |c: &sim::mapgen::WCell| -> usize {
                let f = c.flags;
                if f & 4 != 0 {
                    3
                } else if f & 0x20 != 0 {
                    4
                } else if f & 0x50 != 0 {
                    5
                } else if f & sim::mapgen::terrain_groups::flag::ROCK != 0 {
                    6 + usize::from(f & sim::mapgen::terrain_groups::flag::OIL != 0)
                } else {
                    c.land as usize
                }
            };
            let t = sim::units::think::scout::circle::table();
            let food: Vec<usize> = (0..grid.cells.len())
                .map(|i| {
                    let (x, y) = (i as i32 % grid.xs, i as i32 / grid.xs);
                    (t.radius[2]..t.radius[4])
                        .map(|k| {
                            (
                                x + i32::from(t.x[k as usize]),
                                y + i32::from(t.y[k as usize]),
                            )
                        })
                        .filter(|&(u, v)| u >= 0 && v >= 0 && u < grid.xs && v < grid.ys)
                        .filter(|&(u, v)| {
                            grid.tiles[((4 * v + 2) * txs + 4 * u + 2) as usize] & 0x1000 == 0
                        })
                        .map(|(u, v)| {
                            let c = &grid.cells[(v * grid.xs + u) as usize];
                            makes[record(c)].iter().filter(|&&m| m == 0).count()
                        })
                        .sum()
                })
                .collect();
            eprintln!(
                "{name} at 7937: food slots fewest {:?}, cells at exactly 5: {}",
                food.iter().min(),
                food.iter().filter(|&&n| n == 5).count()
            );
            let before = d.log.len();
            compute_all_vals(&mut grid, &mut d, &makes);
            let dry = grid.cells.iter().filter(|c| !c.is_ocean()).count();
            assert_eq!(d.log.len() - before, dry, "one draw a non-water cell");
            let wets = grid
                .cells
                .iter()
                .filter(|c| c.flags & 0x100 != 0 || c.land == 1 || c.land == 2)
                .count();
            eprintln!("{name} at 7945: wet cells (HALFLAND, SANDY, OCEAN) {wets}");
            let mut region_size = [0i32; 0x80];
            for c in &grid.cells {
                region_size[c.region as usize] += 1;
            }
            let size = grid.xs * grid.ys;
            let under = [size / 128, size / 64, size / 16].map(|t| {
                grid.cells
                    .iter()
                    .filter(|c| !c.is_ocean() && region_size[c.region as usize] < t)
                    .count()
            });
            let cliff_vals: std::collections::BTreeSet<u8> = grid
                .cells
                .iter()
                .filter(|c| c.flags & 0x40 != 0)
                .map(|c| c.val)
                .collect();
            let lands: std::collections::BTreeSet<i8> = grid.cells.iter().map(|c| c.land).collect();
            eprintln!(
                "{name} at 7945: {dry} value draws, lands {lands:?}, dry cells under size/128, \
                 /64, /16 {under:?}, the cliff cells' vals {cliff_vals:?}"
            );
            check(&grid, &d, 1, 7945);
            if let Some(trace) = run_of(name).map(|r| format!("rontrace-{r}.log"))
                && let Some(path) = crate::testenv::dump(&trace)
                && let Some(seg) = make_draws(Path::new(&path)).expect("a readable trace")
            {
                walked += 1;
                if let Some(at) = first_parting(&d.log, &seg) {
                    let say = |v: &[SetupDraw]| {
                        v.get(at.saturating_sub(2)..(at + 3).min(v.len()))
                            .map(|w| format!("{w:x?}"))
                    };
                    parted.push(format!(
                        "{trace}: draw {at} of ours {} / theirs {}: ours {:?}, theirs {:?}",
                        d.log.len(),
                        seg.len(),
                        say(&d.log),
                        say(&seg)
                    ));
                }
                eprintln!("{trace}: {} draws place_all through the values", seg.len());
            }
        }
        eprintln!("Southwest Mesa values: {walked} traces, 7937, 7945 on {files:?} files");
        assert!(
            parted.is_empty(),
            "{} part:\n{}",
            parted.len(),
            say_partings(&parted)
        );
        assert!(
            walked >= MESA_TRACES && files.iter().all(|&n| n >= MESA_FILES),
            "the values walked {walked} traces and {files:?} files"
        );
    }

    /// **`Terrain::init` without heights on Southwest Mesa** (`docs/MAPGEN.md`
    /// §10, §15 step 6, item 3885): from the port's 7945 grid
    /// ([`southwest_mesa_at_7945`]), `Map::make`'s `sea_map` write — part 4
    /// at 734 as `SOUTHWESTMESA.xml`'s `SEA_MAP` — then `generate_land_lists`'
    /// flags, `check_and_set_halfland`'s height-free passes and
    /// `convert_beach_to_sandy`, Great Sahara's port unchanged. An all-land
    /// mask with cliffs: the test prints what each arm would enter (the
    /// gate, the 0x20 cells, the wet and relabelled cells, the beach), and
    /// seed and parts 2, 5, 6 and 10–13 at every record from 734 to 5012 are
    /// ours on run1493's one file.
    #[test]
    fn southwest_mesa_s_terrain_init_without_heights_is_734_to_5012() {
        let (Some(all), Some(root)) = (archive(), crate::testenv::install_root()) else {
            eprintln!("skipped: no kept dumps or no install on this machine");
            return;
        };
        let root = Path::new(&root);
        let sea = sea_map(root, "SOUTHWESTMESA.xml").expect("SOUTHWESTMESA.xml's SEA_MAP");
        let (mut files, mut records) = (0, 0);
        let mut parted = Vec::new();
        for (name, g) in all.iter().filter(|(_, g)| g.style == 10 && g.xs > 0) {
            let Some((mut grid, d)) = southwest_mesa_at_7945(root, g) else {
                continue;
            };
            let (Some(before), Some(after)) = (g.at("map.cpp", 7945), g.at("setup.cpp", 734))
            else {
                continue;
            };
            let wet = grid
                .cells
                .iter()
                .filter(|c| c.flags & 0x100 == 0 && (c.land == 1 || c.land == 2))
                .count();
            let relabel = grid
                .cells
                .iter()
                .filter(|c| c.land == 0 && c.region > 0x40)
                .count();
            let shore = grid
                .cells
                .iter()
                .filter(|c| c.flags & 0x4 != 0 || c.land == 3)
                .count();
            let lands: std::collections::BTreeSet<i8> = grid.cells.iter().map(|c| c.land).collect();
            let (sea_map, coord, half) = terrain_init_without_heights(&mut grid, sea)
                .unwrap_or_else(|u| panic!("{name}: an unported arm: {u:?}"));
            let count = |bit: u16| coord.iter().filter(|&&f| f & bit != 0).count();
            eprintln!(
                "{name}: SEA_MAP {sea}, lands {lands:?}, 0x4-or-NONE cells {shore}, wet cells \
                 {wet}, BASELAND above region 0x40 {relabel}, cliff cells {}; CoordInfo 0x20 \
                 {}, 0x4 {}, 0x80 {}, gated (0x84) {}",
                grid.cells.iter().filter(|c| c.flags & 0x40 != 0).count(),
                count(coord::COASTAL),
                count(coord::GATE_HALF),
                count(coord::SHALLOW),
                count(coord::GATE_MASK)
            );
            let parts = half.parts().expect("empty half-land lists");
            let part4 = adler_rewrite(
                before.3[4],
                PART4_LEN,
                PART4_SEA_MAP_AT,
                &WORLD_SEA_MAP_BEFORE.to_le_bytes(),
                &sea_map.to_le_bytes(),
            );
            if part4 != after.3[4] {
                parted.push(format!(
                    "{name}: part 4 at 734 ours {part4:#x} against theirs {:#x}",
                    after.3[4]
                ));
            }
            let reached = terrain_init_records(g);
            eprintln!(
                "{name}: 734..5012 carries {} records: {:?}",
                reached.len(),
                reached.iter().map(|r| r.1).collect::<Vec<_>>()
            );
            assert!(!reached.is_empty(), "{name}: a file with 734 and no 5012");
            for (f, l, seed, p) in reached {
                let ours = (
                    d.rng.seed,
                    grid.start_part(),
                    grid.cell_part(),
                    grid.tile_part(),
                    parts,
                );
                let theirs = (*seed, p[2], p[5], p[6], [p[10], p[11], p[12], p[13]]);
                if ours != theirs || p[4] != after.3[4] {
                    parted.push(format!(
                        "{name} at {f} {l}: (seed, parts 2, 5, 6, 10–13) ours {ours:?} against \
                         theirs {theirs:?}, part 4 {:#x} against 734's {:#x}",
                        p[4], after.3[4]
                    ));
                }
                records += 1;
            }
            files += 1;
        }
        eprintln!("Southwest Mesa terrain init: 734..5012 on {files} files, {records} records");
        assert!(
            parted.is_empty(),
            "{} part:\n{}",
            parted.len(),
            say_partings(&parted)
        );
        assert!(
            files >= MESA_FILES && records >= MESA_TERRAIN_RECORDS,
            "734..5012 reached {files} Southwest Mesa files, {records} records"
        );
    }

    /// run1493's records from `setup.cpp` 734 to `map.cpp` 5012: a floor
    /// (23 on 2026-11-05, item 3885).
    const MESA_TERRAIN_RECORDS: usize = 23;

    /// **Rivers on Southwest Mesa** (`docs/MAPGEN.md` §10, §15 step 8, item
    /// 3888): Great Sahara's check (3811) on the first river phase run over
    /// cliff cells. From the port's 5012 grid ([`southwest_mesa_at_7945`],
    /// then step 6's `terrain_init_without_heights`), `Map::make_rivers`
    /// under `default.xml`'s threshold and `SOUTHWESTMESA.xml`'s empty
    /// `RIVERLIST` — seed and parts 2, 5, 6 and 10–13 at every record from
    /// 5012 to 5118 on run1493's file, the records being exactly the lines
    /// the port prints, part 4 held. The test prints what the walk sees:
    /// the forest cells it may start from, the cliff cells among them and
    /// beside the sources, and the sources. No draw: the seed holds.
    #[test]
    fn southwest_mesa_s_rivers_are_5012_to_5118() {
        let (Some(all), Some(root)) = (archive(), crate::testenv::install_root()) else {
            eprintln!("skipped: no kept dumps or no install on this machine");
            return;
        };
        let root = Path::new(&root);
        let sea = sea_map(root, "SOUTHWESTMESA.xml").expect("SOUTHWESTMESA.xml's SEA_MAP");
        let thresh = river_thresh(root, "SOUTHWESTMESA.xml").expect("RIVER_THRESHOLD");
        let rivers = river_list(root, "SOUTHWESTMESA.xml").expect("a RIVERLIST");
        let standard = standard_map_size(root).expect("the Standard map size");
        assert_eq!(
            (thresh, rivers.len()),
            (8, 0),
            "default.xml's threshold, SOUTHWESTMESA.xml's empty list"
        );
        let city_radius = sim::core::tuning::Tuning::RON.city_center_radius;
        let (mut files, mut records, mut parted) = (0, 0, Vec::new());
        for (name, g) in all.iter().filter(|(_, g)| g.style == 10 && g.xs > 0) {
            let carried: Vec<i64> = [5012, 5014, 5076, 5116, 5118]
                .into_iter()
                .filter(|&l| g.at("map.cpp", l).is_some())
                .collect();
            eprintln!("{name}: make_rivers lines on the file {carried:?}");
            let Some((mut grid, mut d)) = southwest_mesa_at_7945(root, g) else {
                continue;
            };
            let (_, _, half) = terrain_init_without_heights(&mut grid, sea)
                .unwrap_or_else(|u| panic!("{name}: an unported arm: {u:?}"));
            let parts = half.parts().expect("empty half-land lists");
            let cliff = |c: &sim::mapgen::WCell| c.flags & 0x40 != 0;
            let forest = grid.cells.iter().filter(|c| c.flags & 0x21 == 0x20);
            eprintln!(
                "{name}: forest cells {}, cliff among them {}, cliff cells {}, rock {}",
                forest.clone().count(),
                forest.filter(|c| cliff(c)).count(),
                grid.cells.iter().filter(|c| cliff(c)).count(),
                grid.cells.iter().filter(|c| c.flags & 0x8 != 0).count()
            );
            let (xs, ys) = (grid.xs, grid.ys);
            let mountain = |x: i32, y: i32| {
                (0..16).any(|j| {
                    let (tx, ty) = (4 * x + (j & 3), 4 * y + (j >> 2));
                    grid.tiles[(ty * 4 * xs + tx) as usize] & 3 == 2
                })
            };
            let cells = (0..ys).flat_map(|y| (0..xs).map(move |x| (x, y)));
            let at = |x: i32, y: i32| &grid.cells[(y * xs + x) as usize];
            let touching = cells
                .clone()
                .filter(|&(x, y)| {
                    at(x, y).flags & 0x21 == 0x20
                        && (-1..=1).any(|dy| {
                            (-1..=1).any(|dx| {
                                let (u, v) = (x + dx, y + dy);
                                u >= 0 && v >= 0 && u < xs && v < ys && cliff(at(u, v))
                            })
                        })
                })
                .count();
            eprintln!(
                "{name}: cliff cells with a mountain tile {}, forest cells with a cliff in \
                 their eight {touching}",
                cells
                    .filter(|&(x, y)| cliff(at(x, y)) && mountain(x, y))
                    .count()
            );
            let mut regions = regions_of(&grid);
            let mut ours = Vec::new();
            let phase = Phase {
                thresh,
                city_radius,
                rivers: &rivers,
                standard,
                seed: g.seed as u32,
                nations: g.nations,
            };
            let beds = make_rivers(&mut grid, &mut regions, &phase, &mut d, |l, g, d| {
                ours.push((
                    l,
                    (
                        d.rng.seed,
                        g.start_part(),
                        g.cell_part(),
                        g.tile_part(),
                        parts,
                    ),
                ))
            });
            let cliff_within = |r: i32| {
                beds.iter()
                    .filter(|&&(x, y)| {
                        (-r..=r).any(|dy| {
                            (-r..=r).any(|dx| {
                                let (u, v) = (x + dx, y + dy);
                                u >= 0
                                    && v >= 0
                                    && u < grid.xs
                                    && v < grid.ys
                                    && cliff(&grid.cells[(v * grid.xs + u) as usize])
                            })
                        })
                    })
                    .count()
            };
            eprintln!(
                "{name}: {} river sources, {} with a cliff cell in their eight, {} in their 7×7 \
                 {beds:?}",
                beds.len(),
                cliff_within(1),
                cliff_within(3)
            );
            for (l, o) in &ours {
                eprintln!("{name}: ours at {l}: {o:?}");
            }
            let reached = river_records(g);
            eprintln!(
                "{name}: 5012..5118 carries {} records: {:?}",
                reached.len(),
                reached.iter().map(|r| r.1).collect::<Vec<_>>()
            );
            assert!(!reached.is_empty(), "{name}: a file without 5012..5118");
            let lines: Vec<i64> = reached.iter().map(|r| r.1).collect();
            let printed: Vec<i64> = ours.iter().map(|o| o.0).collect();
            assert_eq!(lines, printed, "{name}: the records make_rivers prints");
            for ((f, l, seed, p), (_, o)) in reached.iter().zip(&ours) {
                let theirs = (*seed, p[2], p[5], p[6], [p[10], p[11], p[12], p[13]]);
                if *o != theirs || p[4] != reached[0].3[4] {
                    parted.push(format!(
                        "{name} at {f} {l}: (seed, parts 2, 5, 6, 10–13) ours {o:?} against \
                         theirs {theirs:?}, part 4 {:#x} against 5012's {:#x}",
                        p[4], reached[0].3[4]
                    ));
                }
                records += 1;
            }
            files += 1;
        }
        eprintln!("Southwest Mesa rivers: 5012..5118 on {files} files, {records} records");
        assert!(
            parted.is_empty(),
            "{} part:\n{}",
            parted.len(),
            say_partings(&parted)
        );
        assert!(
            files >= MESA_FILES && records >= MESA_RIVER_RECORDS,
            "5012..5118 reached {files} Southwest Mesa files, {records} records"
        );
    }

    /// run1493's records from `map.cpp` 5012 to 5118: a floor (5 on
    /// 2026-11-05, item 3888).
    const MESA_RIVER_RECORDS: usize = 5;

    /// **`Cliffs::init` on Southwest Mesa** (`docs/MAPGEN.md` §10, §15 step
    /// 7, §18.3, §18.4, item 3890): from the port's 5118 grid, the heights
    /// and the cliffs ([`southwest_mesa_at_894`]) — seed and parts 2, 5, 6
    /// and 10–13 at `Terrain.cpp` 894 on run1493's file, part 4 held from
    /// 5118. The test prints what the slope arm was handed and passed, the
    /// 0x40 cells it cleared, the goods it moved and the edge bits.
    #[test]
    fn southwest_mesa_s_cliffs_are_894() {
        let (Some(all), Some(root)) = (archive(), crate::testenv::install_root()) else {
            eprintln!("skipped: no kept dumps or no install on this machine");
            return;
        };
        let root = Path::new(&root);
        let (mut files, mut parted) = (0, Vec::new());
        for (name, g) in all.iter().filter(|(_, g)| g.style == 10 && g.xs > 0) {
            let Some((grid, _, d, lists, c)) = southwest_mesa_at_894(root, g) else {
                continue;
            };
            let blocked: usize = grid.cells.iter().map(|c| usize::from(c.blocked)).sum();
            eprintln!(
                "{name}: {} cliffs queued; slope arm handed {} tiles, passed {}; 0x40 cells \
                 cleared {}, left {}; move_goody called {} times, oil moved {:?}, goods moved {:?}; \
                 mining tiles {}, 0x8000 given {}; blocked tiles {blocked}",
                grid.cliffs.len(),
                c.handed,
                c.slope.len(),
                c.cleared.len(),
                grid.cells.iter().filter(|c| c.flags & 0x40 != 0).count(),
                c.goody_calls,
                c.moved,
                c.goods,
                c.mining.iter().map(Vec::len).sum::<usize>(),
                c.edge
            );
            // The arms its mutants leave standing (item 3890), each with
            // what it was handed to decide: all nought on run1493.
            let i = &c.inert;
            eprintln!(
                "{name}: inert by the grid — place_cliff's box vertices with 0x10, dry, 0x1000, \
                 CoordInfo 0x4: {:?}; assess's tiles refused as COAST/land 1–2 and as a \
                 mountain's: {:?}; nearest span to the threshold {} ulps; corners past ±10000 on \
                 {} tiles; masks carrying 0x2 at the rewrite {}; closing move_goody calls that \
                 moved anything {}; zero-count cliff cells {}; good-arm cells refused for south \
                 forest alone {}",
                i.box_skips,
                i.refused,
                i.nearest_ulps,
                i.past_clamp,
                i.bit1_rewritten,
                i.closing_moves,
                i.zero_count_cells,
                i.south_forest
            );
            // A grid that hands one of them something makes its mutant
            // scorable: this fails so that the next file says which.
            let decided = sim::mapgen::cliffs::Inert {
                nearest_ulps: i.nearest_ulps,
                ..Default::default()
            };
            assert!(
                *i == decided && i.nearest_ulps > 1,
                "{name}: an inert arm of Cliffs::init is handed a case: {i:?}"
            );
            let (Some(at), Some(before)) = (g.at("Terrain.cpp", 894), g.at("map.cpp", 5118)) else {
                continue;
            };
            let ours = (
                d.rng.seed,
                grid.start_part(),
                grid.cell_part(),
                grid.tile_part(),
                lists,
            );
            let p = at.3;
            let theirs = (at.2, p[2], p[5], p[6], [p[10], p[11], p[12], p[13]]);
            if ours != theirs || p[4] != before.3[4] {
                parted.push(format!(
                    "{name} at 894: (seed, parts 2, 5, 6, 10–13) ours {ours:?} against theirs \
                     {theirs:?}, part 4 {:#x} against 5118's {:#x}",
                    p[4], before.3[4]
                ));
            }
            files += 1;
        }
        eprintln!("Southwest Mesa cliffs: 894 on {files} files");
        assert!(
            parted.is_empty(),
            "{} part:\n{}",
            parted.len(),
            say_partings(&parted)
        );
        assert!(
            files >= MESA_FILES,
            "894 reached {files} Southwest Mesa files"
        );
    }

    /// **The cliff arm of a mine, against run1516's frame 100** (item 3942,
    /// `docs/AI.md` §400; ECONOMY, "The cliff arm"). run1516b's Mine
    /// `0/2007`, added beside a cliff on Southwest Mesa, dumps `mtn -1`,
    /// `cliff 7` and a list of 189 tiles. The cliffs are the port's
    /// (`Cliffs::init` on run1493's grid, the same seed 7236 and lobby,
    /// [`southwest_mesa_at_894`]), laid on a [`sim::Sim`] whose tile masks
    /// are that grid's and whose owners are run1516b's start dump; the Mine
    /// type is the install's, at the dumped position. Every mining list on
    /// the frame is compared: the cliff, the range, the length and the tiles
    /// as a set (the order is the placement's shuffle, off the sync stream).
    /// The range index is not compared on a cliff list: this crate's
    /// `MiningList` carries neither index, and the arm is named instead.
    #[test]
    fn run1516_s_mine_takes_cliff_7_s_tiles_on_100() {
        let (Some(all), Some(root)) = (archive(), crate::testenv::install_root()) else {
            eprintln!("skipped: no kept dumps or no install on this machine");
            return;
        };
        let name = "gamelog-run1516b-southwestmesa-cliffmine-cover0-clickfree.txt";
        let Some(path) = crate::testenv::dump(name) else {
            eprintln!("skipped: {name} is not on this machine");
            return;
        };
        let root = Path::new(&root);
        let Some((_, g)) = all
            .iter()
            .find(|(n, g)| n.contains("run1493") && g.style == 10)
        else {
            eprintln!("skipped: run1493's start grid is not on this machine");
            return;
        };
        let (grid, _, _, _, cliffs) = southwest_mesa_at_894(root, g).expect("run1493 to 894");
        let text = crate::capture::read(Path::new(&path));
        let log = Log::parse(&text);
        let init = log.initial().expect("run1516b's start dump");
        let seed = init
            .world
            .iter()
            .find(|(k, _)| *k == "seed")
            .and_then(|(_, v)| v.trim().parse::<i32>().ok());
        assert_eq!(seed, Some(g.seed), "run1516b is run1493's map");
        let cells = world_cells(&init.world);
        assert_eq!(
            cells.len(),
            (grid.xs * grid.ys) as usize,
            "run1516b's start WORLD"
        );

        let loaded = crate::load::load(&crate::Install::new(root)).unwrap();
        let mut w = sim::world::World::new(grid.xs, grid.ys);
        w.fill_region(
            sim::world::Terrain::Land,
            sim::world::Cell::new(0, 0),
            sim::world::Cell::new(grid.xs - 1, grid.ys - 1),
        );
        let mut s = sim::Sim::new(sim::core::tuning::Tuning::RON, w, 2);
        for bt in &loaded.build_types {
            s.add_build_type(bt.clone());
        }
        let keep = sim::world::tile::SURFACE | sim::world::tile::GATHERED_FROM | 0x8000;
        for ty in 0..4 * grid.ys {
            for tx in 0..4 * grid.xs {
                let m = grid.tiles[(ty * 4 * grid.xs + tx) as usize] & keep;
                s.world.set_tile_bits(sim::Pos::new(tx, ty), m);
            }
        }
        for (i, c) in cells.iter().enumerate() {
            if c.who >= 0 {
                let cell = sim::world::Cell::new(i as i32 % grid.xs, i as i32 / grid.xs);
                s.world.set_owner(
                    cell,
                    sim::world::Owner::Player(c.who as sim::Player),
                    sim::world::Owner::None,
                );
            }
        }
        s.place_cliffs(&cliffs.mining);

        // Block 101 (`BEGIN FRAME 101`) closes the `add`'s trace frame 100,
        // and is the first that holds the Mine; block 100 holds 14 buildings.
        let theirs = log.frame_builds(101);
        assert_eq!(
            log.frame_builds(100).iter().filter(|b| b.o == 2007).count(),
            0
        );
        let mines: Vec<_> = theirs
            .iter()
            .filter(|b| b.mtn.is_some_and(|m| m >= 0) || b.cliff.is_some_and(|c| c >= 0))
            .collect();
        let mut checked = 0;
        for b in &mines {
            let ty = loaded
                .build_of_type_index(b.orig_type.expect("orig_type") as i32)
                .expect("the mine's build type");
            let pos = sim::Pos::new(b.pos.x as i32, b.pos.y as i32);
            let corner = s.tile_corner(ty, pos);
            let centre = s.footprint_centre(ty, corner);
            let arm = s.mine_arm(centre);
            let ours = s.gather_tcoords(ty, b.who as sim::Player, corner);
            let want: std::collections::BTreeSet<(i64, i64)> =
                b.gather_from.iter().copied().collect();
            let got: std::collections::BTreeSet<(i64, i64)> = ours
                .iter()
                .map(|p| (i64::from(p.x), i64::from(p.y)))
                .collect();
            eprintln!(
                "run1516b 101: mine {}/{} orig_type {:?} at {:?}: theirs mtn {:?} cliff {:?} \
                 length {:?} size {:?} ({} pairs); ours {arm:?}, nearest cliff {:?}, \
                 {} tiles ({} shared), count {}",
                b.who,
                b.o,
                b.orig_type,
                b.pos,
                b.mtn,
                b.cliff,
                b.mining_len,
                b.mining_size,
                b.gather_from.len(),
                s.find_nearest_cliff(centre),
                got.len(),
                want.intersection(&got).count(),
                s.max_gatherers_at(ty, b.who as sim::Player, corner),
            );
            let named = match arm {
                sim::economy::gather::MineArm::Cliff(k) => (-1, k as i64),
                sim::economy::gather::MineArm::Range => (b.mtn.unwrap_or(-1), -1),
                sim::economy::gather::MineArm::None => (-1, -1),
            };
            assert_eq!(
                named,
                (b.mtn.unwrap(), b.cliff.unwrap()),
                "mine {}/{}: the arm",
                b.who,
                b.o
            );
            assert_eq!(
                b.mining_len,
                Some(b.gather_from.len() as i64),
                "the dump's own length"
            );
            assert_eq!(got.len(), want.len(), "mine {}/{}: the length", b.who, b.o);
            assert_eq!(got, want, "mine {}/{}: the tiles", b.who, b.o);
            // Cliff 7 is 189 tiles and the list keeps every one, so the
            // list's three filters decide nothing on this block (they are
            // `sim::economy::cliff_mine`'s tests); the count, which no dump prints, is
            // `gather_size`'s reading: the 100..210 band, all counted.
            assert_eq!(s.terrain.cliffs[7].tiles.len(), 189, "cliff 7's tcoords");
            assert_eq!(s.max_gatherers_at(ty, 0, corner), 5, "the reading's count");
            checked += 1;
        }
        assert_eq!(
            checked, 1,
            "run1516b's frame 100 holds the one mine, 0/2007"
        );
    }

    /// **The heights on Southwest Mesa at 894, every vertex** (`docs/MAPGEN.md`
    /// §10, §15 step 7, §18.3, item 3890): [`southwest_mesa_at_894`]'s
    /// heights — `place_cliff`'s template offsets among them — with run1493's
    /// own roster stood on them, against its start dump's grid; the 0x40
    /// cells `assess_wcoord` left, and the cells the goods it moved now
    /// hold (`down` −2 and the slot), against the start dump's cells.
    #[test]
    fn southwest_mesa_s_heights_at_894_are_the_start_dump_s_grid() {
        let (Some(all), Some(root)) = (archive(), crate::testenv::install_root()) else {
            eprintln!("skipped: no kept dumps or no install on this machine");
            return;
        };
        let root = Path::new(&root);
        let install = crate::Install::new(root);
        let loaded = crate::load::load(&install).expect("the install's tables");
        let (mut files, mut vertices, mut parted) = (0, 0, Vec::new());
        for (name, g) in all.iter().filter(|(_, g)| g.style == 10 && g.xs > 0) {
            let Some((grid, z, _, _, c)) = southwest_mesa_at_894(root, g) else {
                continue;
            };
            let Some(cells) = &g.cells else {
                continue;
            };
            let flagged = |cs: &[WCell], f: u16| -> Vec<usize> {
                (0..cs.len()).filter(|&i| cs[i].flags & f != 0).collect()
            };
            for f in [0x40, 0x1000] {
                if flagged(&grid.cells, f) != flagged(cells, f) {
                    parted.push(format!(
                        "{name}: the {f:#x} cells, ours {} theirs {}",
                        flagged(&grid.cells, f).len(),
                        flagged(cells, f).len()
                    ));
                }
            }
            for &(_, (x, y)) in &c.goods {
                let i = (y * grid.xs + x) as usize;
                let (o, t) = (&grid.cells[i], &cells[i]);
                if (o.down, o.down_who, o.flags & 1) != (t.down, t.down_who, t.flags & 1) {
                    parted.push(format!(
                        "{name}: the good moved to ({x}, {y}): (down, down_who, flag 1) ours \
                         {:?} theirs {:?}",
                        (o.down, o.down_who, o.flags & 1),
                        (t.down, t.down_who, t.flags & 1)
                    ));
                }
            }
            let Some(prefix) = crate::testenv::dump(name).and_then(|p| start_prefix(Path::new(&p)))
            else {
                continue;
            };
            let log = crate::gamelog::Log::parse(&prefix);
            let Some(init) = log.initial() else {
                continue;
            };
            if init.heights.is_empty() {
                continue;
            }
            crate::diff::PRE_ROSTER_HEIGHTS.with(|h| *h.borrow_mut() = Some(z.clone()));
            drop(crate::diff::build_sim(
                &loaded,
                &init,
                sim::core::tuning::Tuning::RON,
            ));
            let ours = crate::diff::POST_ROSTER_HEIGHTS
                .with(|h| h.borrow_mut().take())
                .expect("the roster stood on the generated grid");
            assert_eq!(ours.len(), init.heights.len(), "{name}: the grid's size");
            let w = 4 * grid.xs + 1;
            let bad: Vec<usize> = (0..ours.len())
                .filter(|&i| !ours[i].prints_as(init.heights[i]))
                .collect();
            vertices += ours.len();
            if let Some(&i) = bad.first() {
                parted.push(format!(
                    "{name}: {} of {} vertices part, the first ({}, {}) ours {:#x} against {}",
                    bad.len(),
                    ours.len(),
                    i as i32 % w,
                    i as i32 / w,
                    ours[i].0,
                    init.heights[i]
                ));
            }
            eprintln!(
                "{name}: {} 0x40 cells, {} goods moved {:?}",
                flagged(cells, 0x40).len(),
                c.goods.len(),
                c.goods
            );
            files += 1;
        }
        eprintln!(
            "heights: Southwest Mesa start grids at 894 on {files} files, {vertices} vertices"
        );
        assert!(
            parted.is_empty(),
            "{} part:\n{}",
            parted.len(),
            say_partings(&parted)
        );
        assert!(
            files >= MESA_FILES,
            "the heights reached {files} Southwest Mesa files"
        );
    }

    /// The §15 phases this module checks on Great Sahara: the mask (7807),
    /// the zero-draw passes (7835..7854), `place_all` with its tail (7859,
    /// 7861..7870), the resources (7927), the values (7937, 7945) and
    /// `Terrain::init` without heights (734..5012), the rivers
    /// (5012..5118), and the heights (the start dump's grid).
    const GREAT_SAHARA_CHECKED: i64 = 8;

    /// The §15 phases this module checks on Great Lakes: the mask (7807),
    /// the zero-draw passes (7835..7854), `place_all` with its tail (7859,
    /// 7861..7870), the resources (7877..7927), the values (7937,
    /// 7945), `Terrain::init` with its half-land (734..5012, item 3843) and
    /// the rivers (5012..5118, item 3845), and the heights with the
    /// troughs (894 and the start dump's grid, item 3850).
    const GREAT_LAKES_CHECKED: i64 = 8;

    /// The §15 phases this module checks on East Indies: the mask (7807),
    /// the zero-draw passes (7835..7854), `place_all` with its tail
    /// (7859, 7861..7870), the resources (7877..7927), the values
    /// (7937, 7945), `Terrain::init` with its half-land (734..5012,
    /// item 3844), the rivers (5012..5118, item 3846), and the heights
    /// with step 7's tail (894 and the start dump's grid, item 3851).
    const EAST_INDIES_CHECKED: i64 = 8;

    /// One chain read against its own setup take (`docs/MAPGEN.md` §22.2,
    /// §25, item 3944 and on): the style, its file, the mask's listing, and
    /// the floors its walk keeps. Old World (§25) was the first; the walk
    /// and its eight checks are the same for every chain whose mask is a
    /// built one's listing, and a chain is a row here and one
    /// [`chain_tests`] line.
    /// Which `make_continents` port a chain's mask phase runs.
    #[derive(Clone, Copy, PartialEq, Eq)]
    enum MaskPort {
        /// Great Sahara's ([`great_sahara_make_continents`]): Old World's
        /// and Amazon Basin's listings are 0x69bf70's (§25.1, §26.1).
        GreatSahara,
        /// African Watering Hole's own, a lake grown and inverted (§28).
        WateringHole,
        /// Mediterranean's own, a sea grown and inverted and an island in
        /// it (§29).
        Mediterranean,
        /// Australian Outback's own, an island grown from the players'
        /// spots and the middle (§30).
        Outback,
        /// New World's own, islands on a ring and a centre continent
        /// (§31).
        NewWorld,
        /// Colonial Powers' own, two continents grown half a turn apart
        /// and the border's seas merged (§32).
        Colonial,
        /// Sea Power's own, an island a player on a ring (§33).
        SeaPower,
        /// Nile Delta's own, a continent a player on a ring, the edge
        /// canals widened (§34).
        NileDelta,
    }

    struct Chain {
        /// The style's name in prose, and its `floors::MAPGEN` row.
        label: &'static str,
        map: &'static str,
        /// `GAMEINFO`'s `MAP_STYLE`, and the `mapstyles` file.
        style: i64,
        xml: &'static str,
        /// The trace's `make_continents` segment for this style.
        mask: fn(&[SetupDraw]) -> &[SetupDraw],
        /// The port the mask phase runs.
        port: MaskPort,
        /// The files carrying 7805..894, and the traces whose streams the
        /// checks walk: floors.
        files: usize,
        traces: usize,
        /// The §15 phases this module checks on the style: the mask (7807),
        /// the zero-draw passes (7835..7854), `place_all` and its tail
        /// (7859..7870), the resources (7877..7927), the values (7937,
        /// 7945), `Terrain::init` without heights (734..5012), the rivers
        /// (5012..5118) and the heights with the troughs (894 and the start
        /// dump's grid).
        checked: i64,
        /// The records from `setup.cpp` 734 to `Terrain.cpp` 815, and from
        /// `map.cpp` 5012 to 5118: floors.
        terrain_records: usize,
        river_records: usize,
        /// Whether a trough reaches a good, which `move_goody` moves.
        moves_a_good: bool,
        /// Whether the style lays a river: Himalayas' `RIVERLIST` is empty,
        /// and neither side draws in `make_rivers` (item 3946).
        lays_rivers: bool,
        /// The files whose start dump prints the heights: a floor.
        height_files: usize,
        walks: Shared<Option<Vec<ChainWalk>>>,
    }

    /// Old World (style 6, §25): run1527, item 3944 — 21 records 734..815
    /// and 5 records 5012..5118 on 2026-11-06.
    static OLD_WORLD: Chain = Chain {
        label: "Old World",
        map: "OldWorld",
        style: 6,
        xml: "OLDWORLD.xml",
        mask: old_world_part,
        port: MaskPort::GreatSahara,
        files: 1,
        traces: 1,
        checked: 8,
        terrain_records: 21,
        river_records: 5,
        moves_a_good: true,
        lays_rivers: true,
        height_files: 1,
        walks: Shared::new(),
    };

    /// Amazon Basin (style 8, §26): run1528, item 3945 — 22 records
    /// 734..815 and 5 records 5012..5118 on 2026-11-06.
    static AMAZON_BASIN: Chain = Chain {
        label: "Amazon Basin",
        map: "AmazonBasin",
        style: 8,
        xml: "AMAZON.xml",
        mask: amazon_basin_part,
        port: MaskPort::GreatSahara,
        files: 1,
        traces: 1,
        checked: 8,
        terrain_records: 22,
        river_records: 5,
        moves_a_good: true,
        lays_rivers: true,
        height_files: 1,
        walks: Shared::new(),
    };

    /// Himalayas (style 9, §27): run1529, item 3946, and the AI track's
    /// run348, run464 and run465 of the same lobby — 84 records 734..815
    /// and 20 records 5012..5118 (21 and 5 a file) on 2026-11-06, and the
    /// heights on run1529's and run464's start dumps. No river, so no
    /// trough and no good moved.
    static HIMALAYAS: Chain = Chain {
        label: "Himalayas",
        map: "Himalayas",
        style: 9,
        xml: "HIMALAYAS.xml",
        mask: himalayas_part,
        port: MaskPort::GreatSahara,
        files: 4,
        traces: 4,
        checked: 8,
        terrain_records: 84,
        river_records: 20,
        moves_a_good: false,
        lays_rivers: false,
        height_files: 2,
        walks: Shared::new(),
    };

    /// Mediterranean (style 12, §29): run1531, item 3948 — its own
    /// `make_continents` ported (`sim::mapgen::map_mediterranean`); run2113
    /// (the Standard, item 5099) and run2219 (Tiny, item 5107, whose first
    /// seat's walk turns) since.
    static MEDITERRANEAN: Chain = Chain {
        label: "Mediterranean",
        map: "Mediterranean",
        style: 12,
        xml: "MEDITERRANEAN.xml",
        mask: mediterranean_part,
        port: MaskPort::Mediterranean,
        files: 3,
        traces: 3,
        checked: 8,
        terrain_records: 22,
        river_records: 5,
        moves_a_good: false,
        lays_rivers: false,
        height_files: 1,
        walks: Shared::new(),
    };

    /// African Watering Hole (style 11, §28): run1530, item 3947 — 22
    /// records 734..815 (720 among them, on the half-land path) and 5
    /// records 5012..5118 on 2026-11-06.
    static AFRICAN_WATERING_HOLE: Chain = Chain {
        label: "African Watering Hole",
        map: "AfricanWateringHole",
        style: 11,
        xml: "AFRICA.xml",
        mask: watering_hole_part,
        port: MaskPort::WateringHole,
        files: 1,
        traces: 1,
        checked: 8,
        terrain_records: 22,
        river_records: 5,
        moves_a_good: false,
        lays_rivers: false,
        height_files: 1,
        walks: Shared::new(),
    };

    /// Australian Outback (style 13, §30): run1532, item 3949.
    static AUSTRALIAN_OUTBACK: Chain = Chain {
        label: "Australian Outback",
        map: "AustralianOutback",
        style: 13,
        xml: "OUTBACK.xml",
        mask: outback_part,
        port: MaskPort::Outback,
        files: 1,
        traces: 1,
        checked: 8,
        terrain_records: 22,
        river_records: 5,
        moves_a_good: false,
        lays_rivers: false,
        height_files: 1,
        walks: Shared::new(),
    };

    /// New World (style 16, §31): run1533, item 3950.
    static NEW_WORLD: Chain = Chain {
        label: "New World",
        map: "NewWorld",
        style: 16,
        xml: "NEWWORLD.xml",
        mask: new_world_part,
        port: MaskPort::NewWorld,
        files: 1,
        traces: 1,
        checked: 8,
        terrain_records: 22,
        river_records: 5,
        moves_a_good: false,
        lays_rivers: true,
        height_files: 1,
        walks: Shared::new(),
    };

    /// Sea Power (style 20, §33): run1535, item 3952 — its own
    /// `make_continents` ported (`sim::mapgen::map_sea_power`).
    static SEA_POWER: Chain = Chain {
        label: "Sea Power",
        map: "SeaPower",
        style: 20,
        xml: "SEAPOWER.xml",
        mask: sea_power_part,
        port: MaskPort::SeaPower,
        files: 1,
        traces: 1,
        checked: 8,
        terrain_records: 22,
        river_records: 5,
        moves_a_good: false,
        lays_rivers: false,
        height_files: 1,
        walks: Shared::new(),
    };

    /// Nile Delta (style 21, §34): run1536, item 3953.
    static NILE_DELTA: Chain = Chain {
        label: "Nile Delta",
        map: "NileDelta",
        style: 21,
        xml: "NILEDELTA.xml",
        mask: nile_delta_part,
        port: MaskPort::NileDelta,
        files: 1,
        traces: 1,
        checked: 8,
        terrain_records: 22,
        river_records: 5,
        moves_a_good: false,
        lays_rivers: false,
        height_files: 1,
        walks: Shared::new(),
    };

    /// Colonial Powers (style 17, §32): run1534, item 3951.
    static COLONIAL_POWERS: Chain = Chain {
        label: "Colonial Powers",
        map: "ColonialPowers",
        style: 17,
        xml: "COLONIALPOWERS.xml",
        mask: colonial_part,
        port: MaskPort::Colonial,
        files: 1,
        traces: 1,
        checked: 8,
        terrain_records: 22,
        river_records: 5,
        moves_a_good: false,
        lays_rivers: false,
        height_files: 1,
        walks: Shared::new(),
    };

    /// A chain's tileset (`docs/MAPGEN.md` §4, §25): the style file's own
    /// `TILECHANCE`s, or `default.xml`'s six when it carries none (Old
    /// World), make the one `init_map_data` draw — none when the list is
    /// one entry long —, the last before
    /// `base_edge`'s — the word [`tileset_before`] reads off 7805's seed.
    fn chain_tileset(root: &Path, xml: &str, seed_7805: u32) -> String {
        let own = tile_chances(root, xml).expect("the style file");
        let chances = if own.is_empty() {
            tile_chances(root, "default.xml").expect("default.xml's tilesets")
        } else {
            own
        };
        if let [(only, _)] = chances.as_slice() {
            // One entry makes no draw (African Watering Hole's
            // `african_savannah`, §28).
            return only.clone();
        }
        tileset_before(&chances, seed_7805).expect("one tileset drawn")
    }

    /// One checkpoint compared: the file, the line, and ours and theirs as
    /// `(seed, part 2, part 5, part 6, parts 10–13)`.
    type ChainCheck = (
        String,
        i64,
        (u32, u32, u32, u32, [u32; 4]),
        (u32, u32, u32, u32, [u32; 4]),
    );

    /// One chain's file walked from 7805 to `Terrain.cpp` 894 (item
    /// 3944): every checkpoint the file carries, compared as the chain
    /// reaches it, the streams the port drew, and what the late arms did.
    struct ChainWalk {
        name: String,
        tileset: String,
        checks: Vec<ChainCheck>,
        /// Part 4 at 734, ours by `SEA_MAP`, and theirs; then every record
        /// after it whose part 4 is not 734's.
        part4: (u32, u32, Vec<(String, i64)>),
        /// The mask's words, and the trace's `make_continents` segment.
        mask: (Vec<u32>, Vec<SetupDraw>),
        /// The mask's draws, site and word, when the port records them
        /// (Mediterranean's; Great Sahara's draw on a bare stream).
        mask_log: Vec<SetupDraw>,
        /// `place_all` through the last `compute_val`, ours and the trace's.
        make: (Vec<SetupDraw>, Vec<SetupDraw>),
        /// `make_rivers`' draws, ours and the trace's.
        rivers: (Vec<SetupDraw>, Vec<SetupDraw>),
        /// The lines `make_rivers` printed, ours, and the river sources.
        printed: Vec<i64>,
        sources: usize,
        troughs: sim::mapgen::map_troughs::Troughs,
        grid: MapGrid,
        z: Vec<sim::num::single::Single>,
    }

    /// Every file of a chain's style walked, once a process.
    fn chain_walks(c: &'static Chain) -> Option<&'static [ChainWalk]> {
        c.walks
            .get_or_init(|| {
                let all = archive()?;
                let root = crate::testenv::install_root()?;
                let root = Path::new(&root);
                Some(
                    all.iter()
                        .filter(|(_, g)| g.style == c.style && g.xs > 0)
                        .filter_map(|(name, g)| chain_walk(c, root, name, g))
                        .collect(),
                )
            })
            .as_deref()
    }

    /// [`chain_walks`]' one file: the chain in `Map::make`'s and
    /// `Terrain::init`'s order — Great Sahara's mask
    /// ([`great_sahara_make_continents`]; Old World's and Amazon Basin's
    /// `make_continents` listings are 0x69bf70's, §25.1, §26.1), the shared passes under the drawn
    /// tileset, Southwest Mesa's height-free `Terrain::init`, Great Lakes'
    /// river port and the troughs with `move_goody`'s good arm.
    fn chain_walk(c: &Chain, root: &Path, name: &str, g: &StartGrid) -> Option<ChainWalk> {
        let before = g.at("map.cpp", 7805)?;
        let tileset = chain_tileset(root, c.xml, before.2);
        let fert = fertility_of(root, c.xml, &tileset).expect("its fertility");
        let mut checks = Vec::new();
        let mut parts = [0u32; 4];
        let mut check = |grid: &MapGrid, d: &Draws, parts: [u32; 4], f: &str, line: i64| {
            for (ff, l, seed, p) in g
                .checksums
                .iter()
                .filter(|(ff, l, _, _)| ff == f && *l == line)
            {
                let late = f != "map.cpp" || line < 7800;
                let ours = (
                    d.rng.seed,
                    grid.start_part(),
                    grid.cell_part(),
                    grid.tile_part(),
                    if late { parts } else { [0; 4] },
                );
                let theirs = (
                    *seed,
                    p[2],
                    p[5],
                    p[6],
                    if late {
                        [p[10], p[11], p[12], p[13]]
                    } else {
                        [0; 4]
                    },
                );
                checks.push((ff.clone(), *l, ours, theirs));
            }
        };
        // Phase 1: the mask — Great Sahara's four draws, a grown lake, or
        // Mediterranean's sea and island.
        let mut grid = MapGrid::new(g.xs, g.ys);
        let mut d = Draws::new(before.2);
        let mut twin = Rng::new(before.2);
        let lobby_style = || {
            lake_style(
                root,
                c.xml,
                (g.xs, g.ys, g.nations, g.map_size),
                base_edge_before(before.2),
                max_range_349(root),
            )
            .expect("the style's `Map` fields")
        };
        let start = match c.port {
            MaskPort::GreatSahara => Some((
                great_sahara_make_continents(&mut grid, g.nations, &mut d.rng),
                4,
            )),
            MaskPort::Outback => {
                let m = sim::mapgen::map_outback::australian_outback_make_continents(
                    &mut grid,
                    g.nations,
                    lobby_style(),
                    &mut d,
                );
                eprintln!("{name}: the outback {m:?}");
                Some((m.start_dist, 2))
            }
            MaskPort::WateringHole => {
                let m = sim::mapgen::map_watering_hole::african_watering_hole_make_continents(
                    &mut grid,
                    g.nations,
                    lobby_style(),
                    &mut d,
                )
                .expect("a lobby inside its allowance");
                eprintln!("{name}: the watering hole {m:?}");
                Some((m.start_dist, 4))
            }
            MaskPort::Colonial => {
                // No seat of the corpus' lobbies is an unteamed computer
                // under `team_style` 7 (§32.1).
                let m = sim::mapgen::map_colonial::colonial_powers_make_continents(
                    &mut grid,
                    g.nations,
                    0,
                    lobby_style(),
                    &mut d,
                )
                .expect("a lobby inside its allowance");
                eprintln!("{name}: colonial {m:?}");
                None
            }
            MaskPort::Mediterranean => {
                let m = sim::mapgen::map_mediterranean::mediterranean_make_continents(
                    &mut grid,
                    g.nations,
                    lobby_style(),
                    &mut d,
                )
                .expect("a lobby inside its allowance");
                eprintln!("{name}: {m:?}");
                // No file on disk takes either stall (§29.4): a take that
                // does is the first reading of that arm.
                assert_eq!(
                    (m.sea_stalls, m.island_stalls),
                    (0, 0),
                    "{name}: a stall no walk has read"
                );
                // Mediterranean writes no `start_dist` (§29.1).
                None
            }
            MaskPort::NewWorld => {
                let m = sim::mapgen::map_new_world::new_world_make_continents(
                    &mut grid,
                    g.nations,
                    lobby_style(),
                    &mut d,
                )
                .expect("a lobby inside its allowance");
                eprintln!("{name}: the new world {m:?}");
                // New World writes no `start_dist` (§31).
                None
            }
            MaskPort::SeaPower => {
                let m = sim::mapgen::map_sea_power::sea_power_make_continents(
                    &mut grid,
                    g.nations,
                    lobby_style(),
                    &mut d,
                )
                .expect("a lobby inside its allowance");
                eprintln!("{name}: {m:?}");
                // No file on disk takes either stall (§33.4): a take that
                // does is the first reading of that arm.
                assert_eq!(
                    (m.quarter_stalls, m.whole_stalls),
                    (0, 0),
                    "{name}: a stall no walk has read"
                );
                // Sea Power writes no `start_dist` (§33.1).
                None
            }
            MaskPort::NileDelta => {
                let m = sim::mapgen::map_nile_delta::nile_delta_make_continents(
                    &mut grid,
                    g.nations,
                    lobby_style(),
                    &mut d,
                )
                .expect("a lobby inside its allowance");
                eprintln!("{name}: the nile delta {m:?}");
                // Nile Delta writes no `start_dist` (§34).
                None
            }
        };
        if let Some((start_dist, floor)) = start {
            assert_eq!(start_dist, (g.xs / 16).max(floor), "{name}: `start_dist`");
        }
        // New World's centre continent alone draws 102,324 (§31).
        let mut words = Vec::new();
        while twin.seed != d.rng.seed && words.len() < 0x40000 {
            words.push(twin.seed);
            twin.roll();
        }
        let mask_log = d.log.clone();
        check(&grid, &d, parts, "map.cpp", 7807);
        // Phase 2: the zero-draw passes.
        let mut regions = Regions::default();
        regions.clear_all(&mut grid);
        regions.find_all(&mut grid);
        grid.fix_diag_land();
        check(&grid, &d, parts, "map.cpp", 7835);
        grid.make_coastlines();
        check(&grid, &d, parts, "map.cpp", 7843);
        regions.clear_all(&mut grid);
        regions.find_all(&mut grid);
        check(&grid, &d, parts, "map.cpp", 7846);
        let fractal = Fractal::init(g.xs, g.ys, fert.clump_factor, 0, g.seed as u32);
        grid.fill_fertile(&fractal, &fertile_partitions(&fert.baseland));
        check(&grid, &d, parts, "map.cpp", 7854);
        // Phase 3: `place_all` and its tail.
        let inputs = place_all_inputs_of(root, c.xml, &tileset, g.xs, g.ys, c.style as i32)
            .expect("the style's place_all inputs");
        let ts = tileset_groups(root, &tileset).expect("the drawn tileset's groups");
        let mut d = Draws::new(d.rng.seed);
        place_all(&mut grid, &mut d, &inputs);
        check(&grid, &d, parts, "map.cpp", 7859);
        check_player_forest(&mut grid, sim::core::tuning::Tuning::RON.city_center_radius);
        check(&grid, &d, parts, "map.cpp", 7861);
        nubify_forest(&mut grid, &mut d);
        check(&grid, &d, parts, "map.cpp", 7865);
        change_bases(&mut grid, &mut d, &ts);
        check(&grid, &d, parts, "map.cpp", 7870);
        // Phase 4: the resources.
        check(&grid, &d, parts, "map.cpp", 7877);
        check(&grid, &d, parts, "map.cpp", 7880);
        let rows = resource_inputs(root, c.xml, g.xs, g.ys, g.nations).expect("the style's rows");
        place_resources(&mut grid, &mut d, &rows, g.nations);
        check(&grid, &d, parts, "map.cpp", 7927);
        // Phase 5: the values.
        let makes = land_makes(root).expect("rules.xml's LANDS");
        let mut regions = regions_of(&grid);
        adjust_for_blocking(&mut grid, &mut regions, &inputs.templates);
        check(&grid, &d, parts, "map.cpp", 7937);
        compute_all_vals(&mut grid, &mut d, &makes);
        check(&grid, &d, parts, "map.cpp", 7945);
        let make_log = d.log.clone();
        // Phase 6: `Terrain::init` without heights, part 4 at 734. A
        // mask with water opens the half-land gate (African Watering
        // Hole's lake, §28): Great Lakes' path, 734..706 on the 7945 grid,
        // then the heights, `check_and_set_halfland` and the beach before
        // 720 (`great_lakes_at_894`).
        let sea = sea_map(root, c.xml).expect("the style's SEA_MAP");
        let combo = sim::mapgen::halfland::Combo {
            coast_base: ts.coast_base,
            num_tiles: [
                Some(ts.base_tiles),
                Some(ts.coastal_tiles),
                Some(ts.ocean_tiles),
                None,
            ],
        };
        let mut probe = grid.clone();
        let (sea_map, mut coord, wet) = match terrain_init_without_heights(&mut probe, sea) {
            Ok((sea_map, coord, half)) => {
                grid = probe;
                let p = half.parts().expect("empty half-land lists");
                parts = [p[0], p[1], p[2], p[3]];
                (sea_map, coord, None)
            }
            Err(Unported::HalfLand(_)) => {
                let p = HalfLand::default().parts().expect("the lists start empty");
                parts = [p[0], p[1], p[2], p[3]];
                for (f, l, _, _) in before_halfland_records(g) {
                    check(&grid, &d, parts, f, *l);
                }
                let mut coord = coord_flags(&grid);
                let fr = sim::mapgen::map_heights::fractals(grid.xs, grid.ys, g.seed as u32);
                let mut z = sim::mapgen::map_heights::generate_land(&grid, &coord, &fr);
                sim::mapgen::map_heights::build_coastal_data(
                    &grid,
                    &mut coord,
                    &mut z,
                    g.seed as u32,
                );
                let mut depth = 0;
                let lists = sim::mapgen::terrain_init::check_and_set_halfland_heights(
                    &mut grid, &mut coord, &z, combo, &mut depth,
                )
                .unwrap_or_else(|e| panic!("{name}: check_and_set_halfland: {e:?}"));
                let p = lists.parts().expect("the lists' walk");
                parts = [p[0], p[1], p[2], p[3]];
                // 720 is `check_and_set_halfland`'s return.
                check(&grid, &d, parts, "Terrain.cpp", 720);
                sim::mapgen::halfland::create_doobers_flags(&mut grid);
                sim::mapgen::map_heights::create_doobers(&grid, &mut z);
                sim::mapgen::halfland::Pass::new(&mut grid, &mut coord, &z, combo)
                    .with_depth(depth)
                    .convert_beach_to_sandy()
                    .unwrap_or_else(|e| panic!("{name}: the beach: {e:?}"));
                (
                    sea_map_after_make(WORLD_SEA_MAP_BEFORE, sea),
                    coord,
                    Some((z, depth)),
                )
            }
            Err(u) => panic!("{name}: an unported arm: {u:?}"),
        };
        let part4 = match (g.at("map.cpp", 7945), g.at("setup.cpp", 734)) {
            (Some(b), Some(a)) => {
                let ours = adler_rewrite(
                    b.3[4],
                    PART4_LEN,
                    PART4_SEA_MAP_AT,
                    &WORLD_SEA_MAP_BEFORE.to_le_bytes(),
                    &sea_map.to_le_bytes(),
                );
                let off: Vec<(String, i64)> = g
                    .checksums
                    .iter()
                    .skip_while(|(f, l, _, _)| !(f == "setup.cpp" && *l == 734))
                    .take_while(|(f, l, _, _)| !(f == "Terrain.cpp" && *l == 894))
                    .chain(
                        g.checksums
                            .iter()
                            .filter(|(f, l, _, _)| f == "Terrain.cpp" && *l == 894),
                    )
                    .filter(|r| r.3[4] != a.3[4])
                    .map(|r| (r.0.clone(), r.1))
                    .collect();
                (ours, a.3[4], off)
            }
            _ => (0, 0, Vec::new()),
        };
        let halfland_done = before_halfland_records(g).len();
        for (f, l, _, _) in
            terrain_init_records(g)
                .iter()
                .skip(if wet.is_some() { halfland_done } else { 0 })
        {
            let at_720 = wet.is_some() && f == "Terrain.cpp" && *l == 720;
            if !(f == "map.cpp" && *l == 5012) && !at_720 {
                check(&grid, &d, parts, f, *l);
            }
        }
        // Phase 7: the rivers.
        let rivers = river_list(root, c.xml).expect("a RIVERLIST");
        let phase = Phase {
            thresh: river_thresh(root, c.xml).expect("RIVER_THRESHOLD"),
            city_radius: sim::core::tuning::Tuning::RON.city_center_radius,
            rivers: &rivers,
            standard: standard_map_size(root).expect("the Standard map size"),
            seed: g.seed as u32,
            nations: g.nations,
        };
        let mut regions = regions_of(&grid);
        let from = d.log.len();
        let mut printed = Vec::new();
        let mut at_lines = Vec::new();
        let beds = make_rivers(&mut grid, &mut regions, &phase, &mut d, |l, gr, dd| {
            printed.push(l);
            at_lines.push((l, gr.clone(), dd.rng.seed));
        });
        for (l, gr, seed) in &at_lines {
            let dd = Draws::new(*seed);
            check(gr, &dd, parts, "map.cpp", *l);
        }
        let river_log = d.log[from..].to_vec();
        // Phase 8: the heights, the troughs, `adjust_for_mountains` and
        // `Cliffs::init` (no `CLIFFS` group: inert).
        let install = crate::Install::new(root);
        let meshes = crate::mountains::meshes(&install);
        let (mut z, depth) = match wet {
            Some(zd) => zd,
            None => {
                let f = sim::mapgen::map_heights::fractals(grid.xs, grid.ys, g.seed as u32);
                let mut z = sim::mapgen::map_heights::generate_land(&grid, &coord, &f);
                sim::mapgen::map_heights::build_coastal_data(
                    &grid,
                    &mut coord,
                    &mut z,
                    g.seed as u32,
                );
                sim::mapgen::map_heights::create_doobers(&grid, &mut z);
                (z, 0)
            }
        };
        let troughs = sim::mapgen::map_troughs::calculate_all(
            &mut grid,
            &mut coord,
            &mut z,
            ts.riverbase,
            combo,
            depth,
            Some(&rows.goods),
        )
        .unwrap_or_else(|e| panic!("{name}: the troughs: {e:?}"));
        sim::mapgen::map_heights::adjust_for_mountains(&grid, &mut z, &inputs.templates, &meshes);
        let cliffs = sim::mapgen::cliffs::init(
            &mut grid,
            &mut coord,
            &mut z,
            &inputs.cliffs,
            &rows.goods,
            combo,
        )
        .unwrap_or_else(|e| panic!("{name}: Cliffs::init: {e:?}"));
        eprintln!(
            "{name}: Cliffs::init moved oil {:?}, goods {:?}",
            cliffs.moved, cliffs.goods
        );
        assert!(grid.cliffs.is_empty(), "{name}: {} lays no cliff", c.label);
        check(&grid, &d, parts, "Terrain.cpp", 894);
        // The traces' streams.
        let trace = name
            .strip_prefix("gamelog-")
            .and_then(|r| r.split('-').next())
            .map(|r| format!("rontrace-{r}.log"));
        let path = trace.as_deref().and_then(crate::testenv::dump);
        let (mut theirs_mask, mut theirs_make, mut theirs_rivers) =
            (Vec::new(), Vec::new(), Vec::new());
        if let Some(path) = path {
            let setup = setup_draws(Path::new(&path))
                .expect("a readable trace")
                .expect("a trace");
            theirs_mask = (c.mask)(&setup).to_vec();
            theirs_make = make_draws(Path::new(&path))
                .expect("a readable trace")
                .unwrap_or_default();
            if let Some(last) = setup.iter().rposition(|x| COMPUTE_VAL.contains(&x.0)) {
                theirs_rivers = setup[last + 1..]
                    .iter()
                    .take_while(|x| {
                        x.0 == sim::mapgen::map_rivers::site::SPREAD
                            || x.0 == sim::mapgen::map_rivers::site::PRICE
                    })
                    .copied()
                    .collect();
            }
        }
        Some(ChainWalk {
            name: name.to_string(),
            tileset,
            checks,
            part4,
            mask: (words, theirs_mask),
            mask_log,
            make: (make_log, theirs_make),
            rivers: (river_log, theirs_rivers),
            printed,
            sources: beds.len(),
            troughs,
            grid,
            z,
        })
    }

    /// The checks of `walk` on the lines `lines` keeps, and the partings
    /// among them; asserts each file carries at least one.
    fn chain_phase(c: &'static Chain, lines: impl Fn(&str, i64) -> bool, what: &str) -> usize {
        let Some(walks) = chain_walks(c) else {
            eprintln!("skipped: no kept dumps or no install on this machine");
            return 0;
        };
        let (mut files, mut records, mut parted) = (0, 0, Vec::new());
        for w in walks {
            let mine: Vec<&ChainCheck> = w.checks.iter().filter(|c| lines(&c.0, c.1)).collect();
            for (f, l, ours, theirs) in &mine {
                eprintln!(
                    "{} on {}: {f} {l} ours {ours:?} theirs {theirs:?}",
                    w.name, w.tileset
                );
                if ours != theirs {
                    parted.push(format!(
                        "{} at {f} {l}: (seed, parts 2, 5, 6, 10–13) ours {ours:?} against \
                         theirs {theirs:?}",
                        w.name
                    ));
                }
            }
            assert!(!mine.is_empty(), "{}: no {what} record", w.name);
            records += mine.len();
            files += 1;
        }
        eprintln!("{} {what}: {files} files, {records} records", c.label);
        assert!(
            parted.is_empty(),
            "{} part:\n{}",
            parted.len(),
            say_partings(&parted)
        );
        assert!(files >= c.files, "{what} reached {files} {} files", c.label);
        records
    }

    /// A port's stream against a trace's, the first parting named.
    fn stream_parts(
        name: &str,
        what: &str,
        ours: &[SetupDraw],
        theirs: &[SetupDraw],
    ) -> Option<String> {
        let at = first_parting(ours, theirs)?;
        let say = |v: &[SetupDraw]| {
            v.get(at.saturating_sub(2)..(at + 3).min(v.len()))
                .map(|w| format!("{w:x?}"))
        };
        Some(format!(
            "{name}: {what} draw {at} of ours {} / theirs {}: ours {:?}, theirs {:?}",
            ours.len(),
            theirs.len(),
            say(ours),
            say(theirs)
        ))
    }

    /// **A chain's mask at 7807, draw for draw** (`docs/MAPGEN.md` §5,
    /// §25, §26, items 3944, 3945): the style's `make_continents` is Great
    /// Sahara's listing at another address, so from 7805's seed the port
    /// lands on 7807's seed and parts 2 and 5, and its four words are the
    /// trace's `make_continents` segment ([`Chain::mask`]), every site
    /// inside the style's listing.
    fn chain_s_mask_is_the_traced_7807_and_stream(c: &'static Chain) {
        let Some(walks) = chain_walks(c) else {
            eprintln!("skipped: no kept dumps or no install on this machine");
            return;
        };
        chain_phase(c, |f, l| f == "map.cpp" && l == 7807, "7807");
        let mut walked = 0;
        for w in walks {
            let (ours, theirs) = &w.mask;
            if theirs.is_empty() {
                continue;
            }
            walked += 1;
            let words: Vec<u32> = theirs.iter().map(|x| x.1).collect();
            if theirs.len() <= 64 {
                eprintln!("{}: mask draws {theirs:x?}", w.name);
            } else {
                eprintln!("{}: {} mask draws", w.name, theirs.len());
            }
            if !w.mask_log.is_empty() {
                let parted = stream_parts(&w.name, "the mask", &w.mask_log, theirs);
                assert!(parted.is_none(), "{}", parted.unwrap_or_default());
            }
            assert_eq!(&words, ours, "{}: the mask's words", w.name);
        }
        assert!(walked >= c.traces, "the mask walked {walked} traces");
        let pinned = MAPGEN
            .styles
            .iter()
            .find(|s| s.map == c.map)
            .expect("the chain's MAPGEN row");
        assert_eq!(
            pinned.ported, c.checked,
            "a chain phase was ported or lost: re-pin `floors::MAPGEN` and the handoff's \
             `Mapgen:` line"
        );
    }

    /// **A chain's zero-draw passes, 7835 to 7854** (`docs/MAPGEN.md`
    /// §6, §25): the shared passes on the all-land mask, `fill_fertile`
    /// under the tileset the style drew ([`chain_tileset`]).
    fn chain_s_zero_draw_passes_are_7835_to_7854(c: &'static Chain) {
        chain_phase(
            c,
            |f, l| f == "map.cpp" && (7835..=7854).contains(&l),
            "7835..7854",
        );
    }

    /// **A chain's `place_all` and its tail, 7859 to 7870**
    /// (`docs/MAPGEN.md` §7, §25): the first chain whose groups carry
    /// `grouping="1"` and chances under 100.
    fn chain_s_place_all_and_tail_are_7859_to_7870(c: &'static Chain) {
        chain_phase(
            c,
            |f, l| f == "map.cpp" && (7859..=7870).contains(&l),
            "7859..7870",
        );
    }

    /// **A chain's resources, 7877 to 7927** (`docs/MAPGEN.md` §8, §25):
    /// the first chain with a `GOODIES` section of its own.
    fn chain_s_resources_are_7877_to_7927(c: &'static Chain) {
        chain_phase(
            c,
            |f, l| f == "map.cpp" && (7877..=7927).contains(&l),
            "7877..7927",
        );
    }

    /// **A chain's values, 7937 and 7945, and `Map::make`'s stream**
    /// (`docs/MAPGEN.md` §9, §25): seed and parts at both, and every draw
    /// from `place_all`'s first through the last `compute_val`, site and
    /// word, against the trace's [`make_draws`].
    fn chain_s_values_and_make_stream_are_the_trace_s(c: &'static Chain) {
        let Some(walks) = chain_walks(c) else {
            eprintln!("skipped: no kept dumps or no install on this machine");
            return;
        };
        chain_phase(
            c,
            |f, l| f == "map.cpp" && (l == 7937 || l == 7945),
            "7937, 7945",
        );
        let (mut walked, mut parted) = (0, Vec::new());
        for w in walks.iter().filter(|w| !w.make.1.is_empty()) {
            walked += 1;
            eprintln!(
                "{}: {} draws place_all through the values",
                w.name,
                w.make.1.len()
            );
            parted.extend(stream_parts(&w.name, "make", &w.make.0, &w.make.1));
        }
        assert!(parted.is_empty(), "{}", say_partings(&parted));
        assert!(walked >= c.traces, "the make stream walked {walked} traces");
    }

    /// **`Terrain::init` without heights on a chain, 734 to 5012**
    /// (`docs/MAPGEN.md` §10, §25): Southwest Mesa's all-land case — part 4
    /// at 734 by `OLDWORLD.xml`'s `SEA_MAP`, held to 894, and seed and parts
    /// 2, 5, 6 and 10–13 at every record to 5012.
    fn chain_s_terrain_init_without_heights_is_734_to_5012(c: &'static Chain) {
        let Some(walks) = chain_walks(c) else {
            eprintln!("skipped: no kept dumps or no install on this machine");
            return;
        };
        let n = chain_phase(
            c,
            |f, l| f == "setup.cpp" && (l == 734 || l == 745) || f == "Terrain.cpp" && l < 894,
            "734..5012",
        );
        assert!(n >= c.terrain_records, "734..5012 reached {n} records");
        for w in walks {
            let (ours, theirs, off) = &w.part4;
            eprintln!(
                "{}: part 4 at 734 ours {ours:#x} theirs {theirs:#x}",
                w.name
            );
            assert_eq!(ours, theirs, "{}: part 4 at 734", w.name);
            assert!(off.is_empty(), "{}: part 4 moved at {off:?}", w.name);
        }
    }

    /// **Rivers on a chain, 5012 to 5118** (`docs/MAPGEN.md` §10, §25):
    /// Great Lakes' river port on an all-land grid, its first rivers that
    /// end on the map's border — the lines `make_rivers` prints are the
    /// file's, seed and parts at each, and its draws whole against the
    /// trace's (`SPREAD` then every `astar_river` `PRICE`).
    fn chain_s_rivers_are_5012_to_5118(c: &'static Chain) {
        let Some(walks) = chain_walks(c) else {
            eprintln!("skipped: no kept dumps or no install on this machine");
            return;
        };
        let n = chain_phase(
            c,
            |f, l| f == "map.cpp" && (5012..=5118).contains(&l),
            "5012..5118",
        );
        assert!(n >= c.river_records, "5012..5118 reached {n} records");
        let (mut walked, mut parted) = (0, Vec::new());
        for w in walks {
            let lines: Vec<i64> = w
                .checks
                .iter()
                .filter(|c| c.0 == "map.cpp" && (5012..=5118).contains(&c.1))
                .map(|c| c.1)
                .collect();
            assert_eq!(
                lines, w.printed,
                "{}: the records make_rivers prints",
                w.name
            );
            eprintln!(
                "{}: {} sources, {} river draws, {} theirs",
                w.name,
                w.sources,
                w.rivers.0.len(),
                w.rivers.1.len()
            );
            if !w.rivers.1.is_empty() {
                walked += 1;
                parted.extend(stream_parts(&w.name, "river", &w.rivers.0, &w.rivers.1));
            }
        }
        assert!(parted.is_empty(), "{}", say_partings(&parted));
        if !c.lays_rivers {
            for w in walks {
                assert!(
                    w.rivers.0.is_empty() && w.rivers.1.is_empty(),
                    "{}: river draws, ours {} theirs {}",
                    w.name,
                    w.rivers.0.len(),
                    w.rivers.1.len()
                );
            }
            return;
        }
        assert!(
            walked >= c.traces,
            "the river stream walked {walked} traces"
        );
    }

    /// **The troughs on a chain at 894, and every vertex**
    /// (`docs/MAPGEN.md` §10, §17, §25): seed and parts 2, 5, 6 and 10–13
    /// at `Terrain.cpp` 894, and the heights with the roster stood on them
    /// against the start dump's grid, its 0x1000 cells and the moved
    /// good's cell. The troughs reach a good here first, and
    /// `move_goody`'s good arm moves it.
    fn chain_s_troughs_are_894_and_the_start_dump_s_grid(c: &'static Chain) {
        // **The lobbies whose troughs move a good against their chain's
        // `moves_a_good`** (item 5099): the Standard New World (run2114,
        // 78 a side) moves one where the Small map's lobbies do not; its
        // old cell is held to the start dump below like any other.
        const MOVES_A_GOOD_OFF_THE_SMALL_MAP: &[&str] =
            &["gamelog-run2114-bysize-style16-standard-start.txt"];
        let Some(walks) = chain_walks(c) else {
            eprintln!("skipped: no kept dumps or no install on this machine");
            return;
        };
        let root = crate::testenv::install_root().expect("an install");
        let install = crate::Install::new(Path::new(&root));
        let loaded = crate::load::load(&install).expect("the install's tables");
        chain_phase(c, |f, l| f == "Terrain.cpp" && l == 894, "894");
        let all = archive().expect("the archive");
        let (mut files, mut parted) = (0, Vec::new());
        for w in walks {
            let t = &w.troughs;
            eprintln!(
                "{}: sections {:?}, {} cells newly 0x1000, oil moved {:?}, goods moved {:?}",
                w.name, t.sections, t.river_cells, t.moved, t.moved_goods
            );
            assert_eq!(
                !t.moved_goods.is_empty(),
                c.moves_a_good != MOVES_A_GOOD_OFF_THE_SMALL_MAP.contains(&w.name.as_str()),
                "{}: a good moved off a trough",
                w.name
            );
            let Some((_, g)) = all.iter().find(|(n, _)| *n == w.name) else {
                continue;
            };
            let Some(cells) = &g.cells else {
                continue;
            };
            let flagged = |cs: &[WCell], f: u16| -> Vec<usize> {
                (0..cs.len()).filter(|&i| cs[i].flags & f != 0).collect()
            };
            if flagged(&w.grid.cells, 0x1000) != flagged(cells, 0x1000) {
                parted.push(format!(
                    "{}: the 0x1000 cells, ours {} theirs {}",
                    w.name,
                    flagged(&w.grid.cells, 0x1000).len(),
                    flagged(cells, 0x1000).len()
                ));
            }
            // The good's old cell against the start dump; its new one is
            // part 5 at 894's (`down`/`down_who` are packed there), since a
            // setup writer between 894 and 1240 stands something on it:
            // run1527's (43, 18) reads `down` 3, `down_who` 8 in the dump.
            for &(from, to) in &t.moved_goods {
                let (x, y) = to;
                let i = (y * w.grid.xs + x) as usize;
                eprintln!(
                    "{}: the good's new cell ({x}, {y}) (down, down_who) ours {:?}, the start \
                     dump's {:?}",
                    w.name,
                    (w.grid.cells[i].down, w.grid.cells[i].down_who),
                    (cells[i].down, cells[i].down_who)
                );
                let (cx, cy) = from;
                let i = (cy * w.grid.xs + cx) as usize;
                let (o, th) = (&w.grid.cells[i], &cells[i]);
                if (o.down, o.down_who, o.flags & 1) != (th.down, th.down_who, th.flags & 1) {
                    parted.push(format!(
                        "{}: the good's old cell ({cx}, {cy}): (down, down_who, flag 1) ours {:?} \
                         theirs {:?}",
                        w.name,
                        (o.down, o.down_who, o.flags & 1),
                        (th.down, th.down_who, th.flags & 1)
                    ));
                }
            }
            let Some(prefix) =
                crate::testenv::dump(&w.name).and_then(|p| start_prefix(Path::new(&p)))
            else {
                continue;
            };
            let log = crate::gamelog::Log::parse(&prefix);
            let Some(init) = log.initial() else {
                continue;
            };
            if init.heights.is_empty() {
                continue;
            }
            crate::diff::PRE_ROSTER_HEIGHTS.with(|h| *h.borrow_mut() = Some(w.z.clone()));
            drop(crate::diff::build_sim(
                &loaded,
                &init,
                sim::core::tuning::Tuning::RON,
            ));
            let ours = crate::diff::POST_ROSTER_HEIGHTS
                .with(|h| h.borrow_mut().take())
                .expect("the roster stood on the generated grid");
            assert_eq!(
                ours.len(),
                init.heights.len(),
                "{}: the grid's size",
                w.name
            );
            let wd = 4 * w.grid.xs + 1;
            let bad: Vec<usize> = (0..ours.len())
                .filter(|&i| !ours[i].prints_as(init.heights[i]))
                .collect();
            if let Some(&i) = bad.first() {
                parted.push(format!(
                    "{}: {} of {} vertices part, the first ({}, {}) ours {:#x} against {}",
                    w.name,
                    bad.len(),
                    ours.len(),
                    i as i32 % wd,
                    i as i32 / wd,
                    ours[i].0,
                    init.heights[i]
                ));
            }
            eprintln!("{}: {} vertices", w.name, ours.len());
            files += 1;
        }
        assert!(
            parted.is_empty(),
            "{} part:\n{}",
            parted.len(),
            say_partings(&parted)
        );
        assert!(
            files >= c.height_files,
            "the heights reached {files} {} files",
            c.label
        );
    }

    /// A chain's eight checks as `#[test]`s, one per §15 phase, named
    /// `<prefix>_s_<check>` so a lane's filter is the style's name.
    macro_rules! chain_tests {
        ($chain:ident, $($test:ident: $check:ident),* $(,)?) => {
            $(
                #[test]
                fn $test() {
                    $check(&$chain)
                }
            )*
        };
    }

    chain_tests!(
        OLD_WORLD,
        old_world_s_mask_is_the_traced_7807_and_stream: chain_s_mask_is_the_traced_7807_and_stream,
        old_world_s_zero_draw_passes_are_7835_to_7854: chain_s_zero_draw_passes_are_7835_to_7854,
        old_world_s_place_all_and_tail_are_7859_to_7870: chain_s_place_all_and_tail_are_7859_to_7870,
        old_world_s_resources_are_7877_to_7927: chain_s_resources_are_7877_to_7927,
        old_world_s_values_and_make_stream_are_the_trace_s: chain_s_values_and_make_stream_are_the_trace_s,
        old_world_s_terrain_init_without_heights_is_734_to_5012: chain_s_terrain_init_without_heights_is_734_to_5012,
        old_world_s_rivers_are_5012_to_5118: chain_s_rivers_are_5012_to_5118,
        old_world_s_troughs_are_894_and_the_start_dump_s_grid: chain_s_troughs_are_894_and_the_start_dump_s_grid,
    );

    chain_tests!(
        AFRICAN_WATERING_HOLE,
        african_watering_hole_s_mask_is_the_traced_7807_and_stream: chain_s_mask_is_the_traced_7807_and_stream,
        african_watering_hole_s_zero_draw_passes_are_7835_to_7854: chain_s_zero_draw_passes_are_7835_to_7854,
        african_watering_hole_s_place_all_and_tail_are_7859_to_7870: chain_s_place_all_and_tail_are_7859_to_7870,
        african_watering_hole_s_resources_are_7877_to_7927: chain_s_resources_are_7877_to_7927,
        african_watering_hole_s_values_and_make_stream_are_the_trace_s: chain_s_values_and_make_stream_are_the_trace_s,
        african_watering_hole_s_terrain_init_without_heights_is_734_to_5012: chain_s_terrain_init_without_heights_is_734_to_5012,
        african_watering_hole_s_rivers_are_5012_to_5118: chain_s_rivers_are_5012_to_5118,
        african_watering_hole_s_troughs_are_894_and_the_start_dump_s_grid: chain_s_troughs_are_894_and_the_start_dump_s_grid,
    );

    chain_tests!(
        AMAZON_BASIN,
        amazon_basin_s_mask_is_the_traced_7807_and_stream: chain_s_mask_is_the_traced_7807_and_stream,
        amazon_basin_s_zero_draw_passes_are_7835_to_7854: chain_s_zero_draw_passes_are_7835_to_7854,
        amazon_basin_s_place_all_and_tail_are_7859_to_7870: chain_s_place_all_and_tail_are_7859_to_7870,
        amazon_basin_s_resources_are_7877_to_7927: chain_s_resources_are_7877_to_7927,
        amazon_basin_s_values_and_make_stream_are_the_trace_s: chain_s_values_and_make_stream_are_the_trace_s,
        amazon_basin_s_terrain_init_without_heights_is_734_to_5012: chain_s_terrain_init_without_heights_is_734_to_5012,
        amazon_basin_s_rivers_are_5012_to_5118: chain_s_rivers_are_5012_to_5118,
        amazon_basin_s_troughs_are_894_and_the_start_dump_s_grid: chain_s_troughs_are_894_and_the_start_dump_s_grid,
    );

    chain_tests!(
        AUSTRALIAN_OUTBACK,
        australian_outback_s_mask_is_the_traced_7807_and_stream: chain_s_mask_is_the_traced_7807_and_stream,
        australian_outback_s_zero_draw_passes_are_7835_to_7854: chain_s_zero_draw_passes_are_7835_to_7854,
        australian_outback_s_place_all_and_tail_are_7859_to_7870: chain_s_place_all_and_tail_are_7859_to_7870,
        australian_outback_s_resources_are_7877_to_7927: chain_s_resources_are_7877_to_7927,
        australian_outback_s_values_and_make_stream_are_the_trace_s: chain_s_values_and_make_stream_are_the_trace_s,
        australian_outback_s_terrain_init_without_heights_is_734_to_5012: chain_s_terrain_init_without_heights_is_734_to_5012,
        australian_outback_s_rivers_are_5012_to_5118: chain_s_rivers_are_5012_to_5118,
        australian_outback_s_troughs_are_894_and_the_start_dump_s_grid: chain_s_troughs_are_894_and_the_start_dump_s_grid,
    );

    chain_tests!(
        HIMALAYAS,
        himalayas_s_mask_is_the_traced_7807_and_stream: chain_s_mask_is_the_traced_7807_and_stream,
        himalayas_s_zero_draw_passes_are_7835_to_7854: chain_s_zero_draw_passes_are_7835_to_7854,
        himalayas_s_place_all_and_tail_are_7859_to_7870: chain_s_place_all_and_tail_are_7859_to_7870,
        himalayas_s_resources_are_7877_to_7927: chain_s_resources_are_7877_to_7927,
        himalayas_s_values_and_make_stream_are_the_trace_s: chain_s_values_and_make_stream_are_the_trace_s,
        himalayas_s_terrain_init_without_heights_is_734_to_5012: chain_s_terrain_init_without_heights_is_734_to_5012,
        himalayas_s_rivers_are_5012_to_5118: chain_s_rivers_are_5012_to_5118,
        himalayas_s_troughs_are_894_and_the_start_dump_s_grid: chain_s_troughs_are_894_and_the_start_dump_s_grid,
    );

    chain_tests!(
        MEDITERRANEAN,
        mediterranean_s_mask_is_the_traced_7807_and_stream: chain_s_mask_is_the_traced_7807_and_stream,
        mediterranean_s_zero_draw_passes_are_7835_to_7854: chain_s_zero_draw_passes_are_7835_to_7854,
        mediterranean_s_place_all_and_tail_are_7859_to_7870: chain_s_place_all_and_tail_are_7859_to_7870,
        mediterranean_s_resources_are_7877_to_7927: chain_s_resources_are_7877_to_7927,
        mediterranean_s_values_and_make_stream_are_the_trace_s: chain_s_values_and_make_stream_are_the_trace_s,
        mediterranean_s_terrain_init_without_heights_is_734_to_5012: chain_s_terrain_init_without_heights_is_734_to_5012,
        mediterranean_s_rivers_are_5012_to_5118: chain_s_rivers_are_5012_to_5118,
        mediterranean_s_troughs_are_894_and_the_start_dump_s_grid: chain_s_troughs_are_894_and_the_start_dump_s_grid,
    );

    chain_tests!(
        NEW_WORLD,
        new_world_s_mask_is_the_traced_7807_and_stream: chain_s_mask_is_the_traced_7807_and_stream,
        new_world_s_zero_draw_passes_are_7835_to_7854: chain_s_zero_draw_passes_are_7835_to_7854,
        new_world_s_place_all_and_tail_are_7859_to_7870: chain_s_place_all_and_tail_are_7859_to_7870,
        new_world_s_resources_are_7877_to_7927: chain_s_resources_are_7877_to_7927,
        new_world_s_values_and_make_stream_are_the_trace_s: chain_s_values_and_make_stream_are_the_trace_s,
        new_world_s_terrain_init_without_heights_is_734_to_5012: chain_s_terrain_init_without_heights_is_734_to_5012,
        new_world_s_rivers_are_5012_to_5118: chain_s_rivers_are_5012_to_5118,
        new_world_s_troughs_are_894_and_the_start_dump_s_grid: chain_s_troughs_are_894_and_the_start_dump_s_grid,
    );

    chain_tests!(
        SEA_POWER,
        sea_power_s_mask_is_the_traced_7807_and_stream: chain_s_mask_is_the_traced_7807_and_stream,
        sea_power_s_zero_draw_passes_are_7835_to_7854: chain_s_zero_draw_passes_are_7835_to_7854,
        sea_power_s_place_all_and_tail_are_7859_to_7870: chain_s_place_all_and_tail_are_7859_to_7870,
        sea_power_s_resources_are_7877_to_7927: chain_s_resources_are_7877_to_7927,
        sea_power_s_values_and_make_stream_are_the_trace_s: chain_s_values_and_make_stream_are_the_trace_s,
        sea_power_s_terrain_init_without_heights_is_734_to_5012: chain_s_terrain_init_without_heights_is_734_to_5012,
        sea_power_s_rivers_are_5012_to_5118: chain_s_rivers_are_5012_to_5118,
        sea_power_s_troughs_are_894_and_the_start_dump_s_grid: chain_s_troughs_are_894_and_the_start_dump_s_grid,
    );

    chain_tests!(
        NILE_DELTA,
        nile_delta_s_mask_is_the_traced_7807_and_stream: chain_s_mask_is_the_traced_7807_and_stream,
        nile_delta_s_zero_draw_passes_are_7835_to_7854: chain_s_zero_draw_passes_are_7835_to_7854,
        nile_delta_s_place_all_and_tail_are_7859_to_7870: chain_s_place_all_and_tail_are_7859_to_7870,
        nile_delta_s_resources_are_7877_to_7927: chain_s_resources_are_7877_to_7927,
        nile_delta_s_values_and_make_stream_are_the_trace_s: chain_s_values_and_make_stream_are_the_trace_s,
        nile_delta_s_terrain_init_without_heights_is_734_to_5012: chain_s_terrain_init_without_heights_is_734_to_5012,
        nile_delta_s_rivers_are_5012_to_5118: chain_s_rivers_are_5012_to_5118,
        nile_delta_s_troughs_are_894_and_the_start_dump_s_grid: chain_s_troughs_are_894_and_the_start_dump_s_grid,
    );

    chain_tests!(
        COLONIAL_POWERS,
        colonial_powers_s_mask_is_the_traced_7807_and_stream: chain_s_mask_is_the_traced_7807_and_stream,
        colonial_powers_s_zero_draw_passes_are_7835_to_7854: chain_s_zero_draw_passes_are_7835_to_7854,
        colonial_powers_s_place_all_and_tail_are_7859_to_7870: chain_s_place_all_and_tail_are_7859_to_7870,
        colonial_powers_s_resources_are_7877_to_7927: chain_s_resources_are_7877_to_7927,
        colonial_powers_s_values_and_make_stream_are_the_trace_s: chain_s_values_and_make_stream_are_the_trace_s,
        colonial_powers_s_terrain_init_without_heights_is_734_to_5012: chain_s_terrain_init_without_heights_is_734_to_5012,
        colonial_powers_s_rivers_are_5012_to_5118: chain_s_rivers_are_5012_to_5118,
        colonial_powers_s_troughs_are_894_and_the_start_dump_s_grid: chain_s_troughs_are_894_and_the_start_dump_s_grid,
    );
}
