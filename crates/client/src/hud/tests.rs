//! The HUD's scores (`docs/HUD.md` §5, item 4197): the clicked file
//! minted from button presses, a button's press kept from the world, and
//! the panel's numbers against the original's dump of the right-pressed
//! script's playback (run1568).

use super::*;
use crate::input::tests::{
    CLICKED_RCX, CLICKED_RCX_BYTES, MINTED_RCX, RIGHT, Scripted, camera, events, lobby, mint_with,
    right_events, view,
};
use rondata::commands::Command;
use rondata::script;
use sim::observe::ObjId;

/// The scripts' window: the size every scripted pixel is pinned at
/// (`crate::pinned_screen`).
const SIZE: (i32, i32) = (1920, 1080);

/// **Where the buttons stand**, pinned as pixels at [`SIZE`]: each key's
/// button's centre. Both are the first of their row, so one pixel.
const BUTTONS_AT: [(char, (i32, i32)); 2] = [('v', (128, 1054)), ('f', (128, 1054))];

fn units_selected() -> Input {
    let mut i = Input::new(0);
    i.selection = vec![ObjId { who: 0, o: 1 }];
    i
}

fn building_selected() -> Input {
    let mut i = Input::new(0);
    i.selection = vec![ObjId { who: 0, o: 2000 }];
    i.building = true;
    i
}

/// **The menu follows the selection**, as the keys' arms do, and a press
/// inside a button is its key: nothing selected, no button; units, the
/// build keys'; a building, the train keys'. The pinned pixels are each
/// key's button at the scripts' size, and no pixel a script presses or
/// right-presses falls inside any button the HUD could show.
#[test]
fn the_menu_follows_the_selection_and_a_button_is_its_key() {
    assert!(menu(&Input::new(0), SIZE).is_empty());
    let keys =
        |i: &Input| -> Vec<(char, i32)> { menu(i, SIZE).iter().map(|b| (b.key, b.ty)).collect() };
    assert_eq!(keys(&units_selected()), BUILD_KEYS.to_vec());
    assert_eq!(keys(&building_selected()), TRAIN_KEYS.to_vec());
    for (key, px) in BUTTONS_AT {
        let input = if TRAIN_KEYS.iter().any(|(k, _)| *k == key) {
            building_selected()
        } else {
            units_selected()
        };
        let b = menu(&input, SIZE)
            .into_iter()
            .find(|b| b.key == key)
            .unwrap();
        assert_eq!(b.rect.centre(), px, "{key}'s button");
        let press = Event::Press { x: px.0, y: px.1 };
        // A unit's build button places its type (item 5411: F is
        // `OPTION_FORWARD`'s); a building's is its key.
        let want = if input.building {
            Event::Key(key)
        } else {
            Event::Place(b.ty)
        };
        assert_eq!(route(&input, SIZE, press), want);
        assert_eq!(route(&Input::new(0), SIZE, press), press, "no selection");
        let right = Event::RightPress { x: px.0, y: px.1 };
        assert_eq!(
            route(&input, SIZE, right),
            right,
            "a right press is the layer's"
        );
    }
    let buttons: Vec<Rect> = [units_selected(), building_selected()]
        .iter()
        .flat_map(|i| menu(i, SIZE))
        .map(|b| b.rect)
        .collect();
    for (frame, _, ev) in right_events() {
        if let Event::Press { x, y } | Event::RightPress { x, y } = ev {
            assert!(
                !buttons.iter().any(|r| r.contains(x, y)),
                "frame {frame}: the script's ({x}, {y}) is under a button"
            );
        }
    }
}

/// The clicked script's events (`docs/CLIENT_INPUT.md` §5) with each key
/// replaced by a press on its button's pinned pixel.
fn button_events() -> Vec<Scripted> {
    events(false)
        .into_iter()
        .map(|(frame, at, ev)| match ev {
            Event::Key(k) => {
                let (_, (x, y)) = BUTTONS_AT.iter().find(|(c, _)| *c == k).unwrap();
                (frame, at, Event::Press { x: *x, y: *y })
            }
            // The Farm's button (item 5411), by its build row's key.
            Event::Place(ty) => {
                let &(k, _) = BUILD_KEYS.iter().find(|r| r.1 == ty).unwrap();
                let (_, (x, y)) = BUTTONS_AT.iter().find(|(c, _)| *c == k).unwrap();
                (frame, at, Event::Press { x: *x, y: *y })
            }
            _ => (frame, at, ev),
        })
        .collect()
}

/// An order a key stands behind: the `queue_up` a train key mints, and
/// the `build` the press after a build key mints.
fn keyed(o: &Order) -> bool {
    matches!(o.2[1], Command::QueueUp { .. } | Command::Build { .. })
}

/// The clicked script's keyed orders minted whole, of all of them.
fn keyed_whole(ours: &[Order]) -> (usize, usize) {
    let clicked = script::clicked();
    let whole = clicked
        .iter()
        .filter(|o| keyed(o))
        .filter(|o| ours.contains(o))
        .count();
    (whole, clicked.iter().filter(|o| keyed(o)).count())
}

