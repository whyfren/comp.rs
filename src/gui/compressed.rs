use crate::gui::{CompApp, State, card};
use eframe::egui::{self};

impl CompApp {
    pub fn render_compressed(&mut self, ui: &mut egui::Ui) {
        // self.total_after = 0;
        let size_after = self.total_after as f64 / 1_048_576.0;
        let size_before = self.total_before as f64 / 1_048_576.0;
        let save = size_before - size_after;

        ui.label(format!("Before: {:.2}MB", size_before));
        ui.label(format!("After: {:.2}MB", size_after));
        ui.label(format!("Save {:.2}MB memory", save));
        ui.label(format!("Done in: {:.2}s", self.compress_time));

        egui::ScrollArea::vertical()
            .max_height(ui.available_height() - 120.0)
            .show(ui, |ui| {
                for row in self.compressed_file.chunks_mut(self.columns) {
                    ui.horizontal(|ui| {
                        for file in row {
                            card::render_single_card(
                                ui,
                                file.orig_path.as_path(),
                                file.size,
                                self.card_width,
                                &self.color,
                                &self.thumbnails,
                                None,
                            );
                        }
                    });
                    ui.add_space(6.0);
                }
            });

        if ui.button("Back to menu").clicked() {
            self.state = State::DropFile;
            self.thumbnails.clear();
            self.compressed_file.clear();
            self.scanned_file.clear();
            self.selected_file.clear();
            self.preview_file.clear();
        }
    }
}
