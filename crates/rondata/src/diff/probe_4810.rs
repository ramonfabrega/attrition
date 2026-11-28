//! Item 4810's probe: units' order queues on row 48 (run1848) over a window,
//! printed when they change. Reverted whole before landing.

#[test]
fn probe_4810() {
    let Ok(spec) = std::env::var("RON_PROBE_4810") else {
        return;
    };
    let (lo, hi) = spec.split_once('-').expect("lo-hi");
    let (lo, hi): (i64, i64) = (lo.parse().unwrap(), hi.parse().unwrap());
    let Some(inst) = crate::testenv::install() else {
        return;
    };
    let loaded = crate::load::load(&inst).expect("the install loads");
    let b = &super::held_out::SEVENTH;
    let (Some(rcx), _) = super::held_out::tests::paths(b, 2) else {
        eprintln!("no recording");
        return;
    };
    let rec = crate::recgame::read(&rcx.to_string_lossy()).expect("the file");
    let mut built = crate::checksum::playback::recording_start(&loaded, &rec);
    let mut stream = crate::input::Stream::pump(&rec);
    let watch: Vec<(u8, i16)> = std::env::var("RON_PROBE_4810_UNITS")
        .unwrap_or_default()
        .split(',')
        .filter_map(|s| {
            let (w, o) = s.split_once('/')?;
            Some((w.parse().ok()?, o.parse().ok()?))
        })
        .collect();
    let full: Vec<i64> = std::env::var("RON_PROBE_4810_FULL")
        .unwrap_or_default()
        .split(',')
        .filter_map(|s| s.parse().ok())
        .collect();
    let mut last = vec![String::new(); watch.len()];
    while built.sim.frame <= hi {
        let f = built.sim.frame;
        if f >= lo {
            let s = &built.sim;
            for (k, &(w, o)) in watch.iter().enumerate() {
                let now = match s.unit_by_o(w, o) {
                    Some(u) => {
                        let x = &s.units[u];
                        format!(
                            "alive {} health {} uid {} TI {} pos ({},{}) orders {:?}",
                            x.alive(),
                            x.health,
                            x.uid,
                            x.ty.map_or(0, |t| s.tables.unit_types[t].type_index),
                            x.pos.x,
                            x.pos.y,
                            x.orders
                        )
                    }
                    None => "absent".into(),
                };
                if now != last[k] {
                    eprintln!("f{f} {w}/{o} {now}");
                    last[k] = now;
                }
                if full.contains(&f)
                    && let Some(u) = s.unit_by_o(w, o)
                {
                    crate::diff::harness::debug_unit(&built, &s.units[u], f);
                }
            }
        }
        stream.apply(built.sim.frame as i32, &mut built);
        built.sim.command().tick();
    }
}
