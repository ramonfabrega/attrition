//! What the client draws, in world space: the free runner's game
//! (`rondata::free`), the heightfield it reports, and each drawn figure's
//! decoded mesh at its draw-list anchor and facing (`docs/RENDERER.md`
//! §3.6). Nothing here touches the GPU; `gpu` takes the triangles.

use render::bh3;
use render::draw::{Drawn, MODELS_AT_THE_POINT, Placed, PlacedBuilding, Pose, SpriteAt, sprite_at};
use render::figure::{apply, guy_placement, placement, posed, rest_pose};
use render::terrain::{Heightfield, TerrainMesh};
use rondata::artdata::{
    BuildLook, ConstructionArt, ScaffoldArt, build_art, construction_art, resolve_art,
    scaffold_art, unit_art,
};
use rondata::free::{FreeRunner, placed, placed_buildings};
use rondata::{Install, TribeDef};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// The pair the client opens by default: the Aztecs at a held Modern age,
/// Great Lakes (`rondata::diff::aztec_modern_pair`; RENDERER §5.4's M is
/// counted on it).
pub const START_DUMP: &str = "gamelog-run1428-greatlakes-aztec-modern-start.txt";
pub const LONG_DUMP: &str = "gamelog-run1429-greatlakes-aztec-modern-trace.txt";
pub const LONG_TRACE: &str = "rontrace-run1429.log";

/// **Which game the client stands up** at frame zero.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Game {
    /// The pair's: the long capture's start, its sibling's blocks and its
    /// pasture's trace (`FreeRunner::from_captures`).
    Pair,
    /// The minted script's lobby built off its dump's `GAMEINFO` block
    /// (`FreeRunner::from_lobby`, item 4145): the tests' door to run53's
    /// start. The binary's `--lobby` builds the same lobby from the install
    /// alone, `Page` of [`rondata::lobby::Choices::harness`] (item 4780).
    #[cfg(test)]
    Lobby,
    /// The lobby page's choices (`crate::lobby`, item 4184), built as the
    /// minted script's are (`FreeRunner::from_choices`).
    Page(Box<rondata::lobby::Choices>),
}

/// Where the captures sit: `$RON_GAMELOG_DIR`, else the bottle's `Logs\`,
/// as the test environment finds them.
pub fn gamelog_dir() -> PathBuf {
    std::env::var_os("RON_GAMELOG_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            let home = std::env::var_os("HOME").unwrap_or_default();
            Path::new(&home).join("ron-data/AppData/Roaming/Microsoft Games/Rise of Nations/Logs")
        })
}

/// **`guy_scale`** (`?guy_scale@@3MA`, `0x00c06244` by the linker map),
/// read off run1441's packet at logger frame 3294: 4.8. `GuyOut::draw`
/// multiplies a figure's piece scale (`RData +0x88`, the `<UNIT>`'s
/// `scale=`) by it unless `RData +0x92` has bit 2, which only a building's
/// piece carries; run1559b's packet reads both for the drawn pieces
/// (`docs/RENDERER.md` §3.6, item 4065).
pub const GUY_SCALE: f32 = 4.8;

/// A model at rest: its vertices in model space and its triangles, and
/// the decoded model and animations a figure is posed from.
pub struct Mesh {
    pub rest: Vec<[f32; 3]>,
    pub faces: Vec<[u16; 3]>,
    /// The `<UNIT>`'s `scale=` times [`GUY_SCALE`]; 1 for a building;
    /// [`SCAFFOLD_SCALE`] for a scaffold piece.
    pub scale: f32,
    pub model: bh3::Model,
    /// Each `UnitAnim` slot's decoded `.BHa`, where the entry names one
    /// that resolves and decodes; empty for a building.
    pub anims: BTreeMap<i8, std::sync::Arc<render::bha::Anim>>,
}

/// **The milliseconds a figure is drawn at** (item 4067): `GuyOut::draw
/// @005dc490` gives `cur_time · 200 / 3` — fifteen game frames a second —
/// plus the frame's `graphic_dt`, clamped to the animation's own length
/// (`AnimMgr::times`, the root's last key time). The client draws at the
/// frame's start, `graphic_dt` 0.
pub fn anim_ms(cur_time: u32, anim: &render::bha::Anim) -> u32 {
    let len = anim
        .played()
        .first()
        .and_then(|n| n.times().last().copied())
        .map_or(0, u32::from);
    (cur_time.saturating_mul(200) / 3).min(len)
}

/// A unit piece's `model=`, `scale=` and its slots' `.BHa` files.
type UnitModel = (String, String, Vec<(i8, String)>);

/// **The scale `GraphicPieces::draw_scaffold@00907420` draws a scaffold
/// piece at** (item 4163): its `GraphicChad` takes `sx` 3, `sy` −3, `sz` 3
/// — a guy's mirror, three times over — and the slot's `angle` as it
/// stands, with no turn added (`GuyOut::draw` adds 180 to a figure's).
pub const SCAFFOLD_SCALE: f32 = 3.0;

/// The client's key for the `<CONSTRUCTION>` entry at `slot`
/// ([`render::draw::Foundation::slot`]) where a piece number keys art
/// (item 4163). No reader knows `first_construct_piece`, so the key is
/// the client's own: below every game piece, which is never negative but
/// `-1`.
pub fn foundation_key(slot: u8) -> i32 {
    FOUNDATION_KEY - i32::from(slot)
}

/// The client's key for the `<SCAFFOLD>` entry at `element`
/// ([`render::draw::ScaffoldPiece::element`]), as [`foundation_key`].
pub fn scaffold_key(element: u8) -> i32 {
    SCAFFOLD_KEY - i32::from(element)
}

const FOUNDATION_KEY: i32 = -0x100;
const SCAFFOLD_KEY: i32 = -0x200;

/// The slot or element a client key names, where it is one.
fn keyed(piece: i32, base: i32) -> Option<usize> {
    let i = base - piece;
    (0..0x100).contains(&i).then_some(i as usize)
}

/// One coloured triangle soup, world space.
#[derive(Default)]
pub struct Soup {
    pub positions: Vec<[f32; 3]>,
    pub colours: Vec<[f32; 3]>,
}

/// The game and the art, stepped and drawn from.
pub struct World {
    pub runner: FreeRunner,
    /// The minimap's background (item 4581), drawn once the window has a
    /// GPU; the HUD draws no minimap without it.
    pub minimap: Option<crate::minimap::Background>,
    /// The install's names, for the HUD (item 4197).
    pub names: crate::hud::Names,
    look: std::sync::Arc<BuildLook>,
    tribes: std::sync::Arc<Vec<TribeDef>>,
    /// Each piece's mesh, `None` where it resolves to nothing that decodes.
    meshes: BTreeMap<i32, Option<std::sync::Arc<Mesh>>>,
    unit_models: std::sync::Arc<BTreeMap<i32, UnitModel>>,
    /// Each unit piece's `<BOUNDINGVOLUMES>` (item 5345,
    /// `docs/CLIENT_INPUT.md` §60), what a left click is scored against;
    /// the session's [`crate::input::Input::volumes`] is a copy.
    pub volumes: std::sync::Arc<BTreeMap<i32, Vec<rondata::artdata::Volume>>>,
    /// **Each building piece's bounding volumes** (item 5349,
    /// `docs/CLIENT_INPUT.md` §62, [`rondata::artdata::build_volumes`]),
    /// read once at load; the session's
    /// [`crate::input::Input::build_volumes`] is a copy.
    pub build_volumes: std::sync::Arc<BTreeMap<i32, Vec<rondata::artdata::Volume>>>,
    /// **Each good type's bounding volumes** (item 5465a, riding 5472;
    /// [`rondata::artdata::good_volumes`]), read once at load; the
    /// session's [`crate::input::Input::good_volumes`] is a copy.
    pub good_volumes: std::sync::Arc<BTreeMap<i32, Vec<rondata::artdata::Volume>>>,
    /// **The goody box's bounding volumes** ([`rondata::artdata::item_volumes`]),
    /// read once at load; the session's
    /// [`crate::input::Input::item_volumes`] is a copy.
    pub item_volumes: std::sync::Arc<Vec<rondata::artdata::Volume>>,
    /// Each unit piece's `<UNIT>` `texture=` (item 4099), where it names one.
    unit_textures: std::sync::Arc<BTreeMap<i32, String>>,
    /// The shadows' art (item 4182).
    shadow_art: std::sync::Arc<ShadowArt>,
    /// Draw the shadows (item 4182). On by default; the row's count as
    /// drawn before turns it off.
    pub shadows: bool,
    /// Draw the guys' shadows too (item 4182): off by default. As read
    /// (`draw_unit_shadow`), they darken the row's figure tiles past the
    /// photograph's, 28 → 5 of 37 on brightness (parked 4182c); the row's
    /// selection keeps them either way.
    pub unit_shadows: bool,
    /// The shadows' row's made-to-fail (item 4182): every decal's x offset
    /// with its sign turned, the shadow mirrored about its point in x.
    pub shadow_mirror: bool,
    /// Each unit piece's texture, decoded once with its levels; `None`
    /// where it does not resolve or decode.
    figure_textures: BTreeMap<i32, Option<std::sync::Arc<render::silhouette::Mips>>>,
    /// Draw the figures textured through their texcoords (item 4099); off,
    /// each owner's debug tint ([`tint`]). On by default; `--tint` turns
    /// it off.
    pub textured: bool,
    pub(crate) root: PathBuf,
    install: Install,
    /// The cities' plates' art (item 4410, `docs/HUD.md` §3), `None`
    /// where the install's interface files do not give it.
    pub(crate) scroll_art: Option<std::sync::Arc<crate::selection::ScrollArt>>,
    /// The HUD's frame (item 4694, `docs/RENDERER.md` §6.10), `None`
    /// where interface.xml does not lay the minimap's window.
    pub(crate) frame_art: Option<std::sync::Arc<crate::frame::FrameArt>>,
    /// The game's speed, an index into `rules.xml`'s `gamespeeds`
    /// ([`crate::pace::speed_of`]); the bar's clock names it (item 4727).
    pub(crate) speed: u8,
    /// Item 4943: the standing pause's `graphic_tick`, `None` while the
    /// game runs; the bar's clock reads `PAUSED` and blinks under it
    /// ([`crate::frame::left::clock_line`]).
    pub(crate) pause: Option<i64>,
    /// Item 4977: the panel's clock, `graphic_tick`: the wall clock's
    /// ([`crate::frame::left::graphic_tick`]) in the live client, paused or
    /// not, and `--paused`'s tick (else 0) on a still. The selected
    /// panel's notes blink on it ([`crate::frame::selected::blink_on`]).
    pub(crate) graphic_tick: i64,
    /// The minimap's blips' atlas (item 4601, `docs/RENDERER.md` §3.33),
    /// `None` where `effects_graphics.xml` names no `<BLIPMAP>`.
    pub(crate) blip_atlas: Option<std::sync::Arc<crate::minimap::blips::Atlas>>,
    /// The minimap's pings' definitions and textures (item 4603,
    /// `docs/RENDERER.md` §3.34), `None` where `effects_graphics.xml`
    /// holds no `<MINIMAP>`.
    pub(crate) ping_set: Option<std::sync::Arc<crate::minimap::pings::Set>>,
    /// The message window's entries the minimap pings, and the
    /// `graphic_tick` it draws them at: the sim's alert stream, laid by
    /// [`World::run_to`] (item 4605).
    pub(crate) pings: crate::minimap::pings::Live,
    /// The minimap's waypoints of the person's own orders, stamped with
    /// [`Self::graphic_tick`] (item 5717, [`crate::marks`]).
    pub(crate) waypoints: Vec<crate::minimap::pings::Entry>,
    /// Pose each figure at its slot and clock (item 4067). On by default
    /// since item 4069 drew the original's facing (`guy_placement`): posed,
    /// candidate C reads 6 of 23, at rest 2 (`docs/RENDERER.md` §5.3);
    /// `--rest` turns it off.
    pub pose: bool,
    /// Draw each building as its `<BUILD>`'s `texture=` sprite (item 4076,
    /// `render::draw::SpriteAt`) rather than its `zbuffer` model. On by
    /// default; `--zbuffer` turns it off.
    pub sprites: bool,
    /// Draw a building's alpha-248 texels in its owner's building colour
    /// (item 4438; `docs/RENDERER.md` §5.3, "The buildings' team colour").
    /// On by default; off is the draw before, the texel itself.
    pub team_trim: bool,
    /// `Camera::fixed_zooms[6]` and `Game::game_sprite_scale`, the sprite
    /// scale's numerator (`render::draw::sprite_at`).
    pub sprite_zoom: (f32, f32),
    /// Each building piece's sprite, `None` where its `texture=` does not
    /// resolve or decode; a foundation's under its [`foundation_key`].
    sprite_images: BTreeMap<i32, Option<std::sync::Arc<SpriteImage>>>,
    /// Item 4438: each owner's lit sprite, by `(piece, who)`.
    team_sprites: BTreeMap<(i32, u8, bool), std::sync::Arc<SpriteImage>>,
    /// The tint a building's sprite takes at load (item 4286): the
    /// tileset's, `GraphicPieces::tint_color` as `TintColor`.
    sprite_tint: [u8; 3],
    /// The `<CONSTRUCTION>` and `<SCAFFOLD>` entries (item 4163), read on
    /// the first foundation or scaffold drawn, so frame zero pays nothing.
    construction: Option<Vec<ConstructionArt>>,
    scaffolds: Option<Vec<ScaffoldArt>>,
    /// Each building piece's `EXISTEVENT` addons, read once a piece
    /// (item 4768, `docs/RENDERER.md` §6.27).
    addon_art: BTreeMap<i32, Vec<AddonArt>>,
    /// Each addon's ammo piece's model, texture and `.BHa` file.
    addon_models: BTreeMap<i32, AddonArt>,
    /// `ammo_pieces` and `ammo_elements`, read once.
    ammo: Option<(BTreeMap<String, i32>, Vec<rondata::artdata::AmmoArt>)>,
    /// Draw each building's `EXISTEVENT` addons (item 4768, §6.27): the
    /// Woodcutter's Camp's hoist. On by default; the row's count as drawn
    /// before turns it off.
    pub addons: bool,
    /// The milliseconds every addon is drawn at, before its own length
    /// takes them, in place of the building's clock ([`addon_clock`]):
    /// `None` but where a row pins the packet's own.
    pub addon_ms: Option<u32>,
    terrain: (u32, TerrainMesh),
    /// Draw the map's trees (item 4080, `render::trees`). On by default;
    /// `--no-trees` turns it off.
    pub trees: bool,
    /// **Darken the trees past sight** (item 4670, `docs/RENDERER.md`
    /// §6.3): with [`World::fog`] set, a tree whose fog cell is not seen
    /// takes `DARK_GREY` as `adjust_tree_colors` gives it. On by default;
    /// the row turns it off to find the trees it moves.
    pub tree_fog: bool,
    /// How candidate C reads a tree's pixel (`docs/RENDERER.md` §5.3).
    pub tree_pixels: TreePixels,
    /// How the trees' leaves are drawn in the key buffer (item 4082).
    pub leaves: Leaves,
    /// Whether a figure behind a tree or a sprite is drawn as its
    /// silhouette (item 4085).
    pub silhouettes: Silhouettes,
    /// The winding the trees' alpha-tested draw culls ([`TREE_CULL`]).
    pub tree_cull: render::silhouette::Cull,
    /// How a tracked figure leans to the ground (item 4089).
    pub tilt: Tilt,
    /// Which point a figure is drawn at (item 4095).
    pub blend: Blend,
    /// The figures' points before [`World::run_to`]'s last step.
    last: Vec<Placed>,
    /// Each unit type's `CAT` (`UnitTypeData +0x14`, an index into
    /// `rules.xml`'s `unit_cats`), by type index.
    cats: std::sync::Arc<Vec<i32>>,
    /// [`Tilt::Eased`]'s `GuyData::last_norm` per figure, eased once a
    /// frame from [`EASE_FROM`] on.
    eased: BTreeMap<(u8, i16, u16), [f32; 3]>,
    /// The lobby's tileset's trees: `tree_scale` and each model at rest,
    /// `None` where it does not decode; `None` whole where the tileset's
    /// trees do not read.
    tree_art: Option<std::sync::Arc<TreeMeshes>>,
    /// The lobby's tileset's `BASELAND` textures (item 4127,
    /// `crate::ground`); `None` where they do not read, and the ground is
    /// drawn in its debug colour.
    ground: Option<std::sync::Arc<GroundDraw>>,
    /// The transition patch's art (item 4139); `None` where the alphas,
    /// the tileset's numbers or the start dump's seed do not read, and no
    /// patch is laid.
    ground_patch: Option<PatchArt>,
    /// Draw the ground in its land kind's debug colour, the row's floor
    /// (item 4127); off by default, `--debug-ground` turns it on.
    pub debug_ground: bool,
    /// **The debug lines** (item 4844, §6.28): the frame, clock and camera
    /// lines and the plain resources line over the top of the screen; off
    /// by default, where the original's top bar is its art alone;
    /// `--debug-lines` turns them on.
    pub debug_lines: bool,
    /// **Light each land corner by its own normal** (item 4217, §3.22):
    /// `calculate_norms`' N·L and `light_vert`'s vertex colour, as the
    /// packet holds them. On by default since item 4292 (the photographs'
    /// halo where a slope meets the plain, `tint::tests::LAND_LIGHT_ROWS`);
    /// off is the flat N·L and a white vertex (item 4212's draw).
    /// [`World::set_land_light`] moves it.
    land_light: bool,
    /// **Draw a deep land corner in the floor's grey** (item 4296, §3.27,
    /// "The beach below the waterline"): `modify_ocean_floor`'s vertex
    /// colour on a lit land layer's corner under alpha `0xdc`. On by
    /// default; off is `light_vert`'s there, the made-to-fail side.
    /// [`World::set_deep_corners`] moves it.
    deep_corners: bool,
    /// **Blend the faded land over black in HDR** (item 4310, §3.27, "The
    /// faded land in HDR"): a land texture's faded base layer is drawn
    /// as the card's target holds it, `T(L · a)` over the clear colour,
    /// black. On by default; off blends the tone-mapped `T(L)` at `a` over
    /// the frame, `T(L) · a`, the made-to-fail side.
    /// [`World::set_faded_hdr`] moves it.
    faded_hdr: bool,
    /// **The land pass's layers on an HDR target** (item 4327;
    /// `docs/RENDERER.md` §3.27, "The patches over the faded land in HDR"):
    /// the faded land, the floor, the transition patches and the coral blend
    /// source alpha over before the tone map, as the card's draws 0–131 do.
    /// Off, they blend on the tone-mapped frame: on run1564 every arm that
    /// draws it falls on `SANDY` (`RUN1564_LAND_HDR`), so it stays off until
    /// what holds the red under theirs is found (4327a).
    land_hdr: bool,
    /// **The coral layer on the faded sand's stream** (item 4327;
    /// `docs/RENDERER.md` §3.27): `scene_coral` (draw 131) carries the sand
    /// layer's own vertex colours and normals, so it takes each corner's
    /// N·L and deep grey as the faded land does. Off, it keeps a white
    /// vertex at the flat light; on, run1564's `SANDY` falls (`RUN1564_LAND_HDR`).
    coral_lit: bool,
    /// **Light each range by its own normals** (item 4269, §3.22):
    /// `generate_normals`' N·L on the mountain's layers, the vertex white,
    /// as run1559b's packet holds them. On by default;
    /// [`World::set_mountain_light`] moves it.
    mountain_light: bool,
    /// The drawn terrain without the textured tiles, the textured tiles
    /// and the transition patch laid over them, at the terrain version
    /// they were built at.
    drawn: (u32, TerrainMesh, Vec<TexturedMesh>, Vec<PatchMesh>),
    /// The screen's ramp the water and the floor take (item 4178), set by
    /// [`World::set_screen`]; `None` lays [`crate::ground::ScreenRamp::MIDDLE`].
    ramp: Option<crate::ground::ScreenRamp>,
    /// The camera and screen [`World::set_screen`] was last given (item
    /// 4312): the `Oil` billboard's size is the camera's sprite scale.
    screen_camera: Option<(render::Camera, (u32, u32))>,
    /// The ramp the drawn layers were last laid at, the water's and the
    /// floor's places among the patches, and the patches' version.
    laid_ramp: Option<crate::ground::ScreenRamp>,
    screen_layers: (Option<usize>, Option<usize>),
    patch_version: u32,
    /// The surf's own version (item 4239): moved each frame the surf is
    /// laid again, so only its lists are uploaded again.
    surf_version: u32,
    /// The building types, which the footprint weathering's rule reads
    /// (item 4190, [`crate::weathering::footprint`]).
    build_types: std::sync::Arc<Vec<sim::cities::build::BuildType>>,
    /// Draw the footprint weathering (item 4190, §3.17). On by default; the
    /// row's count as drawn before turns it off.
    pub weathering: bool,
    /// The weathering's made-to-fail (item 4190): every footprint moved by
    /// this many of its own sizes, in tiles.
    pub weathering_shift: (i32, i32),
    /// Draw the corpses (item 4191, §3.13). On by default; the row's count
    /// as drawn before turns it off.
    pub corpses: bool,
    /// The corpses' made-to-fail (item 4191): every record moved by this
    /// many world units.
    pub corpse_shift: (i32, i32),
    /// Draw a burning building's fire and smoke stand-ins at the original's
    /// emitter anchors (item 4201, §3.20). On by default; the stills' rows
    /// as they stood before turn it off.
    pub fires: bool,
    /// Each building piece's attach slots from its `zbuffer` model
    /// (`render::fire::attach_slots`), `None` where none decodes.
    pub(crate) fire_slots: BTreeMap<i32, Option<[Option<render::fire::Slot>; render::fire::SLOTS]>>,
    /// `BuildingFX.tga`'s fire and smoke cells as sprite images, read once.
    /// The burning slots' particle systems and texture (item 4233), loaded
    /// once; `Some(None)` where the install has none.
    pub(crate) particle_art: Option<Option<std::sync::Arc<crate::particle::ParticleArt>>>,
    /// The selected band's texture column (item 4421), loaded once.
    band_alphas: std::sync::OnceLock<Option<crate::selection::BandAlphas>>,
    /// Particles a test lays in place of the plumes (item 4233: the
    /// packets' own, to read the draw apart from the emission).
    pub particles_given: Option<Vec<(usize, render::particle::Particle)>>,
    /// The moving tanks' `MOVE DUST` particles a still takes from its
    /// packet (item 4506; DECISIONS 148 §6): the emitters' state is the
    /// view's, which no walk of the simulation holds.
    pub dust_given: Option<Vec<render::particle::Particle>>,
    /// Modern's base (`WEATHERELEM age="2"`'s `file2`); `None` where it
    /// does not read, and no weathering is laid.
    weather_mips: Option<std::sync::Arc<render::silhouette::Mips>>,
    /// The footprints laid among the patches, at the frame and the switches
    /// they were laid at.
    weather_laid: (i64, bool, (i32, i32), Vec<crate::weathering::Footprint>),
    /// The farms' underlays (item 4650, §6.1), where the tileset names
    /// both; the quads laid at the frame they were laid at; and the land's
    /// N·L per tile corner (its stride and values) the drawn terrain was
    /// last built with, which they take as the snowcap does.
    farm_underlays: Option<std::sync::Arc<crate::farms::UnderlayArt>>,
    farm_laid: (i64, (Vec<crate::oil::Quad>, Vec<crate::oil::Quad>), bool),
    land_nl: (usize, Vec<f32>),
    /// The wheat boxes' art (item 4650, §6.1), where it reads.
    wheat_art: Option<std::sync::Arc<crate::farms::WheatArt>>,
    /// Draw the farms' underlays, then the wheat boxes (item 4650). Both
    /// on by default; the row's count as drawn before turns them off.
    pub farms: (bool, bool),
    /// The land oil's patches as `create_doobers` built them, once (item
    /// 4319), and whether the oil class was laid at the last build: the
    /// console's `type_avail(OIL)` moving lays the terrain again.
    land_oil: (Option<Vec<crate::oil::Patch>>, bool),
    /// Draw the roads (item 4199, §3.19). On by default; the row's count as
    /// drawn before turns it off.
    pub roads: bool,
    /// The roads' made-to-fail (item 4199): every piece moved by this many
    /// tiles.
    pub roads_shift: (i32, i32),
    /// Lay the early age bucket, the plates (item 4653, §6.2). On by
    /// default; the plates' row as drawn before turns it off, which is the
    /// roads as item 4199 left them, bucket 2 alone.
    pub early_roads: bool,
    /// Times each plate is laid, [`PLATE_LAYS`] (item 4665); the row's
    /// arm laid once sets 1. Read when the roads are laid again.
    pub(crate) plate_lays: usize,
    /// The by-half of the plates' row (item 4653): each tile's element and
    /// orientation taken from the packet's record instead of our walk.
    #[cfg(test)]
    pub(crate) road_pick: Option<std::collections::BTreeMap<(i32, i32), (usize, u8)>>,
    /// The pieces, the modern page's texture and the texture fractal's
    /// seed; `None` where `roads.xml`, the texture or the seed does not
    /// read, and no road is laid.
    road_art: Option<RoadArt>,
    /// The pieces laid among the patches, at the frame and the switches
    /// they were laid at.
    roads_laid: RoadsLaid,
    /// Draw the national borders (item 4306, §3.29). On by default; the
    /// row's count as drawn before turns it off.
    pub borders: bool,
    /// The borders' made-to-fail (item 4306): the owner grid read this
    /// many cells away.
    pub borders_shift: (i32, i32),
    /// The owner grid and the switches the borders were laid at.
    borders_laid: (Vec<sim::Owner>, bool, (i32, i32), bool),
    /// Draw the map's edge border (item 4311, §3.15). On by default; the
    /// row's count as drawn before turns it off.
    pub edge: bool,
    /// `<BORDERTEX>`'s two textures, tinted; `None` where they do not read,
    /// and no edge is laid.
    edge_art: Option<std::sync::Arc<crate::edge::EdgeArt>>,
    /// The tileset's minimap colours (item 4582; `minimap::background`);
    /// `None` where `tilesets.xml` does not read them.
    pub minimap_colors: Option<rondata::artdata::MinimapColors>,
    /// **The viewer whose fog is drawn** (item 4624; `docs/RENDERER.md`
    /// §3.32.1), on the main view and the minimap; `None` draws none, as
    /// the original does under the display reveal (`semaphore & 0x42`),
    /// which every pool lane's `StartReveal=1` sets. Off by default.
    pub fog: Option<sim::Player>,
    /// **`Console::who`** (item 5543, `docs/CLIENT_INPUT.md` §116.9): the
    /// leader whose panels, blips, rings and pings are drawn as the
    /// console's own. [`crate::input::Input::player`]'s copy, written by
    /// `App::seat_on` alone; slot 0 until an F key moves it.
    pub console: sim::Player,
    /// The tileset's `<FOGTEX>` ramp (`rondata::artdata::fog_texture`).
    fog_ramp: Option<std::sync::Arc<render::silhouette::Mips>>,
    /// The fog mesh as laid: the terrain's version, the plane, the mesh.
    fog_laid: Option<(u32, Vec<u8>, std::sync::Arc<TexturedMesh>)>,
    /// [`World::fog_plane`] as last read: the frame, the viewer, the plane
    /// (item 4844). The trees' greys and the fog's mesh both read it each
    /// frame, and `Sim::observe_fog` tests three predicates on every cell.
    fog_read: std::sync::Mutex<Option<(i64, sim::Player, Vec<u8>)>>,
    /// Moves each time the fog mesh is laid again.
    pub fog_version: u32,
    /// The switch the edge was laid at, `None` until laid on this terrain.
    edge_laid: Option<bool>,
    /// Draw the surf (item 4239, §3.27). On by default; the row's count as
    /// drawn before turns it off.
    pub surf: bool,
    /// **The surf blended on the HDR target** (item 4338; `docs/RENDERER.md`
    /// §3.30): every list's triangles source-alpha over on 4327's HDR target,
    /// as the card's draws 163–169 blend, so a list's overlapping triangles
    /// compound. On by default; off, each list is drawn over one copy of the
    /// frame and its overlaps overwrite (the made-to-fail side).
    pub surf_hdr: bool,
    /// **The national borders blended on the HDR target** (item 4379;
    /// `docs/RENDERER.md` §3.29, "The band's colour"): the owner's colour
    /// through `TL_FAKE_LIGHT`, `5 · c^1.9`, source alpha over on 4327's HDR
    /// target before the tone map, as the card's draws 135 and 136. On by
    /// default; off, the colour as it stands over the tone-mapped frame
    /// (item 4376's draw).
    pub border_hdr: bool,
    /// **The selected building's band blended on the HDR target** (item
    /// 4898; `docs/HUD.md` §3, "In HDR"): run1566b's draw 115 binds
    /// `city_radius.tga` under `TL_FAKE_LIGHT` with no `NO_HDR`, so the
    /// owner's `get_unit` is taken to `5 · c^1.9` and blended source alpha
    /// over before the tone map, as the borders' draws 135 and 136. On by
    /// default; off, the colour over the tone-mapped frame (item 4421's
    /// draw, the made-to-fail).
    pub band_hdr: bool,
    /// **The objects before the water** (item 4344; `docs/RENDERER.md`
    /// §3.30, "The fish under the water"): the figures, the trees and the
    /// textured meshes drawn before the water and the surf, as
    /// `Scene::render@008b3270` runs `pop_all_zoomed_in` and `draw_ammo`
    /// before `TerrainOut::render_water` and `Surf::draw`, so the water
    /// blends over what lies under it and its depth test leaves what stands
    /// above it. On by default; off, the water and the surf are drawn before
    /// every object (the made-to-fail side).
    pub objects_under_water: bool,
    /// **The herd lit** (item 4345; `docs/RENDERER.md` §3.30, "The fish's
    /// light"): the herd's pieces (`fishherd*` textures) through the card's
    /// lit branch, as draws 155–160 of run1567's 3279 pass take them
    /// (`ENABLE_LIGHTING`, stage 0 `BLENDTA(TEX, TF)` at a white tfactor,
    /// stage 1 `MODULATE(CURRENT, DIFFUSE)`; the material
    /// `render::silhouette::lit_pipeline` reads), each corner at its stored
    /// normal's N·L against −`cur_dir`, interpolated. The land figures stay
    /// as item 4172's rule draws them. On by default; off, the herd is
    /// drawn as the other figures, unlit (the made-to-fail side).
    pub herd_lit: bool,
    /// Pieces left out of the figures' meshes (item 4344: the herd hidden,
    /// for the fish row's mask of our fish); empty outside a test.
    pub hidden: Vec<i32>,
    /// The surf's layer and each slot's texture and mask; `None` where
    /// `<SURF>` or a model or texture does not read, and no surf is laid.
    surf_art: Option<SurfArt>,
    /// The frame and the switch the surf was laid at.
    surf_laid: (i64, bool),
}

