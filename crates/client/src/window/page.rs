//! **The lobby page in the window** (item 4184): its keys, its clicks, what
//! an outcome of it does, and the page drawn.

use super::*;

/// **The lobby page drawn** (item 4184): its lines in the overlay's font
/// on an empty frame — no terrain, no figure — into `target`, or read back
/// when there is none.
pub(crate) fn draw_page(
    gpu: &gpu::Gpu,
    target: Option<&wgpu::TextureView>,
    page: &lobby::Page,
    size: (u32, u32),
) -> Option<Vec<u8>> {
    let lines = page.lines(lobby::room(size.1 as i32));
    let overlay = overlay::triangles(&lines, (size.0 as i32, size.1 as i32), 2);
    let frame = gpu::Frame {
        terrain_version: u32::MAX,
        patch_version: u32::MAX,
        surf_version: u32::MAX,
        land_hdr: true,
        surf_hdr: true,
        border_hdr: true,
        band_hdr: true,
        objects_before_water: true,
        terrain: (&[], &[]),
        ground: &[],
        patch: &[],
        figures: (&[], &[]),
        textured: &[],
        trees: &[],
        overlay: (&overlay.0, &overlay.1),
        underlay: &[],
        screen: &[],
        sprites: &[],
        shadows: &[],
        particles: &[],
        minimap: None,
        fog: None,
        wheat: None,
    };
    let camera = pinned_camera();
    match target {
        Some(view) => {
            gpu.draw(view, size, &camera, &frame);
            None
        }
        None => Some(gpu.still(size, &camera, &frame)),
    }
}

impl App {
    /// A note under the page's rows.
    pub(crate) fn page_note(&mut self, note: String) {
        if let Some(page) = &mut self.page {
            page.note = Some(note);
        }
    }

    /// Handle an outcome produced by a lobby key press or mouse click.
    pub(crate) fn apply_page_outcome(&mut self, outcome: lobby::Outcome) {
        let Some(choices) = self.page.as_ref().map(|p| p.choices.clone()) else {
            return;
        };
        match outcome {
            lobby::Outcome::Event(e) => println!("LOBBY {e:?}"),
            lobby::Outcome::Refused(e, why) => println!("LOBBY refused {e:?}: {why}"),
            lobby::Outcome::Nothing => {}
            lobby::Outcome::Start => {
                if self.opened.as_ref() != Some(&choices) {
                    let game = world::Game::Page(Box::new(choices.clone()));
                    match World::open_game(&self.args.install, &self.args.logs, game) {
                        Ok(w) => {
                            self.adopt_world(w);
                            self.opened = Some(choices.clone());
                        }
                        Err(e) => {
                            self.page_note(e);
                            return;
                        }
                    }
                }
                // The still's default frame is no game's start (§78.6): a
                // Start with no `--frame` opens on the game's own.
                let mut frame = if self.args.frame_named {
                    self.args.frame
                } else {
                    0
                };
                // Every window game is recorded (item 5318): `--record`
                // names a file for its end, and the menu's SAVE GAME
                // writes it so far. A lobby the window cannot record (no
                // person in slot 0) still starts, with no save.
                let leader = self.input.leader_options(0);
                let opened = match &self.args.record {
                    Some(path) => recording::Recording::open(
                        path,
                        &choices,
                        &self.args.install,
                        leader.clone(),
                    ),
                    None => {
                        recording::Recording::begin(&choices, &self.args.install, leader.clone())
                    }
                };
                match opened {
                    Ok(recording) => {
                        self.recording = Some(recording);
                        self.world.runner.issue(&(0, 0, vec![leader]));
                        frame = frame.max(1);
                    }
                    Err(e) if self.args.record.is_some() => {
                        eprintln!("recording: {e}");
                        self.page_note(e);
                        return;
                    }
                    Err(e) => println!("not recorded, no save: {e}"),
                }
                self.session
                    .phase("run to the frame", || self.world.run_to(frame));
                println!("LOBBY start, at frame {}", self.world.runner.frame());
                self.play_from(&choices);
            }
        }
    }

    /// A key on the lobby page: Escape quits, Enter on its last row starts
    /// the game from its choices; every other key is the page's.
    pub(crate) fn page_key(&mut self, key: &Key) {
        let k = match key {
            Key::Named(NamedKey::Escape) => {
                self.quit = true;
                return;
            }
            Key::Named(NamedKey::ArrowUp) => lobby::Key::Up,
            Key::Named(NamedKey::ArrowDown) => lobby::Key::Down,
            Key::Named(NamedKey::ArrowLeft) => lobby::Key::Left,
            Key::Named(NamedKey::ArrowRight) => lobby::Key::Right,
            Key::Named(NamedKey::Enter) => lobby::Key::Enter,
            Key::Named(NamedKey::Backspace) => lobby::Key::Backspace,
            Key::Named(NamedKey::Space) => lobby::Key::Char(' '),
            Key::Character(c) => match c.chars().next() {
                Some(ch) => lobby::Key::Char(ch),
                None => return,
            },
            _ => return,
        };
        let outcome = match self.page.as_mut() {
            Some(page) => page.key(k),
            None => return,
        };
        self.apply_page_outcome(outcome);
    }

    /// A mouse click on the lobby page: left-click activates or increments a
    /// row (and clicks Start), right-click decrements a setting row.
    pub(crate) fn page_click(&mut self, y: i32, right: bool) {
        let Some(screen_h) = self.size().map(|(_, h)| h.max(0) as usize) else {
            return;
        };
        let scale = 2usize;
        let room = lobby::room(screen_h as i32);
        let outcome = {
            let Some(page) = self.page.as_mut() else {
                return;
            };
            // The rows stay under the pointer (§78.6).
            page.hold(room);
            let line_count = page.lines(room).len();
            let Some(line_idx) = playfeel::lobby_line_at(y, line_count, scale as i32) else {
                return;
            };
            let Some(row_idx) = page.row_at_line(room, line_idx) else {
                return;
            };
            page.click_row(row_idx, right)
        };
        self.apply_page_outcome(outcome);
    }
}
