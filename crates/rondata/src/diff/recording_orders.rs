//! **The orders' files scored on state** (item 4884, `docs/RECGAME.md`
//! §9.5, DECISIONS 166 §4).
//!
//! Step 4 minted a file for each order a person gives, twenty-seven of them
//! under `~/ron-golden/recordings` (items 4149 to 4383), and the original
//! played each in lockstep with our walk: the draw stream and the dump's
//! records (`diff::minted`, the queue's `Recording:` line). None was taken
//! with the sums hook, so none was ever scored on the twelve state
//! checksums, the headline's counter (DECISIONS 132 §10). This module
//! declares the twenty-seven, each with the window its lockstep take
//! compared and the run that holds or will hold its sums, and scores every
//! taken one on every state of that window against a pin as found.
//!
//! **The declaration** ([`ORDERS`]) was committed before any take of this
//! item. Of the twenty-seven, one take held sums then: run1860, the
//! unqueue's (the pass of 2026-11-30). Three other takes of these files
//! hold sums on a packet's window only — run1603 (the rally, to 6,863),
//! run1615 and run1615b (the buildmask, to 6,868 and 6,872) — short of
//! their lockstep windows, so none is a file's take here.

/// One order file: the item that minted it, its name in
/// `item<item>-<name>-greatlakes-24000.rcx`, the run that played it in
/// lockstep (draws and records), the last frame that take compared, and
/// the run that takes its sums to that frame.
#[cfg(test)]
pub(crate) struct Orders {
    pub item: u32,
    pub name: &'static str,
    pub lockstep: u32,
    pub frames: i32,
    pub sums: u32,
}

#[cfg(test)]
impl Orders {
    pub(crate) fn file(&self) -> String {
        format!("item{}-{}-greatlakes-24000.rcx", self.item, self.name)
    }
}

/// **The declaration**: the twenty-seven, in item order. `frames` is the
/// lockstep take's own window (its receipt's `end_frame`); `sums` is
/// run1860 for the unqueue and run1862 to run1887, in order, for the rest.
#[cfg(test)]
pub(crate) const ORDERS: [Orders; 27] = [
    Orders {
        item: 4149,
        name: "clicked",
        lockstep: 1563,
        frames: 24000,
        sums: 1862,
    },
    Orders {
        item: 4179,
        name: "right-pressed",
        lockstep: 1568,
        frames: 300,
        sums: 1863,
    },
    Orders {
        item: 4180,
        name: "boxed",
        lockstep: 1569,
        frames: 300,
        sums: 1864,
    },
    Orders {
        item: 4194,
        name: "clicked-main-view",
        lockstep: 1572,
        frames: 300,
        sums: 1865,
    },
    Orders {
        item: 4195,
        name: "attacked",
        lockstep: 1571,
        frames: 6900,
        sums: 1866,
    },
    Orders {
        item: 4202,
        name: "followed",
        lockstep: 1573,
        frames: 6900,
        sums: 1867,
    },
    Orders {
        item: 4249,
        name: "gathered",
        lockstep: 1598,
        frames: 7000,
        sums: 1868,
    },
    Orders {
        item: 4250,
        name: "chatted",
        lockstep: 1599,
        frames: 7000,
        sums: 1869,
    },
    Orders {
        item: 4252,
        name: "paused",
        lockstep: 1601,
        frames: 7000,
        sums: 1870,
    },
    Orders {
        item: 4254,
        name: "rallied",
        lockstep: 1602,
        frames: 7000,
        sums: 1871,
    },
    Orders {
        item: 4259,
        name: "marketed",
        lockstep: 1604,
        frames: 7000,
        sums: 1872,
    },
    Orders {
        item: 4261,
        name: "city-gathered",
        lockstep: 1605,
        frames: 7000,
        sums: 1873,
    },
    Orders {
        item: 4265,
        name: "unqueued",
        lockstep: 1606,
        frames: 7000,
        sums: 1860,
    },
    Orders {
        item: 4267,
        name: "repeated",
        lockstep: 1607,
        frames: 7000,
        sums: 1874,
    },
    Orders {
        item: 4268,
        name: "renamed",
        lockstep: 1609,
        frames: 7000,
        sums: 1875,
    },
    Orders {
        item: 4270,
        name: "hotkeyed",
        lockstep: 1610,
        frames: 7000,
        sums: 1876,
    },
    Orders {
        item: 4273,
        name: "garrisoned",
        lockstep: 1613,
        frames: 7000,
        sums: 1877,
    },
    Orders {
        item: 4276,
        name: "buildmasked",
        lockstep: 1614,
        frames: 7000,
        sums: 1878,
    },
    Orders {
        item: 4280,
        name: "came-out",
        lockstep: 1616,
        frames: 7000,
        sums: 1879,
    },
    Orders {
        item: 4282,
        name: "stanced",
        lockstep: 1617,
        frames: 7000,
        sums: 1880,
    },
    Orders {
        item: 4283,
        name: "toggled",
        lockstep: 1618,
        frames: 7000,
        sums: 1881,
    },
    Orders {
        item: 4287,
        name: "disbanded",
        lockstep: 1623,
        frames: 7000,
        sums: 1882,
    },
    Orders {
        item: 4288,
        name: "auto-explored",
        lockstep: 1627,
        frames: 7500,
        sums: 1883,
    },
    Orders {
        item: 4352,
        name: "picked",
        lockstep: 1656,
        frames: 7500,
        sums: 1884,
    },
    Orders {
        item: 4361,
        name: "arms",
        lockstep: 1663,
        frames: 7500,
        sums: 1885,
    },
    Orders {
        item: 4363,
        name: "transport",
        lockstep: 1668,
        frames: 7500,
        sums: 1886,
    },
    Orders {
        item: 4383,
        name: "repair",
        lockstep: 1679,
        frames: 8500,
        sums: 1887,
    },
];