/// **Each unit piece's bounding volumes** (item 5345,
/// `docs/CLIENT_INPUT.md` §60): each entry's volumes on each of its
/// pieces, the first entry to name a piece keeping it.
pub(crate) fn unit_volumes(
    art: &[rondata::artdata::UnitArt],
) -> BTreeMap<i32, Vec<rondata::artdata::Volume>> {
    let mut volumes = BTreeMap::new();
    for e in art.iter().filter(|e| !e.volumes.is_empty()) {
        for p in &e.pieces {
            volumes.entry(*p).or_insert_with(|| e.volumes.clone());
        }
    }
    volumes
}

impl World {
    /// The surf laid at `frame` with the types given (a test's, item
    /// 4239): laid again on the next draw.
    #[cfg(test)]
    pub fn set_surf_kinds(&mut self, frame: i64, waves: &[usize], breakers: &[usize]) {
        let t = self.runner.terrain();
        if let Some(art) = self.surf_art.as_mut() {
            art.layer.lists_at(frame, Some(&t));
            art.layer.set_kinds(waves, breakers);
        }
        self.surf_laid = (-1, false);
    }

    /// The surf's layer, a test's.
    #[cfg(test)]
    pub fn surf_layer(&mut self) -> Option<&mut crate::surf::SurfLayer> {
        self.surf_art.as_mut().map(|a| &mut a.layer)
    }
}

/// What the surf's draw takes (item 4239, §3.27): the layer, and each
/// texture slot's texture and its mask's index and image.
struct SurfArt {
    layer: crate::surf::SurfLayer,
    slots: Vec<Option<SurfSlot>>,
}

/// A surf slot's texture, its mask's index and its mask (item 4239).
type SurfSlot = (
    std::sync::Arc<render::silhouette::Mips>,
    usize,
    std::sync::Arc<render::silhouette::Mips>,
);

/// The surf's texture slot `k` among the ground's textures (item 4239):
/// `SURF_PIECE - k`; its mask's key among the alphas, `SURF_ALPHA + `
/// the mask's texture index, below [`SURF_MASKS`].
pub const SURF_PIECE: i32 = -200_040;
pub const SURF_ALPHA: usize = 920;

/// **The surf's masks own `SURF_ALPHA ..SURF_ALPHA + SURF_MASKS`** among
/// the alphas, as its slots own 64 pieces ([`is_surf`]); a mask past it is
/// not laid. Item 4279: the snowcap's key sat at 930, the surf's mask 10's
/// (`<SURF>`'s masks are 1, 3, 5, 6, 10 and 12), and the alphas' cache is
/// first come, so on run1559b the snowcap's stage 1 drew the surf's mask
/// (`tests::the_alpha_keys_are_apart`).
pub const SURF_MASKS: usize = 64;

/// Whether `piece` is one of the surf's slots.
pub fn is_surf(piece: i32) -> bool {
    (SURF_PIECE - 63..=SURF_PIECE).contains(&piece)
}

/// One `final_*` list as a patch (item 4239): its faces' corners, `tex0`
/// on the base, `tex1` on the mask, the vertex's alpha where a patch
/// carries its N·L (`fs_surf` reads it there).
fn surf_mesh(k: usize, l: &crate::surf::mesh::FinalList, art: &SurfSlot) -> Option<PatchMesh> {
    if l.faces.is_empty() {
        return None;
    }
    let (mips, mask, alpha_mips) = art;
    if *mask >= SURF_MASKS {
        return None;
    }
    let at = |f: &u16| *f as usize;
    Some(PatchMesh {
        piece: SURF_PIECE - k as i32,
        maps: None,
        positions: l.faces.iter().map(|f| l.verts[at(f)]).collect(),
        uvs: l.faces.iter().map(|f| l.tex0[at(f)]).collect(),
        alpha_uvs: l.faces.iter().map(|f| l.tex1[at(f)]).collect(),
        mips: mips.clone(),
        alpha: SURF_ALPHA + mask,
        alpha_mips: alpha_mips.clone(),
        mountain: false,
        light: l
            .faces
            .iter()
            .map(|f| f32::from(l.alpha[at(f)]) / 255.0)
            .collect(),
    })
}

/// The roads as last laid (items 4199, 4653): the frame, the switches
/// (`roads`, `roads_shift`, `early_roads`) and each piece beside its bucket.
type RoadsLaid = (i64, bool, (i32, i32), bool, Vec<(i32, crate::roads::Laid)>);

/// Each tile's element and orientation, as the by-half lays them.
#[cfg(test)]
type RoadPick = std::collections::BTreeMap<(i32, i32), (usize, u8)>;

/// The by-half's piece on a tile (item 4653): [`World::road_pick`]'s
/// element and orientation laid there, or ours.
#[cfg(test)]
fn picked(
    pick: &Option<RoadPick>,
    p: &crate::roads::Pieces,
    l: crate::roads::Laid,
) -> crate::roads::Laid {
    match pick.as_ref().and_then(|m| m.get(&l.tile)) {
        Some(&(e, r)) => crate::roads::lay(&p.pieces[e], e, l.tile, r),
        None => l,
    }
}
#[cfg(not(test))]
fn picked(_: &(), _: &crate::roads::Pieces, l: crate::roads::Laid) -> crate::roads::Laid {
    l
}

/// What the roads' draw takes (item 4199, §3.19).
struct RoadArt {
    pieces: crate::roads::Pieces,
    /// Page 0's `age="2"` `<TEXTURE>`, `modern_road_pieces.tga`, whose A is
    /// the piece's own (`tilepage="0"`).
    mips: std::sync::Arc<render::silhouette::Mips>,
    /// `World.seed`, the texture fractal's, which `find_map` asks.
    seed: u32,
    fractal: Option<sim::mapgen::Fractal>,
    /// The plates' two textures (item 4653): page 0's `age="0"`
    /// `<TEXTURE>`, `early_road_pieces.tga`, untinted (stage 0's alpha),
    /// and the tileset's `<ROADTEX>` entry 0 (stage 1), tinted at load.
    /// `None` where either does not read, and no plate is laid.
    plates: Option<PlateArt>,
}

/// `RoadsOut::render`'s tile page for [`PLATE_BUCKET`] (item 4653).
struct PlateArt {
    alpha: std::sync::Arc<render::silhouette::Mips>,
    page: std::sync::Arc<render::silhouette::Mips>,
}

/// The ground's textures, as the draw takes them.
struct GroundDraw {
    textures: crate::ground::GroundTextures,
    /// [`crate::ground::GroundTextures::flat`], shared with each mesh.
    flat: Vec<std::sync::Arc<render::silhouette::Mips>>,
    /// A mountain's own art (item 4141); `None` where it does not read,
    /// and the mountains keep the debug grey.
    mountains: Option<MountainDraw>,
    /// The `Oil` good's billboard (item 4312); `None` where it does not
    /// read, and none is drawn.
    oil: Option<crate::goods::OilArt>,
    /// The land oil's `rough` and `oil` underlays (item 4319); `None` where
    /// they do not read, and none is laid.
    land_oil: Option<crate::oil::OilArt>,
}

/// [`crate::ground::MountainArt`] and its textures, as the draw shares them.
struct MountainDraw {
    art: crate::ground::MountainArt,
    plain: std::sync::Arc<render::silhouette::Mips>,
    blend: std::sync::Arc<render::silhouette::Mips>,
    /// Per template: its main and ring alphas.
    alphas: Vec<Option<[std::sync::Arc<render::silhouette::Mips>; 2]>>,
    /// The snowcap underlay (item 4275, §3.10), where the tileset lays one.
    snowcap: Option<crate::snowcap::SnowcapArt>,
    /// `mountain_mtrl` (item 4278), where it decodes.
    mtrl: Option<std::sync::Arc<render::silhouette::Mips>>,
}

/// The key a mountain's stage 0 texture takes beside the base layer's
/// `-1 - index` (item 4141): `MOUNTAIN_PIECE` the main's, one less the
/// ring's.
pub const MOUNTAIN_PIECE: i32 = -100_000;

/// The key a template's alpha takes beside the transition patch's 14
/// (item 4141): `MOUNTAIN_ALPHA + 2 · template`, plus one for the ring.
pub const MOUNTAIN_ALPHA: usize = 1_000;

/// The water's alpha ramp's key among the alphas (item 4164).
pub const WATER_ALPHA: usize = 900;

/// **The faded land's key among the alphas** (item 4310; `docs/RENDERER.md`
/// §3.27, "The faded land in HDR"): the water's linear ramp, keyed apart so
/// the patch's kind can tell a land texture's faded base layer from its
/// transition patches. A faded layer keyed [`WATER_ALPHA`] is blended over
/// the tone-mapped frame, the made-to-fail side ([`World::faded_hdr`]).
pub const LAND_FADE_ALPHA: usize = 901;

/// The water's own colour's piece among the ground's textures (item 4178),
/// apart from every base's `-1 - index` and the mountains'.
pub const WATER_PIECE: i32 = -200_000;

/// The ocean floor's layer's piece (item 4178; item 4232: one patch
/// layer, its grey on the alpha ramp).
pub const FLOOR_PIECE: i32 = -200_010;

/// The footprint weathering's base's piece among the ground's textures
/// (item 4190), and its white alpha's key among the alphas.
pub const WEATHER_PIECE: i32 = -200_020;

/// The tileset's coral texture's piece (item 4200), laid over each
/// `OCEAN` cell's patch at its alpha.
pub const CORAL_PIECE: i32 = -200_030;
pub const WEATHER_ALPHA: usize = 910;
/// The snowcap underlay's texture (item 4275, §3.10), and the same texture
/// as its own alpha: stage 1 binds `t_mountainpeak` too. Item 4279: the
/// alpha's key moved from 930, inside the surf's masks ([`SURF_MASKS`]).
pub const SNOWCAP_PIECE: i32 = -200_200;
pub const SNOWCAP_ALPHA: usize = 912;
/// **The national borders' pieces** (item 4306, §3.29): one a player,
/// `BORDER_PIECE − who`, each its owner's colour.
pub const BORDER_PIECE: i32 = -200_300;
/// The borders' alpha ramp ([`border_alpha_mips`]).
pub const BORDER_ALPHA_INDEX: usize = 913;
/// **The map's edge border's pieces** (item 4311, §3.15): the small list
/// under `border_texture`, the large under `border_texture_outer`.
/// The `Oil` good's billboard (item 4312, §3.24; `crate::goods`), its
/// texture its own alpha.
pub const OIL_PIECE: i32 = -200_500;
pub const OIL_ALPHA: usize = 916;
/// **The client's console slot**: the player the session issues for
/// (`input::Input::new(0)`), whose leader `TerrainOil` asks of `OIL`.
pub const CONSOLE: sim::Player = 0;

/// **The land oil's underlays** (item 4319, §3.24; `crate::oil`): the
/// `rough` class's and the `oil` class's textures, each its own alpha as
/// the snowcap's is.
pub const LAND_ROUGH_PIECE: i32 = -200_600;
pub const LAND_ROUGH_ALPHA: usize = 917;
pub const LAND_OIL_PIECE: i32 = -200_601;
pub const LAND_OIL_ALPHA: usize = 918;

/// Whether a patch is one of the land oil's underlays.
pub fn is_land_oil(piece: i32) -> bool {
    piece == LAND_ROUGH_PIECE || piece == LAND_OIL_PIECE
}

/// **The farms' underlays** (item 4650, §6.1; `crate::farms`): the
/// `pigfarm` class's and the `wheatfarm` class's textures, each its own
/// alpha as the snowcap's is.
pub const FARM_PIG_PIECE: i32 = -200_602;
pub const FARM_PIG_ALPHA: usize = 915;
pub const FARM_WHEAT_PIECE: i32 = -200_603;
pub const FARM_WHEAT_ALPHA: usize = 919;

/// Whether a patch is one of the farms' underlays.
pub fn is_farm_underlay(piece: i32) -> bool {
    piece == FARM_PIG_PIECE || piece == FARM_WHEAT_PIECE
}
pub const EDGE_PIECE: i32 = -200_400;
pub const EDGE_OUTER_PIECE: i32 = -200_401;
/// The edge border's white alpha: the draw is opaque.
pub const EDGE_ALPHA: usize = 914;

/// Whether a patch is the edge border's.
pub fn is_edge(piece: i32) -> bool {
    piece == EDGE_PIECE || piece == EDGE_OUTER_PIECE
}
/// Whether a patch is a border's.
pub fn is_border(piece: i32) -> bool {
    (BORDER_PIECE - 15..=BORDER_PIECE).contains(&piece)
}

/// A 256-texel ramp whose texel `i` has alpha `i`: a border vertex's
/// alpha is its texcoord, the band's alpha interpolated across a
/// triangle as the original's vertex alpha is.
pub fn border_alpha_mips() -> std::sync::Arc<render::silhouette::Mips> {
    std::sync::Arc::new(render::silhouette::Mips::new(render::tga::Image {
        width: 256,
        height: 1,
        kind: 2,
        bits: 32,
        footer: false,
        rgba: (0..=255u8).flat_map(|a| [255, 255, 255, a]).collect(),
    }))
}
/// The roads' texture among the ground's, and as their own alpha (item
/// 4199): `modern_road_pieces.tga` is both.
pub const ROAD_PIECE: i32 = -200_021;
pub const ROAD_ALPHA: usize = 911;
/// The one page `RoadsOut` draws here, and its age bucket: the modern
/// road pieces (item 4199, §3.19).
pub const ROAD_PAGE: u8 = 0;
pub const ROAD_BUCKET: i32 = 2;
/// **The plates** (item 4653, §6.2): page 0's early age bucket, a tile
/// page — `early_road_pieces.tga`'s alpha at the piece's texcoords over the
/// tileset's first `<ROADTEX>` at the tile's own, `x / 4` and `y / 4` in
/// tiles (842 of 842 of run1814b's helper-0 vertices).
pub const PLATE_BUCKET: i32 = 0;
pub const PLATE_PIECE: i32 = -200_022;
/// `Gpu::alpha_texture`'s cache key: 902. At 913 it was
/// [`BORDER_ALPHA_INDEX`]'s, whose ramp the plates sampled until item 4661;
/// at 921 it was the surf's mask 1 ([`SURF_ALPHA`] + 1, inside
/// [`SURF_MASKS`]), which they sampled until item 4665.
pub const PLATE_ALPHA: usize = 902;
/// The tile page's texcoords a tile (`RenderHelper::tex1` on the packet).
pub const PLATE_PAGE_TILES: f32 = 4.0;
/// **Each plate is laid twice** (item 4665, §6.2): run1833's draw 81 holds
/// its 842 vertices as 421 pairs, each piece's grid repeated at once, every
/// field equal, and its 1,920 indices draw both. The file's alpha blended
/// over itself covers `1 − (1 − a)²`. Why `build_render_data` adds them
/// twice is not read.
pub const PLATE_LAYS: usize = 2;

/// The age bucket `Terrain::add_weathering` takes for every age past its
/// gate (`4 < age` → 2), `WEATHERELEM age="2"`, Modern (item 4190).
pub const WEATHER_BUCKET: i32 = 2;

/// What [`crate::ground::our_patches`] and the patch's draw take.
struct PatchArt {
    /// The 14 alphas in name order, each its own level 0.
    alphas: std::sync::Arc<Vec<std::sync::Arc<render::silhouette::Mips>>>,
    codes: std::sync::Arc<Vec<[u32; 8]>>,
    tileset: String,
    root: PathBuf,
    /// `World.seed`, the texture fractal's (`TerrainData::texture_fractal`).
    seed: u32,
}

/// **The transition patch's draw** (item 4139; `docs/RENDERER.md` §3.9):
/// the patch's base's triangles over one alpha, laid after the base at the
/// alpha's A (`SRCALPHA`, `INVSRCALPHA`); each corner's base texcoord and
/// its texcoord into the alpha, read on level 0, the nearest texel,
/// clamped. Item 4141: or one layer of a mountain's own draw
/// (`docs/RENDERER.md` §3.10), where `mountain` is set.
pub struct PatchMesh {
    /// The patch's base, keyed as the base layer's: `-1 - index` into
    /// [`crate::ground::GroundTextures::flat`].
    pub piece: i32,
    pub positions: Vec<[f32; 3]>,
    pub uvs: Vec<[f32; 2]>,
    pub alpha_uvs: Vec<[f32; 2]>,
    pub mips: std::sync::Arc<render::silhouette::Mips>,
    /// The alpha's index in name order, and its image.
    pub alpha: usize,
    pub alpha_mips: std::sync::Arc<render::silhouette::Mips>,
    /// A mountain's layer (item 4141): `TOP_ADDSIGNED` under the alpha,
    /// A the two texels' product, the alpha linear and clamped.
    pub mountain: bool,
    /// Each corner's N·L (item 4217, §3.22), one a position; empty for a
    /// layer that keeps the flat N·L and a white vertex ([`LIGHT_FLAT`]).
    pub light: Vec<f32>,
    /// A mountain's main layer's `_mtrl` maps (item 4278, §3.22): stage 2's
    /// texture and each corner's normal and tangent.
    pub maps: Option<MountainMaps>,
}

/// **A mountain's `_mtrl` maps** (item 4278; `docs/RENDERER.md` §3.22,
/// "The mountain's `_mtrl` maps"): `TileSet::mountain_mtrl`, which
/// `render_mountains` binds to stage 2 on the main pass alone, and each
/// corner's normal and tangent (`generate_normals`, `generate_tangents`),
/// one pair a position.
pub struct MountainMaps {
    pub mtrl: std::sync::Arc<render::silhouette::Mips>,
    pub frame: Vec<[[f32; 3]; 2]>,
}

/// **The light a corner with none of its own carries** (item 4217): over
/// 1.5, so `land.wgsl`'s `land_lit` takes the flat N·L and a white vertex,
/// item 4212's draw.
pub const LIGHT_FLAT: f32 = 2.0;

/// The tileset's tree models, decoded once: `TileSetData::tree_scale` (the
/// `treescale` times [`render::trees::TREESCALE_FACTOR`]) and each model's
/// rest vertices and faces, in `graphics.txt`'s order.
pub struct TreeMeshes {
    pub scale: f32,
    pub models: Vec<Option<TreeModel>>,
    /// Each model's texcoords and the texture each face samples (item
    /// 4082, `render::trees::face_textures`), beside [`TreeMeshes::models`].
    pub leaves: Vec<Option<TreeLeaves>>,
    /// Each model's six node slots (`render::trees::slots`), beside
    /// [`TreeMeshes::models`].
    #[cfg_attr(not(test), allow(dead_code))]
    pub slots: Vec<Option<[Option<render::trees::Slot>; 6]>>,
    /// The seven textures (`rondata::artdata::TreeArt::textures`), `None`
    /// where one does not decode.
    pub textures: Vec<Option<render::tga::Image>>,
    /// [`TreeMeshes::textures`] on their one level, shared with the GPU's
    /// tree pass (item 4173).
    pub leaf_mips: Vec<Option<std::sync::Arc<render::silhouette::Mips>>>,
    /// The section's `Shadow Texture` on its one level (item 4182), the
    /// decal under each tree; `None` where it does not decode.
    pub shadow: Option<std::sync::Arc<render::silhouette::Mips>>,
}

/// **The shadows' art** (item 4182; `docs/RENDERER.md` §3.7, "The
/// shadows"): `effects_graphics.xml`'s `<SHADOW>` textures in file order,
/// each on its one level (`None` where one does not decode), and each unit
/// piece's `shadowwidth`, `shadowheight` and its type's index there.
pub struct ShadowArt {
    pub textures: Vec<Option<std::sync::Arc<render::silhouette::Mips>>>,
    pub units: BTreeMap<i32, (f32, f32, usize)>,
}

/// The key a decal's texture takes beside the figures' pieces (item 4182):
/// `DECAL_PIECE − 1 − k` a `<SHADOW>`'s, `DECAL_PIECE` the trees'.
pub const DECAL_PIECE: i32 = -200_000;

/// One drawn shadow: the decal and the texture key it samples
/// ([`DECAL_PIECE`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shadow {
    pub decal: render::decal::Decal,
    pub texture: i32,
}

/// One tree model's texcoords, one a vertex, and the texture (0–6) each
/// face samples.
pub type TreeLeaves = (Vec<[f32; 2]>, Vec<usize>);

/// **How a tree's leaves are drawn** (item 4082, `docs/RENDERER.md` §3.7).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Leaves {
    /// Every triangle whole, item 4080's draw: the rejected reading
    /// (`docs/RENDERER.md` §5.3, "The leaves").
    #[cfg_attr(not(test), allow(dead_code))]
    Solid,
    /// The original's alpha test, the default: a fragment is kept where its
    /// texture's alpha is above `render_states[9]`'s `alpha_ref`, 0
    /// ([`TREE_ALPHA_REF`]), and a triangle wound against [`TREE_CULL`] is
    /// culled.
    Alpha,
}

/// **How a tracked figure leans to the ground** (item 4089,
/// `docs/RENDERER.md` §3.7 and §5.3, "The tilt"). `GuyOut::draw@005dc490`
/// tilts a guy whose type's `CAT` is Mechanized or Artillery to
/// `GuyData::last_norm`, which eases a quarter of the way to the negated
/// `WorldData::find_slope_normal` at every draw; the client replays no
/// draw clock.
/// **Which point a figure is drawn at** (item 4095, `docs/RENDERER.md`
/// §5.3, "The point"). The original draws a guy at `GuyData`'s point
/// blended from `last_*` by `graphic_percent`; its slot, clock and facing
/// are the frame's own.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Blend {
    /// The default: the frame's own point.
    Current,
    /// The point the figure held a frame before ([`World::run_to`]'s last
    /// step keeps it): `graphic_percent` at 0.
    #[cfg_attr(not(test), allow(dead_code))]
    Last,
    /// Visual interpolation between [`Self::Last`] (`0`) and [`Self::Current`]
    /// (`1000`) for smooth display-rate motion between 15 Hz sim ticks.
    Fraction(u16),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tilt {
    /// Every figure level: the draw before item 4089.
    #[cfg_attr(not(test), allow(dead_code))]
    Level,
    /// The default: the target normal at the figure's point on the frame,
    /// taken whole — the ease's fixed point.
    Target,
    /// The ease at one draw a frame, from [`EASE_FROM`] (the first frame
    /// takes the target whole, as the unset `last_norm` does).
    #[cfg_attr(not(test), allow(dead_code))]
    Eased,
}

/// The first frame [`Tilt::Eased`] keeps its normals from.
pub const EASE_FROM: i64 = 3200;

/// `rules.xml`'s `unit_cats` indices `GuyOut::draw` tilts: `Mech` and
/// `Artillery`.
const TILTED_CATS: [i32; 2] = [2, 3];

/// **Whether a land figure is drawn over what stands nearer** (item 4085,
/// `docs/RENDERER.md` §5.3, "The silhouettes").
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Silhouettes {
    /// The figure is hidden where a tree or a sprite is nearer: the
    /// rejected reading, items 4080 and 4082's draw.
    #[cfg_attr(not(test), allow(dead_code))]
    None,
    /// The default: `GraphicPieces::init_land_unit_map@008fa4b0`'s method
    /// list 1 draws a land figure under `render_states[1]` before `[0]`,
    /// depth Greater and no depth write, after the trees are flushed. So
    /// where a tree or a building's sprite is nearer, the pixel is the
    /// figure's and the nearer depth stays. Figures and building meshes
    /// keep depth order.
    Drawn,
}

