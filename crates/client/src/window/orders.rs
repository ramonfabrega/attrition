//! **The orders' mints** (`docs/CLIENT_INPUT.md` §3, §43, §49): an event
//! through the input layer, the order it mints issued, and the cycles that
//! move the selection.

use super::*;

impl App {
    /// The input layer's own step under the view a press is minted with.
    pub(crate) fn under_view<T>(
        &mut self,
        f: impl FnOnce(&mut input::Input, &input::View) -> T,
    ) -> T {
        let viewer = Some(self.input.player);
        let size = self.size();
        let (scene, terrain) = (self.world.runner.scene(viewer), self.world.runner.terrain());
        let view = input::View {
            matrix: self.camera.to_screen_matrix(),
            screen: pinned_screen(),
            size,
            scene: &scene,
            terrain: &terrain,
            sim: Some(self.world.runner.sim()),
            cells: &[],
            bar: false,
        };
        f(&mut self.input, &view)
    }

    /// **A building cycle's key** (`Options::exec@007188c0`'s options 101,
    /// 116 and 109 into `Options::do_cycle_buildtype@0071f440`): plain or
    /// ctrl, the press's level ([`playfeel::CycleClock`]); shift, every one.
    /// Whether the key was a cycle's.
    pub(super) fn cycle(&mut self, key: &str) -> bool {
        let mods = self.input.mods;
        let Some(&(_, _, ty)) = key.chars().next().and_then(|k| {
            playfeel::CYCLE_KEYS
                .iter()
                .find(|(c, _, _)| *c == k.to_ascii_lowercase())
        }) else {
            return false;
        };
        // The Senate's ctrl twin is option 101 again, and it has no shift
        // twin (entry 447 is unbound); ctrl and shift together, no entry.
        let senate = ty == 0x1b6;
        let option = match (mods.ctrl, mods.shift) {
            (true, true) => return true,
            (false, true) if senate => return true,
            (false, true) => playfeel::OPTION_CYCLE_ALL,
            (true, false) if !senate => playfeel::OPTION_CYCLE_NOZOOM,
            _ => playfeel::OPTION_CYCLE_BUILDTYPE,
        };
        self.cycle_buildtype(option, ty);
        true
    }

    /// **`Options::do_cycle_buildtype@0071f440`** under `option` for the
    /// type `ty`: a key's, or a click's on a line of the technology page
    /// (item 5601), whose heading hands on −1, a type no building is.
    pub(crate) fn cycle_buildtype(&mut self, option: u16, ty: i32) {
        self.play_hot("CONTROL_GROUP_ACTIVATED");
        let mode = if option == playfeel::OPTION_CYCLE_ALL {
            playfeel::CycleMode::Every
        } else {
            let now = self.epoch.elapsed().as_millis() as u64;
            playfeel::CycleMode::of_level(self.cycle_clock.level(now, option, ty))
        };
        let scene = self.world.runner.scene(Some(self.input.player));
        let cycled = if ty == playfeel::UNIVERSITY {
            let sim = self.world.runner.sim();
            Some(playfeel::cycle_university(
                &scene,
                self.input.player,
                &self.input.selection,
                self.input.building,
                mode,
                |id| {
                    sim.building_by_o(id.who, id.o)
                        .map_or(0, |b| sim.university_cycle_weight(b))
                },
            ))
        } else {
            playfeel::cycle_buildtype(
                &scene,
                self.input.player,
                &self.input.selection,
                self.input.building,
                ty,
                mode,
            )
        };
        if let Some((selection, look)) = cycled {
            self.input.selection = selection;
            self.input.building = true;
            self.input.placing = None;
            if let Some((x, y)) = look {
                self.camera.loc_x = x;
                self.camera.loc_y = y;
                if let Some(ext) = self.map_extent() {
                    playfeel::CameraFeel::clamp_to_map(&mut self.camera, ext);
                }
            }
        }
    }

    /// **A unit cycle's key** (item 5324, `docs/CLIENT_INPUT.md` §49):
    /// the bare key `.`, `'` or `;` with the held modifiers, looked up in
    /// [`playfeel::UNIT_CYCLES`] as `KeyMap::lookup` matches the whole
    /// key, and run through `Options::do_cycle_unittype@0071f8a0`'s walk.
    /// A combination the map binds to none does nothing. Whether the key
    /// was one of the three.
    pub(super) fn unit_cycle(&mut self) -> bool {
        let vk = match self.bare_key {
            Some('.') => 0xbe,
            Some('\'') => 0xde,
            Some(';') => 0xba,
            _ => return false,
        };
        let key = self.map_key(vk);
        let Some(c) = playfeel::UNIT_CYCLES.iter().find(|c| c.key == key).copied() else {
            return true;
        };
        // `get_cycle_level` compares the option and its object, -1 for
        // every unit cycle.
        let now = self.epoch.elapsed().as_millis() as u64;
        let clock = &mut self.cycle_clock;
        let mode = playfeel::unit_cycle_mode(&c, || clock.level(now, c.option, -1));
        let sim = self.world.runner.sim();
        let cycled = playfeel::cycle_unittype(
            sim,
            self.input.player,
            &self.input.selection,
            self.input.building,
            mode,
            |i| sim.unit_cycle_is(i, c.ty as usize),
        );
        self.take_cycled(cycled);
        true
    }

