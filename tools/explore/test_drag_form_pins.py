"""`tools/recomp/drag_form.py` counts a row that parts from its pin (item
5489; the pass of 2026-12-20's reader C, C-9): the default mode's fifteen
rows exited 0 on any value, a run with no dump aside. The rows themselves
are the packet's, and the tool's own run holds them."""
from pathlib import Path
import sys
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / 'recomp'))
import drag_form  # noqa: E402


class DragFormPins(unittest.TestCase):
    def test_every_case_of_the_default_mode_has_its_pin(self):
        names = [c[0] for c in drag_form.form_cases(-1, 0)]
        self.assertEqual(len(names), 15)
        self.assertEqual(sorted(names), sorted(drag_form.FORM_ROWS))

    def test_a_changed_field_parts_and_so_does_a_case_with_no_pin(self):
        for name, pin in drag_form.FORM_ROWS.items():
            self.assertEqual(drag_form.parts(drag_form.FORM_ROWS, name, pin), '')
            for i, v in enumerate(pin):
                moved = (*pin[:i], v + 1 if isinstance(v, int) else v + '00', *pin[i + 1:])
                self.assertIn('parts from the pin', drag_form.parts(drag_form.FORM_ROWS, name, moved))
        self.assertIn('no pin', drag_form.parts(drag_form.FORM_ROWS, 'a_new_case', (0, 0, 0, '')))

    def test_the_pins_are_the_table_of_client_input_82_2(self):
        # `after` (form, dragging) and the release's (form, width), as the
        # section prints them, against the pinned package's own bytes.
        text = (Path(__file__).resolve().parents[2] / 'docs' / 'CLIENT_INPUT.md').read_text()
        table = text.split('### 82.2 ')[1].split('### 82.3 ')[0]
        rows = [[c.strip() for c in line.strip('|\n ').split('|')]
                for line in table.splitlines() if line.startswith('| ')][2:]
        self.assertEqual(len(rows), 15)
        for row, (name, (form, dragging, size, data)) in zip(rows, drag_form.FORM_ROWS.items()):
            with self.subTest(name=name):
                self.assertEqual(row[6], f'{form}, {dragging}')
                if size == 0:
                    self.assertEqual(row[7], '**nothing**')
                    continue
                tail = bytes.fromhex(data)
                self.assertEqual(len(tail), size)
                shown = [int(v) for v in row[7].split(' (')[0].split(', alone')[0].split(', ')]
                self.assertEqual(shown[1:], [tail[-3], tail[-2]])


if __name__ == '__main__':
    unittest.main()