/// `render_states[9].alpha_ref` on run1559b's packet (item 4082,
/// `tools/render/tree_points.py`'s `rstate` row): `Scene::init_render_states`
/// leaves it at `RenderState::init`'s 0.
pub const TREE_ALPHA_REF: u8 = 0;

/// `render_states[9].cull_mode` on run1559b's packet, 2, `Counter
/// Clockwise` (item 4082; `render::silhouette::Cull`).
pub const TREE_CULL: render::silhouette::Cull = render::silhouette::Cull::CounterClockwise;

/// One tree texture's faces as corners and texcoords (item 4173).
type TreeFaces = (Vec<[f32; 3]>, Vec<[f32; 2]>, Vec<u8>);

/// One tree model at rest: its vertices and its faces.
pub type TreeModel = (Vec<[f32; 3]>, Vec<[u16; 3]>);

/// **How a tree's pixel reads in candidate C's key buffer** (item 4080,
/// `docs/RENDERER.md` §5.3, the rule written before its count).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TreePixels {
    /// The rule: a tree occludes what stands behind it, and its pixel is
    /// no object's — the ground's, as the terrain's is. A tree is not a
    /// draw-list entry and is never scored.
    Ground,
    /// The rejected reading: a tree's pixel is the scene's, an object of
    /// ours in every window it falls in, though never scored itself.
    #[cfg_attr(not(test), allow(dead_code))]
    Scene,
}

/// **The `who` a tree's drawing carries** (item 4080): no owner's, so no
/// draw-list entry's; its `o` is the tree's index in [`World::tree_list`].
pub const TREE_WHO: u8 = u8::MAX;

/// **The lobby's tileset**, as `rondata`'s M test reads it (item 4037):
/// the start dump's `map.cpp` 7805 seed, stepped back through the Great
/// Lakes style's `TILECHANCE`s (`mapgen::tileset_before`). The style file
/// is the pair's, named by [`START_DUMP`].
pub fn lobby_tileset(root: &Path, start: &Path) -> Option<String> {
    let head = rondata::mapgen::start_head(start).ok()??;
    let seed = rondata::mapgen::start_grid(&head).at("map.cpp", 7805)?.2;
    let chances = rondata::mapgen::tile_chances(root, "GREATLAKES.xml")?;
    rondata::mapgen::tileset_before(&chances, seed)
}

/// **A building's sprite through `TL_FAKE_LIGHT`** (item 4286;
/// `docs/RENDERER.md` §3.28). On run1566b's card trace (the pass after
/// 3279) a building's `_NONQUAD` draws carry the option and no
/// `LIGHTING`, so `ps_global.hlsl` raises the saturated stage colour to
/// 1.9 and multiplies by the HDR 5 before the tone map, as it does the
/// trees', the roads' and the particles' ([`render::silhouette::fake_light`]).
/// The sprite is sampled nearest, so the texel's map is the sample's.
///
/// Item 4438 (§5.3): a texel at alpha 248 is the first draw's,
/// `MODULATE4X(TEXTURE, CURRENT)` with the owner's building colour as the
/// vertex colour ([`render::silhouette::team_trim`]), before the light;
/// with `owner` `None`, the texel itself (the draw before).
pub fn fake_light_sprite(image: &mut render::tga::Image, owner: Option<[u8; 3]>) {
    for p in image.rgba.as_chunks_mut::<4>().0 {
        let mut rgb = [0, 1, 2].map(|k| f32::from(p[k]));
        if let Some(owner) = owner.filter(|_| p[3] == 248) {
            rgb = render::silhouette::team_trim(rgb, owner);
        }
        let lit = render::silhouette::fake_light(rgb);
        for k in 0..3 {
            p[k] = lit[k].round() as u8;
        }
    }
}

/// A building's `texture=` decoded (`render::tga`), with its
/// `(spritexoff, spriteyoff)`.
pub struct SpriteImage {
    pub image: render::tga::Image,
    pub offset: (i32, i32),
    /// Each pixel's alpha at half or more: the pixels the sprite covers.
    /// The install's building sprites are nearly two-level (item 4076).
    pub covered: Vec<bool>,
}

/// One building drawn as its sprite: the draw-list entry's owner, object
/// and piece, where the image lands, and the depth the list orders it by.
pub struct SpriteDrawing {
    pub who: u8,
    pub o: i16,
    pub piece: i32,
    pub at: SpriteAt,
    pub depth: f32,
    pub image: std::sync::Arc<SpriteImage>,
}

type PatchAlphas = (
    std::sync::Arc<Vec<std::sync::Arc<render::silhouette::Mips>>>,
    std::sync::Arc<Vec<[u32; 8]>>,
);

/// Install-wide static art loaded once per install (and memoised across
/// tests on the canonical install).
struct InstallArt {
    names: crate::hud::Names,
    look: std::sync::Arc<BuildLook>,
    tribes: std::sync::Arc<Vec<TribeDef>>,
    unit_models: std::sync::Arc<BTreeMap<i32, UnitModel>>,
    volumes: std::sync::Arc<BTreeMap<i32, Vec<rondata::artdata::Volume>>>,
    build_volumes: std::sync::Arc<BTreeMap<i32, Vec<rondata::artdata::Volume>>>,
    good_volumes: std::sync::Arc<BTreeMap<i32, Vec<rondata::artdata::Volume>>>,
    item_volumes: std::sync::Arc<Vec<rondata::artdata::Volume>>,
    unit_textures: std::sync::Arc<BTreeMap<i32, String>>,
    shadow_art: std::sync::Arc<ShadowArt>,
    scroll_art: Option<std::sync::Arc<crate::selection::ScrollArt>>,
    frame_art: Option<std::sync::Arc<crate::frame::FrameArt>>,
    blip_atlas: Option<std::sync::Arc<crate::minimap::blips::Atlas>>,
    ping_set: Option<std::sync::Arc<crate::minimap::pings::Set>>,
    cats: std::sync::Arc<Vec<i32>>,
    build_types: std::sync::Arc<Vec<sim::cities::build::BuildType>>,
    patch_alphas: Option<PatchAlphas>,
    road_base: Option<(
        crate::roads::Pieces,
        std::sync::Arc<render::silhouette::Mips>,
        Option<std::sync::Arc<render::silhouette::Mips>>,
    )>,
    surf_template: Option<(
        rondata::artdata::SurfClass,
        crate::surf::mesh::SurfArt,
        Vec<Option<SurfSlot>>,
    )>,
}

/// Tileset-wide static art (independent of `World.seed`), memoised across
/// tests on the canonical install.
struct TilesetArt {
    tint: [u8; 3],
    edge_art: Option<std::sync::Arc<crate::edge::EdgeArt>>,
    minimap_colors: Option<rondata::artdata::MinimapColors>,
    fog_ramp: Option<std::sync::Arc<render::silhouette::Mips>>,
    ground: Option<std::sync::Arc<GroundDraw>>,
    farm_underlays: Option<std::sync::Arc<crate::farms::UnderlayArt>>,
    wheat_art: Option<std::sync::Arc<crate::farms::WheatArt>>,
    tree_art: Option<std::sync::Arc<TreeMeshes>>,
    weather_mips: Option<std::sync::Arc<render::silhouette::Mips>>,
    road_plate_page: Option<std::sync::Arc<render::silhouette::Mips>>,
}

fn load_install_art(
    install: &Install,
    loaded: &rondata::load::Loaded,
) -> Result<InstallArt, String> {
    let rules = install.rules().map_err(|e| e.to_string())?;
    let tribes = install.tribe_defs(&rules).map_err(|e| e.to_string())?;
    let graphs: Vec<String> = install
        .units()
        .map_err(|e| e.to_string())?
        .records
        .iter()
        .map(|r| r.text("GRAPH").unwrap_or_default().trim().to_string())
        .collect();
    let mut unit_models = BTreeMap::new();
    let mut unit_textures = BTreeMap::new();
    let shadow_files = rondata::artdata::shadow_files(install);
    let mut shadow_art = ShadowArt {
        textures: shadow_files
            .iter()
            .map(|(_, f)| {
                let bytes = std::fs::read(resolve_art(install.root(), f)?).ok()?;
                let image = render::tga::decode(&bytes).ok()?;
                Some(std::sync::Arc::new(render::silhouette::Mips {
                    levels: vec![image],
                }))
            })
            .collect(),
        units: BTreeMap::new(),
    };
    let art = unit_art(install, &graphs);
    let volumes = unit_volumes(&art);
    for e in art {
        let [ty, w, h] = &e.shadow;
        let shadow = shadow_files
            .iter()
            .position(|(n, _)| n.eq_ignore_ascii_case(ty))
            .zip(w.parse::<f32>().ok())
            .zip(h.parse::<f32>().ok())
            .map(|((k, w), h)| (w, h, k));
        for p in &e.pieces {
            if let Some(sh) = shadow {
                shadow_art.units.entry(*p).or_insert(sh);
            }
            if !e.texture.is_empty() {
                unit_textures.entry(*p).or_insert_with(|| e.texture.clone());
            }
            unit_models.entry(*p).or_insert_with(|| {
                let files = e
                    .anims
                    .iter()
                    .filter_map(|(slot, _, f)| Some((*slot, f.clone()?)))
                    .collect();
                (e.model.clone(), e.scale.clone(), files)
            });
        }
    }
    let patch_alphas = crate::ground::load_alphas(install.root())
        .ok()
        .map(|loaded| {
            let codes = std::sync::Arc::new(loaded.iter().map(|a| a.1).collect());
            let alphas = std::sync::Arc::new(
                loaded
                    .into_iter()
                    .map(|a| std::sync::Arc::new(a.0))
                    .collect(),
            );
            (alphas, codes)
        });
    let road_base = (|| {
        let art = rondata::artdata::road_art(install).ok()?;
        let (_, file) = art
            .pages
            .get(usize::from(ROAD_PAGE))?
            .iter()
            .find(|t| t.0 == ROAD_BUCKET)?;
        let bytes = std::fs::read(resolve_art(install.root(), file)?).ok()?;
        // Item 4212 (§3.21): `roads.xml`'s pages are not the tileset's
        // `<ROADTEX>`, and their loader sets no tint.
        let img = render::tga::decode(&bytes).ok()?;
        let plate_alpha = (|| {
            let (_, file) = art
                .pages
                .get(usize::from(ROAD_PAGE))?
                .iter()
                .find(|t| t.0 == PLATE_BUCKET)?;
            let alpha =
                render::tga::decode(&std::fs::read(resolve_art(install.root(), file)?).ok()?)
                    .ok()?;
            Some(std::sync::Arc::new(render::silhouette::Mips::new(alpha)))
        })();
        Some((
            crate::roads::Pieces::new(&art),
            std::sync::Arc::new(render::silhouette::Mips::new(img)),
            plate_alpha,
        ))
    })();
    // Item 4239 (§3.27): the surf's class, its models and its textures.
    let surf_template = crate::surf::SurfLayer::new(install).ok().map(|layer| {
        let open = |p: &std::path::Path| -> Option<std::sync::Arc<render::silhouette::Mips>> {
            let img = render::tga::decode(&std::fs::read(p).ok()?).ok()?;
            Some(std::sync::Arc::new(render::silhouette::Mips::new(img)))
        };
        let textures: Vec<_> = layer.class.textures.iter().map(|t| open(&t.1)).collect();
        let slots = layer
            .masks()
            .into_iter()
            .enumerate()
            .map(|(k, m)| {
                let m = m?;
                Some((textures[k].clone()?, m, textures[m].clone()?))
            })
            .collect();
        (layer.class, layer.art, slots)
    });
    let cats = loaded.unit_types.iter().map(|t| t.cols.cat).collect();
    Ok(InstallArt {
        names: crate::hud::Names::new(loaded),
        look: std::sync::Arc::new(BuildLook::new(install).with_types(&loaded.build_types)),
        tribes: std::sync::Arc::new(tribes),
        unit_models: std::sync::Arc::new(unit_models),
        volumes: std::sync::Arc::new(volumes),
        build_volumes: std::sync::Arc::new(rondata::artdata::build_volumes(install)),
        good_volumes: std::sync::Arc::new(rondata::artdata::good_volumes(install)),
        item_volumes: std::sync::Arc::new(rondata::artdata::item_volumes(install)),
        unit_textures: std::sync::Arc::new(unit_textures),
        shadow_art: std::sync::Arc::new(shadow_art),
        scroll_art: crate::selection::ScrollArt::load(install.root())
            .ok()
            .map(std::sync::Arc::new),
        frame_art: crate::frame::FrameArt::load(install.root())
            .ok()
            .map(std::sync::Arc::new),
        blip_atlas: crate::minimap::blips::Atlas::load(install.root()).map(std::sync::Arc::new),
        ping_set: crate::minimap::pings::Set::load(install.root()).map(std::sync::Arc::new),
        cats: std::sync::Arc::new(cats),
        build_types: std::sync::Arc::new(loaded.build_types.clone()),
        patch_alphas,
        road_base,
        surf_template,
    })
}

fn load_tileset_art(install: &Install, tileset: Option<&str>) -> TilesetArt {
    let tint = tileset.map_or([0; 3], |t| crate::tint::of(install.root(), t));
    // Item 4311 (§3.15): the edge border's textures, tinted at load.
    let edge_art = tileset
        .and_then(|t| crate::edge::EdgeArt::load(install, t, tint))
        .map(std::sync::Arc::new);
    let minimap_colors = tileset.and_then(|t| rondata::artdata::minimap_colors(install, t).ok());
    let fog_ramp = tileset.and_then(|t| {
        let path = rondata::artdata::fog_texture(install, t).ok()?;
        let img = render::tga::decode(&std::fs::read(path).ok()?).ok()?;
        Some(std::sync::Arc::new(render::silhouette::Mips::new(img)))
    });
    let ground = tileset.and_then(|t| {
        let textures = crate::ground::GroundTextures::load(install.root(), t).ok()?;
        let flat = textures
            .flat()
            .into_iter()
            .map(std::sync::Arc::new)
            .collect();
        let mountains = crate::ground::MountainArt::load(install.root(), t)
            .ok()
            .map(|art| MountainDraw {
                mtrl: art.mtrl.clone().map(std::sync::Arc::new),
                plain: std::sync::Arc::new(art.plain.clone()),
                blend: std::sync::Arc::new(art.blend.clone()),
                alphas: art
                    .templates
                    .iter()
                    .map(|tp| {
                        tp.as_ref().map(|tp| {
                            [
                                std::sync::Arc::new(tp.main.clone()),
                                std::sync::Arc::new(tp.ring.clone()),
                            ]
                        })
                    })
                    .collect(),
                art,
                snowcap: crate::snowcap::SnowcapArt::load(install, t, tint),
            });
        Some(std::sync::Arc::new(GroundDraw {
            textures,
            flat,
            mountains,
            oil: crate::goods::OilArt::load(install.root(), tint),
            land_oil: crate::oil::OilArt::load(install, t, tint),
        }))
    });
    // Item 4650 (§6.1): the farms' underlays and the wheat boxes' art.
    let farm_underlays = tileset
        .and_then(|t| crate::farms::UnderlayArt::load(install, t, tint))
        .map(std::sync::Arc::new);
    let wheat_art = tileset
        .and_then(|t| crate::farms::WheatArt::load(install, t))
        .map(std::sync::Arc::new);
    let tree_art = tileset
        .and_then(|t| rondata::artdata::tree_art(install, t).ok())
        .map(|art| {
            let root = install.root().to_path_buf();
            let textures: Vec<Option<render::tga::Image>> = art
                .textures
                .iter()
                .map(|t| {
                    let bytes = std::fs::read(resolve_art(&root, t)?).ok()?;
                    let mut img = render::tga::decode(&bytes).ok()?;
                    // Item 4221 (§3.23): `TreeTransformMethod::load@00921aa0`
                    // hands each of the seven `GraphicPieces::tint_color`
                    // (`TintColor`, `init_tree_data@008eeb30`) through
                    // `ImageIO::set_tint`: the tileset's tint, 12 12 00 on
                    // run1559b's and run1564's packets.
                    img.tint(tint);
                    Some(img)
                })
                .collect();
            // Item 4173: each texture on its one level, as
            // `RTreeData::tree_textures` holds it (§3.7), for the GPU.
            let leaf_mips = textures
                .iter()
                .map(|t| {
                    t.as_ref().map(|i| {
                        std::sync::Arc::new(render::silhouette::Mips {
                            levels: vec![i.clone()],
                        })
                    })
                })
                .collect();
            let shadow = art.shadow.as_ref().and_then(|t| {
                let bytes = std::fs::read(resolve_art(&root, t)?).ok()?;
                let image = render::tga::decode(&bytes).ok()?;
                Some(std::sync::Arc::new(render::silhouette::Mips {
                    levels: vec![image],
                }))
            });
            let mut models = Vec::with_capacity(art.models.len());
            let mut leaves = Vec::with_capacity(art.models.len());
            let mut slots = Vec::with_capacity(art.models.len());
            for m in &art.models {
                let decoded = resolve_art(&root, m)
                    .and_then(|p| std::fs::read(p).ok())
                    .and_then(|b| bh3::decode(&b).ok());
                if let Some(model) = decoded {
                    models.push(Some((rest_pose(&model), model.faces.clone())));
                    let face_tex = render::trees::face_textures(&model);
                    let sl = render::trees::slots(&model);
                    leaves.push(Some((model.texcoords, face_tex)));
                    slots.push(Some(sl));
                } else {
                    models.push(None);
                    leaves.push(None);
                    slots.push(None);
                }
            }
            std::sync::Arc::new(TreeMeshes {
                leaf_mips,
                shadow,
                scale: art.treescale * render::trees::TREESCALE_FACTOR,
                models,
                leaves,
                slots,
                textures,
            })
        });
    // Item 4190 (§3.17): the weathering's base past the age gate, the
    // bucket `add_weathering` takes for every age it lets through.
    let weather_mips = rondata::artdata::weathering_art(install)
        .ok()
        .and_then(|w| {
            let (_, _, file2) = w.into_iter().find(|e| e.0 == WEATHER_BUCKET)?;
            let bytes = std::fs::read(resolve_art(install.root(), &file2)?).ok()?;
            let mut img = render::tga::decode(&bytes).ok()?;
            // Item 4212 (§3.21): `load_weathering_data@00875a60` tints it.
            img.tint(tint);
            Some(std::sync::Arc::new(render::silhouette::Mips::new(img)))
        });
    // Item 4653 (§6.2): the plates' page. `TileSet::init` tints the
    // `<ROADTEX>` entries; `roads.xml`'s alpha is not.
    let road_plate_page = tileset.and_then(|t| {
        let list = rondata::artdata::road_textures(install, t).ok()?;
        let page_file = list.get(PLATE_BUCKET as usize)?;
        let mut page =
            render::tga::decode(&std::fs::read(resolve_art(install.root(), page_file)?).ok()?)
                .ok()?;
        page.tint(tint);
        Some(std::sync::Arc::new(render::silhouette::Mips::new(page)))
    });
    TilesetArt {
        tint,
        edge_art,
        minimap_colors,
        fog_ramp,
        ground,
        farm_underlays,
        wheat_art,
        tree_art,
        weather_mips,
        road_plate_page,
    }
}

type OpenedRunner = (FreeRunner, Option<String>, Option<u32>);

fn open_runner_fresh(
    install_root: &Path,
    loaded: &rondata::load::Loaded,
    logs: &Path,
    game: &Game,
) -> Result<OpenedRunner, String> {
    // Item 4780: `logs` is read for the pair's game (and the tests'
    // `Lobby`) alone. A page's game is built from the install and its
    // choices, and its ground is its own composed map's, never the
    // pair's start dump: `--logs` on an empty directory starts it.
    let mut pair_start = None;
    let runner = match game {
        Game::Pair => {
            let start = logs.join(START_DUMP);
            let long = logs.join(LONG_DUMP);
            let trace = rondata::trace::Trace::read(&logs.join(LONG_TRACE))
                .map_err(|e| format!("{LONG_TRACE}: {e}"))?;
            let runner = FreeRunner::from_captures(
                loaded,
                &long,
                &[start.as_path()],
                trace.as_ref(),
                sim::Tuning::RON,
            )
            .map_err(|e| format!("{}: {e}", long.display()))?;
            pair_start = Some(start);
            runner
        }
        #[cfg(test)]
        Game::Lobby => {
            let lobby = logs.join(rondata::script::LOBBY_DUMP);
            FreeRunner::from_lobby(loaded, &lobby, sim::Tuning::RON)
                .map_err(|e| format!("{}: {e}", lobby.display()))?
        }
        Game::Page(choices) => {
            let (runner, notes) = FreeRunner::from_choices(loaded, choices, sim::Tuning::RON);
            for n in notes {
                println!("the start: {n}");
            }
            runner
        }
    };
    // A built start's ground is its own composed map's (item 4215):
    // the tileset it drew and `World.seed`. The pair's game reads both
    // off the pair's start dump; a built start whose chain refused
    // draws no ground art rather than the pair's (item 4780).
    let (tileset, seed) = match (runner.ground(), &pair_start) {
        (Some((t, s)), _) => (Some(t.to_string()), Some(s)),
        (None, Some(start)) => (
            lobby_tileset(install_root, start),
            rondata::mapgen::start_head(start)
                .ok()
                .flatten()
                .map(|h| rondata::mapgen::start_grid(&h).seed as u32),
        ),
        (None, None) => (None, None),
    };
    Ok((runner, tileset, seed))
}

/// Test-only process memo for immutable install/tileset art and initial
/// runners on the canonical install. Honours `RON_LOAD_MEMO=off` via
/// [`rondata::load::memo_serves`] and never caches synthetic test installs.
#[cfg(test)]
mod memo {
    use super::*;
    use std::collections::HashMap;
    use std::sync::{Arc, Mutex, OnceLock};

    type PairKey = (PathBuf, PathBuf);
    type PageKey = (PathBuf, rondata::lobby::Choices);
    type TilesetKey = (PathBuf, Option<String>);

    /// Cap cached `Game::Page` starts so whole-corpus lobby sweeps do not
    /// pin 45 one-shot `Sim`s in RAM while keeping `Choices::harness` hot.
    const PAGE_CACHE_LIMIT: usize = 16;

    pub(super) fn install_art(
        install: &Install,
        loaded: &rondata::load::Loaded,
    ) -> Result<Arc<InstallArt>, String> {
        if !rondata::load::memo_serves(install.root()) {
            return load_install_art(install, loaded).map(Arc::new);
        }
        static CACHE: OnceLock<Mutex<HashMap<PathBuf, Arc<InstallArt>>>> = OnceLock::new();
        let key = rondata::load::memo_canonical(install.root());
        let map = CACHE.get_or_init(|| Mutex::new(HashMap::new()));
        if let Some(hit) = map
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .get(&key)
            .cloned()
        {
            return Ok(hit);
        }
        let built = Arc::new(load_install_art(install, loaded)?);
        let mut guard = map
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        Ok(guard.entry(key).or_insert(built).clone())
    }

    pub(super) fn tileset_art(install: &Install, tileset: Option<&str>) -> Arc<TilesetArt> {
        if !rondata::load::memo_serves(install.root())
            || crate::tint::UNTINTED.with(std::cell::Cell::get)
        {
            return Arc::new(load_tileset_art(install, tileset));
        }
        static CACHE: OnceLock<Mutex<HashMap<TilesetKey, Arc<TilesetArt>>>> = OnceLock::new();
        let key = (
            rondata::load::memo_canonical(install.root()),
            tileset.map(str::to_string),
        );
        let map = CACHE.get_or_init(|| Mutex::new(HashMap::new()));
        if let Some(hit) = map
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .get(&key)
            .cloned()
        {
            return hit;
        }
        let built = Arc::new(load_tileset_art(install, tileset));
        let mut guard = map
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        guard.entry(key).or_insert(built).clone()
    }

    pub(super) fn open_runner(
        install_root: &Path,
        loaded: &rondata::load::Loaded,
        logs: &Path,
        game: &Game,
    ) -> Result<OpenedRunner, String> {
        if !rondata::load::memo_serves(install_root) {
            return open_runner_fresh(install_root, loaded, logs, game);
        }
        let canon_install = rondata::load::memo_canonical(install_root);
        match game {
            Game::Pair => {
                static CACHE: OnceLock<Mutex<HashMap<PairKey, OpenedRunner>>> = OnceLock::new();
                let key = (canon_install, rondata::load::memo_canonical(logs));
                let map = CACHE.get_or_init(|| Mutex::new(HashMap::new()));
                if let Some(hit) = map
                    .lock()
                    .unwrap_or_else(std::sync::PoisonError::into_inner)
                    .get(&key)
                    .cloned()
                {
                    return Ok(hit);
                }
                let built = open_runner_fresh(install_root, loaded, logs, game)?;
                let mut guard = map
                    .lock()
                    .unwrap_or_else(std::sync::PoisonError::into_inner);
                Ok(guard.entry(key).or_insert(built).clone())
            }
            Game::Lobby => {
                static CACHE: OnceLock<Mutex<HashMap<PairKey, OpenedRunner>>> = OnceLock::new();
                let key = (canon_install, rondata::load::memo_canonical(logs));
                let map = CACHE.get_or_init(|| Mutex::new(HashMap::new()));
                if let Some(hit) = map
                    .lock()
                    .unwrap_or_else(std::sync::PoisonError::into_inner)
                    .get(&key)
                    .cloned()
                {
                    return Ok(hit);
                }
                let built = open_runner_fresh(install_root, loaded, logs, game)?;
                let mut guard = map
                    .lock()
                    .unwrap_or_else(std::sync::PoisonError::into_inner);
                Ok(guard.entry(key).or_insert(built).clone())
            }
            Game::Page(choices) => {
                type PageEntry = (FreeRunner, Vec<String>);
                static CACHE: OnceLock<Mutex<HashMap<PageKey, PageEntry>>> = OnceLock::new();
                let key = (canon_install, (**choices).clone());
                let map = CACHE.get_or_init(|| Mutex::new(HashMap::new()));
                let (runner, notes) = if let Some(hit) = map
                    .lock()
                    .unwrap_or_else(std::sync::PoisonError::into_inner)
                    .get(&key)
                    .cloned()
                {
                    hit
                } else {
                    let built = FreeRunner::from_choices(loaded, choices, sim::Tuning::RON);
                    let mut guard = map
                        .lock()
                        .unwrap_or_else(std::sync::PoisonError::into_inner);
                    if guard.len() < PAGE_CACHE_LIMIT {
                        guard.entry(key).or_insert(built).clone()
                    } else {
                        built
                    }
                };
                for n in notes {
                    println!("the start: {n}");
                }
                let (tileset, seed) = match runner.ground() {
                    Some((t, s)) => (Some(t.to_string()), Some(s)),
                    None => (None, None),
                };
                Ok((runner, tileset, seed))
            }
        }
    }
}

impl World {
    /// Open the install and the pair's captures, and stand the game up at
    /// frame zero (the tests' door; the binary names its game).
    #[cfg(test)]
    pub fn open(install_root: &Path, logs: &Path) -> Result<World, String> {
        Self::open_game(install_root, logs, Game::Pair)
    }

