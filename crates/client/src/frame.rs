//! **The HUD's frame** (item 4694; `docs/RENDERER.md` §6.10): the
//! original's own interface art, where the original lays it.
//!
//! The first piece is the minimap's window, `<IFACEMINIMAP name="main">` in
//! `Data/interface.xml`: its `back`, a crop of `TEX_CIV`, drawn 1:1 at the
//! window's origin (`IFaceMiniMap::on_redraw@008152e0` adds it to the
//! render manager at its own width and height, in white), and its four
//! buttons, each its own `TEX_CIV` crop at its own rectangle.
//!
//! `TEX_CIV` is the nation's: `IFaceMainBase::age_update@00810b10`
//! replaces it with `art\iface_<code>_assets.tga`, the code chosen by the
//! console's age and its nation's `Tribe::build_continent` (`+0x64`)
//! ([`civ_code`]). interface.xml's own `TEX_CIV` is the fallback.
//!
//! The window's origin is the map rectangle's (`IFACERECT name="map"`)
//! offset back from item 4581's [`crate::minimap::QUAD`]: on run1814b's
//! photograph that is (316, 884), and the back's opaque pixels there equal
//! the atlas's to within two levels on 99.9 % of them.

use crate::selection::{Texels, attr, layers_of};

pub mod banner;
pub mod buttons;
pub mod caps;
pub mod column;
pub mod feedback;
pub mod group_page;
pub mod left;
pub mod library;
pub mod market;
pub mod pages;
pub mod queue;
pub mod resources;
pub mod right;
pub mod score;
pub mod selected;
pub mod slots;
pub mod tally;

/// **The atlas's code** for a console of `ages` ages owned (0 the Ancient)
/// whose nation's `BUILD_CONTINENT` is `build_continent`:
/// `IFaceMainBase::age_update@00810b10`'s switch, each code one of its
/// string table's (`int_str_array +0x15720` to `+0x15874`, 20 bytes
/// apart). `None` where the switch takes its default and appends no code.
pub fn civ_code(build_continent: i32, ages: i32) -> Option<&'static str> {
    Some(match ages {
        ..=2 => match build_continent {
            0 | 1 => "MD0",
            2 | 3 => "AS0",
            4 | 5 | 7 | 8 => "SA0",
            6 => "IRO",
            _ => return None,
        },
        3 | 4 => match build_continent {
            0 => "MD3",
            1 => "NE3",
            2 => "AS3",
            3 => "KO3",
            4 => "SA3",
            5 => "TR3",
            6 => "IR3",
            7 => "USA",
            8 => "EIN",
            _ => return None,
        },
        5 => "IND",
        _ => "MOD",
    })
}

/// A rectangle, left, top, width, height.
pub type Rect = (i32, i32, i32, i32);

/// **The minimap's window**, as interface.xml lays it.
pub struct MinimapLayout {
    /// The window's width and height.
    pub size: (i32, i32),
    /// `IFACERECT name="map"`, in the window.
    pub map: Rect,
    /// `IFACETEX name="back"`'s crop of `TEX_CIV`.
    pub back: (usize, usize, usize, usize),
    /// Each `BUTTON`'s rectangle in the window and its `tex`'s crop.
    pub buttons: Vec<(Rect, (usize, usize, usize, usize))>,
    /// Item 4764: the index in [`Self::buttons`] of `cycle_peasant`, the
    /// idle citizens' button, which [`idle_lit`] shows or hides.
    pub peasant: Option<usize>,
}

fn num(tag: &str, name: &str) -> Option<i32> {
    attr(tag, name)?.parse().ok()
}

fn crop_of(tag: &str) -> Option<(usize, usize, usize, usize)> {
    (attr(tag, "texture") == Some("TEX_CIV")).then_some(())?;
    let n = |k| num(tag, k).and_then(|v| usize::try_from(v).ok());
    Some((n("left")?, n("top")?, n("width")?, n("height")?))
}

impl MinimapLayout {
    /// The first `<IFACEMINIMAP name="main">` of `xml`.
    pub fn parse(xml: &str) -> Result<MinimapLayout, String> {
        let block = xml
            .split("<IFACEMINIMAP name=\"main\"")
            .nth(1)
            .and_then(|s| s.split("</IFACEMINIMAP>").next())
            .ok_or("interface.xml: no <IFACEMINIMAP name=\"main\">")?;
        let tags: Vec<&str> = block.split('<').collect();
        let head = tags[0];
        let size = (
            num(head, "width").ok_or("IFACEMINIMAP: no width")?,
            num(head, "height").ok_or("IFACEMINIMAP: no height")?,
        );
        let rect = |t: &str| -> Option<Rect> {
            Some((
                num(t, "left")?,
                num(t, "top")?,
                num(t, "width")?,
                num(t, "height")?,
            ))
        };
        let map = tags
            .iter()
            .find(|t| t.starts_with("IFACERECT") && attr(t, "name") == Some("map"))
            .and_then(|t| rect(t))
            .ok_or("IFACEMINIMAP: no map rectangle")?;
        let back = tags
            .iter()
            .find(|t| t.starts_with("IFACETEX") && attr(t, "name") == Some("back"))
            .and_then(|t| crop_of(t))
            .ok_or("IFACEMINIMAP: no back off TEX_CIV")?;
        let mut buttons = Vec::new();
        let mut peasant = None;
        for (i, t) in tags.iter().enumerate() {
            if !t.starts_with("BUTTON ") {
                continue;
            }
            if attr(t, "name") == Some("cycle_peasant") {
                peasant = Some(buttons.len());
            }
            let r = rect(t).ok_or(format!("IFACEMINIMAP: a button with no rectangle: {t}"))?;
            let tex = tags[i + 1..]
                .iter()
                .take_while(|t| !t.starts_with("/BUTTON"))
                .find(|t| t.starts_with("IFACETEX") && attr(t, "name") == Some("tex"))
                .and_then(|t| crop_of(t))
                .ok_or(format!("IFACEMINIMAP: a button with no tex: {t}"))?;
            buttons.push((r, tex));
        }
        Ok(MinimapLayout {
            size,
            map,
            back,
            buttons,
            peasant,
        })
    }
}

/// **The minimap's window drawn**: the back and its buttons, cut from one
/// nation's atlas.
pub struct MinimapFrame {
    /// Item 5517: the window's own width and height, which `back`'s crop
    /// is wider than.
    pub size: (i32, i32),
    pub map: Rect,
    pub back: Texels,
    pub buttons: Vec<(Rect, Texels)>,
    /// Item 4764: [`MinimapLayout::peasant`].
    pub peasant: Option<usize>,
    /// Item 4724: the bar's left window, composed ([`left`]).
    pub left: Texels,
    /// `mid_window`'s corner in the bar: the minimap window's place.
    pub mid_window: (i32, i32),
    /// Item 4727: `timer_area2`, the clock's box, in the bar.
    pub clock: left::Span,
    /// The clock's face ([`left::CLOCK_FACE`]), `None` where the install
    /// has none.
    pub face: Option<crate::selection::PlateFace>,
    /// Item 4731: the grid's buttons in the bar, and the slots' art.
    pub slot_spans: Vec<left::Span>,
    /// Item 5676: the left window and the grid's buttons with the buildings'
    /// options window in the options' place ([`Panels::building`]).
    pub building: (Texels, Vec<left::Span>),
    pub headings: [left::Span; 2],
    pub slot_art: Option<std::sync::Arc<slots::SlotArt>>,
    /// Item 5517: [`left::LeftLayout::options`] and `pause`.
    pub options: left::Span,
    pub pause: left::Span,
    /// Item 5538: `left_window`, the Library's window's.
    pub left_window: left::Span,
    /// Item 4737: the banner at the screen's top ([`banner`]), composed,
    /// and its layout.
    pub banner: Texels,
    pub banner_layout: banner::BannerLayout,
    /// Item 4739: the population box's art ([`caps`]), `None` where the
    /// install has none.
    pub caps: Option<std::sync::Arc<CapArt>>,
    /// The nation's `TEX_CIV`, which the box's divider is cut from.
    pub civ: std::sync::Arc<render::tga::Image>,
    /// Item 4738: the bar's right side ([`right`]), composed on a frame's
    /// width as it is drawn.
    pub right: right::RightLayout,
    /// Item 4748: the selected panel's frame ([`selected`]), `None` where
    /// interface.xml has none.
    pub selected: Option<selected::SelectedLayout>,
    /// Item 4752: the panel's faces ([`left::PANEL_FACES`]), `arialbd` and
    /// `arial` at 10, `None` where the install has them not.
    pub panel_faces: Option<[crate::selection::PlateFace; 2]>,
    /// Item 4745: the caption's face ([`banner::CAPTION_FACE`]), `None`
    /// where the install has it not.
    pub caption_face: Option<crate::selection::PlateFace>,
    /// Item 4963: a Market's labels' face ([`market::LABEL_FACE`]),
    /// `None` where the install has it not.
    pub label_face: Option<crate::selection::PlateFace>,
    /// Item 4975: the panel's note face ([`selected::NOTE_FACE`]), `None`
    /// where the install has it not.
    pub note_face: Option<crate::selection::PlateFace>,
    /// Item 4986: the progress line's face ([`selected::PROGRESS_FACE`]).
    pub progress_face: Option<crate::selection::PlateFace>,
    /// Item 5685: the feedback line's face ([`feedback::FACE`]) and box,
    /// `None` where the install has either not.
    pub feedback: Option<(crate::selection::PlateFace, feedback::Scroll)>,
    /// Item 4966: the nation's `TEX_LIBRARY_BACK` ([`library_file`]),
    /// `None` for interface.xml's own (the slots' art's page).
    pub library_back: Option<std::sync::Arc<render::tga::Image>>,
    /// Item 5686: the mini library's toggle, shut, cut from the same page.
    pub mini_toggle: Option<Texels>,
}

/// **The Library's back for a nation** (item 4966):
/// `IFaceMainBase::age_update@00810b10` replaces both `TEX_LIBRARY_BACK`
/// and `TEX_LIBRARY_BACK2` (`int_str_array +0x158b0`, `+0x1589c`) with
/// `art\iface_<code>` and `_library_full.tga` (`+0x158c4`) in a game of
/// every age, `starting_technology` 0 and `ending_technology` 7, and
/// `_library_generic.tga` (`+0x158d8`) in any other: the code is the
/// atlas's ([`civ_code`]).
pub fn library_file(code: &str, every_age: bool) -> String {
    let tail = if every_age { "full" } else { "generic" };
    format!("art\\iface_{code}_library_{tail}.tga")
}

/// **The mini library's toggle, shut** (item 5686):
/// `IFaceMiniLibrary::on_button_redraw@00813f90` draws interface.xml's
/// `max_button_tex` while the window is minimized, off `TEX_LIBRARY_BACK`.
fn mini_toggle_crop(xml: &str) -> Option<left::Crop> {
    let body = left::block(xml, "<IFACEMINILIBRARY ", "</IFACEMINILIBRARY>").ok()?;
    let named = |t: &&str| attr(t, "name") == Some("max_button_tex");
    let tag = left::tags(body).into_iter().find(named)?;
    (attr(tag, "texture")? == "TEX_LIBRARY_BACK").then_some(())?;
    let n = |k| attr(tag, k)?.parse::<usize>().ok();
    Some((n("left")?, n("top")?, n("width")?, n("height")?))
}

/// **The population box's art** (item 4739): its layout and `TEX_COMMON`.
pub struct CapArt {
    pub layout: caps::CapLayout,
    pub common: render::tga::Image,
    /// Item 4742: the resources box's layout ([`resources`]).
    pub resources: resources::ResourceLayout,
    /// Item 5566: the score list's pointers, gradient and icon.
    pub score: Option<score::ScoreArt>,
}

/// **A page of interface.xml's**: the file its `IFACETEXLOAD` of `id` names.
pub(crate) fn load_page(
    root: &std::path::Path,
    xml: &str,
    id: &str,
) -> Result<render::tga::Image, String> {
    let file = xml
        .split('<')
        .filter(|t| t.starts_with("IFACETEXLOAD"))
        .find(|t| attr(t, "id").map(str::trim) == Some(id))
        .and_then(|t| attr(t, "file"))
        .ok_or(format!("interface.xml: no {id}"))?
        .trim();
    let path = rondata::artdata::resolve_art(root, file).ok_or(format!("{file}: absent"))?;
    let bytes = std::fs::read(&path).map_err(|e| format!("{file}: {e}"))?;
    render::tga::decode(&bytes).map_err(|e| format!("{file}: {e:?}"))
}

