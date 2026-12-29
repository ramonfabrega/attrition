//! **Who holds the mouse, through the window** (items 5482 and 5505,
//! `docs/CLIENT_INPUT.md` §107.3 and §115, F09): the 183 chains
//! `tools/recomp/mouse_capture.py` ran through the original's routing on
//! run1164's packet, run through `App::on_mouse`, `App::on_moved` and
//! `App::deliver`, each event's receiver, the calls it made and the mouse
//! capture after it, then the console's `dragging`, the package's bytes
//! and `moving_cam` after the chain, against the instrument's pins; and
//! where a pin has them, the drag's width and how far its ground anchor
//! moved.
//!
//! As the instrument: the moves between events are not run (each event
//! reads its own pixel), except `D`, the right stroke past its threshold,
//! which ours measures on the moves; `K` is the pointer's number poked to
//! 14; `G` is the bit poked; a `click` (`Console::left_click`) is recorded
//! and its selection put back, as the instrument answers it. The pixels
//! are ours: the main view's on bare ground, the minimap's at its middle,
//! its corner and its frame by the instrument's offsets from the quad's
//! box. The bar's windows, a button of it and the chat box (items 5511
//! and 5514) are at the instrument's own pixels, the greyed button at one
//! of ours' own, and the options' at a slot this unit's panel lays
//! nothing in, as the instrument's is on its own unit's.
use super::*;
use input::Event;

