//! **The game the window holds**: opened, kept on disk as it goes on, saved,
//! loaded, left for the page, and whether it is decided.

use super::*;

/// The leaders' names in the game `choices` open (item 5545, §117.6), none
/// without an install's roster.
fn names_of(install: &std::path::Path, choices: &rondata::lobby::Choices) -> Vec<String> {
    rondata::lobby::Roster::read(install)
        .map(|r| choices.names(&r))
        .unwrap_or_default()
}

impl App {
    /// The window's client over `world`, opened on `page` when there is
    /// one: `main`'s, and the headless driver's (item 5292).
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn new(
        session: Session,
        world: World,
        args: Args,
        camera: render::Camera,
        instance: wgpu::Instance,
        page: Option<lobby::Page>,
        opened: Option<rondata::lobby::Choices>,
        audio: Option<audio::AudioEngine>,
    ) -> App {
        let roster = world.names.roster.clone();
        let volumes = world.volumes.clone();
        let build_volumes = world.build_volumes.clone();
        let good_volumes = world.good_volumes.clone();
        let item_volumes = world.item_volumes.clone();
        let reveal = world.fog.is_none();
        let chat_words = input::Input::words_of(&args.install);
        let end_words = endwin::reason::words(&args.install);
        let game_menu = gamemenu::GameMenu {
            words: gamemenu::Words::read(&args.install),
            ..Default::default()
        };
        let options = optionswin::OptionsWin::read(&args.install);
        let builds = world.names.builds.clone();
        let feedback = frame::feedback::Feedback {
            words: frame::feedback::Words::read(&args.install, builds),
            ..Default::default()
        };
        let names = opened.as_ref().map(|c| names_of(&args.install, c));
        let click_drag = args
            .prefs
            .as_deref()
            .map_or(input::ClickDrag::FALLBACKS, input::ClickDrag::load);
        App {
            click_drag,
            ctrl: false,
            session,
            world,
            playing: args.play,
            events: event_walk::Walk::default(),
            clock: pace::PlayClock::new(pace::speed_of(opened.as_ref()), 0),
            epoch: Instant::now(),
            cycle_clock: playfeel::CycleClock::default(),
            bare_key: None,
            middle_held: false,
            wheel_accum: (0.0, 0),
            forwarded: false,
            windows: Vec::new(),
            resigning: false,
            question_focus: None,
            game_menu,
            options,
            tips: tipwin::TipWin::default(),
            console_win: console::ConsoleWin::new(
                console::Clipboard::for_app(),
                console::words(&args.install),
            ),
            running: false,
            recording: None,
            kept: None,
            playback: None,
            playback_speed: pace::NORMAL,
            record_failed: false,
            args,
            camera,
            instance,
            window: None,
            presented: 0,
            last_ms: 0.0,
            input: input::Input {
                roster,
                volumes,
                build_volumes,
                good_volumes,
                item_volumes,
                reveal,
                chat_words,
                feedback,
                names: names.unwrap_or_default(),
                ..input::Input::new(0)
            },
            cursor: (0, 0),
            pointer: cursor::Pointer::default(),
            left_down: None,
            ping: Default::default(),
            minimap_held: false,
            mouse_capture: None,
            internal_capture: None,
            map_down: None,
            right_down: None,
            dragging: 0,
            page,
            opened,
            feel: playfeel::CameraFeel::default(),
            double_click: playfeel::DoubleClick::default(),
            suppress_click: None,
            audio,
            quit: false,
            bare: None,
            off: None,
            screen_press: false,
            diplomacy: diplomacy::Diplomacy::default(),
            end: endwin::EndWin::default(),
            end_words,
            #[cfg(test)]
            issued: Vec::new(),
            #[cfg(test)]
            menu_pressed: Vec::new(),
            #[cfg(test)]
            fed: Vec::new(),
            #[cfg(test)]
            minted: Vec::new(),
            #[cfg(test)]
            pointer_poke: None,
            #[cfg(test)]
            map_clicks: Vec::new(),
            #[cfg(test)]
            button_clicks: Vec::new(),
            #[cfg(test)]
            collapses: 0,
            shot_owed: false,
            #[cfg(test)]
            feedback: 0,
            #[cfg(test)]
            pref_changes: 0,
            #[cfg(test)]
            refusals: Vec::new(),
            verbosity: rondata::help::DEFAULT_VERBOSITY,
        }
    }

