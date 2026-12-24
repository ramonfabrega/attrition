//! **What a leader could research now, by the building that makes it** — the
//! count the score list's technology page prints
//! (`StatWin::setup_entries@007ed7b0` :576 to :665, item 5601,
//! `docs/CLIENT_INPUT.md` §137.4). It reads the simulation and writes
//! nothing.

use crate::{Player, Sim, tech};

/// The page's sixteen building types, in its own order, less `0x19e`.
const MAKERS: [usize; 16] = [
    0x15, 0x18, 0x17, 0x16, 0x06, 0x09, 0x0a, 0x0b, 0x1d, 0x19, 0x0d, 0x0e, 0x10, 0x12, 0x21, 0x6a,
];

impl Sim {
    /// Each maker `who` has a finished building of (or of a type it became,
    /// `get_buildings@006e0680`) with something left to order: the record of
    /// its `current_upgrade`, and how many technologies and unit upgrades
    /// stand open and in no queue. A government is a technology here: a
    /// Senate with none picked counts the two of its age (item 5620).
    pub fn upgrades_open(&self, who: Player) -> Vec<(usize, usize)> {
        let tables = &self.tables;
        let (tree, setup) = (&tables.tech_tree, &tables.setup);
        let Some(p) = self.tech.get(usize::from(who)) else {
            return Vec::new();
        };
        let (built, _) = self.building_counts(who);
        let line = |r: usize| {
            let types = &tables.build_types;
            std::iter::successors(Some(r), |&r| types.get(r)?.to).take(types.len())
        };
        let of = |maker: usize| {
            let ty = tables.build_types.get(maker)?.tree?;
            if line(maker).all(|r| built.get(r).is_none_or(|&n| n == 0)) {
                return None;
            }
            let open = |t: tech::TypeId| {
                let d = &tree.types[t];
                d.kind.is_tech()
                    && d.where_ == Some(ty)
                    && !tree.has_tech(setup, p, t)
                    && tree.has_preq(setup, p, t)
                    && !self.researching(who, t)
                    && tree.type_eligible(setup, p, t, true) != 0
            };
            let techs = (0..tree.types.len()).filter(|&t| open(t)).count();
            let trained = |(u, d): &(usize, &crate::UnitType)| {
                d.tree.is_some_and(|t| {
                    tree.types[t].where_ == Some(ty)
                        && self.type_avail(who, t) == tech::RESEARCHABLE
                        && !self.researching_unit(who, *u)
                })
            };
            let units = tables.unit_types.iter().enumerate().filter(trained).count();
            let now = tree.current_upgrade(setup, p, ty);
            let shown = tables.build_types.iter().position(|b| b.tree == Some(now));
            (techs + units > 0).then_some((shown.unwrap_or(maker), techs + units))
        };
        MAKERS.iter().filter_map(|&m| of(m)).collect()
    }
}
