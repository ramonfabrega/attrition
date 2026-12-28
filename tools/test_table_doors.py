#!/usr/bin/env python3
"""The lister of the tests that read a kept table past the fixture door."""
from pathlib import Path
import sys
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parent))
import table_doors as doors  # noqa: E402

SOURCES = {
    'crates/sim/src/a/tests.rs': '''
/// Off git (`~/ron-data/lab-experiments/2000-01-01-item-1/
/// sweeps/`).
#[test]
fn by_a_variable() {
    let Ok(dir) = std::env::var("RON_RELEASE_TABLE_1") else {
        return;
    };
}

fn grid() -> Option<String> {
    std::fs::read_to_string(home().join("ron-data/grid/run1.tsv")).ok()
}

#[test]
fn through_a_helper() {
    let Some(g) = grid() else { return };
}

#[test]
fn by_a_door() {
    let Some(t) = crate::testenv::experiment(&lab, "ron-data/grid/run1.tsv") else { return };
}

/// It names `~/ron-data/grid/run1.tsv` and reads nothing.
#[test]
fn a_comment_reads_nothing() {
    // home().join("ron-data/grid/run1.tsv")
    let _ = std::env::var("RON_INSTALL");
}
''',
    'crates/sim/src/b.rs': '''
mod tests {
    #[test]
    fn by_another_module() {
        let g = super::a::grid();
    }
    #[test]
    fn a_name_alike_elsewhere() {
        let g = grid();
    }
}
''',
}


class TableDoors(unittest.TestCase):
    def test_a_test_is_listed_by_its_own_read_or_a_helper_s(self):
        rows = {t.name: (sorted(r.name for r in rs), t.doc_paths) for t, rs in doors.listed(SOURCES)}
        self.assertEqual(rows, {
            'by_a_variable': (['by_a_variable'], ['ron-data/lab-experiments/2000-01-01-item-1/sweeps/']),
            'through_a_helper': (['grid'], []),
            'by_another_module': (['grid'], []),
        })

    def test_the_table_a_helper_opens_is_named(self):
        test, readers = next(r for r in doors.listed(SOURCES) if r[0].name == 'through_a_helper')
        self.assertEqual(doors.tables(test, readers), [doors.HOME / 'ron-data/grid/run1.tsv'])

    def test_the_simulation_reads_no_table_past_the_door(self):
        """Its 79 went behind `crates/rondata/src/diff/pivot_tables` (item 5721);
        a new oracle test of `sim`'s goes there too, or the gate skips it in silence."""
        self.assertEqual([t.name for t, _ in doors.listed(doors.sources('sim'))], [])


if __name__ == '__main__':
    unittest.main()