    /// Open bypassing the test-only art/runner memo (for differential checks).
    #[cfg(test)]
    pub(crate) fn open_game_fresh(
        install_root: &Path,
        logs: &Path,
        game: Game,
    ) -> Result<World, String> {
        Self::open_game_inner(install_root, logs, game, false)
    }

    /// Open the install and stand up the game `game` names at frame zero.
    /// The install's tables are loaded once, and only the runner `game`
    /// names is built (item 4161: `--lobby` loaded them twice and built the
    /// pair's runner only to drop it, 0.68 s of its 1.47 s to frame zero).
    /// The ground's art is the pair's start's for the pair, and a built
    /// start's own composed map's — its tileset and `World.seed`
    /// ([`FreeRunner::ground`]) — for the lobby and the page (item 4215).
    pub fn open_game(install_root: &Path, logs: &Path, game: Game) -> Result<World, String> {
        Self::open_game_inner(install_root, logs, game, true)
    }

    fn open_game_inner(
        install_root: &Path,
        logs: &Path,
        game: Game,
        #[allow(unused_variables)] use_memo: bool,
    ) -> Result<World, String> {
        let install = Install::new(install_root);
        if !install.looks_valid() {
            return Err(format!("no install at {}", install_root.display()));
        }
        let loaded = rondata::load::load(&install).map_err(|e| e.to_string())?;
        #[cfg(test)]
        let (runner, tileset, seed) = if use_memo {
            memo::open_runner(install_root, &loaded, logs, &game)?
        } else {
            open_runner_fresh(install_root, &loaded, logs, &game)?
        };
        #[cfg(not(test))]
        let (runner, tileset, seed) = open_runner_fresh(install_root, &loaded, logs, &game)?;

        #[cfg(test)]
        let install_art = if use_memo {
            memo::install_art(&install, &loaded)?
        } else {
            std::sync::Arc::new(load_install_art(&install, &loaded)?)
        };
        #[cfg(not(test))]
        let install_art = std::sync::Arc::new(load_install_art(&install, &loaded)?);

        #[cfg(test)]
        let tileset_art = if use_memo {
            memo::tileset_art(&install, tileset.as_deref())
        } else {
            std::sync::Arc::new(load_tileset_art(&install, tileset.as_deref()))
        };
        #[cfg(not(test))]
        let tileset_art = std::sync::Arc::new(load_tileset_art(&install, tileset.as_deref()));

        let ground_patch = match (
            &tileset_art.ground,
            &tileset,
            seed,
            &install_art.patch_alphas,
        ) {
            (Some(_), Some(t), Some(seed), Some((alphas, codes))) => Some(PatchArt {
                alphas: alphas.clone(),
                codes: codes.clone(),
                tileset: t.clone(),
                root: install.root().to_path_buf(),
                seed,
            }),
            _ => None,
        };
        // Item 4199 (§3.19): the road pieces, page 0's modern texture and
        // the texture fractal's seed.
        let road_art = seed.and_then(|seed| {
            let (pieces, mips, plate_alpha) = install_art.road_base.as_ref()?;
            let plates = plate_alpha
                .as_ref()
                .zip(tileset_art.road_plate_page.as_ref())
                .map(|(alpha, page)| PlateArt {
                    alpha: alpha.clone(),
                    page: page.clone(),
                });
            Some(RoadArt {
                pieces: pieces.clone(),
                mips: mips.clone(),
                seed,
                fractal: None,
                plates,
            })
        });
        let surf_art = install_art
            .surf_template
            .as_ref()
            .map(|(class, art, slots)| SurfArt {
                layer: crate::surf::SurfLayer::from_loaded(class.clone(), art.clone()),
                slots: slots.clone(),
            });
        Ok(World {
            minimap: None,
            names: install_art.names.clone(),
            look: install_art.look.clone(),
            tribes: install_art.tribes.clone(),
            meshes: BTreeMap::new(),
            unit_models: install_art.unit_models.clone(),
            volumes: install_art.volumes.clone(),
            build_volumes: install_art.build_volumes.clone(),
            good_volumes: install_art.good_volumes.clone(),
            item_volumes: install_art.item_volumes.clone(),
            unit_textures: install_art.unit_textures.clone(),
            shadow_art: install_art.shadow_art.clone(),
            scroll_art: install_art.scroll_art.clone(),
            frame_art: install_art.frame_art.clone(),
            speed: crate::pace::NORMAL,
            pause: None,
            graphic_tick: 0,
            blip_atlas: install_art.blip_atlas.clone(),
            ping_set: install_art.ping_set.clone(),
            pings: Default::default(),
            waypoints: Vec::new(),
            shadows: true,
            shadow_mirror: false,
            unit_shadows: false,
            figure_textures: BTreeMap::new(),
            textured: true,
            root: install.root().to_path_buf(),
            install,
            pose: true,
            sprites: true,
            team_trim: true,
            sprite_zoom: crate::PINNED_SPRITE_ZOOM,
            sprite_images: BTreeMap::new(),
            team_sprites: BTreeMap::new(),
            sprite_tint: tileset_art.tint,
            construction: None,
            scaffolds: None,
            addon_art: BTreeMap::new(),
            addon_models: BTreeMap::new(),
            ammo: None,
            addons: true,
            addon_ms: None,
            runner,
            terrain: (u32::MAX, TerrainMesh::default()),
            trees: true,
            tree_fog: true,
            tree_pixels: TreePixels::Ground,
            leaves: Leaves::Alpha,
            silhouettes: Silhouettes::Drawn,
            tree_cull: TREE_CULL,
            tilt: Tilt::Target,
            blend: Blend::Current,
            last: Vec::new(),
            cats: install_art.cats.clone(),
            eased: BTreeMap::new(),
            tree_art: tileset_art.tree_art.clone(),
            ground: tileset_art.ground.clone(),
            ground_patch,
            debug_ground: false,
            debug_lines: false,
            land_light: true,
            deep_corners: true,
            faded_hdr: true,
            land_hdr: false,
            surf_hdr: true,
            border_hdr: true,
            band_hdr: true,
            objects_under_water: true,
            herd_lit: true,
            hidden: Vec::new(),
            coral_lit: false,
            mountain_light: true,
            drawn: (u32::MAX, TerrainMesh::default(), Vec::new(), Vec::new()),
            ramp: None,
            screen_camera: None,
            laid_ramp: None,
            screen_layers: (None, None),
            patch_version: 0,
            surf_version: 0,
            build_types: install_art.build_types.clone(),
            weathering: true,
            weathering_shift: (0, 0),
            corpses: true,
            corpse_shift: (0, 0),
            fires: true,
            fire_slots: BTreeMap::new(),
            particle_art: None,
            band_alphas: Default::default(),
            particles_given: None,
            dust_given: None,
            weather_mips: tileset_art.weather_mips.clone(),
            weather_laid: (-1, false, (0, 0), Vec::new()),
            farm_underlays: tileset_art.farm_underlays.clone(),
            farm_laid: (-1, (Vec::new(), Vec::new()), true),
            land_nl: (0, Vec::new()),
            wheat_art: tileset_art.wheat_art.clone(),
            farms: (true, true),
            land_oil: (None, false),
            roads: true,
            roads_shift: (0, 0),
            early_roads: true,
            plate_lays: PLATE_LAYS,
            #[cfg(test)]
            road_pick: None,
            road_art,
            roads_laid: (-1, false, (0, 0), false, Vec::new()),
            borders: true,
            borders_shift: (0, 0),
            borders_laid: (Vec::new(), false, (0, 0), false),
            edge: true,
            edge_art: tileset_art.edge_art.clone(),
            minimap_colors: tileset_art.minimap_colors,
            fog: None,
            console: CONSOLE,
            fog_ramp: tileset_art.fog_ramp.clone(),
            fog_laid: None,
            fog_read: std::sync::Mutex::new(None),
            fog_version: 0,
            edge_laid: None,
            surf: true,
            surf_art,
            surf_laid: (-1, false),
        })
    }

    /// **Does the console see everything?** (items 4601, 5543, 5556,
    /// `docs/CLIENT_INPUT.md` §126.1): `semaphore[0] & 0x42`, the display
    /// reveal ([`World::fog`] `None`) or the decided game, or the console's
    /// player out of it (`Player::is_over@0043e220`; a tournament, which
    /// closes that arm, is not carried). `WorldMap::render_fog@008cc1f0`
    /// draws nothing then, and `render_blips@008cc700` skips each
    /// `is_seen`.
    pub fn sees_all(&self) -> bool {
        let leaders = &self.runner.sim().leaders;
        let out = leaders.defeated.get(usize::from(self.console));
        self.fog.is_none() || leaders.victory_checked || out.is_some_and(|&d| d)
    }

    /// Step the game to `frame` (the dump's `FRAME frame`).
    /// [`World::fog`]'s plane this frame ([`sim::Sim::observe_fog`]), or
    /// `None` with no fog drawn.
    pub fn fog_plane(&self) -> Option<Vec<u8>> {
        let who = self.fog.filter(|_| !self.sees_all())?;
        let frame = self.runner.frame();
        let mut read = self.fog_read.lock().unwrap();
        if let Some((f, p, plane)) = read.as_ref()
            && (*f, *p) == (frame, who)
        {
            return Some(plane.clone());
        }
        let plane = self.runner.sim().observe_fog(who)?;
        *read = Some((frame, who, plane.clone()));
        Some(plane)
    }

    /// **The main view's fog mesh** (item 4624, [`crate::minimap::fog::mesh`])
    /// and its version, laid again when the plane or the terrain moves;
    /// `None` with no fog drawn or no ramp read.
    pub fn fog_mesh(&mut self) -> Option<(std::sync::Arc<TexturedMesh>, u32)> {
        let plane = self.fog_plane()?;
        let ramp = self.fog_ramp.clone()?;
        let version = self.runner.terrain().version;
        if let Some((v, p, m)) = &self.fog_laid
            && *v == version
            && *p == plane
        {
            return Some((m.clone(), self.fog_version));
        }
        let t = self.runner.terrain();
        let cells = (t.width, t.height);
        let mesh = crate::minimap::fog::mesh(self.terrain(), cells, &plane, &ramp)?;
        let mesh = std::sync::Arc::new(mesh);
        self.fog_laid = Some((version, plane, mesh.clone()));
        self.fog_version = self.fog_version.wrapping_add(1);
        Some((mesh, self.fog_version))
    }

    /// The ground art's `(tileset, World.seed)`, as the transition patch
    /// holds them: what a test checks a built start's ground against.
    #[cfg(test)]
    pub fn ground_art(&self) -> Option<(&str, u32)> {
        let p = self.ground_patch.as_ref()?;
        Some((p.tileset.as_str(), p.seed))
    }

    /// Advance one live simulation tick from the interactive window. When
    /// `capture_last` is true, snapshots the pre-step figure positions sorted
    /// by `(who, o, figure)` so [`Blend::Fraction`] can interpolate smoothly
    /// at display refresh rate.
    pub fn step_live(&mut self, capture_last: bool) {
        if capture_last {
            let mut last = placed(&self.runner.scene(None));
            last.sort_by_key(crate::playfeel::figure_key);
            self.last = last;
        }
        self.runner.step();
    }

    pub fn run_to(&mut self, frame: i64) {
        while self.runner.frame() < frame {
            if self.runner.frame() + 1 == frame {
                self.last = placed(&self.runner.scene(None));
            }
            self.runner.step();
            if self.runner.frame() >= EASE_FROM {
                self.ease();
            }
        }
        // **The pings' entries** (item 4605): the sim's alert stream at the
        // nominal clock, one `graphic_tick` a frame (66 ms each at play
        // speed, `Game::loop_render`'s `0x42`). A capture's own clock is
        // the caller's to lay over it.
        let alerts = self.runner.sim().observe_alerts(0);
        let now = self.runner.frame() as i32;
        self.pings = crate::minimap::pings::Live {
            entries: crate::minimap::pings::entries(&alerts, self.console, &|f| f as i32),
            tick: now,
        };
    }

    /// Whether a unit of type `ty` leans to the ground.
    fn tilts(&self, ty: Option<usize>) -> bool {
        ty.and_then(|t| self.cats.get(t))
            .is_some_and(|c| TILTED_CATS.contains(c))
    }

    /// One draw of `GuyData::find_slope_normal` for every tracked figure.
    fn ease(&mut self) {
        let scene = self.runner.scene(None);
        let mut eased = std::mem::take(&mut self.eased);
        for u in scene.units.iter().filter(|u| self.tilts(u.ty)) {
            for (k, f) in u.figures.iter().enumerate() {
                let (_, n) = self.slope_normal(f.pos.x, f.pos.y);
                let last = eased
                    .entry((u.id.who, u.id.o, k as u16))
                    .or_insert(render::slope::UNSET);
                render::slope::ease(last, render::slope::target(n));
            }
        }
        self.eased = eased;
    }

    /// The normal a figure is drawn tilted to under [`World::tilt`], or
    /// `None` when it is drawn level.
    fn tilt_normal(&self, key: (u8, i16, u16), at: [i32; 3]) -> Option<[f32; 3]> {
        let n = match self.tilt {
            Tilt::Level => return None,
            Tilt::Target => {
                let mut n = render::slope::UNSET;
                let (_, w) = self.slope_normal(at[0], at[1]);
                render::slope::ease(&mut n, render::slope::target(w));
                n
            }
            Tilt::Eased => *self.eased.get(&key)?,
        };
        (n[2] < render::slope::LEVEL_Z).then_some(n)
    }

    /// The scene's buildings as the draw list takes them, each with its
    /// piece and foundation resolved (item 4398: the selected building's
    /// outline reads its foundation's `back`; item 4401 draws it).
    pub fn placed_buildings(&self) -> Vec<PlacedBuilding> {
        placed_buildings(&self.runner.scene(None), &self.look, &self.tribes)
    }

    /// The heightfield's triangles, rebuilt when the door's terrain version
    /// moves.
    pub fn terrain(&mut self) -> &TerrainMesh {
        let t = self.runner.terrain();
        if t.version != self.terrain.0 || self.terrain.1.positions.is_empty() {
            let field = Heightfield {
                width: t.width,
                height: t.height,
                corners: &t.corners,
            };
            let mountains: Vec<(i32, i32)> =
                t.mountains.iter().flatten().map(|p| (p.x, p.y)).collect();
            self.terrain = (t.version, TerrainMesh::build(&field, &t.land, &mountains));
        }
        &self.terrain.1
    }

    /// **The screen the ground is drawn on** (item 4178): `camera` on a
    /// `size` screen, whose [`crate::ground::ScreenRamp`] the water's colour
    /// and the floor's grey follow, as `modify_water` and
    /// `modify_ocean_floor` lay them each frame.
    pub fn set_screen(&mut self, camera: &render::Camera, size: (u32, u32)) {
        self.ramp = Some(crate::ground::ScreenRamp::of(camera, size));
        self.screen_camera = Some((*camera, size));
    }

    /// The version of [`World::drawn_terrain`]'s patches (item 4178): it
    /// moves when the screen's ramp lays them again, the terrain unmoved.
    pub fn patch_version(&self) -> u32 {
        self.patch_version
    }

    /// The surf's version (item 4239): when it alone moves, the GPU
    /// uploads the surf's lists again and keeps every other patch.
    pub fn surf_version(&self) -> u32 {
        self.surf_version
    }

    /// **What the client draws of the terrain** (item 4127): the
    /// heightfield without the `BASELAND` tiles the ground's base layer
    /// textures, and those tiles as one [`TexturedMesh`] per texture, keyed
    /// by the negative piece `-1 - index` into
    /// [`crate::ground::GroundTextures::flat`]. Under
    /// [`World::debug_ground`], or where the textures do not read, the whole
    /// heightfield in its debug colours and no textured tile.
    /// [`World::terrain`] stays the whole heightfield the readers take.
    /// Item 4139: and the transition patch, our own choice on our own
    /// cells, as one [`PatchMesh`] per (patch's base, alpha), drawn after
    /// the base.
    /// Turn [`World::land_light`] on or off; the ground is laid again.
    pub fn set_land_light(&mut self, on: bool) {
        if self.land_light != on {
            self.land_light = on;
            self.drawn.1.positions.clear();
            self.drawn.2.clear();
            self.drawn.3.clear();
        }
    }

    /// Turn [`World::deep_corners`] on or off; the ground is laid again.
    #[cfg(test)]
    pub fn set_deep_corners(&mut self, on: bool) {
        if self.deep_corners != on {
            self.deep_corners = on;
            self.drawn.1.positions.clear();
            self.drawn.2.clear();
            self.drawn.3.clear();
        }
    }

    /// [`World::land_hdr`]: read by the GPU's ground passes each frame.
    pub fn land_hdr(&self) -> bool {
        self.land_hdr
    }

    /// Turn [`World::land_hdr`] on or off.
    #[cfg(test)]
    pub fn set_land_hdr(&mut self, on: bool) {
        self.land_hdr = on;
    }

    /// [`World::coral_lit`].
    pub fn coral_lit(&self) -> bool {
        self.coral_lit
    }

    /// Turn [`World::coral_lit`] on or off; the ground is laid again.
    pub fn set_coral_lit(&mut self, on: bool) {
        if self.coral_lit != on {
            self.coral_lit = on;
            self.drawn.1.positions.clear();
            self.drawn.2.clear();
            self.drawn.3.clear();
        }
    }

    /// Turn [`World::faded_hdr`] on or off; the ground is laid again.
    #[cfg(test)]
    pub fn set_faded_hdr(&mut self, on: bool) {
        if self.faded_hdr != on {
            self.faded_hdr = on;
            self.drawn.1.positions.clear();
            self.drawn.2.clear();
            self.drawn.3.clear();
        }
    }

    /// Turn [`World::mountain_light`] on or off; the ground is laid again.
    pub fn set_mountain_light(&mut self, on: bool) {
        if self.mountain_light != on {
            self.mountain_light = on;
            self.drawn.1.positions.clear();
            self.drawn.2.clear();
            self.drawn.3.clear();
        }
    }