    /// A cycle's pick: the selection, and the camera on it when the walk
    /// looks; `None` leaves both.
    fn take_cycled(&mut self, cycled: Option<playfeel::Cycled>) {
        if let Some((selection, look)) = cycled {
            self.input.selection = selection;
            self.input.building = false;
            self.input.placing = None;
            if let Some((x, y)) = look {
                self.camera.loc_x = x;
                self.camera.loc_y = y;
                if let Some(ext) = self.map_extent() {
                    playfeel::CameraFeel::clamp_to_map(&mut self.camera, ext);
                }
            }
        }
    }

    /// **A general cycle's key** (items 5332 and 5335,
    /// `docs/CLIENT_INPUT.md` §53, §55): the bare key `/` or `]` with the
    /// held modifiers, looked up in [`playfeel::GENERAL_CYCLES`], and run
    /// through `Options::do_cycle_general@00720930`'s walk. A combination
    /// the map binds to none does nothing. Whether the key was one of the
    /// two.
    pub(super) fn general_cycle(&mut self) -> bool {
        let vk = match self.bare_key {
            Some('/') => 0xbf,
            Some(']') => 0xdd,
            _ => return false,
        };
        let key = self.map_key(vk);
        let Some(c) = playfeel::GENERAL_CYCLES
            .iter()
            .find(|c| c.key == key)
            .copied()
        else {
            return true;
        };
        // `get_cycle_level` compares the option and its object, -1 here.
        let now = self.epoch.elapsed().as_millis() as u64;
        let clock = &mut self.cycle_clock;
        let mode = playfeel::general_cycle_mode(&c, || clock.level(now, c.option, -1));
        let sim = self.world.runner.sim();
        let cycled = playfeel::cycle_general(
            sim,
            self.input.player,
            &self.input.selection,
            self.input.building,
            mode,
            c.patriot,
            |i| sim.unit_cycle_hero(i),
            |i| playfeel::pool_group(sim, i),
        );
        self.take_cycled(cycled);
        true
    }

    /// **A military cycle's key** (item 5338, `docs/CLIENT_INPUT.md`
    /// §57): the bare key `,` with the held modifiers, looked up in
    /// [`playfeel::MILITARY_CYCLES`], and run through
    /// `Options::do_cycle_military@0071fde0`'s walk. A combination the map
    /// binds to none does nothing. Whether the key was `,`.
    pub(super) fn military_cycle(&mut self) -> bool {
        if self.bare_key != Some(',') {
            return false;
        }
        let key = self.map_key(0xbc);
        let Some(c) = playfeel::MILITARY_CYCLES
            .iter()
            .find(|c| c.key == key)
            .copied()
        else {
            return true;
        };
        // `get_cycle_level` compares the option and its object, -1 here.
        let now = self.epoch.elapsed().as_millis() as u64;
        let clock = &mut self.cycle_clock;
        let mode = playfeel::military_cycle_mode(&c, || clock.level(now, c.option, -1));
        let sim = self.world.runner.sim();
        let player = self.input.player;
        let cycled = playfeel::cycle_military(
            sim,
            player,
            &self.input.selection,
            self.input.building,
            mode,
            |i| playfeel::military_of(sim, i),
            |s| sim.pool_list(player, s),
        );
        self.take_cycled(cycled);
        true
    }

    /// An option armed by itself, for one no door of ours reaches.
    #[cfg(test)]
    pub(crate) fn arm_for_a_test(&mut self, arm: input::Arm) {
        self.input.arm(arm, Some(self.world.runner.sim()));
    }