/// **`Hud: the clicked file from buttons`** (`docs/HUD.md` §5): the
/// clicked script's events with each key replaced by a press on its
/// button, through the window's own routing ([`event`]) at the scripts'
/// size, mint the clicked script field for field, and the file written
/// from them is the clicked file byte for byte — of the orders a key
/// stands behind, [`script::HUD_BUTTONS`]. Made to fail twice: the same
/// presses through the layer alone (the HUD before this item) mint none
/// of them, and on a window 80 pixels shorter the buttons stand off their
/// pinned pixel and mint none.
#[test]
fn the_buttons_mint_the_clicked_file() {
    let through = |size: (i32, i32)| {
        move |i: &mut Input, f: i32, ev: Event, v: &View| event(i, size, f, ev, v)
    };
    let Some((ours, _)) = mint_with(button_events(), through(SIZE)) else {
        return;
    };
    assert_eq!(keyed_whole(&ours), script::HUD_BUTTONS, "{ours:?}");
    assert_eq!(ours, script::clicked());

    let (layer, _) = mint_with(button_events(), |i, f, ev, v| i.event(f, ev, v)).unwrap();
    assert_eq!(keyed_whole(&layer), (0, 2), "the layer alone: {layer:?}");
    let (moved, _) = mint_with(button_events(), through((1920, 1000))).unwrap();
    assert_eq!(keyed_whole(&moved), (0, 2), "the buttons moved: {moved:?}");

    let home = std::env::var_os("HOME").unwrap_or_default();
    let (Ok(minted), Ok(file)) = (
        std::fs::read(std::path::Path::new(&home).join(MINTED_RCX)),
        std::fs::read(std::path::Path::new(&home).join(CLICKED_RCX)),
    ) else {
        println!("skipping the bytes: no {MINTED_RCX} or {CLICKED_RCX}");
        return;
    };
    assert_eq!(file.len(), CLICKED_RCX_BYTES);
    let path = std::path::Path::new(&home).join(MINTED_RCX);
    let rec = rondata::recgame::read(&path.to_string_lossy()).unwrap();
    let last = rec.packages.last().unwrap().frame;
    let write = |orders: &[Order]| {
        let mut w = rec.clone();
        w.packages = rondata::recgame::minted_packages(
            crate::input::Input::default().leader_options(0),
            orders,
            last,
        )
        .unwrap();
        rondata::recgame::write_gz(&w)
    };
    assert!(write(&ours) == file, "the file from the buttons' orders");
    assert!(write(&ours) != minted, "not the first script's file");
    assert!(write(&layer) != file, "the layer alone's is not the file");
}

/// **A press that is the HUD's is not the world's** (`docs/HUD.md` §5),
/// on the clicked script's frame 90 with the builder selected: a press on
/// the Farm's button chooses the Farm and leaves the selection whole, and
/// a second press there places nothing. Seen red with the routing
/// reversed: the same pixel through the layer alone places a Farm at the
/// ground under the button, and with nothing chosen clears the selection.
#[test]
fn a_press_on_a_button_is_not_a_press_on_the_world() {
    let Ok(mut r) = lobby() else {
        println!("skipping: no lobby");
        return;
    };
    let clicked = script::clicked();
    let mut next = 0;
    while r.frame() < 90 {
        while next < clicked.len() && i64::from(clicked[next].0) == r.frame() {
            r.issue(&clicked[next]);
            next += 1;
        }
        r.step();
    }
    let (scene, terrain) = (r.scene(None), r.terrain());
    let c = camera(None);
    let v = view(&c, &scene, &terrain);
    let (_, (bx, by)) = BUTTONS_AT[1];
    let builder = ObjId {
        who: 0,
        o: script::BUILDER,
    };
    let selected = || {
        let mut i = Input::new(0);
        i.selection = vec![builder];
        i
    };
    let press = Event::Press { x: bx, y: by };

    let mut hud = selected();
    assert_eq!(event(&mut hud, SIZE, 90, press, &v), None);
    assert_eq!(
        (hud.selection.clone(), hud.placing),
        (vec![builder], Some(417))
    );
    assert_eq!(event(&mut hud, SIZE, 90, press, &v), None, "places nothing");
    assert_eq!(
        (hud.selection.clone(), hud.placing),
        (vec![builder], Some(417))
    );

    // Reversed: the layer takes the press.
    let mut layer = selected();
    layer.placing = Some(417);
    let placed = layer.event(90, press, &v).expect("the layer places");
    assert!(matches!(placed.2[1], Command::Build { build: 417, .. }));
    let mut layer = selected();
    assert_eq!(layer.event(90, press, &v), None);
    assert!(layer.selection.is_empty(), "the layer's press clears");
}

/// The right-pressed script's playback, every unit and building on all
/// 300 frames (`rondata::diff::minted::RIGHT_PRESSED_WALKED`, run 1568).
const RIGHT_PRESSED_DUMP: &str = "gamelog-run1568-greatlakes-playback-of-right-pressed-300.txt";

/// The frame the panel's probe selects the Farm's site `0/2007`, after
/// the right presses and before the site finishes (254 in run1568), and
/// the pixel: its anchor, [`RIGHT`]'s.
const SITE_PRESS: i32 = 210;

/// **The panel's walk**: the right-pressed script's events and one press
/// selecting the Farm's site; a press mints nothing, so the walk is the
/// right-pressed file's. On every frame 1..=299, the panel's printed
/// lines for the selection as `(frame, object, its printed lines)`.
fn panel_walk(names: &Names) -> Option<Vec<(i64, ObjId, Line)>> {
    let mut r = lobby().ok()?;
    let mut evs = right_events();
    let site = RIGHT[0].4;
    evs.push((
        SITE_PRESS,
        None,
        Event::Press {
            x: site.0,
            y: site.1,
        },
    ));
    let mut input = Input::new(0);
    let mut out = Vec::new();
    let mut next = 0;
    for n in 1..=299 {
        while r.frame() < n {
            r.step();
        }
        while next < evs.len() && i64::from(evs[next].0) == n {
            let (frame, at, ev) = evs[next];
            let (scene, terrain) = (r.scene(None), r.terrain());
            let c = camera(at);
            if let Some(o) = event(&mut input, SIZE, frame, ev, &view(&c, &scene, &terrain)) {
                r.issue(&o);
            }
            next += 1;
        }
        if n == i64::from(SITE_PRESS) {
            let id = ObjId {
                who: 0,
                o: script::FARM_SITE,
            };
            assert_eq!(input.selection, vec![id], "the site selected");
        }
        let scene = r.scene(None);
        let lines = panel(&input, &scene, names);
        assert_eq!(lines.len(), input.selection.len(), "frame {n}");
        for (id, line) in input.selection.iter().zip(lines) {
            out.push((n, *id, line));
        }
    }
    Some(out)
}

/// The `a/b` pairs a printed line holds, in order.
fn printed_numbers(text: &str) -> Vec<i64> {
    text.split_whitespace()
        .filter_map(|t| t.split_once('/'))
        .flat_map(|(a, b)| [a.parse().unwrap(), b.parse().unwrap()])
        .collect()
}

