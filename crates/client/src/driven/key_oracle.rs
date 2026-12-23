//! Message-level observations made by tools/recomp/window_keys.py on run1164.
//! The full table lives with the packet evidence. No Rust expectation is
//! used to fill a missing row or to substitute for a stalled handler.
use rondata::commands::Command;
use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::OnceLock;

#[derive(Debug)]
pub(super) struct Answer {
    pub decided: bool,
    pub raw: i32,
    pub whole: i32,
    pub entry: i32,
    pub action: String,
    pub exec: Option<[i32; 3]>,
    pub selected: Vec<i16>,
    pub building: bool,
    pub camera: (i32, i32),
    pub zoom: i32,
    pub pan: Option<(i32, i32)>,
    pub package: Vec<Command>,
    pub panel: [i32; 4],
    pub captured: bool,
    pub returned: bool,
    pub calls: String,
}

pub(super) fn numbers(s: &str) -> Vec<i32> {
    if s == "-" {
        return vec![];
    }
    s.split(',')
        .map(|n| n.parse().expect("a packet integer"))
        .collect()
}

fn parse(kind: &str, s: &[&str]) -> Answer {
    let [
        raw,
        whole,
        entry,
        action,
        exec,
        selected,
        building,
        xy,
        zoom,
        pan,
        bytes,
        panel,
        capture,
        stop,
        calls,
    ] = s
    else {
        panic!("bad key row {s:?}")
    };
    let (x, y) = xy.split_once(',').unwrap();
    let pan: [i32; 3] = numbers(pan).try_into().unwrap();
    let mut data = Vec::new();
    if *bytes != "-" {
        assert_eq!(bytes.len() % 2, 0);
        for i in (0..bytes.len()).step_by(2) {
            data.push(u8::from_str_radix(&bytes[i..i + 2], 16).unwrap());
        }
    }
    Answer {
        decided: kind == "p21-decided" || kind == "decided",
        raw: raw.parse().unwrap(),
        whole: whole.parse().unwrap(),
        entry: entry.parse().unwrap(),
        action: action.to_string(),
        exec: (*exec != "-").then(|| numbers(exec).try_into().unwrap()),
        selected: numbers(selected)
            .into_iter()
            .map(|n| i16::try_from(n).unwrap())
            .collect(),
        building: *building == "1",
        camera: (
            x.parse::<f32>().unwrap() as i32,
            y.parse::<f32>().unwrap() as i32,
        ),
        zoom: zoom.parse().unwrap(),
        pan: (pan[0] != 0).then_some((pan[1], pan[2])),
        package: rondata::commands::decode(&data)
            .unwrap_or_else(|e| panic!("packet {bytes}: {e:?}")),
        panel: numbers(panel).try_into().unwrap(),
        captured: *capture == "1",
        returned: *stop == "ok",
        calls: calls.to_string(),
    }
}

type Rows = BTreeMap<String, BTreeMap<String, Answer>>;

fn load() -> Rows {
    let path = std::env::var_os("RON_KEY_TABLE")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            PathBuf::from(std::env::var_os("HOME").expect("HOME"))
                .join("ron-data/window-keys/run1164-press.tsv")
        });
    let table = std::fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("{}: {e}. See tools/recomp/window_keys.py", path.display()));
    // Pin every byte, including unbound keys, dispatch traces and
    // the reason for any stop. Never silently accept an older probe.
    let digest = table.bytes().fold(0xcbf2_9ce4_8422_2325u64, |h, b| {
        (h ^ u64::from(b)).wrapping_mul(0x100_0000_01b3)
    });
    assert_eq!(
        digest,
        0x224c_b20d_3b23_597b,
        "regenerate {} using window_keys.py",
        path.display()
    );
    let mut rows = Rows::new();
    for line in table.lines() {
        let mut fields = line.split('\t');
        let kind = fields.next().unwrap();
        let name = fields.next().unwrap();
        let answer = parse(kind, &fields.collect::<Vec<_>>());
        assert!(
            rows.entry(kind.to_string())
                .or_default()
                .insert(name.to_string(), answer)
                .is_none(),
            "duplicate {kind} {name}"
        );
    }
    for state in ["live", "decided", "console"] {
        assert_eq!(rows[state].len(), 8 * 256);
        assert_eq!(rows[&format!("p21-{state}")].len(), 310);
    }
    assert_eq!(rows["p32"].len(), 299);
    assert_eq!(rows["extra"].len(), 4);
    assert_eq!(rows.len(), 8);
    rows
}

pub(super) fn answer(kind: &str, name: &str) -> &'static Answer {
    static TABLE: OnceLock<Rows> = OnceLock::new();
    TABLE.get_or_init(load)[kind]
        .get(name)
        .unwrap_or_else(|| panic!("missing {kind} {name}"))
}

pub(super) fn key(state: &str, raw: i32) -> &'static Answer {
    answer(state, &raw.to_string())
}

#[test]
fn every_message_has_its_original_route() {
    if super::install().is_none() {
        return;
    }
    for (state, stops) in [("live", 16), ("decided", 15), ("console", 14)] {
        let mut incomplete = 0;
        for bits in 0..8 {
            for vk in 0..256 {
                let raw = (bits << 16) | vk;
                let a = key(state, raw);
                assert_eq!(a.raw, raw);
                assert_eq!(a.whole >> 16, bits);
                assert!(a.calls.starts_with(&format!("window={},1 ", a.whole)));
                assert_eq!(a.whole, key("live", vk).whole | (bits << 16));
                incomplete += usize::from(!a.returned);
            }
        }
        assert_eq!(incomplete, stops);
        assert_eq!(
            (0..256).filter(|&vk| key(state, vk).whole != vk).count(),
            11
        );
    }
    for (raw, e, option) in [(0x6e, 255, 95), (0x2006e, 256, 110)] {
        let a = key("live", raw);
        assert!(a.returned && a.package.is_empty());
        assert_eq!((a.entry, a.exec), (e, Some([option, -1, 0])));
        assert_eq!(a.calls, key("live", a.whole).calls);
    }
}

/// Parked 5525a. Plain + and - give the same speed orders as the
/// main row. With ctrl and alt only the main row reaches Options::exec.
#[test]
fn the_message_distinguishes_keypad_operators() {
    if super::install().is_none() {
        return;
    }
    for (pad, top) in [(0x6b, 0xbb), (0x6d, 0xbd)] {
        let plain = key("live", pad);
        assert!(!plain.package.is_empty());
        assert_eq!(plain.package, key("live", top).package);
        for state in ["live", "decided"] {
            let a = key(state, pad | 0x60000);
            let b = key(state, top | 0x60000);
            assert!(a.returned && b.returned);
            assert_eq!((a.entry, a.exec), (-1, None));
            assert_eq!(b.exec, Some([-1, -1, 0]));
            assert!(b.calls.contains("sound=37 ") && !a.calls.contains("sound="));
        }
    }
}
