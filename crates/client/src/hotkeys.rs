//! **The hot-key group's keys** (item 5509, `docs/CLIENT_INPUT.md` §116):
//! `Console::on_key_down@007cc210`'s arm for `0` to `9` and F1 to F8, past
//! the key map. Ctrl stores (an order each, [`crate::input::Event`]); plain
//! and shift recall what the simulation's slot holds and mint nothing.
use super::*;
use sim::groups::hotkey::HotKeySlot;
use sim::observe::ObjId;

/// `CAPITAL_O`: the object an F key selects (`on_key_down`'s 2000).
const FIRST_BUILDING: i16 = 2000;
/// The second press jumps when the camera is this near on both axes.
const JUMP: i32 = 0x480;
/// `Camera::check_zoom@00843c30`'s least step of a pan.
const PAN_STEP: f32 = 768.0;
/// `Camera::fixed_zooms` 4, 5 and 6, halved to `parallel_distance` (the
/// parallel camera's, `docs/RENDERER.md`), off run1164's packet: the levels
/// `Camera::set_zoom_to@00843ba0` clamps a stored screen's to.
const LEVELS: [f32; 3] = [13_905.87, 10_429.402, 6_952.935];
/// The nearest, `Camera::set_in@00844930`'s.
const NEAREST: i32 = 6;

/// The `parallel_distance` of a zoom level, clamped to 4 to 6.
fn distance_of(level: i32) -> f32 {
    LEVELS[(level.clamp(4, NEAREST) - 4) as usize]
}

/// The level nearest a `parallel_distance`. Ours: the window's zoom moves
/// between the original's levels, and an order carries a level.
fn level_of(distance: f32) -> i32 {
    let apart = |level: &i32| (distance_of(*level) - distance).abs();
    (4..=NEAREST)
        .min_by(|a, b| apart(a).total_cmp(&apart(b)))
        .expect("three levels")
}

/// One drawn frame of a pan (`Camera::check_zoom@00843c30`): each axis by
/// the larger of half the way left and [`PAN_STEP`], one nearer than that
/// left alone, and the point itself when both are. Whether it is over.
pub fn pan_step(camera: &mut render::Camera, to: (i32, i32)) -> bool {
    let (dx, dy) = (to.0 as f32 - camera.loc_x, to.1 as f32 - camera.loc_y);
    let step = |d: f32| {
        if d.abs() < PAN_STEP {
            0.0
        } else {
            (d.abs() / 2.0).max(PAN_STEP).copysign(d)
        }
    };
    let (sx, sy) = (step(dx), step(dy));
    if sx == 0.0 && sy == 0.0 {
        (camera.loc_x, camera.loc_y) = (to.0 as f32, to.1 as f32);
        return true;
    }
    camera.loc_x += sx;
    camera.loc_y += sy;
    false
}

/// **`Console::get_nation_id@007c6070`**: the digit alt opens leader `l`'s
/// negotiation with, from `me`'s console. One's own is 0; the rest count
/// from 1 over the seated leaders in slot order (`leader_flags & 1`, so a
/// defeated one keeps its digit), one's own passed over, and in a team game
/// (`semaphore[0] & 0x80`) the teammates ahead of the others. `None` for a
/// slot nobody sits in.
pub fn nation_id(sim: &sim::Sim, me: u8, l: u8) -> Option<u8> {
    let seats = sim.leaders.endgame.len().min(8) as u8;
    if l == me {
        return Some(0);
    }
    let mate = |i: &u8| sim.is_team_game() && sim.is_team(me.into(), usize::from(*i), true);
    let others = || (0..seats).filter(|&i| i != me);
    let mut order = others().filter(mate).chain(others().filter(|i| !mate(i)));
    order.position(|i| i == l).map(|n| n as u8 + 1)
}