    /// One event through the input layer, under the camera and size the
    /// window draws with: the order it mints is issued to the walk for the
    /// frame about to be stepped, and printed.
    pub(crate) fn input(&mut self, ev: input::Event) {
        #[cfg(test)]
        self.fed.push(ev);
        self.input.chat_screen = self.diplomacy.chat_screen();
        let size = self.size();
        let frame = self.world.runner.frame() as i32;
        // The session's own sight: what the fog hides is no target (item
        // 4202, `docs/CLIENT_INPUT.md` §10).
        let viewer = Some(self.input.player);
        let (scene, terrain) = (self.world.runner.scene(viewer), self.world.runner.terrain());
        // What a press scores each building against (item 5349, §62), and
        // a box tests (item 5352, §64).
        if matches!(ev, input::Event::Press { .. } | input::Event::Drag { .. }) {
            self.input.set_buildings(&self.world.placed_buildings());
        }
        // The HUD first (item 4197): a press on a button is its key; item
        // 4845, a press on the bar's cells is the option each lays.
        let screen = size.unwrap_or((pinned_screen().scaled_xs, pinned_screen().scaled_ys));
        let cells = frame::laid_cells(&self.world, &self.input, screen);
        let view = input::View {
            matrix: self.camera.to_screen_matrix(),
            screen: pinned_screen(),
            size,
            scene: &scene,
            terrain: &terrain,
            sim: Some(self.world.runner.sim()),
            cells: &cells,
            bar: frame::bar_laid(&self.world, self.input.player),
        };
        #[cfg(test)]
        {
            self.input.picked = None;
        }
        // A decided game's one gate (item 5519, `docs/CLIENT_INPUT.md`
        // §113.6): the option's common block runs, and its arm does not.
        if self.decided() && hud::stopped(&self.input, screen, ev, &view) {
            self.input.exec_no_option();
            return;
        }
        self.input.flash.now = self.now_ms();
        let order = match &mut self.recording {
            Some(rec) => rec.event(&mut self.input, screen, frame, ev, &view),
            None => hud::event(&mut self.input, screen, frame, ev, &view),
        };
        self.take_waypoints();
        // What the press said comes ahead of the order's own voice (§155.4).
        for key in std::mem::take(&mut self.input.feedback.sounds) {
            #[cfg(test)]
            self.refusals.push(key);
            if let Some(a) = &mut self.audio {
                a.play_key(key);
            }
        }
        // Under a playback the turn runs the file's packages alone
        // (`CommandManager::process_turn@0093ef10`): the order is dropped,
        // but for the speed keys, which are the watcher's own there.
        if self.playing_back() {
            if let Some(order) = &order {
                self.take_watch_speed(&order.2);
            }
            return;
        }
        if let Some(order) = order {
            if let Some(a) = &mut self.audio {
                a.on_order_in(&order, self.world.runner.sim());
            }
            println!("ORDER {order:?}");
            self.world.runner.issue(&order);
            #[cfg(test)]
            self.minted.push(order.clone());
            // A solo game processes its speed commands the turn they are
            // issued, as it does the pause (item 5299): `process_speed_*`
            // clamps the speed and `speed_set` moves the clock's frame
            // time.
            self.take_speed(&order.2);
        }
    }

    /// The press's points on the minimap: a waypoint in the seat's neon
    /// (`Console::ping_dest@007cb3d0`, item 5717), an event white (item 5756);
    /// one time, doober 1.
    fn take_waypoints(&mut self) {
        let taken = std::mem::take(&mut self.input.waypoints);
        if taken.is_empty() {
            return;
        }
        let stamp = self.world.graphic_tick as i32;
        let live = |e: &minimap::pings::Entry| minimap::pings::alive(e, stamp - e.stamp);
        self.world.waypoints.retain(live);
        let neon = minimap::pings::neon(self.input.player);
        let entry = |((x, y), ping)| minimap::pings::Entry {
            x,
            y,
            ping,
            stamp,
            times: 1,
            doober: 1,
            colour: match ping {
                crate::marks::EVENT => minimap::pings::tint_word(sim::observe::alerts::Tint::White),
                _ => neon,
            },
        };
        self.world.waypoints.extend(taken.into_iter().map(entry));
    }

    /// The speed commands of `cmds` taken by the window's clock.
    pub(super) fn take_speed(&mut self, cmds: &[rondata::commands::Command]) {
        for cmd in cmds {
            let speed = match cmd {
                rondata::commands::Command::SpeedUp => pace::speed_up(self.world.speed),
                rondata::commands::Command::SpeedDown => pace::speed_down(self.world.speed),
                rondata::commands::Command::SpeedSet { speed } => pace::speed_set(*speed),
                _ => continue,
            };
            if speed != self.world.speed {
                self.world.speed = speed;
                self.clock.set_speed(speed);
                println!("SPEED {speed}");
            }
        }
    }

    /// The watcher's speed keys over a playback, §144.2:
    /// `playback_speed` and the clock move, the game's speed stands and
    /// nothing is sent.
    pub(super) fn take_watch_speed(&mut self, cmds: &[rondata::commands::Command]) {
        for cmd in cmds {
            self.playback_speed = match cmd {
                rondata::commands::Command::SpeedUp => pace::watch_up(self.playback_speed),
                rondata::commands::Command::SpeedDown => pace::speed_down(self.playback_speed),
                rondata::commands::Command::SpeedSet { speed } => pace::speed_set(*speed),
                _ => continue,
            };
            self.clock.set_speed(self.playback_speed);
            println!("PLAYBACK SPEED {}", self.playback_speed);
        }
    }

    /// An order the window minted outside the input layer, issued as an
    /// input event's is: into the recording's turn, then the runner. Under
    /// a playback it is dropped, as [`Self::input`]'s are.
    pub(crate) fn issue_minted(&mut self, order: rondata::recgame::Order) {
        if self.playing_back() {
            return;
        }
        let order = match &mut self.recording {
            Some(rec) => match rec.order(&order, self.input.paused) {
                Some(order) => order,
                None => return,
            },
            None => order,
        };
        println!("ORDER {order:?}");
        self.world.runner.issue(&order);
        #[cfg(test)]
        self.issued.push(order);
    }
}
