//! **The frame drawn** (`docs/RENDERER.md` §3.6): the scene's triangles, the
//! HUD, the score list and the live overlay over them, and the stills the
//! tests read back.

use super::*;

/// The scene's triangles at the client's state, the overlay with them.
pub(crate) struct Built {
    figures: world::Soup,
    pub(crate) textured: Vec<world::TexturedMesh>,
    /// The trees' textured faces (item 4173).
    trees: Vec<world::TexturedMesh>,
    sprites: Vec<world::SpriteDrawing>,
    /// The shadows (item 4182), one mesh a decal texture.
    shadows: Vec<world::TexturedMesh>,
    /// The burning buildings' particles (item 4233), one mesh a blend.
    particles: Vec<particle::ParticleMesh>,
    overlay: (Vec<[f32; 3]>, Vec<[f32; 3]>),
    /// The selected buildings' bands (items 4401, 4421), a layer an alpha.
    underlay: Vec<gpu::ScreenLayer>,
    /// The cities' plates (item 4410), the screen pass's layers.
    screen: Vec<gpu::ScreenLayer>,
    /// The tips' window (item 5765), over the overlay.
    top: Vec<gpu::ScreenLayer>,
    /// The wheat boxes and their texture (item 4650, §6.1).
    wheat: Option<(farms::WheatMesh, std::sync::Arc<render::silhouette::Mips>)>,
}

#[cfg(test)]
impl Built {
    /// The screen's layers, in the order they draw.
    pub(crate) fn screen_layers(&self) -> &[gpu::ScreenLayer] {
        &self.screen
    }

    /// The first of the screen's layers' points: the minimap's background.
    pub(crate) fn screen_points(&self) -> &[[f32; 3]] {
        self.screen.first().map_or(&[], |l| &l.pos)
    }
}

/// The diplomacy screen's text scale: the lobby page's (item 5333).
pub(crate) const DIPLOMACY_SCALE: i32 = 2;

/// Transient interactive overlays drawn only in live window sessions (never
/// on `--still`, `--headless`, or `--silhouette`).
pub(crate) struct LiveOverlay<'a> {
    marquee: Option<playfeel::Marquee>,
    /// The diplomacy screen's lines while it is open (item 5333), drawn
    /// over everything at [`diplomacy::origin`].
    diplomacy: Vec<String>,
    /// The help's level the tooltip reads its help at (item 5400, §80).
    verbosity: i32,
    /// The end window is open (item 5416, [`endwin`]).
    end: bool,
    /// The game menu's words and focus, drawn while `Input::menu`.
    menu: &'a gamemenu::GameMenu,
    /// The Options window, while it is open.
    options: Option<&'a optionswin::OptionsWin>,
    /// The tips' window, while it is open.
    tips: Option<&'a tipwin::TipWin>,
    /// The standing question's line (items 5298 and 5697).
    question: Option<String>,
    /// Its line, why the game ended (item 5679, [`endwin::reason`]).
    why: Option<String>,
}

#[cfg(test)]
pub(crate) fn build(
    world: &mut World,
    camera: &render::Camera,
    size: (u32, u32),
    frame_ms: f64,
    hud: Option<&input::Input>,
) -> Built {
    build_live(world, camera, size, frame_ms, hud, None)
}

