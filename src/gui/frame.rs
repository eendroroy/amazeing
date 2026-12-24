//! One frame of the window: the panels, the canvas, and what clicks and keys on it do; effects that keep it moving.

use super::*;

impl App {
    /// One frame of the whole window.
    /// One frame of the whole window.
    pub(super) fn frame(&mut self, ui: &mut egui::Ui) {
        self.tick_games(ui);
        self.follow_theme(ui.ctx());
        let screen = ui.max_rect();
        let layout = Layout::of(screen.size());
        let narrow = layout == Layout::Portrait;
        self.note_touch(ui);
        look::dress(ui.ctx(), &self.style.scheme, self.style.touch);
        self.note_keyboard_focus(ui);
        look::ring_focus(ui.ctx(), &self.style.scheme, self.style.keyboard_focus);
        self.window_events(ui);
        if self.prompts.confirm.is_none() && !self.recorder.asking_abort {
            self.recording_keys(ui);
            self.shortcuts(ui);
        }
        // Before the run moves, so a run that has just started waits through the lead-in.
        self.record(ui.ctx());
        self.advance_run(ui);

        self.style.narrow = narrow;
        self.style.layout = layout;
        self.edge_panels(ui, layout);
        let (bar, bar_height_id, bar_height) = self.reserve_bottom_bar(ui);
        if layout == Layout::Desktop {
            egui::Panel::left("side")
                .default_size(SIDE_WIDTH)
                .resizable(!self.view_locked())
                .show(ui, |ui| self.side_panel(ui));
        }

        let view = self.canvas_view();
        let over = ui.available_rect_before_wrap();
        let pointed = self.show_canvas(ui, &view);
        let status = Some(self.fill_bottom_bar(ui, bar, (bar_height_id, bar_height), layout));
        if narrow {
            self.sheet_settings(ui.ctx(), over);
        }

        self.canvas_clicks(ui, &pointed, &view);
        self.drag_end_by_key(ui, &pointed);
        self.paint_cells(ui, &pointed, &view);

        self.recording_border(ui.ctx(), ui.visuals().panel_fill);
        self.windows(ui.ctx());
        self.confirm_dialog(ui.ctx());
        self.abort_dialog(ui.ctx());
        self.code_dialog(ui.ctx());

        if let Some(rect) = status {
            let stats = self.session.as_mut().and_then(Session::maze_stats);
            let difficulty = self.session.as_mut().and_then(Session::maze_difficulty);
            ui.scope_builder(egui::UiBuilder::new().max_rect(rect), |ui| {
                self.status_row(ui, pointed.hovered, stats, difficulty)
            });
        }
        self.fill_start_grid(ui.ctx());
        self.request_frames(ui.ctx(), &view);
    }

    /// Games move on, and the clock and stale messages are kept up to date.
    pub(super) fn tick_games(&mut self, ui: &egui::Ui) {
        self.tick_play(ui.input(|i| i.time));
        let now = ui.input(|i| i.time);
        self.tick_snake(ui.ctx(), now);
        self.tick_mouse(ui.ctx(), now);
        if let Some(wait) = self.play_wait() {
            ui.ctx().request_repaint_after(wait);
        }
        // A refusal made while a build was watched is stale once it ends.
        if self.prompts.error.as_deref() == Some(text::locked()) && !self.build_watched() {
            self.prompts.error = None;
        }
    }

    /// Panels follow the maze: light ones around a light scheme, dark ones otherwise.
    fn follow_theme(&self, ctx: &egui::Context) {
        let theme = if self.style.scheme.is_light() {
            egui::Theme::Light
        } else {
            egui::Theme::Dark
        };
        if ctx.theme() != theme {
            ctx.set_theme(theme);
        }
    }

    /// Controls take the sizes for fingers at the first touch and keep them. They wait for the finger to lift, so that
    /// nothing moves under it, and for a recording to end, since taller bars would resize its frame.
    fn note_touch(&mut self, ui: &egui::Ui) {
        if self.style.touch || self.view_locked() || !ui.input(|input| input.has_touch_screen()) {
            return;
        }
        // What a tap did is worked out in the frame it ends, from where things are.
        if ui.input(|input| input.pointer.any_released()) {
            ui.ctx().request_repaint();
        } else if !ui.input(|input| input.any_touches() || input.pointer.any_down()) {
            self.style.touch = true;
        }
    }