impl CapArt {
    fn load(root: &std::path::Path, xml: &str) -> Result<CapArt, String> {
        let txt = std::fs::read_to_string(root.join("interface.txt"))
            .map_err(|e| format!("interface.txt: {e}"))?;
        Ok(CapArt {
            layout: caps::CapLayout::parse(xml, &txt)?,
            resources: resources::ResourceLayout::parse(xml, &txt)?,
            score: score::ScoreArt::load(root, xml).ok(),
            common: load_page(root, xml, "TEX_COMMON")?,
        })
    }
}

/// **The frame's art**: interface.xml's layout, and each nation's atlas as
/// it is first asked for.
pub struct FrameArt {
    root: std::path::PathBuf,
    layout: MinimapLayout,
    left: left::LeftLayout,
    banner: banner::BannerLayout,
    right: right::RightLayout,
    selected: Option<selected::SelectedLayout>,
    /// Item 5686: `<IFACEMINILIBRARY>`'s `max_button_tex` on
    /// `TEX_LIBRARY_BACK`.
    mini_toggle: Option<left::Crop>,
    /// interface.xml's own `TEX_CIV` file, the fallback.
    default_civ: String,
    /// Item 4727: the clock's face, and `rules.xml`'s `gamespeeds`, the
    /// names `TurnControl::speed` indexes (`game_speeds`).
    face: Option<crate::selection::PlateFace>,
    panel_faces: Option<[crate::selection::PlateFace; 2]>,
    caption_face: Option<crate::selection::PlateFace>,
    label_face: Option<crate::selection::PlateFace>,
    note_face: Option<crate::selection::PlateFace>,
    progress_face: Option<crate::selection::PlateFace>,
    feedback: Option<(crate::selection::PlateFace, feedback::Scroll)>,
    pub speeds: Vec<String>,
    /// Item 4745: `rules.xml`'s `startingtechs`, whose first is the
    /// caption's age with no age type.
    pub start_ages: Vec<String>,
    /// Item 5566: each nation's `<LEADER>`s, in `rules.xml`'s order, one of
    /// which names a computer's seat.
    pub nations: Vec<rondata::lobby::Nation>,
    /// Item 4731: the slots' pictures, `None` where the install has none.
    pub slot_art: Option<std::sync::Arc<slots::SlotArt>>,
    caps: Option<std::sync::Arc<CapArt>>,
    /// Keyed by the atlas's code and whether the game has every age
    /// ([`library_file`]).
    #[allow(clippy::type_complexity)]
    cache: std::sync::Mutex<
        std::collections::BTreeMap<
            (Option<&'static str>, bool),
            Option<std::sync::Arc<MinimapFrame>>,
        >,
    >,
}

impl FrameArt {
    pub fn load(root: &std::path::Path) -> Result<FrameArt, String> {
        let xml = std::fs::read_to_string(root.join("Data").join("interface.xml"))
            .map_err(|e| format!("interface.xml: {e}"))?;
        let layout = MinimapLayout::parse(&xml)?;
        let left = left::LeftLayout::parse(&xml)?;
        let banner = banner::BannerLayout::parse(&xml)?;
        let right = right::RightLayout::parse(&xml)?;
        let selected = selected::SelectedLayout::parse(&xml).ok();
        let mini_toggle = mini_toggle_crop(&xml);
        let default_civ = xml
            .split('<')
            .filter(|t| t.starts_with("IFACETEXLOAD"))
            .find(|t| attr(t, "id") == Some("TEX_CIV"))
            .and_then(|t| attr(t, "file"))
            .ok_or("interface.xml: no TEX_CIV")?
            .to_string();
        let (file, ppem, ascent, height) = left::CLOCK_FACE;
        let face = crate::selection::PlateFace::load_face(root, file, ppem, ascent, height).ok();
        let panel_faces = left::PANEL_FACES
            .map(|(file, ppem, ascent, height)| {
                crate::selection::PlateFace::load_face(root, file, ppem, ascent, height).ok()
            })
            .into_iter()
            .collect::<Option<Vec<_>>>()
            .and_then(|v| <[_; 2]>::try_from(v).ok());
        let (file, ppem, ascent, height) = banner::CAPTION_FACE;
        let caption_face =
            crate::selection::PlateFace::load_face(root, file, ppem, ascent, height).ok();
        let (file, ppem, ascent, height) = market::LABEL_FACE;
        let label_face =
            crate::selection::PlateFace::load_face(root, file, ppem, ascent, height).ok();
        let (file, ppem, ascent, height) = selected::NOTE_FACE;
        let note_face =
            crate::selection::PlateFace::load_face(root, file, ppem, ascent, height).ok();
        let (file, ppem, ascent, height) = selected::PROGRESS_FACE;
        let progress_face =
            crate::selection::PlateFace::load_face(root, file, ppem, ascent, height).ok();
        let (file, ppem, ascent, height) = feedback::FACE;
        let feedback = crate::selection::PlateFace::load_face(root, file, ppem, ascent, height)
            .ok()
            .zip(feedback::Scroll::parse(&xml).ok());
        let rules = std::fs::read_to_string(root.join("Data").join("rules.xml")).ok();
        let categories = |id: &str| -> Vec<String> {
            rules
                .as_deref()
                .and_then(|x| {
                    let b = x
                        .split(&format!("<CATEGORIES id=\"{id}\""))
                        .nth(1)?
                        .split("</CATEGORIES>")
                        .next()?;
                    Some(
                        b.split('<')
                            .filter(|t| t.starts_with("CATEGORY "))
                            .filter_map(|t| attr(t, "name").map(String::from))
                            .collect(),
                    )
                })
                .unwrap_or_default()
        };
        let speeds = categories("gamespeeds");
        let start_ages = categories("startingtechs");
        let nations = rondata::lobby::Roster::read(root)
            .map(|r| r.nations)
            .unwrap_or_default();
        Ok(FrameArt {
            root: root.to_path_buf(),
            layout,
            left,
            banner,
            right,
            selected,
            mini_toggle,
            default_civ,
            face,
            panel_faces,
            caption_face,
            label_face,
            note_face,
            progress_face,
            feedback,
            speeds,
            start_ages,
            nations,
            slot_art: slots::SlotArt::load(root).ok().map(std::sync::Arc::new),
            caps: CapArt::load(root, &xml).ok().map(std::sync::Arc::new),
            cache: Default::default(),
        })
    }

    /// The caption's face, `FontFamily::get(fonts, 14, 1)`: the end
    /// window's line is written in it too (item 5679).
    pub fn caption_face(&self) -> Option<&crate::selection::PlateFace> {
        self.caption_face.as_ref()
    }

    /// The window cut from `code`'s atlas (`None`: interface.xml's own).
    pub fn frame(&self, code: Option<&'static str>) -> Option<std::sync::Arc<MinimapFrame>> {
        self.frame_for(code, true)
    }

    /// The window cut from `code`'s atlas, with the Library's back of a
    /// game of every age or not ([`library_file`]).
    pub fn frame_for(
        &self,
        code: Option<&'static str>,
        every_age: bool,
    ) -> Option<std::sync::Arc<MinimapFrame>> {
        let mut cache = self.cache.lock().ok()?;
        cache
            .entry((code, every_age))
            .or_insert_with(|| self.cut(code, every_age).ok().map(std::sync::Arc::new))
            .clone()
    }

    fn cut(&self, code: Option<&'static str>, every_age: bool) -> Result<MinimapFrame, String> {
        let file = code.map_or_else(
            || self.default_civ.clone(),
            |c| format!("art\\iface_{c}_assets.tga"),
        );
        let path =
            rondata::artdata::resolve_art(&self.root, &file).ok_or(format!("{file}: absent"))?;
        let bytes = std::fs::read(&path).map_err(|e| format!("{file}: {e}"))?;
        let atlas = render::tga::decode(&bytes).map_err(|e| format!("{file}: {e:?}"))?;
        let l = &self.layout;
        let back = Texels::crop(&atlas, l.back).ok_or("the back is off the atlas")?;
        if (back.w as i32) < l.size.0 || (back.h as i32) < l.size.1 {
            return Err(format!(
                "the back is smaller than the window's {:?}",
                l.size
            ));
        }
        let buttons = l
            .buttons
            .iter()
            .map(|&(r, t)| Texels::crop(&atlas, t).map(|x| (r, x)))
            .collect::<Option<Vec<_>>>()
            .ok_or("a button is off the atlas")?;
        let library_back = code.and_then(|c| {
            let file = library_file(c, every_age);
            let path = rondata::artdata::resolve_art(&self.root, &file)?;
            let bytes = std::fs::read(path).ok()?;
            render::tga::decode(&bytes).ok().map(std::sync::Arc::new)
        });
        let page = library_back
            .as_deref()
            .or_else(|| self.slot_art.as_ref()?.page("TEX_LIBRARY_BACK"));
        let mini_toggle = page
            .zip(self.mini_toggle)
            .and_then(|(p, c)| Texels::crop(p, c));
        Ok(MinimapFrame {
            size: l.size,
            map: l.map,
            back,
            buttons,
            peasant: l.peasant,
            left: self.left.compose(&atlas)?,
            mid_window: self.left.mid_window,
            clock: self.left.clock,
            face: self.face.clone(),
            slot_spans: self.left.slots.clone(),
            building: (
                left::compose(self.left.size, &self.left.building.0, &atlas)?,
                self.left.building.1.clone(),
            ),
            headings: self.left.headings,
            slot_art: self.slot_art.clone(),
            options: self.left.options,
            left_window: self.left.left_window,
            pause: self.left.pause,
            banner: self.banner.compose(&atlas)?,
            banner_layout: self.banner.clone(),
            caps: self.caps.clone(),
            civ: std::sync::Arc::new(atlas),
            right: self.right.clone(),
            selected: self.selected.clone(),
            panel_faces: self.panel_faces.clone(),
            caption_face: self.caption_face.clone(),
            label_face: self.label_face.clone(),
            note_face: self.note_face.clone(),
            progress_face: self.progress_face.clone(),
            feedback: self.feedback.clone(),
            library_back,
            mini_toggle,
        })
    }
}

impl MinimapFrame {
    /// The window's origin on a `size` frame: the map rectangle's corner
    /// put on [`crate::minimap::origin`].
    pub fn origin(&self, size: (i32, i32)) -> (i32, i32) {
        let (left, top) = crate::minimap::origin(size);
        (left - self.map.0, top - self.map.1)
    }

    /// **The bar's origin** (item 4724): the minimap window's, less
    /// `mid_window`'s corner in the bar.
    pub fn bar_origin(&self, size: (i32, i32)) -> (i32, i32) {
        let o = self.origin(size);
        (o.0 - self.mid_window.0, o.1 - self.mid_window.1)
    }

    /// **The left window with the clock written** (item 4727): `line`
    /// centred in the clock's box ([`left::write_clock`]); the window alone
    /// with no line or no face. Item 4731: `slots` drawn into the grid
    /// ([`slots::draw`]).
    #[cfg(test)]
    pub fn left_with(&self, line: Option<&str>, slots: &[slots::Slot]) -> Texels {
        self.left_with_sales(line, slots, &[])
    }

    /// **The left window with a Market's `sales` drawn** (item 4961,
    /// [`market::draw`]) over [`MinimapFrame::left_with`]'s.
    #[cfg(test)]
    pub fn left_with_sales(
        &self,
        line: Option<&str>,
        slots: &[slots::Slot],
        sales: &[market::Sale],
    ) -> Texels {
        let says = match sales {
            [] => market::Says::Nothing,
            _ => market::Says::Labels,
        };
        let sales = sales.to_vec();
        self.left_shown(false, line, slots, &[], &market::Window { sales, says })
    }

    /// The grid's buttons in the options' window, or in the buildings'.
    pub fn spans(&self, building: bool) -> &[left::Span] {
        if building {
            &self.building.1
        } else {
            &self.slot_spans
        }
    }