fn build_live(
    world: &mut World,
    camera: &render::Camera,
    size: (u32, u32),
    frame_ms: f64,
    hud: Option<&input::Input>,
    live: Option<LiveOverlay<'_>>,
) -> Built {
    let (figures, buildings, list) =
        world.draw_list(camera, &pinned_screen(), (size.0 as i32, size.1 as i32));
    let sprites = world.sprite_drawings(&buildings, &list, camera.zoom_distance);
    // Item 4233: the burning buildings' particles, where item 4201 laid
    // stand-ins.
    let particles = world.particle_meshes(&buildings, &list, camera);
    let shadows = world.shadow_meshes(&world.shadows(&figures, &list));
    let (figures, list) = world.with_corpses(
        figures,
        &buildings,
        camera,
        &pinned_screen(),
        (size.0 as i32, size.1 as i32),
    );
    let (mut figures, textured) = world.figure_meshes(&figures, &buildings, &list);
    let trees = world.tree_textured(&mut figures);
    let wheat = world.wheat_mesh();
    // Item 4844: the debug lines only when asked for.
    let mut overlay = if world.debug_lines {
        let lines = overlay::Lines {
            frame: world.runner.frame(),
            frame_ms,
            camera: *camera,
        }
        .text();
        overlay::triangles(&lines, (size.0 as i32, size.1 as i32), 2)
    } else {
        Default::default()
    };
    let mut top = Vec::new();
    // The HUD (item 4197), over the debug overlay's quads.
    if let Some(input) = hud {
        let screen = (size.0 as i32, size.1 as i32);
        let mut p = overlay::Painter::new(screen);
        // The diplomacy screen (item 5333), over the HUD.
        let mut on_top = None;
        let scene = world.runner.scene(None);
        // What stands on a figure stands on it as drawn (`docs/PLAY.md`
        // P9): the rings and the rally lines read the drawn scene; the
        // ghost and the tooltip, which answer the sim, the scene itself.
        let drawn = world.as_drawn(scene.clone());
        let m = camera.to_screen_matrix();
        let project = |x: i32, y: i32, z: i32| {
            let a = render::camera::world_to_screen(&m, &pinned_screen(), x, y, z, Some(screen));
            (!a.off_screen).then_some((a.x, a.y))
        };
        // Item 4845: the boxes whose order the bar's cells take are not drawn.
        // Item 4970: the skull's press is the art's button. Item 5392:
        // a build page's cells while one is open.
        let cells = frame::laid_cells(world, input, screen);
        // Item 4864: the art's selected panel, where the frame is drawn,
        // writes a building's title; the plain panel then stands down.
        let art_panel = frame::console_frame(world, input.player).is_some()
            && frame::selected_panel(world, &input.selection)
                .is_some_and(|panel| !panel.title.is_empty() || !panel.group.is_empty());
        hud::paint(
            &mut p,
            input,
            &drawn,
            Some(world.runner.sim()),
            &world.names,
            screen,
            &project,
            world.debug_lines,
            &cells,
            frame::bar_laid(world, input.player),
            art_panel,
        );
        // The placement's ghost (item 4695), under the cursor while a
        // build is armed.
        let terrain = world.runner.terrain();
        let view = input::View {
            matrix: m,
            screen: pinned_screen(),
            size: Some(screen),
            scene: &scene,
            terrain: &terrain,
            sim: Some(world.runner.sim()),
            cells: &[],
            bar: false,
        };
        if let Some(g) = input.ghost(&view) {
            hud::paint_ghost(&mut p, &g, &project);
        }
        if let Some(live) = live {
            playfeel::paint_rally_points(
                &mut p,
                &input.selection,
                input.player,
                world.runner.sim(),
                &drawn,
                &terrain,
                &project,
            );
            if input.mods.shift {
                marks::paint_flags(&mut p, input, world.runner.sim(), &terrain, &project);
            }
            if let Some(m) = live.marquee {
                playfeel::paint_marquee(&mut p, m);
            }
            let of = crate::cards::Of {
                names: &world.names,
                sim: world.runner.sim(),
                player: input.player,
                verbosity: live.verbosity,
                sel: &input.selection,
            };
            if let Some(tip) = playfeel::tooltip(input.hover, &cells, &scene, &of) {
                playfeel::paint_tooltip(&mut p, &tip, screen);
            }
            if input.menu {
                gamemenu::paint(&mut p, screen, live.menu, input.hover);
            }
            if let Some(options) = live.options {
                optionswin::paint(&mut p, screen, options, input.hover);
            }
            if let Some(tips) = live.tips {
                let framed = frame::console_frame(world, input.player);
                let civ = framed.as_ref().map(|f| &*f.civ);
                top = tipwin::layers(screen, tips, input.hover, civ);
            }
            if let Some(line) = &live.question {
                hud::paint_notice(&mut p, screen, line);
            }
            if live.end {
                endwin::paint(
                    &mut p,
                    world.runner.sim(),
                    input.player,
                    screen,
                    input.hover,
                    input.prefs.prefs,
                    world
                        .frame_art
                        .as_ref()
                        .and_then(|art| art.caption_face())
                        .zip(live.why.as_deref()),
                );
            }
            if !live.diplomacy.is_empty() {
                on_top = Some(overlay::triangles_at(
                    &live.diplomacy,
                    screen,
                    DIPLOMACY_SCALE,
                    diplomacy::origin(screen),
                ));
            }
        }
        overlay.0.extend(p.pos);
        overlay.1.extend(p.col);
        if let Some((pos, col)) = on_top {
            overlay.0.extend(pos);
            overlay.1.extend(col);
        }
    }
    // Item 4581: the HUD's minimap, under the plates and the bars.
    // Item 4588: its overlays over it, the borders and the view's rectangle.
    let minimap: Vec<gpu::ScreenLayer> = hud
        .zip(world.minimap.as_ref())
        .map(|(input, back)| {
            let mut v = vec![minimap::layer(back, (size.0 as i32, size.1 as i32))];
            // `graphic_tick` taken as the frame: not established.
            let blink = world.runner.frame() & 8 != 0;
            v.extend(minimap::overlays(
                world,
                camera,
                size,
                &input.selection,
                blink,
                minimap::Stats::of(input),
            ));
            // Item 5562: a closed bar's minimap, moved with its window.
            let shift = frame::bar_shift(world, input, (size.0 as i32, size.1 as i32));
            let dx = 2.0 * shift as f32 / size.0 as f32;
            let points = v.iter_mut().flat_map(|l| &mut l.pos);
            points.for_each(|p| p[0] += dx);
            v
        })
        .unwrap_or_default();
    let underlay = hud.map_or_else(Default::default, |input| {
        selection::underlay(world, &input.selection, input.flash)
    });
    // Item 4410: a city's plate wants its name, the founding one (item
    // 4418) or a rename's; a city with none draws no plate.
    let mut screen = selection::plates(world, camera, (size.0 as i32, size.1 as i32), &|c| {
        world.runner.sim().city_name(c).map(String::from)
    });
    // Item 4694: the minimap's window, the nation's art, over the map.
    let framed = hud.and_then(|input| frame::console_frame(world, input.player));
    let mut minimap = minimap;
    if let Some(f) = &framed {
        // Item 5685: the feedback line, under every panel.
        if let Some(input) = hud {
            let at = (size.0 as i32, size.1 as i32);
            minimap.splice(0..0, frame::feedback_layers(f, world, input, at));
        }
        let line = frame::clock_line(world);
        let slots = hud.map_or_else(Vec::new, |input| frame::laid_slots(world, input));
        let on = hud.map_or_else(Vec::new, |input| frame::lit_options(world, input));
        let figures = hud.and_then(|input| frame::cap_figures(world, input.player, input.strip));
        let panel = hud.and_then(|input| frame::selected_panel(world, &input.selection));
        let caption = hud.and_then(|input| frame::caption(world, input.player));
        let screen = (size.0 as i32, size.1 as i32);
        let market = hud.map_or_else(Default::default, |input| {
            frame::market_window(world, input, &slots, screen)
        });
        if let Some(input) = hud.filter(|input| input.bar_closed) {
            let shown = frame::panels(world, input);
            let left = (shown.options || shown.library)
                .then(|| f.left_shown(shown.building, line.as_deref(), &slots, &on, &market));
            minimap.extend(f.closed_layers(screen, left, figures, caption.as_deref()));
        } else {
            minimap.extend(f.layers(
                screen,
                hud.is_some_and(|input| frame::panels(world, input).building),
                line.as_deref(),
                &slots,
                &on,
                &market,
                figures,
                panel,
                caption.as_deref(),
                hud.is_some_and(|input| frame::idle_lit(world, input.player)),
            ));
        }
        // Item 5608: a building's queue and garrison, over the bar or, with
        // it closed, over the world.
        if let Some(input) = hud {
            minimap.extend(frame::button_layers(world, input, screen));
            // Item 5617: the queue's column down the right edge.
            minimap.extend(frame::column_layers(world, input, screen));
        }
        // Item 5566: the score list above the bar's right end.
        if let Some(input) = hud {
            let at = (size.0 as i32, size.1 as i32);
            minimap.extend(frame::score_layers(f, world, input, at));
        }
    }
    screen.splice(0..0, minimap);
    if let Some(input) = hud {
        screen.extend(selection::bars(
            world,
            camera,
            (size.0 as i32, size.1 as i32),
            &input.selection,
            selection::BAR_ZOOM_LEVEL,
        ));
    }
    Built {
        figures,
        textured,
        trees,
        sprites,
        shadows,
        particles,
        overlay,
        underlay,
        screen,
        top,
        wheat,
    }
}

