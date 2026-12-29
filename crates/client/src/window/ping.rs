//! **The armed ping's press** (item 5592, `docs/CLIENT_INPUT.md` §138.3):
//! `OPTION_PING` under the left button, on the minimap (run) and on the main
//! view (read). The press opens a line of points, the moves add to it, and
//! the release gives the order at the point let go: a `ping` under three
//! points kept. With three or more the original writes a `spline`, which
//! ours does not send (parked 5592a) and says so.
use super::*;

/// `PingSplineGenerator`'s `max_too_close_dist_sq`: 143 off the last point
/// is dropped and 144 kept (run).
const APART: i64 = 144 * 144;

/// Under this many points kept the release is a `ping`
/// (`Options::picked_spot@00721c40` :344).
const SPLINE: u32 = 3;

/// `MiscAccess::ping_spline_gen`'s points, and whether the minimap's
/// `dragging` is 4. The main view's is [`App`]'s own `dragging`.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Ping {
    kept: u32,
    last: Option<(i32, i32)>,
    /// `WorldMap::dragging` 4.
    on_map: bool,
}

/// A point held to the map, `0` to one short of its far side.
fn held((x, y): (i32, i32), (w, h): (i32, i32)) -> (i32, i32) {
    (x.clamp(0, w - 1), y.clamp(0, h - 1))
}

impl Ping {
    /// **`PingSplineGenerator::add_coord@009103a0`**, but for the halving
    /// past `max_control_points`, which leaves more than [`SPLINE`].
    fn add(&mut self, at: (i32, i32), extent: (i32, i32)) {
        let at = held(at, extent);
        let far = self.last.is_none_or(|l| {
            let (dx, dy) = (i64::from(l.0 - at.0), i64::from(l.1 - at.1));
            dx * dx + dy * dy >= APART
        });
        if far {
            self.kept += 1;
            self.last = Some(at);
        }
    }
}

impl App {
    fn ping_armed(&self) -> bool {
        self.input.picking == Some(input::OPTION_PING)
    }

    /// The world's extent, off the simulation's own cells.
    fn world_extent(&self) -> (i32, i32) {
        let (w, h) = self.world.runner.sim().world.tile_dims();
        (w * 0xc0, h * 0xc0)
    }

    /// The ground under a pixel of the main view.
    fn ping_ground(&mut self, (x, y): (i32, i32)) -> Option<(i32, i32)> {
        self.under_view(|_, view| input::ground_at(view, x, y))
            .map(|p| (p.x, p.y))
    }

    /// `WorldMap::on_left_down@008c79b0` :16-:27: whether the press opened
    /// the ping's line. A `dragging` still 4, whose release another window
    /// took, does not open one again.
    pub(super) fn ping_map_down(&mut self, at: (i32, i32)) -> bool {
        if !self.ping_armed() || self.ping.on_map {
            return false;
        }
        let extent = self.world_extent();
        let point = self.minimap_at(at);
        (self.ping.kept, self.ping.last, self.ping.on_map) = (0, None, true);
        if let Some(point) = point {
            self.ping.add(point, extent);
        }
        true
    }

    /// Whether a left press on the main view opens the ping's line.
    pub(super) fn ping_opens(&self) -> bool {
        self.ping_armed() && self.dragging != 4
    }

    /// `Console::down@007cd8f0` :40-:62, the main view's: `dragging` 4,
    /// whatever it was.
    pub(super) fn ping_view_down(&mut self, at: (i32, i32)) -> bool {
        if !self.ping_opens() {
            return false;
        }
        let extent = self.world_extent();
        let point = self.ping_ground(at);
        (self.ping.kept, self.ping.last, self.dragging) = (0, None, 4);
        if let Some(point) = point {
            self.ping.add(point, extent);
        }
        true
    }