    /// **The left window whole**, its options' window the buildings' where
    /// `building` ([`Panels::building`], item 5676): that one's two
    /// headings are written over their bars, `0xd4d4d4` in the clock's face
    /// (`FontFamily::get(&fonts, 12, -1)`) by `write_cent_l`. The options
    /// of `on` are lit ([`lit_options`]).
    pub fn left_shown(
        &self,
        building: bool,
        line: Option<&str>,
        slots: &[slots::Slot],
        on: &[i32],
        market: &market::Window,
    ) -> Texels {
        let mut win = if building {
            self.building.0.clone()
        } else {
            self.left.clone()
        };
        if let (true, Some(face)) = (building, &self.face) {
            for (rect, (_, text)) in self.headings.iter().zip(left::HEADINGS) {
                left::write_cent_ink(&mut win, face, *rect, text, [0xd4; 3], true);
            }
        }
        if let Some(art) = &self.slot_art {
            slots::draw(&mut win, self.spans(building), art.cells.0, art, slots, on);
            // Item 4934: a Library's window in the grid's place.
            if let (Some(lib), Some(o)) = (&art.library, self.library_origin())
                && slots.iter().any(library::is_window)
            {
                let back = self
                    .library_back
                    .as_deref()
                    .or_else(|| art.page("TEX_LIBRARY_BACK"));
                if let Some(back) = back {
                    library::draw(&mut win, o, art, back, lib, slots);
                }
            }
            if let Some(m) = &art.market {
                market::draw(
                    &mut win,
                    &self.slot_spans,
                    art.cells.0,
                    art,
                    m,
                    &market.sales,
                );
            }
            // Items 4963 and 5755: the labels, or why the window sells nothing.
            if let Some(face) = &self.label_face {
                match &market.says {
                    market::Says::Nothing => {}
                    market::Says::Labels => {
                        market::labels(&mut win, &self.slot_spans, art.cells.0, face);
                    }
                    market::Says::Line(line) => market::write(&mut win, self.options, face, line),
                }
            }
        }
        // Item 4943: an empty line writes nothing (`msg.curr_len` 0).
        if let (Some(line), Some(face)) = (line.filter(|l| !l.is_empty()), &self.face) {
            left::write_clock(&mut win, face, self.clock, line);
        }
        win
    }

    /// **`IFACELIBRARY`'s corner in the left window** (item 4934): the
    /// grid's first cell's corner moved by [`LIBRARY_FROM_GRID`].
    pub fn library_origin(&self) -> Option<(i32, i32)> {
        let &(x0, y0, ..) = self.slot_spans.first()?;
        Some((x0 + LIBRARY_FROM_GRID.0, y0 + LIBRARY_FROM_GRID.1))
    }

    /// The window's texel at screen `(x, y)`, the buttons over the back, or
    /// `None` off the window. Item 4764: the idle citizens' button only
    /// while `idle` ([`idle_lit`]); without it the back shows there.
    pub fn texel(&self, (ox, oy): (i32, i32), x: i32, y: i32, idle: bool) -> Option<[u8; 4]> {
        let (u, v) = (x - ox, y - oy);
        for (i, ((bl, bt, bw, bh), t)) in self.buttons.iter().enumerate().rev() {
            if !idle && self.peasant == Some(i) {
                continue;
            }
            let (bu, bv) = (u - bl, v - bt);
            if (0..*bw).contains(&bu) && (0..*bh).contains(&bv) {
                let c = t.at(bu as usize, bv as usize);
                if c[3] > 0 {
                    return Some(c);
                }
            }
        }
        let (w, h) = (self.back.w as i32, self.back.h as i32);
        ((0..w).contains(&u) && (0..h).contains(&v)).then(|| self.back.at(u as usize, v as usize))
    }

    /// The window as layers for the screen pass, the clock's `line` in
    /// the bar's box.
    #[allow(clippy::too_many_arguments)]
    pub fn layers(
        &self,
        size: (i32, i32),
        building: bool,
        line: Option<&str>,
        slots: &[slots::Slot],
        on: &[i32],
        market: &market::Window,
        figures: Option<caps::Figures>,
        panel: Option<selected::Panel>,
        caption: Option<&str>,
        idle: bool,
    ) -> Vec<crate::gpu::ScreenLayer> {
        let o = self.origin(size);
        let (x1, y1) = (
            (o.0 + self.back.w as i32).min(size.0),
            (o.1 + self.back.h as i32).min(size.1),
        );
        // Item 4738: the bar's right side, the parent's, under the
        // minimap's window, whose back runs to x 655.
        let mut v = Vec::new();
        if let Some((t, c)) = self.right_side(size, panel) {
            let (x1, y1) = (
                (c.0 + t.w as i32).min(size.0),
                (c.1 + t.h as i32).min(size.1),
            );
            v.extend(layers_of(size, (c.0.max(0), x1, c.1.max(0), y1), |x, y| {
                texel_of(&t, c, x, y).filter(|t| t[3] > 0)
            }));
        }
        v.extend(layers_of(size, (o.0.max(0), x1, o.1.max(0), y1), |x, y| {
            self.texel(o, x, y, idle)
        }));
        // Item 4724: the bar's left window; item 4727, its clock.
        let b = self.bar_origin(size);
        let win = self.left_shown(building, line, slots, on, market);
        let (x1, y1) = (
            (b.0 + win.w as i32).min(size.0),
            (b.1 + win.h as i32).min(size.1),
        );
        v.extend(layers_of(size, (b.0.max(0), x1, b.1.max(0), y1), |x, y| {
            texel_of(&win, b, x, y)
        }));
        v.extend(self.top_layers(size, figures, caption));
        v
    }

    /// **The layers of a closed bar** (item 5562, `docs/CLIENT_INPUT.md`
    /// §124.6): `display`, the left window while its panel stands (`left`),
    /// and the screen's top. The minimap's window draws nothing of its own
    /// (`IFaceMiniMap::on_redraw@008152e0` asks `opened`). The two panels
    /// that stand against the minimap are not drawn, and no pixel here was
    /// compared with the original's.
    pub fn closed_layers(
        &self,
        size: (i32, i32),
        left: Option<Texels>,
        figures: Option<caps::Figures>,
        caption: Option<&str>,
    ) -> Vec<crate::gpu::ScreenLayer> {
        let b = self.bar_origin(size);
        let display = self.right.compose_display(&self.civ, size.0).ok();
        let display = display.map(|(t, (x, y))| (t, (b.0 + x, b.1 + y)));
        let mut v = Vec::new();
        for (t, c) in display.into_iter().chain(left.map(|t| (t, b))) {
            let (x1, y1) = (
                (c.0 + t.w as i32).min(size.0),
                (c.1 + t.h as i32).min(size.1),
            );
            v.extend(layers_of(size, (c.0.max(0), x1, c.1.max(0), y1), |x, y| {
                texel_of(&t, c, x, y).filter(|t| t[3] > 0)
            }));
        }
        v.extend(self.top_layers(size, figures, caption));
        v
    }

    /// The mini library's toggle, the banner, the population box and the
    /// resources box, which the bar's opening does not move.
    fn top_layers(
        &self,
        size: (i32, i32),
        figures: Option<caps::Figures>,
        caption: Option<&str>,
    ) -> Vec<crate::gpu::ScreenLayer> {
        let mut v = Vec::new();
        // Item 5686: the mini library's toggle, white, the same up, hovered
        // and down; under the banner, whose shadow falls on it.
        if let Some(t) = &self.mini_toggle {
            let r = mini_library_button(size);
            v.extend(texel_layers(size, t, (r.x, r.y)));
        }
        // Item 4737: the banner at the screen's top; item 4745, its
        // caption.
        let c = self.banner_layout.origin(size.0);
        let banner = self.banner_with(caption);
        let (x1, y1) = (
            (c.0 + banner.w as i32).min(size.0),
            (c.1 + banner.h as i32).min(size.1),
        );
        v.extend(layers_of(size, (c.0.max(0), x1, c.1.max(0), y1), |x, y| {
            texel_of(&banner, c, x, y)
        }));
        // Item 4739: the population box.
        if let Some((t, c)) = self.cap_box(size, figures) {
            let (x1, y1) = (
                (c.0 + t.w as i32).min(size.0),
                (c.1 + t.h as i32).min(size.1),
            );
            v.extend(layers_of(size, (c.0.max(0), x1, c.1.max(0), y1), |x, y| {
                texel_of(&t, c, x, y).filter(|t| t[3] > 0)
            }));
        }
        // Item 4742: the resources box.
        if let Some((t, c)) = self.resource_box(figures) {
            let (x1, y1) = (
                (c.0 + t.w as i32).min(size.0),
                (c.1 + t.h as i32).min(size.1),
            );
            v.extend(layers_of(size, (c.0.max(0), x1, c.1.max(0), y1), |x, y| {
                texel_of(&t, c, x, y).filter(|t| t[3] > 0)
            }));
        }
        v
    }

    /// **The military tally** as layers (item 4761, [`tally`]): `lines`
    /// right-aligned above the bar's right end, in the caption's face.
    pub fn tally_layers(&self, size: (i32, i32), lines: &[String]) -> Vec<crate::gpu::ScreenLayer> {
        let Some(face) = &self.caption_face else {
            return Vec::new();
        };
        window_layers(size, &tally::compose(size, face, lines))
    }

    /// **The score list's page 0** as layers (item 5566, [`score`]).
    pub fn page_layers(
        &self,
        size: (i32, i32),
        lines: &[score::Line],
    ) -> Vec<crate::gpu::ScreenLayer> {
        let art = self
            .caps
            .as_ref()
            .and_then(|c| Some((c, c.score.as_ref()?)));
        let (Some(face), Some((caps, art))) = (&self.caption_face, art) else {
            return Vec::new();
        };
        window_layers(size, &art.compose(size, face, &caps.common, lines))
    }

    /// **The banner with its caption** (item 4745, [`banner`]):
    /// `write_cent_l` of `caption` in the banner's span from y −2 to 23, in
    /// the caption's face and colour, over the composed crops. The banner
    /// alone without a caption or the face.
    pub fn banner_with(&self, caption: Option<&str>) -> Texels {
        let mut t = self.banner.clone();
        if let (Some(line), Some(face)) = (caption, &self.caption_face) {
            let rect = (0, banner::CAPTION_Y.0, t.w as i32, banner::CAPTION_Y.1);
            left::write_cent_ink(&mut t, face, rect, line, banner::CAPTION_INK, false);
        }
        t
    }

    /// **The resources box composed** (item 4742, [`resources`]) with
    /// `figures`' goods under its `strip` flags (item 5560), and its
    /// corner; `None` without its art or figures.
    pub fn resource_box(&self, figures: Option<caps::Figures>) -> Option<(Texels, (i32, i32))> {
        let (art, f) = (self.caps.as_ref()?, figures?);
        art.resources
            .compose(
                &f.goods,
                f.strip,
                &art.common,
                &self.civ,
                self.caption_face.as_ref(),
            )
            .ok()
    }