/// One frame drawn, its phases spans of `session`: `scene` (the draw
/// list, the sprites, the figures' meshes and the trees), `ground` (the
/// heightfield and its textured meshes, rebuilt when the terrain moves)
/// and `gpu` (the uploads, the passes and the submit).
#[allow(clippy::too_many_arguments)]
pub(crate) fn draw(
    session: &Session,
    gpu: &gpu::Gpu,
    world: &mut World,
    target: Option<&wgpu::TextureView>,
    camera: &render::Camera,
    size: (u32, u32),
    frame_ms: f64,
    hud: Option<&input::Input>,
    live: Option<LiveOverlay<'_>>,
) -> Option<Vec<u8>> {
    let b = session.phase("scene", || {
        build_live(world, camera, size, frame_ms, hud, live)
    });
    let version = world.runner.terrain().version;
    world.set_screen(camera, size);
    let (patch_version, surf_version) = session.phase("ground", || {
        world.drawn_terrain();
        (world.patch_version(), world.surf_version())
    });
    let land_hdr = world.land_hdr();
    let surf_hdr = world.surf_hdr;
    let border_hdr = world.border_hdr;
    let band_hdr = world.band_hdr;
    let objects_before_water = world.objects_under_water;
    // Item 4624: the viewer's fog, when it is drawn.
    let fog = session.phase("fog", || world.fog_mesh());
    let (t, ground, patch) = world.drawn_terrain();
    let frame = gpu::Frame {
        terrain_version: version,
        terrain: (&t.positions, &t.colours),
        ground,
        patch,
        patch_version,
        surf_version,
        land_hdr,
        surf_hdr,
        border_hdr,
        band_hdr,
        objects_before_water,
        figures: (&b.figures.positions, &b.figures.colours),
        textured: &b.textured,
        trees: &b.trees,
        overlay: (&b.overlay.0, &b.overlay.1),
        underlay: &b.underlay,
        screen: &b.screen,
        top: &b.top,
        sprites: &b.sprites,
        shadows: &b.shadows,
        particles: &b.particles,
        minimap: None,
        fog: fog.as_ref().map(|(m, v)| (&**m, *v)),
        wheat: b.wheat.as_ref().map(|(m, t)| (m, t)),
    };
    session.phase("gpu", || match target {
        Some(view) => {
            gpu.draw(view, size, camera, &frame);
            None
        }
        None => Some(gpu.still(size, camera, &frame)),
    })
}

