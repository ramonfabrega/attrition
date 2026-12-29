use super::*;

/// The switch, branch by branch: a value of each arm, and a default.
#[test]
fn the_codes_are_age_update_s() {
    assert_eq!(civ_code(0, 0), Some("MD0"));
    assert_eq!(civ_code(3, 2), Some("AS0"));
    assert_eq!(civ_code(4, 0), Some("SA0"));
    assert_eq!(civ_code(8, 1), Some("SA0"));
    assert_eq!(civ_code(6, 0), Some("IRO"));
    assert_eq!(civ_code(9, 0), None);
    assert_eq!(civ_code(1, 3), Some("NE3"));
    assert_eq!(civ_code(8, 4), Some("EIN"));
    assert_eq!(civ_code(9, 4), None);
    assert_eq!(civ_code(9, 5), Some("IND"));
    assert_eq!(civ_code(0, 7), Some("MOD"));
}

/// The layout as interface.xml writes it, on a cut of its own text.
#[test]
fn the_layout_reads_the_window() {
    let xml = r#"<IFACEMINIMAP name="main" left="0" top="0" width="332" height="196">
 <IFACERECT name="map" left="10" top="26" width="317" height="159"/>
 <IFACETEX name="back" texture="TEX_CIV" id="0" left="173" top="315" width="339" height="197"/>
 <BUTTON name="cycle_military" left="11" top="138" width="47" height="47">
 <IFACETEX name="tex" texture="TEX_CIV" left="87" top="51" width="47" height="47"/>
 </BUTTON>
 </IFACEMINIMAP>"#;
    let l = MinimapLayout::parse(xml).expect("the window parses");
    assert_eq!(l.size, (332, 196));
    assert_eq!(l.map, (10, 26, 317, 159));
    assert_eq!(l.back, (173, 315, 339, 197));
    assert_eq!(l.buttons, vec![((11, 138, 47, 47), (87, 51, 47, 47))]);
}

/// **`RUN1814B_3294_MINIMAP_FRAME`** (item 4694; `docs/RENDERER.md`
/// §6.10): on run1814b's frame 3294, the pixels of the minimap's window
/// whose frame texel and its eight neighbours are opaque, `[pixels, the
/// photograph's within two levels of the atlas, ours within two levels of
/// the photograph's with no frame drawn, ours with it, the photograph's
/// mean luma, ours with no frame, ours with it]`, the lumas ×10 and
/// rounded (0.299 R + 0.587 G + 0.114 B).
/// The photograph parts from the atlas on 1,418, 1,380 of them on the idle
/// citizens' button, which theirs draws dark (4694a).
/// Item 4764: the button hidden while the console's `leader_flags &
/// 0x80000` is clear ([`super::idle_lit`]), so the back shows there, as in
/// the photograph. The mask grows by 492 (the button's part-transparent
/// texels' neighbours, now on the opaque back): pixels 32,483 → 32,975, the
/// composition and ours 31,065 → 32,937; luma ×10 944 → 940 the
/// photograph's, ours 968 → 938. Seen red on the old code at a prediction
/// of 32,483, exit 101. What parts is 38 pixels at x 366..400, y 954..975,
/// white in the photograph, none on the button.
/// Item 4895: every row on [`RUN1814B_DRAWN`], the frame the photograph
/// drew; here the bare still's luma ×10 1,020 → 1,021, the rest as found.
pub(crate) const RUN1814B_3294_MINIMAP_FRAME: [usize; 7] =
    [32_975, 32_937, 24, 32_937, 940, 1_021, 938];

/// **`RUN1814B_3294_LEFT_WINDOW`** (item 4724; `docs/RENDERER.md`
/// §6.11): on the same frame, the bar's left window's opaque pixels on the
/// frame, `[pixels, the photograph's within two levels of the composition,
/// ours within two levels of the photograph's with no frame drawn, ours
/// with it, the photograph's mean luma, ours with no frame, ours with it]`,
/// the lumas as [`RUN1814B_3294_MINIMAP_FRAME`]'s.
/// The photograph parted from the composition on the five slots that hold
/// a button's picture (4724b), 11,850, until item 4731, and in the clock's box on 217 of
/// 3,800 (item 4727, §6.12): the last digit, ours `9` on 3295's clock and
/// theirs `8`, and the glyphs' faint edges.
/// Item 4727: 45,964 → 49,547, the box and the clock's line; luma ×10 459
/// → 418.
/// Item 4731: 49,547 → 61,397, the five slots' pictures and overlays
/// ([`super::slots`]), 11,850 pixels; luma ×10 418 → 516, the
/// photograph's. What parts is the clock's 217.
/// Item 4895: on [`RUN1814B_DRAWN`] the clock reads `00:03:38`, the
/// photograph's: 61,397 → 61,431, the composition and the still.
pub(crate) const RUN1814B_3294_LEFT_WINDOW: [usize; 7] = [61_614, 61_431, 0, 61_431, 516, 820, 516];

/// **`RUN1814B_3294_BANNER`** (item 4737; `docs/RENDERER.md` §6.14): on
/// the same frame, the banner's opaque pixels at the screen's top, the
/// fields as [`RUN1814B_3294_LEFT_WINDOW`]'s. The photograph parts from
/// the composition where the caption's text lies (4737a): 861 pixels, every
/// one in x 881..1037, y 4..17, `Nubians: Ancient Age`.
/// Item 4737: ours 0 → 8,749, the three crops; luma ×10 650 → 506.
/// Item 4745: 8,749 → 9,483, the caption ([`super::banner::caption_line`])
/// in `georgiab` 14, `d4d4d4`; luma ×10 506 → 615, the photograph's. What
/// parts is 127 glyph-edge texels, every one in x 882..1035, y 5..17, the
/// pen and every glyph registered (4745a).
pub(crate) const RUN1814B_3294_BANNER: [usize; 7] = [9_610, 9_483, 0, 9_483, 615, 650, 615];

/// **`RUN1814B_3294_CAPS`** (item 4739; `docs/RENDERER.md` §6.15): on the
/// same frame, the population box's opaque pixels at the screen's top
/// right, the fields as [`RUN1814B_3294_LEFT_WINDOW`]'s: the two backs,
/// pictures and figures and the divider between them ([`super::caps`]).
/// Seen red at zero: `[999, 999, 0, 999, 1224, 816, 1224]` with the
/// pictures and figures alone, then `[2788, 2763, 2, 2763, 647, 812, 647]`
/// with the backs. What parts is seven pixels on the figures' top row,
/// y 5, olive in theirs where ours is the back (4739a). The border around
/// the box is not drawn (4739b).
/// Item 4895: on [`RUN1814B_DRAWN`], `draw_cap_area`'s chrome (`borders[3]`
/// round `cap_area` and round the help and menu buttons, the divider
/// between them) and the two buttons ([`super::caps`]): the box 2,847 →
/// 5,575 pixels, the composition and ours 2,840 → 5,568, every new pixel
/// within two levels; luma ×10 649 → 641 the photograph's, ours 648 →
/// 641. What parts is 4739a's seven. Seen red at the old pin, exit 101.
pub(crate) const RUN1814B_3294_CAPS: [usize; 7] = [5_575, 5_568, 2, 5_568, 641, 799, 641];

/// **`RUN1814B_3294_RESOURCES`** (item 4742; `docs/RENDERER.md` §6.16):
/// on the same frame, the resources box's opaque pixels at the screen's
/// top left, the fields as [`RUN1814B_3294_LEFT_WINDOW`]'s: the three
/// areas' borders, the fold button, the commerce cap, the dividers and a
/// row per good ([`super::resources`]), with the goods of the record the
/// photograph prints (ours on 3284; 4742a). Seen red at zero:
/// `[11986, 11827, 0, 11677, 642, 646, 649]`, ours 0 before. What parts on
/// the composition is 159 pixels: 90 in the closed areas' buttons, columns
/// 6..9 and 136..139, where `tile_random` starts the chevrons on another
/// row (4742b), and the pictures' top and bottom rows against the
/// dividers and the dark runs over the figures (4742c). The still parts
/// on 150 more: the live client writes 3295's record, 492/419/173, whose
/// last digits are not the photograph's (4742a).
/// Item 4895: the world on [`RUN1814B_DRAWN`], whose own record is
/// 491/418/172; the still 11,677 → 11,827, the composition's, luma ×10
/// 649 → 648. Item 4895: the closed areas' buttons' arrows
/// (`right_arrow_tex`, three stacked and centred; 4742b, 4892e): 11,827 →
/// 11,917 both, the 90 in columns 6..9 and 136..139; luma ×10 648 → 643.
/// What parts is 4742c's.
pub(crate) const RUN1814B_3294_RESOURCES: [usize; 7] = [11_986, 11_917, 0, 11_917, 642, 646, 643];

/// **`RUN1814B_3294_SELECTED`** (item 4738; `docs/RENDERER.md` §6.17): on
/// the same frame, the bar's right side's opaque pixels, x 648 to the
/// frame's right edge, the fields as [`RUN1814B_3294_LEFT_WINDOW`]'s: the
/// mirrored stone strip, the right window's dark back and the five
/// buttons ([`super::right`]). The selected panel's own art over the back
/// (`IFACESELECTED`: its borders, title, picture, star and figures) is not
/// drawn yet, and is what parts, with the display button at the right edge
/// (4738a, 4738b; the second drawn by item 4760). Seen red at zero; ours
/// 0 → 211,274 on the still, the composition 211,051 (the minimap's back, 339 wide, lies over x 648..655
/// on the still and agrees there). Item 4748: the selected panel's frame
/// over the back ([`super::selected`]: the two borders, the red name bar,
/// the wings, the capital's star, the tiles and the corners), 211,274 →
/// 233,080 on the still, the composition 211,051 → 232,857. Still apart:
/// the name's text, the picture, its hit points and the six figures
/// (4748a, 4748b). Item 4750: `draw_stat`'s six figures (8, 3, 10, 0/10,
/// 0/2, 20, the sim's own), their backs, icons and lines, 233,080 →
/// 238,258 on the still, the composition 232,857 → 238,035. The backs and
/// icons agree; the lines' glyphs part on 547 pixels, the clock's face
/// standing in for lookup 10's (4750b). Item 4752: the figures in the
/// window's own face (`FontFamily::get(fonts, 10, -1)`, `arialbd` at 10),
/// `draw_build_name`'s `Small City -- Napata` in the clock's face and
/// `draw_hitpoints`' `1200/1200` in `arial` at 10, 238,258 → 239,112 on
/// the still, the composition 238,035 → 238,889. Still apart: the
/// `object` button's picture (4752a). Item 4754: the `object` button
/// (`IFaceButton::on_redraw`'s `IFACEBUTTON_BUILDING`: the Small City's
/// cell cut to the button, the overlay stretched over it at `0x80`, the
/// green bar), 2,100 of its 2,100 pixels; and `draw_hitpoints`' line no
/// longer written, the profile's `prefs & 2` clear. 239,112 → 241,422 on
/// the still, the composition 238,889 → 241,199, luma ×10 550 → 556.
/// Still apart: the display button at x 1906..1917 (4738b).
/// Item 4760: the display button (`collapse_button_up0..2` laid by
/// `draw_vert_expander`, three `collapse_button_arrow_right` stacked and
/// centred; [`super::right::display_pieces`]), 1,771 pixels the mask did not
/// hold: pixels 242,115 → 243,886, the composition 241,199 → 242,970, ours
/// 241,422 → 243,193 on the still, every one of the button's within two
/// levels; luma ×10 556 → 559, the photograph's, the bare still's 1,161 →
/// 1,159 on the larger mask. Seen red on the old code at this pin, exit 101.
pub(crate) const RUN1814B_3294_SELECTED: [usize; 7] =
    [243_886, 242_970, 0, 243_193, 559, 1_159, 559];

/// **`RUN1814B_3294_TALLY`** (item 4761; `docs/RENDERER.md` §6.23): on
/// the same frame, the band above the bar's right end where `StatWin`'s
/// military page writes `MILITARY`, `Scout: 1` and `Cities: 1`, x 1780 to
/// 1919 and y 830 to 883, every pixel: `[pixels, ours within two levels of
/// the photograph's with no frame drawn, with it, the photograph's mean
/// luma, ours with no frame, ours with it]`, the lumas as
/// [`RUN1814B_3294_MINIMAP_FRAME`]'s.
/// Seen red at `[0; 6]`. Item 4761: the three lines in `georgiab` 14,
/// white over a black shadow, right-aligned at x 1917, bottom-up from
/// y 881 ([`super::tally`]): ours 4,937 → 6,129, luma ×10 777 → 911
/// against the photograph's 914. By eye the lines register; what parts is
/// the terrain under the band.
pub(crate) const RUN1814B_3294_TALLY: [usize; 6] = [7_560, 4_937, 6_129, 914, 777, 911];

/// **`RUN1814B_3294_HOIST`** (item 4768; `docs/RENDERER.md` §6.27): on
/// run1814b's frame 3294, the Woodcutter's Camp `0/2001`'s hoist, its
/// `EXISTEVENT` addon (piece 60373) drawn at the client's clock, over the
/// pixels it moves ([`hoist_rows`]), on the test's still, slot 0's fog
/// drawn. Seen red at the build: none drawn, the photograph agrees on 356
/// of 677 within 48; drawn, 545. The lumas ×10: theirs 1182, ours 1309 →
/// 1133, toward theirs and past it, a darker boom (4768a).
/// Item 4898, the capital's band in HDR: the frame's mean, so its white,
/// moves the mask 677 → 674 and the counts 356 → 354, 545 → 543, the
/// lumas 1182 → 1181, 1309 → 1308, 1133 → 1131.
pub(crate) const RUN1814B_3294_HOIST: [usize; 6] = [674, 354, 543, 1181, 1308, 1131];

/// **`RUN1814B_3295_WINDOW_HUD`** (item 4844; `docs/RENDERER.md` §6.28): on
/// run1814b's frame 3294 (the world on 3295), the capital selected, the
/// pixels of the HUD's mask (the union of the windows' masks above and the
/// tally's box), `[pixels, the rows' still within two levels of the
/// photograph, the window's own frame within two levels, the lumas ×10 of
/// the photograph, the rows' still and the window's]`. Item 4845: the
/// window's 283,379 → 298,797 and its luma 619 → 613, the boxes the bar's
/// cells take not drawn (the rename, the Citizen's menu row and roster
/// button). Item 4864: 298,797 → 322,110 and 613 → 620, the menu's `A`
/// and `S` rows only where the original's panel offers their types
/// (312,774) and the plain panel's line off under the art's (322,110).
/// Item 4868: 322,110 → 367,470 and 620 → 597, the rows' still pixel for
/// pixel: the city's four gathers, `DISBAND`, `STANCE` and `INFINITE`
/// off beside the cells, their orders the keymap's default keys. Item
/// 4892: 367,470 → 367,654, the window on the frame the photograph drew
/// ([`RUN1814B_DRAWN`]): its clock's tick and its goods' digits; the rows'
/// still column stays 3295's. Item 4895: the rows' still on
/// [`RUN1814B_DRAWN`] too, 367,470 → 367,654. Item 4895: the caps box's
/// chrome and buttons, 2,728 pixels into the mask: 370,292 → 373,020,
/// both columns 367,654 → 370,382; luma ×10 ours 597 → 598. Then the
/// resources box's rails' arrows, 370,382 → 370,472, luma ×10 598 → 597.
pub(crate) const RUN1814B_3295_WINDOW_HUD: [usize; 6] = [373_020, 370_472, 370_472, 598, 597, 597];

/// **`RUN1814B_DRAWN`** (item 4892; `docs/RENDERER.md` §6.28): the frame
/// run1814b's photograph holds. Its line ran under `!ffwd 4`, where
/// `Game::loop_render@005917e0` draws only the frames with `frame & 0xf ==
/// 0`, and was paused on 3294: the last draw is 3280's. Ours on 3280 reads
/// the photograph's clock (`00:03:38`) and goods (491, 418, 172), which
/// 3295's do not; swept over 3264 to 3295, the window's world row peaks
/// there (833,126; 3279 833,103, 3281 833,096, 3295 832,665).
pub(crate) const RUN1814B_DRAWN: i64 = 3280;

/// **`RUN1814B_3295_WINDOW_WORLD`** (item 4844): the same over the rest of
/// the frame: the world's pixels, and the minimap's map inside the frame's
/// transparent diamond. Item 4864: 826,705 → 832,665, the plain panel's
/// line, which reached past the HUD's mask, off under the art's panel.
/// Item 4892: 832,665 → 833,126, the world on [`RUN1814B_DRAWN`].
/// Item 4895: the rows' still there too, 830,380 → 830,841; the caps
/// box's chrome out of the rest, 1,703,308 → 1,700,580 pixels, none of
/// which agreed (lumas ×10 1,212 → 1,213, 1,216 → 1,217).
/// Item 4898: the capital's band blended as on the HDR target (draw 115's
/// `TL_FAKE_LIGHT`, `docs/HUD.md` §3, "In HDR"): 830,841 → 831,405 and
/// 833,126 → 833,809.
/// Item 5686: the mini library's toggle, 1,089 of its 1,089 pixels: 831,405
/// → 832,494 and 833,809 → 834,898.
pub(crate) const RUN1814B_3295_WINDOW_WORLD: [usize; 6] =
    [1_700_580, 832_494, 834_898, 1_213, 1_217, 1_216];

/// **`RUN1814B_3294_HOIST_WRONG`** (item 4768): the made-to-fail, the
/// hoist at 8000 ms over its own pixels: 193 agree with none drawn, 118
/// with it. Item 4895: on [`RUN1814B_DRAWN`], `[385, 193, 118, 1283,
/// 1170, 916]` → these; the hoist's own row as found. Item 4898, the
/// capital's band in HDR, the frame's white: `[360, 244, 104, 1281, 1288,
/// 918]` → these.
pub(crate) const RUN1814B_3294_HOIST_WRONG: [usize; 6] = [361, 244, 103, 1280, 1286, 917];

