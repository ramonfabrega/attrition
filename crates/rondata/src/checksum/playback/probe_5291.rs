//! Item 5291's probe, behind `RON_PROBE_5291`; reverted whole.
use std::path::PathBuf;

#[test]
fn probe_5291() {
    let Ok(spec) = std::env::var("RON_PROBE_5291") else {
        return;
    };
    let (lo, hi) = spec.split_once('-').expect("lo-hi");
    let (lo, hi): (i64, i64) = (lo.parse().unwrap(), hi.parse().unwrap());
    let home = PathBuf::from(std::env::var("HOME").unwrap());
    let rec = crate::recgame::read(
        &home
            .join("ron-golden/recordings/item5272-row021-24000.rcx")
            .to_string_lossy(),
    )
    .unwrap();
    for p in &rec.packages {
        if (lo - 600..=hi).contains(&i64::from(p.frame)) {
            eprintln!(
                "package f{} play {} {:?}",
                p.frame,
                p.play,
                crate::commands::decode(&p.data)
            );
        }
    }
    let inst = crate::Install::new(&home.join("code/fun/attrition/game"));
    let loaded = crate::load::load(&inst).unwrap();
    let mut built = super::recording_start(&loaded, &rec);
    let mut stream = crate::input::Stream::pump(&rec);
    while built.sim.frame < hi {
        stream.apply(built.sim.frame as i32, &mut built);
        built.sim.command().tick();
        if built.sim.frame >= lo {
            crate::diff::harness::debug_watch(&built, built.sim.frame);
        }
    }
}