    /// **The bar's right side composed** (item 4738, [`right`]) on a
    /// `size` frame, and its corner on the screen. Item 4748: `panel`'s
    /// frame ([`selected`]) over it, at `right_window`'s corner.
    pub fn right_side(
        &self,
        size: (i32, i32),
        panel: Option<selected::Panel>,
    ) -> Option<(Texels, (i32, i32))> {
        let (mut t, (x, y)) = self.right.compose(&self.civ, size.0).ok()?;
        let b = self.bar_origin(size);
        let c = (b.0 + x, b.1 + y);
        // Item 4908: a group's panel is its members' buttons alone.
        if let (Some(p), Some(l), Some(w), Some(slot)) = (
            panel.as_ref().filter(|p| !p.group.is_empty()),
            &self.selected,
            self.right.window(size.0),
            &self.slot_art,
        ) {
            let at = (b.0 + w.0, b.1 + w.1);
            for (m, (x0, y0, x1, y1)) in p.group.iter().zip(l.multi_buttons(p.group.len())) {
                // Item 4939: a pooled button, `clip_scale` clear.
                selected::object_button(
                    &mut t,
                    c,
                    (x0 + at.0, y0 + at.1, x1 + at.0, y1 + at.1),
                    m.picture
                        .and_then(|f| match f {
                            selected::Face::Building(r) => slot.building(r),
                            selected::Face::Unit(r, tier) => slot.unit(r, tier),
                        })
                        .map(|(page, cell, _)| (page, cell)),
                    None,
                    slot.overlay(false),
                    m.health,
                    m.mana,
                );
            }
            return Some((t, c));
        }
        if let (Some(p), Some(l), Some(art), Some(w)) =
            (panel, &self.selected, &self.caps, self.right.window(size.0))
        {
            let at = (b.0 + w.0, b.1 + w.1);
            let mut layers = l.layers(at, p.team, p.capital, &p.stats);
            // Item 4986: `draw_progress`' bar, `TEX_COMMON` in `WHITE`.
            if let Some(pr) = &p.progress {
                layers.push(caps::Layer {
                    atlas: caps::Atlas::Common,
                    tint: caps::Tint::White,
                    pieces: l.progress_pieces(
                        l.progress_bar,
                        (at.0, at.1 + self.progress_wrap(pr)),
                        pr,
                    ),
                });
            }
            let span = (c.0, c.1, c.0 + t.w as i32, c.1 + t.h as i32);
            let over = caps::paint_layers(span, &layers, &art.common, &self.civ).ok()?;
            let dst = t.rgba.as_chunks_mut::<4>().0;
            for (d, s) in dst.iter_mut().zip(over.rgba.as_chunks::<4>().0) {
                left::over(d, *s);
            }
            let local = |(x0, y0, x1, y1): left::Span| (x0 - c.0, y0 - c.1, x1 - c.0, y1 - c.1);
            let moved = |(x0, y0, x1, y1): left::Span| (x0 + at.0, y0 + at.1, x1 + at.0, y1 + at.1);
            // Item 4754: the `object` button, a child of the window, over
            // its frame: the type's picture, the overlay and the bar.
            if let Some(slot) = &self.slot_art {
                // Item 4939: the template, `clip_scale` set by `init`.
                let face = p.picture.and_then(|f| match f {
                    selected::Face::Building(r) => slot.building(r),
                    selected::Face::Unit(r, tier) => slot.unit(r, tier),
                });
                selected::object_button(
                    &mut t,
                    c,
                    moved(l.object),
                    face.map(|(page, cell, _)| (page, cell)),
                    face.map(|(.., clip)| clip),
                    slot.overlay(false),
                    p.health,
                    p.mana,
                );
            }
            // Item 4952: the `disband` button, its crop 1:1, no overlay.
            if p.disband {
                let (span, crop) = l.disband;
                selected::object_button(
                    &mut t,
                    c,
                    moved(span),
                    Some((&art.common, crop)),
                    None,
                    None,
                    None,
                    None,
                );
            }
            // Item 4752: `draw_build_name`'s line, `FontFamily::get(fonts,
            // 12, 1)` (the clock's face), `write_cent_l` in `name`, white
            // over a black shadow.
            if let Some(face) = &self.face {
                left::write_clock(&mut t, face, local(moved(l.name)), &p.title);
            }
            if let Some([bold, plain]) = &self.panel_faces {
                // Item 4750: each figure's line, `write_cent_l` over its
                // back; item 4752: in the window's face, `FontFamily::get(
                // fonts, 10, -1)`, size 10 in `def_style` 1, `arialbd`.
                for (_, _, span, s) in l.stat_pieces(at, &p.stats) {
                    left::write_clock(&mut t, bold, local(span), &s.line);
                }
                // `draw_hitpoints`: `FontFamily::get(fonts, 10, 0)`, `arial`,
                // white, no shadow (`COLOR_NONE`), in `hitpoints`.
                if let Some(h) = &p.hits {
                    left::write_cent(&mut t, plain, local(moved(l.hitpoints)), h, false);
                }
            }
            // Item 4986: `draw_progress`' line, in `progress_bar_text`:
            // the 12 face, or the 10 (`small_progress_text`) where
            // `setup_progress_bar_and_button` finds `msg + " XXX%"` wider.
            if let (Some(pr), Some(face12)) = (&p.progress, &self.progress_face) {
                let r = moved(l.progress_text);
                let wide = face12.text_width(&pr.probe()).unwrap_or(0) > r.2 - r.0;
                let face = match (&self.panel_faces, wide) {
                    (Some([_, plain]), true) => plain,
                    _ => face12,
                };
                // Item 5608: where it wraps, its first row stands on the
                // rectangle's top (`Buffer::wrap`), one reading.
                let rows = self.progress_lines(pr);
                let (l, top, rt, bottom) = local(r);
                let first = if rows.len() > 1 {
                    top + face.height()
                } else {
                    bottom
                };
                for (y, row) in (first..).step_by(face.height().max(1) as usize).zip(&rows) {
                    selected::write_progress(&mut t, face, (l, top, rt, y), row);
                }
            }
            // Item 4975: `draw_build_text`'s note, in `text`.
            if let (Some(face), Some(note)) = (&self.note_face, &p.note) {
                // A wrapped progress line pushes its top (item 5618).
                let mut r = local(moved(l.text));
                r.1 += p.progress.as_ref().map_or(0, |p| self.progress_wrap(p));
                selected::write_note(&mut t, face, r, note);
            }
        }
        Some((t, c))
    }

    /// **The population box composed** (item 4739, [`caps`]) on a `size`
    /// frame with `figures`, and its corner; `None` without its art or
    /// figures.
    pub fn cap_box(
        &self,
        size: (i32, i32),
        figures: Option<caps::Figures>,
    ) -> Option<(Texels, (i32, i32))> {
        let art = self.caps.as_ref()?;
        art.layout
            .compose(size, figures?, &art.common, &self.civ)
            .ok()
    }
}

pub(crate) fn texel_of(t: &Texels, (ox, oy): (i32, i32), x: i32, y: i32) -> Option<[u8; 4]> {
    let (u, v) = (x - ox, y - oy);
    let (w, h) = (t.w as i32, t.h as i32);
    ((0..w).contains(&u) && (0..h).contains(&v)).then(|| t.at(u as usize, v as usize))
}

/// **The bar's clock line in `world`** (item 4727): the speed's name off
/// `rules.xml`'s `gamespeeds`, at the world's speed, and the clock of its
/// frame ([`left::clock_line`]). `None` without the frame's art or a name.
/// Item 4943: under the world's standing pause, its graphic tick's face.
pub fn clock_line(world: &crate::world::World) -> Option<String> {
    let art = world.frame_art.as_ref()?;
    let speed = art.speeds.get(usize::from(world.speed))?;
    Some(left::clock_line(speed, world.runner.frame(), world.pause))
}

/// **`IFACELIBRARY`'s corner from the grid's first cell** (item 4934),
/// measured on run1935's photograph: the back's greyed epochs (its
/// pixels 130..310 × 110..160) sit at screen (0, 855) there and at
/// (3, 854) with no move.
pub const LIBRARY_FROM_GRID: (i32, i32) = (-3, 1);

/// **The bar's slots in `world`** for `who`'s selection `sel` (item
/// 4731, [`slots::selected`]); empty without the slots' art.
pub fn bar_slots(
    world: &crate::world::World,
    who: sim::Player,
    sel: &[sim::observe::ObjId],
) -> Vec<slots::Slot> {
    let Some(art) = world.frame_art.as_ref().and_then(|a| a.slot_art.clone()) else {
        return Vec::new();
    };
    slots::selected(world.runner.sim(), &world.names.roster, &art, who, sel)
}

/// **A Market's sales among `slots`** for `who` (item 4961,
/// [`market::sales`]).
#[cfg(test)]
pub fn bar_sales(
    world: &crate::world::World,
    who: sim::Player,
    slots: &[slots::Slot],
) -> Vec<market::Sale> {
    market::sales(world.runner.sim(), who, slots)
}

/// **What a Market's window shows beside `slots`**, its options, for
/// `input` on a `size` window (item 5755): its sales and what it writes.
pub fn market_window(
    world: &crate::world::World,
    input: &crate::input::Input,
    slots: &[slots::Slot],
    size: (i32, i32),
) -> market::Window {
    let (sim, sel) = (world.runner.sim(), input.bar_selection());
    // The prices are the Market's leader's.
    let owner = sel.first().map_or(input.player, |id| id.who);
    let mut sales = market::sales(sim, owner, slots);
    // The one the mouse holds, by its cell's rectangle.
    let held = input
        .pressed
        .filter(|r| input.hover.is_some_and(|at| r.contains(at.0, at.1)));
    if let Some(rect) = held.filter(|_| !sales.is_empty()) {
        let cells = laid_cells(world, input, size);
        let held = cells.iter().find(|c| c.rect == rect).map(|c| c.slot.grid);
        sales.iter_mut().for_each(|s| s.held = Some(s.grid) == held);
    }
    let says = market::says(sim, &world.names.roster, input.player, sel);
    market::Window { sales, says }
}

/// **Whether the bar's art is laid for `who`** (item 4910,
/// `docs/RENDERER.md` §6.28): the console's frame and its slot art, the
/// two [`laid_cells`] asks. With it, the cells are the original's whole
/// panel: a selection they lay nothing for is one the original's
/// `make_options` adds nothing to (the Woodcutter's Camp under the fresh
/// profile), not one whose boxes must stand in.
pub fn bar_laid(world: &crate::world::World, who: sim::Player) -> bool {
    console_frame(world, who).is_some_and(|f| f.slot_art.is_some())
}

/// **A window of the bar's that takes the mouse** (item 5517,
/// `docs/CLIENT_INPUT.md` §115.8): each takes its own presses and releases
/// and issues nothing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BarWindow {
    Options,
    MiniMap,
    Selected,
    Garrison,
    /// `IFaceWindow`, the parent of the two above: what they leave of it.
    Right,
    Resources,
}

/// `IFaceSelected`'s width and height at `right_window`'s corner, and
/// `IFaceGarrison`'s left and right insets in it, as the original's
/// `rect_client` has them at 1920 x 1080 (§115.8; another size not run).
const SELECTED_SIZE: (i32, i32) = (294, 158);
const GARRISON_INSET: (i32, i32) = (298, 15);

/// Under a closed bar (item 5562, §124.3; run2883b's packet): what the
/// selected panel accepts at its corner, `<BUTTON name="queue_streamlined">`'s
/// own rectangle from (0, 0) (`IFaceSelected::check_mouse_accept@00826d30`);
/// and the garrison's left inset, four past `main_streamlined`'s 626.
const CLOSED_SELECTED_TAKES: (i32, i32) = (61, 39);
const CLOSED_GARRISON_LEFT: i32 = 630;

fn at_bar((bx, by): (i32, i32), (x0, y0, x1, y1): left::Span) -> crate::hud::Rect {
    crate::hud::Rect {
        x: bx + x0,
        y: by + y0,
        w: x1 - x0,
        h: y1 - y0,
    }
}

/// **Which of the bar's panels the selection shows** (item 5538, §118.5;
/// `IFaceMain::update_visibility@00809980` :38-:236).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Panels {
    /// The left window's one, whichever: the options', the buildings' and
    /// the Market's stand on one rectangle.
    pub options: bool,
    /// Item 5676: that one is the buildings', `iface_options_building`.
    pub building: bool,
    /// The Library's, over the whole of `left_window`, in its place.
    pub library: bool,
    pub selected: bool,
    /// The garrison's, or the air garrison's in its place.
    pub garrison: bool,
}