/// The dump's numbers for an object, in the panel's order: its hits left
/// of `myhits`, and on an unfinished building (`flags & 4` clear)
/// `(int)construct_hits` of `myhits`. Hits left is
/// `ObjectData::hits_left@006535c0`, `hits(0) − damage` floored at 0: a
/// unit's `hits(0)` is its `myhits` (`rondata::diff::harness`'s hit-point
/// rows), a building's is `construct_hits` (`WallData::hits@00642bb0`,
/// `BuildData::hits@0062e740`: `hits(1)` is `myhits`), so a site's health
/// climbs with its construction (`docs/HUD.md` §3).
fn theirs(f: &rondata::gamelog::Frame, id: ObjId) -> Option<Vec<i64>> {
    let (who, o) = (i64::from(id.who), i64::from(id.o));
    if let Some(u) = f.units.iter().find(|u| u.who == who && u.o == o) {
        let hits = u.myhits?;
        return Some(vec![(hits - u.damage?).max(0), hits]);
    }
    let b = f.builds.iter().find(|b| b.who == who && b.o == o)?;
    let (hits, construct) = (b.myhits?, b.construct_hits?);
    let mut v = vec![(construct - b.damage?).max(0), hits];
    if b.flags & 4 == 0 {
        v.extend([construct, hits]);
    }
    Some(v)
}

/// **`Hud: the panel's values`** (`docs/HUD.md` §5): on every frame
/// run1568 prints, each number the panel prints for the selection is the
/// dump's own for that object on that frame — `(equal, compared)`,
/// [`script::HUD_PANEL`]. The selection includes an unfinished object
/// (the Farm's site, `construct_hits` climbing), so the quiet fields are
/// not all that is compared. Made to fail: the site's `construct_hits`
/// printed one higher parts on every frame it is compared; the dump read
/// one frame late parts too.
#[test]
fn the_panel_s_values_are_the_dump_s() {
    let root = std::env::var_os("RON_INSTALL")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| "../../game".into());
    let install = rondata::Install::new(&root);
    let path = crate::world::gamelog_dir().join(RIGHT_PRESSED_DUMP);
    if !install.looks_valid() || !path.is_file() {
        println!("skipping: no install or no {}", path.display());
        return;
    }
    let loaded = rondata::load::load(&install).unwrap();
    let names = Names::new(&loaded);
    // Each button's label: its key and the type it orders, joined through
    // `TypeIndex`. Seen red as drawn first: `c` read `unit_names[50]`, the
    // Riflemen, for the Citizen it trains.
    let labels: Vec<String> = [building_selected(), units_selected()]
        .iter()
        .flat_map(|i| menu(i, SIZE))
        .map(|b| label(&b, &names))
        .collect();
    // Item 4195 widened both rows: The Art of War and the Slingers on a
    // building, the Barracks on units (seen red first as `a TYPE 572`,
    // before the names took the technologies). Item 5307: the train
    // rows are the original's keys, V, W and G.
    assert_eq!(
        labels,
        [
            "v Citizen",
            "w The Art of War",
            "g Slingers",
            "f Farm",
            "b Barracks"
        ]
    );
    let walk = panel_walk(&names).expect("the lobby");

    let mut dump = rondata::capture::indexed::IndexedCapture::open(&path).unwrap();
    let mut frames = std::collections::BTreeMap::new();
    for i in 0..dump.frames().len() {
        let f = dump.frame_state(i).unwrap();
        frames.insert(f.n, f);
    }
    let score = |late: i64, bump: bool| {
        let (mut equal, mut compared, mut site) = (0, 0, Vec::new());
        for (n, id, line) in &walk {
            let Some(f) = frames.get(&(n + late)) else {
                continue;
            };
            let Some(want) = theirs(f, *id) else { continue };
            let mut line = line.clone();
            if bump && let Some((c, _)) = line.building.as_mut() {
                *c += 1;
            }
            let text = line.text();
            for c in text.chars() {
                assert!(crate::overlay::has_glyph(c), "{c:?} in {text:?}");
            }
            let got = printed_numbers(&text);
            if got.len() != want.len() {
                // A perturbed side may disagree on the shape (one frame
                // late, the site finished): every number of it parts.
                assert!(
                    late != 0 || bump,
                    "frame {n} {id:?}: {text:?} against {want:?}"
                );
                compared += got.len().max(want.len());
                continue;
            }
            for (k, (g, w)) in got.iter().zip(&want).enumerate() {
                compared += 1;
                if g == w {
                    equal += 1;
                } else if !bump && late == 0 {
                    eprintln!("PANEL PARTS frame {n} {id:?} number {k}: ours {g} theirs {w}");
                }
            }
            if line.building.is_some() && late == 0 {
                site.push((*n, want[2]));
            }
        }
        (equal, compared, site)
    };
    let (equal, compared, site) = score(0, false);
    eprintln!(
        "PANEL {equal} of {compared}; the site unfinished on {} frames, construct_hits {:?} .. {:?}",
        site.len(),
        site.first(),
        site.last()
    );
    for (n, id, line) in walk
        .iter()
        .filter(|(n, ..)| [30, 60, 90, 120, 200, 210, 254, 299].contains(n))
    {
        eprintln!("PANEL frame {n} {id:?}: {}", line.text());
    }
    assert_eq!((equal, compared), script::HUD_PANEL, "HUD_PANEL");
    let distinct: std::collections::BTreeSet<i64> = site.iter().map(|s| s.1).collect();
    assert!(
        distinct.len() > 1,
        "the site's construct_hits climbs: {site:?}"
    );

    let (bumped, bumped_of, _) = score(0, true);
    assert_eq!(
        (bumped, bumped_of),
        (equal - site.len(), compared),
        "bumped"
    );
    let (late, late_of, _) = score(1, false);
    assert!(late < late_of, "one frame late parts: {late} of {late_of}");
    eprintln!(
        "PANEL made to fail: bumped {bumped} of {bumped_of}, one frame late {late} of {late_of}"
    );
}

/// **The panel's text**: a closing count past [`PANEL_LINES`], and every
/// printed character in the font.
#[test]
fn the_panel_closes_with_a_count_of_the_rest() {
    let line = Line {
        name: "Citizen".into(),
        health: (35, 50),
        building: None,
        figures: None,
    };
    let lines = vec![line.clone(); PANEL_LINES + 3];
    let text = panel_text(&lines);
    assert_eq!(text.len(), PANEL_LINES + 1);
    assert_eq!(text.last().unwrap(), "AND 3 MORE");
    assert_eq!(text[0], "Citizen 35/50");
    let site = Line {
        name: "Farm".into(),
        health: (400, 400),
        building: Some((143, 400)),
        figures: None,
    };
    assert_eq!(site.text(), "Farm 400/400 BUILDING 143/400");
    assert_eq!(printed_numbers(&site.text()), vec![400, 400, 143, 400]);
    let mut p = Painter::new(SIZE);
    p.text(0, 0, &site.text(), SCALE, overlay::INK);
    assert!(!p.pos.is_empty());
}