/// **The scores**, `ORDERS[k]` scored on its `sums` take to `frames`:
/// `None` until the original has played it with the hook. The found
/// column is pinned once and never re-pinned.
#[cfg(test)]
pub(crate) const SCORES_ORDERS: [Option<FirstScore>; 27] = [
    // clicked, run1862, as found 2026-11-30 on the follow's tree (`25d9e4e76`): 12 lines whole.
    Some(FirstScore {
        last: Some(24000),
        found: Score {
            states: 24001,
            agreed: [24001; 12],
            first: &[],
            over: None,
        },
        moved: None,
    }),
    // right-pressed, run1863, as found 2026-11-30: 12 lines whole.
    Some(FirstScore {
        last: Some(300),
        found: Score {
            states: 301,
            agreed: [301; 12],
            first: &[],
            over: None,
        },
        moved: None,
    }),
    // boxed, run1864, as found 2026-11-30: 12 lines whole.
    Some(FirstScore {
        last: Some(300),
        found: Score {
            states: 301,
            agreed: [301; 12],
            first: &[],
            over: None,
        },
        moved: None,
    }),
    // clicked-main-view, run1865, as found 2026-11-30: 12 lines whole.
    Some(FirstScore {
        last: Some(300),
        found: Score {
            states: 301,
            agreed: [301; 12],
            first: &[],
            over: None,
        },
        moved: None,
    }),
    // attacked, run1866, as found 2026-11-30: 12 lines whole.
    Some(FirstScore {
        last: Some(6900),
        found: Score {
            states: 6901,
            agreed: [6901; 12],
            first: &[],
            over: None,
        },
        moved: None,
    }),
    // followed, run1867, as found 2026-11-30: 11 lines whole; units 6,705 of 6,901, first 6705.
    Some(FirstScore {
        last: Some(6900),
        found: Score {
            states: 6901,
            agreed: [
                6705, 6901, 6901, 6901, 6901, 6901, 6901, 6901, 6901, 6901, 6901, 6901,
            ],
            first: &[("units", (6705, Some(1028969065), 3742880379))],
            over: None,
        },
        // Moved by item 4884 (`FollowOrder::walk_data@00486b50`'s three
        // ranges, own `oxx/whose/uid2`, the flags byte, then the target:
        // run1861 on 6705, units record 0, slot 0's Scout `0/0` following
        // `1/0`, theirs `00 00 00 00 01 00 00 00 06 00`, `04`, the same
        // ten, ours none; now 0 ranges differ on 6703..=6706): units
        // 6,705 -> 6901, whole; the file is whole.
        moved: Some(Score {
            states: 6901,
            agreed: [6901; 12],
            first: &[],
            over: None,
        }),
    }),
    // gathered, run1868, as found 2026-11-30 on the follow's tree (`25d9e4e76`): 12 lines whole.
    Some(FirstScore {
        last: Some(7000),
        found: Score {
            states: 7001,
            agreed: [7001; 12],
            first: &[],
            over: None,
        },
        moved: None,
    }),
    // chatted, run1869, as found 2026-11-30 on the follow's tree (`25d9e4e76`): 12 lines whole.
    Some(FirstScore {
        last: Some(7000),
        found: Score {
            states: 7001,
            agreed: [7001; 12],
            first: &[],
            over: None,
        },
        moved: None,
    }),
    // paused, run1870, as found 2026-11-30 on the follow's tree (`25d9e4e76`): 12 lines whole.
    Some(FirstScore {
        last: Some(7000),
        found: Score {
            states: 7001,
            agreed: [7001; 12],
            first: &[],
            over: None,
        },
        moved: None,
    }),
    // rallied, run1871, as found 2026-11-30 on the follow's tree (`25d9e4e76`): 12 lines whole.
    Some(FirstScore {
        last: Some(7000),
        found: Score {
            states: 7001,
            agreed: [7001; 12],
            first: &[],
            over: None,
        },
        moved: None,
    }),
    // marketed, run1872, as found 2026-11-30 on the follow's tree (`25d9e4e76`): 12 lines whole.
    Some(FirstScore {
        last: Some(7000),
        found: Score {
            states: 7001,
            agreed: [7001; 12],
            first: &[],
            over: None,
        },
        moved: None,
    }),
    // city-gathered, run1873, as found 2026-11-30 on the follow's tree (`25d9e4e76`): 12 lines whole.
    Some(FirstScore {
        last: Some(7000),
        found: Score {
            states: 7001,
            agreed: [7001; 12],
            first: &[],
            over: None,
        },
        moved: None,
    }),
    // unqueued, run1860 (the pass of 2026-11-30), as found: 11 lines whole;
    // units 6,705 of 7,001, first 6705 (run1861's ranges: theirs' unit
    // record 0 holds three ranges of `FollowOrder::walk_data@00486b50`).
    Some(FirstScore {
        last: Some(7000),
        found: Score {
            states: 7001,
            agreed: [
                6705, 7001, 7001, 7001, 7001, 7001, 7001, 7001, 7001, 7001, 7001, 7001,
            ],
            first: &[("units", (6705, Some(1028969065), 3742880379))],
            over: None,
        },
        // Moved by item 4884 (`FollowOrder::walk_data@00486b50`'s three
        // ranges, own `oxx/whose/uid2`, the flags byte, then the target:
        // run1861 on 6705, units record 0, slot 0's Scout `0/0` following
        // `1/0`, theirs `00 00 00 00 01 00 00 00 06 00`, `04`, the same
        // ten, ours none; now 0 ranges differ on 6703..=6706): units
        // 6,705 -> 7001, whole; the file is whole.
        moved: Some(Score {
            states: 7001,
            agreed: [7001; 12],
            first: &[],
            over: None,
        }),
    }),
    // repeated, run1874, as found 2026-11-30 on the follow's tree (`25d9e4e76`): 12 lines whole.
    Some(FirstScore {
        last: Some(7000),
        found: Score {
            states: 7001,
            agreed: [7001; 12],
            first: &[],
            over: None,
        },
        moved: None,
    }),
    // renamed, run1875, as found 2026-11-30 on the follow's tree (`25d9e4e76`): 12 lines whole.
    Some(FirstScore {
        last: Some(7000),
        found: Score {
            states: 7001,
            agreed: [7001; 12],
            first: &[],
            over: None,
        },
        moved: None,
    }),
    // hotkeyed, run1876, as found 2026-11-30 on the follow's tree (`25d9e4e76`): 12 lines whole.
    Some(FirstScore {
        last: Some(7000),
        found: Score {
            states: 7001,
            agreed: [7001; 12],
            first: &[],
            over: None,
        },
        moved: None,
    }),
    // garrisoned, run1877, as found 2026-11-30 on the follow's tree (`25d9e4e76`): 12 lines whole.
    Some(FirstScore {
        last: Some(7000),
        found: Score {
            states: 7001,
            agreed: [7001; 12],
            first: &[],
            over: None,
        },
        moved: None,
    }),
    // buildmasked, run1878, as found 2026-11-30 on the follow's tree (`25d9e4e76`): 12 lines whole.
    Some(FirstScore {
        last: Some(7000),
        found: Score {
            states: 7001,
            agreed: [7001; 12],
            first: &[],
            over: None,
        },
        moved: None,
    }),
    // came-out, run1879, as found 2026-11-30 on the follow's tree (`25d9e4e76`): 12 lines whole.
    Some(FirstScore {
        last: Some(7000),
        found: Score {
            states: 7001,
            agreed: [7001; 12],
            first: &[],
            over: None,
        },
        moved: None,
    }),
    // stanced, run1880, as found 2026-11-30 on the follow's tree (`25d9e4e76`): 12 lines whole.
    Some(FirstScore {
        last: Some(7000),
        found: Score {
            states: 7001,
            agreed: [7001; 12],
            first: &[],
            over: None,
        },
        moved: None,
    }),
    // toggled, run1881, as found 2026-11-30 on the follow's tree (`25d9e4e76`): 12 lines whole.
    Some(FirstScore {
        last: Some(7000),
        found: Score {
            states: 7001,
            agreed: [7001; 12],
            first: &[],
            over: None,
        },
        moved: None,
    }),
    // disbanded, run1882, as found 2026-11-30 on the follow's tree (`25d9e4e76`): 12 lines whole.
    Some(FirstScore {
        last: Some(7000),
        found: Score {
            states: 7001,
            agreed: [7001; 12],
            first: &[],
            over: None,
        },
        moved: None,
    }),
    // auto-explored, run1883, as found 2026-11-30 on the follow's tree (`25d9e4e76`): 12 lines whole.
    Some(FirstScore {
        last: Some(7500),
        found: Score {
            states: 7501,
            agreed: [7501; 12],
            first: &[],
            over: None,
        },
        moved: None,
    }),
    // picked, run1884, as found 2026-11-30 on the follow's tree (`25d9e4e76`): 12 lines whole.
    Some(FirstScore {
        last: Some(7500),
        found: Score {
            states: 7501,
            agreed: [7501; 12],
            first: &[],
            over: None,
        },
        moved: None,
    }),
    // arms, run1885, as found 2026-11-30 on the follow's tree (`25d9e4e76`): 11 lines whole; groups 6,861 of 7,501, first 6861.
    Some(FirstScore {
        last: Some(7500),
        found: Score {
            states: 7501,
            agreed: [
                7501, 7501, 7501, 7501, 7501, 6861, 7501, 7501, 7501, 7501, 7501, 7501,
            ],
            first: &[("groups", (6861, Some(3113745966), 2877554213))],
            over: None,
        },
        // Item 4904: the Move pick's ground order on 6860 names `form` 0
        // and `width` 50, and `action_move_near:346`–`357` takes them
        // (run1888, groups range 21, record 3 on 6861: `form` ours 9,
        // original 0; now 0 ranges differ on 6858..=7500): groups 6,861 ->
        // 7,501, whole; the file is whole.
        moved: Some(Score {
            states: 7501,
            agreed: [7501; 12],
            first: &[],
            over: None,
        }),
    }),
    // transport, run1886, as found 2026-11-30 on the follow's tree (`25d9e4e76`): 11 lines whole; groups 6,861 of 7,501, first 6861.
    Some(FirstScore {
        last: Some(7500),
        found: Score {
            states: 7501,
            agreed: [
                7501, 7501, 7501, 7501, 7501, 6861, 7501, 7501, 7501, 7501, 7501, 7501,
            ],
            first: &[("groups", (6861, Some(3113745966), 2877554213))],
            over: None,
        },
        // Item 4904: the Move pick's ground order on 6860 names `form` 0
        // and `width` 50, and `action_move_near:346`–`357` takes them
        // (run1888, groups range 21, record 3 on 6861: `form` ours 9,
        // original 0; now 0 ranges differ on 6858..=7500): groups 6,861 ->
        // 7,501, whole; the file is whole.
        moved: Some(Score {
            states: 7501,
            agreed: [7501; 12],
            first: &[],
            over: None,
        }),
    }),
    // repair, run1887, as found 2026-11-30 on the follow's tree (`25d9e4e76`): 11 lines whole; groups 6,861 of 8,501, first 6861.
    Some(FirstScore {
        last: Some(8500),
        found: Score {
            states: 8501,
            agreed: [
                8501, 8501, 8501, 8501, 8501, 6861, 8501, 8501, 8501, 8501, 8501, 8501,
            ],
            first: &[("groups", (6861, Some(3113745966), 2877554213))],
            over: None,
        },
        // Item 4904: the arms prefix's `form` leaf built (above), groups
        // 6,861 -> 6,922; next parting groups on 6921, the frame after
        // `WOUND_FRAME`'s `play` 1 attack on the Capital, ours 1691220820
        // against 2342517245.
        //
        // Item 4906 (run1914, the repair file's groups ranges to 8,500):
        // record 65, who=1 army 1's slot, read `num` 3, `stamp` 6079 on
        // 6921 where the original's reads `num` 0, `stamp` 6920 — a second
        // copy of the slot (a `Pushed` entry beside the army's group) kept
        // the three Bowmen the attack's push killed out of the army's. Built
        // as one record per slot through the join, the kill, the push onto
        // the emptied slot (6994: `stamp` 6993), `get_army`'s link test
        // (6995: `role` 1379328, `speed` 26) and `send_here`'s relink
        // (7163: `army` 1); 0 ranges differ on 6000..=8500. Groups 6,922 ->
        // 8,501, whole; the file is whole.
        moved: Some(Score {
            states: 8501,
            agreed: [8501; 12],
            first: &[],
            over: None,
        }),
    }),
];