    /// A new world from the page: what the person held in the last game
    /// is not theirs in this one (`docs/PLAY.md` P3) — its selection and
    /// groups, its pause, its arms, a button or arrow held, a ping.
    pub(crate) fn forget_the_last_game(&mut self) {
        self.input = input::Input {
            roster: self.world.names.roster.clone(),
            volumes: self.world.volumes.clone(),
            build_volumes: self.world.build_volumes.clone(),
            good_volumes: self.world.good_volumes.clone(),
            item_volumes: self.world.item_volumes.clone(),
            // The display reveal (item 5437, §88.4): no fog drawn is
            // `semaphore & 0x42`, under which A's search sees all.
            reveal: self.world.fog.is_none(),
            mods: self.input.mods,
            // The chat box is one window for the program's life (§109.7).
            chat_result: self.input.chat_result,
            chat_words: std::mem::take(&mut self.input.chat_words),
            feedback: frame::feedback::Feedback {
                words: std::mem::take(&mut self.input.feedback.words),
                ..Default::default()
            },
            // The profile's, which the original keeps between games.
            strip: self.input.strip,
            bar_closed: self.input.bar_closed,
            stat_mode: self.input.stat_mode,
            stats_hidden: self.input.stats_hidden,
            // The person's own seat: a console on another leader is the last
            // game's (§116.9).
            ..input::Input::new(world::CONSOLE)
        };
        self.left_down = None;
        self.right_down = None;
        self.dragging = 0;
        self.ping = Default::default();
        self.minimap_held = false;
        self.mouse_capture = None;
        self.internal_capture = None;
        self.map_down = None;
        self.screen_press = false;
        self.diplomacy.close();
        self.end = endwin::EndWin::default();
        self.feel.middle_drag = None;
        self.feel.arrows.clear();
        self.feel.keypad.clear();
        self.world.waypoints.clear();
        self.input.flash.clear();
        self.double_click.reset();
        self.suppress_click = None;
        self.events = event_walk::Walk::default();
    }

    /// The recording's last tick: an order the person gave on the frame
    /// about to be stepped is stepped into it, unless a standing pause
    /// holds it (the window's exit and the menu's lobby). **A decided game
    /// is stepped by no end** (item 5681, `docs/CLIENT_INPUT.md` §154.3):
    /// what is issued in one waits in a turn that never comes, and its file
    /// closes without it.
    fn settle_recording(&mut self) {
        if let Some(rec) = &self.recording
            && !self.decided()
            && rec.pending(self.world.runner.frame())
        {
            if self.input.paused {
                eprintln!(
                    "saving through the last completed tick; orders waiting for resume were not applied"
                );
            } else {
                self.world.runner.step();
            }
        }
    }

    /// **The live game over**, by whichever end: its recording settled, its
    /// own file closed on its last frame (item 5500, §114), and `--record`'s
    /// file saved and the flag spent: the path holds this game, and no later
    /// Start opens another over it (`docs/PLAY.md` P3). The page's note says
    /// what became of it. With no game live it does nothing, so an end that
    /// runs twice closes once.
    pub(crate) fn close_recording(&mut self) -> Option<String> {
        self.settle_recording();
        let rec = self.recording.take()?;
        let last = self.world.runner.frame();
        let kept = self.kept.take().map(|k| k.close(&rec.snapshot(last)));
        if let Some(Err(e)) = &kept {
            eprintln!("keeping the game: {e}");
        }
        // A game recorded with no `--record` has no other file to close.
        let Some(shown) = self.args.record.take().map(|p| p.display().to_string()) else {
            return kept.map(|k| match k {
                Ok(path) => format!(
                    "GAME KEPT: {}",
                    path.file_name().unwrap_or_default().to_string_lossy()
                ),
                Err(e) => format!("GAME NOT KEPT: {e}"),
            });
        };
        Some(match rec.save(last) {
            Ok(()) => format!("RECORDING SAVED: {shown}. THE NEXT GAME IS NOT RECORDED"),
            Err(e) => {
                eprintln!("recording: {e}");
                self.record_failed = true;
                format!("RECORDING NOT SAVED: {e}")
            }
        })
    }

    /// **The live game given a file of its own** (item 5500, §114), under
    /// the profile's `RECORD_GAMES`, as `Game::run@00584590:257` asks it
    /// before `RecordGame::init_record`: `args.kept`'s directory, `None`
    /// where games are not kept. Its first write is due at once.
    pub(crate) fn keep_game(&mut self) {
        let on = self.input.prefs.prefs & endwin::RECORD_GAMES != 0;
        self.kept = match (&self.args.kept, &self.recording) {
            (Some(dir), Some(_)) if on => Some(kept::Kept::new(dir)),
            _ => None,
        };
        self.keep_on();
    }