    /// The focus ring shows once Tab is pressed, and hides again at a click or touch.
    fn note_keyboard_focus(&mut self, ui: &egui::Ui) {
        self.style.keyboard_focus = ui.input(|input| {
            input
                .events
                .iter()
                .fold(self.style.keyboard_focus, |by_keyboard, event| match event {
                    egui::Event::Key {
                        key: egui::Key::Tab,
                        pressed: true,
                        ..
                    } => true,
                    egui::Event::PointerButton { pressed: true, .. } | egui::Event::Touch { .. } => false,
                    _ => by_keyboard,
                })
        });
    }

    /// What the window and the background work report: a dropped file, its size, closing, and saved files.
    fn window_events(&mut self, ui: &egui::Ui) {
        self.take_dropped_file(ui.ctx());
        if let Some(size) = ui.input(|i| i.viewport().inner_rect.map(|rect| rect.size())) {
            self.settings.set_window([size.x, size.y]);
        }
        self.snapshot.pixels_per_point = ui.ctx().pixels_per_point();
        // Closing while recording stops the recording first, so it can be saved.
        if ui.input(|i| i.viewport().close_requested()) && self.recorder.is_busy() {
            ui.ctx().send_viewport_cmd(egui::ViewportCommand::CancelClose);
            self.stop_recording();
        }
        if ui.input(|i| i.viewport().close_requested())
            && !self.prompts.close_confirmed
            && self.session.as_ref().is_some_and(|session| session.unsaved())
        {
            ui.ctx().send_viewport_cmd(egui::ViewportCommand::CancelClose);
            self.prompts.confirm = Some(Discard::Close);
        }
        self.tick_printing(ui.ctx());
        // A GIF being written has no input to wake the window with.
        if self.prompts.notice.as_deref() == Some(text::writing_gif()) {
            ui.ctx().request_repaint_after(std::time::Duration::from_millis(200));
        }
        if let Ok(saved) = self.snapshot.saved.1.try_recv() {
            match saved {
                Ok(path) => self.prompts.notice = Some(text::saved(&path)),
                Err(error) => self.prompts.error = Some(error.to_string()),
            }
        }
    }

    /// Moves a watched run and its effects on by the time since the last frame.
    pub(super) fn advance_run(&mut self, ui: &egui::Ui) {
        let options = self.forms.solve.options();
        let frozen = self.frozen();
        let shown = self.effects_shown();
        let transitions = shown
            .along
            .transitions
            .then(|| effects::transition_seconds(self.forms.speed, self.style.effect_strength));
        let glide = self.walker_glide(ui.input(|i| i.time));
        let walker = self.walker_head();
        let sides = self.sides_look();
        let pace = if self.tab.has_walker() { self.walker_speed() } else { self.forms.speed };
        if let Some(session) = &mut self.session {
            // A long pause between frames must not turn into a burst of steps.
            let elapsed = ui.input(|i| i.stable_dt).min(0.1);
            let before = session.view.steps;
            if session.is_running() && !session.is_paused() {
                session.view.watched += elapsed;
            }
            let watched = !matches!(session.view.run, session::Run::Idle);
            let building = session.build_watched();
            session.canvas.set_transitions(
                transitions.filter(|_| watched),
                if building { shown.for_build().along } else { shown.along },
                building && !shown.calm,
            );
            session.canvas.set_clocks(self.run_time, self.motion_time);
            session.canvas.show_sides(sides);
            session.canvas.set_pace(pace);
            // The passages step back a little on Snake, so the snake and its food stand out.
            session.canvas.set_dim(if self.tab == Tab::Snake { SNAKE_DIM } else { 0.0 });
            // The snake and the mouse glide between cells rather than jumping.
            let glide = glide.filter(|_| !session.is_running());
            session.canvas.set_glide(glide);
            session.tick(self.forms.speed * elapsed, options);
            if let Some(race) = &mut self.race {
                race.set_clocks(self.run_time, self.motion_time, transitions, shown.along);
                race.lanes.iter_mut().for_each(|lane| lane.canvas.set_pace(pace));
                race.tick(self.forms.speed * elapsed, session.selection());
            }
            let advance = effect_advance(frozen, elapsed, session.view.steps.saturating_sub(before), self.forms.speed);
            self.run_time += advance;
            // What moves keeps going while the run is paused.
            self.motion_time += elapsed;
            if frozen {
                let since = self.motion_time - *self.paused_at.get_or_insert(self.motion_time);
                // For a while after pausing, the newest cell keeps pulsing.
                if since < lighting::PAUSED_PULSE_SECONDS && shown.needs_light() {
                    let (ripple, pop) = (shown.ripple, shown.along.pop);
                    let mouse = walker.filter(|_| self.tab == Tab::Mouse).map(|(head, _)| head);
                    if let Some(cell) = if session.is_running() { session.focus() } else { mouse } {
                        session.canvas.pulse_at(cell, ripple, pop);
                    }
                    if let Some(race) = &mut self.race {
                        race.pulse_heads(ripple, pop);
                    }
                }
            } else {
                self.paused_at = None;
            }
            // The light follows the snake's head, or the mouse; there is no band along a route.
            let walker = walker.filter(|_| !session.is_running());
            let focus = if let Some((head, moving)) = walker {
                session.canvas.set_flow(&[]);
                (moving && shown.needs_light()).then_some(head)
            } else {
                session.follow_route();
                // The band sets off from the start once the burst from the goal has got there.
                if !session
                    .view
                    .finale
                    .is_some_and(|finale| shown.ripple && finale.running(self.motion_time))
                {
                    session.canvas.advance_flow(elapsed, self.forms.speed);
                }
                session.focus().filter(|_| session.is_running() && shown.needs_light())
            };
            self.fade.follow(focus, session.is_solving() || walker.is_some(), elapsed);
            if let Some(race) = &mut self.race {
                race.follow_lights(shown.needs_light(), elapsed);
            }
        }
    }

