//! **A dock's deferred ejection** — `Object::do_damage@0064a480:1136`–
//! `:1154`, on a hit that did not kill a Build-proper target
//! (`docs/COMBAT.md` §7.5, item 5128).
use crate::Sim;
use crate::cities::build::{self, Ident};
use crate::combat::Obj;
use crate::territory::attrition::Domain;

/// `FIRERAFT`, compared by equality here (`64c0cf`).
const FIRERAFT: i32 = 0x14e;
/// `HEAVYFIRERAFT` (`64c0d6`).
const HEAVYFIRERAFT: i32 = 0x14f;

impl Sim {
    /// A blow on a dock (Dock, Anchorage or Shipyard, `is(DOCK)` through
    /// the type's `is_list`) by a Fire Raft, a Heavy Fire Raft or any
    /// attacker of the air domain defers the dock's ejection:
    /// `eject_contents(1, -1, 0, 1)`, on a building `build_masks |=
    /// 0x4000` and nothing else ([`crate::cities::Building::eject_pending`]).
    ///
    /// The listing (`64c089`..`64c107`): the target's type answers vslot
    /// `0x108` (`BuildTypeData::is_dock@00472a70`, `is(0x1b0, 0)`); then
    /// the attacker's `TypeIndex` (`units[who][o] +0x18 → +4`) is `0x14e`
    /// or `0x14f`, or its type's `domain` (`+0x218`) is 2. Nothing asks of
    /// the garrison or the hangar. The attacker is the shooter as the
    /// round names it, alive or not: row 132's dead Mig `1/117`, whose
    /// crash round strikes the Shipyard `5/2028` on 3152 (run2268).
    pub(crate) fn dock_struck_from_the_air(&mut self, attacker: Obj, b: usize) {
        let Some(ty) = self.buildings[b].ty else {
            return;
        };
        if !build::is(&self.tables.build_types, ty, Ident::Dock) {
            return;
        }
        let raft = match attacker {
            Obj::Unit(a) => self.units[a]
                .ty
                .map(|t| self.tables.unit_types[t].type_index)
                .is_some_and(|ti| ti == FIRERAFT || ti == HEAVYFIRERAFT),
            _ => false,
        };
        if raft || matches!(self.profile(attacker).domain, Domain::Air) {
            self.buildings[b].eject_pending = true;
        }
    }
}