/// The Great Lakes captures of the harness lobby's game that print the
/// level-9 `LEADERDATA` record (`rondata::diff::leader`'s merchant files,
/// stood up from the same run53 start): frames 6950 to 11471.
const BAR_DUMPS: [&str; 9] = [
    "gamelog-run84-greatlakes-makelist.txt",
    "gamelog-run91-greatlakes-wordledger.txt",
    "gamelog-run107-greatlakes-wordledger2.txt",
    "gamelog-run115-greatlakes-firstcontact.txt",
    "gamelog-run19-window-8174-8192.txt",
    "gamelog-run111-greatlakes-makeword.txt",
    "gamelog-run100-greatlakes-valuewindow2.txt",
    "gamelog-run117-greatlakes-makeword2.txt",
    "gamelog-run123-greatlakes-marketword.txt",
];

/// The bar's slots: the human's and the computer's.
const BAR_SLOTS: [u8; 2] = [0, 1];

/// The record's side of the bar, in the bar's order: per good its
/// `bucket`, its `income` as the original's bar writes it
/// (`(income + 8) / 16`) and whether `over_cap` is set (1 or 0), then
/// `control`, `pop_cap` and `ages_get() + 1`;
/// and its `tribe`. `None` for a block that does not carry them all.
fn record_bar(l: &rondata::gamelog::Block<'_>) -> Option<(Vec<i64>, usize)> {
    let all = |k: &str| -> Option<Vec<i64>> {
        let v: Vec<i64> = l
            .all(k)
            .iter()
            .map(|x| x.trim().parse().ok())
            .collect::<Option<_>>()?;
        Some(v)
    };
    let (bucket, income, over) = (all("bucket")?, all("income")?, all("over_cap")?);
    if bucket.len() < 6 || income.len() < 6 || over.len() < 6 {
        return None;
    }
    let mut v = Vec::new();
    for g in 0..6 {
        v.push(bucket[g]);
        v.push((income[g] + 8) / 16);
        v.push(i64::from(over[g] != 0));
    }
    v.push(l.int("control")?);
    v.push(l.int("pop_cap")?);
    v.push(all("ages_get()")?.first()? + 1);
    Some((v, usize::try_from(l.int("tribe")?).ok()?))
}

/// A rate token read back as the original writes one (item 4203): `0`
/// alone, or a `+` and a non-zero number (`+-3` falling). Any other
/// writing — `+0`, a bare `-3` — reads as `i64::MIN`, which no record
/// holds, so it parts.
fn printed_rate(tok: &str) -> i64 {
    if tok == "0" {
        return 0;
    }
    match tok.strip_prefix('+').map(str::parse::<i64>) {
        Some(Ok(v)) if v != 0 => v,
        _ => i64::MIN,
    }
}

/// The bar's printed text read back: its numbers in order (each good's
/// stockpile, its rate and 1 where `CAP` follows, 0 where not; the
/// population and its cap; the age) and the
/// nation's name. The frame is the clock's and is not returned.
fn printed_bar(text: &str) -> (Vec<i64>, String) {
    let t: Vec<&str> = text.split_whitespace().collect();
    let mut v = Vec::new();
    let mut nation = String::new();
    let mut i = 0;
    while i < t.len() {
        let w = t[i];
        if GOODS.contains(&w) {
            v.push(t[i + 1].parse().unwrap());
            v.push(printed_rate(t[i + 2]));
            let capped = t.get(i + 3) == Some(&"CAP");
            v.push(i64::from(capped));
            i += 3 + usize::from(capped);
        } else if w == "POP" {
            let (a, b) = t[i + 1].split_once('/').unwrap();
            v.extend([a.parse::<i64>().unwrap(), b.parse().unwrap()]);
            i += 2;
        } else if w == "AGE" {
            v.push(t[i + 1].parse().unwrap());
            i += 2;
        } else if w == "NATION" {
            let end = t.iter().position(|x| *x == "FRAME").unwrap();
            nation = t[i + 1..end].join(" ");
            i = end;
        } else {
            i += 1;
        }
    }
    (v, nation)
}

