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
        self.probe_5268(phase);
        if self.trace.trace_phases {
            self.trace
                .phase_marks
                .push((phase.to_string(), self.rng.seed));
        }
    }
}

impl crate::Sim {
    /// PROBE 5268: records 322 and 323 and who 5's armies at a phase.
    pub(crate) fn probe_5268(&self, phase: &str) {
        let Some((lo, hi)) = std::env::var("RON_PROBE_5268").ok().and_then(|v| {
            let (a, b) = v.split_once('-')?;
            Some((a.parse::<i64>().ok()?, b.parse::<i64>().ok()?))
        }) else {
            return;
        };
        let f = self.frame as i64;
        if !(lo..=hi).contains(&f) {
            return;
        }
        for r in [322usize, 323] {
            let (img, members) = self.group_slot_image(r);
            eprintln!("P5268 f{f} {phase} rec{r} {:?} m {:?}", &img[..], members);
        }
        for (i, u) in self.units.iter().enumerate() {
            if u.owner == 5 && (u.index == 129 || u.index == 56) {
                eprintln!("P5268 f{f} {phase}   unit 5/{} slot {i} alive {} group {:?}", u.index, u.alive(), u.group_ptr);
            }
        }
        for (s, a) in self.ai.armies[5].list.iter().enumerate() {
            if !a.valid && a.group.pool.is_none() {
                continue;
            }
            let us: Vec<String> = a
                .units
                .iter()
                .map(|&u| format!("{}/{}", self.units[u].owner, self.units[u].index))
                .collect();
            eprintln!(
                "P5268 f{f} {phase}   army 5/{s} valid {} no {} status {:#x} pool {:?} unlinked {} names {:?} units {:?} on {} ox {:?}",
                a.valid, a.army, a.status, a.group.pool, a.group.unlinked, a.group.names, us, a.group.order_num, a.group.o
            );
        }
        for (k, p) in self.orders.pushed.iter().enumerate() {
            if p.who == 5 && matches!(p.state.pool, Some(2) | Some(3)) {
                eprintln!("P5268 f{f} {phase}   pushed {k} pool {:?} list {:?} on {} stamp {}", p.state.pool, p.list, p.state.order_num, p.state.stamp);
            }
        }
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