/// **The client's still under a row** (item 4171; `docs/RENDERER.md`
/// §3.15): the frame [`draw`] draws, on its own device, from
/// `world` at `camera` — the scene [`build`] makes and the terrain
/// `drawn_terrain` gives — read back as `size`'s RGBA rows, top first, with
/// no debug overlay. A GPU is required, as the `clock` test's is.
#[cfg(test)]
pub(crate) fn still_of(
    world: &mut World,
    camera: &render::Camera,
    size: (u32, u32),
    order: gpu::SilhouetteOrder,
    format: wgpu::TextureFormat,
) -> Vec<u8> {
    still_selected(world, camera, size, order, format, &[])
}

/// [`still_of`] with slot objects `selection` selected (item 4401): their
/// underlays drawn, and no HUD, since the photograph's is masked.
#[cfg(test)]
pub(crate) fn still_selected(
    world: &mut World,
    camera: &render::Camera,
    size: (u32, u32),
    order: gpu::SilhouetteOrder,
    format: wgpu::TextureFormat,
    selection: &[sim::observe::ObjId],
) -> Vec<u8> {
    still_named(world, camera, size, order, format, selection, &|_| None)
}

/// [`still_selected`] with the cities' plates drawn (item 4410), each
/// city's name `names(city)`'s.
#[cfg(test)]
pub(crate) fn still_named(
    world: &mut World,
    camera: &render::Camera,
    size: (u32, u32),
    order: gpu::SilhouetteOrder,
    format: wgpu::TextureFormat,
    selection: &[sim::observe::ObjId],
    names: &dyn Fn(usize) -> Option<String>,
) -> Vec<u8> {
    still_minimap(world, camera, size, order, format, selection, names, false)
}