impl App {
    /// **Alt and a nation's digit** (`Console::check_nation_hotkey
    /// @007c5e30`, item 5523, §116.7): `OPTION_DIRECT_DIPLO`, the
    /// negotiation with a leader met and in the game; whether it opened.
    /// The key is no entry of the map ([`wholekey::BOUND`]), so it is asked
    /// ahead of that gate, as the original asks it once `lookup` has found
    /// none. The diplomacy screen has it too (`IFaceDiploBase::on_key_click
    /// @008017f0`), an open confirmation and every other modal window not.
    pub(crate) fn nation_key(&mut self, key: &Key) -> bool {
        let digit = match wholekey::virtual_key(key, self.bare_key) {
            Some(vk @ 0x30..=0x39) => (vk - 0x30) as u8,
            _ => return false,
        };
        let mods = self.input.mods;
        if !mods.alt || mods.ctrl || mods.shift {
            return false;
        }
        match self.modal_with_keys() {
            None => {}
            Some(Modal::Diplomacy) if self.diplomacy.confirm.is_none() => {}
            _ => return false,
        }
        let (sim, me) = (self.world.runner.sim(), self.input.player);
        let whom = (0..8).find(|&l| l != me && nation_id(sim, me, l) == Some(digit));
        let Some(whom) = whom else {
            return false;
        };
        // A leader a person plays takes the console in place of the
        // negotiation, a defeated one in a decided game too (§116.9).
        let met = sim.leaders.treaties[usize::from(me)][usize::from(whom)] & 1 != 0;
        let active = self.decided() || !sim.leaders.defeated[usize::from(whom)];
        if whom == world::CONSOLE && met && active {
            self.seat_on(whom);
            return true;
        }
        if !sim.has_met(me, whom.into()) {
            return false;
        }
        self.direct_diplo(whom);
        true
    }

    /// **A left click on a line of the score list**
    /// (`StatWin::on_spot_left_click@007f0cb0`; items 5566 and 5601): a
    /// leader's, on page 0 or the diplomacy page, not the seat's own, and
    /// only once the two have met, and only while it is in play
    /// (`Options::exec@007188c0` :1112 to :1116). A technology
    /// line's cycles the buildings of its type.
    pub(crate) fn score_click(&mut self, of: crate::frame::score::Spot) {
        use crate::frame::score::Spot;
        let me = self.input.player;
        match of {
            Spot::Leader(whom) => {
                let leaders = &self.world.runner.sim().leaders;
                let met = leaders.treaties.get(usize::from(me));
                let met = met.and_then(|r| r.get(whom)).is_some_and(|t| t & 1 != 0);
                let beaten = leaders.defeated.get(whom).copied().unwrap_or(false);
                if whom != usize::from(me) && met && !beaten {
                    self.direct_diplo(whom as u8);
                }
            }
            Spot::Group(slot) => self.group_line(slot, false),
            Spot::Upgrades(ty) => {
                let ty = ty.map_or(-1, |t| t as i32 + rondata::load::BASE_BUILDTYPES);
                self.input.exec_no_option();
                self.cycle_buildtype(crate::playfeel::OPTION_CYCLE_BUILDTYPE, ty);
            }
        }
    }

    /// **A click on a line of the groups page** (`on_spot_left_click@
    /// 007f0cb0:21`-`:30`, `on_spot_right_click@007f0db0`; item 5604,
    /// §137.4): the key itself pressed, under shift if shift is held, a
    /// right click's under ctrl otherwise; no other key held is asked. The
    /// virtual key is `0x30` or `0x66` plus the **slot**, which counts every
    /// seat's eighteen, so on a seat past the first it is some other key or
    /// none (item 5620): seat 1's key 1 is F10, the game menu.
    pub(crate) fn group_line(&mut self, slot: u16, right: bool) {
        let vk = i32::from(slot) + if slot < 10 { 0x30 } else { 0x66 };
        let Some(key) = wholekey::key_of(vk).filter(|_| self.modal_with_keys().is_none()) else {
            return;
        };
        let shift = self.input.mods.shift;
        let ctrl = right && !shift;
        let bare = match &key {
            Key::Character(c) => c.chars().next(),
            _ => None,
        };
        let mods = input::Mods {
            shift,
            ctrl,
            alt: false,
        };
        let mods = std::mem::replace(&mut self.input.mods, mods);
        let bare = std::mem::replace(&mut self.bare_key, bare);
        let ctrl = std::mem::replace(&mut self.ctrl, ctrl);
        self.game_key(&key);
        (self.input.mods, self.bare_key, self.ctrl) = (mods, bare, ctrl);
    }

    /// **`OPTION_DIRECT_DIPLO`**: the negotiation with `whom`.
    fn direct_diplo(&mut self, whom: u8) {
        // `exec` drops the armed pick, and mode 20 stands where a build
        // page's mode did.
        self.input.exec_no_option();
        self.input.page = None;
        self.diplomacy.negotiate(whom);
        self.play_hot("DIPLOMACY_OPEN");
    }

