//! Actions that could lose unsaved work: asking first, then carrying them out.

use super::text;
use super::*;

impl App {
    /// Carries out `action`, first asking if it would lose unsaved changes.
    pub(super) fn request(&mut self, ctx: &egui::Context, action: Discard) {
        if self.refused_while_watched(&action) {
            return;
        }
        if self.session.as_ref().is_some_and(|session| session.unsaved()) {
            self.prompts.confirm = Some(action);
        } else {
            self.perform(ctx, action);
        }
    }

    /// Whether `action` would change the maze or its settings while a build is watched, saying so if it would.
    pub(super) fn refused_while_watched(&mut self, action: &Discard) -> bool {
        let refused = self.build_watched() && !matches!(action, Discard::Close);
        if refused {
            self.prompts.error = Some(text::locked().to_owned());
        }
        refused
    }

    pub(super) fn perform(&mut self, ctx: &egui::Context, action: Discard) {
        if self.refused_while_watched(&action) {
            return;
        }
        self.prompts.notice = None;
        match action {
            Discard::Load(path) => self.load(path),
            #[cfg(any(target_arch = "wasm32", test))]
            Discard::Read(path, bytes) => match crate::file::parse_maze(&String::from_utf8_lossy(&bytes)) {
                Ok(maze) => self.show(path, maze),
                Err(error) => self.prompts.error = Some(text::invalid_maze_file(&path, &error)),
            },
            Discard::Sample(name) => self.open_sample(name),
            Discard::Resize => {
                self.new_grid();
            }
            Discard::Fill(size) => self.lay_out_to_fill(size),
            Discard::Generate(animate) => self.generate_maze(animate),
            Discard::Code(code) => self.make_from_code(&code),
            Discard::Contest { size, seed } => self.show_contest_maze(size, seed),
            Discard::Close => {
                self.prompts.close_confirmed = true;
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            }
        }
    }

    pub(super) fn confirm_dialog(&mut self, ctx: &egui::Context) {
        let Some(action) = self.prompts.confirm.clone() else { return };
        let mut answer = None;
        let modal = egui::Modal::new(egui::Id::unique("discard")).show(ctx, |ui| {
            ui.label(text::discard_ask());
            ui.horizontal(|ui| {
                if ui.button(text::discard()).clicked() {
                    answer = Some(true);
                }
                if ui.button(text::cancel()).clicked() {
                    answer = Some(false);
                }
            });
        });
        if modal.should_close() {
            answer = answer.or(Some(false));
        }
        if let Some(discard) = answer {
            self.prompts.confirm = None;
            if discard {
                self.perform(ctx, action);
            }
        }
    }
}