    /// The running game's file written again when that is due.
    pub(super) fn keep_on(&mut self) {
        let frame = self.world.runner.frame();
        if let (Some(kept), Some(rec)) = (&mut self.kept, &self.recording)
            && kept.is_due(frame)
        {
            kept.write(rec.snapshot(frame));
        }
    }

    /// A new world on the window: the old one's display switches, its
    /// minimap, its lights and the start's camera, and the last game's
    /// hold forgotten (the page's Start and the menu's LOAD GAME).
    pub(super) fn adopt_world(&mut self, mut w: World) {
        w.pose = self.world.pose;
        w.sprites = self.world.sprites;
        w.trees = self.world.trees;
        w.textured = self.world.textured;
        w.debug_ground = self.world.debug_ground;
        w.debug_lines = self.world.debug_lines;
        w.fog = fog_default(true, self.args.fog);
        // Item 4844: the new game's own minimap.
        if let Some(gpu) = self.device() {
            lay_minimap(&mut w, gpu);
        }
        w.set_land_light(self.args.land_light);
        w.set_mountain_light(!self.args.mountain_flat);
        let opening = opening::camera(&w.runner.scene(Some(0)), &w.runner.terrain());
        (self.camera.loc_x, self.camera.loc_y) = (opening.loc_x, opening.loc_y);
        self.world = w;
        self.forget_the_last_game();
    }

    /// The window handed to the game at its lobby's speed, the page down.
    pub(super) fn play_from(&mut self, choices: &rondata::lobby::Choices) {
        self.input.names = names_of(&self.args.install, choices);
        self.world.speed = pace::speed_of(Some(choices));
        self.playback_speed = self.world.speed;
        self.clock = pace::PlayClock::new(self.world.speed, 0);
        self.playing = true;
        self.running = false;
        self.input.menu = false;
        // `init_rules_and_teams` makes the staging record anew.
        (self.options.open, self.options.staged) = (false, None);
        self.tips.open = false;
        self.page = None;
        self.playback = None;
        self.keep_game();
        // Ours' `StartConsole` (item 5472, §106): `Game::solo_checks`
        // shows the console window at the game's start.
        if self.args.start_console {
            self.input.line = Some(String::new());
            self.input.console = true;
        }
        // **`Game::run@00584590` :645 to :651** (run, item 5736, §162.5),
        // after `solo_checks` and before the first frame: a game that is no
        // network's, scenario's or campaign's, which ours are, a playback
        // too, opens on a tip where the profile says so.
        if self.tips.show {
            self.tips_go();
        }
    }

    /// **The menu's SAVE GAME** (item 5318, `docs/CLIENT_INPUT.md` §46): the
    /// recording so far, written to the next free file in the saves
    /// directory; the game goes on.
    pub(crate) fn save_game(&mut self) -> Result<PathBuf, String> {
        let rec = self.recording.as_ref().ok_or("this game is not recorded")?;
        std::fs::create_dir_all(&self.args.saves)
            .map_err(|e| format!("{}: {e}", self.args.saves.display()))?;
        let path = recording::next_save(&self.args.saves);
        let frame = self.world.runner.frame();
        let n = rec.save_to(&path, frame)?;
        println!(
            "SAVED {n} input packages through frame {frame}: {}",
            path.display()
        );
        Ok(path)
    }

    /// **The menu's LOAD GAME** (item 5318): the newest save replayed to
    /// its last frame and the window handed back on it. A `--record` game
    /// it replaces is saved to its file first, as the menu's Quit Game does.
    pub(crate) fn load_game(&mut self) -> Result<PathBuf, String> {
        let path = recording::newest_save(&self.args.saves)
            .ok_or_else(|| format!("no saved game in {}", self.args.saves.display()))?;
        let loaded = recording::load(&path, &self.args.install, &self.args.logs)?;
        let _ = self.close_recording();
        self.adopt_world(loaded.world);
        self.recording = Some(loaded.recording);
        self.opened = Some(loaded.choices.clone());
        self.play_from(&loaded.choices);
        println!(
            "LOADED {} at frame {}",
            path.display(),
            self.world.runner.frame()
        );
        Ok(path)
    }