    pub fn drawn_terrain(&mut self) -> (&TerrainMesh, &[TexturedMesh], &[PatchMesh]) {
        let version = self.runner.terrain().version;
        if self.debug_ground || self.ground.is_none() {
            return (self.terrain(), &[], &[]);
        }
        // Nothing built yet: no debug tile, no textured mesh and no layer.
        // From item 4164 a map can leave no tile in the debug colours, so
        // the debug mesh alone is not the mark (it rebuilt every frame).
        let unbuilt =
            self.drawn.1.positions.is_empty() && self.drawn.2.is_empty() && self.drawn.3.is_empty();
        let oil_shown = self.runner.type_avail(self.console, crate::goods::OIL);
        if self.drawn.0 != version || unbuilt || self.land_oil.1 != oil_shown {
            self.terrain();
            let t = self.runner.terrain();
            let g = self.ground.as_ref().expect("checked above");
            let mountains: std::collections::BTreeSet<(i32, i32)> =
                t.mountains.iter().flatten().map(|p| (p.x, p.y)).collect();
            // Item 4141: with a mountain's own art, the ground is laid
            // beneath it too.
            let none = std::collections::BTreeSet::new();
            let under = if g.mountains.is_some() {
                &none
            } else {
                &mountains
            };
            let base = crate::ground::ground_base(&t, under, &g.textures, &self.terrain.1);
            // Item 4217 (§3.22): each land corner's N·L, from
            // `calculate_norms`' normal on our corners.
            let normals = render::terrain::land_normals(&Heightfield {
                width: t.width,
                height: t.height,
                corners: &t.corners,
            });
            let stride = (t.width * render::terrain::TILES_PER_CELL + 1) as usize;
            let lit = self.land_light;
            // Item 4284 (§3.22, "The ground beneath a range"): a tile under
            // a placed mountain takes the land's own N·L whatever
            // `land_light` says, as the snowcap does: the range's draw
            // fades to its edge over it, and its corners are the range's
            // own heights, where the flat N·L is far from theirs.
            let beneath = |tile: (i32, i32)| under.is_empty() && mountains.contains(&tile);
            let nl_at = |tile: (i32, i32), p: &[f32; 3]| -> f32 {
                if !lit && !beneath(tile) {
                    return LIGHT_FLAT;
                }
                let per = render::terrain::UNITS_PER_TILE as f32;
                let (cx, cy) = ((p[0] / per).round(), (p[1] / per).round());
                if cx < 0.0 || cy < 0.0 {
                    return LIGHT_FLAT;
                }
                normals
                    .get(cy as usize * stride + cx as usize)
                    .map_or(LIGHT_FLAT, |n| render::terrain::land_n_dot_l(*n))
            };
            let textured: std::collections::BTreeSet<(i32, i32)> =
                base.tile.iter().copied().collect();
            let field = Heightfield {
                width: t.width,
                height: t.height,
                corners: &t.corners,
            };
            let placed: Vec<(i32, i32)> = mountains.iter().copied().collect();
            let rest = TerrainMesh::build_except(&field, &t.land, &placed, &|x, y| {
                textured.contains(&(x, y))
            });
            let mut meshes: Vec<TexturedMesh> = g
                .flat
                .iter()
                .enumerate()
                .map(|(k, mips)| TexturedMesh {
                    piece: -1 - k as i32,
                    who: 0,
                    positions: Vec::new(),
                    uvs: Vec::new(),
                    mips: mips.clone(),
                    light: Vec::new(),
                    diffuse: Vec::new(),
                    cut: false,
                })
                .collect();
            // Item 4178 (§3.12): the land pass draws no `OCEAN` tile;
            // `render_ocean_floor` draws the floor there. Item 4227: the
            // second layer is the clamped corner texel. Item 4232: the
            // floor is one layer, its two textures' product
            // ([`crate::ground::floor_product`]), its vertex grey riding the
            // alpha ramp's texcoord, so `fs_floor` takes the stage
            // (`MODULATE2X` under the grey) through the lit branch per pixel.
            let ocean = g.textures.index_land(render::terrain::OCEAN, 0, 0, 0);
            let mut floor = ocean.filter(|&k| k < g.flat.len()).map(|k| {
                let tex = crate::ground::floor_product(&g.flat[k].levels[0]);
                PatchMesh {
                    piece: FLOOR_PIECE,
                    maps: None,
                    positions: Vec::new(),
                    uvs: Vec::new(),
                    alpha_uvs: Vec::new(),
                    mips: std::sync::Arc::new(render::silhouette::Mips::new(tex)),
                    alpha: WATER_ALPHA,
                    alpha_mips: std::sync::Arc::new(crate::ground::water_ramp()),
                    mountain: false,
                    light: Vec::new(),
                }
            });
            let ramp = std::sync::Arc::new(crate::ground::water_ramp());
            let mut fades: BTreeMap<usize, PatchMesh> = BTreeMap::new();
            for (((tri, uv), &k), &tile) in base
                .tris
                .iter()
                .zip(&base.uvs)
                .zip(&base.of)
                .zip(&base.tile)
            {
                if let (Some(f), true) = (floor.as_mut(), Some(k) == ocean) {
                    f.positions.extend_from_slice(tri);
                    // Item 4227: at the first layer's own offset.
                    f.uvs.extend(tri.iter().map(|p| {
                        let (r, o) = (crate::ground::FLOOR_REPEAT, crate::ground::FLOOR_OFFSETS[0]);
                        [p[0] / r + o[0], p[1] / r + o[1]]
                    }));
                    f.alpha_uvs.extend_from_slice(&[[0.5, 0.5]; 3]);
                    continue;
                }
                // Item 4192 (§3.16): every land-pass
                // draw blends at its corners' `light_land_vert` alpha, 255
                // down to −52 and 0 from −271, over the clear colour; a
                // triangle with a corner below −52 leaves the opaque pass
                // for its texture's faded layer.
                let alpha = tri.map(|p| crate::ground::land_alpha(p[2]));
                if alpha.iter().any(|&a| a < 255) {
                    // Item 4310: over black in HDR, keyed apart.
                    let key = if self.faded_hdr {
                        LAND_FADE_ALPHA
                    } else {
                        WATER_ALPHA
                    };
                    let m = fades.entry(k).or_insert_with(|| PatchMesh {
                        piece: -1 - k as i32,
                        maps: None,
                        positions: Vec::new(),
                        uvs: Vec::new(),
                        alpha_uvs: Vec::new(),
                        mips: g.flat[k].clone(),
                        alpha: key,
                        alpha_mips: ramp.clone(),
                        mountain: false,
                        light: Vec::new(),
                    });
                    m.positions.extend_from_slice(tri);
                    m.uvs.extend_from_slice(uv);
                    m.alpha_uvs
                        .extend(alpha.map(|a| [(f32::from(a) + 0.5) / 256.0, 0.5]));
                    m.light.extend(tri.iter().map(|p| nl_at(tile, p)));
                    continue;
                }
                meshes[k].positions.extend_from_slice(tri);
                meshes[k].uvs.extend_from_slice(uv);
                meshes[k].light.extend(tri.iter().map(|p| nl_at(tile, p)));
            }
            meshes.retain(|m| !m.positions.is_empty());
            // Keyed `(texture, alpha, layer)`: layer 1 is the coral
            // `TerrainOut::render` lays over a patch in `oceanindex`'s
            // texture, on its stream, straight after it (item 4200).
            let mut patches: BTreeMap<(usize, usize, u8), PatchMesh> = BTreeMap::new();
            let coral = g
                .textures
                .coral
                .as_ref()
                .map(|c| std::sync::Arc::new(c.clone()));
            let choice = self.ground_patch.as_ref().and_then(|a| {
                let c = crate::ground::our_patches(&t, &a.root, &a.tileset, a.seed, &a.codes)?;
                Some((a, c))
            });
            if let Some((art, choice)) = choice {
                let laid =
                    crate::ground::ground_patch(&t, under, &g.textures, &self.terrain.1, &choice);
                for i in 0..laid.tris.len() {
                    let (k, a) = (laid.of[i], laid.alpha[i]);
                    let (Some(mips), Some(alpha_mips)) = (g.flat.get(k), art.alphas.get(a)) else {
                        continue;
                    };
                    let (tx, ty) = laid.tile[i];
                    let per = render::terrain::TILES_PER_CELL;
                    let c = (ty / per * t.width + tx / per) as usize;
                    let ocean = t.land.get(c) == Some(&render::terrain::OCEAN);
                    for (layer, piece, tex) in [
                        (0u8, -1 - k as i32, Some(mips)),
                        (1, CORAL_PIECE, coral.as_ref()),
                    ] {
                        let Some(tex) = tex.filter(|_| layer == 0 || ocean) else {
                            continue;
                        };
                        let m = patches.entry((k, a, layer)).or_insert_with(|| PatchMesh {
                            piece,
                            maps: None,
                            positions: Vec::new(),
                            uvs: Vec::new(),
                            alpha_uvs: Vec::new(),
                            mips: tex.clone(),
                            alpha: a,
                            alpha_mips: alpha_mips.clone(),
                            mountain: false,
                            light: Vec::new(),
                        });
                        m.positions.extend_from_slice(&laid.tris[i]);
                        m.uvs.extend_from_slice(&laid.uvs[i]);
                        m.alpha_uvs.extend_from_slice(&laid.alpha_uvs[i]);
                        // The coral keeps the flat light: its corners'
                        // colours are the floor's (§3.22).
                        if layer == 0 {
                            m.light
                                .extend(laid.tris[i].iter().map(|p| nl_at((tx, ty), p)));
                        }
                    }
                }
            }
            // Items 4213, 4223: `scene_coral` (draw 131; RENDERER §3.18),
            // the coral on the sand layer's own triangles and texcoords at
            // the complement of its depth alpha, after every transition
            // patch, at the flat light the coral patches keep: where the
            // sand fades out under the water, the coral fades in.
            let coral_layer: Option<PatchMesh> = coral.as_ref().map(|c| {
                let mut m = PatchMesh {
                    piece: CORAL_PIECE,
                    maps: None,
                    positions: Vec::new(),
                    uvs: Vec::new(),
                    alpha_uvs: Vec::new(),
                    mips: c.clone(),
                    alpha: WATER_ALPHA,
                    alpha_mips: ramp.clone(),
                    mountain: false,
                    light: Vec::new(),
                };
                for f in fades.values() {
                    m.positions.extend_from_slice(&f.positions);
                    m.uvs.extend_from_slice(&f.uvs);
                    m.alpha_uvs
                        .extend(f.alpha_uvs.iter().map(|a| [1.0 - a[0], a[1]]));
                    if self.coral_lit {
                        m.light.extend_from_slice(&f.light);
                    }
                }
                m
            });
            // The faded land first: the card draws it in the land pass,
            // before the floor and every transition patch.
            let faded = fades.len();
            let mut patches: Vec<PatchMesh> = fades
                .into_values()
                .chain(patches.into_values())
                .chain(coral_layer.filter(|m| !m.positions.is_empty()))
                .collect();
            let mut layers = (None, None);
            if let Some(f) = floor.filter(|f| !f.positions.is_empty()) {
                layers.1 = Some(faded);
                patches.insert(faded, f);
            }
            // Item 4164: the water over every cell that holds it, at the
            // water's alpha on a linear ramp so the patch's shader takes it
            // unchanged. Item 4178: on the water's own mesh, flat at z 0,
            // `generate_water`'s alpha, and `modify_water`'s colour, the
            // screen's ramp of `OceanVars`' top bytes ([`World::set_screen`]).
            // Item 4312 (§3.24): the goods' underlays, the `Oil` billboard
            // (draws 139–140), after the coral and before the fish and the
            // water, at the camera's sprite scale.
            if let (Some(art), Some((camera, size))) = (g.oil.as_ref(), self.screen_camera) {
                let scales = crate::goods::sprite_scales(&camera, size, self.sprite_zoom.0);
                if let Some(m) = crate::goods::mesh(art, &self.runner.goods(), &t, scales) {
                    patches.push(m);
                }
            }
            let water = crate::ground::water_mesh(&t, &crate::ground::water_grid(&t));
            if !water.tris.is_empty() {
                let mut m = PatchMesh {
                    piece: WATER_PIECE,
                    maps: None,
                    positions: Vec::new(),
                    uvs: Vec::new(),
                    alpha_uvs: Vec::new(),
                    mips: std::sync::Arc::new(crate::ground::water_colour_ramp()),
                    alpha: WATER_ALPHA,
                    alpha_mips: std::sync::Arc::new(crate::ground::water_ramp()),
                    mountain: false,
                    light: Vec::new(),
                };
                for (tri, a) in water.tris.iter().zip(&water.alpha) {
                    m.positions.extend_from_slice(tri);
                    m.uvs.extend_from_slice(&[[0.5, 0.5]; 3]);
                    for a in a {
                        m.alpha_uvs.push([(a + 0.5) / 256.0, 0.5]);
                    }
                }
                layers.0 = Some(patches.len());
                patches.push(m);
            }
            // Item 4319 (§3.24): the land oil's underlays,
            // `render_weathering(0, 3)`'s classes 2 and 3 after the
            // footprint weathering (inserted before them) and before the
            // roads and the mountains.
            if let Some(art) = g.land_oil.as_ref() {
                let runner = &self.runner;
                let built = self.land_oil.0.get_or_insert_with(|| {
                    crate::oil::build(&t, &runner.goods(), &|ty| runner.type_avail_at_load(ty))
                });
                let pool = crate::snowcap::random_map_pool(t.width);
                let (rough, oil) = crate::oil::quads(built, &t, oil_shown, &pool);
                let tiles = (
                    t.width * render::terrain::TILES_PER_CELL,
                    t.height * render::terrain::TILES_PER_CELL,
                );
                // The land's own N·L, as the snowcap's: one material.
                let nl_land = |p: &[f32; 3]| -> f32 {
                    let per = render::terrain::UNITS_PER_TILE as f32;
                    let (cx, cy) = ((p[0] / per).round(), (p[1] / per).round());
                    if cx < 0.0 || cy < 0.0 {
                        return LIGHT_FLAT;
                    }
                    normals
                        .get(cy as usize * stride + cx as usize)
                        .map_or(LIGHT_FLAT, |n| render::terrain::land_n_dot_l(*n))
                };
                let positions = &self.terrain.1.positions;
                for (piece, alpha, mips, quads) in [
                    (LAND_ROUGH_PIECE, LAND_ROUGH_ALPHA, &art.rough, &rough),
                    (LAND_OIL_PIECE, LAND_OIL_ALPHA, &art.oil, &oil),
                ] {
                    if let Some(m) =
                        crate::oil::mesh(piece, alpha, mips, quads, positions, tiles, &nl_land)
                    {
                        patches.push(m);
                    }
                }
            }
            self.land_oil.1 = oil_shown;
            // Item 4141 (§3.10): each template's ring, then its main, after
            // the patch, `render_mountains`'s order.
            if let Some(md) = g.mountains.as_ref() {
                let range = crate::ground::ground_mountain(&t, &md.art, &self.terrain.1);
                // Item 4269 (§3.22): each corner's N·L off the range's own
                // normal; empty, the flat N·L.
                let (range_normals, range_tangents) = if self.mountain_light {
                    range.frame()
                } else {
                    (Vec::new(), Vec::new())
                };
                let mut layers: BTreeMap<(usize, usize), PatchMesh> = BTreeMap::new();
                for i in 0..range.tris.len() {
                    let k = range.template[i];
                    let Some(Some([main, ring])) = md.alphas.get(k) else {
                        continue;
                    };
                    for (layer, (piece, mips, alpha_mips)) in [
                        (MOUNTAIN_PIECE - 1, &md.blend, ring),
                        (MOUNTAIN_PIECE, &md.plain, main),
                    ]
                    .into_iter()
                    .enumerate()
                    {
                        let m = layers.entry((k, layer)).or_insert_with(|| PatchMesh {
                            piece,
                            maps: None,
                            positions: Vec::new(),
                            uvs: Vec::new(),
                            alpha_uvs: Vec::new(),
                            mips: mips.clone(),
                            alpha: MOUNTAIN_ALPHA + 2 * k + 1 - layer,
                            alpha_mips: alpha_mips.clone(),
                            mountain: true,
                            light: Vec::new(),
                        });
                        m.positions.extend_from_slice(&range.tris[i]);
                        if let Some(n) = range_normals.get(i) {
                            m.light
                                .extend(n.iter().map(|n| render::terrain::land_n_dot_l(*n)));
                            // Item 4278: the main pass binds `mountain_mtrl`
                            // to stage 2; the ring's stage 2 is unread.
                            if let (1, Some(mtrl), Some(t)) =
                                (layer, md.mtrl.as_ref(), range_tangents.get(i))
                            {
                                let maps = m.maps.get_or_insert_with(|| MountainMaps {
                                    mtrl: mtrl.clone(),
                                    frame: Vec::new(),
                                });
                                maps.frame.extend((0..3).map(|v| [n[v], t[v]]));
                            }
                        }
                        for px in range.uvs[i] {
                            m.uvs.push([px[0] / 16.0, px[1] / 16.0]);
                            m.alpha_uvs.push(md.art.alpha_uv(k, px));
                        }
                    }
                }
                patches.extend(layers.into_values());
                // Item 4275 (§3.10): the snowcap underlay,
                // `render_weathering(4, 4)` after the mountains.
                if let Some(sc) = md.snowcap.as_ref() {
                    let pool = crate::snowcap::random_map_pool(t.width);
                    let laid = sc.patches(&md.art.ranges(&t), t.width, &pool);
                    let tiles = (
                        t.width * render::terrain::TILES_PER_CELL,
                        t.height * render::terrain::TILES_PER_CELL,
                    );
                    // The land's own N·L whatever `land_light` says: the
                    // packet's colours are `light_vert`'s on every corner.
                    let nl_land = |p: &[f32; 3]| -> f32 {
                        let per = render::terrain::UNITS_PER_TILE as f32;
                        let (cx, cy) = ((p[0] / per).round(), (p[1] / per).round());
                        if cx < 0.0 || cy < 0.0 {
                            return LIGHT_FLAT;
                        }
                        normals
                            .get(cy as usize * stride + cx as usize)
                            .map_or(LIGHT_FLAT, |n| render::terrain::land_n_dot_l(*n))
                    };
                    if let Some(m) =
                        crate::snowcap::mesh(sc, &laid, &self.terrain.1.positions, tiles, &nl_land)
                    {
                        patches.push(m);
                    }
                }
            }
            // Item 4650: the land's N·L the farms' underlays take.
            self.land_nl = (
                stride,
                normals
                    .iter()
                    .map(|n| render::terrain::land_n_dot_l(*n))
                    .collect(),
            );
            self.farm_laid = (-1, (Vec::new(), Vec::new()), true);
            self.drawn = (version, rest, meshes, patches);
            self.screen_layers = layers;
            self.laid_ramp = None;
            self.weather_laid = (-1, false, (0, 0), Vec::new());
            self.roads_laid = (-1, false, (0, 0), false, Vec::new());
            self.borders_laid = (Vec::new(), false, (0, 0), false);
            self.edge_laid = None;
            self.surf_laid = (-1, false);
        }
        // Item 4190 (§3.17): the footprint weathering, laid again when the
        // frame or its switches move, after the land's patches and the
        // water and before the first mountain layer — the card's order is
        // the weathering, the roads, the shadows, the mountains.
        let frame = self.runner.frame();
        let key = (frame, self.weathering, self.weathering_shift);
        if (
            self.weather_laid.0,
            self.weather_laid.1,
            self.weather_laid.2,
        ) != key
        {
            let want = if self.weathering && self.weather_mips.is_some() {
                self.weather_footprints()
            } else {
                Vec::new()
            };
            if want != self.weather_laid.3 {
                self.drawn.3.retain(|m| m.piece != WEATHER_PIECE);
                if let Some(m) = self.weather_mesh(&want) {
                    // Item 4319: before the land oil's underlays too, which
                    // `render_weathering(0, 3)` draws after it; item 4650:
                    // and before the farms'.
                    let at = self
                        .drawn
                        .3
                        .iter()
                        .position(|p| {
                            p.mountain || is_land_oil(p.piece) || is_farm_underlay(p.piece)
                        })
                        .unwrap_or(self.drawn.3.len());
                    self.drawn.3.insert(at, m);
                }
                self.patch_version = self.patch_version.wrapping_add(1);
            }
            self.weather_laid = (key.0, key.1, key.2, want);
        }
        // Item 4650 (§6.1): the farms' underlays, `render_weathering(0, 3)`'s
        // classes 0 and 1, after the footprint weathering and before the
        // land oil's classes 2 and 3, laid again when the frame moves.
        if (self.farm_laid.0, self.farm_laid.2) != (frame, self.farms.0) {
            let want = match (&self.farm_underlays, self.farms.0) {
                (Some(_), true) => crate::farms::underlay_quads(&self.runner.scene(None).buildings),
                _ => (Vec::new(), Vec::new()),
            };
            if want != self.farm_laid.1 {
                self.drawn.3.retain(|m| !is_farm_underlay(m.piece));
                let meshes = self.farm_meshes(&want);
                let at = self
                    .drawn
                    .3
                    .iter()
                    .position(|p| p.mountain || is_land_oil(p.piece))
                    .unwrap_or(self.drawn.3.len());
                for (k, m) in meshes.into_iter().enumerate() {
                    self.drawn.3.insert(at + k, m);
                }
                self.patch_version = self.patch_version.wrapping_add(1);
            }
            self.farm_laid = (frame, want, self.farms.0);
        }
        // Item 4199 (§3.19): the roads, after the weathering and before the
        // first mountain layer, laid again when the frame or a switch moves.
        // Item 4653 (§6.2): the plates first, as `RoadsOut::render` walks
        // its helpers by `page · 3 + bucket`.
        let key = (frame, self.roads, self.roads_shift, self.early_roads);
        let laid_key = (
            self.roads_laid.0,
            self.roads_laid.1,
            self.roads_laid.2,
            self.roads_laid.3,
        );
        if laid_key != key {
            let want = if self.roads && self.road_art.is_some() {
                self.road_pieces()
            } else {
                Vec::new()
            };
            if want != self.roads_laid.4 {
                self.drawn
                    .3
                    .retain(|m| m.piece != ROAD_PIECE && m.piece != PLATE_PIECE);
                let at = self
                    .drawn
                    .3
                    .iter()
                    .position(|p| p.mountain)
                    .unwrap_or(self.drawn.3.len());
                let meshes: Vec<PatchMesh> = [PLATE_BUCKET, ROAD_BUCKET]
                    .into_iter()
                    .filter_map(|b| {
                        let of: Vec<crate::roads::Laid> = want
                            .iter()
                            .filter(|(k, _)| *k == b)
                            .map(|(_, l)| *l)
                            .collect();
                        self.road_mesh(&of, b == PLATE_BUCKET)
                    })
                    .collect();
                for (k, m) in meshes.into_iter().enumerate() {
                    self.drawn.3.insert(at + k, m);
                }
                self.patch_version = self.patch_version.wrapping_add(1);
            }
            self.roads_laid = (key.0, key.1, key.2, key.3, want);
        }
        // Item 4306 (§3.29): the national borders, after the roads and
        // before the first mountain layer — `Borders::process_all` draws
        // after the terrain and the roads, before the shadows and the
        // mountains — laid again when an owner or a switch moves: a re-lay
        // re-uploads every patch, so never once a frame, and never on the
        // runner-up claimant's moves, which the territory's version counts.
        let key = (
            self.runner.territory().owner,
            self.borders,
            self.borders_shift,
            self.border_hdr,
        );
        if self.borders_laid != key {
            self.drawn.3.retain(|m| !is_border(m.piece));
            if self.borders {
                let meshes = self.border_meshes();
                // Item 4379: and before the water, as the card's draws 135
                // and 136 come before its 162, so the borders blend in the
                // ground's run, ahead of the shade and the water.
                let at = self
                    .drawn
                    .3
                    .iter()
                    .position(|p| p.mountain || (self.border_hdr && p.piece == WATER_PIECE))
                    .unwrap_or(self.drawn.3.len());
                self.drawn.3.splice(at..at, meshes);
            }
            self.patch_version = self.patch_version.wrapping_add(1);
            self.borders_laid = key;
        }
        // Item 4311 (§3.15): the map's edge border, laid once a terrain and
        // again when its switch moves, before the first mountain layer:
        // opaque and outside the map, its place among the patches moves no
        // pixel the depth test does not already settle.
        if self.edge_laid != Some(self.edge) {
            self.drawn.3.retain(|m| !is_edge(m.piece));
            if self.edge {
                let meshes = self.edge_meshes();
                let at = self
                    .drawn
                    .3
                    .iter()
                    .position(|p| p.mountain)
                    .unwrap_or(self.drawn.3.len());
                self.drawn.3.splice(at..at, meshes);
            }
            self.patch_version = self.patch_version.wrapping_add(1);
            self.edge_laid = Some(self.edge);
        }
        // Item 4239 (§3.27): the surf, after the water (the card's draws
        // 163 to 169 follow the water's 162), laid again each frame.
        let key = (frame, self.surf);
        if self.surf_laid != key {
            self.drawn.3.retain(|m| !is_surf(m.piece));
            if let Some(art) = self.surf_art.as_mut().filter(|_| self.surf) {
                let t = art
                    .layer
                    .needs_terrain(frame)
                    .then(|| self.runner.terrain());
                let lists = art.layer.lists_at(frame, t.as_ref());
                let at = self
                    .drawn
                    .3
                    .iter()
                    .position(|p| p.piece == WATER_PIECE)
                    .map_or(self.drawn.3.len(), |w| w + 1);
                let meshes: Vec<PatchMesh> = lists
                    .iter()
                    .enumerate()
                    .filter_map(|(k, l)| surf_mesh(k, l, art.slots[k].as_ref()?))
                    .collect();
                self.drawn.3.splice(at..at, meshes);
            }
            self.surf_version = self.surf_version.wrapping_add(1);
            self.surf_laid = key;
        }
        // Item 4178: the water's colour and the floor's grey follow the
        // screen's ramp; only their texcoords are laid again when it moves.
        let ramp = self.ramp.unwrap_or(crate::ground::ScreenRamp::MIDDLE);
        if self.laid_ramp != Some(ramp) {
            let at = |p: &[f32; 3]| ramp.at(p[0], p[1]);
            if let Some(m) = self.screen_layers.0.and_then(|i| self.drawn.3.get_mut(i)) {
                m.uvs = m
                    .positions
                    .iter()
                    .map(|p| crate::ground::ramp_uv(at(p)))
                    .collect();
            }
            if let Some(m) = self.screen_layers.1.and_then(|i| self.drawn.3.get_mut(i)) {
                m.alpha_uvs = m
                    .positions
                    .iter()
                    .map(|p| {
                        crate::ground::ramp_uv(f32::from(crate::ground::floor_grey(at(p))) / 255.0)
                    })
                    .collect();
            }
            // Item 4296 (§3.27, "The beach below the waterline"): a lit land
            // layer's deep corner takes the floor's grey plus
            // `trans_bright` as its vertex colour, at its own N·L.
            if self.land_light && self.deep_corners {
                for m in self.drawn.3.iter_mut().filter(|m| {
                    ((MOUNTAIN_PIECE + 1..0).contains(&m.piece) || m.piece == CORAL_PIECE)
                        && !m.mountain
                        && m.light.len() == m.positions.len()
                }) {
                    for (l, p) in m.light.iter_mut().zip(&m.positions) {
                        if let Some(g) = crate::ground::deep_grey(&ramp, p) {
                            *l = crate::ground::deep_light(crate::ground::light_nl(*l), g);
                        }
                    }
                }
            }
            self.laid_ramp = Some(ramp);
            self.patch_version = self.patch_version.wrapping_add(1);
        }
        (&self.drawn.1, &self.drawn.2, &self.drawn.3)
    }

    #[cfg(test)]
    pub fn build_types_for_test(&self) -> &[sim::cities::build::BuildType] {
        &self.build_types
    }

    /// **The frame's footprint weathering** (item 4190, §3.17): every
    /// building's [`crate::weathering::footprint`], moved by
    /// [`World::weathering_shift`] of its own size.
    pub fn weather_footprints(&self) -> Vec<crate::weathering::Footprint> {
        let scene = self.runner.scene(None);
        let (dx, dy) = self.weathering_shift;
        crate::weathering::footprints(&self.build_types, &scene.buildings)
            .into_iter()
            .map(|mut f| {
                f.corner.0 += dx * f.size.0;
                f.corner.1 += dy * f.size.1;
                f
            })
            .collect()
    }

    /// Lay the roads again at the next frame (item 4653's by-half: the
    /// laid key does not carry [`World::road_pick`]).
    #[cfg(test)]
    pub(crate) fn relay_roads(&mut self) {
        self.roads_laid.0 = -1;
    }

    /// **The frame's road pieces** (item 4199, §3.19): every record
    /// [`crate::roads::laid`] lays whose owner's age bucket is
    /// [`ROAD_BUCKET`] and whose piece is on [`ROAD_PAGE`], moved by
    /// [`World::roads_shift`] tiles, each beside its bucket. Item 4653
    /// (§6.2): and [`PLATE_BUCKET`]'s, the plates, while
    /// [`World::early_roads`] is set and their art reads. A cell nobody
    /// holds takes the record's `prev_age`, which the door does not carry;
    /// it lays nothing here.
    pub fn road_pieces(&mut self) -> Vec<(i32, crate::roads::Laid)> {
        if self.road_art.is_none() {
            return Vec::new();
        }
        let t = self.runner.terrain();
        let (w, h) = (t.width, t.height);
        let scene = self.runner.roads();
        let territory = self.runner.territory();
        let leaders = self.runner.scene(None).leaders;
        let (dx, dy) = (self.roads_shift.0 as f32, self.roads_shift.1 as f32);
        #[cfg(test)]
        let pick = self.road_pick.clone();
        #[cfg(not(test))]
        let pick = ();
        let art = self.road_art.as_mut().expect("checked above");
        let plates = self.early_roads && art.plates.is_some();
        let seed = art.seed;
        let frac = art
            .fractal
            .get_or_insert_with(|| sim::mapgen::Fractal::init(w + 1, h + 1, 0, 2, seed));
        let bucket = |x: i32, y: i32| {
            let (cx, cy) = (x.div_euclid(4), y.div_euclid(4));
            let owner = *territory.owner.get((cy * territory.width + cx) as usize)?;
            let who = owner.player()?;
            let l = leaders.iter().find(|l| l.who == who)?;
            crate::roads::age_bucket(l.ages)
        };
        crate::roads::laid(&art.pieces, &scene, |x, y| {
            frac.get_height(x.rem_euclid(w), y.rem_euclid(h))
        })
        .into_iter()
        .map(|l| picked(&pick, &art.pieces, l))
        .filter(|l| art.pieces.pieces[l.elem].page == ROAD_PAGE)
        .filter_map(|l| {
            let b = bucket(l.tile.0, l.tile.1)?;
            (b == ROAD_BUCKET || (plates && b == PLATE_BUCKET)).then_some((b, l))
        })
        .map(|(b, mut l)| {
            l.rect = [
                l.rect[0] + dx,
                l.rect[1] + dy,
                l.rect[2] + dx,
                l.rect[3] + dy,
            ];
            (b, l)
        })
        .collect()
    }

    /// The plates' mesh as the frame lays it (item 4665, §6.2).
    #[cfg(test)]
    pub(crate) fn plate_mesh(&mut self) -> Option<PatchMesh> {
        let laid: Vec<crate::roads::Laid> = self
            .road_pieces()
            .into_iter()
            .filter(|(b, _)| *b == PLATE_BUCKET)
            .map(|(_, l)| l)
            .collect();
        self.road_mesh(&laid, true)
    }

    /// The pieces as one [`PatchMesh`] (item 4199, §3.19): each piece's box
    /// cut at the tile lines inside it, as the packet's vertices stand, each
    /// corner on the ground's own triangle (`TerrainMesh::build`'s `[a, b,
    /// d]`, `[b, c, d]`) and its texcoord the box's bilinear; the texture is
    /// its own alpha. Item 4653 (§6.2): a `plate`'s texture is the tile
    /// page at [`PLATE_PAGE_TILES`] a tile, its alpha `early_road_pieces`
    /// at the piece's texcoords.
    fn road_mesh(&mut self, laid: &[crate::roads::Laid], plate: bool) -> Option<PatchMesh> {
        let art = self.road_art.as_ref()?;
        let (piece, mips, alpha, alpha_mips) = if plate {
            let p = art.plates.as_ref()?;
            (PLATE_PIECE, p.page.clone(), PLATE_ALPHA, p.alpha.clone())
        } else {
            (ROAD_PIECE, art.mips.clone(), ROAD_ALPHA, art.mips.clone())
        };
        let t = self.runner.terrain();
        let field = Heightfield {
            width: t.width,
            height: t.height,
            corners: &t.corners,
        };
        if !field.is_whole() {
            return None;
        }
        let (sx, sy) = field.stride();
        let z = |x: f32, y: f32| {
            let (tx, ty) = (x.floor() as i32, y.floor() as i32);
            let (fx, fy) = (x - tx as f32, y - ty as f32);
            let c = |cx: i32, cy: i32| field.z(cx.clamp(0, sx - 1), cy.clamp(0, sy - 1));
            let (a, b, c4, d) = (c(tx, ty), c(tx + 1, ty), c(tx + 1, ty + 1), c(tx, ty + 1));
            if fx + fy <= 1.0 {
                a + fx * (b - a) + fy * (d - a)
            } else {
                c4 + (1.0 - fx) * (d - c4) + (1.0 - fy) * (b - c4)
            }
        };
        let unit = render::terrain::UNITS_PER_TILE as f32;
        let mut m = PatchMesh {
            piece,
            maps: None,
            positions: Vec::new(),
            uvs: Vec::new(),
            alpha_uvs: Vec::new(),
            mips,
            alpha,
            alpha_mips,
            mountain: false,
            light: Vec::new(),
        };
        let cuts = |a: f32, b: f32| {
            let mut v = vec![a];
            let mut k = a.floor() + 1.0;
            while k < b {
                v.push(k);
                k += 1.0;
            }
            v.push(b);
            v
        };
        let lays = if plate { self.plate_lays } else { 1 };
        for l in laid.iter().flat_map(|l| std::iter::repeat_n(l, lays)) {
            let [x0, y0, x1, y1] = l.rect;
            let [nw, ne, sw, se] = l.uv;
            let uv = |x: f32, y: f32| {
                let (fx, fy) = ((x - x0) / (x1 - x0), (y - y0) / (y1 - y0));
                [0, 1].map(|k| {
                    let top = nw[k] + fx * (ne[k] - nw[k]);
                    let bottom = sw[k] + fx * (se[k] - sw[k]);
                    top + fy * (bottom - top)
                })
            };
            let (xs, ys) = (cuts(x0, x1), cuts(y0, y1));
            for j in 0..ys.len() - 1 {
                for i in 0..xs.len() - 1 {
                    let p = |x: f32, y: f32| [x * unit, y * unit, z(x, y)];
                    let (ax, ay, cx, cy) = (xs[i], ys[j], xs[i + 1], ys[j + 1]);
                    let (pa, pb, pc, pd) = (p(ax, ay), p(cx, ay), p(cx, cy), p(ax, cy));
                    let (ua, ub, uc, ud) = (uv(ax, ay), uv(cx, ay), uv(cx, cy), uv(ax, cy));
                    m.positions.extend_from_slice(&[pa, pb, pd, pb, pc, pd]);
                    m.alpha_uvs.extend_from_slice(&[ua, ub, ud, ub, uc, ud]);
                    if plate {
                        let t = |x: f32, y: f32| [x / PLATE_PAGE_TILES, y / PLATE_PAGE_TILES];
                        let (ta, tb, tc, td) = (t(ax, ay), t(cx, ay), t(cx, cy), t(ax, cy));
                        m.uvs.extend_from_slice(&[ta, tb, td, tb, tc, td]);
                    } else {
                        m.uvs.extend_from_slice(&[ua, ub, ud, ub, uc, ud]);
                    }
                }
            }
        }
        (!m.positions.is_empty()).then_some(m)
    }