/// **`update_visibility`'s rule for `input`'s selection.** Nothing standing
/// is selected: every panel is hidden, unless a good or an item of the map's
/// is (`good_ox`, `item_ox`). Else the selected panel and the options'
/// show. The garrison's shows for one object alone (`position_windows
/// @00809250` hides it under two captains or more) that is the console's,
/// an ally's, a building it has infiltrated or, once the game is decided,
/// anyone's (item 5720), and a building only
/// finished; never for a Library (`0x1b3`), whose own window takes the
/// options' place where the leader's first stands and shows
/// ([`slots::library_window`]).
///
/// The original's question of a decided game is `semaphore & 0x50`, the
/// options' `0x40` ([`slots::shows`]). Under a playback's `0x10` a selection
/// seats the console on its owner (§158.4), which is not built.
///
/// Under a closed bar the two side windows stand only for a selection
/// [`interface_shows`] answers for (item 5562, §124.3).
pub fn panels(world: &crate::world::World, input: &crate::input::Input) -> Panels {
    if input.bar_closed && !interface_shows(world, input) {
        return Panels::default();
    }
    let sim = world.runner.sim();
    let who = input.player;
    let mut p = Panels::default();
    // Who owns it, and the building.
    let mut captains = Vec::new();
    for o in &input.selection {
        let unit = sim
            .units
            .iter()
            .find(|u| u.alive() && u.owner == o.who && u.index == o.o);
        if let Some(u) = unit {
            p.selected = true;
            if u.captain {
                captains.push((o.who, None));
            }
        } else if let Some(b) = sim
            .buildings
            .iter()
            .find(|b| b.owner == o.who && b.index == o.o && b.alive)
        {
            p.selected = true;
            captains.push((o.who, Some(b)));
        }
    }
    if !p.selected {
        p.selected = input.good.is_some() || input.item.is_some();
        p.options = p.selected;
        return p;
    }
    p.options = true;
    // Item 5731: the leader's first Library is asked, not the selected.
    p.library = slots::library_window(sim, who, &input.selection);
    p.options = !p.library;
    if p.library {
        return p;
    }
    let [(owner, building)] = captains[..] else {
        return p;
    };
    let ours = owner == who || sim.is_ally(who, owner);
    let Some(b) = building else {
        p.garrison = ours || slots::shows(sim, who, owner, 0);
        return p;
    };
    let shown = ours || slots::shows(sim, who, owner, b.infiltrated);
    if !shown || !b.active {
        return p;
    }
    let ty = b.ty.map(|t| t as i32 + rondata::load::BASE_BUILDTYPES);
    p.building = ty.is_some_and(slots::windowed);
    p.garrison = ty != Some(slots::LIBRARY);
    p
}

/// **`GroupData::show_interface@0070ce70`** (item 5562, §124.6), asked
/// under a closed bar alone: the console's own group with a captain in it;
/// another's for a finished building that the console, or a leader in
/// mutual alliance with it, has infiltrated. Another's unit never: its
/// slot `+0xdc` returns 0. Not built: the build page with nobody selected
/// (`BUILD_OPTIONS`). One reading but for a city of the console's own and
/// nobody (run2883b, run2883).
fn interface_shows(world: &crate::world::World, input: &crate::input::Input) -> bool {
    let sim = world.runner.sim();
    let who = input.player;
    input.selection.iter().any(|o| {
        let building = sim
            .buildings
            .iter()
            .find(|b| b.owner == o.who && b.index == o.o && b.alive);
        if o.who == who {
            return building.is_some()
                || sim
                    .units
                    .iter()
                    .any(|u| u.alive() && u.owner == o.who && u.index == o.o && u.captain);
        }
        building.is_some_and(|b| {
            b.active
                && (0..8u8)
                    .any(|l| l != o.who && b.infiltrated & (1 << l) != 0 && sim.is_ally(who, l))
        })
    })
}

/// **How far right of its open place the minimap stands** (item 5562,
/// §124.3): nothing under an open bar; under a closed one
/// `IFaceMainBase::update_visibility@00811d40` moves `mid_window` until its
/// right edge is `right_window_rect`'s. The mouse and the picture both take
/// it from the open bar's place.
pub fn bar_shift(
    world: &crate::world::World,
    input: &crate::input::Input,
    size: (i32, i32),
) -> i32 {
    if !input.bar_closed {
        return 0;
    }
    console_frame(world, input.player)
        .and_then(|f| Some(f.right.window(size.0)?.2 - f.size.0 - f.mid_window.0))
        .unwrap_or(0)
}

/// **Whether a closed minimap's window takes a pixel** (item 5562,
/// §124.6): `IFaceMiniMap::check_mouse_accept@00815360` hands its own
/// coordinates to the map's test, so it takes the map's quad laid at the
/// window's corner, and only inside its own rectangle. `None` with the
/// bar open, or off the rectangle: the window is not asked.
pub fn closed_minimap_takes(
    world: &crate::world::World,
    input: &crate::input::Input,
    size: (i32, i32),
    (x, y): (i32, i32),
) -> Option<bool> {
    if !input.bar_closed {
        return None;
    }
    let frame = console_frame(world, input.player)?;
    let x = x - bar_shift(world, input, size);
    let window = at_bar(frame.origin(size), (0, 0, frame.size.0, frame.size.1));
    if !window.contains(x, y) {
        return None;
    }
    let back = world.minimap.as_ref()?;
    let (x, y) = (x + frame.map.0, y + frame.map.1);
    Some(crate::minimap::quad_accepts(size, back.extent, x, y))
}

/// **The bar's windows on a `size` screen**, a child ahead of its parent
/// (item 5517, §115.8): the first that contains a pixel has it, and where
/// none does the console has it, for the left two's parents pass a pixel
/// through. Those the selection hides are not among them ([`panels`], item
/// 5538): over the left window the world is behind, over the right one its
/// parent. Empty with no frame art, where no bar is drawn.
pub fn bar_windows(
    world: &crate::world::World,
    input: &crate::input::Input,
    size: (i32, i32),
) -> Vec<(BarWindow, crate::hud::Rect)> {
    let who = input.player;
    let Some(frame) = console_frame(world, who) else {
        return Vec::new();
    };
    let shown = panels(world, input);
    let b = frame.bar_origin(size);
    let o = frame.origin(size);
    let map = (0, 0, frame.size.0, frame.size.1);
    let closed = input.bar_closed;
    let mut v = Vec::new();
    if shown.options {
        v.push((BarWindow::Options, at_bar(b, frame.options)));
    }
    if shown.library {
        v.push((BarWindow::Options, at_bar(b, frame.left_window)));
    }
    // Closed, the minimap's window is no rectangle to the mouse
    // ([`closed_minimap_takes`]), and the right parent takes nothing.
    if !closed {
        v.push((BarWindow::MiniMap, at_bar(o, map)));
    }
    if let Some((_, y0, x1, y1)) = frame.right.window(size.0).filter(|_| closed) {
        let (x0, x1) = (frame.left_window.2, x1 - frame.size.0);
        if shown.selected {
            let (w, h) = CLOSED_SELECTED_TAKES;
            v.push((BarWindow::Selected, at_bar(b, (x0, y0, x0 + w, y0 + h))));
        }
        if shown.garrison {
            let garrison = (x0 + CLOSED_GARRISON_LEFT, y0, x1 - GARRISON_INSET.1, y1);
            v.push((BarWindow::Garrison, at_bar(b, garrison)));
        }
    }
    if let Some(right) = frame.right.window(size.0).filter(|_| !closed) {
        let (x0, y0, x1, y1) = right;
        if shown.selected {
            let selected = (x0, y0, x0 + SELECTED_SIZE.0, y0 + SELECTED_SIZE.1);
            v.push((BarWindow::Selected, at_bar(b, selected)));
        }
        if shown.garrison {
            let garrison = (x0 + GARRISON_INSET.0, y0, x1 - GARRISON_INSET.1, y1);
            v.push((BarWindow::Garrison, at_bar(b, garrison)));
        }
        v.push((BarWindow::Right, at_bar(b, right)));
    }
    if let Some(r) = strip_rects(world, input, &frame) {
        v.extend(
            [r.market, r.resource, r.infra].map(|s| (BarWindow::Resources, at_bar((0, 0), s))),
        );
    }
    v
}

/// The strip's rectangles under the `flags` the person has it in (item
/// 5560, `docs/CLIENT_INPUT.md` §124.5).
fn strip_rects(
    world: &crate::world::World,
    input: &crate::input::Input,
    frame: &MinimapFrame,
) -> Option<resources::Rects> {
    let f = cap_figures(world, input.player, input.strip)?;
    let art = frame.caps.as_ref()?;
    Some(art.resources.rects_of(&f.goods, f.strip))
}

/// **The strip's buttons as they stand** (items 5560 and 5561): each one
/// shown, what it does, and its rectangle on the screen. A sale's or a
/// purchase's is here lit or dark ([`crate::input::strip_trades`]).
pub fn strip_buttons(
    world: &crate::world::World,
    input: &crate::input::Input,
) -> Vec<(resources::Button, crate::hud::Rect)> {
    let laid = || {
        let f = cap_figures(world, input.player, input.strip)?;
        let frame = console_frame(world, input.player)?;
        let art = &frame.caps.as_ref()?.resources;
        Some(art.buttons_of(&f.goods, f.strip))
    };
    let v = laid().unwrap_or_default().into_iter();
    v.map(|(b, s)| (b, at_bar((0, 0), s))).collect()
}

/// **The mini library's button** while the window is shut, as every packet
/// has it (item 5538, §118.5): interface.xml's `toggle`, 99 by 11, at
/// `IFACEMINILIBRARY`'s top, 25, centred on the screen, the half pixel's
/// rounding the original's at nine sizes (item 5686). Drawn by
/// [`MinimapFrame::top_layers`]; the window its press opens is not built.
fn mini_library_button(size: (i32, i32)) -> crate::hud::Rect {
    crate::hud::Rect {
        x: (size.0 - 99 + 1) / 2,
        y: 25,
        w: 99,
        h: 11,
    }
}

/// **The buttons the original lays and ours does not press** (items 5517
/// and 5538, §115.9, §118.5), on a `size` screen: the minimap's four, the
/// idle citizens' dark or lit (item 5540: dark it is disabled and draws
/// nothing, and the hit test still answers it), the pause button, the right side's five and
/// `display`; the help and the menu; the strip's ([`strip_buttons`], which
/// ours presses since item 5560); the mini
/// library's; the queue column's ([`column`], items 5542 and 5617);
/// and the selected panel's, one for its object or one a member.
/// A press on one is the button's, and never the world's. A closed bar
/// (item 5562, §124.3) keeps `display`, the strip's, the mini library's and
/// the column's: the rest are hidden, and the selected panel's stand where
/// it takes no pixel.
pub fn drawn_buttons(
    world: &crate::world::World,
    input: &crate::input::Input,
    size: (i32, i32),
) -> Vec<crate::hud::Rect> {
    let who = input.player;
    let Some(frame) = console_frame(world, who) else {
        return Vec::new();
    };
    let (b, o) = (frame.bar_origin(size), frame.origin(size));
    let right = &frame.right;
    let mut v = Vec::new();
    if !input.bar_closed {
        let map = frame.buttons.iter();
        v.extend(map.map(|((x, y, w, h), _)| at_bar(o, (*x, *y, x + w, y + h))));
        v.push(at_bar(b, frame.pause));
        v.extend(right.button_spans(size.0).into_iter().map(|s| at_bar(b, s)));
        if let Some(two) = frame.caps.as_ref().and_then(|c| c.layout.buttons(size)) {
            v.extend(two.map(|s| at_bar((0, 0), s)));
        }
    }
    v.extend(right.display_span(size.0).map(|s| at_bar(b, s)));
    v.extend(strip_buttons(world, input).into_iter().map(|(_, r)| r));
    v.push(mini_library_button(size));
    let column = column::laid(world.runner.sim(), who, input.prefs.prefs, size.0);
    v.extend(column.into_iter().map(|(_, r)| r));
    if input.bar_closed {
        return v;
    }
    if let (Some(l), Some(w), Some(p)) = (
        &frame.selected,
        right.window(size.0),
        selected_panel(world, &input.selection),
    ) {
        let spans = match p.group.len() {
            0 => vec![l.object],
            n => l.multi_buttons(n),
        };
        let at = (b.0 + w.0, b.1 + w.1);
        v.extend(spans.into_iter().map(|s| at_bar(at, s)));
    }
    v
}

/// **`display`'s rectangle on a `size` screen** (item 5562, §124.6), the
/// button that closes the bar and opens it; the same either way.
pub fn display_button(
    world: &crate::world::World,
    input: &crate::input::Input,
    size: (i32, i32),
) -> Option<crate::hud::Rect> {
    let frame = console_frame(world, input.player)?;
    let span = frame.right.display_span(size.0)?;
    Some(at_bar(frame.bar_origin(size), span))
}

