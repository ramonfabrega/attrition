//! **Our walk's coverage** (item 5009, `docs/RECGAME.md` §23; DECISIONS 172
//! §4): the sim's lines the headline's whole games execute. A measure; it
//! builds no rule. `tools/walk_coverage.py` builds this crate's lib tests
//! under `-C instrument-coverage` in a target directory of its own, runs the
//! eighteen tests that walk the 88 games (each asserting its game against
//! the plain walk's pin, so an instrumented walk that parts stops the
//! measure), merges the profiles and writes `report.json` over
//! `crates/sim/src`; the sim is a dependency there, so its `#[cfg(test)]`
//! code is not counted. The pin below is read off that report.

#[cfg(test)]
mod tests {
    /// `(lines executed, lines that can be)` over `crates/sim/src` less its
    /// tests, by the 88 whole games' walks (`llvm-cov`'s line count, the
    /// lcov `DA` rows). Minted by item 5009.
    const WALK_COVERAGE: (u64, u64) = (79682, 95756);

    /// `(functions with a line, of them entered by a walk)`: a function is
    /// a body `llvm-cov` maps whose opening `fn` the source names; closures
    /// fold into the function around them. Minted by item 5009.
    const WALK_FUNCTIONS: (u64, u64) = (8549, 7437);

    fn n(v: &serde_json::Value, k: &str) -> u64 {
        v[k].as_u64()
            .unwrap_or_else(|| panic!("report.json has no `{k}`"))
    }

    /// **The walks' coverage is as pinned.** Ignored: it reads the report
    /// `tools/walk_coverage.py` writes (`RON_WALK_COVERAGE`), which the
    /// tool runs this on; a pass re-pins it when a landing moves a line.
    /// The per-file rows sum to the count and the classes to the lines no
    /// walk runs, so a report whose totals were not read off its own rows
    /// fails here.
    #[test]
    #[ignore = "reads tools/walk_coverage.py's report; run by the tool"]
    fn our_walk_s_coverage_is_as_pinned() {
        let path = std::env::var("RON_WALK_COVERAGE")
            .expect("RON_WALK_COVERAGE: the report.json tools/walk_coverage.py wrote");
        let text = std::fs::read_to_string(&path).expect("the report");
        let r: serde_json::Value = serde_json::from_str(&text).expect("the report's JSON");
        let got = (n(&r, "executed"), n(&r, "of"));
        let fns = (n(&r, "functions"), n(&r, "functions_entered"));
        let rows = r["by_file"].as_object().expect("by_file");
        let summed = rows.values().fold((0, 0), |(a, b), v| {
            (a + v[0].as_u64().unwrap(), b + v[1].as_u64().unwrap())
        });
        assert_eq!(summed, got, "the files' rows sum to the count");
        let missed = r["missed"].as_array().expect("missed");
        let never = missed.iter().filter(|e| e["entered"] == false).count();
        let classes = r["classes"].as_object().expect("classes");
        let by_class: u64 = classes.values().map(|v| v[1].as_u64().unwrap()).sum();
        assert_eq!(
            by_class,
            got.1 - got.0,
            "the classes hold every line no walk runs"
        );
        let classes: Vec<String> = classes
            .iter()
            .map(|(k, v)| format!("{k} {}, {}", v[0], v[1]))
            .collect();
        println!(
            "WALK COVERAGE: {} of {} lines · functions entered {} of {} · \
             {} functions with a line no walk runs, {never} never entered · by class {}",
            got.0,
            got.1,
            fns.1,
            fns.0,
            missed.len(),
            classes.join(" · ")
        );
        assert_eq!(got, WALK_COVERAGE, "WALK_COVERAGE (lines executed, of)");
        assert_eq!(fns, WALK_FUNCTIONS, "WALK_FUNCTIONS (functions, entered)");
    }
}