    /// **The map's edge border as patch meshes** (item 4311, §3.15):
    /// [`crate::edge::buckets`] on the terrain's heights, under the tinted
    /// `<BORDERTEX>` textures. Empty where they do not read.
    fn edge_meshes(&mut self) -> Vec<PatchMesh> {
        let Some(art) = self.edge_art.as_ref() else {
            return Vec::new();
        };
        let t = self.runner.terrain();
        let field = Heightfield {
            width: t.width,
            height: t.height,
            corners: &t.corners,
        };
        let white = std::sync::Arc::new(render::silhouette::Mips::new(render::tga::Image {
            width: 1,
            height: 1,
            kind: 2,
            bits: 32,
            footer: false,
            rgba: vec![255; 4],
        }));
        art.meshes(&crate::edge::buckets(&field), &white)
    }

    /// **The national borders as patch meshes** (item 4306, §3.29): one a
    /// player, [`crate::borders::band`]'s halves on the ground's heights at
    /// the curve's samples (item 4376: no lift, the chord between, drawn
    /// with the depth test off), the texture the owner's border colour and
    /// the alpha each vertex's off [`border_alpha_mips`].
    pub(crate) fn border_meshes(&mut self) -> Vec<PatchMesh> {
        use crate::borders::{BORDER_ALPHA, BORDER_COLOURS, FADED_ALPHA};
        let t = self.runner.terrain();
        let terr = self.runner.territory();
        let field = Heightfield {
            width: t.width,
            height: t.height,
            corners: &t.corners,
        };
        if !field.is_whole() || terr.width != t.width || terr.height != t.height {
            return Vec::new();
        }
        let (w, h) = (t.width, t.height);
        let (sx, sy) = field.stride();
        let unit = render::terrain::UNITS_PER_TILE as f32;
        let z = |x: f32, y: f32| {
            let (x, y) = (x / unit, y / unit);
            let (tx, ty) = (x.floor() as i32, y.floor() as i32);
            let (fx, fy) = (x - tx as f32, y - ty as f32);
            let c = |cx: i32, cy: i32| field.z(cx.clamp(0, sx - 1), cy.clamp(0, sy - 1));
            let (a, b, c4, d) = (c(tx, ty), c(tx + 1, ty), c(tx + 1, ty + 1), c(tx, ty + 1));
            if fx + fy <= 1.0 {
                a + fx * (b - a) + fy * (d - a)
            } else {
                c4 + (1.0 - fx) * (d - c4) + (1.0 - fy) * (b - c4)
            }
        };
        let ocean = |x: i32, y: i32| {
            let i = (y * w + x) as usize;
            t.flags[i] & sim::world::cell::HALFLAND == 0 && matches!(t.land[i], 1 | 2)
        };
        let (dx, dy) = self.borders_shift;
        let owner: Vec<sim::Owner> = (0..h)
            .flat_map(|y| (0..w).map(move |x| (x, y)))
            .map(|(x, y)| {
                let (ox, oy) = (x - dx, y - dy);
                if ox < 0 || oy < 0 || ox >= w || oy >= h {
                    sim::Owner::None
                } else {
                    terr.owner[(oy * w + ox) as usize]
                }
            })
            .collect();
        let sea: Vec<bool> = (0..h)
            .flat_map(|y| (0..w).map(move |x| (x, y)))
            .map(|(x, y)| ocean(x, y))
            .collect();
        let tiles_wide = w * render::terrain::TILES_PER_CELL;
        let cell = sim::world::UNITS_PER_CELL as f32;
        // `init_border_render`: an end beside the water or past the map,
        // and a vertex over a tile whose `mask & 3` is 2, fade.
        let alpha = |x: f32, y: f32, end: bool| -> u8 {
            if end {
                let (cx, cy) = ((x / cell).round() as i32, (y / cell).round() as i32);
                let open = [(cx - 1, cy - 1), (cx, cy - 1), (cx - 1, cy), (cx, cy)]
                    .into_iter()
                    .any(|(qx, qy)| qx < 0 || qy < 0 || qx >= w || qy >= h || ocean(qx, qy));
                if open {
                    return FADED_ALPHA;
                }
            }
            let (tx, ty) = ((x / unit).floor() as i32, (y / unit).floor() as i32);
            let mask = (tx >= 0 && ty >= 0 && tx < tiles_wide)
                .then(|| t.tiles.get((ty * tiles_wide + tx) as usize))
                .flatten();
            match mask {
                Some(m) if m & 3 != 2 => BORDER_ALPHA,
                _ => FADED_ALPHA,
            }
        };
        let chains = crate::borders::chains(&crate::borders::edges(w, h, &owner, &sea));
        let mut by: BTreeMap<sim::Player, PatchMesh> = BTreeMap::new();
        let alpha_mips = border_alpha_mips();
        for c in &chains {
            for (who, tris) in crate::borders::band(c, &alpha, &z) {
                let m = by.entry(who).or_insert_with(|| {
                    let [r, g, b] = BORDER_COLOURS
                        .get(usize::from(who))
                        .copied()
                        .unwrap_or([255; 3]);
                    PatchMesh {
                        piece: BORDER_PIECE - i32::from(who),
                        maps: None,
                        positions: Vec::new(),
                        uvs: Vec::new(),
                        alpha_uvs: Vec::new(),
                        mips: std::sync::Arc::new(render::silhouette::Mips::new(
                            render::tga::Image {
                                width: 1,
                                height: 1,
                                kind: 2,
                                bits: 32,
                                footer: false,
                                rgba: vec![r, g, b, 255],
                            },
                        )),
                        alpha: BORDER_ALPHA_INDEX,
                        alpha_mips: alpha_mips.clone(),
                        mountain: false,
                        light: Vec::new(),
                    }
                });
                for ([x, y, zz], a) in tris {
                    m.positions.push([x, y, zz]);
                    m.uvs.push([0.5, 0.5]);
                    m.alpha_uvs.push([(f32::from(a) + 0.5) / 256.0, 0.5]);
                }
            }
        }
        by.into_values().collect()
    }

    /// The footprints' tiles as one [`PatchMesh`] (item 4190, §3.17): each
    /// tile on the ground's own corners (`TerrainMesh::build`'s `[a, b, d]`,
    /// `[b, c, d]`, the diagonal `get_indexed_mesh`'s faces cut), set A's
    /// texcoords, and a white alpha — `Modern_Weathering.tga`'s A is 255
    /// throughout and draw 90's stage 1 is disabled. `None` with no tile or
    /// no texture.
    fn weather_mesh(&mut self, feet: &[crate::weathering::Footprint]) -> Option<PatchMesh> {
        use render::terrain::TILES_PER_CELL;
        let mips = self.weather_mips.clone()?;
        let t = self.runner.terrain();
        let (tw, th) = (t.width * TILES_PER_CELL, t.height * TILES_PER_CELL);
        let mesh = &self.terrain().positions;
        if mesh.len() != (tw * th * 6) as usize {
            return None;
        }
        let mut m = PatchMesh {
            piece: WEATHER_PIECE,
            maps: None,
            positions: Vec::new(),
            uvs: Vec::new(),
            alpha_uvs: Vec::new(),
            mips,
            alpha: WEATHER_ALPHA,
            alpha_mips: std::sync::Arc::new(render::silhouette::Mips::new(render::tga::Image {
                width: 1,
                height: 1,
                kind: 2,
                bits: 32,
                footer: false,
                rgba: vec![255, 255, 255, 255],
            })),
            mountain: false,
            light: Vec::new(),
        };
        for f in feet {
            for (x, y) in f.tiles() {
                if !(0..tw).contains(&x) || !(0..th).contains(&y) {
                    continue;
                }
                let i = ((y * tw + x) * 6) as usize;
                let [a, b, c, d] = f.uvs((x, y));
                // `TerrainMesh::build`'s corners: a, b, d, then b, c, d.
                let (pa, pb, pd, pc) = (mesh[i], mesh[i + 1], mesh[i + 2], mesh[i + 4]);
                m.positions.extend_from_slice(&[pa, pb, pd, pb, pc, pd]);
                m.uvs.extend_from_slice(&[a, b, d, b, c, d]);
                m.alpha_uvs.extend_from_slice(&[[0.5, 0.5]; 6]);
            }
        }
        (!m.positions.is_empty()).then_some(m)
    }

    /// **The farms' underlays as patches** (item 4650, §6.1): the `pigfarm`
    /// quads then the `wheatfarm` ones through [`crate::oil::mesh`], on the
    /// ground's own corners with the land's N·L the drawn terrain was built
    /// with.
    fn farm_meshes(
        &self,
        (pig, wheat): &(Vec<crate::oil::Quad>, Vec<crate::oil::Quad>),
    ) -> Vec<PatchMesh> {
        use render::terrain::TILES_PER_CELL;
        let Some(art) = self.farm_underlays.as_ref() else {
            return Vec::new();
        };
        let t = self.runner.terrain();
        let tiles = (t.width * TILES_PER_CELL, t.height * TILES_PER_CELL);
        let (stride, nl) = (&self.land_nl.0, &self.land_nl.1);
        let nl_land = |p: &[f32; 3]| -> f32 {
            let per = render::terrain::UNITS_PER_TILE as f32;
            let (cx, cy) = ((p[0] / per).round(), (p[1] / per).round());
            if cx < 0.0 || cy < 0.0 {
                return LIGHT_FLAT;
            }
            nl.get(cy as usize * stride + cx as usize)
                .copied()
                .unwrap_or(LIGHT_FLAT)
        };
        let positions = &self.terrain.1.positions;
        [
            (FARM_PIG_PIECE, FARM_PIG_ALPHA, &art.pig, pig),
            (FARM_WHEAT_PIECE, FARM_WHEAT_ALPHA, &art.wheat, wheat),
        ]
        .into_iter()
        .filter_map(|(piece, alpha, mips, quads)| {
            crate::oil::mesh(piece, alpha, mips, quads, positions, tiles, &nl_land)
        })
        .collect()
    }

    /// The wheat boxes' art, a test's (item 4650).
    #[cfg(test)]
    pub fn wheat_art(&self) -> Option<&crate::farms::WheatArt> {
        self.wheat_art.as_deref()
    }

    /// **The frame's wheat boxes** (item 4650, §6.1; [`crate::farms::wheat`]),
    /// on the runner's frame; `None` with no art, none to draw, or the
    /// switch off.
    pub fn wheat_mesh(
        &self,
    ) -> Option<(
        crate::farms::WheatMesh,
        std::sync::Arc<render::silhouette::Mips>,
    )> {
        let art = self.wheat_art.as_ref().filter(|_| self.farms.1)?;
        let m = crate::farms::wheat(&self.runner.scene(None).buildings, art, self.runner.frame());
        (!m.positions.is_empty()).then(|| (m, art.mips.clone()))
    }

    /// `WorldData::find_slope_normal@006b5130` at `(x, y)` on our terrain
    /// as it stands now: the three heights it reads and its normal
    /// (`render::slope`, item 4089).
    pub fn slope_normal(&self, x: i32, y: i32) -> ([i32; 3], [f32; 3]) {
        let t = self.runner.terrain();
        let field = Heightfield {
            width: t.width,
            height: t.height,
            corners: &t.corners,
        };
        render::slope::world_normal(&field, x, y)
    }

    /// The tileset's tree models, where they read.
    #[cfg(test)]
    pub fn tree_meshes(&self) -> Option<&TreeMeshes> {
        self.tree_art.as_deref()
    }

    /// Item 4221: tree texture `k` of `tileset` as its file decodes, beside
    /// the one the world draws (tinted at load).
    #[cfg(test)]
    pub fn tree_texture_pair(
        &self,
        tileset: &str,
        k: usize,
    ) -> Option<(render::tga::Image, render::tga::Image)> {
        let drawn = self.tree_art.as_ref()?.textures.get(k)?.clone()?;
        let art = rondata::artdata::tree_art(&self.install, tileset).ok()?;
        let bytes = std::fs::read(resolve_art(&self.root, art.textures.get(k)?)?).ok()?;
        Some((render::tga::decode(&bytes).ok()?, drawn))
    }

    /// **Every tree of the map as it stands now** (item 4080): each forest
    /// cell of the door's `flags`, row-major, five trees a cell, placed and
    /// chosen as `ObjectsOut::sort_trees@00656c70` does
    /// (`render::trees::stand`). The original stands only the visible
    /// cells; a tree off screen draws no pixel, so the client stands them
    /// all.
    pub fn tree_list(&self) -> Vec<render::trees::Tree> {
        let Some(art) = &self.tree_art else {
            return Vec::new();
        };
        let t = self.runner.terrain();
        let field = Heightfield {
            width: t.width,
            height: t.height,
            corners: &t.corners,
        };
        let forest = |x: i32, y: i32| {
            x >= 0
                && y >= 0
                && x < t.width
                && y < t.height
                && t.flags[(y * t.width + x) as usize] & sim::world::cell::FOREST != 0
        };
        let cells = (0..t.height).flat_map(|y| (0..t.width).map(move |x| (x, y)));
        render::trees::stand(&field, forest, cells, art.models.len())
    }

    /// The trees as drawings: each model at rest under
    /// `render::trees::tree_placement`, [`TREE_WHO`] its owner. Empty with
    /// [`World::trees`] off.
    pub fn tree_drawings(&self) -> Vec<Drawing> {
        let Some(art) = self.tree_art.as_ref().filter(|_| self.trees) else {
            return Vec::new();
        };
        self.tree_list()
            .iter()
            .enumerate()
            .filter_map(|(i, t)| {
                let (rest, faces) = art.models.get(t.model)?.as_ref()?;
                let m = render::trees::tree_placement(t.at, art.scale);
                Some(Drawing {
                    who: TREE_WHO,
                    o: i as i16,
                    piece: t.model as i32,
                    building: false,
                    tris: faces
                        .iter()
                        .map(|f| f.map(|k| apply(&m, rest[k as usize])))
                        .collect(),
                    uvs: Vec::new(),
                    normals: Vec::new(),
                })
            })
            .collect()
    }