/// The banner as interface.xml writes it, on a cut of its own text.
#[test]
fn the_banner_lays_out() {
    let xml = r#"<IFACEMAINBASE name="ifacemainbase" left="0" top_inverse="198" height="198">
 <IFACETEX name="caption_ends_left" texture="TEX_CIV" left="279" top="40" width="105" height="43"/>
 <IFACETEX name="caption_ends_mid" texture="TEX_CIV" left="385" top="40" width="21" height="43"/>
 <IFACETEX name="caption_ends_right" texture="TEX_CIV" left="407" top="40" width="105" height="43"/>
 </IFACEMAINBASE>"#;
    let b = banner::BannerLayout::parse(xml).expect("the banner parses");
    assert_eq!(b.size, (420, 43));
    let spans: Vec<_> = b.pieces.iter().map(|p| p.span).collect();
    assert_eq!(
        spans,
        vec![(0, 0, 105, 43), (105, 0, 315, 43), (315, 0, 420, 43)]
    );
    assert_eq!(b.origin(1920), (750, 0));
    assert_eq!(b.origin(1919), (749, 0));
}

/// **`draw_cap_area`'s chrome** off the install's interface.xml (item
/// 4895): on the 1,920 frame `borders[3]` round `cap_area` and round the
/// help and menu buttons grown by 4, the divider at the menu's left less
/// one for the buttons' 17 rows, and the buttons first.
#[test]
fn the_cap_chrome_lays_out() {
    let root = crate::driven::install_path();
    let (Ok(xml), Ok(txt)) = (
        std::fs::read_to_string(root.join("Data/interface.xml")),
        std::fs::read_to_string(root.join("interface.txt")),
    ) else {
        println!("skipping: no interface.xml under {}", root.display());
        return;
    };
    let l = caps::CapLayout::parse(&xml, &txt).expect("the box parses");
    let size = (1920, 1080);
    assert_eq!(
        l.buttons(size),
        Some([(1873, 4, 1894, 21), (1894, 4, 1916, 21)]),
        "help_button and menu_button"
    );
    assert_eq!(
        (l.help_tex, l.menu_tex),
        ((338, 0, 23, 19), (361, 0, 22, 19))
    );
    assert_eq!(l.border.0[0], (10, 10, 6, 6), "border3's corner0");
    let chrome = l.chrome(size).expect("the chrome");
    let first = |k: usize| chrome[k].pieces[0].span;
    assert_eq!(first(0), (1697, 0, 1703, 6), "round cap_area");
    assert_eq!(first(1), (1869, 0, 1875, 6), "round the buttons");
    assert_eq!(first(2), (1893, 4, 1896, 21), "the divider's bar");
    let layers = l
        .layers(
            size,
            caps::Figures {
                pop: 6,
                pop_cap: 25,
                cities: 1,
                city_limit: 1,
                goods: resources::Goods {
                    shown: [None; 6],
                    cap: 0,
                    prices: [None; 6],
                    gatherers: [(0, 0); 6],
                },
                strip: resources::PHOTOGRAPH_FLAGS,
            },
        )
        .expect("the layers");
    assert_eq!(
        layers[0],
        l.button_layer(size).expect("the buttons"),
        "first"
    );
    assert_eq!(l.span(size), Some((1689, 0, 1920, 33)));
}