    /// The hot-key arm; whether it took the key. A modal window has the
    /// keys ahead of the game, but not ahead of the `~` console, whose
    /// forwarded key is the game's (item 5552, §122.3).
    pub(crate) fn hot_key(&mut self, key: &Key) -> bool {
        // The virtual key: a shifted digit arrives as its symbol, and a
        // keypad digit as the digit ([`wholekey::folded`]).
        let k = match wholekey::virtual_key(key, self.bare_key) {
            Some(vk @ 0x30..=0x39) => vk - 0x30,
            Some(vk @ 0x70..=0x77) => vk - 0x70 + 10,
            _ => return false,
        };
        let mods = self.input.mods;
        if self.modal_with_keys().is_some() {
            return false;
        }
        if mods.alt {
            // The key map has had its own; ctrl alt with the rest is no
            // hot key. Alt alone goes on to the form keys.
            return mods.ctrl;
        }
        self.group_key(k as u8, mods.ctrl, mods.shift);
        true
    }

    /// A group's key pressed, past the key map and with no window over it.
    fn group_key(&mut self, key: u8, ctrl: bool, shift: bool) {
        if key >= 10 && !ctrl && !shift && self.seats(key - 10) {
            self.seat_on(key - 10);
            self.take_first_building();
            return;
        }
        if self.input.player != world::CONSOLE {
            // `ArmiesOut::select_army(who, who * 18 + key)`: past the
            // sixteen armies a computer has, so it clears the selection.
            self.input.exec_no_option();
            self.input.page = None;
            self.input.take(vec![], false);
            return;
        }
        match (ctrl, shift) {
            (true, true) => self.input(input::Event::HotkeyEmpty(key)),
            (true, false) if self.input.selection.is_empty() => {
                // Ours: the point is cut to an integer here, as `set_loc
                // @00844a60` cuts it on the recall, so the order carries
                // no fraction of the camera's (§1).
                let ev = input::Event::HotkeyScreen {
                    key,
                    x: self.camera.loc_x as i32,
                    y: self.camera.loc_y as i32,
                    zoom: level_of(self.camera.parallel_distance),
                };
                self.input(ev);
                self.play_hot("SCREEN_GROUP_FORMED");
            }
            (true, false) => {
                self.input(input::Event::Hotkey(key));
                self.play_hot("CONTROL_GROUP_FORMED");
            }
            (false, shift) => self.recall(key, shift),
        }
    }

    pub(crate) fn play_hot(&mut self, sound: &str) {
        if let Some(a) = &mut self.audio {
            a.play_key(sound);
        }
    }

    /// **Whether `F(l + 1)` seats the console on leader `l`** (item 5543,
    /// §116.8): the slot of that key among leader 0's is empty or is not
    /// the console's leader's, somebody sits at `l`, and `l` is the
    /// person's, or the game is revealed or decided, or the console's
    /// player is out of it. A leader out of the game is seated on too.
    fn seats(&self, l: u8) -> bool {
        let (sim, who) = (self.world.runner.sim(), self.input.player);
        let own = |s: &HotKeySlot| s.who == who && (s.num > 0 || s.valid != 0);
        !sim.hotkey_slot(u16::from(l) + 10).is_some_and(own)
            && usize::from(l) < sim.leaders.endgame.len()
            && (l == world::CONSOLE || self.input.sees_all())
    }

    /// **The console on leader `l`** (`Console::who` and `play`): its bar,
    /// panels, sight, pings and orders are that leader's from here, and
    /// `SelectGroup::clear` drops the selection, the page and an armed pick.
    /// The one writer of the four words, until the next game's start.
    fn seat_on(&mut self, l: u8) {
        (self.input.player, self.input.play, self.world.console) = (l, l, l);
        self.world.fog = self.world.fog.map(|_| l);
        self.input.exec_no_option();
        self.input.page = None;
        self.input.take(vec![], false);
        self.read_reveal();
    }

    /// A plain or a shift press on `key`: §116.2's rows.
    fn recall(&mut self, key: u8, shift: bool) {
        let who = self.input.player;
        let sim = self.world.runner.sim();
        let slot = sim
            .hotkey_slot(u16::from(who) * u16::from(input::HOTKEY_SLOTS) + u16::from(key))
            .cloned()
            .unwrap_or_default();
        if slot.valid != 0 {
            let at = (f32::from_bits(slot.loc.0), f32::from_bits(slot.loc.1));
            self.look_at((at.0 as i32, at.1 as i32));
            self.camera.parallel_distance = distance_of(slot.zoom);
            return self.play_hot("SCREEN_GROUP_ACTIVATED");
        }
        if shift {
            return self.under_view(|input, view| input.join(view, &slot));
        }
        let list = members(&slot);
        let same = list == self.input.selection
            && (list.is_empty() || slot.buildings == self.input.building);
        if list.is_empty() && same {
            return;
        }
        // `Options::reset@0072c040`: the page shuts and an armed pick goes.
        self.input.exec_no_option();
        self.input.page = None;
        if same {
            self.look_again();
        } else {
            self.input.take(list, slot.buildings);
        }
        if slot.num > 0 {
            self.play_hot("CONTROL_GROUP_ACTIVATED");
        }
    }

