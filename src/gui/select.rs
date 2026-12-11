use crate::gui::{CompApp, State, card};
use comp_rs::ScannedFile;
use eframe::egui::{self};

impl CompApp {
    pub fn render_select(&mut self, ui: &mut egui::Ui) {
        egui::ScrollArea::vertical()
            .max_height(ui.available_height() - 120.0)
            .show(ui, |ui| {
                for row in self.scanned_file.chunks_mut(self.columns) {
                    ui.horizontal(|ui| {
                        for (file, is_checked) in row {
                            if card::render_single_card(
                                ui,
                                file.path.as_path(),
                                file.size,
                                self.card_width,
                                &self.color,
                                &self.thumbnails,
                                Some(*is_checked),
                            )
                            .interact(egui::Sense::click())
                            .on_hover_cursor(egui::CursorIcon::PointingHand)
                            .clicked()
                            {
                                *is_checked = !*is_checked;
                            }
                        }
                    });
                    ui.add_space(6.0);
                }
            });

        ui.horizontal(|ui| {
            if ui.button("Select ALL").on_hover_text("Select ALL Selectable file").clicked() {
                self.scanned_file
                    .iter_mut()
                    .for_each(|(_, is_checked)| *is_checked = true);
            }
            if ui.button("Un-Select ALL").on_hover_text("Un-Select ALL Selectable file").clicked() {
                self.scanned_file
                    .iter_mut()
                    .for_each(|(_, is_checked)| *is_checked = false);
            }

            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.button("Next").clicked() {
                    self.preview_file.clear();
                    for (file, is_checked) in &self.scanned_file {
                        if *is_checked {
                            let preview: ScannedFile = ScannedFile {
                                path: (file.path).clone(),
                                size: (file.size),
                                file_type: (file.file_type),
                            };
                            self.preview_file.push(preview);
                            // let selected: SelectedFile = selected_file(&file, self.out_mode, self.comprs, self.comp_mode.clone());
                            // self.selected_file.push(selected);
                        }
                    }
                    self.state = State::Preview;
                }

                if ui.button("Back to Menu").clicked() {
                    self.state = State::DropFile;
                    self.scanned_file.clear();
                    self.thumbnails.clear();
                }
            });
        });

        // heheheheheehehea;    ahsdofhadfhapdf
    }
}