/// The rectangles as interface.xml writes them, each form once.
#[test]
fn the_rectangles_resolve() {
    use left::resolve;
    let r = |t: &str| resolve(t, (313, 161));
    assert_eq!(
        r(r#"IFACERECT left="0" top="38" right_inverse="0" height="3""#),
        Some((0, 38, 313, 41))
    );
    assert_eq!(
        r(r#"IFACERECT left="60" top="0" bottom_inverse="0" width="3""#),
        Some((60, 0, 63, 161))
    );
    assert_eq!(
        r(r#"IFACERECT top="35" right_inverse="-1" width="-6" height="7""#),
        Some((308, 35, 314, 42))
    );
    assert_eq!(
        r(r#"IFACERECT left="-3" bottom_inverse="-3" width="6" height="-6""#),
        Some((-3, 158, 3, 164))
    );
    assert_eq!(
        resolve(
            r#"IFACERECT left="0" bottom_inverse="0" right="3" height="-164""#,
            (316, 198)
        ),
        Some((0, 34, 3, 198))
    );
    assert_eq!(r(r#"IFACERECT name="x""#), None);
}

/// The left window off a cut of interface.xml: the strip, the edges, the
/// pause button, then the grid at the left window's corner plus its own.
#[test]
fn the_left_window_lays_out() {
    let xml = r#"<IFACEMAINBASE name="ifacemainbase" left="0" top_inverse="198" percent_width="1000" height="198" show="0">
    <IFACERECT name="left_tile" left="0" bottom_inverse="0" right="3" height="-164"/>
    <IFACERECT name="left_tile_only" left="2" bottom_inverse="0" right="313" height="-3"/>
    <IFACETEX name="left_tile" texture="TEX_CIV" left="1" top="51" width="3" height="93"/>
    <IFACETEX name="left_tile_only" texture="TEX_CIV" left="51" top="0" width="103" height="3"/>
    <IFACETEX name="bar" texture="TEX_CIV" left="390" top="131" width="122" height="34"/>
    <IFACETEX name="time_back" texture="TEX_CIV" left="261" top="108" width="124" height="19"/>
    <IFACERECT name="timer_area2" left="32" top="10" width="200" height="19"/>
    <BUTTON name="pause" left="4" top="10" width="24" height="19">
      <IFACETEX name="tex" texture="TEX_CIV" left="313" top="0" width="24" height="19"/>
    </BUTTON>
    <IFACERECT name="left_window" left="0" top="34" width="316" height="163"/>
    <IFACERECT name="mid_window" left="316" top="1" width="332" height="198"/>
  </IFACEMAINBASE>
  <IFACEOPTIONS name="main" left="3" top="0" width="313" height="161" num_x_slots="5" num_y_slots="4">
    <IFACERECT name="misc_tile" left="60" top="0" bottom_inverse="0" width="3"/>
    <IFACETEX name="misc_tile" texture="TEX_CIV" left="155" top="8" width="3" height="30"/>
    <IFACETEX name="blank_button" texture="TEX_CIV" left="211" top="20" width="60" height="38"/>
    <IFACERECT name="misc" left="58" top="-1" width="7" height="6"/>
    <IFACETEX name="misc" texture="TEX_CIV" left="26" top="10" width="7" height="6"/>
    <POSITIONING x="0" y="-1" inc_y="41">
      <POSITIONING inc_x="63">
        <BUTTON name="butt_00" width="61" height="39"/>
        <BUTTON name="butt_10" width="61" height="39"/>
      </POSITIONING>
      <POSITIONING inc_x="63">
        <BUTTON name="butt_01" width="61" height="39"/>
      </POSITIONING>
    </POSITIONING>
  </IFACEOPTIONS>
  <IFACEOPTIONSBUILDINGS name="main" left="3" top="0" width="313" height="161">
    <IFACERECT name="units" left="0" top="0" width="314" height="18"/>
    <IFACERECT name="unit_upgrades" left="0" top="61" width="314" height="18"/>
    <IFACETEX name="units_left" texture="TEX_CIV" left="211" top="59" width="10" height="18"/>
    <IFACETEX name="units_mid" texture="TEX_CIV" left="222" top="59" width="44" height="18"/>
    <IFACETEX name="units_right" texture="TEX_CIV" left="267" top="59" width="10" height="18"/>
    <IFACETEX name="unit_upgrades_left" texture="TEX_CIV" left="211" top="78" width="10" height="18"/>
    <IFACETEX name="unit_upgrades_mid" texture="TEX_CIV" left="222" top="78" width="44" height="18"/>
    <IFACETEX name="unit_upgrades_right" texture="TEX_CIV" left="267" top="78" width="10" height="18"/>
    <IFACERECT name="misc_tile" left="0" top="18" right_inverse="0" height="3"/>
    <IFACETEX name="misc_tile" texture="TEX_CIV" left="155" top="0" width="28" height="3"/>
    <IFACERECT name="misc" left="-4" top="16" width="6" height="7"/>
    <IFACETEX name="misc" texture="TEX_CIV" left="10" top="26" width="6" height="7"/>
    <IFACETEX name="blank_button" texture="TEX_CIV" left="211" top="20" width="60" height="38"/>
    <POSITIONING x="0">
      <POSITIONING y="20" inc_x="63">
        <BUTTON name="butt_00" width="61" height="39"/>
        <BUTTON name="butt_10" width="61" height="39"/>
      </POSITIONING>
      <POSITIONING y="81" inc_x="63">
        <BUTTON name="butt_01" width="61" height="39"/>
      </POSITIONING>
    </POSITIONING>
  </IFACEOPTIONSBUILDINGS>"#;
    use left::{Fill::*, Piece};
    let l = left::LeftLayout::parse(xml).expect("the window parses");
    assert_eq!(l.size, (316, 198));
    assert_eq!(l.mid_window, (316, 1));
    assert_eq!(l.clock, (32, 10, 232, 29));
    let p = |crop, span, fill| Piece { crop, span, fill };
    let blank = (211, 20, 60, 38);
    assert_eq!(
        l.pieces,
        vec![
            p((390, 131, 122, 34), (0, 0, 316, 34), Tile),
            p((261, 108, 124, 19), (32, 10, 232, 29), Stretch),
            p((1, 51, 3, 93), (0, 34, 3, 198), Tile),
            p((51, 0, 103, 3), (2, 195, 313, 198), Tile),
            p((313, 0, 24, 19), (4, 10, 28, 29), Stretch),
            p((155, 8, 3, 30), (63, 34, 66, 195), Tile),
            p((26, 10, 7, 6), (61, 33, 68, 39), Stretch),
            p(blank, (3, 33, 64, 72), Stretch),
            p(blank, (66, 33, 127, 72), Stretch),
            p(blank, (3, 74, 64, 113), Stretch),
        ]
    );
    // Item 5676: the buildings' window, each row at its own height, each
    // heading its two ends and the middle tiled between.
    let rows = vec![(3, 54, 64, 93), (66, 54, 127, 93), (3, 115, 64, 154)];
    assert_eq!(l.building.1, rows);
    assert_eq!(l.headings, [(3, 34, 317, 52), (3, 95, 317, 113)]);
    assert_eq!(l.building.0[..5], l.pieces[..5]);
    assert_eq!(
        l.building.0[5..10],
        [
            p((155, 0, 28, 3), (3, 52, 316, 55), Tile),
            p((10, 26, 6, 7), (-1, 50, 5, 57), Stretch),
            p((211, 59, 10, 18), (3, 34, 13, 52), Stretch),
            p((267, 59, 10, 18), (307, 34, 317, 52), Stretch),
            p((222, 59, 44, 18), (13, 34, 307, 52), Tile),
        ]
    );
}

/// Item 4760: the display button's rectangle off interface.xml on the
/// 1,920 frame, and its pieces: the three textures and the arrows, three
/// stacked and centred (§6.24).
#[test]
fn the_display_button_lays_out() {
    use left::{Fill::Tile, Piece, resolve};
    let tag =
        r#"BUTTON name="display" right_inverse="3" bottom_inverse="3" width="-11" height="-161""#;
    let span = resolve(tag, (1920, 198)).expect("the button resolves");
    assert_eq!(span, (1906, 34, 1917, 195));
    let p = |crop, span| Piece {
        crop,
        span,
        fill: Tile,
    };
    let ends = [(187, 20, 11, 7), (187, 28, 11, 104), (187, 133, 11, 7)];
    let arrow = (272, 20, 4, 7);
    assert_eq!(
        right::display_pieces(span, ends, arrow),
        vec![
            p(ends[0], (1906, 34, 1917, 41)),
            p(ends[1], (1906, 41, 1917, 188)),
            p(ends[2], (1906, 188, 1917, 195)),
            p(arrow, (1909, 104, 1913, 111)),
            p(arrow, (1909, 111, 1913, 118)),
            p(arrow, (1909, 118, 1913, 125)),
        ]
    );
}

/// The stretch at its own size is the crop, texel for texel; at one wider
/// and taller it reads the atlas past the crop's edge.
#[test]
fn the_stretch_is_unclamped() {
    // A 4 × 1 atlas, 0, 100, 200, 250; the crop is texels 1 and 2.
    let rgba: Vec<u8> = [0u8, 100, 200, 250]
        .iter()
        .flat_map(|&v| [v, v, v, 255])
        .collect();
    let atlas = render::tga::Image {
        width: 4,
        height: 1,
        kind: 2,
        bits: 32,
        footer: false,
        rgba,
    };
    let s = |dw, x| left::stretched(&atlas, (1, 0, 2, 1), (dw, 1), (x, 0))[0];
    assert_eq!((s(2, 0), s(2, 1)), (100, 200));
    // At 3 wide: the sample points 1/6 into texel 0 and 1/6 into texel 3.
    assert_eq!((s(3, 0), s(3, 1), s(3, 2)), (83, 150, 208));
}

#[test]
fn the_minimap_frame_on_run1814b() {
    let photo_path = std::env::var_os("RON_PHOTO_RUN1814B_TGA")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| {
            std::path::PathBuf::from(std::env::var_os("HOME").unwrap_or_default())
                .join("ron-data/lab-experiments/2026-11-23-item-4624/run1814b-3294.tga")
        });
    let Ok(bytes) = std::fs::read(&photo_path) else {
        println!("skipping: no photograph at {}", photo_path.display());
        return;
    };
    let photo = render::tga::decode(&bytes).expect("the photograph decodes");
    let root = crate::driven::install_path();
    let mut world = match crate::world::World::open_game(
        &root,
        &crate::world::gamelog_dir(),
        crate::world::Game::Lobby,
    ) {
        Ok(w) => w,
        Err(e) => {
            println!("skipping: {e}");
            return;
        }
    };
    // Item 4895: every row on the frame the photograph drew
    // ([`RUN1814B_DRAWN`], item 4892): the capture ran under `!ffwd 4`, so
    // `Game::loop_render@005917e0` drew only the frames with `frame & 0xf
    // == 0`, and the screen paused on 3294 holds 3280's draw.
    world.run_to(RUN1814B_DRAWN - 1);
    world.blend = crate::world::Blend::Last;
    world.run_to(RUN1814B_DRAWN);
    world.fog = Some(crate::world::CONSOLE);
    let frame = console_frame(&world, crate::world::CONSOLE).expect("the console's frame");
    let size = (photo.width as i32, photo.height as i32);
    assert_eq!(size, crate::minimap::QUAD_FRAME, "the photograph's frame");
    let o = frame.origin(size);
    assert_eq!(o, (316, 884), "the window's origin");
    // The mask: opaque, its eight neighbours opaque, on the frame.
    // Item 4764: the console's `leader_flags & 0x80000` on 3295.
    let idle = super::idle_lit(&world, crate::world::CONSOLE);
    assert!(!idle, "no citizen of the console idled on 3280");
    let opaque = |x: i32, y: i32| frame.texel(o, x, y, idle).is_some_and(|t| t[3] == 255);
    let mask: Vec<(i32, i32)> = (o.1..size.1)
        .flat_map(|y| (o.0..o.0 + frame.back.w as i32).map(move |x| (x, y)))
        .filter(|&(x, y)| {
            (-1..=1).all(|dy| (-1..=1).all(|dx| y + dy >= size.1 || opaque(x + dx, y + dy)))
        })
        .collect();
    let px = |img: &[u8], (x, y): (i32, i32)| {
        let i = (y as usize * size.0 as usize + x as usize) * 4;
        [img[i], img[i + 1], img[i + 2]]
    };
    let near = |a: [u8; 3], b: [u8; 3]| (0..3).all(|c| a[c].abs_diff(b[c]) <= 2);
    let luma = |img: &[u8]| {
        let s: f64 = mask
            .iter()
            .map(|&p| {
                let [r, g, b] = px(img, p).map(f64::from);
                0.299 * r + 0.587 * g + 0.114 * b
            })
            .sum();
        (s / mask.len() as f64 * 10.0).round() as usize
    };
    let atlas_agrees = mask
        .iter()
        .filter(|&&(x, y)| {
            let t = frame.texel(o, x, y, idle).expect("on the frame");
            near(px(&photo.rgba, (x, y)), [t[0], t[1], t[2]])
        })
        .count();
    let sel = crate::minimap::blips::tests::capital_selected(&world);
    let mut camera = crate::pinned_camera();
    (camera.loc_x, camera.loc_y) = crate::minimap::fog::tests::RUN1814B_LOC;
    let wh = (size.0 as u32, size.1 as u32);
    let still = |world: &mut crate::world::World| {
        crate::still_minimap(
            world,
            &camera,
            wh,
            crate::gpu::SilhouetteOrder::Before,
            wgpu::TextureFormat::Rgba8Unorm,
            &sel,
            &|_| None,
            true,
        )
    };
    // Seen red: the still with no frame drawn.
    let art = world.frame_art.take();
    let bare = still(&mut world);
    world.frame_art = art;
    let framed = still(&mut world);
    if let Some(dir) = std::env::var_os("RON_STILL_DIR") {
        let out = std::path::PathBuf::from(dir).join("still-run1814b-3294-frame.bmp");
        std::fs::write(&out, crate::gpu::bmp(&framed, wh)).expect("the still writes");
    }
    let agree = |img: &[u8]| {
        mask.iter()
            .filter(|&&p| near(px(img, p), px(&photo.rgba, p)))
            .count()
    };
    // Item 4724: the bar's left window, on the same stills.
    let b = frame.bar_origin(size);
    assert_eq!(b, (0, 883), "the bar's origin");
    // Item 4727: the window with the clock's line of the still's frame.
    let line = super::clock_line(&world).expect("the clock's line");
    assert_eq!(line, "Normal: 00:03:38", "the clock's line on 3280");
    // Item 4731: the slots of the selected capital, as run1814b's packet
    // holds them (`MiscAccess::options`, item 4729): the rename at (3, 0),
    // the Citizen's training at (0, 0), the rally point at (3, 3), the
    // alarm at (4, 0) and the Large City's upgrade greyed at (0, 3).
    use super::slots::{OPTION_ALARM, OPTION_GATHER, OPTION_RENAME_CITY, OPTION_UPGRADE, Slot};
    let bar = super::bar_slots(&world, crate::world::CONSOLE, &sel);
    let s = |option, ty, disable, grid| Slot {
        option,
        ty,
        disable,
        grid,
    };
    assert_eq!(
        bar,
        vec![
            s(OPTION_RENAME_CITY, -1, 0, (3, 0)),
            s(crate::input::OPTION_TRAIN, 0x32, 0, (0, 0)),
            s(OPTION_GATHER, -1, 0, (3, 3)),
            s(OPTION_ALARM, -1, 0, (4, 0)),
            s(OPTION_UPGRADE, 415, 1, (0, 3)),
        ],
        "the capital's slots"
    );
    let win = frame.left_with(Some(&line), &bar);
    let left_texel = |x: i32, y: i32| super::texel_of(&win, b, x, y);
    let left_mask: Vec<(i32, i32)> = (b.1..size.1)
        .flat_map(|y| (b.0..b.0 + frame.left.w as i32).map(move |x| (x, y)))
        .filter(|&(x, y)| left_texel(x, y).is_some_and(|t| t[3] == 255))
        .collect();
    let on = |m: &[(i32, i32)], img: &[u8], other: &[u8]| {
        m.iter()
            .filter(|&&p| near(px(img, p), px(other, p)))
            .count()
    };
    let lum = |m: &[(i32, i32)], img: &[u8]| {
        let s: f64 = m
            .iter()
            .map(|&p| {
                let [r, g, bl] = px(img, p).map(f64::from);
                0.299 * r + 0.587 * g + 0.114 * bl
            })
            .sum();
        (s / m.len() as f64 * 10.0).round() as usize
    };
    let composed = left_mask
        .iter()
        .filter(|&&(x, y)| {
            let t = left_texel(x, y).expect("on the window");
            near(px(&photo.rgba, (x, y)), [t[0], t[1], t[2]])
        })
        .count();
    let left_row = [
        left_mask.len(),
        composed,
        on(&left_mask, &bare, &photo.rgba),
        on(&left_mask, &framed, &photo.rgba),
        lum(&left_mask, &photo.rgba),
        lum(&left_mask, &bare),
        lum(&left_mask, &framed),
    ];
    println!("RUN1814B_3294_LEFT_WINDOW: {left_row:?}");
    // Item 4737: the banner, at the place the photograph registers each
    // crop.
    let c = frame.banner_layout.origin(size.0);
    assert_eq!(c, (750, 0), "the banner's corner");
    // Item 4745: the caption, the Nubians' name and the Ancient Age's.
    let caption = super::caption(&world, crate::world::CONSOLE).expect("the caption");
    assert_eq!(caption, "Nubians: Ancient Age", "the caption on 3280");
    assert!(frame.caption_face.is_some(), "the caption's face loads");
    let banner = frame.banner_with(Some(&caption));
    let banner_texel = |x: i32, y: i32| super::texel_of(&banner, c, x, y);
    let banner_mask: Vec<(i32, i32)> = (c.1..c.1 + frame.banner.h as i32)
        .flat_map(|y| (c.0..c.0 + frame.banner.w as i32).map(move |x| (x, y)))
        .filter(|&(x, y)| super::texel_of(&frame.banner, c, x, y).is_some_and(|t| t[3] == 255))
        .collect();
    let banner_composed = banner_mask
        .iter()
        .filter(|&&(x, y)| {
            let t = banner_texel(x, y).expect("on the banner");
            near(px(&photo.rgba, (x, y)), [t[0], t[1], t[2]])
        })
        .count();
    let banner_row = [
        banner_mask.len(),
        banner_composed,
        on(&banner_mask, &bare, &photo.rgba),
        on(&banner_mask, &framed, &photo.rgba),
        lum(&banner_mask, &photo.rgba),
        lum(&banner_mask, &bare),
        lum(&banner_mask, &framed),
    ];
    println!("RUN1814B_3294_BANNER: {banner_row:?}");
    // Item 4739: the population box, the figures the packet's leader
    // record holds (`+0x940` / `+0x7e4`, 6/25; one city of one).
    let figures = super::cap_figures(&world, crate::world::CONSOLE, resources::PHOTOGRAPH_FLAGS)
        .expect("the figures");
    assert_eq!(
        (
            figures.pop,
            figures.pop_cap,
            figures.cities,
            figures.city_limit
        ),
        (6, 25, 1, 1),
        "the console's figures on 3280"
    );
    let (caps, cc) = frame
        .cap_box(size, Some(figures))
        .expect("the box composes");
    let caps_texel = |x: i32, y: i32| super::texel_of(&caps, cc, x, y);
    let caps_mask: Vec<(i32, i32)> = (cc.1..cc.1 + caps.h as i32)
        .flat_map(|y| (cc.0..cc.0 + caps.w as i32).map(move |x| (x, y)))
        .filter(|&(x, y)| caps_texel(x, y).is_some_and(|t| t[3] == 255))
        .collect();
    let caps_composed = caps_mask
        .iter()
        .filter(|&&(x, y)| {
            let t = caps_texel(x, y).expect("on the box");
            near(px(&photo.rgba, (x, y)), [t[0], t[1], t[2]])
        })
        .count();
    let caps_row = [
        caps_mask.len(),
        caps_composed,
        on(&caps_mask, &bare, &photo.rgba),
        on(&caps_mask, &framed, &photo.rgba),
        lum(&caps_mask, &photo.rgba),
        lum(&caps_mask, &bare),
        lum(&caps_mask, &framed),
    ];
    println!("RUN1814B_3294_CAPS: {caps_row:?}");
    // Item 4742: the resources box, the goods the leader record holds:
    // food 491 at +40, timber 418 at +30, wealth 172 at +10, the rest not
    // available; the least commerce cap +70.
    let goods = figures.goods;
    println!("the goods on 3280: {goods:?}");
    let shown: Vec<(usize, i32, i32)> = (0..6)
        .filter_map(|g| goods.shown[g].map(|(s, i)| (g, s, crate::hud::shown_rate(i))))
        .collect();
    assert_eq!(
        shown,
        vec![(0, 491, 40), (1, 418, 30), (2, 172, 10)],
        "the console's goods on 3280"
    );
    assert_eq!(goods.cap_line(), "+70", "the commerce cap on 3280");
    let (res, rc) = frame
        .resource_box(Some(super::caps::Figures { goods, ..figures }))
        .expect("the box composes");
    assert_eq!((rc, res.w, res.h), ((0, 0), 147, 86), "the box's place");
    let res_texel = |x: i32, y: i32| super::texel_of(&res, rc, x, y);
    let res_mask: Vec<(i32, i32)> = (rc.1..rc.1 + res.h as i32)
        .flat_map(|y| (rc.0..rc.0 + res.w as i32).map(move |x| (x, y)))
        .filter(|&(x, y)| res_texel(x, y).is_some_and(|t| t[3] == 255))
        .collect();
    let res_composed = res_mask
        .iter()
        .filter(|&&(x, y)| {
            let t = res_texel(x, y).expect("on the box");
            near(px(&photo.rgba, (x, y)), [t[0], t[1], t[2]])
        })
        .count();
    if std::env::var_os("RON_RES_APART").is_some() {
        for &(x, y) in &res_mask {
            let t = res_texel(x, y).expect("on the box");
            let p = px(&photo.rgba, (x, y));
            if !near(p, [t[0], t[1], t[2]]) {
                println!("apart ({x}, {y}) ours {:?} theirs {p:?}", &t[..3]);
            }
        }
    }
    let res_row = [
        res_mask.len(),
        res_composed,
        on(&res_mask, &bare, &photo.rgba),
        on(&res_mask, &framed, &photo.rgba),
        lum(&res_mask, &photo.rgba),
        lum(&res_mask, &bare),
        lum(&res_mask, &framed),
    ];
    println!("RUN1814B_3294_RESOURCES: {res_row:?}");
    // Item 4738: the bar's right side.
    // Item 4748: the selected panel's frame over it, the capital's.
    let panel = super::selected_panel(&world, &sel);
    println!("the panel on 3280: {panel:?}");
    assert_eq!(
        panel,
        Some(super::selected::Panel {
            team: [255, 0, 0],
            capital: true,
            stats: [
                (1, "8"),
                (0, "3"),
                (3, "10"),
                (7, "0/10"),
                (8, "0/2"),
                (19, "20")
            ]
            .map(|(case, line)| super::selected::Stat {
                case,
                line: line.to_string()
            })
            .to_vec(),
            // Item 4752: `draw_build_name`'s line and `draw_hitpoints`'.
            title: "Small City -- Napata".to_string(),
            // Item 4754: the profile's `prefs & 2` is clear, so no line.
            hits: None,
            // Item 4754: the Small City's record, and its bar.
            picture: Some(super::selected::Face::Building(0)),
            health: Some((1200, 1200)),
            mana: None,
            group: Vec::new(),
            disband: false,
            note: None,
            progress: None,
        }),
        "the capital's panel, in the photograph's red"
    );
    let (rt, rsc) = frame
        .right_side(size, panel.clone())
        .expect("the right side composes");
    assert_eq!(rsc, (648, 883), "the right side's corner");
    let right_texel = |x: i32, y: i32| super::texel_of(&rt, rsc, x, y);
    let right_mask: Vec<(i32, i32)> = (rsc.1..size.1)
        .flat_map(|y| (rsc.0..size.0).map(move |x| (x, y)))
        .filter(|&(x, y)| right_texel(x, y).is_some_and(|t| t[3] == 255))
        .collect();
    let right_composed = right_mask
        .iter()
        .filter(|&&(x, y)| {
            let t = right_texel(x, y).expect("on the side");
            near(px(&photo.rgba, (x, y)), [t[0], t[1], t[2]])
        })
        .count();
    let right_row = [
        right_mask.len(),
        right_composed,
        on(&right_mask, &bare, &photo.rgba),
        on(&right_mask, &framed, &photo.rgba),
        lum(&right_mask, &photo.rgba),
        lum(&right_mask, &bare),
        lum(&right_mask, &framed),
    ];
    println!("RUN1814B_3294_SELECTED: {right_row:?}");
    // Item 4761: the military tally, `StatWin`'s page 1.
    let tally = super::tally_lines(&world, crate::world::CONSOLE);
    assert_eq!(
        tally,
        vec!["MILITARY", "Scout: 1", "Cities: 1"],
        "the console's military page on 3280"
    );
    let tally_mask: Vec<(i32, i32)> = (830..size.1.min(884))
        .flat_map(|y| (1780..size.0).map(move |x| (x, y)))
        .collect();
    let tally_row = [
        tally_mask.len(),
        on(&tally_mask, &bare, &photo.rgba),
        on(&tally_mask, &framed, &photo.rgba),
        lum(&tally_mask, &photo.rgba),
        lum(&tally_mask, &bare),
        lum(&tally_mask, &framed),
    ];
    println!("RUN1814B_3294_TALLY: {tally_row:?}");
    // Item 4768 (§6.27): the Woodcutter's Camp's hoist, its `EXISTEVENT`
    // addon. Seen red: the still with no addon drawn; made to fail: the
    // hoist at 8000 ms, a pose the photograph does not hold.
    world.addons = false;
    let no_hoist = still(&mut world);
    world.addons = true;
    world.addon_ms = Some(HOIST_WRONG_MS);
    let wrong = still(&mut world);
    world.addon_ms = None;
    let (hoist_row, wrong_row) = hoist_rows(&photo.rgba, &no_hoist, &framed, &wrong, size.0);
    println!("RUN1814B_3294_HOIST: {hoist_row:?}");
    println!("RUN1814B_3294_HOIST_WRONG: {wrong_row:?}");
    let row = [
        mask.len(),
        atlas_agrees,
        agree(&bare),
        agree(&framed),
        luma(&photo.rgba),
        luma(&bare),
        luma(&framed),
    ];
    println!("RUN1814B_3294_MINIMAP_FRAME: {row:?}");
    // Item 4844 (§6.28): the window's own frame, the draw `--still` and the
    // window share, the capital selected, with the binary's defaults; on the
    // HUD's mask (every window's opaque texels above and the tally's box)
    // and on the rest of the frame.
    let mut on_hud = vec![false; (size.0 * size.1) as usize];
    for &(x, y) in mask
        .iter()
        .chain(&left_mask)
        .chain(&banner_mask)
        .chain(&caps_mask)
        .chain(&res_mask)
        .chain(&right_mask)
        .chain(&tally_mask)
    {
        on_hud[(y * size.0 + x) as usize] = true;
    }
    let hud_mask: Vec<(i32, i32)> = (0..size.1)
        .flat_map(|y| (0..size.0).map(move |x| (x, y)))
        .filter(|&(x, y)| on_hud[(y * size.0 + x) as usize])
        .collect();
    let world_mask: Vec<(i32, i32)> = (0..size.1)
        .flat_map(|y| (0..size.0).map(move |x| (x, y)))
        .filter(|&(x, y)| !on_hud[(y * size.0 + x) as usize])
        .collect();
    let mut input = crate::input::Input::new(crate::world::CONSOLE);
    // The photograph's profile kept the military page (item 5566).
    input.stat_mode = super::score::PHOTOGRAPH_MODE;
    input.roster = world.names.roster.clone();
    input.selection = sel.clone();
    input.building = true;
    // Item 4892: the window on the frame the photograph drew, the bar's
    // clock and goods with it; item 4895: the rows' world is that frame's,
    // so the window composes on it with the window's default fog.
    world.fog = crate::fog_default(true, false);
    let window = crate::still_window(&mut world, &camera, wh, &input);
    if let Some(dir) = std::env::var_os("RON_STILL_DIR") {
        let out = std::path::PathBuf::from(&dir).join("still-run1814b-3295-window.bmp");
        std::fs::write(&out, crate::gpu::bmp(&window, wh)).expect("the still writes");
        // Item 4892: the HUD's mask, white, beside the still, so the
        // pixels that part on it can be found by place.
        let mut m = vec![0u8; window.len()];
        for (i, &on) in on_hud.iter().enumerate() {
            if on {
                m[i * 4..i * 4 + 4].copy_from_slice(&[255; 4]);
            }
        }
        let out = std::path::PathBuf::from(dir).join("mask-run1814b-3295-hud.bmp");
        std::fs::write(&out, crate::gpu::bmp(&m, wh)).expect("the mask writes");
    }
    let window_row = |m: &[(i32, i32)]| {
        [
            m.len(),
            on(m, &framed, &photo.rgba),
            on(m, &window, &photo.rgba),
            lum(m, &photo.rgba),
            lum(m, &framed),
            lum(m, &window),
        ]
    };
    let window_hud = window_row(&hud_mask);
    let window_world = window_row(&world_mask);
    println!("RUN1814B_3295_WINDOW_HUD: {window_hud:?}");
    println!("RUN1814B_3295_WINDOW_WORLD: {window_world:?}");
    assert_eq!(row, RUN1814B_3294_MINIMAP_FRAME);
    assert_eq!(left_row, RUN1814B_3294_LEFT_WINDOW);
    assert_eq!(banner_row, RUN1814B_3294_BANNER);
    assert_eq!(caps_row, RUN1814B_3294_CAPS);
    assert_eq!(res_row, RUN1814B_3294_RESOURCES);
    assert_eq!(right_row, RUN1814B_3294_SELECTED);
    assert_eq!(tally_row, RUN1814B_3294_TALLY);
    assert_eq!(hoist_row, RUN1814B_3294_HOIST);
    assert_eq!(wrong_row, RUN1814B_3294_HOIST_WRONG);
    assert_eq!(window_hud, RUN1814B_3295_WINDOW_HUD);
    assert_eq!(window_world, RUN1814B_3295_WINDOW_WORLD);
}

/// **The hoist's row's pixels** (item 4768, §6.27): around the
/// Woodcutter's Camp `0/2001` on run1814b's still, x 1420..1500 and y
/// 340..440, those the addon moves by more than 3 on a channel against
/// the still with none drawn: `[those pixels, the photograph within
/// HOIST_TOLERANCE of the still with none, of the still with it, the
/// lumas ×10 of the photograph, of the one and of the other]`. The
/// made-to-fail is the same over the wrong pose's own pixels.
fn hoist_rows(
    photo: &[u8],
    none: &[u8],
    drawn: &[u8],
    wrong: &[u8],
    width: i32,
) -> ([usize; 6], [usize; 6]) {
    let px = |img: &[u8], (x, y): (i32, i32)| {
        let i = (y as usize * width as usize + x as usize) * 4;
        [img[i], img[i + 1], img[i + 2]]
    };
    let parts = |a: [u8; 3], b: [u8; 3], t: u8| (0..3).any(|c| a[c].abs_diff(b[c]) > t);
    let row = |with: &[u8]| {
        let mask: Vec<(i32, i32)> = (340..440)
            .flat_map(|y| (1420..1500).map(move |x| (x, y)))
            .filter(|&p| parts(px(none, p), px(with, p), 3))
            .collect();
        let agree = |img: &[u8]| {
            mask.iter()
                .filter(|&&p| !parts(px(img, p), px(photo, p), HOIST_TOLERANCE))
                .count()
        };
        let lum = |img: &[u8]| {
            let s: f64 = mask
                .iter()
                .map(|&p| {
                    let [r, g, b] = px(img, p).map(f64::from);
                    0.299 * r + 0.587 * g + 0.114 * b
                })
                .sum();
            (s / mask.len().max(1) as f64 * 10.0).round() as usize
        };
        [
            mask.len(),
            agree(none),
            agree(with),
            lum(photo),
            lum(none),
            lum(with),
        ]
    };
    (row(drawn), row(wrong))
}

/// The hoist's row's tolerance, on each channel (item 4768): wide, since
/// ours draws the boom darker than theirs (§6.27, 4768a) and a pose is
/// what the row scores.
const HOIST_TOLERANCE: u8 = 48;

/// The made-to-fail's pose (item 4768): the boom swung in over the tower.
const HOIST_WRONG_MS: u32 = 8000;

/// The cells [`super::laid_cells`] lays for the capital `0/2000` on
/// run1814b's 3295 (item 4845, §6.28), as `(option, type, disable, grid)`.
/// Seen red pinned empty.
const RUN1814B_3295_CELLS: [(i32, i32, i32, (i32, i32)); 5] = [
    (279, -1, 0, (3, 0)),
    (47, 50, 0, (0, 0)),
    (51, -1, 0, (3, 3)),
    (28, -1, 0, (4, 0)),
    (50, 415, 1, (0, 3)),
];

/// **The bar's cells take the press** (item 4845, `docs/RENDERER.md`
/// §6.28), on run1814b's 3295 with the capital `0/2000` selected at the
/// photograph's size: a press on each cell the art lays, through the
/// window's own routing ([`crate::hud::event`]), mints what the plain box
/// for the same order mints, command for command and byte for byte
/// ([`rondata::commands::encode`]). The rename (3, 0) and the Citizen
/// (0, 0) against their boxes; the alarm (4, 0) against its event; the
/// gather point (3, 3), a pick, against the right press's gather on the
/// same ground pixel; the upgrade (0, 3), greyed, orders nothing and
/// leaves the selection. Made to fail: the same pixels with no cells
/// drawn (the window before this item) open no name, train nothing,
/// arm no pick, and the upgrade's pixel is the Citizen's box. Then the
/// boxes the cells retire: the rename, the Citizen's row of the menu and
/// its roster button; `DISBAND`, `STANCE`, `INFINITE`, the menu's other
/// rows and the city's four gathers stand, no cell laying their orders.
/// **Run1947's sales** (item 4961, `docs/RENDERER.md` §6.28): the four
/// sale buttons of run1814b's Market, columns 1 and 2 of rows 2 and 3,
/// (64, 997) to (192, 1080) on the 1,920 × 1,080 frame.
const RUN1947_SALES_RECT: (i32, i32, i32, i32) = (64, 997, 192, 1080);
/// `[pixels, within two levels with no sale drawn, now]` over it: with
/// none, the cells' frames alone (1,108); now 48 part, every one on an
/// arrow's edge (4961b).
const RUN1947_SALES: [usize; 3] = [10_624, 1_108, 10_576];
/// **Run1947's labels** (item 4963): `Sell:` and `Buy:`, column 0 of rows
/// 2 and 3, (0, 997) to (64, 1080).
const RUN1947_LABELS_RECT: (i32, i32, i32, i32) = (0, 997, 64, 1080);
/// `[pixels, within two levels with no label written, now]` over it: with
/// none, the cells' frames and backs (4,519); now 148 part, every one a
/// glyph's edge 3 to 15 levels off, in register (a pixel's shift parts
/// some 2,900; 4963a).
const RUN1947_LABELS: [usize; 3] = [5_312, 4_519, 5_164];
/// **Run1947's note** (item 4975, `docs/RENDERER.md` §6.28): the
/// selected panel's `text` rectangle, (794, 1042) to (944, 1075), raised
/// to 1027 by the three lines' 48 rows.
const RUN1947_NOTE_RECT: (i32, i32, i32, i32) = (794, 1027, 944, 1075);
/// `[pixels, within two levels with no note written, now]` over it.
const RUN1947_NOTE: [usize; 3] = [7_200, 5_440, 6_945];

#[test]
fn the_cells_take_the_boxes_press_on_run1814b() {
    use crate::hud::{self, Cell};
    use crate::input::{Event, Input, OPTION_GATHER, View};
    let root = crate::driven::install_path();
    let mut world = match crate::world::World::open_game(
        &root,
        &crate::world::gamelog_dir(),
        crate::world::Game::Lobby,
    ) {
        Ok(w) => w,
        Err(e) => {
            println!("skipping: {e}");
            return;
        }
    };
    world.run_to(3295);
    let frame = 3295;
    let sel = crate::minimap::blips::tests::capital_selected(&world);
    let size = crate::minimap::QUAD_FRAME;
    let cells = super::laid_cells(&world, &selecting(crate::world::CONSOLE, &sel), size);
    let laid: Vec<_> = cells
        .iter()
        .map(|c| (c.slot.option, c.slot.ty, c.slot.disable, c.slot.grid))
        .collect();
    let rects: Vec<_> = cells.iter().map(|c| c.rect).collect();
    println!("RUN1814B_3295_CELLS: {laid:?} at {rects:?}");
    assert_eq!(laid, RUN1814B_3295_CELLS);
    // Item 4928: the walk holds no `0/2007` here (its buildings end at the
    // Market, `0/2006`), so naming it draws no panel; the Market draws its
    // title, its `CARAVAN` and `MERCHANT` and its rally point at (4, 0).
    let id = |o| sim::observe::ObjId { who: 0, o };
    assert_eq!(super::selected_panel(&world, &[id(2007)]), None);
    let market = super::selected_panel(&world, &[id(2006)]).expect("the Market");
    assert_eq!(market.title, "Market -- Napata");
    // Item 4975: the console's one city, no Caravan: the Market's note.
    assert_eq!(
        market.note.as_ref().map(|n| (n.line.as_str(), n.raise)),
        Some((super::selected::CARAVAN_NOTE, true))
    );
    assert!(market.picture.is_some());
    // Item 4952: the console's Library and Market show the skull; the
    // capital does not.
    let library = super::selected_panel(&world, &[id(2005)]).expect("the Library");
    assert_eq!(library.title, "Library -- Napata");
    assert!(
        market.disband && library.disband,
        "the Library's and Market's skull"
    );
    let capital = super::selected_panel(&world, &sel).expect("the capital");
    assert!(!capital.disband, "no skull on the capital");
    let market: Vec<_> =
        super::laid_cells(&world, &selecting(crate::world::CONSOLE, &[id(2006)]), size)
            .iter()
            .map(|c| (c.slot.option, c.slot.ty, c.slot.disable, c.slot.grid))
            .collect();
    assert_eq!(
        market,
        [
            (47, 59, 0, (0, 0)),
            (47, 61, 0, (1, 0)),
            (51, -1, 0, (4, 0)),
            // Item 4960: the Nubians' Market window lays its sales, food
            // and timber at columns 1 and 2, `SELL` row 2, `BUY` row 3.
            (60, 0, 0, (1, 2)),
            (60, 1, 0, (2, 2)),
            (57, 0, 0, (1, 3)),
            (57, 1, 0, (2, 3)),
            // Pass reader F6 (item 5409): and the skull the window lays
            // with them (item 4952), which the test-only twin left out.
            (super::slots::OPTION_DISBAND, -1, 0, (-1, -1)),
        ]
    );
    // Item 4961: the sales as `IFaceMarket::on_button_redraw` draws them,
    // against run1947's photograph of this Market selected by key (92 and
    // 60 over 115 and 82; food's arrow up, timber's down).
    let sold = super::bar_slots(&world, crate::world::CONSOLE, &[id(2006)]);
    let sales = super::bar_sales(&world, crate::world::CONSOLE, &sold);
    let shown: Vec<_> = sales
        .iter()
        .map(|s| (s.grid, s.price, s.flux.signum(), s.disabled))
        .collect();
    assert_eq!(
        shown,
        [
            ((1, 2), 92, 1, false),
            ((2, 2), 60, -1, false),
            ((1, 3), 115, 1, false),
            ((2, 3), 82, -1, false),
        ]
    );
    if let (Some(photo), Some(f)) = (
        photo_in("2026-12-01-item-4961", "run1947"),
        super::console_frame(&world, crate::world::CONSOLE),
    ) {
        let b = f.bar_origin(size);
        let rects = [RUN1947_SALES_RECT];
        let count = |sales: &[super::market::Sale]| {
            within_two(&photo, &f.left_with_sales(None, &sold, sales), b, &rects)
        };
        let ((n, now), (_, found)) = (count(&sales), count(&[]));
        println!("RUN1947_SALES: {n} pixels, {found} with none drawn, {now} now");
        // Item 4963: the labels, written where the window lays sales.
        assert!(f.label_face.is_some(), "the labels' face loads");
        let rects = [RUN1947_LABELS_RECT];
        let count = |sales: &[super::market::Sale]| {
            within_two(&photo, &f.left_with_sales(None, &sold, sales), b, &rects)
        };
        let ((ln, lnow), (_, lfound)) = (count(&sales), count(&[]));
        println!("RUN1947_LABELS: {ln} pixels, {lfound} with none written, {lnow} now");
        assert_eq!([n, found, now], RUN1947_SALES);
        assert_eq!([ln, lfound, lnow], RUN1947_LABELS);
        // Item 4975: the Market's note, wrapped as `Buffer::wrap` breaks
        // it, against the photograph's three lines.
        let face = f.note_face.as_ref().expect("the note's face loads");
        let l = f.selected.as_ref().expect("the panel's layout");
        assert_eq!(
            super::selected::wrap(face, super::selected::CARAVAN_NOTE, l.text.2 - l.text.0),
            [
                "To gain Wealth: build a",
                "Caravan here then build",
                "a new City."
            ]
        );
        let shown = super::selected_panel(&world, &[id(2006)]).expect("the Market");
        let count = |note: Option<super::selected::Note>| {
            let mut p = shown.clone();
            p.note = note;
            let (t, c) = f.right_side(size, Some(p)).expect("the right side");
            within_two(&photo, &t, c, &[RUN1947_NOTE_RECT])
        };
        let ((nn, nnow), (_, nfound)) = (count(shown.note.clone()), count(None));
        println!("RUN1947_NOTE: {nn} pixels, {nfound} with none written, {nnow} now");
        assert_eq!([nn, nfound, nnow], RUN1947_NOTE);
    }
    let at = |grid: (i32, i32)| {
        let c: &Cell = cells.iter().find(|c| c.slot.grid == grid).expect("a cell");
        (c.rect.x + c.rect.w / 2, c.rect.y + c.rect.h / 2)
    };

    let mut camera = crate::pinned_camera();
    (camera.loc_x, camera.loc_y) = crate::minimap::fog::tests::RUN1814B_LOC;
    let viewer = Some(crate::world::CONSOLE);
    let (scene, terrain) = (world.runner.scene(viewer), world.runner.terrain());
    let sim = world.runner.sim();
    let view = |cells| View {
        matrix: camera.to_screen_matrix(),
        screen: crate::pinned_screen(),
        size: Some(size),
        scene: &scene,
        terrain: &terrain,
        sim: Some(sim),
        cells,
        bar: !cells.is_empty(),
    };
    let (boxes, art) = (view(&[]), view(&cells));
    let fresh = || {
        let mut i = Input::new(crate::world::CONSOLE);
        i.roster = world.names.roster.clone();
        i.selection = sel.clone();
        i.building = true;
        i
    };
    let press = |i: &mut Input, v: &View, (x, y): (i32, i32)| {
        hud::event(i, size, frame, Event::Press { x, y }, v)
    };
    let bytes = |o: &rondata::recgame::Order| rondata::commands::encode(&o.2);

    // The rename: the box, then the cell, each then "Meroe" and Return.
    let named = |i: &mut Input, v: &View| {
        let mut got = None;
        for ev in "Meroe".chars().map(Event::Key).chain([Event::Enter]) {
            got = got.or(hud::event(i, size, frame, ev, v));
        }
        got
    };
    let mut by_box = fresh();
    let r = hud::rename_button(&by_box, &scene, size).expect("the rename box");
    assert_eq!(
        press(&mut by_box, &boxes, (r.x + r.w / 2, r.y + r.h / 2)),
        None
    );
    let renamed = named(&mut by_box, &boxes).expect("the box renames");
    let mut by_cell = fresh();
    assert_eq!(press(&mut by_cell, &art, at((3, 0))), None);
    assert_eq!(by_cell.renaming, Some(2000), "the cell opens the name");
    let got = named(&mut by_cell, &art).expect("the cell renames");
    println!("rename: {got:?}");
    assert_eq!(got, renamed);
    assert_eq!(bytes(&got), bytes(&renamed));
    let mut before = fresh();
    press(&mut before, &boxes, at((3, 0)));
    assert_eq!(before.renaming, None, "no cell: the press opens no name");

    // The Citizen: the menu's `C` row and the roster's button, then (0, 0).
    let citizen = laid
        .iter()
        .find(|s| s.3 == (0, 0))
        .map(|s| s.1)
        .expect("the Citizen's cell");
    let mut by_key = fresh();
    let b = hud::menu(&by_key, size)
        .into_iter()
        .find(|b| b.ty == citizen)
        .expect("the menu's Citizen row");
    let keyed = press(&mut by_key, &boxes, (b.rect.x + 4, b.rect.y + 4)).expect("the row trains");
    let mut by_roster = fresh();
    let b = hud::roster_menu(&by_roster, &scene, Some(sim), size)
        .into_iter()
        .find(|b| b.ty() == citizen)
        .expect("the roster's Citizen");
    let rostered =
        press(&mut by_roster, &boxes, (b.rect.x + 4, b.rect.y + 4)).expect("the button trains");
    let mut by_cell = fresh();
    let got = press(&mut by_cell, &art, at((0, 0))).expect("the cell trains");
    println!("citizen: {got:?}");
    assert_eq!((&got, &got), (&keyed, &rostered));
    assert_eq!(bytes(&got), bytes(&keyed));
    assert_eq!(press(&mut fresh(), &boxes, at((0, 0))), None, "no cell");

    // The alarm (4, 0): `do_alarm`, the event the citizen's button sends.
    let alarm = fresh()
        .event(frame, Event::Alarm, &boxes)
        .expect("the alarm");
    let got = press(&mut fresh(), &art, at((4, 0))).expect("the cell alarms");
    println!("alarm: {got:?}");
    assert_eq!(bytes(&got), bytes(&alarm));
    assert_eq!(press(&mut fresh(), &boxes, at((4, 0))), None, "no cell");

    // The gather point (3, 3): a pick, then the ground, against the right
    // press's gather on the same pixel.
    let ground = (960, 700);
    let mut by_cell = fresh();
    assert_eq!(press(&mut by_cell, &art, at((3, 3))), None);
    assert_eq!(
        by_cell.picking,
        Some(OPTION_GATHER),
        "the cell arms the pick"
    );
    let got = press(&mut by_cell, &art, ground).expect("the pick gathers");
    assert_eq!(by_cell.picking, None, "the pick is spent");
    let right = hud::event(
        &mut fresh(),
        size,
        frame,
        Event::RightPress {
            x: ground.0,
            y: ground.1,
        },
        &boxes,
    )
    .expect("the right press gathers");
    println!("gather: {got:?}");
    assert_eq!(bytes(&got), bytes(&right));
    let mut before = fresh();
    press(&mut before, &boxes, at((3, 3)));
    assert_eq!(before.picking, None, "no cell: no pick");

    // The upgrade (0, 3), greyed: nothing, and the selection stands. With
    // no cells its pixel is under the Citizen's row.
    let mut by_cell = fresh();
    assert_eq!(press(&mut by_cell, &art, at((0, 3))), None);
    assert_eq!(
        (&by_cell.selection, by_cell.picking, &by_cell.line),
        (&sel, None, &None)
    );
    let under = press(&mut fresh(), &boxes, at((0, 3)));
    assert_eq!(under, Some(keyed.clone()), "the box over the greyed cell");

    // The boxes beside the cells.
    let input = fresh();
    let keys: Vec<char> = hud::menu_beside(&input, &scene, None, size, &cells)
        .iter()
        .map(|b| b.key)
        .collect();
    let menu: Vec<char> = hud::menu(&input, size).iter().map(|b| b.key).collect();
    println!("menu: {menu:?} beside the cells {keys:?}");
    assert_eq!(
        keys,
        menu.iter()
            .copied()
            .filter(|&k| k != 'v')
            .collect::<Vec<_>>()
    );
    // Item 4864: with the walk, a row shows only where the original's
    // panel offers its type. The capital's offers neither the menu's `W`
    // nor its `G` row, so none stands beside the cells; each keeps its
    // key, and with no cells the Citizen's row stands as before.
    let offered: Vec<char> = hud::menu_beside(&input, &scene, Some(sim), size, &cells)
        .iter()
        .map(|b| b.key)
        .collect();
    assert_eq!(
        offered,
        Vec::<char>::new(),
        "the capital offers no other row"
    );
    let boxed: Vec<char> = hud::menu_beside(&input, &scene, Some(sim), size, &[])
        .iter()
        .map(|b| b.key)
        .collect();
    assert_eq!(boxed, vec!['v'], "with no cells, the Citizen's row alone");
    // Item 5307: the menu's rows are the original's typed train keys. `w`
    // on the capital is the keymap's gather of wood, which orders; `g` is
    // a Barracks' alone, and the capital is none.
    for k in keys {
        assert_eq!(
            fresh().event(frame, Event::Key(k), &boxes).is_some(),
            k != 'g',
            "the {k:?} row's key on the capital"
        );
    }
    assert!(
        hud::roster_beside(&input, &scene, Some(sim), size, &cells)
            .iter()
            .all(|b| b.ty() != citizen)
    );
    assert_eq!(hud::rename_beside(&input, &scene, size, true), None);
    assert!(hud::disband_button(&input, &scene, size).is_some());
    assert!(hud::stance_button(&input, &scene, size).is_some());
    assert!(hud::infinite_button(&input, &scene, size).is_some());
    assert_eq!(hud::city_menu(&input, &scene, size).len(), 4);

    // Item 4868: the keymap's defaults give the seven boxes' orders. Each
    // box with no cells, then its key with the cells laid, byte for byte.
    let centre = |r: crate::hud::Rect| (r.x + r.w / 2, r.y + r.h / 2);
    // Delete's is neither's on a capital: `validate_disband` refuses it
    // (item 5506, §113.4), as the original lays no skull on one.
    let r = hud::disband_button(&input, &scene, size).unwrap();
    assert_eq!(press(&mut fresh(), &boxes, centre(r)), None, "the box");
    let delete = Event::Key(crate::input::DELETE);
    assert_eq!(hud::event(&mut fresh(), size, frame, delete, &art), None);
    let mut pairs: Vec<(crate::hud::Rect, char, bool)> = vec![(
        hud::infinite_button(&input, &scene, size).unwrap(),
        'q',
        false,
    )];
    for (b, k) in hud::city_menu(&input, &scene, size)
        .into_iter()
        .zip(['f', 'w', 'm', 'a'])
    {
        pairs.push((b.rect, k, false));
    }
    let mut minted = Vec::new();
    for &(r, k, shift) in &pairs {
        let by_box = press(&mut fresh(), &boxes, centre(r)).expect("the box orders");
        let mut i = fresh();
        i.mods.shift = shift;
        let by_key = hud::event(&mut i, size, frame, Event::Key(k), &art).expect("the key orders");
        assert_eq!(bytes(&by_key), bytes(&by_box), "{k:?}");
        // Made to fail: with the cells laid, the box's pixel no longer
        // gives its order.
        assert_ne!(
            press(&mut fresh(), &art, centre(r)).map(|o| bytes(&o)),
            Some(bytes(&by_box)),
            "{k:?}'s box stands beside the cells"
        );
        minted.push((k, by_key.2));
    }
    println!("keyed: {minted:?}");
    // Shift and T is the units' (−3): on the capital it orders nothing,
    // and the original gives a city centre no stance by key or cell.
    let mut i = fresh();
    i.mods.shift = true;
    assert_eq!(hud::event(&mut i, size, frame, Event::Key('T'), &art), None);
    let r = hud::stance_button(&input, &scene, size).unwrap();
    assert_eq!(press(&mut fresh(), &art, centre(r)), None, "no stance box");

    // Item 4970: the Market's four sales and its skull take their presses
    // from the art. Each box with no cells, then its cell with the art
    // laid, byte for byte; with the art laid the box's pixel gives no
    // order of its own.
    let market_sel = vec![id(2006)];
    let skull = super::disband_cell(&world, crate::world::CONSOLE, &market_sel, size)
        .expect("the Market's skull");
    println!("RUN1935_DISBAND_CELL: {:?}", skull.rect);
    assert_eq!(
        skull.rect, RUN1935_DISBAND_CELL,
        "run1935's skull, (756, 972) to (777, 994)"
    );
    assert_eq!(
        super::disband_cell(&world, crate::world::CONSOLE, &sel, size),
        None,
        "no skull on the capital"
    );
    // Pass reader F6 (item 5409): the window's cells, the skull among them.
    let market_cells =
        super::laid_cells(&world, &selecting(crate::world::CONSOLE, &market_sel), size);
    assert_eq!(market_cells.last(), Some(&skull), "the skull is laid last");
    let market_art = view(&market_cells);
    let at_market = || {
        let mut i = fresh();
        i.selection = market_sel.clone();
        i
    };
    let row = hud::market_menu(&at_market(), &scene, size);
    assert_eq!(row.len(), 4, "the boxes as found: {row:?}");
    let mut sold = Vec::new();
    for b in &row {
        let by_box = press(&mut at_market(), &boxes, centre(b.rect)).expect("the box trades");
        let opt = if b.buy {
            crate::frame::slots::OPTION_BUY
        } else {
            crate::frame::slots::OPTION_SELL
        };
        let c = market_cells
            .iter()
            .find(|c| c.slot.option == opt && c.slot.ty == b.good as i32)
            .expect("the sale's cell");
        let by_cell =
            press(&mut at_market(), &market_art, centre(c.rect)).expect("the cell trades");
        assert_eq!(bytes(&by_cell), bytes(&by_box), "{}", b.label());
        // Made to fail: with the art laid, the box's pixel no longer trades.
        assert_ne!(
            press(&mut at_market(), &market_art, centre(b.rect)).map(|o| bytes(&o)),
            Some(bytes(&by_box)),
            "{} stands beside the cells",
            b.label()
        );
        sold.push((b.label(), c.slot.grid));
    }
    println!("sold: {sold:?}");
    let disband = at_market()
        .event(frame, Event::Disband { all: 0 }, &boxes)
        .expect("the Market disbands");
    let by_box = hud::disband_button(&at_market(), &scene, size).expect("the DISBAND box");
    let by_box = press(&mut at_market(), &boxes, centre(by_box)).expect("the box disbands");
    let by_skull = press(&mut at_market(), &market_art, centre(skull.rect)).expect("the skull");
    println!("skull: {by_skull:?}");
    assert_eq!(bytes(&by_skull), bytes(&disband));
    assert_eq!(bytes(&by_skull), bytes(&by_box));
    assert_ne!(
        press(
            &mut at_market(),
            &view(&market_cells[..market_cells.len() - 1]),
            centre(skull.rect)
        )
        .map(|o| bytes(&o)),
        Some(bytes(&disband)),
        "no skull's cell: its pixel disbands nothing"
    );
}

/// **Run1935's skull on the screen** (item 4970): item 4952's rectangle
/// on the photograph, (756, 972) to (777, 994) at 1,920 × 1,080, where
/// [`super::disband_cell`] lays the skull's press.
const RUN1935_DISBAND_CELL: crate::hud::Rect = crate::hud::Rect {
    x: 756,
    y: 972,
    w: 21,
    h: 22,
};

/// **A citizen's cells in the window** (item 4887, `docs/RENDERER.md`
/// §6.28), on the lobby's frame 1 at the photograph's size: one of the
/// console's citizens selected alone lays `make_options`' eleven standard
/// adds as cells, each its roster row taken off and each clear cell's
/// press sending its row's event; the menu's `F` and `B` rows stand for
/// it until item 4890, which takes them off beside the page cells and
/// draws the art's panel for the citizen. A unit that is no citizen lays no cells and, with the walk, is
/// offered no `F` or `B` row; with a build page open the bar lays none.
/// Made to fail: with no cells drawn, every standard row stands.
#[test]
fn a_citizen_lays_its_standard_cells() {
    use crate::hud;
    use crate::input::{Input, OPTION_BUILD, OPTION_BUILD_WONDER};
    let root = crate::driven::install_path();
    let mut world = match crate::world::World::open_game(
        &root,
        &crate::world::gamelog_dir(),
        crate::world::Game::Lobby,
    ) {
        Ok(w) => w,
        Err(e) => {
            println!("skipping: {e}");
            return;
        }
    };
    world.run_to(1);
    let size = crate::minimap::QUAD_FRAME;
    let who = crate::world::CONSOLE;
    let sim = world.runner.sim();
    let citizen = |t: i32| [0x32, 0x33].contains(&(t + rondata::load::BASE_UNITTYPES));
    let pick = |want: bool| {
        sim.units
            .iter()
            .find(|u| {
                u.alive() && u.owner == who && u.ty.is_some_and(|t| citizen(t as i32) == want)
            })
            .map(|u| sim::observe::ObjId {
                who: u.owner,
                o: u.index,
            })
            .expect("a unit of the console's")
    };
    let (c, other) = (pick(true), pick(false));
    let scene = world.runner.scene(Some(who));
    let input_of = |id| {
        let mut i = Input::new(who);
        i.roster = world.names.roster.clone();
        i.selection = vec![id];
        i
    };

    let input = input_of(c);
    let cells = super::laid_cells(&world, &input, size);
    let mut laid: Vec<_> = cells.iter().map(|x| (x.slot.option, x.slot.grid)).collect();
    laid.sort_unstable();
    println!("CITIZEN_CELLS {laid:?}");
    assert_eq!(
        laid,
        [
            (0, (0, 1)),
            (1, (1, 1)),
            (2, (2, 1)),
            (3, (3, 1)),
            (9, (0, 0)),
            (10, (1, 0)),
            (14, (1, 2)),
            (25, (0, 3)),
            (26, (1, 3)),
            (27, (4, 0)),
            (33, (0, 2)),
        ]
    );
    let rows = hud::roster_beside(&input, &scene, Some(sim), size, &cells);
    assert!(
        rows.iter().all(|b| b.ty() >= 0),
        "every typeless row is a cell's: {rows:?}"
    );
    let standing = hud::roster_beside(&input, &scene, Some(sim), size, &[]);
    assert_eq!(
        standing.iter().filter(|b| b.ty() < 0).count(),
        11,
        "made to fail"
    );
    for cell in &cells {
        let row = standing
            .iter()
            .find(|b| b.ty() < 0 && b.button.option == cell.slot.option)
            .expect("its row");
        let want = (!row.greyed()).then_some(row.ev);
        assert_eq!(cell.event(), want, "{:?}", cell.slot);
    }
    let keys = |i: &Input| -> Vec<char> {
        hud::menu_beside(i, &scene, Some(sim), size, &cells)
            .iter()
            .map(|b| b.key)
            .collect()
    };
    // Item 4890: the page cells are the farm's and the barracks' way in,
    // so the menu's `F` box stands down beside them; with no
    // cells it stands (made to fail), and its type is a page's row.
    assert_eq!(keys(&input), Vec::<char>::new(), "the page cells lay F");
    let bare: Vec<char> = hud::menu_beside(&input, &scene, Some(sim), size, &[])
        .iter()
        .map(|b| b.key)
        .collect();
    assert_eq!(bare, vec!['f'], "made to fail: no cells, the box stands");
    let mut paged_types: Vec<i32> = Vec::new();
    for page in [
        OPTION_BUILD,
        crate::input::OPTION_BUILD_MILITARY,
        crate::input::OPTION_BUILD_WONDER,
    ] {
        assert!(
            cells
                .iter()
                .any(|c| c.slot.option == page && c.slot.disable == 0)
        );
        let open = Input {
            page: Some(page),
            ..input_of(c)
        };
        paged_types.extend(
            hud::roster_menu(&open, &scene, Some(sim), size)
                .iter()
                .map(|b| b.ty()),
        );
    }
    for (key, ty) in crate::input::BUILD_KEYS {
        assert!(
            paged_types.contains(ty),
            "{key}'s type {ty} is a page's row"
        );
    }
    // Item 4890: the art's selected panel draws the citizen: its type's
    // name, the age tier's picture and the bar.
    let panel = super::selected_panel(&world, &[c]).expect("one unit");
    println!("CITIZEN_PANEL {panel:?}");
    let u = sim
        .units
        .iter()
        .find(|u| u.alive() && u.owner == c.who && u.index == c.o)
        .expect("the citizen");
    let ty = u.ty.expect("typed");
    assert_eq!(panel.title, world.names.units[ty]);
    assert_eq!(panel.title, "Citizen");
    assert_eq!(panel.hits, None, "prefs & 2 clear");
    // `draw_stat`'s two for a Citizen (ATTACK 4, ARMOR 0, RANGE 0-0): the
    // attack, then the armor.
    let figures: Vec<(usize, &str)> = panel
        .stats
        .iter()
        .map(|s| (s.case, s.line.as_str()))
        .collect();
    assert_eq!(figures, [(1, "4"), (0, "0")]);
    assert_eq!(panel.picture, Some(super::selected::Face::Unit(ty, 0)));
    assert_eq!(panel.health, Some((u.health, u.max_health)));
    assert!(!panel.capital);
    // The plain panel's line then stands down (`window/scene.rs`'s `art_panel`).
    assert!(super::console_frame(&world, who).is_some() && !panel.title.is_empty());
    // The face is on the install: `CITIZENS-DEFAULT-AGE0`, `TEX_UNITS_0`
    // (4, 0) on `IFACEBUTTON_UNIT`'s 61 × 39 grid.
    let frame = super::console_frame(&world, who).expect("the frame");
    let slot = frame.slot_art.as_ref().expect("the slots' art");
    let (_, crop, _) = slot.unit(ty, 0).expect("the citizen's face");
    assert_eq!(crop, (4 * 62, 0, 61, 39));
    // The plain boxes for the orders the cells lay stand down (seen on
    // the still): GARRISON and EXPLORE; a press where each stood is not
    // theirs.
    for (b, option) in [
        (
            hud::garrison_button(&input, &scene, size),
            crate::input::OPTION_GARRISON,
        ),
        (
            hud::auto_explore_button(&input, &scene, size),
            crate::input::OPTION_AUTO_EXPLORE,
        ),
    ] {
        let r = b.expect("the box stands for a citizen");
        assert!(cells.iter().any(|c| c.slot.option == option));
        let (x, y) = r.centre();
        let mut i = input.clone();
        let terrain = world.runner.terrain();
        let camera = crate::pinned_camera();
        let v = |cells| crate::input::View {
            matrix: camera.to_screen_matrix(),
            screen: crate::pinned_screen(),
            size: Some(size),
            scene: &scene,
            terrain: &terrain,
            sim: Some(sim),
            cells,
            bar: !cells.is_empty(),
        };
        let mut j = input.clone();
        let bare = hud::event(
            &mut j,
            size,
            1,
            crate::input::Event::Press { x, y },
            &v(&[]),
        );
        let laid = hud::event(
            &mut i,
            size,
            1,
            crate::input::Event::Press { x, y },
            &v(&cells),
        );
        assert!(
            bare.is_some() || j.garrisoning,
            "made to fail: with no cells the {option} box takes the press"
        );
        assert!(laid.is_none() && !i.garrisoning, "the {option} box is off");
    }

    let input = input_of(other);
    // Item 4901: a unit that is no citizen lays its own standard cells
    // (`input::other_unit_adds`), and no build page among them.
    let laid = super::laid_cells(&world, &input, size);
    let options: Vec<i32> = laid.iter().map(|c| c.slot.option).collect();
    let mut want: Vec<i32> = crate::input::other_unit_adds(sim, who, other)
        .iter()
        .map(|(b, _)| b.option)
        .collect();
    // Item 4911: and its spells, the Scout's Counterintelligence at (0, 1).
    let art = world
        .frame_art
        .as_ref()
        .and_then(|a| a.slot_art.clone())
        .expect("the slots' art");
    let ou = sim
        .units
        .iter()
        .position(|x| x.alive() && x.owner == who && x.index == other.o)
        .expect("the other unit");
    want.extend(
        super::slots::spell_adds(sim, &art, ou)
            .iter()
            .map(|s| s.option),
    );
    let mut got = options.clone();
    want.sort_unstable();
    got.sort_unstable();
    assert!(!want.is_empty(), "the other unit's arm lays cells");
    assert_eq!(got, want, "the other unit's cells are its own arm's");
    assert!(
        !options
            .iter()
            .any(|o| (OPTION_BUILD..=OPTION_BUILD_WONDER).contains(o)),
        "no build page for a unit that is no citizen"
    );
    assert_eq!(keys(&input), Vec::<char>::new(), "no citizen, no build row");
    let without: Vec<char> = hud::menu_beside(&input, &scene, None, size, &[])
        .iter()
        .map(|b| b.key)
        .collect();
    assert_eq!(without, vec!['f'], "without the walk, any unit");
    // Item 4913: the Scout's figures, run1913's photograph's: the armor,
    // then the craft's `mana_left/mana` on row 1's `stat_long`.
    let panel = super::selected_panel(&world, &[other]).expect("the Scout");
    assert_eq!(panel.title, "Scout");
    let figures: Vec<(usize, &str)> = panel
        .stats
        .iter()
        .map(|s| (s.case, s.line.as_str()))
        .collect();
    println!("SCOUT_FIGURES {figures:?}");
    assert_eq!(figures, [(0, "0"), (9, "500/500")]);
    let places: Vec<super::selected::Place> = super::selected::fill(&panel.stats)
        .iter()
        .map(|&(p, _)| p)
        .collect();
    assert_eq!(
        places,
        [
            super::selected::Place::Short(0, 0),
            super::selected::Place::Long(1)
        ]
    );
    // Made to fail by seat: a unit not the console's draws no craft.
    assert!(
        super::unit_stats(sim, ou, who + 1)
            .iter()
            .all(|s| s.case != 9)
    );

    let paged = Input {
        page: Some(OPTION_BUILD),
        ..input_of(c)
    };
    // Pass reader F6 (item 5409): the window lays the citizen's build
    // page in this state (item 5392), and the test asks the window's own
    // `laid_cells`. Seen red as the old `is_empty()` asserted on it.
    let art = world
        .frame_art
        .as_ref()
        .and_then(|a| a.slot_art.clone())
        .expect("the slots' art");
    let page: Vec<_> = super::slots::page_arm(sim, &world.names.roster, &art, who, OPTION_BUILD)
        .iter()
        .map(|s| (s.option, s.ty, s.grid))
        .collect();
    let laid: Vec<_> = super::laid_cells(&world, &paged, size)
        .iter()
        .filter(|c| c.slot.option != super::slots::OPTION_DISBAND)
        .map(|c| (c.slot.option, c.slot.ty, c.slot.grid))
        .collect();
    println!("CITIZEN_PAGE {laid:?}");
    assert!(!laid.is_empty(), "the window lays the build page");
    assert_eq!(laid, page, "the page's cells are page_arm's");
}

/// **Run1936's five Citizens' health bars** (item 4936), each
/// `(left, top, right, bottom)` inclusive on the 1920 × 1080 photograph
/// `run1936-3294.png` (item 4931's take): the pure green (`g >= 200`,
/// `r, b <= 80`) in the right window, one solid 52 × 3 run a member.
/// Column-major: the first column's four, then the second column's one.
const RUN1936_BARS: [(i32, i32, i32, i32); 5] = [
    (663, 949, 714, 951),
    (663, 986, 714, 988),
    (663, 1023, 714, 1025),
    (663, 1060, 714, 1062),
    (725, 949, 776, 951),
];

/// **A group's member bars land on run1936's pixels** (item 4936,
/// `docs/RENDERER.md` §6.28): five full-health members composed on the
/// right side of a 1920 × 1080 frame, and every green run of ours, each
/// its bounding rectangle, equal to [`RUN1936_BARS`]. Before item 4936
/// the buttons started at `object`'s (33, 22), and the first bar was
/// (692, 967, 743, 969), (+29, +18) from theirs.
#[test]
fn a_group_s_member_bars_are_run1936_s() {
    let root = crate::driven::install_path();
    let art = match FrameArt::load(&root) {
        Ok(a) => a,
        Err(e) => {
            println!("skipping: {e}");
            return;
        }
    };
    let frame = art.frame(None).expect("the default frame");
    let member = selected::Member {
        picture: None,
        health: Some((50, 50)),
        mana: None,
    };
    let panel = selected::Panel {
        team: [0, 0, 255],
        capital: false,
        stats: Vec::new(),
        title: String::new(),
        hits: None,
        picture: None,
        health: None,
        mana: None,
        group: vec![member; 5],
        disband: false,
        note: None,
        progress: None,
    };
    let size = (1920, 1080);
    let (t, c) = frame
        .right_side(size, Some(panel))
        .expect("the right side composes");
    let green = |x: i32, y: i32| {
        texel_of(&t, c, x, y).is_some_and(|p| p[1] >= 200 && p[0] <= 80 && p[2] <= 80)
    };
    let mut seen = std::collections::HashSet::new();
    let mut ours = Vec::new();
    for y in c.1..size.1 {
        for x in c.0..size.0 {
            if !green(x, y) || !seen.insert((x, y)) {
                continue;
            }
            let (mut r, mut stack) = ((x, y, x, y), vec![(x, y)]);
            while let Some((px, py)) = stack.pop() {
                r = (r.0.min(px), r.1.min(py), r.2.max(px), r.3.max(py));
                for n in [(px + 1, py), (px - 1, py), (px, py + 1), (px, py - 1)] {
                    if green(n.0, n.1) && seen.insert(n) {
                        stack.push(n);
                    }
                }
            }
            ours.push(r);
        }
    }
    ours.sort();
    println!("ours: {ours:?}");
    assert_eq!(ours, RUN1936_BARS.to_vec(), "the five bars, theirs");
}

/// Item 4939's photographs, on disk as TGA beside the item's lab notes
/// (item 4931's takes, converted): `None`, said, where absent.
fn photo_4939(run: &str) -> Option<render::tga::Image> {
    photo_in("2026-12-01-item-4939", run)
}

/// A photograph of frame 3294 under `~/ron-data/lab-experiments/<dir>/`.
fn photo_in(dir: &str, run: &str) -> Option<render::tga::Image> {
    photo_named(dir, &format!("{run}-3294"))
}

/// The photograph `<name>.tga` under `~/ron-data/lab-experiments/<dir>/`.
pub(crate) fn photo_named(dir: &str, name: &str) -> Option<render::tga::Image> {
    let path = std::path::PathBuf::from(std::env::var_os("HOME").unwrap_or_default())
        .join("ron-data/lab-experiments")
        .join(dir)
        .join(format!("{name}.tga"));
    let Ok(bytes) = std::fs::read(&path) else {
        println!("skipping: no photograph at {}", path.display());
        return None;
    };
    Some(render::tga::decode(&bytes).expect("the photograph decodes"))
}

/// Pixels of `t` (corner `c`) inside `rects` and on the photograph, and
/// those within two levels of it on every channel.
pub(crate) fn within_two(
    photo: &render::tga::Image,
    t: &Texels,
    c: (i32, i32),
    rects: &[(i32, i32, i32, i32)],
) -> (usize, usize) {
    let (mut n, mut near) = (0, 0);
    for &(x0, y0, x1, y1) in rects {
        for y in y0..y1.min(photo.height as i32) {
            for x in x0..x1.min(photo.width as i32) {
                let Some(p) = texel_of(t, c, x, y) else {
                    continue;
                };
                let i = (y as usize * photo.width + x as usize) * 4;
                n += 1;
                near += usize::from((0..3).all(|k| p[k].abs_diff(photo.rgba[i + k]) <= 2));
            }
        }
    }
    (n, near)
}

/// **Run1936's five Citizens, pictures and all** (item 4939,
/// `docs/RENDERER.md` §6.28): `[pixels, within two levels as found, now]`
/// over the five member buttons, 60 × 35 each. As found the `object`
/// button's centred cut, (248, 2) 60 × 35 at 1:1; now the whole cell
/// (248, 0) 61 × 39 stretched, `clip_scale` clear on a pooled button.
const RUN1936_MEMBERS: [usize; 3] = [10_500, 3_350, 10_500];

/// **A group's member pictures are run1936's** (item 4939): five
/// full-health Citizens (`CITIZENS-DEFAULT-AGE0`, record 0, tier 0) on the
/// right side of the 1,920 × 1,080 frame, every pixel of each button
/// against the photograph.
#[test]
fn a_group_s_member_pictures_are_run1936_s() {
    let Some(photo) = photo_4939("run1936") else {
        return;
    };
    let root = crate::driven::install_path();
    let art = match FrameArt::load(&root) {
        Ok(a) => a,
        Err(e) => {
            println!("skipping: {e}");
            return;
        }
    };
    let frame = art.frame(None).expect("the default frame");
    let slot = frame.slot_art.as_ref().expect("the slots' art");
    let (_, cell, clip) = slot.unit(0, 0).expect("the Citizen's face");
    assert_eq!(
        (cell, clip),
        ((4 * 62, 0, 61, 39), -1),
        "CITIZENS-DEFAULT-AGE0"
    );
    let member = selected::Member {
        picture: Some(selected::Face::Unit(0, 0)),
        health: Some((50, 50)),
        mana: None,
    };
    let panel = selected::Panel {
        team: [0, 0, 255],
        capital: false,
        stats: Vec::new(),
        title: String::new(),
        hits: None,
        picture: None,
        health: None,
        mana: None,
        group: vec![member; 5],
        disband: false,
        note: None,
        progress: None,
    };
    let size = (1920, 1080);
    let (t, c) = frame
        .right_side(size, Some(panel))
        .expect("the right side composes");
    // Each button off its bar: the bar's green starts 4 in and 7 up from
    // the bottom of a 60 × 35 button.
    let buttons: Vec<_> = RUN1936_BARS
        .iter()
        .map(|&(x, _, _, y)| (x - 4, y + 5 - 35, x - 4 + 60, y + 5))
        .collect();
    assert_eq!(buttons[0], (659, 921, 719, 956), "the first button");
    let (n, near) = within_two(&photo, &t, c, &buttons);
    println!("RUN1936_MEMBERS: {n} pixels, {near} within two levels");
    assert_eq!(
        [n, near],
        [RUN1936_MEMBERS[0], RUN1936_MEMBERS[2]],
        "the members' buttons, theirs"
    );
}

/// **Run1913's Scout, its `object` button** (item 4981, 4939b,
/// `docs/RENDERER.md` §6.28): `[pixels, within two levels as found, now]`
/// over the button's 60 × 35 on the 1,920 × 1,080 photograph. As found the
/// picture, its overlay and the hits bar agreed and the craft's blue bar
/// was not drawn (4913a): 54 × 4 rows parted.
const RUN1913_OBJECT: [usize; 3] = [2_100, 1_884, 2_100];

/// **A unit's `object` picture is run1913's** (item 4981): the Scout
/// (`SCOUT-DEFAULT-AGE0`, `tex_clip="0"`), its 61 × 39 cell cut to the
/// 60 × 35 button under `clip_scale` (the middle columns and rows), with
/// the overlay, the hits bar and the craft's bar at 500/500, as the right
/// side composes it, against the photograph; then the button alone under
/// each other `clip`, which part.
#[test]
fn a_unit_s_object_picture_is_run1913_s() {
    let Some(photo) = photo_in("2026-12-02-item-4981", "run1913") else {
        return;
    };
    let root = crate::driven::install_path();
    let art = match FrameArt::load(&root) {
        Ok(a) => a,
        Err(e) => {
            println!("skipping: {e}");
            return;
        }
    };
    let frame = art.frame(None).expect("the default frame");
    let slot = frame.slot_art.as_ref().expect("the slots' art");
    // `unitrules.xml`'s record 19, `GRAPH` `SCOUT`.
    const SCOUT: usize = 19;
    let (page, cell, clip) = slot.unit(SCOUT, 0).expect("the Scout's face");
    assert_eq!((cell, clip), ((3 * 62, 0, 61, 39), 0), "SCOUT-DEFAULT-AGE0");
    let l = frame.selected.as_ref().expect("IFACESELECTED");
    let size = (1920, 1080);
    let b = frame.bar_origin(size);
    let w = frame.right.window(size.0).expect("the right window");
    let (x0, y0, x1, y1) = l.object;
    let rect = (
        b.0 + w.0 + x0,
        b.1 + w.1 + y0,
        b.0 + w.0 + x1,
        b.1 + w.1 + y1,
    );
    assert_eq!(rect, (688, 939, 748, 974), "the button's place");
    let count = |mana| {
        let panel = selected::Panel {
            team: [255, 0, 0],
            capital: false,
            stats: Vec::new(),
            title: "Scout".to_string(),
            hits: None,
            picture: Some(selected::Face::Unit(SCOUT, 0)),
            health: Some((50, 50)),
            mana,
            group: Vec::new(),
            disband: false,
            note: None,
            progress: None,
        };
        let (t, c) = frame
            .right_side(size, Some(panel))
            .expect("the right side composes");
        within_two(&photo, &t, c, &[rect])
    };
    let (n, found) = count(None);
    let (_, now) = count(Some((500, 500)));
    println!("RUN1913_OBJECT: {n} pixels, {found} as found, {now} now");
    assert_eq!(
        [n, found, now],
        RUN1913_OBJECT,
        "the Scout's button, theirs"
    );
    // The cut: the button alone over its own rectangle, each `clip`.
    let cut = |clip: Option<i32>| {
        let mut t = Texels {
            w: 60,
            h: 35,
            rgba: vec![0; 60 * 35 * 4],
        };
        selected::object_button(
            &mut t,
            (rect.0, rect.1),
            rect,
            Some((page, cell)),
            clip,
            slot.overlay(false),
            Some((50, 50)),
            Some((500, 500)),
        );
        within_two(&photo, &t, (rect.0, rect.1), &[rect]).1
    };
    let cuts = [None, Some(-1), Some(0), Some(1)].map(cut);
    println!("RUN1913_OBJECT cuts (whole, left, middle, right): {cuts:?}");
    // A 61-wide cell into 60 keeps `(61 − 60) / 2 = 0` columns' offset in
    // the middle, so the left and middle cuts are one; the right cut, one
    // column over (4939b's `tex_clip="1"`), and the whole cell part.
    assert_eq!(cuts[2], now, "the type's own cut is the photograph's");
    assert_eq!(cuts[1], cuts[2], "the left cut is the middle one");
    assert!(
        cuts[0] < now && cuts[3] < now,
        "the whole cell and the right cut part: {cuts:?}"
    );
}

/// **Run1935's Library pictures** (item 4939, `docs/RENDERER.md` §6.28):
/// `[pixels, within two levels as found, now]` over the six drawn ages' and
/// the four lit epochs' buttons, the photograph's bottom row cutting the
/// fourth epoch's last. As found each 61 × 39 cell was stretched to its
/// button by the nearest texel, and a disabled age in the page's first row
/// drew nothing; now `clip_scale` cuts it, and a disabled age's cell moves
/// (−1, −1).
const RUN1935_LIBRARY: [usize; 3] = [11_772, 828, 11_772];

/// **The Library's pictures are run1935's** (item 4939): the window's
/// buttons as run1935 shows them (`library::window`'s look, which
/// `HUD_BUILDING_CELLS` counts): the first age, not yet available in a
/// game of seven ages, not drawn (the back's greyed picture shows in both);
/// the six after it drawn and disabled, the start's look; the four epochs
/// of the first age enabled, each column 1 of its row. Drawn into the left
/// window at its place on the 1,920 × 1,080 frame, and counted over the
/// ten drawn buttons.
#[test]
fn the_library_s_pictures_are_run1935_s() {
    use super::library::{DISABLED, LIBRARY, NO_DRAW};
    let Some(photo) = photo_4939("run1935") else {
        return;
    };
    let root = crate::driven::install_path();
    let art = match FrameArt::load(&root) {
        Ok(a) => a,
        Err(e) => {
            println!("skipping: {e}");
            return;
        }
    };
    let frame = art.frame(None).expect("the default frame");
    let slot = frame.slot_art.as_ref().expect("the slots' art");
    let lib = slot.library.as_ref().expect("IFACELIBRARY");
    let s = |row: i32, id: i32, ty: i32, disable: i32| slots::Slot {
        option: crate::input::OPTION_RESEARCH,
        ty,
        disable,
        grid: (LIBRARY + 1 + id, row),
    };
    // The ages 0x220.., and each category's first epoch: science's
    // Written Word 0x227 in row 4 up to military's Art of War 0x23c in
    // row 1.
    let mut bar = vec![s(0, 0, 0x220, DISABLED | NO_DRAW)];
    bar.extend((1..7).map(|k| s(0, k, 0x220 + k, DISABLED)));
    bar.extend((0..4).map(|cat| s(1 + cat, 0, 0x227 + 7 * (3 - cat), 0)));
    let size = (1920, 1080);
    let b = frame.bar_origin(size);
    let o = frame.library_origin().expect("the window's corner");
    let win = frame.left_with(None, &bar);
    let rects: Vec<_> = bar[1..]
        .iter()
        .map(|t| {
            let (x, y, w, h) = lib.rect(t).expect("a button of the window");
            let (x, y) = (b.0 + o.0 + x, b.1 + o.1 + y);
            (x, y, x + w, y + h)
        })
        .collect();
    assert_eq!(rects[6], (45, 960, 81, 988), "the Art of War's button");
    let (n, near) = within_two(&photo, &win, b, &rects);
    println!("RUN1935_LIBRARY: {n} pixels, {near} within two levels");
    assert_eq!(
        [n, near],
        [RUN1935_LIBRARY[0], RUN1935_LIBRARY[2]],
        "the Library's buttons, theirs"
    );
}

/// **Run1935's overlays under the pictures** (item 4964, `docs/RENDERER.md`
/// §6.28): `[pixels, within two levels with each age's and epoch's
/// overlay drawn over its picture, now]` over the ten drawn buttons of
/// `the_library_s_pictures_are_run1935_s`. `on_redraw` draws the overlay
/// after the picture, but `flush_all` flushes `TEX_LIBRARY_BACK`'s packet
/// first, so the opaque picture covers it: over, the frames part.
const RUN1935_OVERLAYS: [usize; 3] = [11_772, 9_221, 11_772];

/// **The Library's overlays are under its pictures** (item 4964): the
/// window as `the_library_s_pictures_are_run1935_s` draws it, and the same
/// with `age_overlay1` (the six disabled ages) and `cat_overlay0` (the four
/// lit epochs) laid over each picture at `0x40/0xff` and `0x80/0xff`.
#[test]
fn the_library_s_overlays_are_under_its_pictures() {
    use super::library::{DISABLED, LIBRARY, NO_DRAW};
    let Some(photo) = photo_4939("run1935") else {
        return;
    };
    let root = crate::driven::install_path();
    let art = match FrameArt::load(&root) {
        Ok(a) => a,
        Err(e) => {
            println!("skipping: {e}");
            return;
        }
    };
    let frame = art.frame(None).expect("the default frame");
    let slot = frame.slot_art.as_ref().expect("the slots' art");
    let lib = slot.library.as_ref().expect("IFACELIBRARY");
    let page = slot.page("TEX_LIBRARY_BACK").expect("TEX_LIBRARY_BACK");
    let s = |row: i32, id: i32, ty: i32, disable: i32| slots::Slot {
        option: crate::input::OPTION_RESEARCH,
        ty,
        disable,
        grid: (LIBRARY + 1 + id, row),
    };
    let mut bar = vec![s(0, 0, 0x220, DISABLED | NO_DRAW)];
    bar.extend((1..7).map(|k| s(0, k, 0x220 + k, DISABLED)));
    bar.extend((0..4).map(|cat| s(1 + cat, 0, 0x227 + 7 * (3 - cat), 0)));
    let size = (1920, 1080);
    let b = frame.bar_origin(size);
    let o = frame.library_origin().expect("the window's corner");
    let under = frame.left_with(None, &bar);
    let mut over = under.clone();
    let mut rects = Vec::new();
    for t in &bar[1..] {
        let (x, y, w, h) = lib.rect(t).expect("a button of the window");
        let enabled = t.disable & DISABLED == 0;
        let (l, tp, ow, oh) = lib.overlays[usize::from(t.grid.1 > 0)][usize::from(!enabled)];
        assert_eq!(
            (ow, oh),
            (w as usize, h as usize),
            "the overlay is the button's size"
        );
        let k = if enabled { 0x80 } else { 0x40 };
        for v in 0..oh {
            for u in 0..ow {
                let i = ((tp + v) * page.width + l + u) * 4;
                let c = &page.rgba[i..i + 4];
                let sc = |q: u8| ((u32::from(q) * k + 127) / 255) as u8;
                let (px, py) = (o.0 + x + u as i32, o.1 + y + v as i32);
                let j = (py as usize * over.w + px as usize) * 4;
                super::left::over(
                    &mut over.rgba[j..j + 4],
                    [sc(c[0]), sc(c[1]), sc(c[2]), c[3]],
                );
            }
        }
        let (x, y) = (b.0 + o.0 + x, b.1 + o.1 + y);
        rects.push((x, y, x + w, y + h));
    }
    let (n, on_top) = within_two(&photo, &over, b, &rects);
    let (_, now) = within_two(&photo, &under, b, &rects);
    println!("RUN1935_OVERLAYS: {n} pixels, {on_top} with the overlays over, {now} now");
    assert_eq!([n, on_top, now], RUN1935_OVERLAYS, "the overlays, theirs");
}

/// **Run1935's whole Library window** (item 4966, `docs/RENDERER.md`
/// §6.28): `[pixels, within two levels on interface.xml's own back (the
/// found draw), on the console's]` over the window, 319 × 163 from (0, 917),
/// the photograph's bottom cutting its last five rows, less the back's
/// transparent texels. The console is the Nubians (`Library -- Napata`),
/// `BUILD_CONTINENT` 5, in the first age: `age_update` gives it
/// `iface_SA0_library_full.tga`, and the back's grid lines read dark on it
/// as in theirs, gold on `AS0`'s. The 68 that part are 4955a's, the
/// category columns of `RUN1935_CATEGORIES`.
const RUN1935_WINDOW: [usize; 3] = [51_508, 46_549, 51_440];

/// **The Library's back is the console's nation's** (item 4966): the
/// window of `the_library_s_pictures_are_run1935_s` drawn on the default
/// frame and on the Nubians' (`frame_for(Some("SA0"), true)`), counted
/// over the window's whole rectangle.
#[test]
fn the_library_s_back_is_the_nubians_on_run1935() {
    use super::library::{DISABLED, LIBRARY, NO_DRAW};
    let Some(photo) = photo_4939("run1935") else {
        return;
    };
    let root = crate::driven::install_path();
    let art = match FrameArt::load(&root) {
        Ok(a) => a,
        Err(e) => {
            println!("skipping: {e}");
            return;
        }
    };
    let inst = rondata::Install::new(&root);
    let tribes = inst
        .tribe_defs(&inst.rules().expect("rules.xml"))
        .expect("the nations");
    let nubians = tribes
        .iter()
        .find(|t| t.name == "Nubians")
        .expect("the Nubians");
    let code = civ_code(nubians.build_continent, 0);
    assert_eq!(code, Some("SA0"), "the Nubians' first-age code");
    assert_eq!(library_file("SA0", true), "art\\iface_SA0_library_full.tga");
    let s = |row: i32, id: i32, ty: i32, disable: i32| slots::Slot {
        option: crate::input::OPTION_RESEARCH,
        ty,
        disable,
        grid: (LIBRARY + 1 + id, row),
    };
    let mut bar = vec![s(0, 0, 0x220, DISABLED | NO_DRAW)];
    bar.extend((1..7).map(|k| s(0, k, 0x220 + k, DISABLED)));
    bar.extend((0..4).map(|cat| s(1 + cat, 0, 0x227 + 7 * (3 - cat), 0)));
    let size = (1920, 1080);
    let count = |frame: &MinimapFrame| {
        let slot = frame.slot_art.as_ref().expect("the slots' art");
        let lib = slot.library.as_ref().expect("IFACELIBRARY");
        let b = frame.bar_origin(size);
        let o = frame.library_origin().expect("the window's corner");
        let (x, y, w, h) = (b.0 + o.0, b.1 + o.1, lib.back.2 as i32, lib.back.3 as i32);
        assert_eq!((x, y), (0, 917), "the window's corner");
        within_two(
            &photo,
            &frame.left_with(None, &bar),
            b,
            &[(x, y, x + w, y + h)],
        )
    };
    let found = art.frame(None).expect("the default frame");
    assert!(found.library_back.is_none(), "interface.xml's own back");
    let theirs = art.frame_for(code, true).expect("the Nubians' frame");
    assert!(theirs.library_back.is_some(), "the Nubians' back");
    let (n, was) = count(&found);
    let (_, now) = count(&theirs);
    println!("RUN1935_WINDOW: {n} pixels, {was} on interface.xml's back, {now} on the Nubians'");
    assert_eq!([n, was, now], RUN1935_WINDOW, "the window, theirs");
}

/// **Run1935's category buttons** (item 4955, `docs/RENDERER.md` §6.28):
/// `[pixels, within two levels with the first age lit, now]` over
/// `cat_age` (34 × 38) and `cat` 0..3 (34 × 28) on the 1,920 × 1,080
/// frame. Each is drawn stretched with the class's overlay; `cat_age` is
/// disabled (its age not available), the four lit by their first epochs.
/// The 68 that part are columns 1 and 32 of `cat_age`, rows 2 to 35:
/// the disabled overlay squeezed from 61 to 34 columns reads 7 % darker
/// there in theirs (4955a). As found (item 4934's 1:1 draw at full colour,
/// no overlay) 3,092.
const RUN1935_CATEGORIES: [usize; 3] = [5_100, 3_874, 5_032];

/// **The Library's category buttons are run1935's** (item 4955): the
/// window as run1935 shows it (the bar of
/// `the_library_s_pictures_are_run1935_s`), counted over the five category
/// buttons; and the same with the first age available, which lights
/// `cat_age`.
#[test]
fn the_library_s_categories_are_run1935_s() {
    use super::library::{DISABLED, LIBRARY, NO_DRAW, categories};
    let Some(photo) = photo_4939("run1935") else {
        return;
    };
    let root = crate::driven::install_path();
    let art = match FrameArt::load(&root) {
        Ok(a) => a,
        Err(e) => {
            println!("skipping: {e}");
            return;
        }
    };
    let frame = art.frame(None).expect("the default frame");
    let slot = frame.slot_art.as_ref().expect("the slots' art");
    let lib = slot.library.as_ref().expect("IFACELIBRARY");
    let s = |row: i32, id: i32, ty: i32, disable: i32| slots::Slot {
        option: crate::input::OPTION_RESEARCH,
        ty,
        disable,
        grid: (LIBRARY + 1 + id, row),
    };
    let bar = |first: i32| {
        let mut bar = vec![s(0, 0, 0x220, first)];
        bar.extend((1..7).map(|k| s(0, k, 0x220 + k, DISABLED)));
        bar.extend((0..4).map(|cat| s(1 + cat, 0, 0x227 + 7 * (3 - cat), 0)));
        bar
    };
    let theirs = bar(DISABLED | NO_DRAW);
    assert_eq!(categories(&theirs), [false, true, true, true, true]);
    assert_eq!(categories(&bar(0)), [true; 5]);
    let size = (1920, 1080);
    let b = frame.bar_origin(size);
    let o = frame.library_origin().expect("the window's corner");
    let rects: Vec<_> = lib
        .cats
        .iter()
        .map(|&(_, (x, y, w, h), _)| {
            let (x, y) = (b.0 + o.0 + x, b.1 + o.1 + y);
            (x, y, x + w, y + h)
        })
        .collect();
    assert_eq!(rects[0], (4, 920, 38, 958), "cat_age's button");
    let count = |bar: &[slots::Slot]| within_two(&photo, &frame.left_with(None, bar), b, &rects);
    let (n, lit) = count(&bar(0));
    let (_, now) = count(&theirs);
    println!("RUN1935_CATEGORIES: {n} pixels, {lit} with the first age lit, {now} now");
    assert_eq!([n, lit, now], RUN1935_CATEGORIES, "the categories, theirs");
}

/// **Run1935's skull** (item 4952, `docs/RENDERER.md` §6.28): `[pixels,
/// within two levels as found, now]` over the `disband` button's 21 × 22
/// on the 1,920 × 1,080 frame, (756, 972) to (777, 994). As found the
/// panel drew no button there.
const RUN1935_DISBAND: [usize; 3] = [462, 0, 462];

/// **The Library's `disband` button is run1935's** (item 4952): the
/// console's Library alone, its panel over the right side, counted over
/// the button's rectangle against the photograph, as found (no button)
/// and now.
#[test]
fn the_library_s_skull_is_run1935_s() {
    let Some(photo) = photo_4939("run1935") else {
        return;
    };
    let root = crate::driven::install_path();
    let art = match FrameArt::load(&root) {
        Ok(a) => a,
        Err(e) => {
            println!("skipping: {e}");
            return;
        }
    };
    let frame = art.frame(None).expect("the default frame");
    let l = frame.selected.as_ref().expect("IFACESELECTED");
    let size = (1920, 1080);
    let b = frame.bar_origin(size);
    let w = frame.right.window(size.0).expect("the right window");
    let (x0, y0, x1, y1) = l.disband.0;
    let rect = [(
        b.0 + w.0 + x0,
        b.1 + w.1 + y0,
        b.0 + w.0 + x1,
        b.1 + w.1 + y1,
    )];
    assert_eq!(rect[0], (756, 972, 777, 994), "the skull's place");
    let count = |disband: bool| {
        let panel = selected::Panel {
            team: [0, 0, 255],
            capital: false,
            stats: Vec::new(),
            title: "Library -- Napata".to_string(),
            hits: None,
            picture: None,
            health: None,
            mana: None,
            group: Vec::new(),
            disband,
            note: None,
            progress: None,
        };
        let (t, c) = frame
            .right_side(size, Some(panel))
            .expect("the right side composes");
        within_two(&photo, &t, c, &rect)
    };
    let (n, found) = count(false);
    let (_, now) = count(true);
    println!("RUN1935_DISBAND: {n} pixels, {found} as found, {now} now");
    assert_eq!([n, found, now], RUN1935_DISBAND, "the skull, theirs");
}

/// **The clock's box on the paused photographs** (item 4943,
/// `docs/RENDERER.md` §6.28): `[pixels, within two levels as found, now]`
/// over `timer_area2` on the 1,920 × 1,080 frame. Both takes stand paused
/// on 3294 (`turn_control`'s semaphore bit 0), and `graphic_tick` runs on
/// the wall clock through the pause, so the photograph's own pixels name
/// its blink's half: run1935's box is empty (`graphic_tick & 8`), with the
/// Library selected or not; run1936's reads `PAUSED: 00:03:39`. As found
/// ours wrote `Normal: 00:03:39` in both.
const RUN1935_CLOCK: [usize; 3] = [3_800, 3_067, 3_800];
const RUN1936_CLOCK: [usize; 3] = [3_800, 2_807, 3_579];

/// **The paused clock is the photographs'** (item 4943): each box
/// composed with the line `draw_button_row_area` writes as found and
/// under the pause, at a `graphic_tick` of each half; only the
/// photograph's own half agrees.
#[test]
fn the_paused_clock_is_run1935_s_and_run1936_s() {
    let root = crate::driven::install_path();
    let art = match FrameArt::load(&root) {
        Ok(a) => a,
        Err(e) => {
            println!("skipping: {e}");
            return;
        }
    };
    let frame = art.frame(None).expect("the default frame");
    let speed = &art.speeds[usize::from(crate::pace::NORMAL)];
    let size = (1920, 1080);
    let b = frame.bar_origin(size);
    let (x0, y0, x1, y1) = frame.clock;
    let rect = [(b.0 + x0, b.1 + y0, b.0 + x1, b.1 + y1)];
    // The blink's halves: lit at a tick with bit 3 clear, empty with it set.
    let (lit, dark) = (0, 8);
    for (run, half, pin) in [
        ("run1935", dark, RUN1935_CLOCK),
        ("run1936", lit, RUN1936_CLOCK),
    ] {
        let Some(photo) = photo_4939(run) else {
            return;
        };
        let count = |pause: Option<i64>| {
            let line = super::left::clock_line(speed, 3294, pause);
            let win = frame.left_with(Some(&line), &[]);
            within_two(&photo, &win, b, &rect)
        };
        let (n, found) = count(None);
        let (_, now) = count(Some(half));
        let (_, other) = count(Some(half ^ 8));
        // The box, theirs over ours, for the eye (`RON_STILL_DIR`).
        if let Some(dir) = std::env::var_os("RON_STILL_DIR") {
            let line = super::left::clock_line(speed, 3294, Some(half));
            let win = frame.left_with(Some(&line), &[]);
            let (rx0, ry0, rx1, ry1) = rect[0];
            let (w, h) = (rx1 - rx0, ry1 - ry0);
            let mut rgba = Vec::new();
            for y in 0..2 * h {
                for x in 0..w {
                    let (sx, sy) = (rx0 + x, ry0 + y % h);
                    let p = if y < h {
                        let i = (sy as usize * photo.width + sx as usize) * 4;
                        let c = &photo.rgba[i..i + 4];
                        [c[0], c[1], c[2], 255]
                    } else {
                        texel_of(&win, b, sx, sy).unwrap_or([0, 0, 0, 255])
                    };
                    rgba.extend(p);
                }
            }
            let out = std::path::PathBuf::from(dir).join(format!("{run}-clock.bmp"));
            std::fs::write(&out, crate::gpu::bmp(&rgba, (w as u32, 2 * h as u32)))
                .expect("the pair writes");
        }
        println!("{run}_CLOCK: {n} pixels, {found} as found, {now} now, {other} the other half");
        assert_eq!([n, found, now], pin, "{run}'s clock box");
        assert!(other < now, "{run}: the other half parts");
    }
}

/// **The clock's line under a pause** (item 4943): the speed's name
/// running, `PAUSED` on the blink's lit half, nothing on its dark half;
/// the graphic tick one a `0x42` ms.
#[test]
fn the_paused_line_blinks_on_the_graphic_tick() {
    use super::left::{clock_line, graphic_tick};
    assert_eq!(clock_line("Normal", 3294, None), "Normal: 00:03:39");
    assert_eq!(clock_line("Normal", 3294, Some(7)), "PAUSED: 00:03:39");
    assert_eq!(clock_line("Normal", 3294, Some(8)), "");
    assert_eq!(clock_line("Normal", 3294, Some(16)), "PAUSED: 00:03:39");
    assert_eq!(
        (graphic_tick(65), graphic_tick(66), graphic_tick(527)),
        (0, 1, 7)
    );
}

/// **A group's dropped add has no box** (item 4945, `docs/RENDERER.md`
/// §6.28): a Scout and a Citizen selected together lay the Scout's spell at
/// (0, 1), first in `SelectGroup::make_options@00716320`'s list, and the
/// Citizen's `OPTION_BUILD` there is dropped by `setup_selected`'s first
/// loop (run1579's group `0,1`, entries 0 and 6). The roster's `BUILD`
/// row then stands as no plain box, and no typeless row does. Made to
/// fail: with no cells, the `BUILD` box stands.
#[test]
fn a_group_s_dropped_add_lays_no_box() {
    use crate::hud;
    use crate::input::{Input, OPTION_BUILD, OPTION_SPELL};
    let root = crate::driven::install_path();
    let mut world = match crate::world::World::open_game(
        &root,
        &crate::world::gamelog_dir(),
        crate::world::Game::Lobby,
    ) {
        Ok(w) => w,
        Err(e) => {
            println!("skipping: {e}");
            return;
        }
    };
    world.run_to(1);
    let size = crate::minimap::QUAD_FRAME;
    let who = crate::world::CONSOLE;
    let sim = world.runner.sim();
    let citizen = |t: i32| [0x32, 0x33].contains(&(t + rondata::load::BASE_UNITTYPES));
    let mut citizens = Vec::new();
    let mut others = Vec::new();
    for u in sim.units.iter().filter(|u| u.alive() && u.owner == who) {
        let id = sim::observe::ObjId {
            who: u.owner,
            o: u.index,
        };
        if u.ty.is_some_and(|t| citizen(t as i32)) {
            citizens.push(id);
        } else {
            others.push(id);
        }
    }
    let scene = world.runner.scene(Some(who));
    let mut input = Input::new(who);
    input.roster = world.names.roster.clone();
    input.selection = vec![others[0], citizens[0], citizens[1]];
    let cells = super::laid_cells(&world, &input, size);
    let laid: Vec<_> = cells
        .iter()
        .map(|x| (x.slot.option, x.slot.ty, x.slot.grid))
        .collect();
    println!("GROUP_CELLS {laid:?}");
    assert!(
        laid.iter()
            .any(|&(o, _, g)| o == OPTION_SPELL && g == (0, 1)),
        "the scout's spell takes (0, 1)"
    );
    assert!(!laid.iter().any(|&(o, _, _)| o == OPTION_BUILD));
    let rows = hud::roster_beside(&input, &scene, Some(sim), size, &cells);
    assert!(
        rows.iter().all(|b| b.ty() >= 0),
        "no typeless row stands: {rows:?}"
    );
    let standing = hud::roster_beside(&input, &scene, Some(sim), size, &[]);
    assert!(
        standing
            .iter()
            .any(|b| b.ty() < 0 && b.button.option == OPTION_BUILD),
        "made to fail: no cells, the BUILD box stands"
    );
}

/// **Run1935's note rectangle** (item 4977): the Library's `text`
/// rectangle, as run1947's (the panel's layout does not move), raised for
/// the Library's two lines.
const RUN1935_NOTE_RECT: (i32, i32, i32, i32) = (794, 1027, 944, 1075);
/// `[pixels, within two levels as ours writes it (nothing: the console's
/// next age is not available), with the Library's note forced in]`.
const RUN1935_NOTE: [usize; 3] = [7_200, 7_200, 6_099];

/// **The panel's notes blink on its clock** (item 4977, `docs/RENDERER.md`
/// §6.28): `draw_build_text@0081f0c0`'s other two arms, by the writer's
/// predicate, on run1814b's walk at 3295 and on copies of its sim set where
/// the walk never goes (its console keeps one city and never has its next
/// age available, to 24,000).
/// - The many-city Market writes "Build Caravans to gain Wealth." at the
///   pen's top, unraised, only while `graphic_tick & 8` is clear;
/// - the Library writes "Advance to Classical Age available." raised to
///   fit, under the same blink, once the age's prerequisites hold; not
///   while it is researched, nor when it cannot be paid for;
/// - the lone-city Market's note does not blink.
///
/// And run1935's photograph, the Library selected at 3294: the rectangle
/// is the panel's back, as ours writes nothing there.
#[test]
fn the_panel_s_notes_blink_on_its_clock() {
    use super::selected::{AGE_NOTE, CARAVAN_NOTE, CARAVANS_NOTE, Note};
    let root = crate::driven::install_path();
    let mut world = match crate::world::World::open_game(
        &root,
        &crate::world::gamelog_dir(),
        crate::world::Game::Lobby,
    ) {
        Ok(w) => w,
        Err(e) => {
            println!("skipping: {e}");
            return;
        }
    };
    world.run_to(3295);
    let c = crate::world::CONSOLE;
    let techs = &world.names.techs;
    let sim = world.runner.sim();
    let find = |sim: &sim::Sim, o: i16| {
        sim.buildings
            .iter()
            .position(|b| b.owner == c && b.index == o && b.health > 0)
            .expect("the building")
    };
    let (market, library) = (find(sim, 2006), find(sim, 2005));
    let note = |sim: &sim::Sim, at: usize, tick: i64| {
        super::build_note(sim, crate::world::CONSOLE, techs, &sim.buildings[at], tick)
    };
    let lone = Note {
        line: CARAVAN_NOTE.to_string(),
        raise: true,
    };
    // The lone city's note does not blink; the Library writes nothing.
    for tick in [0, 8] {
        assert_eq!(note(sim, market, tick), Some(lone.clone()), "tick {tick}");
        assert_eq!(note(sim, library, tick), None, "tick {tick}");
    }
    // A second city: the many-city arm, at the pen's top, on the blink.
    let mut two = sim.clone();
    let city = two
        .cities
        .cities
        .iter()
        .find(|x| x.alive && x.owner == c)
        .expect("the console's city")
        .clone();
    two.cities.cities.push(city);
    assert_eq!(two.city_num(c), 2);
    let many = Note {
        line: CARAVANS_NOTE.to_string(),
        raise: false,
    };
    let blinks: Vec<_> = (0..17).map(|t| note(&two, market, t).is_some()).collect();
    assert_eq!(blinks, (0..17).map(|t| t & 8 == 0).collect::<Vec<_>>());
    assert_eq!(note(&two, market, 7), Some(many));
    // The Library: the age's prerequisites held, the blink's clear half.
    let tree = &sim.tables.tech_tree;
    let age = tree.ages[0].expect("Classical");
    assert_eq!(sim.type_avail(c, age), 0, "the walk's: not available");
    let mut ready = sim.clone();
    for i in 0..tree.num_preq(age) {
        if let sim::tech::Preq::Of(q) = tree.get_preq(&sim.tables.setup, None, age, i) {
            ready.tech[usize::from(c)].tech[q] = true;
        }
    }
    // And the age quota: the epochs `techs_per_age` asks.
    let quota = tree.techs_per_age(&sim.tables.setup, &sim.tech[usize::from(c)], age);
    ready.tech[usize::from(c)].epochs = quota;
    assert_ne!(ready.type_avail(c, age), 0, "the prerequisites held");
    let line = AGE_NOTE.replace("$AGENAME0", "Classical Age");
    let advance = Note {
        line: line.clone(),
        raise: true,
    };
    assert_eq!(note(&ready, library, 0), Some(advance.clone()));
    assert_eq!(note(&ready, library, 8), None, "the blink's set half");
    let mut queued = ready.clone();
    queued.tech[usize::from(c)].queued[age] = 1;
    assert_eq!(note(&queued, library, 0), None, "researching");
    let mut poor = ready.clone();
    poor.economy.ledgers[usize::from(c)].bucket = Default::default();
    assert_eq!(poor.type_affordable(c, age, true), 0);
    assert_eq!(note(&poor, library, 0), None, "cannot pay");
    // Item 4984: an unfinished one writes nothing. Its arm (`+0x4c` 0) puts
    // "Under Construction: " and its percentage in the shared `msg`, which
    // `update_progress` refills before any reader: a dead store.
    for (state, at) in [(&ready, library), (sim, market)] {
        let mut site = state.clone();
        site.buildings[at].active = false;
        assert!(note(state, at, 0).is_some(), "the finished one's note");
        assert_eq!(note(&site, at, 0), None, "under construction");
    }
    // The lines, as `Buffer::wrap` breaks them in the panel's 150.
    let Some(f) = super::console_frame(&world, c) else {
        println!("skipping: no console frame");
        return;
    };
    let face = f.note_face.as_ref().expect("the note's face loads");
    let l = f.selected.as_ref().expect("the panel's layout");
    let w = l.text.2 - l.text.0;
    assert_eq!(
        super::selected::wrap(face, CARAVANS_NOTE, w),
        ["Build Caravans to gain", "Wealth."]
    );
    assert_eq!(
        super::selected::wrap(face, &line, w),
        ["Advance to Classical Age", "available."]
    );
    // Run1935's photograph: nothing written, against the note forced in.
    let Some(photo) = photo_4939("run1935") else {
        return;
    };
    let size = (1920, 1080);
    let shown = super::selected_panel(&world, &[sim::observe::ObjId { who: 0, o: 2005 }])
        .expect("the Library");
    assert_eq!(shown.note, None);
    let count = |n: Option<Note>| {
        let mut p = shown.clone();
        p.note = n;
        let (t, at) = f.right_side(size, Some(p)).expect("the right side");
        within_two(&photo, &t, at, &[RUN1935_NOTE_RECT])
    };
    let ((n, now), (_, forced)) = (count(None), count(Some(advance)));
    println!("RUN1935_NOTE: {n} pixels, {now} as ours, {forced} with the note forced");
    assert_eq!([n, now, forced], RUN1935_NOTE);
}

/// **An unfinished building's progress line and bar** (item 4986,
/// `docs/RENDERER.md` §6.28): `update_progress@00824d20`'s last arm, by
/// the writer's predicate, on copies of run1814b's sim at 3295 (no
/// photograph on disk shows a progress line). The console's Library
/// `0/2005` made a site at half its `construct_time(0)` writes
/// "Constructing Library 50%"; finished, or another player's, nothing.
/// Drawn, the bar's first half is `progress_bar0`'s texels 1:1 and the
/// panel's back holds no line where none is.
#[test]
fn an_unfinished_building_draws_its_progress_line_and_bar() {
    use super::selected::Progress;
    let root = crate::driven::install_path();
    let mut world = match crate::world::World::open_game(
        &root,
        &crate::world::gamelog_dir(),
        crate::world::Game::Lobby,
    ) {
        Ok(w) => w,
        Err(e) => {
            println!("skipping: {e}");
            return;
        }
    };
    world.run_to(3295);
    let c = crate::world::CONSOLE;
    let names = world.names.clone();
    let sim = world.runner.sim();
    let at = sim
        .buildings
        .iter()
        .position(|b| b.owner == c && b.index == 2005 && b.health > 0)
        .expect("the Library");
    assert_eq!(names.builds[sim.buildings[at].ty.unwrap()], "Library");
    // Finished: no progress line.
    assert_eq!(
        super::build_progress(sim, crate::world::CONSOLE, &names, &sim.buildings[at]),
        None
    );
    let mut site = sim.clone();
    let t = site.construct_time_of(at);
    assert!(t > 1, "construct_time {t}");
    site.buildings[at].active = false;
    site.buildings[at].job_counter = t / 2;
    let p = super::build_progress(&site, crate::world::CONSOLE, &names, &site.buildings[at])
        .expect("a site");
    assert_eq!(p.line, "Constructing Library 50%");
    assert_eq!((p.done, p.of), (i64::from(t / 2), i64::from(t)));
    site.buildings[at].job_counter = t * 99 / 100;
    let q = super::build_progress(&site, crate::world::CONSOLE, &names, &site.buildings[at])
        .expect("a site");
    assert_eq!(q.percent(), 99 * i64::from(t) / 100 * 100 / i64::from(t));
    // Another player's site: the gate's console arm only.
    let mut theirs = site.clone();
    theirs.buildings[at].owner = 1;
    assert_eq!(
        super::build_progress(
            &theirs,
            crate::world::CONSOLE,
            &names,
            &theirs.buildings[at]
        ),
        None
    );
    // The bar's arithmetic: 135 wide, the half filled by `progress_bar0`.
    assert_eq!(Progress::new("x", 1, 2).filled(135), 67);
    assert_eq!(Progress::new("x", 3, 2).filled(135), 135, "held to the bar");
    // A cast whose `JOB_TIME` is 0 (item 5666): `update_progress@00824d20`
    // hands on 0 past the division, whatever its clock (`825b32`-`825b40`).
    let none = Progress::new("x", 5, 0);
    assert_eq!((none.line.as_str(), none.filled(135)), ("x 0%", 0));
    // Drawn.
    let Some(f) = super::console_frame(&world, c) else {
        println!("skipping: no console frame");
        return;
    };
    let l = f.selected.as_ref().expect("the panel's layout");
    assert_eq!(l.progress_text, (139, 26, 292, 35));
    assert_eq!(l.progress_bar, (139, 79, 274, 88));
    assert_eq!(l.progress_tex, [(308, 236, 153, 9), (308, 246, 153, 9)]);
    assert!(f.progress_face.is_some(), "arial at 12 loads");
    let size = (1920, 1080);
    let shown = super::selected_panel(&world, &[sim::observe::ObjId { who: 0, o: 2005 }])
        .expect("the Library");
    assert_eq!(shown.progress, None);
    let mut with = shown.clone();
    with.progress = Some(p.clone());
    let (tw, cw) = f.right_side(size, Some(with)).expect("the right side");
    let (tn, cn) = f.right_side(size, Some(shown)).expect("the right side");
    assert_eq!(cw, cn);
    let b = f.bar_origin(size);
    let w = f.right.window(size.0).expect("the window");
    let win = (b.0 + w.0, b.1 + w.1);
    let common = &f.caps.as_ref().expect("TEX_COMMON").common;
    let tex = |x: usize, y: usize| {
        let i = (y * common.width + x) * 4;
        [common.rgba[i], common.rgba[i + 1], common.rgba[i + 2]]
    };
    // The filled half, column by column: the crop's texel, 1:1.
    let (mut same, mut n) = (0, 0);
    for v in 0..9 {
        for u in 0..67 {
            let px = super::texel_of(&tw, cw, win.0 + 139 + u, win.1 + 79 + v).expect("on");
            n += 1;
            same += usize::from(px[..3] == tex(308 + u as usize, 236 + v as usize));
        }
    }
    // The line's rectangle: ours as found writes nothing there; now ink.
    let (mut differ, mut box_n) = (0, 0);
    for y in 26 - 14..35 {
        for x in 139..292 {
            let a = super::texel_of(&tw, cw, win.0 + x, win.1 + y).expect("on");
            let z = super::texel_of(&tn, cn, win.0 + x, win.1 + y).expect("on");
            box_n += 1;
            differ += usize::from(a != z);
        }
    }
    println!("PROGRESS_4986: bar0 {same} of {n} texels 1:1; line box {differ} of {box_n} changed");
    assert_eq!(same, n, "the filled half is progress_bar0's");
    assert!(differ > 0, "the line is written");
}

/// **An input selecting `sel` for `who`** (pass reader F6, item 5409):
/// what the window holds when `sel` is selected and no page is open, the
/// input [`super::laid_cells`] reads.
fn selecting(who: sim::Player, sel: &[sim::observe::ObjId]) -> crate::input::Input {
    let mut i = crate::input::Input::new(who);
    i.selection = sel.to_vec();
    i
}

/// The part `r` of what `layers` draw on a `size` screen, over black: each
/// quad of [`crate::overlay::Painter::rect`], in the layers' order, blended
/// at its layer's alpha. A pixel no layer reaches is `None`.
pub(crate) fn drawn_part(
    layers: &[crate::gpu::ScreenLayer],
    size: (i32, i32),
    r: crate::hud::Rect,
) -> Vec<Option<[f32; 3]>> {
    let mut out = vec![None; (r.w * r.h) as usize];
    let px = |p: [f32; 3]| {
        let x = (p[0] + 1.0) / 2.0 * size.0 as f32;
        let y = (1.0 - p[1]) / 2.0 * size.1 as f32;
        (x.round() as i32, y.round() as i32)
    };
    for l in layers {
        let a = f32::from(l.alpha) / 255.0;
        for (q, c) in l.pos.chunks(6).zip(l.col.chunks(6)) {
            let ((x0, y0), (x1, y1)) = (px(q[0]), px(q[4]));
            for y in y0.max(r.y)..y1.min(r.y + r.h) {
                for x in x0.max(r.x)..x1.min(r.x + r.w) {
                    let d = &mut out[((y - r.y) * r.w + x - r.x) as usize];
                    let under = d.unwrap_or([0.0; 3]);
                    *d = Some([0, 1, 2].map(|k| c[0][k] * 255.0 * a + under[k] * (1.0 - a)));
                }
            }
        }
    }
    out
}

/// **The mini library's toggle** (item 5686; `docs/CLIENT_INPUT.md` §118.5):
/// the pixels of its 99 by 11 within two levels of the photograph's, on
/// run1935's (the Nubians' first age, `SA0`) and on run1559b's (their
/// Modern Age, `MOD`). As found, nothing drawn, 113 on run1935's: black
/// under the banner's shadow.
const MINI_LIBRARY_TOGGLE: [usize; 2] = [99 * 11; 2];

/// **The mini library's toggle is drawn** (item 5686), off the layers the
/// screen is handed: the nation's page, against two photographs of one
/// nation in two ages, the banner's shadow over it, and against two more
/// nations' own files; and at three more window sizes,
/// with the bar open and closed, the same picture at the x the original's
/// own `get_attrib_rect_ex` answers there.
#[test]
fn the_mini_library_s_toggle_is_drawn() {
    let root = crate::driven::install_path();
    let art = match FrameArt::load(&root) {
        Ok(a) => a,
        Err(e) => {
            println!("skipping: {e}");
            return;
        }
    };
    let of = |code| art.frame_for(Some(code), true).expect("the nation's frame");
    let size = (1920, 1080);
    let at = |x| crate::hud::Rect {
        x,
        y: 25,
        w: 99,
        h: 11,
    };
    let shots = [
        ("SA0", photo_4939("run1935")),
        ("MOD", photo_in("2026-11-09-item-4038", "run1559b")),
    ];
    for ((code, photo), want) in shots.into_iter().zip(MINI_LIBRARY_TOGGLE) {
        let Some(photo) = photo else {
            continue;
        };
        let part = drawn_part(&of(code).top_layers(size, None, None), size, at(911));
        let near = part.iter().enumerate().filter(|(i, p)| {
            let (x, y) = (911 + i % 99, 25 + i / 99);
            let theirs = &photo.rgba[(y * photo.width + x) * 4..][..3];
            p.is_some_and(|p| (0..3).all(|k| (p[k] - f32::from(theirs[k])).abs() <= 2.5))
        });
        let near = near.count();
        println!("MINI_LIBRARY_TOGGLE: {code} {near} of {}", part.len());
        assert_eq!(near, want, "{code}'s toggle, theirs");
    }
    // Every photograph on disk is the Nubians'. Two other nations in one age,
    // each off its own file: the rows under the banner's shadow, 8 to 10.
    let [koreans, americans] = [3, 7].map(|continent| {
        let code = civ_code(continent, 3).expect("a nation's code");
        let path = root
            .join("art")
            .join(format!("iface_{code}_library_full.tga"));
        let page =
            render::tga::decode(&std::fs::read(path).expect("the page")).expect("it decodes");
        let part = drawn_part(&of(code).top_layers(size, None, None), size, at(911));
        for (i, p) in part.iter().enumerate().skip(8 * 99) {
            let texel = &page.rgba[((233 + i / 99) * page.width + 228 + i % 99) * 4..][..3];
            let p = p.expect("drawn").map(|c| c.round() as u8);
            assert_eq!(p, texel, "{code}'s pixel {i}");
        }
        part
    });
    assert_ne!(koreans, americans, "a nation's own");
    // The run's own rectangles (`pass-1241/runner-3/minilib-1164.txt`, R).
    let mod_ = of("MOD");
    let picture = drawn_part(&mod_.top_layers(size, None, None), size, at(911));
    for (size, x) in [((1367, 768), 634), ((1440, 900), 671), ((2560, 1440), 1231)] {
        let rect = mini_library_button(size);
        assert_eq!(rect, at(x), "the press's, at {size:?}");
        let open = mod_.layers(
            size,
            false,
            None,
            &[],
            &[],
            &Default::default(),
            None,
            None,
            None,
            false,
        );
        let closed = mod_.closed_layers(size, None, None, None);
        for layers in [open, closed] {
            assert_eq!(drawn_part(&layers, size, rect), picture, "at {size:?}");
            let round = crate::hud::Rect {
                x: x - 1,
                w: 101,
                ..rect
            };
            let side = drawn_part(&layers, size, round);
            let out = side.chunks(101).all(|r| r[0].is_none() && r[100].is_none());
            assert!(out, "nothing beside it at {size:?}");
        }
    }
}