    /// **The trees' alpha tests**, one beside each of
    /// [`World::tree_drawings`]: each face's texcoords and texture, and the
    /// reference `render_states[9]` holds ([`TREE_ALPHA_REF`]). `None` for a
    /// tree whose texcoords do not read, which is then drawn whole.
    pub fn tree_cuts(&self) -> Vec<Option<render::silhouette::Cut<'_>>> {
        let Some(art) = self.tree_art.as_ref().filter(|_| self.trees) else {
            return Vec::new();
        };
        self.tree_list()
            .iter()
            .filter_map(|t| {
                let (_, faces) = art.models.get(t.model)?.as_ref()?;
                let leaves = art.leaves.get(t.model).and_then(|l| l.as_ref());
                Some(leaves.and_then(|(uvs, textures)| {
                    let uvs = faces
                        .iter()
                        .map(|f| {
                            let at = |k: u16| uvs.get(k as usize).copied();
                            Some([at(f[0])?, at(f[1])?, at(f[2])?])
                        })
                        .collect::<Option<Vec<_>>>()?;
                    Some(render::silhouette::Cut {
                        uvs,
                        image: textures.clone(),
                        images: &art.textures,
                        alpha_ref: TREE_ALPHA_REF,
                        cull: self.tree_cull,
                    })
                }))
            })
            .collect()
    }

    /// **Each tree's diffuse** (item 4670; `docs/RENDERER.md` §6.3), one
    /// beside each of `trees` ([`World::tree_list`]'s):
    /// `RTreeData::adjust_tree_colors@009236f0` (and
    /// `TreeTransformMethod::execute@00921790`, which lays the same grey
    /// when a tree enters the cache) gives a tree `GREY`, or
    /// `DARK_GREY` when `WorldData::is_seen` is false at its fog cell — its
    /// `TCoord` (the place over 192) halved. Under the display reveal, as
    /// with [`World::fog`] `None`, every tree is `GREY`.
    pub fn tree_diffuse(&self, trees: &[render::trees::Tree]) -> Vec<u8> {
        use render::silhouette::{TREE_DIFFUSE, TREE_DIFFUSE_UNSEEN};
        use sim::ids::scale::UNITS_PER_FOG;
        let plane = self.fog_plane().filter(|_| self.tree_fog);
        let Some(plane) = plane else {
            return vec![TREE_DIFFUSE; trees.len()];
        };
        let t = self.runner.terrain();
        let fog = (t.width * 2, t.height * 2);
        trees
            .iter()
            .map(|tree| {
                let fx = (tree.at.0.max(0) / UNITS_PER_FOG).min(fog.0 - 1);
                let fy = (tree.at.1.max(0) / UNITS_PER_FOG).min(fog.1 - 1);
                let level = plane.get((fy * fog.0 + fx) as usize).copied();
                if level == Some(sim::observe::fog::VISIBLE) {
                    TREE_DIFFUSE
                } else {
                    TREE_DIFFUSE_UNSEEN
                }
            })
            .collect()
    }

    /// **The trees as the client draws them** (item 4173; §3.7, "The trees'
    /// own colour"): each face that samples a texture into that texture's
    /// mesh — `piece` the texture's index, `who` [`TREE_WHO`] — for
    /// `client::gpu`'s tree pass, which binds the leaf's texel as
    /// `client::trees::DRAWN` colours it; a face with no texcoords or no
    /// decoded texture into the window's soup, flat green as before.
    pub fn tree_textured(&self, soup: &mut Soup) -> Vec<TexturedMesh> {
        let Some(art) = self.tree_art.as_ref() else {
            return Vec::new();
        };
        let mut by: BTreeMap<usize, TreeFaces> = BTreeMap::new();
        let cuts = self.tree_cuts();
        // One grey a drawing: the trees `tree_drawings` keeps, in its order.
        let trees = self.tree_list();
        let greys: Vec<u8> = trees
            .iter()
            .zip(self.tree_diffuse(&trees))
            .filter(|(t, _)| art.models.get(t.model).is_some_and(Option::is_some))
            .map(|(_, g)| g)
            .collect();
        for ((d, cut), &grey) in self.tree_drawings().iter().zip(&cuts).zip(&greys) {
            for (ti, tri) in d.tris.iter().enumerate() {
                let textured = cut.as_ref().and_then(|c| {
                    let k = *c.image.get(ti)?;
                    art.leaf_mips.get(k)?.as_ref()?;
                    Some((k, *c.uvs.get(ti)?))
                });
                match textured {
                    Some((k, uv)) => {
                        let e = by.entry(k).or_default();
                        e.0.extend(tri);
                        e.1.extend(uv);
                        e.2.extend([grey; 3]);
                    }
                    None => {
                        let lit = shade(*tri);
                        for p in tri {
                            soup.positions.push(*p);
                            soup.colours.push(crate::trees::FLAT_GREEN.map(|v| v * lit));
                        }
                    }
                }
            }
        }
        by.into_iter()
            .filter_map(|(k, (positions, uvs, diffuse))| {
                Some(TexturedMesh {
                    piece: k as i32,
                    who: TREE_WHO,
                    positions,
                    uvs,
                    mips: art.leaf_mips.get(k)?.clone()?,
                    light: Vec::new(),
                    diffuse,
                    cut: false,
                })
            })
            .collect()
    }

    /// **The frame's shadows** (item 4182; `docs/RENDERER.md` §3.7, "The
    /// shadows"): `ObjectsOut::sort_trees`' decal at every tree
    /// [`World::tree_list`] stands, and `GuyOut::draw_shadows`' under every
    /// figure of `list` whose piece names a `<SHADOW>`, at its point with no
    /// `shadow_offset` (the packet's are 0 to 11 units on 31 of run1559b's
    /// 32 guys; not ported) and turned against its drawn degree. Empty with
    /// [`World::shadows`] off.
    pub fn shadows(&self, figures: &[Placed], list: &[Drawn]) -> Vec<Shadow> {
        if !self.shadows {
            return Vec::new();
        }
        self.shadows_of(figures, list, self.unit_shadows)
    }

    /// The frame's decals whether or not they are drawn, the guys' in or
    /// out as `units` says: the row selects with them in.
    pub fn shadows_of(&self, figures: &[Placed], list: &[Drawn], units: bool) -> Vec<Shadow> {
        let mut out = Vec::new();
        if self.trees && self.tree_art.as_ref().is_some_and(|a| a.shadow.is_some()) {
            for t in self.tree_list() {
                out.push(Shadow {
                    decal: render::decal::tree_shadow([t.at.0, t.at.1, t.at.2]),
                    texture: DECAL_PIECE,
                });
            }
        }
        let at_figure: BTreeMap<(u8, i16, u16), &Placed> = figures
            .iter()
            .map(|p| ((p.who, p.o, p.figure), p))
            .collect();
        for d in list.iter().filter(|_| units) {
            let Pose::Figure { figure, facing, .. } = d.pose else {
                continue;
            };
            let Some(p) = at_figure.get(&(d.who, d.o, figure)) else {
                continue;
            };
            let Some(&(w, h, k)) = self.shadow_art.units.get(&d.piece) else {
                continue;
            };
            let degrees = sim::data::pivot::fast_degrees(facing as i32);
            out.push(Shadow {
                decal: render::decal::unit_shadow([p.x, p.y, p.z], w, h, degrees),
                texture: DECAL_PIECE - 1 - k as i32,
            });
        }
        if self.shadow_mirror {
            for s in &mut out {
                s.decal.xoffset = -s.decal.xoffset;
            }
        }
        out
    }

    /// A shadow's texture by its key ([`DECAL_PIECE`]).
    pub fn shadow_texture(&self, key: i32) -> Option<&std::sync::Arc<render::silhouette::Mips>> {
        if key == DECAL_PIECE {
            return self.tree_art.as_ref()?.shadow.as_ref();
        }
        let k = usize::try_from(DECAL_PIECE - 1 - key).ok()?;
        self.shadow_art.textures.get(k)?.as_ref()
    }

    /// [`World::shadows`] as the GPU's decal pass takes them: one mesh a
    /// texture, `piece` its key, in the order the shadows fall.
    pub fn shadow_meshes(&self, shadows: &[Shadow]) -> Vec<TexturedMesh> {
        type Faces = (i32, Vec<[f32; 3]>, Vec<[f32; 2]>);
        let mut by: Vec<Faces> = Vec::new();
        for s in shadows {
            let (p, uv) = s.decal.triangles();
            match by.iter_mut().find(|e| e.0 == s.texture) {
                Some(e) => {
                    e.1.extend(p);
                    e.2.extend(uv);
                }
                None => by.push((s.texture, p.to_vec(), uv.to_vec())),
            }
        }
        by.into_iter()
            .filter_map(|(piece, positions, uvs)| {
                Some(TexturedMesh {
                    piece,
                    who: 0,
                    positions,
                    uvs,
                    mips: self.shadow_texture(piece)?.clone(),
                    light: Vec::new(),
                    diffuse: Vec::new(),
                    cut: false,
                })
            })
            .collect()
    }

    /// **Each figure of `scene` at the point it is drawn**: placed, then
    /// moved by [`Self::blend`], the figures [`Self::draw_list`] draws.
    fn drawn_figures(&self, scene: &sim::observe::Scene) -> Vec<Placed> {
        let mut figures = placed(scene);
        match self.blend {
            Blend::Current => {}
            Blend::Last => {
                for f in figures.iter_mut() {
                    if let Some(p) = self
                        .last
                        .iter()
                        .find(|p| (p.who, p.o, p.figure) == (f.who, f.o, f.figure))
                    {
                        (f.x, f.y, f.z) = (p.x, p.y, p.z);
                    }
                }
            }
            Blend::Fraction(alpha) => {
                crate::playfeel::blend_placed(&mut figures, &self.last, alpha);
            }
        }
        figures
    }

    /// **The scene as drawn** (`docs/PLAY.md` P9, item 5296): each unit's
    /// figures moved to the points [`Self::draw_list`] draws them at, so
    /// what stands on a figure (its selection ring, a gather point's line)
    /// stands on the figure as drawn between ticks rather than a tick
    /// ahead of it. A unit's own point moves with its first figure (ours:
    /// the scene keeps no last point for the unit itself). Buildings are
    /// not blended, so their bars and plates need no move.
    pub fn as_drawn(&self, mut scene: sim::observe::Scene) -> sim::observe::Scene {
        let mut drawn = self.drawn_figures(&scene).into_iter();
        for u in &mut scene.units {
            for (k, f) in u.figures.iter_mut().enumerate() {
                let Some(d) = drawn.next() else { return scene };
                debug_assert_eq!((d.who, d.o, d.figure), (u.id.who, u.id.o, k as u16));
                if k == 0 {
                    u.pos.x += d.x - f.pos.x;
                    u.pos.y += d.y - f.pos.y;
                    u.z += d.z - f.z;
                }
                (f.pos.x, f.pos.y, f.z) = (d.x, d.y, d.z);
            }
        }
        scene
    }

    /// This frame's figures and buildings as the observer sees them: the
    /// placed input and the draw list.
    pub fn draw_list(
        &self,
        camera: &render::Camera,
        screen: &render::Screen,
        size: (i32, i32),
    ) -> (Vec<Placed>, Vec<PlacedBuilding>, Vec<Drawn>) {
        let scene = self.runner.scene(None);
        let figures = self.drawn_figures(&scene);
        let buildings = placed_buildings(&scene, &self.look, &self.tribes);
        let list = render::draw::draw_list(
            &figures,
            &buildings,
            self.look.scaffold_timing(),
            camera,
            screen,
            Some(size),
            None,
        );
        (figures, buildings, list)
    }

    /// **The draw list with the corpses in it** (item 4191, §3.13): each
    /// standing death record as [`crate::dead::corpses`] places it, added
    /// to `figures` and the list made again over both, as
    /// [`Self::draw_list`] makes it. The shadows are taken before, from the
    /// living alone. Off with [`Self::corpses`].
    pub fn with_corpses(
        &self,
        mut figures: Vec<Placed>,
        buildings: &[PlacedBuilding],
        camera: &render::Camera,
        screen: &render::Screen,
        size: (i32, i32),
    ) -> (Vec<Placed>, Vec<Drawn>) {
        if self.corpses {
            let scene = self.runner.scene(None);
            let drawn = scene.frame - i64::from(self.blend == Blend::Last);
            figures.extend(crate::dead::corpses(&scene, drawn, self.corpse_shift));
        }
        let list = render::draw::draw_list(
            &figures,
            buildings,
            self.look.scaffold_timing(),
            camera,
            screen,
            Some(size),
            None,
        );
        (figures, list)
    }

    /// A unit piece's slots and the `.BHa` file each names, as the mesh
    /// loads them (item 4092).
    #[cfg(test)]
    pub(crate) fn unit_slot_files(&self, piece: i32) -> Option<Vec<(i8, String)>> {
        self.unit_models.get(&piece).map(|(_, _, f)| f.clone())
    }

    pub(crate) fn mesh(&mut self, piece: i32, building: bool) -> Option<std::sync::Arc<Mesh>> {
        if let Some(m) = self.meshes.get(&piece) {
            return m.clone();
        }
        let (model, scale, files) = if let Some(e) = keyed(piece, SCAFFOLD_KEY) {
            let s = self.scaffold_art().get(e)?;
            (s.model.clone(), SCAFFOLD_SCALE, Vec::new())
        } else if let Some(a) = self.addon_models.get(&piece) {
            let files = a.anim.iter().map(|f| (0, f.clone())).collect();
            (a.model.clone(), render::fire::BUILD_SCALE, files)
        } else if building {
            let set = std::iter::once(piece).collect();
            let art = build_art(&self.install, &set);
            let z = art.get(&piece)?.as_ref().ok()?.zbuffer.clone();
            (z.unwrap_or_default(), 1.0, Vec::new())
        } else {
            let (m, s, f) = self.unit_models.get(&piece)?.clone();
            (m, s.parse::<f32>().unwrap_or(1.0) * GUY_SCALE, f)
        };
        let root = self.root.clone();
        let read = |rel: &str| resolve_art(&root, rel).and_then(|p| std::fs::read(p).ok());
        let anims: BTreeMap<i8, std::sync::Arc<render::bha::Anim>> = files
            .iter()
            .filter_map(|(slot, f)| {
                let a = render::bha::decode(&read(f)?).ok()?;
                Some((*slot, std::sync::Arc::new(a)))
            })
            .collect();
        let decoded = read(&model).and_then(|b| bh3::decode(&b).ok()).map(|m| {
            std::sync::Arc::new(Mesh {
                rest: rest_pose(&m),
                faces: m.faces.clone(),
                scale,
                model: m,
                anims,
            })
        });
        self.meshes.insert(piece, decoded.clone());
        decoded
    }

    /// A unit piece's `texture=`, decoded once with its levels (item 4099).
    pub fn figure_texture(
        &mut self,
        piece: i32,
    ) -> Option<std::sync::Arc<render::silhouette::Mips>> {
        if let Some(t) = self.figure_textures.get(&piece) {
            return t.clone();
        }
        let name = match keyed(piece, SCAFFOLD_KEY) {
            Some(e) => self.scaffold_art().get(e).map(|s| s.texture.clone()),
            None => self.unit_textures.get(&piece).cloned().or_else(|| {
                self.addon_models
                    .get(&piece)
                    .and_then(|a| a.texture.clone())
            }),
        };
        let decoded = name
            .and_then(|t| resolve_art(&self.root, &t))
            .and_then(|p| std::fs::read(p).ok())
            .and_then(|b| render::tga::decode(&b).ok())
            .map(|i| std::sync::Arc::new(render::silhouette::Mips::new(i)));
        self.figure_textures.insert(piece, decoded.clone());
        decoded
    }

    /// A unit piece's `texture=` as the XML writes it.
    pub fn figure_texture_name(&self, piece: i32) -> Option<&str> {
        self.unit_textures.get(&piece).map(String::as_str)
    }

    /// Whether `piece` is drawn through the card's lit branch
    /// ([`World::herd_lit`], item 4345): the herd's, by its texture.
    pub fn lit_figure(&self, piece: i32) -> bool {
        self.herd_lit
            && self
                .figure_texture_name(piece)
                .is_some_and(|t| t.to_ascii_lowercase().contains("fishherd"))
    }

    /// Item 4117's alternative: `piece` drawn with the install's file
    /// `name` (an XML path, `.\art\x.tga`) in place of its own, or its own
    /// again with `None`. `false` when the file does not resolve or decode.
    #[cfg(test)]
    pub fn swap_figure_texture(&mut self, piece: i32, name: Option<&str>) -> bool {
        self.figure_textures.remove(&piece);
        let Some(name) = name else { return true };
        let decoded = resolve_art(&self.root, name)
            .and_then(|p| std::fs::read(p).ok())
            .and_then(|b| render::tga::decode(&b).ok())
            .map(|i| std::sync::Arc::new(render::silhouette::Mips::new(i)));
        let ok = decoded.is_some();
        self.figure_textures.insert(piece, decoded);
        ok
    }

    /// A building piece's sprite, decoded once.
    /// Item 4438: the owner's sprite, its trim in the owner's building
    /// colour and lit, built once from [`World::sprite_image`].
    pub fn team_sprite(&mut self, piece: i32, who: u8) -> Option<std::sync::Arc<SpriteImage>> {
        let trim = self.team_trim;
        if let Some(s) = self.team_sprites.get(&(piece, who, trim)) {
            return Some(s.clone());
        }
        let base = self.sprite_image(piece)?;
        let mut image = base.image.clone();
        fake_light_sprite(
            &mut image,
            trim.then(|| render::silhouette::team_build(who)),
        );
        let s = std::sync::Arc::new(SpriteImage {
            image,
            offset: base.offset,
            covered: base.covered.clone(),
        });
        self.team_sprites.insert((piece, who, trim), s.clone());
        Some(s)
    }

    /// A building piece's sprite, decoded and tinted once, unlit: its
    /// owner's trim and the light are [`World::team_sprite`]'s.
    pub fn sprite_image(&mut self, piece: i32) -> Option<std::sync::Arc<SpriteImage>> {
        if let Some(s) = self.sprite_images.get(&piece) {
            return s.clone();
        }
        let (texture, offset) = match keyed(piece, FOUNDATION_KEY) {
            Some(slot) => {
                let c = self.construction_art().get(slot);
                (
                    c.map(|c| c.texture.clone()),
                    c.map_or((0, 0), |c| c.sprite_offset),
                )
            }
            None => {
                let set = std::iter::once(piece).collect();
                let art = build_art(&self.install, &set);
                let a = art.get(&piece).and_then(|a| a.as_ref().ok());
                (
                    a.map(|a| a.texture.clone()),
                    a.map_or((0, 0), |a| a.sprite_offset),
                )
            }
        };
        let decoded = texture.and_then(|texture| {
            let bytes = std::fs::read(resolve_art(&self.root, &texture)?).ok()?;
            let mut image = render::tga::decode(&bytes).ok()?;
            // Item 4286 (§3.28): `init_build_data@008f2f20` sets the
            // piece's `TintColor` to `GraphicPieces::tint_color`, which
            // `TileSet::load_tileset@0087b020` copies from the tileset (18,
            // 18, 0 on run1559b's, run1564's and run1570's packets);
            // `SpriteMethod::load@0091cce0` hands it to
            // `SpritePacket::set_sprite@009171c0`, which sets it on the
            // sprite's `ImageIO` before the load tints each row.
            image.tint(self.sprite_tint);
            let covered = image
                .rgba
                .as_chunks::<4>()
                .0
                .iter()
                .map(|p| p[3] >= 128)
                .collect();
            Some(std::sync::Arc::new(SpriteImage {
                image,
                offset,
                covered,
            }))
        });
        self.sprite_images.insert(piece, decoded.clone());
        decoded
    }

    /// The `<CONSTRUCTION>` entries, read once (item 4163).
    fn construction_art(&mut self) -> &[ConstructionArt] {
        self.construction
            .get_or_insert_with(|| construction_art(&self.install))
    }

    /// The `<SCAFFOLD>` entries, read once (item 4163).
    fn scaffold_art(&mut self) -> &[ScaffoldArt] {
        self.scaffolds
            .get_or_insert_with(|| scaffold_art(&self.install))
    }

    /// Whether a building's entry is drawn as its sprite: sprites on, not a
    /// type `WallOut::draw` draws as a model at the point, and a sprite
    /// that decodes.
    fn sprite_drawn(&mut self, piece: i32, type_index: i32) -> bool {
        self.sprites
            && !MODELS_AT_THE_POINT.contains(&type_index)
            && self.sprite_image(piece).is_some()
    }

    /// Every building the list draws as its sprite, at `zoom_distance`
    /// (item 4076): the image at `render::draw::sprite_at` of the entry's
    /// anchor, at the entry's depth.
    pub fn sprite_drawings(
        &mut self,
        buildings: &[PlacedBuilding],
        list: &[Drawn],
        zoom_distance: f32,
    ) -> Vec<SpriteDrawing> {
        let at_building: BTreeMap<(u8, i16), &PlacedBuilding> =
            buildings.iter().map(|b| ((b.who, b.o), b)).collect();
        let mut out = Vec::new();
        for d in list {
            // A foundation is its `<CONSTRUCTION>` slot's sprite at its own
            // anchor (item 4163): `draw_build`, as a building's.
            let piece = match d.pose {
                Pose::Building { .. } => {
                    let Some(b) = at_building.get(&(d.who, d.o)) else {
                        continue;
                    };
                    if !self.sprite_drawn(d.piece, b.type_index) {
                        continue;
                    }
                    d.piece
                }
                Pose::Foundation { slot, .. } if self.sprites => foundation_key(slot),
                _ => continue,
            };
            let Some(image) = self.team_sprite(piece, d.who) else {
                continue;
            };
            let at = sprite_at(
                d.anchor,
                image.offset,
                self.sprite_zoom.0,
                self.sprite_zoom.1,
                zoom_distance,
            );
            out.push(SpriteDrawing {
                who: d.who,
                o: d.o,
                piece,
                at,
                depth: d.depth,
                image,
            });
        }
        out
    }

    /// Every drawn figure's and building's mesh, placed in world space: one
    /// entry a draw-list entry the client draws, its owner, whether it is a
    /// building, and its triangles.
    pub fn objects(
        &mut self,
        figures: &[Placed],
        buildings: &[PlacedBuilding],
        list: &[Drawn],
    ) -> Vec<Drawing> {
        let at_figure: BTreeMap<(u8, i16, u16), &Placed> = figures
            .iter()
            .map(|p| ((p.who, p.o, p.figure), p))
            .collect();
        let at_building: BTreeMap<(u8, i16), &PlacedBuilding> =
            buildings.iter().map(|b| ((b.who, b.o), b)).collect();
        let tilted: std::collections::BTreeSet<(u8, i16)> = if self.tilt == Tilt::Level {
            Default::default()
        } else {
            self.runner
                .scene(None)
                .units
                .iter()
                .filter(|u| self.tilts(u.ty))
                .map(|u| (u.id.who, u.id.o))
                .collect()
        };
        let mut out = Vec::new();
        for d in list {
            let mut figure_key = None;
            let mut scaffold = None;
            let mut piece = d.piece;
            let (point, facing, building, clock) = match d.pose {
                Pose::Figure { figure, facing, .. } => {
                    let Some(p) = at_figure.get(&(d.who, d.o, figure)) else {
                        continue;
                    };
                    figure_key = Some((d.who, d.o, figure));
                    ([p.x, p.y, p.z], facing, false, Some((p.slot, p.frame)))
                }
                Pose::Building { .. } => {
                    let Some(b) = at_building.get(&(d.who, d.o)) else {
                        continue;
                    };
                    if self.sprite_drawn(d.piece, b.type_index) {
                        continue;
                    }
                    let (x, y, z) = b.anchor_point();
                    ([x, y, z], 0, true, None)
                }
                // The wheat field is a mesh `FarmsOut::draw` builds, not a
                // piece; the client does not build it yet (item 4048).
                Pose::Field { .. } => continue,
                // The foundation is a `<CONSTRUCTION>` sprite
                // ([`World::sprite_drawings`], item 4163).
                Pose::Foundation { .. } => continue,
                // A scaffold piece is its `<SCAFFOLD>` element's model at
                // the slot's point and angle (item 4163), part of the
                // building: no figure's silhouette.
                Pose::Scaffold {
                    index,
                    element,
                    angle,
                    ..
                } => {
                    let Some(b) = at_building.get(&(d.who, d.o)) else {
                        continue;
                    };
                    let Some(p) = b
                        .scaffold(self.look.scaffold_timing())
                        .into_iter()
                        .find(|p| p.index == index)
                    else {
                        continue;
                    };
                    scaffold = Some(angle);
                    piece = scaffold_key(element);
                    let (x, y, z) = p.point;
                    ([x, y, z], 0, true, None)
                }
            };
            let lit = !building && self.lit_figure(piece);
            let Some(mesh) = self.mesh(piece, building) else {
                continue;
            };
            let m = if let Some(angle) = scaffold {
                guy_placement(point, angle, mesh.scale)
            } else if building {
                placement(point, facing, mesh.scale)
            } else {
                let drawn = sim::data::pivot::release_rotation(sim::movement::Angle(facing as i32));
                let lean = figure_key
                    .filter(|k| tilted.contains(&(k.0, k.1)))
                    .and_then(|k| self.tilt_normal(k, point));
                match lean {
                    // `GuyOut::draw`'s `misc_rot`, composed before the
                    // facing (`render::slope`).
                    Some(n) => render::slope::tilted_placement(
                        point,
                        drawn,
                        mesh.scale,
                        Some(render::slope::misc_rot(n, drawn)),
                    ),
                    None => guy_placement(point, drawn, mesh.scale),
                }
            };
            let pose = clock
                .filter(|_| self.pose)
                .and_then(|(slot, t)| mesh.anims.get(&slot).map(|a| (a, t)))
                .map(|(a, t)| posed(&mesh.model, a, anim_ms(t, a)));
            let verts = pose.as_ref().unwrap_or(&mesh.rest);
            let tris = mesh
                .faces
                .iter()
                .map(|f| f.map(|i| apply(&m, verts[i as usize])))
                .collect();
            // Each corner's `id 4` texcoord, one a vertex (item 4099); a
            // scaffold's too (item 4163).
            let uvs = if (building && scaffold.is_none())
                || mesh.model.texcoords.len() != mesh.model.verts.len()
            {
                Vec::new()
            } else {
                mesh.faces
                    .iter()
                    .map(|f| f.map(|i| mesh.model.texcoords[i as usize]))
                    .collect()
            };
            // The stored normals through the same map (item 4122): each
            // vertex moved by its normal, posed and placed, less the vertex
            // posed and placed — the linear part alone.
            let normals = if !(cfg!(test) || lit)
                || building
                || mesh.model.normals.len() != mesh.model.verts.len()
            {
                Vec::new()
            } else {
                let mut tipped = mesh.model.clone();
                for (v, n) in tipped.verts.iter_mut().zip(&mesh.model.normals) {
                    *v = [v[0] + n[0], v[1] + n[1], v[2] + n[2]];
                }
                let tips = match clock
                    .filter(|_| self.pose)
                    .and_then(|(slot, t)| mesh.anims.get(&slot).map(|a| (a, t)))
                {
                    Some((a, t)) => posed(&tipped, a, anim_ms(t, a)),
                    None => rest_pose(&tipped),
                };
                let at: Vec<[f32; 3]> = verts
                    .iter()
                    .zip(&tips)
                    .map(|(v, t)| {
                        let (a, b) = (apply(&m, *v), apply(&m, *t));
                        let d = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
                        let l = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
                        if l > 0.0 && l.is_finite() {
                            d.map(|x| x / l)
                        } else {
                            [0.0; 3]
                        }
                    })
                    .collect();
                mesh.faces
                    .iter()
                    .map(|f| f.map(|i| at[i as usize]))
                    .collect()
            };
            out.push(Drawing {
                who: d.who,
                o: d.o,
                piece,
                building,
                tris,
                uvs,
                normals,
            });
        }
        out
    }

    /// A building piece's `EXISTEVENT` addons, read once (item 4768,
    /// §6.27): each subject's ammo piece (`ammo_pieces`, the first name
    /// matched without case), its `<AMMO>`'s model and texture, and the
    /// event's `anim` file. Their meshes and textures are keyed by the
    /// ammo piece ([`World::mesh`], [`World::figure_texture`]).
    pub fn addon_art(&mut self, piece: i32) -> Vec<AddonArt> {
        if let Some(a) = self.addon_art.get(&piece) {
            return a.clone();
        }
        let install = &self.install;
        let (pieces, elements) = self.ammo.get_or_insert_with(|| {
            (
                rondata::artdata::ammo_pieces(install),
                rondata::artdata::ammo_elements(install),
            )
        });
        let set = std::iter::once(piece).collect();
        let art = build_art(install, &set);
        let mut out = Vec::new();
        for (subject, _, _, file) in art
            .get(&piece)
            .and_then(|a| a.as_ref().ok())
            .map(|a| a.addons.as_slice())
            .unwrap_or_default()
        {
            let Some(&ammo) = pieces.get(&subject.to_lowercase()) else {
                continue;
            };
            let Some(e) = elements.get((ammo - sim::combat::FIRST_AMMO_PIECE) as usize) else {
                continue;
            };
            let Some(model) = e.model.clone() else {
                continue;
            };
            let a = AddonArt {
                piece: ammo,
                model,
                texture: e.texture.clone(),
                anim: file.clone(),
            };
            self.addon_models.entry(ammo).or_insert_with(|| a.clone());
            if !out.contains(&a) {
                out.push(a);
            }
        }
        self.addon_art.insert(piece, out.clone());
        out
    }

    /// **Each drawn building's addons, placed** (item 4768, §6.27):
    /// `GraphicPieces::execute_graphic_events@00909a10` draws an
    /// `EXISTEVENT`'s subject with the building's chad: its point, its
    /// angle 270 and its `sx`, `sy`, `sz` (1, −1, 1) times `build_scale`,
    /// which `draw_ammo@008e68b0` applies as `rotate_z`, the point and
    /// the scale ([`guy_placement`] at 270 and [`render::fire::BUILD_SCALE`],
    /// as the fire's frame). Posed at [`addon_clock`] modulo the addon's
    /// own length, 0 where the building is not `WallData::is_active`.
    /// Off with [`World::addons`].
    pub fn addon_drawings(&mut self, buildings: &[PlacedBuilding], list: &[Drawn]) -> Vec<Drawing> {
        if !self.addons {
            return Vec::new();
        }
        let at_building: BTreeMap<(u8, i16), &PlacedBuilding> =
            buildings.iter().map(|b| ((b.who, b.o), b)).collect();
        let frame = {
            let scene = self.runner.scene(None);
            scene.frame - i64::from(self.blend == Blend::Last)
        };
        let mut out = Vec::new();
        for d in list {
            let Pose::Building { .. } = d.pose else {
                continue;
            };
            let Some(b) = at_building.get(&(d.who, d.o)) else {
                continue;
            };
            for a in self.addon_art(d.piece) {
                if self.hidden.contains(&a.piece) {
                    continue;
                }
                let Some(mesh) = self.mesh(a.piece, false) else {
                    continue;
                };
                let (x, y, z) = b.anchor_point();
                let m = guy_placement([x, y, z], ADDON_ANGLE, mesh.scale);
                let ms = self.addon_ms.unwrap_or_else(|| addon_clock(frame));
                let pose = mesh.anims.get(&0).map(|anim| {
                    let len = anim
                        .played()
                        .first()
                        .and_then(|n| n.times().last().copied())
                        .map_or(0, u32::from);
                    let t = if b.active && len > 0 { ms % len } else { 0 };
                    posed(&mesh.model, anim, t)
                });
                let verts = pose.as_ref().unwrap_or(&mesh.rest);
                let tris = mesh
                    .faces
                    .iter()
                    .map(|f| f.map(|i| apply(&m, verts[i as usize])))
                    .collect();
                let uvs = if mesh.model.texcoords.len() == mesh.model.verts.len() {
                    mesh.faces
                        .iter()
                        .map(|f| f.map(|i| mesh.model.texcoords[i as usize]))
                        .collect()
                } else {
                    Vec::new()
                };
                out.push(Drawing {
                    who: d.who,
                    o: d.o,
                    piece: a.piece,
                    building: true,
                    tris,
                    uvs,
                    normals: Vec::new(),
                });
            }
        }
        out
    }

    /// Every drawn figure's and building's mesh, placed: the figures
    /// textured through their texcoords where [`World::textured`] is on and
    /// the piece's `texture=` decodes (item 4099), one mesh a drawing; the
    /// rest a soup flat-shaded in the owner's debug tint.
    pub fn figure_meshes(
        &mut self,
        figures: &[Placed],
        buildings: &[PlacedBuilding],
        list: &[Drawn],
    ) -> (Soup, Vec<TexturedMesh>) {
        let mut soup = Soup::default();
        let mut textured = Vec::new();
        let mut drawings = self.objects(figures, buildings, list);
        let first_addon = drawings.len();
        drawings.extend(self.addon_drawings(buildings, list));
        for (k, d) in drawings.into_iter().enumerate() {
            if self.hidden.contains(&d.piece) {
                continue;
            }
            let mips = (self.textured && !d.uvs.is_empty())
                .then(|| self.figure_texture(d.piece))
                .flatten();
            if let Some(mips) = mips {
                // Item 4345: a lit figure's corners carry their N·L.
                let light = if self.lit_figure(d.piece) {
                    d.normals
                        .iter()
                        .flatten()
                        .map(|n| (0..3).map(|k| n[k] * FIGURE_LIGHT[k]).sum())
                        .collect()
                } else {
                    Vec::new()
                };
                textured.push(TexturedMesh {
                    piece: d.piece,
                    who: d.who,
                    positions: d.tris.iter().flatten().copied().collect(),
                    uvs: d.uvs.iter().flatten().copied().collect(),
                    mips,
                    light,
                    diffuse: Vec::new(),
                    cut: k >= first_addon,
                });
                continue;
            }
            let tint = tint(d.who, d.building);
            for tri in d.tris {
                let lit = shade(tri);
                for p in tri {
                    soup.positions.push(p);
                    soup.colours.push(tint.map(|v| v * lit));
                }
            }
        }
        (soup, textured)
    }
}

/// One `EXISTEVENT` addon of a building piece (item 4768, §6.27): the
/// subject's ammo piece, its `<AMMO>`'s `model=` and `texture=`, and the
/// event's `anim` file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AddonArt {
    pub piece: i32,
    pub model: String,
    pub texture: Option<String>,
    pub anim: Option<String>,
}

/// The angle `WallOut::draw@00641930` gives a building's chad, 270, which
/// its addons take (`execute_graphic_events@00909a10`).
pub const ADDON_ANGLE: i32 = 270;

/// **A building's clock as the client keeps it** (item 4768, §6.27): the
/// game's milliseconds, `frame · 200 / 3`, at the frame's start
/// (`graphic_dt` 0). `WallOut::draw@00641930` gives this to every type
/// but a gather type, whose clock is `(recharging + 1) · 200 / 3`
/// (`BuildData +0x7a`), which the door does not carry (4734a).
pub fn addon_clock(frame: i64) -> u32 {
    (frame.max(0) as u64 * 200 / 3) as u32
}

/// **L = −`cur_dir`**, the figures' light (items 4106, 4114): the card's
/// `gLight.Direction` (−0.707, 0, −0.707) on draws 155–160 (item 4345).
pub const FIGURE_LIGHT: [f32; 3] = [
    std::f32::consts::FRAC_1_SQRT_2,
    0.0,
    std::f32::consts::FRAC_1_SQRT_2,
];

/// One figure drawn textured (item 4099): its triangles' corners in world
/// space, three a triangle, each corner's texcoord, and the piece's texture
/// with its levels — what `client::gpu`'s textured pipeline draws, unlit,
/// the owner's colour through the texel's alpha, and
/// `render::silhouette::paint` samples.
pub struct TexturedMesh {
    pub piece: i32,
    /// The owner, whose unit colour the texel's alpha lets through (4102).
    pub who: u8,
    pub positions: Vec<[f32; 3]>,
    pub uvs: Vec<[f32; 2]>,
    pub mips: std::sync::Arc<render::silhouette::Mips>,
    /// A ground mesh's corners' N·L (item 4217, §3.22), one a position;
    /// empty for the flat N·L and a white vertex ([`LIGHT_FLAT`]). On a
    /// figure (`piece` not negative), a lit figure's (item 4345,
    /// [`World::lit_figure`]); empty, unlit.
    pub light: Vec<f32>,
    /// **A tree corner's diffuse** (item 4670, `docs/RENDERER.md` §6.3),
    /// one a position: the `D3DCOLOR` grey `RTreeData::adjust_tree_colors`
    /// writes, which stage 0's `ADDSIGNED` adds. Empty on every other mesh,
    /// and on a tree mesh read as [`render::silhouette::TREE_DIFFUSE`].
    pub diffuse: Vec<u8>,
    /// **The texel's alpha is coverage, not the owner's colour** (item
    /// 4768, §6.27): an addon's `Ammo Blend`, the hoist's hook a quad
    /// whose alpha-0 surround is cut. Set on [`World::addon_drawings`]'
    /// meshes alone.
    pub cut: bool,
}

/// One drawn object, placed: a draw-list entry's owner, object and piece,
/// and its mesh's triangles in world space.
pub struct Drawing {
    pub who: u8,
    pub o: i16,
    pub piece: i32,
    pub building: bool,
    pub tris: Vec<[[f32; 3]; 3]>,
    /// Each triangle's texcoords, as `tris` (item 4099); empty for a
    /// building's model.
    pub uvs: Vec<[[f32; 2]; 3]>,
    /// Each corner's stored `id 3` normal (its first three words) carried
    /// to world space by the corner's own node, pose and placement — the
    /// linear part of the map `tris` takes, nothing else — and
    /// renormalised (item 4122); empty for a building or a tree, where
    /// the model's normals are not one a vertex, and outside the tests
    /// but for a lit figure ([`World::lit_figure`], item 4345, whose
    /// corners' N·L it gives); read by `silhouette::tests::the_stored_normals`.
    pub normals: Vec<[[f32; 3]; 3]>,
}

/// The debug tint an owner's meshes take: untextured, not a team colour
/// (item 4038's).
pub fn tint(who: u8, building: bool) -> [f32; 3] {
    let base = match who {
        0 => [0.62, 0.66, 0.85],
        1 => [0.85, 0.58, 0.52],
        _ => [0.80, 0.78, 0.66],
    };
    if building {
        base.map(|v| v * 0.9)
    } else {
        base
    }
}

/// A flat shade from the triangle's normal against a light from above and
/// the north-west, either face lit.
pub(crate) fn shade(t: [[f32; 3]; 3]) -> f32 {
    let u = [t[1][0] - t[0][0], t[1][1] - t[0][1], t[1][2] - t[0][2]];
    let v = [t[2][0] - t[0][0], t[2][1] - t[0][1], t[2][2] - t[0][2]];
    let n = [
        u[1] * v[2] - u[2] * v[1],
        u[2] * v[0] - u[0] * v[2],
        u[0] * v[1] - u[1] * v[0],
    ];
    let l = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt();
    if l == 0.0 {
        return 0.6;
    }
    let light = [-0.4f32, -0.4, 0.82];
    let ll = (light[0] * light[0] + light[1] * light[1] + light[2] * light[2]).sqrt();
    0.45 + 0.55 * ((n[0] * light[0] + n[1] * light[1] + n[2] * light[2]) / (l * ll)).abs()
}

impl World {
    /// The selected band's texture column (item 4421;
    /// [`crate::selection::BandAlphas`]), read from the install once.
    pub fn band_alphas(&self) -> Option<&crate::selection::BandAlphas> {
        self.band_alphas
            .get_or_init(|| crate::selection::BandAlphas::load(&self.root))
            .as_ref()
    }
}

#[cfg(test)]
mod tests {
    use super::{World, gamelog_dir};

