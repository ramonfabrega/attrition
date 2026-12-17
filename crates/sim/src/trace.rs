//! `trace/` — the sync trace: [`Sim::mark`], the phase word the lockstep diff
//! compares (`docs/STRUCTURE.md` §3). The `SITE_*` draw-site constants it is
//! handed stay in each subsystem's own file, beside the draw they name.
//!
//! Moved out of `lib.rs` unchanged by item 4014 (`docs/STRUCTURE.md` §5, move 6).

use crate::*;

impl Sim {
    /// Records the stream's word *before* the phase named runs, so the
    /// draws between two marks belong to the earlier one. Nothing at all
    /// unless [`Sim::trace_phases`] is set.
    ///
    /// `Sim::tick` marks its phases and each unit the loop visits; a
    /// **mechanic** may mark its own draw sites on top of that, under the
    /// original's own offsets (`crate::units::think::scout` is the first), which is what
    /// turns the fold from a count into a sequence comparable with
    /// `rondata::trace`'s.
    pub(crate) fn mark(&mut self, phase: &str) {
        if std::env::var_os("RON_PROBE_5306").is_some() && (9000..=10947).contains(&self.frame) {
            static LAST: std::sync::Mutex<String> = std::sync::Mutex::new(String::new());
            let sig: Vec<String> = self
                .orders
                .pushed
                .iter()
                .enumerate()
                .filter(|(_, e)| e.who as usize == 3)
                .map(|(i, e)| format!("{i}:{:?}:u{}:b{:?}", e.state.pool, e.list.len(), e.builds.iter().map(|&b| (b, self.buildings[b].owner, self.buildings[b].index, self.buildings[b].alive)).collect::<Vec<_>>()))
                .collect();
            let twins: Vec<_> = self.buildings.iter().enumerate().filter(|(_, b)| b.owner as usize == 3 && b.index == 2115).map(|(i, b)| (i, b.alive, b.ty)).collect();
            let sig = format!("{} twins {:?}", sig.join(" "), twins);
            let mut l = LAST.lock().unwrap();
            if *l != sig {
                eprintln!("P5306 {} {} {}", self.frame, phase, sig);
                *l = sig;
            }
        }
        if self.trace.trace_phases {
            self.trace
                .phase_marks
                .push((phase.to_string(), self.rng.seed));
        }
    }

    /// Formats `"unit {owner}/{index}"` directly into a single allocation,
    /// avoiding `core::fmt` overhead and a second copy on every unit per frame.
    pub(crate) fn mark_unit(&mut self, owner: Player, index: i16) {
        if !self.trace.trace_phases {
            return;
        }
        let mut s = String::with_capacity(16);
        s.push_str("unit ");
        push_i32(&mut s, i32::from(owner));
        s.push('/');
        push_i32(&mut s, i32::from(index));
        self.trace.phase_marks.push((s, self.rng.seed));
    }
}

fn push_i32(out: &mut String, n: i32) {
    let mut mag = if n < 0 {
        out.push('-');
        n.unsigned_abs()
    } else {
        n as u32
    };
    let mut buf = [0u8; 10];
    let mut k = buf.len();
    loop {
        k -= 1;
        buf[k] = b'0' + (mag % 10) as u8;
        mag /= 10;
        if mag == 0 {
            break;
        }
    }
    for &b in &buf[k..] {
        out.push(b as char);
    }
}

/// The `trace/` subsystem's fields of [`crate::Sim`] (`docs/STRUCTURE.md`
/// §3, item 4016): moved whole, each with its doc, in `Sim`'s order.
#[derive(Clone, Debug)]
pub struct TraceState {
    /// Draw marks spent by **staged input** at `Game::do_frame`'s entry,
    /// before the frame's first phase — the cheat channel's, which
    /// `rontrace.dll` hands to `ConsoleWin::parse_cmd` there
    /// (`docs/INPUT.md` §11). [`Sim::tick`] clears [`Sim::phase_marks`] at
    /// its head, so a staged draw marked before the call would vanish from
    /// the fold while still moving the stream; these are moved to the head
    /// of the frame's own marks instead, which is where the original
    /// spends them. `crate::golden::Script::stage` is the only writer.
    pub staged_marks: Vec<(String, u32)>,
    /// Whether [`Sim::tick`] records [`Sim::phase_marks`]. Off by default:
    /// the harness turns it on, the soak pays nothing.
    pub trace_phases: bool,
    /// Whether the search records [`Sim::cost_marks`]. Off by default, and
    /// the reason it exists is that the original can now answer the same
    /// question: `rontrace.cfg`'s `callwin` proxies
    /// `PathFinder::calc_cost` and logs its arguments **and its answer**
    /// (`docs/PATHFINDER.md` §10).
    pub trace_costs: bool,
    /// Every step the search priced, in order, while [`Sim::trace_costs`]
    /// is set. Nothing in the simulation reads it.
    pub cost_marks: Vec<crate::movement::path::CostMark>,
    /// The same for the **road** search, filled under the same flag:
    /// `PathFinder::calc_road_cost`'s arguments and answer, node for node
    /// (`docs/ROADS.md` §7.2). Nothing in the simulation reads it.
    pub road_marks: Vec<crate::movement::roads::RoadCostMark>,
    /// The stream's word at each phase boundary of [`Sim::tick`], filled
    /// only while [`Sim::trace_phases`] is set. It is what
    /// `tools/trace/report.py sites` is for the original — a frame's draws
    /// attributed, here to a phase and a unit rather than a return address
    /// — and comparing the two folds is how the frame-0 gap was taken
    /// apart (`docs/SYNC.md` §4.2).
    pub phase_marks: Vec<(String, u32)>,
    /// How many [`Sim::ground_z`] reads have touched a height corner that
    /// is not known to be the original's own single — one whose six-decimal
    /// print a neighbouring single shares, or one a terraform rewrote in
    /// millionths (`docs/COMBAT.md` §46.3). Every window the harness replays
    /// pins it, so the day a read lands on one is a failing test by name.
    pub ground_inexact: u32,
    /// Buildings disbanded or died this frame, for tests.
    pub removed: Vec<usize>,
    /// **The run116 comparison's recorder** (`docs/COLLISION.md` §9.6),
    /// and `None` in every run but a test's.
    ///
    /// A sweep's four steps are only comparable **where the original's
    /// own bracket sits** — mid-frame, after the units that step earlier
    /// have moved the occupancy index under it. Read at a frame boundary
    /// instead, this crate's probe on Great Lakes 10161 answers a
    /// different cell and names a different mechanism (§9.2), so the
    /// comparison cannot be a replay-then-ask. This is the shape
    /// [`ai::Leader::unit_offers`] takes for `docs/AI.md` §52's offers:
    /// the simulation fills a recorder as it runs and the test reads it
    /// afterwards.
    pub sweep_watch: Option<crate::movement::collide::SweepWatch>,
    /// A unit cell `valid_ucoord` refuses to one unit on one frame
    /// ([`path::RefuseProbe`]), and `None` in every run but a test's.
    #[doc(hidden)]
    pub probe_refuse: Option<crate::movement::path::RefuseProbe>,
    /// The order a frame's building walk ran its five steps in — written
    /// only under test — for the test that holds `Build::process`'s sequence (group 18).
    #[allow(dead_code)]
    pub(crate) building_log: Vec<(usize, &'static str)>,
}