/// **Orders parity: whole of taken** — the files whole on every line and
/// state of their window, and the files taken with the sums hook.
#[cfg(test)]
/// Item 5266: (27, 27) → (28, 28), the fought game (run2470) whole.
pub(crate) const ORDERS_LINE: (usize, usize) = (28, 28);

#[cfg(test)]
use super::held_out::{First, FirstScore, Score, held_verdict, whole_now};

/// The line as the handoff prints it.
#[cfg(test)]
pub(crate) fn orders_line() -> String {
    let (whole, taken) = orders_counts();
    format!(
        "Orders parity: {whole} of {taken} taken whole, of {}",
        ORDERS.len() + 1
    )
}

/// **The files whole and taken**: step 4's twenty-seven and, since item
/// 5266, the fought game (`held_fought`, a person's army against a
/// computer), the twenty-eighth.
#[cfg(test)]
pub(crate) fn orders_counts() -> (usize, usize) {
    let pins = || {
        SCORES_ORDERS
            .iter()
            .chain(std::iter::once(&super::held_fought::FOUGHT_SCORE))
            .flatten()
    };
    (pins().filter(|p| whole_now(p)).count(), pins().count())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::{Path, PathBuf};

    fn home() -> PathBuf {
        PathBuf::from(std::env::var("HOME").unwrap_or_default())
    }

    /// A run's map directory: `ron-golden/run<N>/map-*`.
    fn map_dir(run: u32) -> Option<PathBuf> {
        let dir = home().join(format!("ron-golden/run{run}"));
        std::fs::read_dir(&dir)
            .ok()?
            .filter_map(Result::ok)
            .map(|e| e.path())
            .find(|p| {
                p.file_name()
                    .is_some_and(|n| n.to_string_lossy().starts_with("map-"))
            })
    }

    fn receipt(map: &Path) -> Option<serde_json::Value> {
        serde_json::from_slice(&std::fs::read(map.join("receipt.json")).ok()?).ok()
    }

    /// **The declaration is the twenty-seven step 4 played** (item 4884):
    /// every `item4NNN-*-greatlakes-24000.rcx` under the recordings from
    /// item 4149 to 4383 is a row, once; each row's lockstep take played
    /// that file, its bytes (`recording.sha256`) and its window
    /// (`end_frame`, the last state compared). Seen red with the rally's
    /// window bent to 6,999.
    #[test]
    fn the_orders_declaration_is_the_twenty_seven_step_4_played() {
        let dir = home().join("ron-golden/recordings");
        let Ok(list) = std::fs::read_dir(&dir) else {
            eprintln!("skipping: no {}", dir.display());
            return;
        };
        let mut on_disk: Vec<String> = list
            .filter_map(Result::ok)
            .map(|e| e.file_name().to_string_lossy().into_owned())
            .filter(|n| {
                n.ends_with("-greatlakes-24000.rcx")
                    && n.strip_prefix("item")
                        .and_then(|r| r.get(..4))
                        .and_then(|i| i.parse::<u32>().ok())
                        .is_some_and(|i| (4149..=4383).contains(&i))
            })
            .collect();
        on_disk.sort();
        let mut declared: Vec<String> = ORDERS.iter().map(Orders::file).collect();
        declared.sort();
        assert_eq!(declared, on_disk, "the declaration against the disk");
        let mut sums: Vec<u32> = ORDERS.iter().map(|o| o.sums).collect();
        sums.sort_unstable();
        sums.dedup();
        assert_eq!(sums.len(), ORDERS.len(), "one sums run a file");
        for o in &ORDERS {
            use sha2::Digest;
            let Some(map) = map_dir(o.lockstep) else {
                eprintln!("skipping: run{} is not on disk", o.lockstep);
                continue;
            };
            let r = receipt(&map).expect("the lockstep take's receipt");
            let path = r["recording"]["path"].as_str().unwrap_or_default();
            assert!(path.ends_with(&o.file()), "run{}: {path}", o.lockstep);
            assert_eq!(
                r["end_frame"].as_i64(),
                Some(i64::from(o.frames)),
                "run{}'s window",
                o.lockstep
            );
            let bytes = std::fs::read(dir.join(o.file())).expect("the file");
            assert_eq!(
                r["recording"]["sha256"].as_str(),
                Some(format!("{:x}", sha2::Sha256::digest(bytes)).as_str()),
                "run{}'s bytes",
                o.lockstep
            );
        }
    }

    /// **The orders' files score as pinned** (item 4884): each file whose
    /// sums run is on disk, scored by `checksum::playback` on every state
    /// to its window, against [`SCORES_ORDERS`]. A file whose sums run has
    /// no receipt is untaken and skips; a taken one with no pin fails and
    /// prints the score to pin. What fails is what the held-out pins hold
    /// ([`held_verdict`]): the whole lines and the first parting.
    #[test]
    fn the_orders_recordings_score_as_pinned() {
        let Some(inst) = crate::testenv::install() else {
            return;
        };
        let mut wrong = Vec::new();
        for (k, o) in ORDERS.iter().enumerate() {
            let pin = &SCORES_ORDERS[k];
            let map = map_dir(o.sums);
            // A take is its map's receipt with `success`: run1863's first
            // try played its 300 frames and its restore refused on its own
            // game still closing, `success: false` beside a 9 MB trace.
            let done = map
                .as_ref()
                .and_then(|m| receipt(m))
                .is_some_and(|r| r["success"] == true);
            if pin.is_none() && !done {
                eprintln!(
                    "skipping: {} has no finished sums take (run{})",
                    o.name, o.sums
                );
                continue;
            }
            let map = map.unwrap_or_else(|| home().join(format!("ron-golden/run{}/map-0", o.sums)));
            let rcx = crate::testenv::experiment(&home().join("ron-golden/recordings"), &o.file());
            let take = crate::testenv::experiment(&map, "rontrace.log");
            let (Some(rcx), Some(take)) = (rcx, take) else {
                wrong.push(format!(
                    "{} run{}: the file or the take is missing",
                    o.name, o.sums
                ));
                continue;
            };
            let score = match crate::checksum::playback::compare_until(
                inst.root(),
                &rcx,
                &take,
                Some(o.frames),
            ) {
                Ok(s) => s,
                Err(e) => {
                    wrong.push(format!("{} run{}: not scored: {e}", o.name, o.sums));
                    continue;
                }
            };
            let first: Vec<First> = crate::checksum::CHECKSUM_LINES
                .iter()
                .zip(&score.first)
                .filter_map(|(l, f)| f.map(|f| (l.0, f)))
                .collect();
            eprintln!(
                "ORDERS {} run{}: states {} agreed {:?} first {first:?} over {:?}",
                o.name, o.sums, score.states, score.agreed, score.over
            );
            for (line, d) in crate::checksum::CHECKSUM_LINES.iter().zip(&score.details) {
                if let Some(d) = d {
                    eprintln!("  {}: {d}", line.0);
                }
            }
            let Some(pin) = pin else {
                wrong.push(format!(
                    "{} run{}: taken and SCORES_ORDERS[{k}] is unpinned",
                    o.name, o.sums
                ));
                continue;
            };
            let want: Score = pin.moved.unwrap_or(pin.found);
            let got = (score.states, score.agreed, first, score.over);
            let (fails, drift) = held_verdict(&want, &got);
            for d in &drift {
                eprintln!(
                    "ORDERS DRIFT {} run{}: {d} (printed, not held)",
                    o.name, o.sums
                );
            }
            if !fails.is_empty() {
                wrong.push(format!(
                    "{} run{}: {}; got {got:?}",
                    o.name,
                    o.sums,
                    fails.join("; ")
                ));
            }
        }
        assert!(
            wrong.is_empty(),
            "the orders' files against their pins:\n{}",
            wrong.join("\n")
        );
    }

    /// The line, from the pins alone.
    #[test]
    fn the_orders_line_reads_as_pinned() {
        eprintln!("{}", orders_line());
        assert_eq!(orders_counts(), ORDERS_LINE, "ORDERS_LINE");
    }
}