    /// The console's object 2000 selected and looked at, if it stands. No
    /// sound.
    fn take_first_building(&mut self) {
        let who = self.input.player;
        let sim = self.world.runner.sim();
        let at = sim
            .building_by_o(who, FIRST_BUILDING)
            .filter(|&b| sim.buildings[b].alive)
            .map(|b| sim.buildings[b].pos);
        let list = at.map(|_| ObjId {
            who,
            o: FIRST_BUILDING,
        });
        self.input.take(list.into_iter().collect(), at.is_some());
        if let Some(p) = at {
            self.look_at((p.x, p.y));
        }
    }

    /// **The second press's camera** (§116.3): on the point exactly, the
    /// nearest zoom; near it, or while a pan runs, a jump; else a pan.
    fn look_again(&mut self) {
        let Some(to) = self.group_loc() else {
            return;
        };
        let (dx, dy) = (
            self.camera.loc_x - to.0 as f32,
            self.camera.loc_y - to.1 as f32,
        );
        if dx == 0.0 && dy == 0.0 {
            self.camera.parallel_distance = distance_of(NEAREST);
        } else if self.feel.pan_to.is_some() || dx.abs().max(dy.abs()) <= JUMP as f32 {
            self.look_at(to);
        } else {
            self.feel.pan_to = Some(to);
        }
    }

    /// **`Options::do_center@00721300` on a building** (item 5617,
    /// `docs/CLIENT_INPUT.md` §141; one reading): the sound, then always a
    /// pan, to the building's point less its height, 2000 at most, over
    /// atan(π/3) on both axes. The original does ask the arc tangent.
    pub(crate) fn centre_on_building(&mut self, id: ObjId) {
        self.play_hot("CONTROL_GROUP_ACTIVATED");
        let sim = self.world.runner.sim();
        let Some(b) = sim.building_by_o(id.who, id.o) else {
            return;
        };
        let b = &sim.buildings[b];
        let over = f64::from(std::f32::consts::FRAC_PI_3).atan() as f32;
        let up = (b.z.min(2000) as f32 / over) as i32;
        self.feel.pan_to = Some((b.pos.x - up, b.pos.y - up));
    }

    /// `GroupData::get_loc@0070e030` of the selection: the building's own
    /// point, or the leader's.
    fn group_loc(&self) -> Option<(i32, i32)> {
        let sim = self.world.runner.sim();
        let all = &self.input.selection;
        let first = all.first()?;
        let pos = if self.input.building {
            sim.buildings[sim.building_by_o(first.who, first.o)?].pos
        } else {
            let mut group = sim::groups::group::Group::stack(first.who);
            let units = all.iter().filter_map(|id| sim.unit_by_o_open(id.who, id.o));
            group.list = units.collect();
            sim.units[sim.group_find_leader(&group)?].pos
        };
        Some((pos.x, pos.y))
    }

    fn look_at(&mut self, (x, y): (i32, i32)) {
        (self.camera.loc_x, self.camera.loc_y) = (x as f32, y as f32);
        if let Some(ext) = self.map_extent() {
            playfeel::CameraFeel::clamp_to_map(&mut self.camera, ext);
        }
    }
}

/// A slot's members, in its order.
pub fn members(slot: &HotKeySlot) -> Vec<ObjId> {
    let num = slot.num.max(0) as usize;
    let of = |&o| ObjId { who: slot.who, o };
    slot.list.iter().take(num).map(of).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// §116.3's pan: a half, the least step, an axis left alone, the point.
    #[test]
    fn a_pan_steps_by_half_the_way_and_no_less_than_768() {
        let mut c = pinned_camera();
        (c.loc_x, c.loc_y) = (0.0, 0.0);
        let mut at = vec![];
        for _ in 0..4 {
            let over = pan_step(&mut c, (4000, 900));
            at.push((c.loc_x, c.loc_y, over));
        }
        assert_eq!(
            at,
            [
                (2000.0, 768.0, false),
                (3000.0, 768.0, false),
                (3768.0, 768.0, false),
                (4000.0, 900.0, true),
            ]
        );
    }

    #[test]
    fn a_level_is_its_own_nearest() {
        for level in 4..=6 {
            assert_eq!(level_of(distance_of(level)), level);
        }
        assert_eq!((level_of(28_000.0), level_of(3_200.0)), (4, 6));
        assert_eq!((distance_of(0), distance_of(9)), (LEVELS[0], LEVELS[2]));
    }
}