/// **The slots the window lays for `input`** (item 5392,
/// `docs/RENDERER.md` §6.28): a citizen's build page while one is open
/// ([`slots::page_arm`]), else the selection's ([`bar_slots`]), or what a
/// pick leaves of them ([`slots::under_a_pick`]; item 5698). The page stands
/// whole under a pick (run), and the Library's window, which hides the
/// options' (read).
pub fn laid_slots(world: &crate::world::World, input: &crate::input::Input) -> Vec<slots::Slot> {
    let sim = world.runner.sim();
    if let Some(page) = input.bar_page(sim)
        && let Some(art) = world.frame_art.as_ref().and_then(|a| a.slot_art.clone())
    {
        return slots::page_arm(sim, &world.names.roster, &art, input.player, page);
    }
    let laid = bar_slots(world, input.player, input.bar_selection());
    if !input.armed() || panels(world, input).library {
        return laid;
    }
    let rally = input.picking == Some(slots::OPTION_GATHER);
    slots::under_a_pick(sim, input.player, input.bar_selection(), laid, rally)
}

/// **The options lit in `input`'s bar** (item 5741, [`slots::lit`]).
pub fn lit_options(world: &crate::world::World, input: &crate::input::Input) -> Vec<i32> {
    slots::lit(world.runner.sim(), input.bar_selection())
}

/// **The cells the window lays for `input` on a `size` window** (item
/// 5392): [`laid_slots`] at their rectangles, and the skull's
/// ([`disband_cell`]). What the window draws, presses and hovers. A
/// slot's rectangle is the console frame's `bar_origin` plus the left
/// window's span for its grid cell ([`slots::draw`]'s; item 4845); empty
/// without the frame's art, where the window draws no bar. The tests ask
/// it too since the pass reader's F6 (item 5409): its test-only twin,
/// `bar_cells`, never saw a build page.
pub fn laid_cells(
    world: &crate::world::World,
    input: &crate::input::Input,
    size: (i32, i32),
) -> Vec<crate::hud::Cell> {
    let who = input.player;
    // Item 5562: a closed bar's left window is hidden with its panels, and
    // the skull stands where the selected panel takes no pixel.
    if input.bar_closed && !interface_shows(world, input) {
        return Vec::new();
    }
    let mut cells = match console_frame(world, who) {
        Some(frame) => match &frame.slot_art {
            Some(art) => {
                let building = panels(world, input).building;
                cells_of(&frame, art, laid_slots(world, input), size, building)
            }
            None => Vec::new(),
        },
        None => Vec::new(),
    };
    if !input.bar_closed {
        cells.extend(disband_cell(world, who, &input.selection, size));
    }
    // Item 5608: the queue's and the garrison's, under either bar.
    let panels = buttons::laid(world, input, size);
    cells.extend(panels.iter().map(|b| b.cell()));
    cells
}

/// `slots` at the screen rectangles their buttons stand in.
fn cells_of(
    frame: &MinimapFrame,
    art: &slots::SlotArt,
    slots: Vec<slots::Slot>,
    size: (i32, i32),
    building: bool,
) -> Vec<crate::hud::Cell> {
    let (bx, by) = frame.bar_origin(size);
    slots
        .into_iter()
        .filter_map(|slot| {
            // Item 4934: the Library's window lays its own rectangles.
            if library::is_window(&slot) {
                let (ox, oy) = frame.library_origin()?;
                let (l, t, w, h) = art.library.as_ref()?.rect(&slot)?;
                let rect = crate::hud::Rect {
                    x: bx + ox + l,
                    y: by + oy + t,
                    w,
                    h,
                };
                return Some(crate::hud::Cell { slot, rect });
            }
            let i = usize::try_from(slot.grid.1 * art.cells.0 + slot.grid.0).ok()?;
            let &(x0, y0, x1, y1) = frame.spans(building).get(i)?;
            // Item 5538: the options' window cuts its buttons (their first
            // row stands one above it), and that row is the world's.
            let (l, t, r, b) = frame.options;
            let span = (x0.max(l), y0.max(t), x1.min(r), y1.min(b));
            let rect = at_bar((bx, by), span);
            Some(crate::hud::Cell { slot, rect })
        })
        .collect()
}

/// **The skull as a cell on a `size` window** (item 4970,
/// `docs/RENDERER.md` §6.28): where [`MinimapFrame::right_side`] draws the
/// selected panel's `disband` button (item 4952), its rectangle on the
/// screen, `right_window`'s corner plus `<BUTTON name="disband">`'s, laying
/// `OPTION_DISBAND` ([`crate::hud::Cell::event`]). `None` where the panel
/// draws no skull or the frame no panel.
pub fn disband_cell(
    world: &crate::world::World,
    who: sim::Player,
    sel: &[sim::observe::ObjId],
    size: (i32, i32),
) -> Option<crate::hud::Cell> {
    let frame = console_frame(world, who)?;
    let (l, _, w) = (
        frame.selected.as_ref()?,
        frame.caps.as_ref()?,
        frame.right.window(size.0)?,
    );
    if !selected_panel(world, sel)?.disband {
        return None;
    }
    let b = frame.bar_origin(size);
    let ((x0, y0, x1, y1), _) = l.disband;
    Some(crate::hud::Cell {
        slot: slots::Slot {
            option: slots::OPTION_DISBAND,
            ty: -1,
            disable: 0,
            grid: (-1, -1),
        },
        rect: crate::hud::Rect {
            x: b.0 + w.0 + x0,
            y: b.1 + w.1 + y0,
            w: x1 - x0,
            h: y1 - y0,
        },
    })
}

/// **The selected panel in `world`** for `who`'s selection `sel` (item
/// 4748, [`selected`]): one object, its owner's `TeamColor::get_unit`, and
/// whether it is a city's capital. A group (item 4908) is
/// [`group_panel`]'s; `None` for none.
///
/// Item 4928: `None` too for an object that does not stand.
/// `IFaceSelected::update_selected@00823790` reads `objects[who][o]`
/// with no test, because the selection holds only live objects; a
/// selection naming none (run1814b's walk has no `0/2007` at 3294) draws
/// no panel, not an empty frame with no title and no picture.
pub fn selected_panel(
    world: &crate::world::World,
    sel: &[sim::observe::ObjId],
) -> Option<selected::Panel> {
    if sel.len() > 1 {
        return group_panel(world, sel);
    }
    let [o] = sel else {
        return None;
    };
    let sim = world.runner.sim();
    let capital = sim.cities.cities.iter().any(|c| {
        c.alive
            && c.capital
            && c.owner == o.who
            && sim
                .buildings
                .get(c.building)
                .is_some_and(|b| b.index == o.o)
    });
    let b = sim
        .buildings
        .iter()
        .find(|b| b.owner == o.who && b.index == o.o && b.alive);
    if b.is_none() {
        return unit_panel(world, o);
    }
    Some(selected::Panel {
        team: render::silhouette::team_unit(o.who),
        capital,
        stats: building_stats(sim, o),
        title: b
            .map(|b| build_title(sim, &world.names.builds, b))
            .unwrap_or_default(),
        hits: b
            .filter(|_| selected::PROFILE_PREFS_2)
            .map(|b| format!("{}/{}", b.health, b.hits)),
        // Item 4754: the `object` button's picture and bar.
        picture: b.and_then(|b| b.ty).map(selected::Face::Building),
        health: b.map(|b| (b.health, b.hits)),
        mana: None,
        group: Vec::new(),
        // Item 4952: the skull, for the console's Library or Market.
        disband: o.who == world.console
            && b.and_then(|b| b.ty)
                .is_some_and(|t| slots::disbands(sim, t)),
        // Item 5618: beside a progress line `on_redraw@00826420` writes it
        // only while no button is laid past the queue's head (`mixed_queue`).
        note: b.filter(|b| b.queue.items.len() < 2).and_then(|b| {
            build_note(
                sim,
                world.console,
                &world.names.techs,
                b,
                world.graphic_tick,
            )
        }),
        progress: b.and_then(|b| build_progress(sim, world.console, &world.names, b)),
    })
}

/// **`update_progress@00824d20`'s line for the building `b`** (item 4986,
/// `docs/RENDERER.md` §6.28), its last arm: an unfinished building
/// (vtable `+0x4c` 0) the console owns writes [`selected::CONSTRUCTING`]
/// with its name (`+0x10c`), and the figure is `job_counter` (`+0x48`)
/// over `construct_time(0)` (vtable `+0x18c`,
/// [`sim::Sim::construct_time_of`]).
///
/// Not built: the function's gate past the console's own (an ally's, an
/// infiltrated one's, the display's reveal), and its other arms: the limits
/// that hold a trainer's queue ([`buttons::progress`] is the queue's own,
/// item 5608), a launch.
fn build_progress(
    sim: &sim::Sim,
    console: sim::Player,
    names: &crate::hud::Names,
    b: &sim::cities::building::Building,
) -> Option<selected::Progress> {
    if b.owner != console {
        return None;
    }
    let at = sim.buildings.iter().position(|x| std::ptr::eq(x, b))?;
    // Item 5644: a city's assimilation is asked ahead of its queue.
    if let Some(c) = buttons::assimilating(sim, at) {
        return Some(selected::Progress::new(
            selected::ASSIMILATING,
            sim.assimilation_elapsed(c, sim.frame),
            i64::from(sim.tables.tuning.assimilation_timer),
        ));
    }
    // Item 5608: a finished one's is its queue's.
    if b.active {
        return buttons::progress(sim, names, at);
    }
    let name = names.builds.get(b.ty?)?;
    Some(selected::Progress::new(
        &selected::CONSTRUCTING.replace("$BUILDINGNAME0", name),
        i64::from(b.job_counter),
        i64::from(sim.construct_time_of(at)),
    ))
}

/// **`draw_build_text@0081f0c0`'s note** for the building `b` (items
/// 4975, 4977, `docs/RENDERER.md` §6.28) at the panel's clock `tick`.
/// Both arms ask a finished building (vtable `+0x4c`) the console owns,
/// and the type's own index (`type +4`), not `is`:
/// - `0x1b3`, the Library ([`library_note`]);
/// - `0x1b4`, the Market: nothing in its own queue (`BuildData::queued`,
///   `+0x82`), the console with no Caravan (`get_units(0x3b, 0)`) and none
///   queued (`get_queued(0x3b, …)`), each the line's count with its grafts
///   ([`sim::Sim::line_count`]); then `city_num` 1 writes
///   [`selected::CARAVAN_NOTE`], raised to fit, and more than 1
///   [`selected::CARAVANS_NOTE`] at the pen's top, only while
///   [`selected::blink_on`].
///
/// An unfinished building's arm (item 4984) writes nothing: it puts
/// "Under Construction: " (`+0xa370`), the percentage and "%" (`+0xa140`)
/// into the shared `msg` (`0xed6730`, the listing at `0x81f915..0x81f99e`)
/// and falls through; `update_progress@00824d20` refills `msg` with
/// "Constructing $BUILDINGNAME0" (`+0xa154`) before
/// `setup_progress_bar_and_button` reads it, the progress line's (4984a).
fn build_note(
    sim: &sim::Sim,
    console: sim::Player,
    techs: &[String],
    b: &sim::cities::building::Building,
    tick: i64,
) -> Option<selected::Note> {
    if b.owner != console || !b.active {
        return None;
    }
    let ti = rondata::load::BASE_BUILDTYPES + i32::try_from(b.ty?).ok()?;
    let note = |line: &str, raise| selected::Note {
        line: line.to_string(),
        raise,
    };
    match ti {
        slots::LIBRARY => library_note(sim, console, techs, tick).map(|l| note(&l, true)),
        slots::MARKET if b.queue.items.is_empty() => {
            let caravans: i32 = [false, true]
                .map(|q| sim.line_count(console, sim::ids::ty::CARAVAN, q))
                .iter()
                .sum();
            match sim.city_num(console) {
                _ if caravans != 0 => None,
                1 => Some(note(selected::CARAVAN_NOTE, true)),
                n if n > 1 && selected::blink_on(tick) => {
                    Some(note(selected::CARAVANS_NOTE, false))
                }
                _ => None,
            }
        }
        _ => None,
    }
}