    /// The menu, the tool row, and the sheet, drawer or view panel the layout has.
    fn edge_panels(&mut self, ui: &mut egui::Ui, layout: Layout) {
        egui::Panel::top("menu").show(ui, |ui| self.menu_bar(ui));
        // Before the view panel, so that the tools keep the window's whole width beside it.
        self.tool_row(ui, layout);
        if layout == Layout::Portrait {
            // The tabs and the main buttons sit at the very bottom, under the thumb; the settings
            // open over the maze.
            egui::Panel::bottom("sheet").resizable(false).show(ui, |ui| self.sheet(ui));
        } else if layout == Layout::Landscape {
            // A drawer at the side holds the tabs, the settings and the main buttons.
            egui::Panel::left("drawer")
                .default_size(SIDE_WIDTH)
                .resizable(false)
                .show(ui, |ui| self.drawer(ui));
        } else {
            let mut open = self.style.view_open;
            egui::Panel::right("view")
                .default_size(view_panel::VIEW_WIDTH)
                .size_range(200.0..=360.0)
                .resizable(!self.view_locked())
                .show_collapsible(ui, &mut open, |ui| {
                    egui::ScrollArea::vertical()
                        .auto_shrink(false)
                        .show(ui, |ui| self.view_sections(ui));
                });
            // Dragging the panel's edge can close it, or open it again.
            if open != self.style.view_open && !self.view_locked() {
                self.toggle_view();
            }
        }
    }

    /// The tool row; on a phone on its side the tools share the top row with the menu.
    fn tool_row(&mut self, ui: &mut egui::Ui, layout: Layout) {
        if layout != Layout::Landscape {
            egui::Panel::top("tool row").resizable(false).show(ui, |ui| {
                // A narrow screen keeps the row for the tools and has the tabs in its sheet.
                if self.style.narrow {
                    ui.horizontal(|ui| self.tool_strip(ui, ui.available_width()));
                } else {
                    ui.horizontal(|ui| {
                        self.tab_row(ui, false);
                        // The tool groups at the right end, pushed over by their width in the frame before.
                        let id = egui::Id::unique("tool groups width");
                        let width: f32 = ui.ctx().data(|data| data.get_temp(id)).unwrap_or(0.0);
                        let room = ui.available_width();
                        ui.add_space((room - width).max(0.0));
                        let left = ui.cursor().min.x;
                        self.tool_strip(ui, room);
                        let used = ui.min_rect().right() - left;
                        if (used - width).abs() > 0.5 {
                            ui.ctx().data_mut(|data| data.insert_temp(id, used));
                            ui.ctx().request_repaint();
                        }
                    });
                }
            });
        }
    }

