//! **The present** (item 4696): the clock's half of it, the sim's frames
//! stepped, the drawn half on the window's surface, and ctrl alt S's shot.

use super::*;

/// Where ctrl alt S's shots go: `RON_SHOTS_DIR`, else `ScreenShots`
/// beside the saves (the original writes `.\ScreenShots`, under the
/// working directory, `Game::action_screen_shot@00588f00`).
pub(crate) fn shots_dir() -> PathBuf {
    std::env::var_os("RON_SHOTS_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            let saves = recording::saves_dir();
            saves.parent().unwrap_or(&saves).join("ScreenShots")
        })
}

/// **Ctrl alt S's shot** (item 5376, §75): `rgba`'s rows written as a BMP
/// ([`gpu::bmp`]) to the next free `shot-NNNN.bmp` in `dir`, made if it
/// is not there. The original names its file by a time stamp
/// (`String::time_stamp`); ours numbers them, as the saves are numbered.
pub(crate) fn write_screenshot(
    dir: &Path,
    rgba: &[u8],
    size: (u32, u32),
) -> Result<PathBuf, String> {
    std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    let n = (1..)
        .find(|n| !dir.join(format!("shot-{n:04}.bmp")).exists())
        .unwrap_or(1);
    let path = dir.join(format!("shot-{n:04}.bmp"));
    std::fs::write(&path, gpu::bmp(rgba, size)).map_err(|e| format!("{}: {e}", path.display()))?;
    Ok(path)
}

impl App {
    /// The present's sim half, at `now` milliseconds: the frames the clock
    /// answers due, the blend, the sound and the camera's own motion;
    /// nothing drawn (item 5292: the driver's tick is the window's).
    pub(crate) fn tick(&mut self, now: u64) {
        // A standing pause steps no frame (`check_new_frame_solo`
        // answers 0 while the bit is set); the orders go on. A
        // playing window steps the frames the clock answers due
        // (item 4696), never one a present.
        let running = self.playing && !self.input.paused && self.page.is_none();
        // A modal window stops a solo game's steps, and nothing else here:
        // the sounds go on, and the clock is not rebased at its close
        // (item 5575, §129).
        // A decided game steps none either, window or not
        // (`TurnControl::do_frame@00957dd0` returns 0 on `semaphore[0] &
        // 0x40`; item 5656, §129.1): the clock is not asked, and what the
        // person issues waits in a turn that never comes.
        let stopped = self.window_stops() || self.decided();
        // Item 4943: the bar's clock under a standing pause, at the
        // wall clock's graphic tick.
        self.world.pause = self.input.paused.then(|| frame::left::graphic_tick(now));
        // Item 4977: the panel's clock, the same wall clock.
        self.world.graphic_tick = frame::left::graphic_tick(now);
        self.input.hilite.tick = self.world.graphic_tick as i32;
        self.input.flash.now = now;
        if running && !self.running {
            self.clock.rebase(now);
        }
        self.running = running;
        if running && !stopped {
            let steps = self.clock.steps(now);
            for k in 0..steps {
                // The watcher's clock counted these frames: past the
                // file's end none of them is owed.
                let ends = self.last_of_the_file();
                self.session
                    .phase("step", || self.world.step_live(ends || k + 1 == steps));
                if ends {
                    self.end_playback();
                    break;
                }
                // The step decided the game: the present's others go.
                if self.decided() {
                    break;
                }
            }
            self.world.blend = world::Blend::Fraction(self.clock.alpha_mille(now));
            self.keep_on();
        } else {
            self.world.blend = world::Blend::Current;
        }
        let listener = self.listener();
        if let Some(a) = &mut self.audio {
            a.poll_in(
                self.world.runner.sim(),
                self.input.player,
                running,
                listener,
            );
        }
        self.read_reveal();
        if self.page.is_none()
            && self
                .end
                .watch(self.world.runner.sim().game_over(), self.input.prefs.prefs)
        {
            self.end_opened();
        }
        if self.page.is_none()
            && let Some(size) = self.size()
        {
            // What `Camera::check_scroll@008440f0` asks of the keys and
            // never of the edges (item 5384, §77). Ours' line is the
            // capture. The line and the diplomacy screen are each modal:
            // `ChatBox::exec` and `IFaceDiploBase::update_visibility` open
            // theirs with `set_modal(2)`, which counts it (item 5399,
            // §77.8); and the menu, which `MainMenuBase::exec` ends with
            // `set_modal(3)` (item 5408, §77.9); and the end window,
            // which `EndGameWin::exec` ends with `set_modal(2)` (item 5416,
            // §81); and ctrl Q's question, the original's `Popup` 4, which
            // `BasePop::exec` counts with its flags clear of `0x4100`
            // (item 5428, §85). Ours' `~` console line is `ConsoleWin`,
            // which takes the key capture and is never modal
            // (`ConsoleWin::show`; item 5445, reader D's D1).
            self.feel.gate = playfeel::KeyScroll {
                ctrl: self.input.mods.ctrl,
                alt: self.input.mods.alt,
                modal: self.modal().is_some(),
                captured: self.input.line.is_some(),
            };
            self.feel.scroll_speed = self.options.profile.scroll_speed;
            // `selecting_spot` is up under every arm, a placement's too
            // (`Options::exec@007188c0:1691`).
            self.feel.boxing = self.dragging & 1 != 0 && !self.input.armed();
            // It scrolls at an edge whatever `dragging` is (§95.1 row 34;
            // item 5517): a box drawn to the edge goes on past it, and a
            // stroke whose release a modal window took holds nothing off.
            let allow_edge =
                self.feel.gate.edges() && !self.minimap_held && self.feel.middle_drag.is_none();
            let ext = self.world.minimap.as_ref().map(|b| b.extent);
            // A hot key's pan, a step a drawn frame (§116.3).
            if let Some(to) = self.feel.pan_to
                && hotkeys::pan_step(&mut self.camera, to)
            {
                self.feel.pan_to = None;
            }
            self.feel
                .advance(&mut self.camera, now, self.cursor, size, allow_edge, ext);
        }
    }

