use crate::gui::{CompApp, State};
use eframe::{egui::{self}};
use rayon::iter::IntoParallelRefIterator;
use rayon::prelude::*;

use crate::gui::card;

use comp_rs::comp::{ResizeOption, comp};
use std::sync::mpsc;
use std::thread;
use std::time::Instant;

use comp_rs::select::{OutPath, SelectedFile, selected_file};

impl CompApp {
    pub fn render_preview(&mut self, ui: &mut egui::Ui) {
        egui::ScrollArea::vertical()
            .max_height(ui.available_height() - 120.0)
            .show(ui, |ui| {
                for row in self.preview_file.chunks(self.columns) {
                    ui.horizontal(|ui| {
                        for file in row {
                            card::render_single_card(
                                ui,
                                file.path.as_path(),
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

        // ui.label("we're gonna compress this list of file");

        ui.horizontal_centered(|ui| {
            ui.vertical(|ui| {
                ui.label("Output mode :");
                ui.vertical(|ui| {
                    ui.selectable_value(&mut self.out_mode, OutPath::Beside, "Beside")
                        .on_hover_ui(|ui|{
                            ui.strong("Beside");
                            ui.label("Make a new file besides your actual file with an extended `_comp` filename");
                        });
                    ui.selectable_value(&mut self.out_mode, OutPath::Folder, "Folder")
                        .on_hover_ui(|ui|{
                            ui.strong("Folder");
                            ui.label("Make a new folder called `Compressed/` for your files");
                        });
                    ui.selectable_value(&mut self.out_mode, OutPath::Replace, "Replace")
                        .on_hover_ui(|ui|{
                            ui.strong("Replace");
                            ui.label("Replace your image file with a compressed one");
                        });
                });
            });
            ui.vertical(|ui| {
                ui.label("Compression rate :");
                ui.add(egui::Slider::new(&mut self.comprs, 0..=6)).on_hover_ui(|ui|{
                    ui.strong("Compression Rate");
                    ui.label("Range from 0 - 6");
                    ui.label("0 is the minumum compress, 6 is maximum compress");
                });
                ui.label("compress scale (6 is maximum)")
            });
            ui.vertical(|ui| {
                ui.label("Resolution");
                ui.selectable_value(&mut self.resize, crate::gui::ResizeOptionGUI::None, "Original")
                    .on_hover_ui(|ui|{
                        ui.strong("Original");
                        ui.label("Doesn't change your resolution");
                    });
                ui.selectable_value(&mut self.resize, crate::gui::ResizeOptionGUI::Percentage(50), "50% Size").on_hover_ui(|ui|{
                        ui.strong("50% Size");
                        ui.label("Cut the resolution of your file by half");
                        ui.label("Example:");
                        ui.label("4K will be 2K");
                    });
                ui.selectable_value(&mut self.resize, crate::gui::ResizeOptionGUI::MaxDimension(1080, 1080), "HD").on_hover_ui(|ui|{
                        ui.strong("HD Max Size");
                        ui.label("Crop ALL files beyond HD resolution to HD");
                        ui.label("Keep the resolution if the file resolution below HD");
                    });
                ui.selectable_value(&mut self.resize, crate::gui::ResizeOptionGUI::MaxDimension(1920, 1920), "Full HD").on_hover_ui(|ui|{
                        ui.strong("Full HD Max Size");
                        ui.label("Crop ALL files beyond FHD resolution to Full HD");
                        ui.label("Keep the resolution if the file resolution below Full HD");
                    });
            });
            ui.vertical(|ui| {
                if ui.button("Compress").clicked() {
                    self.total_before = 0;
                    self.total_after = 0;
                    self.timer = Instant::now();

                    let resize = match self.resize {
                        crate::gui::ResizeOptionGUI::None => {
                            ResizeOption::None
                        }
                        crate::gui::ResizeOptionGUI::Percentage(p) => {
                            ResizeOption::Percentage(p)
                        }
                        crate::gui::ResizeOptionGUI::MaxDimension(w, h) => {
                            ResizeOption::MaxDimension(w, h)
                        }
                    };

                    for file in &self.preview_file {
                        let selected: SelectedFile = selected_file(
                            &file,
                            self.out_mode,
                            self.comprs,
                            self.comp_mode.clone(),
                            resize,
                        );
                        self.selected_file.push(selected);
                        self.total_before += file.size
                    }

                    comp_rs::select::resolve_path_conflict(&mut self.selected_file);

                    self.total_file = self.selected_file.len().clone();

                    let (tx, rx) = mpsc::channel();
                    let files_to_comp = std::mem::take(&mut self.selected_file);
                    self.compressed_file.clear();

                    thread::spawn(move || {
                        files_to_comp.par_iter().for_each_with(tx, |tx, file| {
                            let result = comp(file);
                            let _ = tx.send(result);
                        });
                    });

                    self.rx = Some(rx);
                    self.state = State::Compressing;
                }

                if ui.button("Back to Select").clicked() {
                    self.selected_file.clear();
                    self.preview_file.clear();
                    self.state = State::Select;
                }
            });
        });
    }
}
