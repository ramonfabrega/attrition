//! **The tips' window** (item 5736, `docs/CLIENT_INPUT.md` §162.5):
//! `IFaceTipWin`.

/// The window, and the profile's two words it reads and writes.
#[derive(Clone, Debug)]
pub struct TipWin {
    /// `player_profile.show_tips`: a solo game opens on a tip.
    pub show: bool,
    /// `player_profile.tip_index`.
    pub index: i32,
}

impl Default for TipWin {
    /// `PlayerProfile::default_profile@005ceca0`.
    fn default() -> TipWin {
        TipWin {
            show: true,
            index: 0,
        }
    }
}