    /// The present's drawn half, on the window's surface; `t` is when its
    /// event arrived, the frame span's start.
    pub(crate) fn present(&mut self, el: &ActiveEventLoop, t: Instant) {
        let Some((window, surface, gpu)) = self.window.take() else {
            return;
        };
        let s = window.inner_size();
        let texture = match surface.get_current_texture() {
            wgpu::CurrentSurfaceTexture::Success(t)
            | wgpu::CurrentSurfaceTexture::Suboptimal(t) => Some(t),
            _ => None,
        };
        if let Some(texture) = texture {
            let view = texture.texture.create_view(&Default::default());
            let size = (s.width, s.height);
            self.compose(&gpu, Some(&view), size);
            // Ctrl alt S's shot (item 5376, §75): the frame drawn again
            // off-screen and written, the flag toggled back.
            if self.shot_owed && self.page.is_none() {
                self.shot_owed = false;
                match self
                    .compose(&gpu, None, size)
                    .map(|p| write_screenshot(&self.args.screenshots, &p, size))
                {
                    Some(Ok(path)) => println!("SCREENSHOT {}", path.display()),
                    Some(Err(e)) => eprintln!("screenshot: {e}"),
                    None => {}
                }
            }
            gpu.queue.present(texture);
            self.presented += 1;
            if self.presented == 1 {
                self.session.mark("first pixels");
            }
        }
        self.session.span("frame", t);
        self.last_ms = t.elapsed().as_secs_f64() * 1000.0;
        if self.args.frames.is_some_and(|n| self.presented >= n) {
            el.exit();
        }
        window.request_redraw();
        self.window = Some((window, surface, gpu));
    }
}