/// **`Hud: the bar's values`** (`docs/HUD.md` §5): on every frame the
/// Great Lakes leader captures print the level-9 `LEADERDATA` record, each
/// value the bar prints for slots 0 and 1 is the record's —
/// `(equal, compared)`, [`script::HUD_BAR`]. Each number is parsed back
/// out of the printed text, so the text is what is checked; the nation is
/// compared by name, the record's `tribe` joined through the tech tree.
/// Made to fail: each good read from its neighbour's stockpile; the
/// record read one frame late.
#[test]
fn the_bar_s_values_are_the_leader_record_s() {
    let dir = crate::world::gamelog_dir();
    let present: Vec<_> = BAR_DUMPS
        .iter()
        .map(|f| dir.join(f))
        .filter(|p| p.is_file())
        .collect();
    let Ok(mut r) = lobby() else {
        println!("skipping: no install or no lobby");
        return;
    };
    if present.is_empty() {
        println!(
            "skipping: no Great Lakes leader capture under {}",
            dir.display()
        );
        return;
    }
    assert_eq!(present.len(), BAR_DUMPS.len(), "all nine captures present");
    // The record's side: (frame, slot) -> the bar's values and the tribe.
    type Want = std::collections::BTreeMap<(i64, u8), (Vec<i64>, usize)>;
    let mut want: Want = Default::default();
    let mut thin = 0usize;
    for path in &present {
        let mut source = rondata::capture::indexed::IndexedCapture::open(path).unwrap();
        for i in 0..source.frames().len() {
            let text = source.read_frame_and_siblings(i).unwrap();
            let log = rondata::gamelog::Log::parse(&text);
            for (n, b) in log.frames() {
                let b = b.kid("FULL DUMP").unwrap_or(b);
                for l in b.kids("LEADERDATA") {
                    let Some(who) = l.int("who").and_then(|w| u8::try_from(w).ok()) else {
                        continue;
                    };
                    if !BAR_SLOTS.contains(&who) {
                        continue;
                    }
                    match record_bar(&l) {
                        Some(v) => {
                            want.entry((n, who)).or_insert(v);
                        }
                        None => thin += 1,
                    }
                }
            }
        }
    }
    let nations = r.nations();
    let last = want.keys().map(|k| k.0).max().unwrap();
    // Ours: the bar for each slot on every frame the record prints, and
    // on the frame after (for the late reading).
    let mut ours: std::collections::BTreeMap<(i64, u8), (String, String)> = Default::default();
    let mut olds: std::collections::BTreeMap<(i64, u8), String> = Default::default();
    while r.frame() < last + 1 {
        r.step();
        let n = r.frame();
        if !want.keys().any(|k| k.0 == n || k.0 + 1 == n) {
            continue;
        }
        let scene = r.scene(None);
        for who in BAR_SLOTS {
            let bar = Bar::of(&scene, who).expect("the slot's leader");
            let text = bar.text();
            for c in text.chars() {
                assert!(crate::overlay::has_glyph(c), "{c:?} in {text:?}");
            }
            // Made to fail: each good shows its neighbour's stockpile.
            let mut shifted = scene.clone();
            for l in &mut shifted.leaders {
                l.bucket.rotate_left(1);
            }
            let bad = Bar::of(&shifted, who).unwrap().text();
            // Made to fail: the rates as the bar wrote them before item
            // 4203, every one signed (`{rate:+}`), so a zero read `+0`.
            let signed = text
                .split(' ')
                .scan(None::<&str>, |prev, tok| {
                    let after_stock = prev.is_some_and(|p| p.parse::<i64>().is_ok());
                    let out = if after_stock && tok == "0" { "+0" } else { tok };
                    *prev = Some(tok);
                    Some(out.to_string())
                })
                .collect::<Vec<_>>()
                .join(" ");
            ours.insert((n, who), (text, bad));
            olds.insert((n, who), signed);
        }
    }
    let score = |late: i64, shifted: bool| {
        let (mut equal, mut compared) = (0usize, 0usize);
        let mut first_part: Option<String> = None;
        for (&(n, who), (w, tribe)) in &want {
            let Some((text, bad)) = ours.get(&(n + late, who)) else {
                continue;
            };
            let (got, nation) = printed_bar(if shifted { bad } else { text });
            assert_eq!(got.len(), w.len(), "frame {n} slot {who}: {text:?}");
            for (k, (g, x)) in got.iter().zip(w).enumerate() {
                compared += 1;
                if g == x {
                    equal += 1;
                } else if first_part.is_none() {
                    first_part = Some(format!(
                        "frame {n} slot {who} value {k}: ours {g} theirs {x}"
                    ));
                }
            }
            compared += 1;
            if nations.get(*tribe) == Some(&nation) {
                equal += 1;
            } else if first_part.is_none() {
                first_part = Some(format!(
                    "frame {n} slot {who} nation: ours {nation} theirs {tribe}"
                ));
            }
        }
        (equal, compared, first_part)
    };
    let (equal, compared, part) = score(0, false);
    eprintln!(
        "BAR {equal} of {compared} on {} records ({thin} thin blocks); first part {part:?}",
        want.len()
    );
    for who in BAR_SLOTS {
        for n in [6950, 9375, 11471] {
            if let Some((t, _)) = ours.get(&(n, who)) {
                eprintln!("BAR frame {n} slot {who}: {t}");
            }
        }
    }
    // The fields move: a quiet field cannot part.
    let rates: std::collections::BTreeSet<i64> = want
        .values()
        .flat_map(|(v, _)| (0..6).map(move |g| v[3 * g + 1]))
        .collect();
    let capped = want
        .values()
        .filter(|(v, _)| (0..6).any(|g| v[3 * g + 2] == 1))
        .count();
    let ages: std::collections::BTreeSet<i64> = want.values().map(|(v, _)| v[20]).collect();
    let stocks: std::collections::BTreeSet<i64> = want.values().map(|(v, _)| v[0]).collect();
    eprintln!("BAR records with a good at its cap: {capped}");
    assert!(
        rates.len() > 1 && ages.len() > 1 && stocks.len() > 1 && capped > 0,
        "{rates:?} {ages:?}"
    );
    assert_eq!((equal, compared), script::HUD_BAR, "HUD_BAR");
    let (shifted, shifted_of, _) = score(0, true);
    assert!(
        shifted < shifted_of,
        "the neighbour's stockpile parts: {shifted} of {shifted_of}"
    );
    let (late, late_of, _) = score(1, false);
    assert!(late < late_of, "one frame late parts: {late} of {late_of}");
    // The old writing: each zero rate parts, the rest agree.
    let (mut signed, mut signed_of) = (0usize, 0usize);
    for (&(n, who), (w, _)) in &want {
        let Some(t) = olds.get(&(n, who)) else {
            continue;
        };
        let (got, _) = printed_bar(t);
        for (g, x) in got.iter().zip(w) {
            signed_of += 1;
            signed += usize::from(g == x);
        }
    }
    let zeros = want
        .values()
        .flat_map(|(v, _)| (0..6).map(move |g| v[3 * g + 1]))
        .filter(|r| *r == 0)
        .count();
    eprintln!(
        "BAR made to fail: neighbour {shifted} of {shifted_of}, one frame late {late} of {late_of}, \
         signed zeros {signed} of {signed_of} ({zeros} zero rates)"
    );
    assert!(zeros > 0, "a zero rate is compared");
    assert_eq!(
        signed_of - signed,
        zeros,
        "each zero rate parts when signed"
    );
}