    /// Keeps the bottom bar's room, and returns it with the id and height its controls had last frame.
    fn reserve_bottom_bar(&mut self, ui: &mut egui::Ui) -> (egui::Rect, egui::Id, f32) {
        // The bottom bar's room is kept here, so that it reaches the window's left edge under the side
        // panel, but its controls are made after the side panel and the canvas, so the Tab key reaches
        // them in reading order: the tools, the side panel, the canvas, then the bar.
        let bar_height_id = egui::Id::unique("bottom bar height");
        let bar_height: f32 = ui
            .ctx()
            .data(|data| data.get_temp(bar_height_id))
            .unwrap_or(ui.spacing().interact_size.y + ui.spacing().item_spacing.y + STATUS_ROW);
        // On a phone on its side the bar keeps clear of the screen's edge.
        let margin = if self.style.layout == Layout::Landscape {
            2.0 * ui.spacing().window_margin.top as f32
        } else {
            BAR_MARGIN
        };
        let mut bar = egui::Rect::NOTHING;
        egui::Panel::bottom("bottom")
            .resizable(false)
            .exact_size(bar_height + margin)
            .show(ui, |ui| bar = ui.max_rect());
        (bar, bar_height_id, bar_height)
    }

    /// How the canvas is to show the maze this frame.
    pub(super) fn canvas_view(&self) -> canvas::View {
        let (effects, light) = self.lighting();
        canvas::View {
            perimeter: self.style.show_perimeter,
            seam_marks: self.style.seam_marks,
            thin_walls: self.style.thin_walls,
            walls_only: self.style.walls_only,
            text: self.mouse_text(),
            draft: self.session.as_ref().is_some_and(|session| session.draft()),
            wall_width: self.style.wall_width,
            painting: self.drags_cells(),
            locked: self.view_locked(),
            swipes: self.game.is_some() && self.style.layout.compact(),
            // The canvas keeps the video's margin only while the recorder is on.
            margin: self.recorder.on.then_some(self.recorder.settings.margin),
            effects,
            light,
            // The snake and its food stand in for the start and goal on Snake; Mouse colours its own.
            pins: (!self.tab.has_walker())
                .then(|| self.session.as_ref().map(Session::pins))
                .flatten()
                .unwrap_or_default(),
        }
    }

    /// Draws the maze, the race or the empty canvas, and returns what the pointer did on it.
    fn show_canvas(&mut self, ui: &mut egui::Ui, view: &canvas::View) -> canvas::Pointed {
        let mut pointed = canvas::Pointed::default();
        let blank = self.mouse_waits();
        egui::CentralPanel::default()
            .frame(egui::Frame::NONE)
            .show(ui, |ui| match &mut self.session {
                _ if self.race.is_some() => {
                    self.snapshot.area = ui.available_rect_before_wrap();
                    pointed = self.show_race(ui, view);
                }
                Some(session) if !blank => {
                    self.snapshot.area = ui.available_rect_before_wrap();
                    pointed = session.canvas.show(ui, view);
                }
                session => {
                    ui.painter()
                        .rect_filled(ui.max_rect(), 0.0, canvas::color(self.style.scheme.color_bg));
                    let made = session.as_ref().is_some_and(|session| !session.draft());
                    let why = if made { text::mouse_needs_rooms() } else { text::no_maze_yet() };
                    ui.centered_and_justified(|ui| ui.label(why));
                }
            });
        pointed
    }

    /// Fills the bottom bar, keeping its height for the next frame, and returns the room for the status row.
    fn fill_bottom_bar(
        &mut self,
        ui: &mut egui::Ui,
        bar: egui::Rect,
        (bar_height_id, bar_height): (egui::Id, f32),
        layout: Layout,
    ) -> egui::Rect {
        let mut bar_ui = ui.new_child(
            egui::UiBuilder::new()
                .max_rect(bar)
                .layout(egui::Layout::top_down(egui::Align::Min)),
        );
        // The status row is filled after the canvas has reported the hovered cell.
        let status = self.bottom_bar(&mut bar_ui, layout);
        let used = bar_ui.min_rect().height();
        if (used - bar_height).abs() > 0.5 {
            ui.ctx().data_mut(|data| data.insert_temp(bar_height_id, used));
            ui.ctx().request_repaint();
        }
        status
    }

    /// A swipe or click on the canvas: a step, a snake turn or a picked end.
    fn canvas_clicks(&mut self, ui: &egui::Ui, pointed: &canvas::Pointed, view: &canvas::View) {
        for &angle in &pointed.swiped {
            self.play_update(PlayMsg::Step(crate::engine::Move::Toward(angle)));
        }
        if let Some(cell) = pointed.clicked
            && !view.painting
        {
            let shift = ui.input(|i| i.modifiers.shift);
            match self.tool {
                _ if self.tab == Tab::Snake => self.snake_update(SnakeMsg::drop_at(cell)),
                _ if self.tab == Tab::Mouse => {}
                _ if self.game.is_some() => self.play_update(PlayMsg::StepAt(cell.0, cell.1)),
                Tool::Start => self.pick_end(cell, shift),
                Tool::Goal => self.pick_end(cell, true),
                _ => {}
            }
            ui.ctx().request_repaint();
        }
    }