    /// **The end window's View Playback** (item 5524, `docs/CLIENT_INPUT.md`
    /// §142): the game closed, and its own recording played from frame 0;
    /// over a playback, the same file again. `Game::run@00584590` :1157
    /// closes `record_game` and runs `run_playback` on that file, or on the
    /// one playing.
    pub(crate) fn view_playback(&mut self) -> Result<(), String> {
        self.settle_recording();
        let file = match (&self.recording, &self.playback) {
            (Some(rec), _) => std::sync::Arc::new(rec.snapshot(self.world.runner.frame()).bytes()?),
            (None, Some(played)) => std::sync::Arc::clone(&played.file),
            (None, None) => return Err("this game is not recorded".into()),
        };
        self.watch_file(file)
    }

    /// A recording's bytes on the window from frame 0, as a playback:
    /// nothing records it, and no order of the person's reaches it while
    /// the file runs ([`Self::playing_back`]).
    pub(crate) fn watch_file(&mut self, file: std::sync::Arc<Vec<u8>>) -> Result<(), String> {
        let (world, choices, playback) =
            recording::play_back(file, &self.args.install, &self.args.logs)?;
        let _ = self.close_recording();
        self.adopt_world(world);
        self.opened = Some(choices.clone());
        self.play_from(&choices);
        println!("PLAYBACK through frame {}", playback.last);
        self.playback = Some(playback);
        Ok(())
    }

    /// `Game::semaphore[0] & 0x10`: a file is playing.
    /// `RecordGame::read_package@00952d90` clears the bit on the first turn
    /// that finds the file at its end, the one after the closing package's,
    /// and that game is not recorded ([`Self::end_playback`]).
    pub(crate) fn playing_back(&self) -> bool {
        self.playback
            .as_ref()
            .is_some_and(|p| self.world.runner.frame() <= p.last)
    }

    /// Whether the next step is the closing package's, the last the file
    /// plays.
    pub(super) fn last_of_the_file(&self) -> bool {
        self.playback
            .as_ref()
            .is_some_and(|p| self.world.runner.frame() == p.last)
    }

    /// **The file's end** (item 5639, `docs/CLIENT_INPUT.md` §144.1), on
    /// the frame past the closing package's: without `PlaybackContinue`
    /// the game is decided, so the watcher's press and key give no order;
    /// under it the person plays on. The clock is the game's own again
    /// (§144.2): `TurnControl::do_frame_solo@009556a0` takes
    /// `timings[speed]`.
    pub(super) fn end_playback(&mut self) {
        self.clock.set_speed(self.world.speed);
        if !self.args.playback_continue {
            self.world.runner.decide_at_the_file_s_end();
        }
    }

    /// The game ends and the page opens (`docs/PLAY.md` P3): ctrl Q's
    /// question answered yes, which the menu's Quit Game asks too. Its recording is saved now,
    /// never replaced by the next Start's, and that Start opens a new world
    /// even on the same choices.
    pub(crate) fn return_to_lobby(&mut self) {
        self.input.menu = false;
        self.options.open = false;
        self.tips.open = false;
        self.playing = false;
        self.playback = None;
        let note = self.close_recording();
        if let Ok(roster) = rondata::lobby::Roster::read(&self.args.install) {
            let page = match &self.opened {
                Some(choices) => lobby::Page::on(choices.clone(), roster),
                None => lobby::Page::new(roster).unwrap_or_else(|_| {
                    lobby::Page::on(
                        rondata::lobby::Choices::blank(),
                        rondata::lobby::Roster::read(&self.args.install).expect("roster"),
                    )
                }),
            };
            self.page = Some(page);
            if let Some(page) = &mut self.page {
                page.note = note;
            }
        }
        self.opened = None;
    }

    /// **The display reveal, read live** (item 5526, `docs/CLIENT_INPUT.md`
    /// §119.5): `semaphore[0] & 0x42`, the start's reveal (no fog drawn) or
    /// the decided game, and whether the seat is out. The simulation writes
    /// both, so the window reads them ahead of each event and present.
    pub(crate) fn read_reveal(&mut self) {
        let beaten = &self.world.runner.sim().leaders.defeated;
        self.input.out = beaten.get(usize::from(self.input.play)).is_some_and(|&b| b);
        self.input.reveal = self.world.fog.is_none() || self.decided();
    }

    /// `Game::semaphore[0] & 0x40`: `Game::check_victory@005926b0` has
    /// decided the game, or a playback's end has ([`Self::end_playback`]).
    pub(crate) fn decided(&self) -> bool {
        self.world.runner.sim().leaders.victory_checked
    }
}