/// **A rate as the original writes it** (item 4203), against the
/// reading written out again in the listing's own arithmetic, apart
/// from [`shown_rate`] and [`rate_text`]: `IFaceResources::draw_resource@00818840`
/// writes entry 404 of `internal_strings.xml` (`0`) for a zero `income`,
/// `(v + (v >> 31 & 0xf)) >> 4` of `v = income + 8` otherwise, and puts a
/// `+` in front unless the string is entry 404's.
#[test]
fn a_rate_is_written_as_the_original_writes_it() {
    let listing = |income: i32| -> String {
        let s = if income == 0 {
            "0".to_string()
        } else {
            let v = income + 8;
            ((v + ((v >> 31) & 0xf)) >> 4).to_string()
        };
        if s == "0" { s } else { format!("+{s}") }
    };
    for income in -400..=400 {
        assert_eq!(
            rate_text(shown_rate(income)),
            listing(income),
            "income {income}"
        );
    }
    assert_eq!(rate_text(shown_rate(0)), "0");
    assert_eq!(rate_text(shown_rate(7)), "0");
    assert_eq!(rate_text(shown_rate(640)), "+40");
    assert_eq!(rate_text(shown_rate(-20)), "0");
    assert_eq!(rate_text(shown_rate(-50)), "+-2");
    for c in "+-0123456789".chars() {
        assert!(crate::overlay::has_glyph(c));
    }
}

/// The packets' clock (`tools/render/packet_clock.py` over every
/// `frame-snapshot.bin` under `~/ron-golden` and `~/ron-data`): `run map
/// packet_frame frame tick`, at `$RON_PACKET_TICKS` or item 4203's file.
fn packet_ticks() -> Option<Vec<(String, i64, i64)>> {
    let path = std::env::var_os("RON_PACKET_TICKS")
        .map(std::path::PathBuf::from)
        .or_else(|| {
            std::env::var_os("HOME").map(|h| {
                std::path::PathBuf::from(h)
                    .join("ron-data/lab-experiments/2026-11-13-item-4203/packet-ticks.txt")
            })
        })?;
    let Ok(text) = std::fs::read_to_string(&path) else {
        println!("skipping: no packet clock at {}", path.display());
        return None;
    };
    Some(
        text.lines()
            .map(|l| {
                let f: Vec<&str> = l.split_whitespace().collect();
                (
                    format!("{} {}", f[0], f[1]),
                    f[3].parse().unwrap(),
                    f[4].parse().unwrap(),
                )
            })
            .collect(),
    )
}

/// **`Hud: the clock` against the packets** (item 4203, `docs/HUD.md`
/// §5): on every packet on disk, the bar's clock in seconds on the
/// packet's `Game::frame` is the packet's `Game::tick`, and the bar's
/// printed `TIME` is that tick written `hh:mm:ss` —
/// [`script::HUD_CLOCK_PACKETS`]. Their side is the original's memory, and
/// the written form is checked against the tick by arithmetic apart from
/// [`clock`]. Made to fail: the victory timers' `(frames + 14) / 15`
/// (`IFaceMainBase::draw_game_timer@0080a3c0`) parts on every packet whose
/// frame is not a multiple of 15.
#[test]
fn the_clock_is_the_original_s_tick() {
    let Some(rows) = packet_ticks() else { return };
    let printed = |frame: i64| -> String {
        let bar = Bar {
            goods: [(0, 0, false); 6],
            pop: (0, 0),
            age: 1,
            nation: "N".into(),
            frame,
        };
        let text = bar.text();
        let t: Vec<&str> = text.split_whitespace().collect();
        let k = t.iter().position(|w| *w == "TIME").expect("TIME");
        t[k + 1].to_string()
    };
    let (mut equal, mut late) = (0usize, 0usize);
    let mut maps = std::collections::BTreeSet::new();
    for (run, frame, tick) in &rows {
        maps.insert(run.split(' ').nth(1).unwrap().to_string());
        let want = format!(
            "{:02}:{:02}:{:02}",
            tick / 3600,
            (tick - tick / 3600 * 3600) / 60,
            tick - tick / 60 * 60
        );
        if clock_seconds(*frame) == *tick && printed(*frame) == want {
            equal += 1;
        } else {
            eprintln!(
                "CLOCK PARTS {run} frame {frame}: ours {} theirs {want}",
                printed(*frame)
            );
        }
        late += usize::from((frame + 14) / 15 == *tick);
    }
    let multiples = rows.iter().filter(|r| r.1 % 15 == 0).count();
    eprintln!(
        "CLOCK {equal} of {} packets over {maps:?}; the victory timers' rule {late} ({multiples} on a multiple of 15)",
        rows.len()
    );
    assert!(maps.len() > 1 && rows.iter().any(|r| r.2 > 3600 / 3));
    assert_eq!(
        (equal, rows.len()),
        script::HUD_CLOCK_PACKETS,
        "HUD_CLOCK_PACKETS"
    );
    assert_eq!(
        late, multiples,
        "the victory timers' rule agrees only on a multiple of 15"
    );
}

/// **The photographs' clocks, read by eye** (item 4203): each
/// photograph, the frame it shows (settled by its movers, not by the
/// clock) and the time its bar's line reads after `Normal: `.
const PHOTO_CLOCKS: [(&str, i64, &str); 3] = [
    ("run1559b", crate::silhouette::PHOTO_FRAME, "00:03:38"),
    ("run1564", crate::silhouette::PHOTO_FRAME, "00:03:38"),
    ("run1570", crate::dead::RUN1570_FRAME, "00:03:41"),
];

/// **`Hud: the clock` on the photographs** (item 4203, `docs/HUD.md` §5):
/// the bar's printed `TIME` on the frame each photograph shows is the time
/// the photograph's own bar reads — [`script::HUD_CLOCK_PHOTOS`]. The
/// readings are by eye and pinned; the frames are the movers' (item 4073
/// for 3279, item 4191 for 3327). Made to fail: the victory timers'
/// `(frames + 14) / 15` reads 00:03:39 and 00:03:42, 0 of 3.
#[test]
fn the_clock_reads_the_photographs() {
    let text = |frame: i64| {
        Bar {
            goods: [(0, 0, false); 6],
            pop: (0, 0),
            age: 1,
            nation: "N".into(),
            frame,
        }
        .text()
    };
    let read = |t: &str| t.rsplit_once("TIME ").unwrap().1.to_string();
    let mut equal = 0;
    for (photo, frame, want) in PHOTO_CLOCKS {
        let got = read(&text(frame));
        eprintln!("CLOCK {photo} frame {frame}: ours {got}, the photograph {want}");
        equal += usize::from(got == want);
    }
    assert_eq!(
        (equal, PHOTO_CLOCKS.len()),
        script::HUD_CLOCK_PHOTOS,
        "HUD_CLOCK_PHOTOS"
    );
    let timers = PHOTO_CLOCKS
        .iter()
        .filter(|(_, f, want)| {
            let s = (f + 14) / 15;
            format!("{:02}:{:02}:{:02}", s / 3600, s % 3600 / 60, s % 60) == *want
        })
        .count();
    assert_eq!(
        timers, 0,
        "the victory timers' rule misses every photograph"
    );
}