    /// Holding F drags the source, or with Shift the destination, along with the pointer.
    fn drag_end_by_key(&mut self, ui: &egui::Ui, pointed: &canvas::Pointed) {
        if self.tab == Tab::Solve
            && self.game.is_none()
            && !ui.ctx().egui_wants_keyboard_input()
            && ui.input(|i| i.key_down(egui::Key::F))
            && let Some(cell) = pointed.hovered
        {
            let goal = ui.input(|i| i.modifiers.shift);
            if self.picked(goal).is_none_or(|node| (node.row, node.col) != cell) {
                self.pick_end(cell, goal);
                ui.ctx().request_repaint();
            }
        }
    }

    /// Cells painted by a stroke, and its end or cancelling.
    fn paint_cells(&mut self, ui: &egui::Ui, pointed: &canvas::Pointed, view: &canvas::View) {
        if let Some(session) = &mut self.session
            && view.painting
        {
            let shift = ui.input(|i| i.modifiers.shift);
            if !pointed.painted.is_empty() {
                session.draw_by_hand();
            }
            for &(row, col) in &pointed.painted {
                let present = session.canvas.maze().data[row][col];
                if let Some((value, terrain)) = self.tool.paint(present, shift) {
                    session.paint((row, col), value, terrain);
                }
            }
            if pointed.stroke_cancelled {
                session.cancel_stroke();
            } else if pointed.stroke_ended {
                session.end_stroke();
            }
            if !pointed.painted.is_empty() {
                ui.ctx().request_repaint();
            }
        }
    }

    /// Asks for another frame while something moves.
    fn request_frames(&self, ctx: &egui::Context, view: &canvas::View) {
        if self.race.as_ref().is_some_and(|race| race.is_running() && !race.paused) {
            ctx.request_repaint();
        }
        // While a run is paused the maze holds still: new frames only while something moves.
        let lit = view.light.is_some() || self.race.as_ref().is_some_and(Race::is_lit);
        let settling = self.session.as_ref().is_some_and(|session| {
            session.canvas.is_settling() || session.canvas.transitioning() || session.canvas.lights_sides()
        }) || self
            .race
            .as_ref()
            .is_some_and(|race| race.lanes.iter().any(|lane| lane.canvas.transitioning()));
        let moving = self.frozen() && self.moving(&view.effects);
        if (lit && (!self.frozen() || moving)) || settling || self.session.as_ref().is_some_and(Session::is_busy) {
            ctx.request_repaint();
        }
    }

    /// The effects to show this frame, and where their light is. While a run is watched every
    /// chosen effect follows its newest cell, Reveal, Frontier and Beacon only in a solve; once it has ended only Flow
    /// goes on, along the route found, for as long as the route shows.
    pub(super) fn lighting(&self) -> (lighting::EffectOptions, Option<Light>) {
        let (time, motion, breath) = (self.run_time, self.motion_time, self.breath());
        let strength = self.style.effect_strength;
        let chosen = self.effects_shown();
        let Some(session) = &self.session else {
            return (Effects::default().options(strength), None);
        };
        let finale = session.view.finale.filter(|finale| chosen.ripple && finale.running(motion));
        let light = |cell, fade| Light {
            cell,
            time,
            motion,
            accent: look::accent(&self.style.scheme),
            trail: match self.tab {
                Tab::Snake => Some(canvas::color(self.style.scheme.color_snake_body)),
                Tab::Mouse => Some(canvas::color(self.style.scheme.color_mouse_tail)),
                _ => None,
            },
            background: canvas::color(self.style.scheme.color_bg),
            finale,
            fade,
            breath,
        };
        // On Snake and Mouse the light goes with the head.
        if !session.is_running()
            && let Some((head, _)) = self.walker_head()
        {
            let effects = chosen.for_snake();
            if !effects.any() {
                return (Effects::default().options(strength), None);
            }
            return (effects.options(strength), Some(light(head, self.fade.level)));
        }
        if session.is_running()
            && chosen.needs_light()
            && let Some(cell) = session.focus()
        {
            let effects = if session.is_solving() { chosen } else { chosen.for_build() };
            return (effects.options(strength), Some(light(cell, self.fade.level)));
        }
        // A run just ended: its effects go around its last newest cell, while the band along the
        // route and the ripples go on in their own time.
        if chosen.needs_light()
            && let Some(cell) = self.fade.fading()
        {
            let mut effects = if self.fade.solving { chosen } else { chosen.for_build() };
            if !session.canvas.is_marked() {
                effects = effects.without_reveal();
            }
            return (effects.options(strength), Some(light(cell, self.fade.level)));
        }
        let after = chosen.after_the_run();
        let route_end = session.flow_route().last().copied();
        let flowing = after.along.flow && route_end.is_some();
        let flooding = after.along.flow && session.canvas.is_flooding();
        let cell = route_end.or_else(|| session.canvas.node(0, 0));
        match cell {
            // The band along the route runs for as long as the route shows; a build's flood lasts
            // while its cells settle.
            Some(cell) if flowing || flooding || finale.is_some() => (after.options(strength), Some(light(cell, 1.0))),
            _ => (Effects::default().options(strength), None),
        }
    }