/// [`still_named`], with the HUD's minimap drawn over it when `minimap`
/// (item 4581): its background drawn first on the same GPU. The bar is
/// the window's own [`frame::laid_slots`], for an [`input::Input`] of the
/// console's seat holding `selection` (item 5427, the pass reader C's
/// F-7): **the limit** is that this `Input` has no page open, so a still
/// never shows a citizen's build page; a photograph of one needs an
/// `Input` passed in.
#[cfg(test)]
#[allow(clippy::too_many_arguments)]
pub(crate) fn still_minimap(
    world: &mut World,
    camera: &render::Camera,
    size: (u32, u32),
    order: gpu::SilhouetteOrder,
    format: wgpu::TextureFormat,
    selection: &[sim::observe::ObjId],
    names: &dyn Fn(usize) -> Option<String>,
    minimap: bool,
) -> Vec<u8> {
    let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle());
    let mut gpu = gpu::Gpu::new(&instance, None, format)
        .unwrap_or_else(|e| panic!("the still needs a GPU: {e}"));
    gpu.silhouette_order = order;
    let back = minimap.then(|| minimap::background(world, &gpu));
    let b = build(world, camera, size, 0.0, None);
    let underlay = selection::underlay(world, selection, Default::default());
    let mut screen = selection::plates(world, camera, (size.0 as i32, size.1 as i32), names);
    screen.extend(selection::bars(
        world,
        camera,
        (size.0 as i32, size.1 as i32),
        selection,
        selection::BAR_ZOOM_LEVEL,
    ));
    if let Some(back) = &back {
        screen.push(minimap::layer(back, (size.0 as i32, size.1 as i32)));
        // The still is the photograph's phase (item 4601).
        let stats = minimap::Stats::PHOTOGRAPH;
        screen.extend(minimap::overlays(
            world, camera, size, selection, true, stats,
        ));
        // Item 4694: the minimap's window over it.
        if let Some(f) = frame::console_frame(world, world::CONSOLE) {
            let line = frame::clock_line(world);
            let mut input = input::Input::new(world::CONSOLE);
            input.selection = selection.to_vec();
            let slots = frame::laid_slots(world, &input);
            let on = frame::lit_options(world, &input);
            let market =
                frame::market_window(world, &input, &slots, (size.0 as i32, size.1 as i32));
            let figures = frame::cap_figures(world, world::CONSOLE, input.strip);
            let panel = frame::selected_panel(world, selection);
            let caption = frame::caption(world, world::CONSOLE);
            screen.extend(f.layers(
                (size.0 as i32, size.1 as i32),
                frame::panels(world, &input).building,
                line.as_deref(),
                &slots,
                &on,
                &market,
                figures,
                panel,
                caption.as_deref(),
                frame::idle_lit(world, world::CONSOLE),
            ));
            // The still is the photographs', whose profile kept page 1.
            input.stat_mode = frame::score::PHOTOGRAPH_MODE;
            let at = (size.0 as i32, size.1 as i32);
            screen.extend(frame::score_layers(&f, world, &input, at));
        }
    }
    let version = world.runner.terrain().version;
    world.set_screen(camera, size);
    world.drawn_terrain();
    let (patch_version, surf_version) = (world.patch_version(), world.surf_version());
    let land_hdr = world.land_hdr();
    let surf_hdr = world.surf_hdr;
    let border_hdr = world.border_hdr;
    let band_hdr = world.band_hdr;
    let objects_before_water = world.objects_under_water;
    // Item 4624: the viewer's fog, when it is drawn.
    let fog = world.fog_mesh();
    let (t, ground, patch) = world.drawn_terrain();
    let frame = gpu::Frame {
        terrain_version: version,
        terrain: (&t.positions, &t.colours),
        ground,
        patch,
        patch_version,
        surf_version,
        land_hdr,
        surf_hdr,
        border_hdr,
        band_hdr,
        objects_before_water,
        figures: (&b.figures.positions, &b.figures.colours),
        textured: &b.textured,
        trees: &b.trees,
        overlay: (&[], &[]),
        underlay: &underlay,
        screen: &screen,
        top: &[],
        sprites: &b.sprites,
        shadows: &b.shadows,
        particles: &b.particles,
        minimap: None,
        fog: fog.as_ref().map(|(m, v)| (&**m, *v)),
        wheat: b.wheat.as_ref().map(|(m, t)| (m, t)),
    };
    let rgba = gpu.still(size, camera, &frame);
    assert_eq!(
        rgba.len(),
        (size.0 * size.1 * 4) as usize,
        "the still reads back"
    );
    rgba
}

/// **Whose fog the main view and the minimap draw** (item 4844;
/// `docs/RENDERER.md` §6.28): slot 0's in a lobby's game, whose reveal is
/// the page's (`NORMAL` on every lobby so far) and never the display's
/// (`semaphore & 0x42`, which skips `TerrainOut::render_fow`); none in the
/// harness's pair, whose pool lanes all set `StartReveal=1`, unless
/// `--fog` asks.
pub(crate) fn fog_default(lobby: bool, asked: bool) -> Option<sim::Player> {
    (lobby || asked).then_some(0)
}

