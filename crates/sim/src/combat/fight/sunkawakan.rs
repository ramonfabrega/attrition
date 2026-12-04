//! **The Lakota cavalry's pay** — `Object::do_damage@0064a480:1068`–`:1131`,
//! on a hit that did not kill a Build-proper target (`docs/RECGAME.md`
//! §20.5.1, item 5045).
use crate::Sim;
use crate::cities::build;
use crate::combat::{Obj, shr8};
use crate::economy::{RATE_SCALE, Resource};

impl Sim {
    /// A Sunkawakan's blow on a food, timber or metal building pays the
    /// attacker's owner a share of the blow as that good.
    ///
    /// The listing's order, after the flame arm and the Build-proper return:
    /// the attacker answers `is(SUNKAWAKAN, 0)` (vslot `0xb8`, `0xcd`, the
    /// lineage); the target's type is a gather type (`build_flags & 0x40`)
    /// and its good is `get_good`, or else a gather enhancer and its good is
    /// `get_enhancing_good`; the good is food, timber or metal (0, 1 or 4).
    /// Then, on the **attacker's** leader, with `whole` the blow's whole hits
    /// (`local_28`, what `take_damage` was handed):
    ///
    /// ```text
    /// d = GATHER_RATE × 16
    /// leftover[good] += (LAKOTA_CAV_DMG_BONUS × d × whole) / 256   (signed, wrapping)
    /// while leftover[good] >= d: leftover[good] −= d; n += 1
    /// bucket[good] += n                                            (collected untouched)
    /// ```
    ///
    /// There is no owner, alliance or tribe gate: the type is the gate.
    ///
    /// run2021's 9827: who=1's (Lakota) food ledger takes `bucket` 1473 →
    /// 1477 and `leftover` 6388 → 2471, where the frame's own gather alone
    /// gives 1475 and 2528: a blow of 6, `85 × 7200 × 6 / 256` = 14343 =
    /// 2 × 7200 − 57.
    pub(crate) fn sunkawakan_pay(&mut self, attacker: Obj, b: usize, whole: i32) {
        let Obj::Unit(a) = attacker else {
            return;
        };
        if !self.unit_is(a, crate::ids::ty::SUNKAWAKAN) {
            return;
        }
        let Some(ty) = self.buildings[b].ty else {
            return;
        };
        let types = &self.tables.build_types;
        let good = if types[ty].has(build::flags::GATHERER) {
            self.gather_good(b).map(Resource::index)
        } else if build::is_gather_enhancer_by(|i| build::is(types, ty, i)) {
            crate::ai::ai_place::enhancing_good(types[ty].ident)
        } else {
            None
        };
        let Some(g) = good else {
            return;
        };
        if ![
            Resource::Food.index(),
            Resource::Timber.index(),
            Resource::Metal.index(),
        ]
        .contains(&g)
        {
            return;
        }
        let t = &self.tables.tuning;
        let d = t.gather_rate * RATE_SCALE;
        let add = shr8(t.lakota_cav_dmg_bonus.wrapping_mul(d).wrapping_mul(whole));
        let who = self.owner_of(attacker) as usize;
        if std::env::var_os("RON_PROBE_5045").is_some() {
            let bt = &self.tables.build_types[ty];
            eprintln!(
                "PROBE5045 frame {} att {}/{} ty {:?} tree {:?} -> bld {}/{} ty {} ident {:?} owner {} good {} whole {} add {}",
                self.frame, who, self.units[a].uid, self.units[a].ty,
                self.units[a].ty.and_then(|i| self.tables.unit_types[i].tree),
                self.buildings[b].owner, self.buildings[b].uid, ty, bt.ident,
                self.buildings[b].owner, g, whole, add
            );
        }
        let l = &mut self.economy.ledgers[who];
        l.leftover[g] = l.leftover[g].wrapping_add(add);
        let mut n = 0;
        while l.leftover[g] >= d {
            l.leftover[g] -= d;
            n += 1;
        }
        l.bucket[g] += n;
    }
}