/// **The Library's arm** of `draw_build_text` (item 4977): the console's
/// next age, `BASE_AGETYPES` plus its `ages` (`LeaderDataEncrypt +0xdc`),
/// when it `is_age_type` (vtable `+0x34`), `type_avail(t, 1)` is not 0,
/// `TypeData::can_pay_cost(who, -1, -1, 1)` (vtable `+0x84`; the whole
/// stockpile, [`sim::Sim::type_affordable`]) is not 0, and it is neither
/// being researched (`LeaderData::researching`) nor held (`has_tech`):
/// [`selected::AGE_NOTE`] with the age's name, while [`selected::blink_on`].
fn library_note(
    sim: &sim::Sim,
    console: sim::Player,
    techs: &[String],
    tick: i64,
) -> Option<String> {
    let (tree, setup) = (&sim.tables.tech_tree, &sim.tables.setup);
    let p = sim.tech.get(usize::from(console))?;
    let k = usize::try_from(p.ages).ok()?;
    let t = (*tree.ages.get(k)?)?;
    let name = techs.get(k)?;
    (sim.type_avail(console, t) != 0
        && sim.type_affordable(console, t, true) != 0
        && !sim.researching(console, t)
        && !tree.has_tech(setup, p, t)
        && selected::blink_on(tick))
    .then(|| selected::AGE_NOTE.replace("$AGENAME0", name))
}

/// **A group's panel** (item 4908, `docs/RENDERER.md` §6.28):
/// `IFaceSelected::update_selected@00823790`'s `multi` arm lays one pool
/// button per member that is alive (`+8 & 1`) and passes vtable `+0xe8`
/// (`UnitData::is_captain`, the unit's `captain`; a building passes), in the selection's order: `IFACEBUTTON_UNIT` for a unit,
/// `IFACEBUTTON_BUILDING` for a building, each drawn as the one object's
/// button is (`IFaceButton::on_redraw@007fc730`; `select_multi` adds only
/// a building's gatherers' heads, not built). `on_redraw@00826420` draws
/// no frame, name, figures or tiles for a group. `None` where no member
/// stands.
fn group_panel(
    world: &crate::world::World,
    sel: &[sim::observe::ObjId],
) -> Option<selected::Panel> {
    let sim = world.runner.sim();
    let group: Vec<selected::Member> = sel
        .iter()
        .filter_map(|o| {
            if let Some(ui) = sim
                .units
                .iter()
                .position(|u| u.alive() && u.owner == o.who && u.index == o.o)
            {
                let u = &sim.units[ui];
                let ty = u.ty?;
                let ages = sim.tech.get(o.who as usize).map_or(0, |p| p.ages);
                return u.captain.then_some(selected::Member {
                    picture: Some(selected::Face::Unit(ty, selected::unit_tier(ages))),
                    health: Some((u.health.clamp(0, u.max_health), u.max_health)),
                    mana: craft_bar(sim, ui),
                });
            }
            let b = sim
                .buildings
                .iter()
                .find(|b| b.owner == o.who && b.index == o.o && b.alive)?;
            Some(selected::Member {
                picture: b.ty.map(selected::Face::Building),
                health: Some((b.health, b.hits)),
                mana: None,
            })
        })
        .collect();
    let first = sel.first()?;
    (!group.is_empty()).then(|| selected::Panel {
        team: render::silhouette::team_unit(first.who),
        capital: false,
        stats: Vec::new(),
        title: String::new(),
        hits: None,
        picture: None,
        health: None,
        mana: None,
        group,
        disband: false,
        note: None,
        progress: None,
    })
}

/// **The selected panel's unit arm** (item 4890, `docs/RENDERER.md`
/// §6.28): one unit of `o`'s, alive.
/// - the title, `draw_unit_name@00820ff0`: the unit's vtable `+0x10c`,
///   `UnitData::say_name@006108a0`, which for any type but a merchant's
///   three is the type's `display_name` (`+0x74`); in `draw_build_name`'s
///   face and ink (`FontFamily::get(fonts, 12, 1)`, white over black);
/// - the figures, [`unit_stats`];
/// - the `object` button, `IFACEBUTTON_UNIT`: the type's picture for the
///   owner's age tier ([`selected::unit_tier`]), and its bar, the hits
///   left (`+0x11c` less `UnitData::total_damage`) of `+0x11c`, and
///   the craft's bar over it ([`craft_bar`]).
fn unit_panel(world: &crate::world::World, o: &sim::observe::ObjId) -> Option<selected::Panel> {
    let sim = world.runner.sim();
    let ui = sim
        .units
        .iter()
        .position(|u| u.alive() && u.owner == o.who && u.index == o.o)?;
    let u = &sim.units[ui];
    let ty = u.ty?;
    let ages = sim.tech.get(o.who as usize).map_or(0, |p| p.ages);
    Some(selected::Panel {
        team: render::silhouette::team_unit(o.who),
        capital: false,
        stats: unit_stats(sim, ui, world.console),
        title: world.names.units.get(ty).cloned().unwrap_or_default(),
        hits: None,
        picture: Some(selected::Face::Unit(ty, selected::unit_tier(ages))),
        health: Some((u.health.clamp(0, u.max_health), u.max_health)),
        mana: craft_bar(sim, ui),
        group: Vec::new(),
        disband: false,
        note: None,
        // Item 5618: the site it is at work on; item 5643: its spell.
        progress: buttons::site(sim, world.console, o)
            .and_then(|b| build_progress(sim, world.console, &world.names, &sim.buildings[b]))
            .or_else(|| buttons::cast_progress(world, o)),
    })
}

/// **The `object` button's craft bar** (item 4981,
/// `IFaceButton::on_redraw@007fc730`'s block after the hits bar):
/// `(mana_left, mana)` for a unit that is no decoy (`unit_masks & 1`
/// clear), with a `mana`, that `is_spellcaster` and, where it
/// `is_supply`, `is_gov_hero` — [`unit_stats`]' craft test without its
/// seat: the button asks no owner. A decoy's arm, its `decoy_time` over
/// the leader's `get_decoy_time` in the same blue, is not built (4981a).
fn craft_bar(sim: &sim::Sim, ui: usize) -> Option<(i32, i32)> {
    use sim::ai::ai_load::uflags2;
    let u = sim.units.get(ui)?;
    let cols = sim.tables.unit_types.get(u.ty?)?.cols;
    (!u.decoy
        && cols.flag2(uflags2::CASTER)
        && (!cols.flag2(uflags2::SUPPLY_OR_HERO) || cols.flag(GOV_HERO))
        && sim.unit_mana(ui) != 0)
        .then(|| (sim.mana_left(ui), sim.unit_mana(ui)))
}

/// `UnitData::is_gov_hero@0046ce70`'s bit: `unit_flags & 0x4000000`
/// (`UnitTypeData +0x2b4`, `OBJ_MASK`'s digit 1).
const GOV_HERO: u32 = 0x0400_0000;

/// **`draw_stat@008214d0`'s figures for a unit** (item 4890), in
/// [`selected::STAT_ORDER`]: the cases a unit's own figures decide, each
/// under its case's test; none for a decoy (`unit_masks & 1`).
/// - 1, the attack: the type's (`+0x1e8`) over ten, a bonus
///   `(attack + 5 − type's) / 10` after a `+` where it is not zero; none
///   with no attack;
/// - 0, the armor: `armor()` under the type's (`+0x214`), else the type's
///   and the difference after a `+` where there is one;
/// - 3, the range: with an attack and a type `max_range`, `max_range()`,
///   or `min_range()` `->` it where there is a least range;
/// - 13, the splash: the type's `splash_area` where it and the attack are
///   not zero;
/// - 9, the craft (item 4913): `mana_left` `/` `mana`, for a unit of the
///   console's (`who`) that `is_spellcaster` (`unit_flags2 & 2`) with a
///   `mana`, and, where it `is_supply` (`unit_flags2 & 0x40`), only if it
///   `is_gov_hero` (`unit_flags & 0x4000000`). Its place is a `stat_long`
///   row ([`selected::fill`]).
///
/// The cases a building's arm or a state no door gives decides are not
/// built (`docs/RENDERER.md` §6.28): the second range under FLAGS `k`,
/// cloak (4, 5), entrench (6), decoy (11), airbase (12),
/// infiltrated (14), supply (16, 17, siege only) and attrition (18, while
/// the mark stands). Garrison (7), power (8), supplies (10) and radius
/// (19) never draw for a unit.
pub fn unit_stats(sim: &sim::Sim, ui: usize, who: sim::Player) -> Vec<selected::Stat> {
    use sim::combat::Obj;
    if sim.units.get(ui).is_none_or(|u| u.decoy) {
        return Vec::new();
    }
    let me = Obj::Unit(ui);
    let p = sim.profile(me);
    let craft = sim.units[ui].owner == who && craft_bar(sim, ui).is_some();
    let with_bonus = |base: String, bonus: i32| {
        if bonus == 0 {
            base
        } else {
            format!("{base}+{bonus}")
        }
    };
    let line = |case: usize| -> Option<String> {
        match case {
            1 => (p.attack != 0).then(|| {
                with_bonus(
                    (p.attack / 10).to_string(),
                    (5 - p.attack + sim.attack_of(me)) / 10,
                )
            }),
            0 => {
                let armor = sim.armor_of(me);
                Some(if armor < p.armor {
                    armor.to_string()
                } else {
                    with_bonus(p.armor.to_string(), armor - p.armor)
                })
            }
            3 => (p.attack != 0 && p.max_range != 0).then(|| {
                let r = sim.max_range_of(me);
                if p.min_range != 0 {
                    format!("{}->{r}", p.min_range)
                } else {
                    r.to_string()
                }
            }),
            13 => (p.attack != 0 && p.splash_area != 0).then(|| p.splash_area.to_string()),
            9 => craft.then(|| format!("{}/{}", sim.mana_left(ui), sim.unit_mana(ui))),
            _ => None,
        }
    };
    selected::STAT_ORDER
        .iter()
        .filter_map(|&case| {
            Some(selected::Stat {
                case,
                line: line(case)?,
            })
        })
        .collect()
}

/// **`draw_build_name@00820c30`'s line** for building `b` (item 4752):
/// with no city, the type's name; a building of a city that is no city
/// centre (`is(VILLAGE)` false), `$BUILDINGTYPE0 -- $CITYNAME1`
/// (`loc_str_array +0xa2e4`); a city centre, `$CITYNAME1 --
/// $BUILDINGTYPE0` (`+0xa30c`) over the city and the type, which writes the
/// type first; the Forbidden City, `$CITYNAME0` (`+0xa2f8`). The type's
/// name is `buildingrules.xml`'s `NAME`; the type's own vtable `+0x9c`,
/// which may take a nation's `alternatenames.xml`, is unread (4752c).
pub fn build_title(
    sim: &sim::Sim,
    names: &[String],
    b: &sim::cities::building::Building,
) -> String {
    let ty = b.ty.and_then(|t| names.get(t)).cloned().unwrap_or_default();
    let Some(c) = b.city else {
        return ty;
    };
    let city = sim.city_name(c).unwrap_or_default();
    if ty == "Forbidden City" {
        city.to_string()
    } else {
        format!("{ty} -- {city}")
    }
}