    /// **Every family's alpha key is its own** (item 4279): the
    /// transitions' indices under the water's, each one-key family apart,
    /// none inside the surf's masks, the templates' above them, and the
    /// install's `<SURF>` masks inside their range. The alphas' cache is
    /// keyed by these alone, so two families on one key draw whichever was
    /// uploaded first. Made to fail with the snowcap at 930, as it stood.
    #[test]
    fn the_alpha_keys_are_apart() {
        use super::{
            BORDER_ALPHA_INDEX, EDGE_ALPHA, MOUNTAIN_ALPHA, ROAD_ALPHA, SNOWCAP_ALPHA, SURF_ALPHA,
            SURF_MASKS, WATER_ALPHA, WEATHER_ALPHA,
        };
        let surf = SURF_ALPHA..SURF_ALPHA + SURF_MASKS;
        let ones = [
            WATER_ALPHA,
            WEATHER_ALPHA,
            ROAD_ALPHA,
            SNOWCAP_ALPHA,
            BORDER_ALPHA_INDEX,
            EDGE_ALPHA,
            super::OIL_ALPHA,
            super::LAND_ROUGH_ALPHA,
            super::LAND_OIL_ALPHA,
            super::FARM_PIG_ALPHA,
            super::FARM_WHEAT_ALPHA,
            // Item 4665: the plates sat at 921, the surf's mask 1.
            super::LAND_FADE_ALPHA,
            super::PLATE_ALPHA,
        ];
        for (i, k) in ones.iter().enumerate() {
            assert!(
                !surf.contains(k),
                "key {k} inside the surf's masks {surf:?}"
            );
            assert!(*k < MOUNTAIN_ALPHA, "key {k} among the templates'");
            assert!(!ones[..i].contains(k), "key {k} twice");
        }
        assert!(
            surf.end <= MOUNTAIN_ALPHA,
            "the surf's masks reach the templates'"
        );
        let root = crate::driven::install_path();
        let install = rondata::Install::new(root);
        if !install.looks_valid() {
            println!("skipping: no install (set RON_INSTALL)");
            return;
        }
        let root = install.root().to_path_buf();
        let transitions = crate::ground::load_alphas(&root).expect("the transitions decode");
        assert!(!transitions.is_empty() && transitions.len() <= WATER_ALPHA);
        let layer = crate::surf::SurfLayer::new(&install).expect("the surf's class reads");
        let masks: Vec<usize> = layer.masks().into_iter().flatten().collect();
        assert_eq!(masks, [1, 3, 5, 6, 6, 10, 12], "the surf's masks by slot");
        assert!(masks.iter().all(|m| *m < SURF_MASKS));
    }
    use render::figure::{apply, guy_placement, placement};
    use std::path::PathBuf;

    /// `tools/render/tree_points.py`'s output on run1559b's packet
    /// (logger frame 3294), outside the repository: its `forest` cells and
    /// its `tree` rows `(cell, mask, slot, x, y, z, model, sx, sy)`.
    type PacketTree = ((i32, i32), u8, i32, (i32, i32, i32), usize, (i32, i32));
    type PacketForest = (std::collections::BTreeSet<(i32, i32)>, Vec<PacketTree>);
    fn packet_trees() -> Option<PacketForest> {
        let path = std::env::var_os("RON_TREE_ORACLE")
            .map(PathBuf::from)
            .unwrap_or_else(|| {
                PathBuf::from(std::env::var_os("HOME").unwrap_or_default())
                    .join("ron-data/lab-experiments/2026-11-10-item-4080/run1559b-trees.txt")
            });
        let text = std::fs::read_to_string(path).ok()?;
        let (mut forest, mut trees) = (std::collections::BTreeSet::new(), Vec::new());
        for l in text.lines() {
            let w: Vec<&str> = l.split(' ').filter(|t| *t != "->").collect();
            let n = |i: usize| w[i].parse::<i32>().unwrap();
            match w[0] {
                "forest" => {
                    forest.insert((n(1), n(2)));
                }
                "tree" => trees.push((
                    (n(1), n(2)),
                    n(3) as u8,
                    n(4),
                    (n(5), n(6), n(7)),
                    n(8) as usize,
                    (n(9), n(10)),
                )),
                _ => {}
            }
        }
        Some((forest, trees))
    }

    /// **The trees in register with the packet's** (item 4080,
    /// `docs/RENDERER.md` §3.7): on the photograph's frame, the runner's
    /// forest cells are the packet's 189, and every one of the 60 trees the
    /// original stands on its visible forest cells is one of ours — the
    /// same cell, mask, slot, place, z and model — and projects, under the
    /// pinned camera, to the packet's own `world_to_screen` pixel. Made to
    /// fail: the trees shifted by one cell keep none in register.
    #[test]
    fn the_trees_stand_where_the_packet_stands_them() {
        let Some((forest, packet)) = packet_trees() else {
            println!("skipping: no tree oracle on disk");
            return;
        };
        let install = crate::driven::install_path();
        let mut world = match World::open(&install, &gamelog_dir()) {
            Ok(w) => w,
            Err(e) => {
                println!("skipping: {e}");
                return;
            }
        };
        world.run_to(crate::silhouette::PHOTO_FRAME);
        let art = world.tree_meshes().expect("the lobby's trees read");
        assert_eq!(art.scale.to_bits(), 0x4079_9999, "tree_scale");
        assert_eq!(art.models.iter().filter(|m| m.is_some()).count(), 24);
        let t = world.runner.terrain();
        let ours: std::collections::BTreeSet<(i32, i32)> = (0..t.height)
            .flat_map(|y| (0..t.width).map(move |x| (x, y)))
            .filter(|&(x, y)| t.flags[(y * t.width + x) as usize] & sim::world::cell::FOREST != 0)
            .collect();
        assert_eq!(ours, forest, "the forest cells");
        let list = world.tree_list();
        let at: std::collections::BTreeMap<((i32, i32), i32), &render::trees::Tree> =
            list.iter().map(|t| ((t.cell, t.slot), t)).collect();
        let m = crate::pinned_camera().to_screen_matrix();
        let screen = crate::pinned_screen();
        let project = |p: (i32, i32, i32)| {
            let q = render::camera::world_to_screen(&m, &screen, p.0, p.1, p.2, None);
            (q.x, q.y)
        };
        let register = |dx: i32| {
            packet
                .iter()
                .filter(|&&(cell, mask, slot, place, model, pixel)| {
                    at.get(&((cell.0 + dx, cell.1), slot)).is_some_and(|t| {
                        let p = (t.at.0 - dx * render::trees::CELL, t.at.1, t.at.2);
                        t.mask == mask && p == place && t.model == model && project(p) == pixel
                    })
                })
                .count()
        };
        for &(cell, mask, slot, place, model, pixel) in &packet {
            let t = at[&(cell, slot)];
            println!(
                "tree {cell:?} slot {slot}: mask {} / {mask}, at {:?} / {place:?}, model {} / {model}, pixel {:?} / {pixel:?}",
                t.mask,
                t.at,
                t.model,
                project(t.at)
            );
        }
        assert_eq!(register(0), 60, "trees in register");
        assert_eq!(packet.len(), 60);
        assert_eq!(register(1), 0, "shifted one cell east");
    }
    /// **The trees are the packet's own geometry** (item 4080,
    /// `docs/RENDERER.md` §3.7): for each of the 12 cells whose trees
    /// `RTreeData::tree_cache` holds assembled on run1559b's packet, the
    /// extent of the world-space vertices the original built agrees with the
    /// extent of our five models placed by `tree_placement`, to a unit, on
    /// all six bounds. Made to fail: drawn at 1.05 times `tree_scale`, no
    /// cell agrees.
    #[test]
    fn the_trees_are_the_packets_own_geometry() {
        let Some(text) = packet_trees().and(
            std::fs::read_to_string(
                std::env::var_os("RON_TREE_ORACLE")
                    .map(PathBuf::from)
                    .unwrap_or_else(|| {
                        PathBuf::from(std::env::var_os("HOME").unwrap_or_default()).join(
                            "ron-data/lab-experiments/2026-11-10-item-4080/run1559b-trees.txt",
                        )
                    }),
            )
            .ok(),
        ) else {
            println!("skipping: no tree oracle on disk");
            return;
        };
        let cache: Vec<((i32, i32), [f32; 6])> = text
            .lines()
            .filter_map(|l| l.strip_prefix("cache "))
            .map(|l| {
                let w: Vec<&str> = l.split(' ').collect();
                let mut b = [0f32; 6];
                for (j, v) in b.iter_mut().enumerate() {
                    *v = w[3 + j].parse().unwrap();
                }
                ((w[0].parse().unwrap(), w[1].parse().unwrap()), b)
            })
            .collect();
        assert_eq!(cache.len(), 12, "the packet's cache entries");
        let install = crate::driven::install_path();
        let mut world = match World::open(&install, &gamelog_dir()) {
            Ok(w) => w,
            Err(e) => {
                println!("skipping: {e}");
                return;
            }
        };
        world.run_to(crate::silhouette::PHOTO_FRAME);
        let art = world.tree_meshes().expect("the lobby's trees read");
        let list = world.tree_list();
        let extent = |cell: (i32, i32), scale: f32| {
            let mut b = [f32::MAX, f32::MAX, f32::MAX, f32::MIN, f32::MIN, f32::MIN];
            for t in list.iter().filter(|t| t.cell == cell) {
                let (rest, _) = art.models[t.model].as_ref().expect("decodes");
                let m = render::trees::tree_placement(t.at, scale);
                for &v in rest {
                    let p = super::apply(&m, v);
                    for j in 0..3 {
                        b[j] = b[j].min(p[j]);
                        b[j + 3] = b[j + 3].max(p[j]);
                    }
                }
            }
            b
        };
        let agree = |scale: f32| {
            cache
                .iter()
                .filter(|(cell, theirs)| {
                    let ours = extent(*cell, scale);
                    let ok = ours.iter().zip(theirs).all(|(a, b)| (a - b).abs() <= 1.0);
                    if scale == art.scale {
                        println!("cache {cell:?}: ours {ours:?} theirs {theirs:?}");
                    }
                    ok
                })
                .count()
        };
        assert_eq!(agree(art.scale), 12, "every cached cell's extent");
        assert_eq!(agree(art.scale * 1.05), 0, "at 1.05 times tree_scale");
    }

    /// **The leaves are the packet's own sections** (item 4082,
    /// `docs/RENDERER.md` §3.7): for each of the 12 cells whose trees
    /// `RTreeData::tree_cache` holds on run1559b's packet, each of the seven
    /// sections' vertex and index counts (`tools/render/tree_points.py`'s
    /// `section` rows) is the sum over the cell's five trees of the vertices
    /// `render::trees::slots` gives that texture and three indices for each
    /// face `face_textures` gives it. Made to fail: each texture shifted one
    /// on, no cell agrees.
    #[test]
    fn the_leaves_are_the_packets_own_sections() {
        let path = std::env::var_os("RON_TREE_SECTIONS")
            .map(PathBuf::from)
            .unwrap_or_else(|| {
                PathBuf::from(std::env::var_os("HOME").unwrap_or_default())
                    .join("ron-data/lab-experiments/2026-11-10-item-4082/run1559b-trees.txt")
            });
        let Ok(text) = std::fs::read_to_string(path) else {
            println!("skipping: no section oracle on disk");
            return;
        };
        let mut packet: std::collections::BTreeMap<(i32, i32), [(u32, u32); 7]> =
            std::collections::BTreeMap::new();
        for l in text.lines().filter_map(|l| l.strip_prefix("section ")) {
            let w: Vec<u32> = l.split(' ').map(|v| v.parse().unwrap()).collect();
            packet.entry((w[0] as i32, w[1] as i32)).or_default()[w[2] as usize] = (w[3], w[5]);
        }
        assert_eq!(packet.len(), 12, "the packet's cached cells");
        let install = crate::driven::install_path();
        let mut world = match World::open(&install, &gamelog_dir()) {
            Ok(w) => w,
            Err(e) => {
                println!("skipping: {e}");
                return;
            }
        };
        world.run_to(crate::silhouette::PHOTO_FRAME);
        let art = world.tree_meshes().expect("the lobby's trees read");
        let list = world.tree_list();
        let ours = |cell: (i32, i32), shift: usize| {
            let mut out = [(0u32, 0u32); 7];
            for t in list.iter().filter(|t| t.cell == cell) {
                let slots = art.slots[t.model].as_ref().expect("decodes");
                for s in slots.iter().flatten() {
                    out[(s.texture + shift) % 7].0 += s.num;
                }
                let (_, faces) = art.leaves[t.model].as_ref().expect("decodes");
                for &f in faces {
                    out[(f + shift) % 7].1 += 3;
                }
            }
            out
        };
        let agree = |shift: usize| {
            packet
                .iter()
                .filter(|(cell, theirs)| {
                    let ours = ours(**cell, shift);
                    if shift == 0 {
                        println!("sections {cell:?}: ours {ours:?} theirs {theirs:?}");
                    }
                    ours == **theirs
                })
                .count()
        };
        assert_eq!(agree(0), 12, "every cached cell's sections");
        assert_eq!(agree(1), 0, "each texture shifted one on");
    }

    use sim::data::pivot::{Release, release_offset_at, release_rotation};
    use sim::movement::Angle;

    /// **A figure is drawn by the original's own model-to-world map**
    /// (item 4069): `guy_placement` at the degree `GuyOut::draw` hands
    /// `rotate_z` lands a model point where `get_position`'s port
    /// (`release_offset_at`, packet-backed at all 256 headings) puts it, to
    /// the unit it truncates to, at every top-byte facing. `placement`'s
    /// unmirrored turn, which the client drew figures by before, misses —
    /// the reflection in world y.
    #[test]
    fn a_figure_is_turned_as_get_position_turns_a_model_point() {
        let m = [100.0, 40.0, 30.0];
        let r = Release {
            piece: -1,
            node: 0,
            pivot: [0; 3],
            at: [100_000_000, 40_000_000, 30_000_000],
            float_lands: &[],
        };
        let mut old_misses = 0;
        for i in 0..256u32 {
            let facing = i << 24;
            let d = release_rotation(Angle(facing as i32));
            let (x, y, z) = release_offset_at(&r, d, 0);
            let p = apply(&guy_placement([0, 0, 0], d, 4.8), m);
            let near = |a: f32, b: i32| (a - b as f32).abs() < 1.0;
            assert!(
                near(p[0], x) && near(p[1], y) && near(p[2], z),
                "facing {facing:#x} at {d}°: drawn {p:?}, get_position ({x}, {y}, {z})"
            );
            let q = apply(&placement([0, 0, 0], facing, 4.8), m);
            if !(near(q[0], x) && near(q[1], y)) {
                old_misses += 1;
            }
        }
        assert!(
            old_misses > 200,
            "the unmirrored turn agrees too often: {old_misses}"
        );
    }

    /// The window capture beside the pair (`rondata::diff::aztec_modern_pair`'s
    /// `RUN1429B`): run1429's frames 3295 to 3389, every one printing its
    /// buildings.
    const RUN1429B: &str = "gamelog-run1429b-greatlakes-aztec-modern-window-3295-3389.txt";

    /// **The foundations the client draws, of the draw list's** (item 4163:
    /// new, 877 of 877): on the 99 (dump, frame) pairs below, each
    /// `Pose::Foundation` entry drawn as its `<CONSTRUCTION>` slot's decoded
    /// sprite. The list's 877 are
    /// `rondata::free::tests::FOUNDATIONS_IN_REGISTER`'s, drawn by ours.
    const CLIENT_FOUNDATIONS_DRAWN: (usize, usize) = (877, 877);

    /// **The scaffold pieces the client draws, of the draw list's** (item
    /// 4163: new, 2,781 of 2,781): each `Pose::Scaffold` entry drawn as its
    /// `<SCAFFOLD>` element's decoded model, every triangle placed. The
    /// list's 2,781 are `SCAFFOLDS_IN_REGISTER`'s, drawn by ours.
    const CLIENT_SCAFFOLDS_DRAWN: (usize, usize) = (2781, 2781);

    /// **The client draws the foundation and the scaffold, each with its own
    /// piece** (item 4163, `docs/RENDERER.md` §3.5). On every frame a dump of
    /// the lobby prints buildings on — run1428's two, run1429's start and
    /// 3390, run1429b's 95: the (dump, frame) pairs on which
    /// `rondata::free::tests::the_draw_list_s_buildings_are_in_register`
    /// holds the list's foundations and scaffolds in register — the client's
    /// game is stepped to the frame and its draw list's entries of the two
    /// poses handed to the client's own draws: a foundation is drawn when
    /// [`World::sprite_drawings`] gives it its slot's sprite at
    /// `render::draw::sprite_at` of its anchor, a scaffold piece when
    /// [`World::objects`] gives it its element's model, placed by
    /// `guy_placement` at the slot's point and angle at
    /// [`super::SCAFFOLD_SCALE`]. Made to fail: the `<CONSTRUCTION>` read
    /// one slot on draws the eleventh slot's entries with no sprite.
    /// A `<CONSTRUCTION>` sprite's width, height and offset.
    type OwnSprite = (usize, usize, (i32, i32));

    #[test]
    fn the_client_draws_each_foundation_and_scaffold_with_its_own_piece() {
        use super::{SCAFFOLD_SCALE, foundation_key, scaffold_key};
        use render::draw::Pose;
        let install = crate::driven::install_path();
        let logs = gamelog_dir();
        let names = [super::START_DUMP, super::LONG_DUMP, RUN1429B];
        if let Some(n) = names.iter().find(|n| !logs.join(n).exists()) {
            println!("skipping: no {n}");
            return;
        }
        let mut world = match World::open(&install, &logs) {
            Ok(w) => w,
            Err(e) => {
                println!("skipping: {e}");
                return;
            }
        };
        // (frame, dump) for every frame a dump prints a building on, as the
        // register test reads them: a record with its type and piece.
        let printed = |b: &[rondata::gamelog::BuildDump]| {
            b.iter()
                .any(|b| b.orig_type.is_some() && b.gpiece.is_some())
        };
        let mut wanted: Vec<(i64, usize)> = Vec::new();
        for (i, name) in names.iter().enumerate() {
            let mut src = rondata::capture::indexed::IndexedCapture::open(logs.join(name)).unwrap();
            let setup = src.read_replay_setup().unwrap();
            let log = rondata::gamelog::Log::parse(&setup);
            if log.initial().is_some_and(|init| printed(&init.builds)) {
                wanted.push((0, i));
            }
            for f in src.frame_states() {
                let f = f.unwrap();
                if printed(&f.builds) {
                    wanted.push((f.n, i));
                }
            }
        }
        wanted.sort();
        assert_eq!(wanted.len(), 99, "the register test's (dump, frame) pairs");
        // Each entry's own file, read apart from the client: a
        // `<CONSTRUCTION>` sprite's size and offset, a `<SCAFFOLD>` model's
        // triangles.
        let inst = rondata::Install::new(&install);
        let read = |rel: &str| {
            rondata::artdata::resolve_art(inst.root(), rel).and_then(|p| std::fs::read(p).ok())
        };
        let own_sprites: Vec<Option<OwnSprite>> = rondata::artdata::construction_art(&inst)
            .iter()
            .map(|c| {
                let i = render::tga::decode(&read(&c.texture)?).ok()?;
                Some((i.width, i.height, c.sprite_offset))
            })
            .collect();
        let own_models: Vec<Option<usize>> = rondata::artdata::scaffold_art(&inst)
            .iter()
            .map(|s| Some(render::bh3::decode(&read(&s.model)?).ok()?.faces.len()))
            .collect();
        let (camera, screen) = (crate::pinned_camera(), crate::pinned_screen());
        // frame → (foundations listed, drawn, scaffolds listed, drawn).
        let mut by_frame: std::collections::BTreeMap<i64, [usize; 4]> = Default::default();
        let mut sample = None;
        for &(n, _) in &wanted {
            if by_frame.contains_key(&n) {
                continue;
            }
            while world.runner.frame() < n {
                world.runner.step();
            }
            assert_eq!(world.runner.scene(None).frame, n);
            let (_, buildings, list) = world.draw_list(&camera, &screen, (1920, 1080));
            let of = |found: bool| -> Vec<render::draw::Drawn> {
                list.iter()
                    .filter(|d| match d.pose {
                        Pose::Foundation { .. } => found,
                        Pose::Scaffold { .. } => !found,
                        _ => false,
                    })
                    .copied()
                    .collect()
            };
            let (founds, scaffs) = (of(true), of(false));
            let sprites = world.sprite_drawings(&buildings, &founds, camera.zoom_distance);
            let drawn_founds = sprites
                .iter()
                .zip(&founds)
                .filter(|(s, d)| {
                    let Pose::Foundation { slot, .. } = d.pose else {
                        return false;
                    };
                    let at = render::draw::sprite_at(
                        d.anchor,
                        s.image.offset,
                        world.sprite_zoom.0,
                        world.sprite_zoom.1,
                        camera.zoom_distance,
                    );
                    let own = (s.image.image.width, s.image.image.height, s.image.offset);
                    (s.who, s.o, s.piece, s.at) == (d.who, d.o, foundation_key(slot), at)
                        && own_sprites.get(usize::from(slot)) == Some(&Some(own))
                })
                .count();
            let drawings = world.objects(&[], &buildings, &scaffs);
            let drawn_scaffs = drawings
                .iter()
                .zip(&scaffs)
                .filter(|(m, d)| {
                    let Pose::Scaffold { element, .. } = d.pose else {
                        return false;
                    };
                    (m.who, m.o, m.piece) == (d.who, d.o, scaffold_key(element))
                        && own_models.get(usize::from(element)) == Some(&Some(m.tris.len()))
                        && m.building
                        && !m.tris.is_empty()
                        && m.tris.iter().flatten().flatten().all(|v| v.is_finite())
                })
                .count();
            if sample.is_none()
                && let (Some(s), Some(d), Some(m), Some(e)) = (
                    sprites.first(),
                    founds.first(),
                    drawings.first(),
                    scaffs.first(),
                )
            {
                sample = Some(format!(
                    "frame {n}: foundation {}/{} {:?} anchor ({}, {}) sprite {:?} {}x{}; \
                     scaffold {}/{} {:?} anchor ({}, {}) piece {} {} triangles",
                    d.who,
                    d.o,
                    d.pose,
                    d.anchor.x,
                    d.anchor.y,
                    s.at,
                    s.image.image.width,
                    s.image.image.height,
                    e.who,
                    e.o,
                    e.pose,
                    e.anchor.x,
                    e.anchor.y,
                    m.piece,
                    m.tris.len()
                ));
            }
            by_frame.insert(n, [founds.len(), drawn_founds, scaffs.len(), drawn_scaffs]);
        }
        let mut t = [0usize; 4];
        for (n, _) in &wanted {
            for (a, b) in t.iter_mut().zip(by_frame[n]) {
                *a += b;
            }
        }
        println!(
            "foundations {} of {}, scaffolds {} of {}; {}",
            t[1],
            t[0],
            t[3],
            t[2],
            sample.unwrap_or_default()
        );
        assert_eq!(SCAFFOLD_SCALE, 3.0);
        assert_eq!((t[1], t[0]), CLIENT_FOUNDATIONS_DRAWN, "foundations drawn");
        assert_eq!((t[3], t[2]), CLIENT_SCAFFOLDS_DRAWN, "scaffolds drawn");
    }

    /// Differential check for `world::memo`: a memoised `World::open_game`
    /// matches a fresh unmemoised open on both `Game::Page(Choices::harness)`
    /// and `Game::Pair`, and mutating one memoised `World` does not leak into
    /// another.
    #[test]
    fn memoized_world_open_equals_fresh_open() {
        use super::{Game, LONG_DUMP, START_DUMP};
        let Some(root) = crate::driven::install() else {
            eprintln!("skipping: no install (set RON_INSTALL)");
            return;
        };
        let logs = gamelog_dir();
        let roster = rondata::lobby::Roster::read(&root).expect("the roster");
        let choices = rondata::lobby::Choices::harness(&roster).expect("the harness choices");
        let empty = std::env::temp_dir().join(format!("attrition-memo-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&empty);
        std::fs::create_dir_all(&empty).unwrap();

        let assert_worlds_match = |label: &str, mut a: World, mut b: World| {
            assert_eq!(a.ground_art(), b.ground_art(), "{label}: ground_art");
            assert_eq!(a.sprite_tint, b.sprite_tint, "{label}: sprite_tint");
            assert_eq!(
                a.minimap_colors, b.minimap_colors,
                "{label}: minimap_colors"
            );
            assert_eq!(a.names.units, b.names.units, "{label}: unit names");
            assert_eq!(a.names.builds, b.names.builds, "{label}: build names");
            assert_eq!(a.names.techs, b.names.techs, "{label}: tech names");
            assert_eq!(*a.cats, *b.cats, "{label}: cats");
            assert_eq!(
                a.build_types.len(),
                b.build_types.len(),
                "{label}: build_types"
            );
            assert_eq!(a.volumes.len(), b.volumes.len(), "{label}: volumes");
            assert_eq!(
                a.build_volumes.len(),
                b.build_volumes.len(),
                "{label}: build_volumes"
            );
            assert_eq!(
                a.good_volumes.len(),
                b.good_volumes.len(),
                "{label}: good_volumes"
            );
            assert_eq!(
                a.item_volumes.len(),
                b.item_volumes.len(),
                "{label}: item_volumes"
            );
            assert_eq!(
                a.tree_meshes().map(|t| (t.scale, t.models.len())),
                b.tree_meshes().map(|t| (t.scale, t.models.len())),
                "{label}: tree_meshes"
            );
            assert_eq!(
                a.wheat_art().is_some(),
                b.wheat_art().is_some(),
                "{label}: wheat_art"
            );
            assert_eq!(
                a.scroll_art.is_some(),
                b.scroll_art.is_some(),
                "{label}: scroll_art"
            );
            assert_eq!(
                a.frame_art.is_some(),
                b.frame_art.is_some(),
                "{label}: frame_art"
            );
            assert_eq!(
                a.blip_atlas.is_some(),
                b.blip_atlas.is_some(),
                "{label}: blip_atlas"
            );
            assert_eq!(
                a.ping_set.is_some(),
                b.ping_set.is_some(),
                "{label}: ping_set"
            );
            assert_eq!(
                a.road_art.is_some(),
                b.road_art.is_some(),
                "{label}: road_art"
            );
            assert_eq!(
                a.surf_art.is_some(),
                b.surf_art.is_some(),
                "{label}: surf_art"
            );
            assert!(
                a.runner.scene(None) == b.runner.scene(None),
                "{label}: frame 0"
            );
            a.run_to(10);
            b.run_to(10);
            assert!(
                a.runner.scene(None) == b.runner.scene(None),
                "{label}: frame 10"
            );
        };

        // First memoised call populates cache; mutate it and verify a second
        // memoised call still starts at frame 0 and matches a fresh open.
        let mut first =
            World::open_game(&root, &empty, Game::Page(Box::new(choices.clone()))).unwrap();
        first.run_to(25);
        assert_eq!(first.runner.frame(), 25);
        let second =
            World::open_game(&root, &empty, Game::Page(Box::new(choices.clone()))).unwrap();
        assert_eq!(second.runner.frame(), 0, "memoised runner is isolated");
        let fresh = World::open_game_fresh(&root, &empty, Game::Page(Box::new(choices))).unwrap();
        assert_worlds_match("Game::Page", second, fresh);
        let _ = std::fs::remove_dir_all(&empty);

        if logs.join(START_DUMP).is_file() && logs.join(LONG_DUMP).is_file() {
            let mut p1 = World::open(&root, &logs).unwrap();
            p1.run_to(15);
            let p2 = World::open(&root, &logs).unwrap();
            assert_eq!(p2.runner.frame(), 0, "memoised pair runner is isolated");
            let pf = World::open_game_fresh(&root, &logs, Game::Pair).unwrap();
            assert_worlds_match("Game::Pair", p2, pf);
        }
    }
}