/// **The minimap's background, drawn once** (item 4581), as
/// `WorldMapBackground::render` draws it: at the window's start, for a game
/// the page starts, and for a `--still` with a HUD (item 4844).
pub(crate) fn lay_minimap(world: &mut World, gpu: &gpu::Gpu) {
    world.minimap = Some(minimap::background(world, gpu));
}

/// **The window's own frame, read back** (item 4844; `docs/RENDERER.md`
/// §6.28): the draw the window and `--still` share — [`draw`] with the HUD's
/// `input` — on its own device, as the binary's `--still` makes it.
#[cfg(test)]
pub(crate) fn still_window(
    world: &mut World,
    camera: &render::Camera,
    size: (u32, u32),
    input: &input::Input,
) -> Vec<u8> {
    let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle());
    let gpu = gpu::Gpu::new(&instance, None, wgpu::TextureFormat::Rgba8Unorm)
        .unwrap_or_else(|e| panic!("the still needs a GPU: {e}"));
    let session = Session::unsampled();
    let laid = world.minimap.take();
    lay_minimap(world, &gpu);
    let rgba = draw(
        &session,
        &gpu,
        world,
        None,
        camera,
        size,
        0.0,
        Some(input),
        None,
    )
    .expect("the still reads back");
    world.minimap = laid;
    assert_eq!(
        rgba.len(),
        (size.0 * size.1 * 4) as usize,
        "the still reads back"
    );
    rgba
}

#[cfg(test)]
impl App {
    /// The frame's overlay triangles, with nothing open.
    pub(crate) fn overlay_drawn(&mut self) -> (Vec<[f32; 3]>, Vec<[f32; 3]>) {
        self.frame_built().overlay
    }

    /// The frame's bands under its buildings, by their colours.
    pub(crate) fn bands_drawn(&mut self) -> Vec<[f32; 3]> {
        let layers = self.frame_built().underlay;
        layers.into_iter().flat_map(|l| l.col).collect()
    }

    /// The frame as the window's own builder makes it.
    fn frame_built(&mut self) -> Built {
        let size = self.size().expect("a size");
        let size = (size.0 as u32, size.1 as u32);
        let live = LiveOverlay {
            marquee: None,
            diplomacy: Vec::new(),
            verbosity: self.verbosity,
            end: false,
            menu: &self.game_menu,
            options: None,
            tips: None,
            question: None,
            why: None,
        };
        let (world, input) = (&mut self.world, Some(&self.input));
        build_live(world, &self.camera, size, 0.0, input, Some(live))
    }
}

impl App {
    /// **The frame the window shows**, into `target` or read back: the
    /// page's lines while it is up, else the game under its live overlay
    /// (the marquee, the pings, the tooltip, the menu, the end's banner,
    /// the diplomacy screen). The present's, ctrl alt S's shot's (§75) and
    /// a drive's still's (item 5389, §78): one composition.
    pub(crate) fn compose(
        &mut self,
        gpu: &gpu::Gpu,
        target: Option<&wgpu::TextureView>,
        size: (u32, u32),
    ) -> Option<Vec<u8>> {
        if let Some(page) = &self.page {
            return draw_page(gpu, target, page, size);
        }
        // The minimap's press starts no stroke, and its follow may stand
        // under one of the main view's (item 5505, §115.2).
        let marquee = playfeel::Marquee::active(self.left_down, self.cursor);
        let diplomacy = self.diplomacy_lines();
        let why = self.end_line().map(String::from);
        let asked = self.input.quitting;
        let words = &self.game_menu.words;
        let question = asked.then(|| words.question(self.resigning, self.question_focus));
        let live = LiveOverlay {
            marquee,
            diplomacy,
            // None at 0, nor while the map scrolls.
            verbosity: if self.feel.scrolled {
                0
            } else {
                self.verbosity
            },
            end: self.end.open,
            menu: &self.game_menu,
            options: Some(&self.options).filter(|o| o.open),
            tips: Some(&self.tips).filter(|t| t.open),
            question,
            why,
        };
        draw(
            &self.session,
            gpu,
            &mut self.world,
            target,
            &self.camera,
            size,
            self.last_ms,
            Some(&self.input),
            Some(live),
        )
    }
}