/// **`draw_stat@008214d0`'s figures for a building** (item 4750), in
/// [`selected::STAT_ORDER`]: the six cases run1814b's capital shows, each
/// under the test its case makes, and no other (4750b).
/// - 1, the attack: the type's (`+0x1e8`) over ten, and the bonus
///   `(attack + 5 − type's) / 10` after a `+` where it is not zero;
/// - 0, the armor: `armor()` under the type's (`+0x214`), else the type's
///   and the difference after a `+` where there is one;
/// - 3, the range: `max_range()` (`BuildData::max_range`);
/// - 7, the garrison: `num_inside` `/` `get_garrison_limit`, finished;
/// - 8, the arrows: `get_garrison_arrows` `/` `get_most_shots`, finished;
/// - 19, the radius: a city centre's `CityData::get_radius`.
///
/// The `+` separator (`loc_str_array +0xa258`) is unread; the arrows take
/// the building's own `garrison_attack` without the squads' sum, which no
/// public door gives (4750b).
pub fn building_stats(sim: &sim::Sim, o: &sim::observe::ObjId) -> Vec<selected::Stat> {
    use sim::combat::Obj;
    let Some((gi, b)) = sim
        .buildings
        .iter()
        .enumerate()
        .find(|(_, b)| b.owner == o.who && b.index == o.o && b.alive)
    else {
        return Vec::new();
    };
    let me = Obj::Building(gi);
    let p = sim.profile(me);
    let attack = sim.attack_of(me);
    let with_bonus = |base: String, bonus: i32| {
        if bonus == 0 {
            base
        } else {
            format!("{base}+{bonus}")
        }
    };
    let line = |case: usize| -> Option<String> {
        match case {
            1 => (p.attack != 0 && p.max_range != 0)
                .then(|| with_bonus((p.attack / 10).to_string(), (5 - p.attack + attack) / 10)),
            0 => {
                let armor = sim.armor_of(me);
                Some(if armor < p.armor {
                    armor.to_string()
                } else {
                    with_bonus(p.armor.to_string(), armor - p.armor)
                })
            }
            3 => (p.attack != 0 && p.max_range != 0).then(|| sim.max_range_of(me).to_string()),
            7 => {
                let limit = sim.garrison_limit(gi);
                (b.active && limit != 0).then(|| format!("{}/{limit}", sim.num_inside(gi)))
            }
            8 => (b.active && p.attack != 0).then(|| {
                let arrows = sim::combat::garrison_arrows(
                    attack,
                    p.base_arrows,
                    p.most_shots,
                    b.garrison_attack,
                );
                format!("{arrows}/{}", p.most_shots)
            }),
            19 => b
                .city
                .filter(|&c| sim.cities.cities[c].building == gi)
                .map(|c| sim.radius_of(c).to_string()),
            _ => None,
        }
    };
    selected::STAT_ORDER
        .iter()
        .filter_map(|&case| {
            Some(selected::Stat {
                case,
                line: line(case)?,
            })
        })
        .collect()
}

/// **The population box's figures in `world`** for `who` (item 4739):
/// `LeaderData +0x940` over `+0x7e4`, the muster's `control` over its
/// `cap`, and `get_total_cities` over `get_city_limit`.
pub fn cap_figures(
    world: &crate::world::World,
    who: sim::Player,
    strip: u32,
) -> Option<caps::Figures> {
    let sim = world.runner.sim();
    let m = sim.roster.muster.get(who as usize)?;
    let l = sim.economy.ledgers.get(who as usize)?;
    // Item 4742: each good `type_avail` gives, its stockpile and income;
    // `draw_cap`'s least `resource_cap` of them, from 15,984 (999 × 16).
    let avail: [bool; 6] = std::array::from_fn(|g| sim.type_avail(who, g) != 0);
    let goods = resources::Goods {
        shown: std::array::from_fn(|g| avail[g].then(|| (l.bucket[g], l.income[g]))),
        cap: (0..6)
            .filter(|&g| avail[g])
            .map(|g| l.cap[g])
            .fold(15_984, i32::min),
        prices: if resources::Area::Market.shows_open(strip) && has_market(sim, who) {
            sim.market_offer(who)
        } else {
            [None; 6]
        },
        gatherers: if resources::Area::Infra.shows_open(strip) {
            sim.gatherers(who)
        } else {
            [(0, 0); 6]
        },
    };
    Some(caps::Figures {
        pop: m.control,
        pop_cap: m.cap,
        cities: sim.total_cities(who),
        city_limit: sim.city_limit(who),
        goods,
        strip,
    })
}

/// **`LeaderData::has_market@006d5410`**: a finished Market of `who`'s own.
fn has_market(sim: &sim::Sim, who: sim::Player) -> bool {
    use sim::cities::build::{Ident, is};
    let market = |t| is(&sim.tables.build_types, t, Ident::Market);
    let mut own = sim.buildings.iter().filter(|b| b.alive && b.owner == who);
    own.any(|b| b.active && b.ty.is_some_and(market))
}

/// **The caption's line in `world`** for `who` (item 4745,
/// [`banner::caption_line`]): the tribe's name and the age's, the age type
/// `ages` owned names (`TechTree::ages`, Classical first), or with none
/// owned `rules.xml`'s first `startingtechs`.
pub fn caption(world: &crate::world::World, who: sim::Player) -> Option<String> {
    let art = world.frame_art.as_ref()?;
    let sim = world.runner.sim();
    let tree = &sim.tables.tech_tree;
    let p = sim.tech.get(who as usize)?;
    let tribe = tree.tribes.get(p.tribe).map(|t| t.name.as_str());
    let age = match usize::try_from(p.ages).ok()?.checked_sub(1) {
        None => art.start_ages.first()?.clone(),
        Some(n) => tree.types.get((*tree.ages.get(n)?)?)?.name.clone(),
    };
    Some(banner::caption_line(tribe, &age))
}

/// **The military tally's lines in `world`** for `who` (item 4761,
/// [`tally::military_lines`]): the units of the scene and the cities
/// alive and owned, `city_num`'s count.
pub fn tally_lines(world: &crate::world::World, who: sim::Player) -> Vec<String> {
    let sim = world.runner.sim();
    let cities = sim
        .cities
        .cities
        .iter()
        .filter(|c| c.alive && c.owner == who)
        .count() as i32;
    let scene = world.runner.scene(None);
    tally::military_lines(&scene, &world.names.units, who, cities)
}

/// `StatWin` composed, as layers at its corner.
fn window_layers(size: (i32, i32), t: &Texels) -> Vec<crate::gpu::ScreenLayer> {
    texel_layers(size, t, tally::origin(size))
}

/// The clear-backed picture `t` as layers, its corner at `c`.
fn texel_layers(size: (i32, i32), t: &Texels, c: (i32, i32)) -> Vec<crate::gpu::ScreenLayer> {
    let (x1, y1) = (
        (c.0 + t.w as i32).min(size.0),
        (c.1 + t.h as i32).min(size.1),
    );
    layers_of(size, (c.0.max(0), x1, c.1.max(0), y1), |x, y| {
        texel_of(t, c, x, y).filter(|t| t[3] > 0)
    })
}

/// **A building's queue and garrison** as layers (item 5608, [`buttons`]).
pub fn button_layers(
    world: &crate::world::World,
    input: &crate::input::Input,
    size: (i32, i32),
) -> Vec<crate::gpu::ScreenLayer> {
    let Some((t, c)) = buttons::compose(world, input, size) else {
        return Vec::new();
    };
    texel_layers(size, &t, c)
}

/// **The queue's column** as layers (item 5617, [`column`]).
pub fn column_layers(
    world: &crate::world::World,
    input: &crate::input::Input,
    size: (i32, i32),
) -> Vec<crate::gpu::ScreenLayer> {
    let Some((t, c)) = column::compose(world, input, size) else {
        return Vec::new();
    };
    texel_layers(size, &t, c)
}

/// **The score list's `page` laid** for `who` on a screen `size` (items 5566
/// and 5601, [`score`] and [`pages`]): empty without its art or its face.
pub fn score_lines(
    world: &crate::world::World,
    who: sim::Player,
    page: u32,
    size: (i32, i32),
) -> Vec<score::Line> {
    let laid = || {
        let nations = &world.frame_art.as_ref()?.nations;
        let f = console_frame(world, who)?;
        let (face, art) = (f.caption_face.as_ref()?, f.caps.as_ref()?.score.as_ref()?);
        let sim = world.runner.sim();
        let rows = match page {
            score::DEFAULT_MODE => {
                return Some(score::lines(sim, who, size, nations, face, art));
            }
            pages::ECONOMY => pages::economy(&sim.economy_page(who), &world.names),
            pages::MARKET => {
                let names = &world.names;
                let coinage = names.tech_tree.iter().position(|&t| t == pages::COINAGE);
                let coinage = coinage.and_then(|r| names.techs.get(r)).map_or("", |s| s);
                pages::market(&sim.market_page(who), &names.builds, coinage)
            }
            pages::LIBRARY => pages::library(&sim.library_page(who), &world.names.builds),
            group_page::GROUPS => group_page::groups(sim, who, &world.names),
            pages::TECHNOLOGY => pages::technology(&sim.upgrades_open(who), &world.names.builds),
            pages::DIPLOMACY => {
                let leaders = score::leaders(sim, who, nations);
                pages::diplomacy(score::rules(sim, who), &leaders)
            }
            pages::WONDERS => {
                let leaders = score::leaders(sim, who, nations);
                let name = |w: usize| leaders.get(w).map_or(String::new(), |l| l.name.clone());
                pages::wonders(&sim.wonders_page(who), &name, &world.names.builds)
            }
            _ => return None,
        };
        let h = size.1 - tally::BOTTOM_MARGIN;
        let wide = |s: &str| art.width(face, s);
        Some(pages::lay(&rows, h, &wide, face.height(), art.pointer().0))
    };
    laid().unwrap_or_default()
}

/// **The score list's lines under the mouse** (item 5566,
/// `docs/CLIENT_INPUT.md` §136): each line's rectangle on the screen and its
/// what it is of; the military page lays none, nor a hidden list.
pub fn score_spots(
    world: &crate::world::World,
    input: &crate::input::Input,
    size: (i32, i32),
) -> Vec<(score::Spot, crate::hud::Rect)> {
    match input.stat_mode {
        _ if input.stats_hidden => Vec::new(),
        page => score::spots(size, &score_lines(world, input.player, page, size)),
    }
}

/// **`StatWin` as layers** on `input`'s page: the military page for 1, and
/// for the rest the lines [`score_lines`] lays (`docs/CLIENT_INPUT.md` §137.3).
/// A hidden list draws nothing.
pub fn score_layers(
    f: &MinimapFrame,
    world: &crate::world::World,
    input: &crate::input::Input,
    size: (i32, i32),
) -> Vec<crate::gpu::ScreenLayer> {
    let who = input.player;
    match input.stat_mode {
        _ if input.stats_hidden => Vec::new(),
        score::PHOTOGRAPH_MODE => f.tally_layers(size, &tally_lines(world, who)),
        page => f.page_layers(size, &score_lines(world, who, page, size)),
    }
}

/// **The feedback line** as layers (item 5685, [`feedback`]): the box and
/// its text while the line stands at the window's `graphic_tick`.
pub fn feedback_layers(
    f: &MinimapFrame,
    world: &crate::world::World,
    input: &crate::input::Input,
    size: (i32, i32),
) -> Vec<crate::gpu::ScreenLayer> {
    let laid = || {
        let (face, scroll) = f.feedback.as_ref()?;
        let said = input.feedback.standing(world.graphic_tick);
        let line = said.or_else(|| input.feedback.asked(input.picking))?;
        let laid = feedback::lay(face, line, size.0)?;
        let t = feedback::compose(scroll, &f.civ, face, &laid, said.is_some()).ok()?;
        Some(texel_layers(size, &t, (laid.span.0, laid.span.1)))
    };
    laid().unwrap_or_default()
}

/// **Whether the idle citizens' button is lit** for `who` in `world` (item
/// 4764; `docs/RENDERER.md` §6.25): `IFaceMiniMap::update_visibility@008154c0`,
/// which `Game::loop_render` reaches on every rendered frame through
/// `IFaceMainBase::update_visibility`, enables `cycle_peasant` while the
/// leader's `leader_flags & 0x80000` is set and otherwise disables it and
/// sets its `flags & 8`, on which `IFaceButton::on_redraw@007fc730` draws
/// nothing. The bit is the sim's [`sim::leaders::LeadersState::citizen_thought`].
pub fn idle_lit(world: &crate::world::World, who: sim::Player) -> bool {
    let sim = world.runner.sim();
    sim.leaders
        .citizen_thought
        .get(who as usize)
        .copied()
        .unwrap_or(false)
}

/// **The console's frame** in `world`: the atlas its nation and age pick.
pub fn console_frame(
    world: &crate::world::World,
    who: sim::Player,
) -> Option<std::sync::Arc<MinimapFrame>> {
    let art = world.frame_art.as_ref()?;
    let sim = world.runner.sim();
    let code = sim.tech.get(who as usize).and_then(|p| {
        let t = sim.tables.tech_tree.tribes.get(p.tribe)?;
        civ_code(t.build_continent, p.ages)
    });
    let setup = &sim.tables.setup;
    let every_age = setup.starting_age == 0 && setup.ending == 7;
    art.frame_for(code, every_age).or_else(|| art.frame(None))
}

#[cfg(test)]
pub(crate) mod tests;