/// One chain: its name, whether one land unit is selected, its events
/// (`event@pixel`) and its pin.
type Chain = (&'static str, bool, &'static str, &'static str);

/// The original's chains and their pins, `tools/recomp/mouse_capture.py`'s
/// `CHAINS`, `MORE`, `panels()`, `buttons()` and `PINNED` (run1164, frame 4528, slot 1), written
/// from that file. A pin is each event, its receiver (`c` the console, `m`
/// the minimap), its calls (`cam` the minimap's camera, `click` the
/// console's click, `map<n>` its `map_click`, `=1` a key taken) and the
/// holder after it; then `dragging/bytes/moving_cam`, and `w` the width
/// with the anchor's move.
const CHAINS: [Chain; 197] = [
    (
        "cycle_release_on_map",
        true,
        "R+@main D@main2 L+@main2 L-@main2 R-@map",
        "R+cc L+cc L-c- R-m- 2/27/0",
    ),
    (
        "cycle_release_on_map_then_click",
        true,
        "R+@main D@main2 L+@main2 L-@main2 R-@map L+@main L-@main",
        "R+cc L+cc L-c- R-m- L+cc L-c- 2/27/0",
    ),
    (
        "cycle_release_on_main",
        true,
        "R+@main D@main2 L+@main2 L-@main2 R-@main3",
        "R+cc L+cc L-c- R-c- 0/27/0",
    ),
    (
        "still_click_release_on_map",
        true,
        "K@main R+@main L+@main L-@main R-@map",
        "R+cc L+cc L-cclick- R-m- 0/27/0",
    ),
    (
        "empty_right_held_left_on_map",
        false,
        "R+@main L+@map L-@map R-@map",
        "R+cc L+cc L-cclick- R-m- 0/0/0",
    ),
    (
        "empty_left_held_right_on_map",
        false,
        "L+@main R+@map R-@map L-@map",
        "L+cc R+cc R-c- L-m- 0/0/0",
    ),
    (
        "map_right_release_on_main",
        true,
        "R+@map R-@main",
        "R+mm R-m- 0/0/0",
    ),
    (
        "main_right_release_on_map",
        true,
        "R+@main R-@map",
        "R+cc R-c- 0/27/0",
    ),
    (
        "map_right_left_on_main",
        true,
        "R+@map L+@main L-@main R-@main",
        "R+mm L+mcamm L-m- R-c- 0/0/0",
    ),
    (
        "map_left_right_on_main",
        true,
        "L+@map R+@main R-@main L-@main",
        "L+mcamm R+mm R-m- L-c- 0/0/1",
    ),
    (
        "mid_map_left_main",
        true,
        "M+@map L+@main L-@main M-@map",
        "M+m- L+mcamm L-m- M-m- 0/0/0",
    ),
    (
        "mid_main_left_map",
        true,
        "M+@main L+@map L-@map M-@main",
        "M+c- L+cc L-cclick- M-c- 0/0/0",
    ),
    (
        "mid_map_right_main",
        true,
        "M+@map R+@main R-@main M-@map",
        "M+m- R+mm R-m- M-m- 0/0/0",
    ),
    (
        "mid_main_release_map",
        true,
        "M+@main M-@map",
        "M+c- M-m- 0/0/0",
    ),
    ("mid_main", true, "M+@main M-@main", "M+c- M-cmap3- 0/0/0"),
    ("mid_map", true, "M+@map M-@map", "M+m- M-mmap3- 0/0/0"),
    (
        "right_held_mid_map_left_main",
        true,
        "R+@main D@main2 M+@map L+@main L-@main M-@map R-@main3",
        "R+cc M+cc L+cc L-c- M-m- R-c- 0/27/0",
    ),
    (
        "right_freed_mid_map_left_main",
        true,
        "R+@main D@main2 L+@main2 L-@main2 M+@map L+@main L-@main M-@map R-@main3",
        "R+cc L+cc L-c- M+m- L+mcamm L-m- M-m- R-c- 0/27/0",
    ),
    (
        "right_freed_mid_main_left_map",
        true,
        "R+@main D@main2 L+@main2 L-@main2 M+@main L+@map L-@map M-@main R-@main3",
        "R+cc L+cc L-c- M+c- L+cc L-c- M-c- R-c- 0/27/0",
    ),
    (
        "map_left_mid_click",
        true,
        "L+@map M+@map M-@map L-@main",
        "L+mcamm M+mm M-mmap3- L-c- 0/0/1",
    ),
    (
        "map_left_mid_click_map",
        true,
        "L+@map M+@map M-@map L-@map",
        "L+mcamm M+mm M-mmap3- L-m- 0/0/0",
    ),
    (
        "main_left_mid_map",
        true,
        "L+@main M+@map M-@map L-@main",
        "L+cc M+cc M-cmap3c L-cclick- 0/0/0",
    ),
    (
        "extra_map_left_main",
        true,
        "X+@map L+@main L-@main X-@map",
        "X+m- L+mcamm L-m- X-mmap4- 0/0/0",
    ),
    (
        "extra_main_left_map",
        true,
        "X+@main L+@map L-@map X-@main",
        "X+c- L+cc L-cclick- X-cmap4- 0/0/0",
    ),
    (
        "extra_main_release_map",
        true,
        "X+@main X-@map",
        "X+c- X-mmap4- 0/0/0",
    ),
    (
        "map_left_extra",
        true,
        "L+@map X+@map X-@map L-@main",
        "L+mcamm X+mm X-mmap4m L-m- 0/0/0",
    ),
    (
        "decided_cycle",
        true,
        "G@main R+@main D@main2 L+@main2 L-@main2 R-@main3",
        "R+cc L+cc L-cclick- R-c- 0/0/0",
    ),
    (
        "decided_drag",
        true,
        "G@main R+@main D@main2 R-@main3",
        "R+cc R-c- 0/0/0",
    ),
    (
        "decided_still",
        true,
        "G@main R+@main R-@main",
        "R+cc R-c- 0/0/0",
    ),
    (
        "decided_under_drag",
        true,
        "R+@main D@main2 G@main2 L+@main2 L-@main2 R-@main3",
        "R+cc L+cc L-cclick- R-c- 0/0/0",
    ),
    (
        "decided_map_right",
        true,
        "G@main R+@map R-@map",
        "R+mm R-m- 0/0/0",
    ),
    ("map_right", true, "R+@map R-@map", "R+mm R-m- 0/27/0"),
    (
        "decided_left",
        true,
        "G@main L+@main L-@main",
        "L+cc L-cclick- 0/0/0",
    ),
    (
        "decided_map_left",
        true,
        "G@main L+@map L-@map",
        "L+mcamm L-m- 0/0/0",
    ),
    (
        "diplo_right",
        true,
        "O@main R+@main R-@main",
        "O-- R+IFaceDiplo- R-IFaceDiplo- 0/0/0",
    ),
    (
        "diplo_left",
        true,
        "O@main L+@main L-@main",
        "O-- L+IFaceDiplo- L-IFaceDiplo- 0/0/0",
    ),
    (
        "diplo_mid",
        true,
        "O@main M+@main M-@main",
        "O-- M+IFaceDiplo- M-IFaceDiplo- 0/0/0",
    ),
    (
        "diplo_extra",
        true,
        "O@main X+@main X-@main",
        "O-- X+IFaceDiplo- X-IFaceDiplo- 0/0/0",
    ),
    (
        "diplo_map_left",
        true,
        "O@main L+@map L-@map",
        "O-- L+IFaceDiplo- L-IFaceDiplo- 0/0/0",
    ),
    (
        "diplo_map_right",
        true,
        "O@main R+@map R-@map",
        "O-- R+IFaceDiplo- R-IFaceDiplo- 0/0/0",
    ),
    (
        "diplo_wheel",
        true,
        "O@main W+@main W-@main",
        "O-- W+-- W--- 0/0/0",
    ),
    (
        "diplo_under_drag",
        true,
        "R+@main D@main2 O@main2 R-@main",
        "R+cc O-- R-IFaceDiplo- 2/0/0",
    ),
    (
        "diplo_under_drag_then_click",
        true,
        "R+@main D@main2 O@main2 R-@main C@main L+@main L-@main R+@main R-@main",
        "R+cc O-- R-IFaceDiplo- C-- L+cc L-c- R+cc R-c- 0/27/0",
    ),
    (
        "diplo_under_left",
        true,
        "L+@main O@main L-@main C@main L+@main L-@main",
        "L+cc O-- L-IFaceDiplo- C-- L+cc L-cclick- 0/0/0",
    ),
    (
        "diplo_under_map_left",
        true,
        "L+@map O@map L-@map",
        "L+mcamm O-- L-IFaceDiplo- 0/0/1",
    ),
    (
        "follow_main",
        true,
        "L+@map R+@main R-@main L-@main H@main",
        "L+mcamm R+mm R-m- L-c- Hc- 0/0/1",
    ),
    (
        "follow_frame",
        true,
        "L+@map R+@main R-@main L-@main H@frame",
        "L+mcamm R+mm R-m- L-c- HIFaceMiniMap- 0/0/1",
    ),
    (
        "follow_map",
        true,
        "L+@map R+@main R-@main L-@main H@map",
        "L+mcamm R+mm R-m- L-c- Hm- 0/0/1",
    ),
    (
        "follow_corner",
        true,
        "L+@map R+@main R-@main L-@main H@corner",
        "L+mcamm R+mm R-m- L-c- HIFaceMiniMap- 0/0/0",
    ),
    (
        "follow_main_click",
        true,
        "L+@map R+@main R-@main L-@main L+@main L-@main R+@main R-@main",
        "L+mcamm R+mm R-m- L-c- L+cc L-cclick- R+cc R-c- 0/27/1",
    ),
    (
        "follow_map_release",
        true,
        "L+@map R+@main R-@main L-@main L+@main L-@map",
        "L+mcamm R+mm R-m- L-c- L+cc L-cclick- 0/0/1",
    ),
    (
        "follow_diplo",
        true,
        "L+@map R+@main R-@main L-@main O@main H@corner L+@map L-@map",
        "L+mcamm R+mm R-m- L-c- O-- HIFaceDiplo- L+IFaceDiplo- L-IFaceDiplo- 0/0/1",
    ),
    (
        "mid_wheel",
        true,
        "M+@main W-@main M-@main",
        "M+c- W-map3- M-cmap3- 0/0/0",
    ),
    ("wheel", true, "W+@main W-@main", "W+map1- W-map2- 0/0/0"),
    (
        "wheel_drag",
        true,
        "R+@main D@main2 W-@main2 W-@main2 W+@main2 R-@main3",
        "R+cc W--c W--c W+-c R-c- 0/27/0 w55 0,0",
    ),
    (
        "wheel_drag_top",
        true,
        "R+@main D@main2 W-@main2 W-@main2 W-@main2 W-@main2 W-@main2 W-@main2 W-@main2 W-@main2 W-@main2 W-@main2 W-@main2 W-@main2 R-@main3",
        "R+cc W--c W--c W--c W--c W--c W--c W--c W--c W--c W--c W--c W--c R-c- 0/27/0 w100 0,0",
    ),
    (
        "wheel_drag_foot",
        true,
        "R+@main D@main2 W+@main2 W+@main2 W+@main2 W+@main2 W+@main2 W+@main2 W+@main2 W+@main2 W+@main2 W+@main2 W+@main2 W+@main2 R-@main3",
        "R+cc W+-c W+-c W+-c W+-c W+-c W+-c W+-c W+-c W+-c W+-c W+-c W+-c R-c- 0/27/0 w0 0,0",
    ),
    (
        "wheel_still",
        true,
        "R+@main W-@main R-@main",
        "R+cc W--c R-c- 0/27/0",
    ),
    (
        "wheel_still_target",
        true,
        "K@main R+@main W-@main R-@main",
        "R+cc W-map2c R-c- 0/27/0",
    ),
    (
        "wheel_empty",
        false,
        "R+@main D@main2 W-@main2 R-@main3",
        "R+cc W-map2c R-c- 0/0/0 w-1 0,0",
    ),
    (
        "wheel_left",
        true,
        "L+@main W-@main L-@main",
        "L+cc W-map2c L-cclick- 0/0/0",
    ),
    (
        "wheel_both",
        true,
        "K@main R+@main L+@main W-@main R-@main",
        "R+cc L+cc W-map2c R-c- 0/0/0",
    ),
    (
        "wheel_drag_over_map",
        true,
        "R+@main D@main2 W-@map R-@main3",
        "R+cc W--c R-c- 0/27/0 w55 0,0",
    ),
    ("wheel_over_map", true, "W-@map", "W--- 0/0/0"),
    (
        "wheel_decided",
        true,
        "R+@main D@main2 G@main2 W-@main2 R-@main3",
        "R+cc W-map2c R-c- 0/0/0 w50 0,0",
    ),
    (
        "key_21",
        true,
        "R+@main D@main2 V21@main2 R-@main3",
        "R+cc V21c=1c R-c- 0/27/0 w50 0,-96",
    ),
    (
        "key_22",
        true,
        "R+@main D@main2 V22@main2 R-@main3",
        "R+cc V22c=1c R-c- 0/27/0 w50 96,0",
    ),
    (
        "key_23",
        true,
        "R+@main D@main2 V23@main2 R-@main3",
        "R+cc V23c=1c R-c- 0/27/0 w50 0,96",
    ),
    (
        "key_24",
        true,
        "R+@main D@main2 V24@main2 R-@main3",
        "R+cc V24c=1c R-c- 0/27/0 w50 -96,0",
    ),
    (
        "key_25",
        true,
        "R+@main D@main2 V25@main2 R-@main3",
        "R+cc V25c=1c R-c- 0/27/0 w50 -69,69",
    ),
    (
        "key_26",
        true,
        "R+@main D@main2 V26@main2 R-@main3",
        "R+cc V26c=1c R-c- 0/27/0 w50 -69,-68",
    ),
    (
        "key_27",
        true,
        "R+@main D@main2 V27@main2 R-@main3",
        "R+cc V27c=1c R-c- 0/27/0 w50 96,0",
    ),
    (
        "key_28",
        true,
        "R+@main D@main2 V28@main2 R-@main3",
        "R+cc V28c=1c R-c- 0/27/0 w50 68,69",
    ),
    (
        "key_61",
        true,
        "R+@main D@main2 V61@main2 R-@main3",
        "R+cc V61c=1c R-c- 0/0/0 w50 0,0",
    ),
    (
        "key_62",
        true,
        "R+@main D@main2 V62@main2 R-@main3",
        "R+cc V62c=1c R-c- 0/0/0 w50 0,0",
    ),
    (
        "key_63",
        true,
        "R+@main D@main2 V63@main2 R-@main3",
        "R+cc V63c=1c R-c- 0/0/0 w50 0,0",
    ),
    (
        "key_64",
        true,
        "R+@main D@main2 V64@main2 R-@main3",
        "R+cc V64c=1c R-c- 0/0/0 w50 0,0",
    ),
    (
        "key_65",
        true,
        "R+@main D@main2 V65@main2 R-@main3",
        "R+cc V65c=1c R-c- 0/0/0 w50 0,0",
    ),
    (
        "key_66",
        true,
        "R+@main D@main2 V66@main2 R-@main3",
        "R+cc V66c=1c R-c- 0/0/0 w50 0,0",
    ),
    (
        "key_67",
        true,
        "R+@main D@main2 V67@main2 R-@main3",
        "R+cc V67c=1c R-c- 0/0/0 w50 0,0",
    ),
    (
        "key_68",
        true,
        "R+@main D@main2 V68@main2 R-@main3",
        "R+cc V68c=1c R-c- 0/0/0 w50 0,0",
    ),
    (
        "key_69",
        true,
        "R+@main D@main2 V69@main2 R-@main3",
        "R+cc V69c=1c R-c- 0/0/0 w50 0,0",
    ),
    (
        "sel_right_click",
        true,
        "R+@sel R-@sel",
        "R+IFaceSelected- R-IFaceSelected- 0/0/0",
    ),
    (
        "sel_right_to_main",
        true,
        "R+@sel D@main R-@main",
        "R+IFaceSelected- R-c- 0/0/0",
    ),
    (
        "sel_right_left_main",
        true,
        "R+@sel D@main L+@main L-@main R-@main",
        "R+IFaceSelected- L+IFaceSelected- L-c- R-c- 0/0/0",
    ),
    (
        "sel_left_click",
        true,
        "L+@sel L-@sel",
        "L+IFaceSelected- L-IFaceSelected- 0/0/0",
    ),
    (
        "sel_left_to_main",
        true,
        "L+@sel D@main L-@main",
        "L+IFaceSelected- L-c- 0/0/0",
    ),
    (
        "sel_left_right_main",
        true,
        "L+@sel R+@main R-@main L-@sel",
        "L+IFaceSelected- R+IFaceSelected- R-c- L-IFaceSelected- 0/0/0",
    ),
    (
        "sel_mid_click",
        true,
        "M+@sel M-@sel",
        "M+IFaceSelected- M-IFaceSelected- 0/0/0",
    ),
    (
        "sel_mid_left_main",
        true,
        "M+@sel L+@main L-@main M-@sel",
        "M+IFaceSelected- L+IFaceSelected- L-c- M-IFaceSelected- 0/0/0",
    ),
    (
        "sel_extra_click",
        true,
        "X+@sel X-@sel",
        "X+IFaceSelected- X-IFaceSelected- 0/0/0",
    ),
    ("sel_wheel", true, "W-@sel", "W--- 0/0/0"),
    (
        "main_left_to_sel",
        true,
        "L+@main L-@sel",
        "L+cc L-cclick- 0/0/0",
    ),
    (
        "drag_to_sel",
        true,
        "R+@main D@main2 R-@sel",
        "R+cc R-c- 0/27/0",
    ),
    (
        "drag_click_sel",
        true,
        "R+@main D@main2 L+@sel L-@sel R-@main3",
        "R+cc L+cc L-c- R-c- 0/27/0",
    ),
    (
        "drag_cycle_to_sel",
        true,
        "R+@main D@main2 L+@main2 L-@main2 R-@sel L+@main L-@main",
        "R+cc L+cc L-c- R-IFaceSelected- L+cc L-c- 2/0/0",
    ),
    (
        "gar_right_click",
        true,
        "R+@gar R-@gar",
        "R+IFaceGarrison- R-IFaceGarrison- 0/0/0",
    ),
    (
        "gar_right_to_main",
        true,
        "R+@gar D@main R-@main",
        "R+IFaceGarrison- R-c- 0/0/0",
    ),
    (
        "gar_right_left_main",
        true,
        "R+@gar D@main L+@main L-@main R-@main",
        "R+IFaceGarrison- L+IFaceGarrison- L-c- R-c- 0/0/0",
    ),
    (
        "gar_left_click",
        true,
        "L+@gar L-@gar",
        "L+IFaceGarrison- L-IFaceGarrison- 0/0/0",
    ),
    (
        "gar_left_to_main",
        true,
        "L+@gar D@main L-@main",
        "L+IFaceGarrison- L-c- 0/0/0",
    ),
    (
        "gar_left_right_main",
        true,
        "L+@gar R+@main R-@main L-@gar",
        "L+IFaceGarrison- R+IFaceGarrison- R-c- L-IFaceGarrison- 0/0/0",
    ),
    (
        "gar_mid_click",
        true,
        "M+@gar M-@gar",
        "M+IFaceGarrison- M-IFaceGarrison- 0/0/0",
    ),
    (
        "gar_mid_left_main",
        true,
        "M+@gar L+@main L-@main M-@gar",
        "M+IFaceGarrison- L+IFaceGarrison- L-c- M-IFaceGarrison- 0/0/0",
    ),
    (
        "gar_extra_click",
        true,
        "X+@gar X-@gar",
        "X+IFaceGarrison- X-IFaceGarrison- 0/0/0",
    ),
    ("gar_wheel", true, "W-@gar", "W--- 0/0/0"),
    (
        "main_left_to_gar",
        true,
        "L+@main L-@gar",
        "L+cc L-cclick- 0/0/0",
    ),
    (
        "drag_to_gar",
        true,
        "R+@main D@main2 R-@gar",
        "R+cc R-c- 0/27/0",
    ),
    (
        "drag_click_gar",
        true,
        "R+@main D@main2 L+@gar L-@gar R-@main3",
        "R+cc L+cc L-c- R-c- 0/27/0",
    ),
    (
        "drag_cycle_to_gar",
        true,
        "R+@main D@main2 L+@main2 L-@main2 R-@gar L+@main L-@main",
        "R+cc L+cc L-c- R-IFaceGarrison- L+cc L-c- 2/0/0",
    ),
    (
        "opt_right_click",
        true,
        "R+@opt R-@opt",
        "R+IFaceOptions- R-IFaceOptions- 0/0/0",
    ),
    (
        "opt_right_to_main",
        true,
        "R+@opt D@main R-@main",
        "R+IFaceOptions- R-c- 0/0/0",
    ),
    (
        "opt_right_left_main",
        true,
        "R+@opt D@main L+@main L-@main R-@main",
        "R+IFaceOptions- L+IFaceOptions- L-c- R-c- 0/0/0",
    ),
    (
        "opt_left_click",
        true,
        "L+@opt L-@opt",
        "L+IFaceOptions- L-IFaceOptions- 0/0/0",
    ),
    (
        "opt_left_to_main",
        true,
        "L+@opt D@main L-@main",
        "L+IFaceOptions- L-c- 0/0/0",
    ),
    (
        "opt_left_right_main",
        true,
        "L+@opt R+@main R-@main L-@opt",
        "L+IFaceOptions- R+IFaceOptions- R-c- L-IFaceOptions- 0/0/0",
    ),
    (
        "opt_mid_click",
        true,
        "M+@opt M-@opt",
        "M+IFaceOptions- M-IFaceOptions- 0/0/0",
    ),
    (
        "opt_mid_left_main",
        true,
        "M+@opt L+@main L-@main M-@opt",
        "M+IFaceOptions- L+IFaceOptions- L-c- M-IFaceOptions- 0/0/0",
    ),
    (
        "opt_extra_click",
        true,
        "X+@opt X-@opt",
        "X+IFaceOptions- X-IFaceOptions- 0/0/0",
    ),
    ("opt_wheel", true, "W-@opt", "W--- 0/0/0"),
    (
        "main_left_to_opt",
        true,
        "L+@main L-@opt",
        "L+cc L-cclick- 0/0/0",
    ),
    (
        "drag_to_opt",
        true,
        "R+@main D@main2 R-@opt",
        "R+cc R-c- 0/27/0",
    ),
    (
        "drag_click_opt",
        true,
        "R+@main D@main2 L+@opt L-@opt R-@main3",
        "R+cc L+cc L-c- R-c- 0/27/0",
    ),
    (
        "drag_cycle_to_opt",
        true,
        "R+@main D@main2 L+@main2 L-@main2 R-@opt L+@main L-@main",
        "R+cc L+cc L-c- R-IFaceOptions- L+cc L-c- 2/0/0",
    ),
    (
        "res_right_click",
        true,
        "R+@res R-@res",
        "R+IFaceResources- R-IFaceResources- 0/0/0",
    ),
    (
        "res_right_to_main",
        true,
        "R+@res D@main R-@main",
        "R+IFaceResources- R-c- 0/0/0",
    ),
    (
        "res_right_left_main",
        true,
        "R+@res D@main L+@main L-@main R-@main",
        "R+IFaceResources- L+IFaceResources- L-c- R-c- 0/0/0",
    ),
    (
        "res_left_click",
        true,
        "L+@res L-@res",
        "L+IFaceResources- L-IFaceResources- 0/0/0",
    ),
    (
        "res_left_to_main",
        true,
        "L+@res D@main L-@main",
        "L+IFaceResources- L-c- 0/0/0",
    ),
    (
        "res_left_right_main",
        true,
        "L+@res R+@main R-@main L-@res",
        "L+IFaceResources- R+IFaceResources- R-c- L-IFaceResources- 0/0/0",
    ),
    (
        "res_mid_click",
        true,
        "M+@res M-@res",
        "M+IFaceResources- M-IFaceResources- 0/0/0",
    ),
    (
        "res_mid_left_main",
        true,
        "M+@res L+@main L-@main M-@res",
        "M+IFaceResources- L+IFaceResources- L-c- M-IFaceResources- 0/0/0",
    ),
    (
        "res_extra_click",
        true,
        "X+@res X-@res",
        "X+IFaceResources- X-IFaceResources- 0/0/0",
    ),
    ("res_wheel", true, "W-@res", "W--- 0/0/0"),
    (
        "main_left_to_res",
        true,
        "L+@main L-@res",
        "L+cc L-cclick- 0/0/0",
    ),
    (
        "drag_to_res",
        true,
        "R+@main D@main2 R-@res",
        "R+cc R-c- 0/27/0",
    ),
    (
        "drag_click_res",
        true,
        "R+@main D@main2 L+@res L-@res R-@main3",
        "R+cc L+cc L-c- R-c- 0/27/0",
    ),
    (
        "drag_cycle_to_res",
        true,
        "R+@main D@main2 L+@main2 L-@main2 R-@res L+@main L-@main",
        "R+cc L+cc L-c- R-IFaceResources- L+cc L-c- 2/0/0",
    ),
    (
        "frame_right_click",
        true,
        "R+@frame R-@frame",
        "R+IFaceMiniMap- R-IFaceMiniMap- 0/0/0",
    ),
    (
        "frame_right_to_main",
        true,
        "R+@frame D@main R-@main",
        "R+IFaceMiniMap- R-c- 0/0/0",
    ),
    (
        "frame_right_left_main",
        true,
        "R+@frame D@main L+@main L-@main R-@main",
        "R+IFaceMiniMap- L+IFaceMiniMap- L-c- R-c- 0/0/0",
    ),
    (
        "frame_left_click",
        true,
        "L+@frame L-@frame",
        "L+IFaceMiniMap- L-IFaceMiniMap- 0/0/0",
    ),
    (
        "frame_left_to_main",
        true,
        "L+@frame D@main L-@main",
        "L+IFaceMiniMap- L-c- 0/0/0",
    ),
    (
        "frame_left_right_main",
        true,
        "L+@frame R+@main R-@main L-@frame",
        "L+IFaceMiniMap- R+IFaceMiniMap- R-c- L-IFaceMiniMap- 0/0/0",
    ),
    (
        "frame_mid_click",
        true,
        "M+@frame M-@frame",
        "M+IFaceMiniMap- M-IFaceMiniMap- 0/0/0",
    ),
    (
        "frame_mid_left_main",
        true,
        "M+@frame L+@main L-@main M-@frame",
        "M+IFaceMiniMap- L+IFaceMiniMap- L-c- M-IFaceMiniMap- 0/0/0",
    ),
    (
        "frame_extra_click",
        true,
        "X+@frame X-@frame",
        "X+IFaceMiniMap- X-IFaceMiniMap- 0/0/0",
    ),
    ("frame_wheel", true, "W-@frame", "W--- 0/0/0"),
    (
        "main_left_to_frame",
        true,
        "L+@main L-@frame",
        "L+cc L-cclick- 0/0/0",
    ),
    (
        "drag_to_frame",
        true,
        "R+@main D@main2 R-@frame",
        "R+cc R-c- 0/27/0",
    ),
    (
        "drag_click_frame",
        true,
        "R+@main D@main2 L+@frame L-@frame R-@main3",
        "R+cc L+cc L-c- R-c- 0/27/0",
    ),
    (
        "drag_cycle_to_frame",
        true,
        "R+@main D@main2 L+@main2 L-@main2 R-@frame L+@main L-@main",
        "R+cc L+cc L-c- R-IFaceMiniMap- L+cc L-c- 2/0/0",
    ),
    (
        "chat_main",
        true,
        "N@main R+@main R-@main L+@main L-@main W-@main",
        "N-- R+ChatBox- R-ChatBox- L+ChatBox- L-ChatBox- W--- 0/0/0",
    ),
    (
        "chat_map",
        true,
        "N@main L+@map L-@map R+@map R-@map W-@map",
        "N-- L+ChatBox- L-ChatBox- R+ChatBox- R-ChatBox- W--- 0/0/0",
    ),
    (
        "chat_panel",
        true,
        "N@main L+@opt L-@opt R+@sel R-@sel",
        "N-- L+ChatBox- L-ChatBox- R+ChatBox- R-ChatBox- 0/0/0",
    ),
    (
        "chat_mid",
        true,
        "N@main M+@main M-@main X+@main X-@main",
        "N-- M+ChatBox- M-ChatBox- X+ChatBox- X-ChatBox- 0/0/0",
    ),
    (
        "chat_under_drag",
        true,
        "R+@main D@main2 N@main2 R-@main n@main L+@main L-@main R+@main R-@main",
        "R+cc N-- R-ChatBox- L+cc L-c- R+cc R-c- 0/27/0",
    ),
    (
        "chat_under_left",
        true,
        "L+@main N@main L-@main n@main L+@main L-@main",
        "L+cc N-- L-ChatBox- L+cc L-cclick- 0/0/0",
    ),
    (
        "chat_under_left_moved",
        true,
        "L+@main N@main L-@main n@main L+@main2 S@main2",
        "L+cc N-- L-ChatBox- L+cc 1/0/0 s0,0",
    ),
    (
        "chat_under_map_left",
        true,
        "L+@map N@map L-@map n@map H@map",
        "L+mcamm N-- L-ChatBox- Hm- 0/0/1",
    ),
    (
        "map_left_wheel",
        true,
        "L+@map W-@main W+@map",
        "L+mcamm W--m W+-m 0/0/1",
    ),
    (
        "drag_cycle_map_left",
        true,
        "R+@main D@main2 L+@main2 L-@main2 L+@map L-@map R-@main3",
        "R+cc L+cc L-c- L+mcamm L-m- R-c- 0/27/0",
    ),
    (
        "btn_click",
        true,
        "L+@btn L-@btn",
        "L+IFaceButtonIFaceButton L-IFaceButtonpress- 0/0/0",
    ),
    (
        "btn_to_main",
        true,
        "L+@btn m@main L-@main",
        "L+IFaceButtonIFaceButton m-IFaceButton L-IFaceButton- 0/0/0",
    ),
    (
        "btn_to_main_no_move",
        true,
        "L+@btn L-@main",
        "L+IFaceButtonIFaceButton L-IFaceButton- 0/0/0",
    ),
    (
        "btn_to_panel",
        true,
        "L+@btn m@opt L-@opt",
        "L+IFaceButtonIFaceButton m-IFaceButton L-IFaceButton- 0/0/0",
    ),
    (
        "btn_leave_return",
        true,
        "L+@btn m@main m@btn L-@btn",
        "L+IFaceButtonIFaceButton m-IFaceButton m-IFaceButton L-IFaceButtonpress- 0/0/0",
    ),
    (
        "btn_right_click",
        true,
        "R+@btn R-@btn",
        "R+IFaceButtonIFaceButton R-IFaceButtonrpress- 0/0/0",
    ),
    (
        "btn_right_to_main",
        true,
        "R+@btn m@main R-@main",
        "R+IFaceButtonIFaceButton m-IFaceButton R-IFaceButton- 0/0/0",
    ),
    (
        "btn_left_right_main",
        true,
        "L+@btn R+@main R-@main L-@btn",
        "L+IFaceButtonIFaceButton R+IFaceButtonIFaceButton R-IFaceButton- L-IFaceButton- 0/0/0",
    ),
    (
        "btn_mid_click",
        true,
        "M+@btn M-@btn",
        "M+IFaceButton- M-IFaceButton- 0/0/0",
    ),
    (
        "btn_extra_click",
        true,
        "X+@btn X-@btn",
        "X+IFaceButton- X-IFaceButton- 0/0/0",
    ),
    ("btn_wheel", true, "W-@btn", "W--- 0/0/0"),
    (
        "btn_chat",
        true,
        "L+@btn N@btn L-@btn n@btn L+@main L-@main",
        "L+IFaceButtonIFaceButton N-- L-ChatBox- L+cc L-cclick- 0/0/0",
    ),
    (
        "panel_left_to_btn",
        true,
        "L+@opt L-@btn",
        "L+IFaceOptions- L-IFaceButton- 0/0/0",
    ),
    (
        "main_left_to_btn",
        true,
        "L+@main L-@btn",
        "L+cc L-cclick- 0/0/0",
    ),
    (
        "drag_to_btn",
        true,
        "R+@main D@main2 R-@btn",
        "R+cc R-c- 0/27/0",
    ),
    (
        "drag_click_btn",
        true,
        "R+@main D@main2 L+@btn L-@btn R-@main3",
        "R+cc L+cc L-c- R-c- 0/27/0",
    ),
    (
        "greyed_click",
        true,
        "L+@greyed L-@greyed",
        "L+IFaceButton- L-IFaceButton- 0/0/0",
    ),
    (
        "greyed_right_click",
        true,
        "R+@greyed R-@greyed",
        "R+IFaceButton- R-IFaceButton- 0/0/0",
    ),
    (
        "greyed_to_main",
        true,
        "L+@greyed L-@main",
        "L+IFaceButton- L-c- 0/0/0",
    ),
    (
        "greyed_right_to_main",
        true,
        "R+@greyed R-@main",
        "R+IFaceButton- R-c- 0/0/0",
    ),
    (
        "greyed_left_right_main",
        true,
        "L+@greyed R+@main R-@main L-@greyed",
        "L+IFaceButton- R+cc R-c- L-IFaceButton- 0/27/0",
    ),
    (
        "help_right_click",
        true,
        "R+@help R-@help",
        "R+IFaceButtonIFaceButton R-IFaceButtonrpress- 0/0/0",
    ),
    (
        "drag_cycle_to_help",
        true,
        "R+@main D@main2 L+@main2 L-@main2 R-@help L+@main L-@main",
        "R+cc L+cc L-c- R-IFaceButton- L+cc L-c- 2/0/0",
    ),
    (
        "menu_right_click",
        true,
        "R+@menu R-@menu",
        "R+IFaceButtonIFaceButton R-IFaceButtonrpress- 0/0/0",
    ),
    (
        "drag_cycle_to_menu",
        true,
        "R+@main D@main2 L+@main2 L-@main2 R-@menu L+@main L-@main",
        "R+cc L+cc L-c- R-IFaceButton- L+cc L-c- 2/0/0",
    ),
    (
        "display_right_click",
        true,
        "R+@display R-@display",
        "R+IFaceButtonIFaceButton R-IFaceButtonrpress- 0/0/0",
    ),
    (
        "drag_cycle_to_display",
        true,
        "R+@main D@main2 L+@main2 L-@main2 R-@display L+@main L-@main",
        "R+cc L+cc L-c- R-IFaceButton- L+cc L-c- 2/0/0",
    ),
    (
        "minilib_right_click",
        true,
        "R+@minilib R-@minilib",
        "R+IFaceButtonIFaceButton R-IFaceButtonrpress- 0/0/0",
    ),
    (
        "drag_cycle_to_minilib",
        true,
        "R+@main D@main2 L+@main2 L-@main2 R-@minilib L+@main L-@main",
        "R+cc L+cc L-c- R-IFaceButton- L+cc L-c- 2/0/0",
    ),
    (
        "strip_right_click",
        true,
        "R+@strip R-@strip",
        "R+IFaceButtonIFaceButton R-IFaceButtonrpress- 0/0/0",
    ),
    (
        "drag_cycle_to_strip",
        true,
        "R+@main D@main2 L+@main2 L-@main2 R-@strip L+@main L-@main",
        "R+cc L+cc L-c- R-IFaceButton- L+cc L-c- 2/0/0",
    ),
    (
        "mapbtn_right_click",
        true,
        "R+@mapbtn R-@mapbtn",
        "R+IFaceButtonIFaceButton R-IFaceButtonrpress- 0/0/0",
    ),
    (
        "drag_cycle_to_mapbtn",
        true,
        "R+@main D@main2 L+@main2 L-@main2 R-@mapbtn L+@main L-@main",
        "R+cc L+cc L-c- R-IFaceButton- L+cc L-c- 2/0/0",
    ),
    (
        "object_right_click",
        true,
        "R+@object R-@object",
        "R+IFaceButtonIFaceButton R-IFaceButtonrpress- 0/0/0",
    ),
    (
        "drag_cycle_to_object",
        true,
        "R+@main D@main2 L+@main2 L-@main2 R-@object L+@main L-@main",
        "R+cc L+cc L-c- R-IFaceButton- L+cc L-c- 2/0/0",
    ),
];

/// The instrument's pixels, by name, as ours lays them.
type Pixels = [(&'static str, (i32, i32)); 20];

fn code(w: Option<MouseWindow>) -> &'static str {
    match w {
        None => "-",
        Some(MouseWindow::Console) => "c",
        Some(MouseWindow::Minimap) => "m",
        Some(MouseWindow::Button(_)) => "IFaceButton",
        Some(MouseWindow::Score(_)) => "StatWin",
        Some(MouseWindow::Bar(w)) => match w {
            frame::BarWindow::Options => "IFaceOptions",
            frame::BarWindow::MiniMap => "IFaceMiniMap",
            frame::BarWindow::Selected => "IFaceSelected",
            frame::BarWindow::Garrison => "IFaceGarrison",
            frame::BarWindow::Right => "IFaceWindow",
            frame::BarWindow::Resources => "IFaceResources",
        },
        Some(MouseWindow::Modal(m)) => match m {
            Modal::End => "EndGameWin",
            Modal::Menu => "MainMenu",
            Modal::Quit => "Popup",
            Modal::Chat => "ChatBox",
            Modal::Diplomacy => "IFaceDiplo",
            Modal::Options => "OptionsWin",
            Modal::Tips => "IFaceTipWin",
        },
    }
}

/// The harness game with a minimap laid, as `map_right`'s; one of slot 0's
/// units, and the pixels.
fn game() -> Option<(Driver, sim::observe::ObjId, Pixels)> {
    let mut d = Driver::game()?;
    // The chains share one frame, and a recording's turn holds one 512-byte
    // package; the instrument empties the package before each.
    d.app.recording = None;
    let t = d.app.world.runner.terrain();
    let extent = (
        t.width * input::TILES_PER_CELL * input::TILE,
        t.height * input::TILES_PER_CELL * input::TILE,
    );
    d.app.world.minimap = Some(minimap::Background {
        rgba: Vec::new(),
        extent,
    });
    // The keys move the anchor up to 96 units and a point off the map
    // moves nothing, so the press is well inside it, as the instrument's
    // poked anchor is; and off the diplomacy panel's lines, whose close
    // line shuts it.
    let main = bare_ground_where(&mut d, |d, p| {
        d.app.diplomacy.open();
        let (lines, size) = (d.app.diplomacy_lines(), d.app.size().expect("a size"));
        d.app.diplomacy.close();
        if overlay::line_at(&lines, DIPLOMACY_SCALE, diplomacy::origin(size), p).is_some() {
            return false;
        }
        ground(d, p).is_some_and(|g| {
            let room = 400..extent.0 - 400;
            room.contains(&g.x) && (400..extent.1 - 400).contains(&g.y)
        })
    });
    let size = d.app.size().expect("the driver has a size");
    assert_eq!(size, minimap::QUAD_FRAME, "the packet's own frame");
    let (mx, my) = minimap::to_screen(size, extent, extent.0 / 2, extent.1 / 2);
    let (left, top) = minimap::origin(size);
    let at = [
        ("main", main),
        ("main2", (main.0 + 60, main.1 + 40)),
        ("main3", (main.0 + 100, main.1 + 50)),
        ("map", (mx.floor() as i32, my.floor() as i32)),
        ("corner", (left + 4, top + 4)),
        ("frame", (left - 8, top - 24)),
        // The instrument's `PANELS`, on the same 1920 x 1080.
        ("sel", (840, 1000)),
        ("gar", (1240, 1000)),
        // An unlaid slot of the options' grid, as the instrument's (120,
        // 1000) is on its own unit's panel; this unit's lays a cell there.
        ("opt", (200, 1000)),
        ("res", (60, 60)),
        // Its `BUTTON`, and one of ours' own greyed cells for its `GREYED`.
        ("btn", (32, 936)),
        ("greyed", (96, 1017)),
        // Its `LAID` (item 5538).
        ("help", (1883, 12)),
        ("menu", (1905, 12)),
        ("display", (1910, 960)),
        ("minilib", (960, 30)),
        ("strip", (8, 50)),
        ("mapbtn", (350, 1045)),
        ("object", (718, 955)),
        // Reader D's pixel of the hidden options' panel, on run1575's.
        ("nobody", (120, 1000)),
    ];
    for (name, p) in at {
        assert_eq!(
            d.app.minimap_point(p.0, p.1).is_some(),
            name == "map",
            "{name} {p:?} on the wrong window"
        );
    }
    // The search for bare ground clicked buildings on its way.
    d.app.input.building = false;
    let unit = own_unit(&d);
    // The two buttons stand where the chains press them, clear and greyed.
    d.app.input.selection = vec![unit];
    let cells = frame::laid_cells(&d.app.world, &d.app.input, size);
    for (name, disable) in [("btn", 0), ("greyed", 1)] {
        let p = at.iter().find(|a| a.0 == name).expect("a named pixel").1;
        let c = cells.iter().find(|c| c.rect.contains(p.0, p.1));
        assert_eq!(c.map(|c| c.slot.disable), Some(disable), "{name} at {p:?}");
    }
    let opt = at.iter().find(|a| a.0 == "opt").expect("a named pixel").1;
    assert!(
        !cells.iter().any(|c| c.rect.contains(opt.0, opt.1)),
        "a cell is laid at {opt:?}"
    );
    d.app.input.selection.clear();
    Some((d, unit, at))
}

/// The ground under a pixel, under the view a press is minted with.
fn ground(d: &mut Driver, (x, y): (i32, i32)) -> Option<sim::Pos> {
    d.app.under_view(|_, view| input::ground_at(view, x, y))
}

/// The bit the instrument pokes at `G`, `semaphore[0] & 0x40`.
fn decide(d: &mut Driver, on: bool) {
    let sim = d.app.world.runner.sim_mut_for_a_test();
    sim.leaders.victory_checked = on;
}

/// The key of virtual key `vk` as the window delivers it.
fn delivered(vk: i32, down: bool) -> Delivered {
    let (key, pad) = match vk {
        0x61..=0x69 => {
            let digit = (vk - 0x60) as u8;
            (ch(&digit.to_string()), Some(digit))
        }
        _ => (
            named(match vk {
                0x21 => NamedKey::PageUp,
                0x22 => NamedKey::PageDown,
                0x23 => NamedKey::End,
                0x24 => NamedKey::Home,
                0x25 => NamedKey::ArrowLeft,
                0x26 => NamedKey::ArrowUp,
                0x27 => NamedKey::ArrowRight,
                0x28 => NamedKey::ArrowDown,
                other => panic!("no key {other:#x}"),
            }),
            None,
        ),
    };
    Delivered::Key {
        bare: pad.map(|d| char::from(b'0' + d)),
        key,
        pad,
        down,
    }
}

/// One chain through the window, as the pin spells it.
fn run(
    d: &mut Driver,
    unit: sim::observe::ObjId,
    at: &Pixels,
    (counted, events, pin): (bool, &str, &str),
) -> String {
    let (camera, before) = (d.app.camera, d.app.input.selection.clone());
    decide(d, false);
    let a = &mut d.app;
    a.diplomacy.close();
    a.input.line = None;
    a.mouse_capture = None;
    a.internal_capture = None;
    a.map_down = None;
    a.minimap_held = false;
    a.dragging = 0;
    a.left_down = None;
    a.right_down = None;
    a.feel.middle_drag = None;
    a.input.right_spent();
    a.input.drag_form = None;
    a.input.building = false;
    // A cell's click arms a pick or turns a page: none is the next chain's.
    a.input.placing = None;
    a.input.casting = None;
    a.input.garrisoning = false;
    a.input.picking = None;
    a.input.page = None;
    a.pointer_poke = None;
    // A fresh packet's last group, as the instrument pokes `+0x49`: the
    // order's group goes out in full.
    a.input.sent = input::Sent::default();
    let selection = if counted { vec![unit] } else { Vec::new() };
    a.input.selection = selection.clone();
    let minted = a.minted.len();
    let mut trail = Vec::new();
    let mut anchor = None;
    for event in events.split(' ') {
        let (ev, w) = event.split_once('@').expect("an event at a pixel");
        let p = at.iter().find(|a| a.0 == w).expect("a named pixel").1;
        match ev {
            "K" => {
                d.app.pointer_poke = Some(cursor::ATTACK);
                continue;
            }
            "D" => {
                let from = d.app.cursor;
                for k in 1..=4 {
                    d.move_to(
                        from.0 + (p.0 - from.0) * k / 4,
                        from.1 + (p.1 - from.1) * k / 4,
                    );
                }
                anchor = d.app.input.drag_at;
                continue;
            }
            "G" => {
                decide(d, true);
                continue;
            }
            // The chat box shut; the instrument pokes `modal`.
            "n" => {
                d.key(named(NamedKey::Escape));
                assert_eq!(d.app.input.line, None, "Escape left the line open");
                continue;
            }
            "S" => continue,
            // A move run whole: under a button's capture, the button's.
            "m" => {
                d.move_to(p.0, p.1);
                trail.push(format!("m-{}", code(d.app.mouse_capture)));
                continue;
            }
            _ => {}
        }
        d.app.cursor = p;
        let look = (d.app.camera.loc_x, d.app.camera.loc_y);
        let zoom = d.app.camera.parallel_distance;
        let (fed, maps) = (d.app.fed.len(), d.app.map_clicks.len());
        let clicks = d.app.button_clicks.len();
        let mut calls = String::new();
        let receiver = match ev.split_at(1) {
            ("O" | "C", _) => {
                assert_eq!(d.app.diplomacy.open, ev == "C");
                d.key(named(NamedKey::F9));
                assert_eq!(d.app.diplomacy.open, ev == "O");
                None
            }
            ("N", _) => {
                d.key(named(NamedKey::Enter));
                assert!(d.app.input.line.is_some(), "Enter opened no line");
                None
            }
            ("H", _) => {
                let w = d.app.mouse_window(false, p);
                d.app.on_moved(p);
                Some(w)
            }
            ("W", way) => {
                let y = if way == "+" { 1.0 } else { -1.0 };
                d.app
                    .deliver(Delivered::Wheel(MouseScrollDelta::LineDelta(0.0, y)));
                // `map_click`'s 1 and 2 are read off the zoom they make.
                let now = d.app.camera.parallel_distance;
                if now != zoom {
                    calls += if now < zoom { "map1" } else { "map2" };
                }
                None
            }
            ("V", vk) => {
                let vk = i32::from_str_radix(vk, 16).expect("a virtual key");
                // The console took it: the anchor moved, or a digit (the
                // keypad's folded onto it, item 5525) recalled its slot.
                let held = |d: &Driver| (d.app.input.drag_at, d.app.input.selection.clone());
                let was = held(d);
                d.app.deliver(delivered(vk, true));
                d.app.deliver(delivered(vk, false));
                calls += &format!("c={}", i32::from(held(d) != was));
                None
            }
            (b, way) => {
                let button = match b {
                    "L" => MouseButton::Left,
                    "R" => MouseButton::Right,
                    "M" => MouseButton::Middle,
                    "X" => MouseButton::Back,
                    other => panic!("no event {other}"),
                };
                let w = d.app.mouse_window(way == "+", p);
                // The instrument calls the press's handler and no double's.
                d.app.double_click.reset();
                d.app.on_mouse(button, way == "+");
                if (d.app.camera.loc_x, d.app.camera.loc_y) != look {
                    calls += "cam";
                }
                Some(w)
            }
        };
        // The instrument records a button's click and runs none of it.
        let clicked = d.app.button_clicks[clicks..].to_vec();
        for b in &clicked {
            calls += if *b == 1 { "press" } else { "rpress" };
            d.app.input.selection = selection.clone();
        }
        if clicked.is_empty()
            && d.app.fed[fed..].iter().any(|e| {
                matches!(
                    e,
                    Event::Press { .. } | Event::Click { .. } | Event::Drag { .. }
                )
            })
        {
            calls += "click";
            d.app.input.selection = selection.clone();
        }
        for n in d.app.map_clicks[maps..].iter().filter(|n| **n > 2) {
            calls += &format!("map{n}");
        }
        let mut got = receiver.map_or(String::new(), |w| code(Some(w)).to_string()) + &calls;
        if got.is_empty() {
            got += "-";
        }
        trail.push(format!("{ev}{got}{}", code(d.app.mouse_capture)));
    }
    let bytes: usize = d.app.minted[minted..]
        .iter()
        .map(|o| rondata::commands::encode(&o.2).len())
        .sum();
    let mut got = format!(
        "{} {}/{bytes}/{}",
        trail.join(" "),
        d.app.dragging,
        i32::from(d.app.minimap_held)
    );
    if pin.contains(" w") {
        let width = d.app.input.drag_form.map_or(-1, |f| f.1);
        let (dx, dy) = match (anchor, d.app.input.drag_at) {
            (Some(a), Some(b)) => (b.x - a.x, b.y - a.y),
            _ => (0, 0),
        };
        got += &format!(" w{width} {dx},{dy}");
    }
    if pin.contains(" s") {
        let (main, left) = (at[0].1, d.app.left_down.map_or((-1, -1), |l| l.origin));
        got += &format!(" s{},{}", left.0 - main.0, left.1 - main.1);
    }
    decide(d, false);
    d.app.diplomacy.close();
    d.app.input.line = None;
    d.app.camera = camera;
    d.app.input.selection = before;
    got
}

/// **The 183 chains against the original's routing** (§107.2's table,
/// §115.2 to §115.5's, §115.8's and §115.9's): a second button's press goes to the
/// first's window wherever the pointer is (`internal_capture`), a release
/// to the holder of `mouse_capture`, and a release no window holds to the
/// window under it; the camera's follow, the middle and extra buttons, a
/// decided game, the diplomacy screen, the wheel and the seventeen keys,
/// the keypad's nine as the digits they arrive as (item 5525);
/// the bar's windows and buttons, the resources strip and the chat box.
/// **Seen red** before item 5482 on six of the first ten, before item
/// 5505 on 62 of the first 82, and before item 5517 on 83 of the 183;
/// item 5538's fourteen before it.
#[test]
fn the_chains_route_as_the_original_s() {
    let Some((mut d, unit, at)) = game() else {
        return;
    };
    let mut wrong = Vec::new();
    for (name, counted, events, pin) in CHAINS {
        let got = run(&mut d, unit, &at, (counted, events, pin));
        println!("{name}: {got}");
        if got != pin {
            wrong.push(format!("{name}: {got:?} against the pin {pin:?}"));
        }
    }
    assert!(
        wrong.is_empty(),
        "{} of {} chains part:\n{}",
        wrong.len(),
        CHAINS.len(),
        wrong.join("\n")
    );
}

/// **With nobody selected the options' panel is the world's** (item 5538,
/// §118.5): a click there picks, a box begins there and a notch zooms, as
/// run1575's packet has it (the run is the pass reader's, at this pixel).
#[test]
fn nobody_selected_the_hidden_panel_is_the_world_s() {
    let Some((mut d, unit, at)) = game() else {
        return;
    };
    for (events, pin) in [
        ("L+@nobody L-@nobody", "L+cc L-cclick- 0/0/0"),
        ("W-@nobody", "W-map2- 0/0/0"),
    ] {
        assert_eq!(run(&mut d, unit, &at, (false, events, pin)), pin);
        // The same with a unit up: the panel's.
        let shown = run(&mut d, unit, &at, (true, events, pin));
        assert!(
            !shown.contains("click") && !shown.contains("map2"),
            "{shown}"
        );
    }
    let fed = d.app.fed.len();
    let got = run(&mut d, unit, &at, (false, "L+@nobody D@main L-@main", ""));
    println!("{got} {:?}", &d.app.fed[fed..]);
    let boxed = |e: &input::Event| matches!(e, input::Event::Drag { .. });
    assert!(d.app.fed[fed..].iter().any(boxed), "no box");
}

/// **Which panels a selection shows** (item 5538, §118.5), arm by arm of
/// `update_visibility@00809980`.
#[test]
fn the_panels_follow_the_selection() {
    let Some((mut d, unit, _)) = game() else {
        return;
    };
    let shown = |d: &Driver| {
        let p = frame::panels(&d.app.world, &d.app.input);
        (p.options, p.library, p.selected, p.garrison)
    };
    let all = (true, false, true, true);
    let no_garrison = (true, false, true, false);
    let hidden = (false, false, false, false);
    d.app.input.selection.clear();
    assert_eq!(shown(&d), hidden);
    d.app.input.good = Some(0);
    assert_eq!(shown(&d), no_garrison, "a good of the map's");
    d.app.input.good = None;
    d.app.input.selection = vec![unit];
    assert_eq!(shown(&d), all, "one unit");
    let sim = d.app.world.runner.sim();
    let captains: Vec<_> = sim
        .units
        .iter()
        .filter(|u| u.alive() && u.captain)
        .collect();
    let id = |who, o| sim::observe::ObjId { who, o };
    let of = |who: u8| {
        let mine = captains.iter().filter(|u| u.owner == who);
        mine.map(|u| id(who, u.index)).collect::<Vec<_>>()
    };
    let two = of(unit.who)[..2].to_vec();
    let enemy = (0..8u8)
        .filter(|w| *w != unit.who && !sim.is_ally(unit.who, *w))
        .find_map(|w| of(w).first().copied())
        .expect("another's unit");
    let city = sim
        .buildings
        .iter()
        .position(|b| b.alive && b.active && b.owner == unit.who)
        .expect("the first city");
    let theirs = sim
        .buildings
        .iter()
        .find(|b| b.alive && b.active && b.owner == enemy.who)
        .map(|b| id(b.owner, b.index));
    let b = &sim.buildings[city];
    let own = id(b.owner, b.index);
    for (what, sel, want) in [
        ("two units", two, no_garrison),
        ("another's unit", vec![enemy], no_garrison),
        ("the city", vec![own], all),
        ("nothing that stands", vec![id(unit.who, 1999)], hidden),
    ] {
        d.app.input.selection = sel;
        assert_eq!(shown(&d), want, "{what}");
    }
    if let Some(theirs) = theirs {
        d.app.input.selection = vec![theirs];
        assert_eq!(shown(&d), no_garrison, "another's city");
        let at = |b: &sim::cities::building::Building| (b.owner, b.index) == (theirs.who, theirs.o);
        let sim = d.app.world.runner.sim_mut_for_a_test();
        let b = sim.buildings.iter_mut().find(|b| at(b)).expect("it");
        b.infiltrated |= 1 << unit.who;
        assert_eq!(shown(&d), all, "another's city, infiltrated");
    }
    // At no hits it stands; unfinished it holds nobody; razed it is gone.
    d.app.input.selection = vec![own];
    let size = d.app.size().expect("a size");
    let cells = |d: &Driver| frame::laid_cells(&d.app.world, &d.app.input, size).len();
    let laid = cells(&d);
    d.app.world.runner.sim_mut_for_a_test().buildings[city].health = 0;
    assert_eq!((shown(&d), cells(&d)), (all, laid), "at no hits");
    assert!(laid > 0);
    d.app.world.runner.sim_mut_for_a_test().buildings[city].active = false;
    assert_eq!(shown(&d), no_garrison, "unfinished");
    d.app.world.runner.sim_mut_for_a_test().buildings[city].active = true;
    d.app.world.runner.sim_mut_for_a_test().buildings[city].alive = false;
    assert_eq!((shown(&d), cells(&d)), (hidden, 0), "razed");
}

/// **The table is the instrument's**: every pin above stands in
/// `mouse_capture.py` under its chain's name, and that file pins no other.
#[test]
fn the_pins_are_the_instrument_s() {
    let source = include_str!("../../../../tools/recomp/mouse_capture.py");
    let (_, pins) = source.split_once("PINNED = {\n").expect("the pins");
    let (pins, _) = pins.split_once("\n}\n").expect("their end");
    let theirs: Vec<&str> = pins.lines().map(str::trim).collect();
    let ours: Vec<String> = CHAINS
        .iter()
        .map(|(name, _, _, pin)| format!("\"{name}\": \"{pin}\","))
        .collect();
    let (mut a, mut b) = (theirs, ours.iter().map(String::as_str).collect::<Vec<_>>());
    a.sort_unstable();
    b.sort_unstable();
    assert_eq!(a, b);
}

/// The one order minted since `n`: a facing move's point and its width.
#[track_caller]
fn moved(d: &Driver, n: usize) -> (i32, i32, i8) {
    let [order] = &d.app.minted[n..] else {
        panic!("not one order: {:?}", &d.app.minted[n..]);
    };
    order
        .2
        .iter()
        .find_map(|c| match c {
            rondata::commands::Command::MoveTo {
                to_x,
                to_y,
                set_angle: 1,
                width,
                ..
            } => Some((*to_x, *to_y, *width)),
            _ => None,
        })
        .expect("a facing move")
}

/// A right press at `p`, dragged 60 pixels right and 40 down, and held.
fn drag(d: &mut Driver, p: (i32, i32)) {
    d.move_to(p.0, p.1);
    d.press(MouseButton::Right);
    for k in 1..=4 {
        d.move_to(p.0 + 15 * k, p.1 + 10 * k);
    }
}

/// **The order carries what the drag holds** (item 5505, §115.5, §115.6
/// rows 5 and 6, parked 5494a): the chains count the package's bytes, and
/// this reads the fields. The move goes to the ground under the press **at
/// the press**, whatever the camera did after; the wheel's width and the
/// keys' steps are in it; half a notch twice is one; a key that would
/// leave the map moves nothing and is taken; and after a key the drag's
/// screen origin is the anchor's point before it.
#[test]
fn the_wheel_and_the_keys_reach_the_order() {
    let Some((mut d, unit, at)) = game() else {
        return;
    };
    let main = at[0].1;
    d.app.input.selection = vec![unit];
    let press = ground(&mut d, main).expect("ground");
    // The camera moved under the drag.
    let camera = d.app.camera;
    let n = d.app.minted.len();
    drag(&mut d, main);
    d.app.camera.loc_x += 700.0;
    assert_ne!(ground(&mut d, main), Some(press), "the camera stood");
    d.release(MouseButton::Right);
    assert_eq!(moved(&d, n), (press.x, press.y, 50));
    d.app.camera = camera;
    // A notch toward the person, in two halves; then Right and PageUp.
    let n = d.app.minted.len();
    drag(&mut d, main);
    for _ in 0..2 {
        d.app
            .deliver(Delivered::Wheel(MouseScrollDelta::LineDelta(0.0, -0.5)));
    }
    assert_eq!(d.app.camera.parallel_distance, camera.parallel_distance);
    for vk in [0x27, 0x21] {
        d.app.deliver(delivered(vk, true));
        d.app.deliver(delivered(vk, false));
    }
    let one = sim::Pos {
        x: press.x + 96,
        y: press.y,
    };
    let pixel = d
        .app
        .under_view(|_, v| v.pixel(one.x, one.y, v.ground_z(one.x, one.y)));
    assert_eq!(d.app.right_down.expect("held").origin, pixel);
    d.release(MouseButton::Right);
    assert_eq!(moved(&d, n), (press.x + 96, press.y - 96, 55));
    // The same key with shift is the console's own: no step.
    d.app.input.selection = vec![unit];
    let n = d.app.minted.len();
    drag(&mut d, main);
    d.app.input.mods.shift = true;
    d.app.deliver(delivered(0x27, true));
    d.app.input.mods.shift = false;
    d.app.deliver(delivered(0x27, false));
    d.release(MouseButton::Right);
    assert_eq!(moved(&d, n), (press.x, press.y, 50));
    // An anchor 50 units inside the west edge: Home (−96) is taken and
    // moves nothing, and does not select every unit of the type.
    let n = d.app.minted.len();
    drag(&mut d, main);
    let edge = sim::Pos { x: 50, y: press.y };
    d.app.input.drag_at = Some(edge);
    d.app.deliver(delivered(0x24, true));
    assert_eq!(d.app.input.drag_at, Some(edge));
    assert_eq!(d.app.input.selection, [unit], "Home was the keymap's");
    d.release(MouseButton::Right);
    assert_eq!(moved(&d, n), (edge.x, edge.y, 50));
}

/// **The menu's opening drops the camera's follow, and the diplomacy
/// screen's does not** (item 5505, §115.6 rows 4 and 7; the menu's a
/// reading of `MainMenuBase::exec@0059ac80` :24-26). A left press held on
/// the minimap, the window opened by its key, the pointer moved.
#[test]
fn the_menu_drops_the_follow_and_the_diplomacy_screen_keeps_it() {
    let Some((mut d, _, at)) = game() else {
        return;
    };
    let map = at[3].1;
    for (key, follows) in [(NamedKey::F10, false), (NamedKey::F9, true)] {
        d.move_to(map.0, map.1);
        d.press(MouseButton::Left);
        assert!(d.app.minimap_held);
        d.key(named(key));
        let look = d.app.camera.loc_x;
        d.move_to(map.0 + 30, map.1);
        assert_eq!(d.app.minimap_held, follows, "{key:?}");
        assert_eq!(d.app.camera.loc_x != look, follows, "{key:?}");
        assert_eq!(d.app.mouse_capture, None, "{key:?}");
        d.release(MouseButton::Left);
        d.app.input.menu = false;
        d.app.minimap_held = false;
    }
}

/// **The press that shuts the diplomacy screen keeps its release** (item
/// 5505): ours' panel acts on the press, so its release finds no screen;
/// under a 1 the screen left standing it was the console's click. **Seen
/// red** on `diplo_left`, whose first pixel lay on the close line.
#[test]
fn the_press_that_shuts_the_screen_keeps_its_release() {
    let Some((mut d, _, at)) = game() else {
        return;
    };
    let main = at[0].1;
    d.move_to(main.0, main.1);
    d.press(MouseButton::Left);
    d.key(named(NamedKey::F9));
    d.release(MouseButton::Left);
    assert_eq!(d.app.dragging, 1, "the screen took the release");
    let fed = d.app.fed.len();
    press_line(&mut d, diplomacy::Act::Close);
    assert!(!d.app.diplomacy.open, "the close line left the screen open");
    assert_eq!(d.app.fed[fed..], [], "the release was the console's");
    assert_eq!(d.app.dragging, 1);
}

/// **A click on a cell of the bar orders** (item 5514): the press alone
/// orders nothing, and the release on the cell is the one order it lays,
/// here `OPTION_HALT`'s. Landed ahead of the build that takes the cells off
/// the console, whose release feeds them today: a cell that lost its own
/// would take every command button with it.
#[test]
fn a_cell_s_click_orders() {
    let Some((mut d, unit, _)) = game() else {
        return;
    };
    d.app.input.selection = vec![unit];
    let size = d.app.size().expect("a size");
    let cells = frame::laid_cells(&d.app.world, &d.app.input, size);
    let halt = cells
        .iter()
        .find(|c| c.event() == Some(Event::Halt))
        .expect("a unit's panel lays the halt");
    let (x, y) = halt.rect.centre();
    let minted = d.app.minted.len();
    d.move_to(x, y);
    d.press(MouseButton::Left);
    assert_eq!(d.app.minted.len(), minted, "the press alone ordered");
    d.release(MouseButton::Left);
    let orders = &d.app.minted[minted..];
    let [order] = orders else {
        panic!("not one order off the cell: {orders:?}");
    };
    assert!(
        matches!(order.2[..], [.., rondata::commands::Command::Halt]),
        "the cell's order is no halt: {order:?}"
    );
    assert_eq!(d.app.input.selection, [unit], "the cell's click selected");
}

/// **A cell's click needs the last press to be its own** (items 5514 and
/// 5511b, §115.9): pressed and dragged off, or with the window's focus
/// lost while it is held (`SysMessageHandler::OnActivate@00549b30` calls
/// `release_internal_capture`), the halt's cell orders nothing, and boxes
/// nothing. **Seen red** on the focus with `Delivered::Focused` leaving
/// `internal_capture`.
#[test]
fn a_cell_let_go_of_orders_nothing() {
    let Some((mut d, unit, at)) = game() else {
        return;
    };
    let (_, main) = at[0];
    d.app.input.selection = vec![unit];
    let size = d.app.size().expect("a size");
    let (x, y) = frame::laid_cells(&d.app.world, &d.app.input, size)
        .iter()
        .find(|c| c.event() == Some(Event::Halt))
        .expect("a unit's panel lays the halt")
        .rect
        .centre();
    let (minted, fed) = (d.app.minted.len(), d.app.fed.len());
    d.move_to(x, y);
    d.press(MouseButton::Left);
    d.move_to(main.0, main.1);
    d.release(MouseButton::Left);
    assert_eq!(d.app.fed[fed..], [], "dragged off, it reached the game");
    d.move_to(x, y);
    d.press(MouseButton::Left);
    d.app.deliver(Delivered::Focused(false));
    d.app.deliver(Delivered::Focused(true));
    d.release(MouseButton::Left);
    assert_eq!(d.app.fed[fed..], [], "the focus lost, it still clicked");
    d.click(MouseButton::Left, x, y);
    assert_eq!(d.app.minted.len(), minted + 1, "and then it clicks no more");
}

/// **Every window ours opens over a game takes the mouse** (item 5517,
/// §115.8): under the menu, ctrl Q's question and the chat box a right
/// click on the ground orders nothing, a left one selects nothing and a
/// notch does not zoom. The chat box's is the original's, run (the `chat`
/// chains); the other two are readings of the same `set_modal`. **Seen
/// red** on the question with [`Modal::Quit`] off [`App::modal`].
#[test]
fn a_modal_window_takes_the_mouse() {
    let Some((mut d, unit, at)) = game() else {
        return;
    };
    let (_, (x, y)) = at[0];
    for modal in [Modal::Menu, Modal::Quit, Modal::Chat] {
        d.app.input.selection = vec![unit];
        match modal {
            Modal::Menu => d.key(named(NamedKey::F10)),
            Modal::Quit => {
                d.ctrl_q();
            }
            _ => d.key(named(NamedKey::Enter)),
        }
        assert_eq!(d.app.modal(), Some(modal));
        let (fed, camera) = (d.app.fed.len(), d.app.camera);
        d.click(MouseButton::Right, x, y);
        d.click(MouseButton::Left, x, y);
        d.app
            .deliver(Delivered::Wheel(MouseScrollDelta::LineDelta(0.0, 1.0)));
        assert_eq!(d.app.fed[fed..], [], "{modal:?} let one through");
        assert_eq!(d.app.camera, camera, "{modal:?} let a notch through");
        if d.app.modal() == Some(modal) {
            d.key(named(NamedKey::Escape));
        }
        assert_eq!(d.app.modal(), None, "{modal:?} stands");
    }
}

/// **The bar's windows stand where the original's do** (item 5517): its
/// `rect_client`s at 1920 x 1080, off run1164's packet (§115.8's table),
/// the strip's with its six goods, which the harness's opening does not
/// show yet.
#[test]
fn the_bar_s_windows_are_the_original_s() {
    let Some((mut d, unit, _)) = game() else {
        return;
    };
    d.app.input.selection = vec![unit];
    let size = d.app.size().expect("a size");
    let laid = frame::bar_windows(&d.app.world, &d.app.input, size);
    let corners = |w| {
        laid.iter()
            .filter(|(k, _)| *k == w)
            .map(|(_, r)| (r.x, r.y, r.x + r.w, r.y + r.h))
            .reduce(|a, b| (a.0.min(b.0), a.1.min(b.1), a.2.max(b.2), a.3.max(b.3)))
            .expect("laid")
    };
    use frame::BarWindow::*;
    let got = [Options, MiniMap, Selected, Garrison, Right].map(corners);
    let original = [
        (3, 917, 316, 1078),
        (316, 884, 648, 1080),
        (655, 917, 949, 1075),
        (953, 917, 1891, 1078),
        (655, 917, 1906, 1078),
    ];
    assert_eq!(got, original);
    let frame = frame::console_frame(&d.app.world, d.app.input.player).expect("the art");
    let strip = &frame.caps.as_ref().expect("the strip's art").resources;
    let flags = frame::resources::PHOTOGRAPH_FLAGS;
    assert_eq!(strip.adjust(6, 4, flags).main, (0, 0, 147, 146));
    assert_eq!((corners(Resources).0, corners(Resources).2), (0, 147));
}

/// Message-level negative controls on the four paths from DECISIONS 209 §2.
#[test]
fn keypad_message_paths() {
    use super::console::press;
    let Some((mut d, unit, at)) = game() else {
        return;
    };
    let expected = |vk: i32| key_oracle::key("live", vk);
    let mut errors = vec![];
    let pad = |d: &mut Driver, vk: i32| {
        d.app.deliver(delivered(vk, true));
        d.app.deliver(delivered(vk, false));
    };
    d.app.input.selection = vec![unit];
    drag(&mut d, at[0].1);
    let anchor = d.app.input.drag_at.unwrap();
    assert_eq!(expected(0x64).whole, 0x34);
    pad(&mut d, 0x64);
    if d.app.input.drag_at != Some(anchor) {
        errors.push(format!("drag 4: {anchor:?} -> {:?}", d.app.input.drag_at));
    }
    d.release(MouseButton::Right);
    press(&mut d, "enter");
    for key in ["a", "b", "pad4", "pad6"] {
        press(&mut d, key);
    }
    let want = format!(
        "ab{}{}",
        char::from(expected(0x64).whole as u8),
        char::from(expected(0x66).whole as u8)
    );
    if d.app.input.line.as_ref() != Some(&want) {
        errors.push(format!("chat: {:?} for {want}", d.app.input.line));
    }
    d.app.input.line = None;
    d.app.input.selection = vec![unit];
    d.app.input.sent = input::Sent::default();
    let n = d.app.minted.len();
    d.app.deliver(Delivered::Modifiers(
        winit::keyboard::ModifiersState::CONTROL,
    ));
    pad(&mut d, 0x61);
    d.app.deliver(Delivered::Modifiers(
        winit::keyboard::ModifiersState::empty(),
    ));
    let store = expected(0x20061);
    assert!(store.returned && !store.package.is_empty());
    if d.app.minted.len() != n + 1 || d.app.minted[n].2.last() != store.package.last() {
        errors.push(format!(
            "ctrl 1: {:?} for {:?}",
            &d.app.minted[n..],
            store.package
        ));
    }
    let n = d.app.minted.len();
    let decimal = expected(0x6e);
    assert_eq!(decimal.entry, 255);
    assert!(decimal.package.is_empty());
    for down in [true, false] {
        d.app.deliver(Delivered::Key {
            key: ch("."),
            bare: Some('.'),
            pad: Some(PAD_POINT),
            down,
        });
    }
    if d.app.minted.len() != n {
        errors.push(format!("decimal: {:?} for entry 255", &d.app.minted[n..]));
    }
    assert!(errors.is_empty(), "{errors:?}");
}