/// The attacked script's playback: every unit on frames 6690..6899
/// (`rondata::diff::minted::ATTACKED_WALKED`, run 1571).
const ATTACKED_DUMP: &str = "gamelog-run1571-greatlakes-playback-of-attacked-6900.txt";

/// **The panel on a wounded unit** (item 4203, `docs/HUD.md` §5): the
/// attacked script's orders walked on the lobby, the Scout `1/0` it wounds
/// and the Slinger `0/7` that wounds it selected; on every frame run1571
/// prints, each number the panel prints is the dump's hits left
/// (`myhits − damage`) and `myhits` for that unit —
/// [`script::HUD_WOUNDED`]. The Scout's `damage` moves there, so the
/// `damage` half of hits left is compared where it is not zero. Made to
/// fail: the panel printing full hits (the damage dropped) parts on every
/// wounded frame; the dump read one frame late parts on each blow.
#[test]
fn the_panel_s_damage_half_is_the_dump_s() {
    let root = std::env::var_os("RON_INSTALL")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| "../../game".into());
    let install = rondata::Install::new(&root);
    let path = crate::world::gamelog_dir().join(ATTACKED_DUMP);
    if !install.looks_valid() || !path.is_file() {
        println!("skipping: no install or no {}", path.display());
        return;
    }
    let Ok(mut r) = lobby() else {
        println!("skipping: no lobby");
        return;
    };
    let names = Names::new(&rondata::load::load(&install).unwrap());
    let mut dump = rondata::capture::indexed::IndexedCapture::open(&path).unwrap();
    let mut frames = std::collections::BTreeMap::new();
    for i in 0..dump.frames().len() {
        let f = dump.frame_state(i).unwrap();
        if !f.units.is_empty() {
            frames.insert(f.n, f);
        }
    }
    let (first, last) = (
        *frames.keys().next().unwrap(),
        *frames.keys().next_back().unwrap(),
    );
    let (sw, so) = script::ATTACKED;
    let scout = ObjId { who: sw, o: so };
    let slinger = ObjId {
        who: 0,
        o: script::SLINGER,
    };
    let mut input = Input::new(0);
    input.selection = vec![scout, slinger];
    let orders = script::attacked();
    let mut next = 0;
    let mut walk = Vec::new();
    while r.frame() < last + 1 {
        while next < orders.len() && i64::from(orders[next].0) == r.frame() {
            r.issue(&orders[next]);
            next += 1;
        }
        let n = r.frame();
        if n >= first {
            let scene = r.scene(None);
            let lines = panel(&input, &scene, &names);
            assert_eq!(lines.len(), 2, "frame {n}: both selected are in the scene");
            for (id, line) in input.selection.iter().zip(lines) {
                walk.push((n, *id, line));
            }
        }
        r.step();
    }
    let score = |late: i64, undamaged: bool| {
        let (mut equal, mut compared, mut wounded) = (0usize, 0usize, 0usize);
        for (n, id, line) in &walk {
            let Some(f) = frames.get(&(n + late)) else {
                continue;
            };
            let want = theirs(f, *id).expect("the unit printed");
            let mut line = line.clone();
            if undamaged {
                line.health.0 = line.health.1;
            }
            let text = line.text();
            let got = printed_numbers(&text);
            assert_eq!(got.len(), want.len(), "frame {n} {id:?}: {text:?}");
            if want[0] < want[1] {
                wounded += 1;
            }
            for (k, (g, w)) in got.iter().zip(&want).enumerate() {
                compared += 1;
                if g == w {
                    equal += 1;
                } else if late == 0 && !undamaged {
                    eprintln!("WOUNDED PARTS frame {n} {id:?} number {k}: ours {g} theirs {w}");
                }
            }
        }
        (equal, compared, wounded)
    };
    let (equal, compared, wounded) = score(0, false);
    for (n, id, line) in walk
        .iter()
        .filter(|(n, ..)| [first, 6804, 6805, 6850, last].contains(n))
    {
        eprintln!("WOUNDED frame {n} {id:?}: {}", line.text());
    }
    let distinct: std::collections::BTreeSet<i64> = walk
        .iter()
        .filter(|(_, id, _)| *id == scout)
        .map(|(_, _, l)| i64::from(l.health.0))
        .collect();
    eprintln!(
        "WOUNDED {equal} of {compared} on frames {first}..{last}; {wounded} lines wounded; the Scout's hits left {distinct:?}"
    );
    assert!(wounded > 0 && distinct.len() > 2, "the damage moves");
    assert_eq!((equal, compared), script::HUD_WOUNDED, "HUD_WOUNDED");
    let (full, full_of, _) = score(0, true);
    assert_eq!(
        full_of - full,
        wounded,
        "full hits part on every wounded line"
    );
    let (late, late_of, _) = score(1, false);
    assert!(late < late_of, "one frame late parts: {late} of {late_of}");
    eprintln!(
        "WOUNDED made to fail: full hits {full} of {full_of}, one frame late {late} of {late_of}"
    );
}

