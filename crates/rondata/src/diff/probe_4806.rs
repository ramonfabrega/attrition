//! Item 4806's probe: building 2/2068's garrison on run1848 over a window.
//! Reverted whole before landing.

#[test]
fn probe_4806() {
    let Ok(spec) = std::env::var("RON_PROBE_4806") else {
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
    let watch: Vec<(u8, i16)> = std::env::var("RON_PROBE_4806_UNITS")
        .unwrap_or_default()
        .split(',')
        .filter_map(|s| {
            let (w, o) = s.split_once('/')?;
            Some((w.parse().ok()?, o.parse().ok()?))
        })
        .collect();
    let mut last = String::new();
    while built.sim.frame <= hi {
        let f = built.sim.frame;
        if f >= lo {
            let s = &built.sim;
            if let Some(bi) = s.building_by_o(2, 2068) {
                let bd = &s.buildings[bi];
                let g: Vec<String> = bd
                    .garrison
                    .iter()
                    .map(|&u| {
                        let x = &s.units[u];
                        let name = x.ty.map_or("?", |t| loaded.unit_names[t].as_str());
                        format!(
                            "{}/{} TI {} {} alive {} health {}",
                            x.owner,
                            x.index,
                            x.ty.map_or(0, |t| s.tables.unit_types[t].type_index),
                            name,
                            x.alive(),
                            x.health
                        )
                    })
                    .collect();
                let now = format!("{g:?}");
                if now != last {
                    eprintln!("f{f} 2/2068 garrison {now}");
                    last = now;
                }
            }
            for &(w, o) in &watch {
                match s.unit_by_o(w, o) {
                    Some(u) => {
                        let x = &s.units[u];
                        eprintln!("f{f} {w}/{o} inside {:?} health {}", x.inside, x.health);
                        crate::diff::harness::debug_unit(&built, x, f);
                    }
                    None => eprintln!("f{f} {w}/{o} absent"),
                }
            }
        }
        stream.apply(built.sim.frame as i32, &mut built);
        built.sim.command().tick();
    }
}