    /// The bottom bar's controls, and where the status row goes: on a phone the playback and status
    /// rows; otherwise the main buttons at the left end, as wide as the side panel, beside them.
    pub(super) fn bottom_bar(&mut self, ui: &mut egui::Ui, layout: Layout) -> egui::Rect {
        if layout.compact() {
            return self.bottom_rows(ui);
        }
        ui.horizontal(|ui| {
            ui.allocate_ui_with_layout(
                egui::vec2(SIDE_WIDTH - 16.0, 2.0 * ui.spacing().interact_size.y),
                egui::Layout::top_down(egui::Align::Min).with_main_align(egui::Align::Center),
                |ui| self.tab_actions(ui),
            );
            ui.separator();
            ui.vertical(|ui| self.bottom_rows(ui)).inner
        })
        .inner
    }

    /// How the sides the mouse first sees show, if they do: on Mouse with its own Reveal on, but never under None.
    pub(super) fn sides_look(&self) -> Option<canvas::SideLook> {
        let shown =
            self.tab == Tab::Mouse && self.style.mouse_reveal && self.style.effects_mode != lighting::EffectMode::None;
        shown.then(|| canvas::SideLook {
            seconds: effects::side_seconds(self.mouse.speed),
            strength: self.style.effect_strength,
            still: self.effects_shown().calm,
        })
    }

    /// The effects drawn.
    pub(super) fn effects_shown(&self) -> Effects {
        self.style.effects.shown()
    }

    /// Whether something drawn moves on its own while a run is paused, with `effects`: a fade
    /// still coming in or going, the burst crossing, or what [`canvas::Canvas::is_moving`] counts.
    pub(super) fn moving(&self, effects: &lighting::EffectOptions) -> bool {
        let motion = self.motion_time;
        let shown = effects.effects;
        let pulsing = (shown.torch || shown.ripple || shown.along.pop)
            && self.paused_at.is_some_and(|at| motion - at < lighting::PAUSED_PULSE_SECONDS);
        let fading = (0.0..1.0).contains(&self.fade.level) && self.fade.fading().is_some();
        let session = self.session.as_ref().is_some_and(|session| {
            session.canvas.is_moving(effects, motion) || session.view.finale.is_some_and(|f| f.running(motion))
        });
        pulsing || fading || session || self.race.as_ref().is_some_and(|race| race.is_moving(effects, motion))
    }

    /// How strongly the torch shows: it breathes for a while after a run is paused.
    pub(super) fn breath(&self) -> f32 {
        self.paused_at.map_or(1.0, |at| lighting::paused_breath(self.motion_time - at))
    }

    /// Whether the run or the race on screen is paused, which stops the run's clock.
    pub(super) fn frozen(&self) -> bool {
        let session = self
            .session
            .as_ref()
            .is_some_and(|session| session.is_running() && session.is_paused());
        let walker = self.walker_started() && self.walker_paused();
        session || walker || self.race.as_ref().is_some_and(|race| race.is_running() && race.paused)
    }
}

/// How far the effects' clock moves this frame, in seconds: as long as the frame while a run goes
/// on or nothing runs, and while it is paused, a step's time for each step shown, at most a
/// frame's worth so that one slow step does not outlast the effects it starts.
pub(super) fn effect_advance(frozen: bool, elapsed: f32, stepped: usize, speed: f32) -> f32 {
    if frozen { (stepped as f32 / speed.max(1.0)).min(0.1) } else { elapsed }
}