/// **The ring** (item 4203, `docs/HUD.md` §3): a selected unit takes one
/// circle each figure at its type's radius (48 × `CIRCLE_RADIUS`), every
/// point that far from the figure; a selected building none (item 4401:
/// its band is the underlay's); nothing selected, nothing. Drawn, each ring's sides are
/// quads in the owner's colour.
#[test]
fn the_selection_s_rings() {
    let root = std::env::var_os("RON_INSTALL")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| "../../game".into());
    let install = rondata::Install::new(&root);
    let Ok(mut r) = lobby() else {
        println!("skipping: no install or no lobby");
        return;
    };
    let names = Names::new(&rondata::load::load(&install).unwrap());
    while r.frame() < 30 {
        r.step();
    }
    let scene = r.scene(None);
    assert!(rings(&Input::new(0), &scene, &names).is_empty());
    let scout = scene
        .units
        .iter()
        .find(|u| u.id == ObjId { who: 0, o: 0 })
        .unwrap();
    let radius = names.rings[scout.ty.unwrap()];
    eprintln!(
        "RING the Scout: {} figures, radius {radius}",
        scout.figures.len()
    );
    assert!(radius > 0 && radius % UNIT_BLOCK_RADIUS == 0);
    let mut input = Input::new(0);
    input.selection = vec![scout.id];
    let got = rings(&input, &scene, &names);
    assert_eq!(got.len(), scout.figures.len().max(1));
    for (ring, f) in got.iter().zip(&scout.figures) {
        assert_eq!(ring.owner, 0);
        assert_eq!(ring.points.len(), RING_POINTS);
        for &(x, y, z) in &ring.points {
            let d = f64::from(x - f.pos.x).hypot(f64::from(y - f.pos.y));
            assert!((d - f64::from(radius)).abs() <= 1.0, "{d} against {radius}");
            assert_eq!(z, f.z);
        }
    }
    let mut input = building_selected();
    input.selection = vec![ObjId { who: 0, o: 2000 }];
    // Item 4401: a building's outline is the underlay's band, not a ring.
    assert!(rings(&input, &scene, &names).is_empty());
    let mut p = Painter::new(SIZE);
    paint(
        &mut p,
        &input,
        &scene,
        None,
        &names,
        SIZE,
        &|x, y, _| Some((x / 20, y / 40)),
        true,
        &[],
        false,
        false,
    );
    let red = [1.0, 0.0, 0.0];
    assert_eq!(
        p.col.iter().filter(|c| **c == red).count(),
        0,
        "a building's outline is the underlay's, not the HUD's"
    );
}

/// **The roster's edges** (item 4290, `docs/CLIENT_INPUT.md` §32): no
/// selection, the entry line open, or another slot's building, no button;
/// the slot's own building, its type's roster, six a row upward from above
/// the menu's row; units, the build pages; a press on one is its event.
#[test]
fn the_roster_follows_the_selection() {
    let roster = std::sync::Arc::new(crate::input::Roster {
        trains: vec![vec![], (0..8).map(|k| 50 + k).collect()],
        builds: vec![417, 419],
        ..Default::default()
    });
    let Ok(r) = lobby() else {
        println!("skipping: no lobby");
        return;
    };
    let mut b = r.scene(None).buildings[0];
    drop(r);
    (b.id, b.owner, b.ty) = (ObjId { who: 0, o: 2000 }, 0, Some(1));
    let scene = sim::observe::Scene {
        buildings: vec![b],
        ..Default::default()
    };
    let with = |i: Input| Input {
        roster: roster.clone(),
        ..i
    };
    let tys = |i: &Input| -> Vec<i32> {
        roster_menu(i, &scene, None, SIZE)
            .iter()
            .map(|b| b.ty())
            .collect()
    };
    assert!(tys(&with(Input::new(0))).is_empty(), "no selection");
    let built = with(building_selected());
    assert_eq!(tys(&built), (50..58).collect::<Vec<_>>());
    let mut open = built.clone();
    open.line = Some(String::new());
    assert!(tys(&open).is_empty(), "the entry line open");
    let mut theirs = with(building_selected());
    theirs.player = 1;
    assert!(tys(&theirs).is_empty(), "another slot's building");
    assert_eq!(tys(&with(units_selected())), vec![417, 419]);
    let row = roster_menu(&built, &scene, None, SIZE);
    assert_eq!(
        row[0].rect,
        Rect {
            x: 8,
            y: 1000,
            w: 150,
            h: 24
        }
    );
    assert_eq!(row[6].rect.y, row[0].rect.y - 28, "six a row");
    assert!(
        row.iter().all(|b| b.rect.x + b.rect.w < 980),
        "left of the right-hand columns"
    );
    assert_eq!(
        route(&built, SIZE, Event::Press { x: 1, y: 1 }),
        Event::Press { x: 1, y: 1 }
    );
    let terrain = sim::observe::TerrainScene::default();
    let c = camera(None);
    let v = view(&c, &scene, &terrain);
    let mut i = built.clone();
    let (x, y) = row[3].rect.centre();
    let got = event(&mut i, SIZE, 7, Event::Press { x, y }, &v).map(|o| o.2);
    assert_eq!(
        got,
        Some(vec![
            Command::Group {
                who: 0,
                objects: vec![2000]
            },
            Command::QueueUp { unit: 53, num: 1 },
        ])
    );
    let mut u = with(units_selected());
    let (x, y) = roster_menu(&u, &scene, None, SIZE)[1].rect.centre();
    assert_eq!(event(&mut u, SIZE, 7, Event::Press { x, y }, &v), None);
    assert_eq!(
        u.placing,
        Some(419),
        "the build page's choice, placed by the next press"
    );
}

/// **No scripted press falls under the roster** (item 4290): with the
/// install's roster, the rows the longest panel draws do not reach any
/// pixel a script presses or right-presses, so the window, which hands the
/// layer the roster, mints what the tests mint without it.
#[test]
fn no_scripted_press_falls_under_the_roster() {
    let Some(roster) = crate::input::tests::install_roster() else {
        println!("skipping: no install");
        return;
    };
    let longest = roster
        .trains
        .iter()
        .map(Vec::len)
        .chain([roster.builds.len()])
        .max()
        .unwrap() as i32;
    let rows = (longest + ROSTER_ROW - 1) / ROSTER_ROW;
    let (w, h) = ROSTER_BUTTON;
    let base = SIZE.1 - 2 * MARGIN - BUTTON.1;
    let area = Rect {
        x: MARGIN,
        y: base - rows * (h + MARGIN / 2),
        w: ROSTER_ROW * (w + MARGIN / 2),
        h: rows * (h + MARGIN / 2),
    };
    println!("ROSTER AREA longest {longest}, {rows} rows: {area:?}");
    for (frame, _, ev) in right_events()
        .into_iter()
        .chain(events(false))
        .chain(events(true))
    {
        if let Event::Press { x, y } | Event::RightPress { x, y } = ev {
            assert!(
                !area.contains(x, y),
                "frame {frame}: the script's ({x}, {y}) is under the roster"
            );
        }
    }
}