    /// A move `win` takes: `WorldMap::on_mouse_move@008c6f00` with the pick
    /// still armed, `Console::on_mouse_move@007cef20` :111 whatever it is.
    pub(super) fn ping_moved(&mut self, win: MouseWindow, at: (i32, i32)) {
        let point = match win {
            MouseWindow::Minimap if self.ping.on_map && self.ping_armed() => self.minimap_at(at),
            MouseWindow::Console if self.dragging == 4 => self.ping_ground(at),
            _ => None,
        };
        if let Some(point) = point {
            let extent = self.world_extent();
            self.ping.add(point, extent);
        }
    }

    /// `WorldMap::dragging` written 1 by the right press: the left's release
    /// is not the ping's (item 5640, §146.2).
    pub(super) fn ping_map_lost(&mut self) {
        self.ping.on_map = false;
    }

    /// `WorldMap::on_left_up@008c7b40` :46-:57: the pick at the point let
    /// go, on the map alone; off it the pick stands. `dragging` is 0 after.
    pub(super) fn ping_map_up(&mut self, (x, y): (i32, i32)) {
        if std::mem::take(&mut self.ping.on_map)
            && self.ping_armed()
            && let Some(point) = self.minimap_point(x, y)
        {
            self.ping_at(point);
        }
    }

    /// `Console::on_left_up@007cde90` :165-:172, the main view's: whether
    /// the release was the ping's. On `dragging` 4 the hold alone is asked,
    /// so the ping goes out whatever was disarmed or armed since the press
    /// (item 5640, §146.1). On any other but 0 and 2, a right press having
    /// ORed its 2 in or the pick armed under the left button, the pick is
    /// (`Options::picked_spot@00721c40` :316, through `left_click` :109 or
    /// `on_left_up` :240; item 5645, §147.3). The point is held to the map.
    pub(super) fn ping_view_up(&mut self, at: (i32, i32)) -> bool {
        if self.dragging != 4 && (matches!(self.dragging, 0 | 2) || !self.ping_armed()) {
            return false;
        }
        if let Some(point) = self.ping_ground(at) {
            let point = held(point, self.world_extent());
            self.ping_at(point);
        }
        true
    }

    /// `Options::picked_spot@00721c40` :316-:376: the ping's arm, ahead of
    /// every other pick's, and `selecting_spot` 0 after it.
    fn ping_at(&mut self, (x, y): (i32, i32)) {
        if self.ping.kept < SPLINE {
            self.input(input::Event::Ping { x, y });
        } else {
            eprintln!("a drawn ping is not sent: `spline` is not built (5592a)");
            self.input.exec_no_option();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// **The points kept on the run's rows** (`tools/recomp/two_presses.py`,
    /// `map`): the press's and the moves', and the command written, with
    /// a spline's count of points.
    #[test]
    fn the_points_kept_are_the_run_s() {
        let (x, y) = (12_000, 12_000);
        let zigzag: Vec<_> = (0..6).map(|i| (x + 143 * (i % 2), y)).collect();
        let line: Vec<_> = (0..6).map(|i| (x + 500 * i, y)).collect();
        type Row<'a> = (&'a [(i32, i32)], u32, u8);
        let rows: [Row; 9] = [
            (&[(x, y)], 1, 0x32),
            (&[(x, y), (12_400, y)], 2, 0x32),
            (&zigzag, 1, 0x32),
            (&[(x, y), (x + 144, y), (x + 287, y)], 2, 0x32),
            (&[(x, y), (x + 144, y), (x + 288, y)], 3, 0x33),
            (&[(x, y), (x + 102, y + 102), (x + 204, y + 204)], 3, 0x33),
            (&line, 6, 0x33),
            (&[(x, y), (x + 500, y), (x, y)], 3, 0x33),
            (&[(x, y), (-500, y), (-900, y)], 2, 0x32),
        ];
        for (points, kept, command) in rows {
            let mut p = Ping::default();
            for &at in points {
                p.add(at, (46_080, 46_080));
            }
            let wrote = if p.kept < SPLINE { 0x32 } else { 0x33 };
            assert_eq!((p.kept, wrote), (kept, command), "{points:?}");
        }
    }
}
