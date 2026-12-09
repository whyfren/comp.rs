use crate::gui::{CompApp, State};
use eframe::egui::{self};
use rayon::iter::IntoParallelRefIterator;
use rayon::prelude::*;

use comp_rs::comp::{comp, ResizeOption};
use std::sync::atomic::Ordering;
use std::sync::Arc;
=======
use std::sync::Arc;
use std::sync::atomic::Ordering;
use comp_rs::comp::{ResizeOption,comp};
use std::sync::mpsc;
use std::thread;

use comp_rs::select::{OutPath, SelectedFile, selected_file};

impl CompApp {
    pub fn render_preview(&mut self, ui: &mut egui::Ui) {
        egui::ScrollArea::vertical()
            .max_height(ui.available_height() - 60.0)
            .show(ui, |ui| {
                for row in self.preview_file.chunks_mut(self.columns) {
                    ui.horizontal(|ui| {
                        for file in row {
                            egui::Frame::group(ui.style())
                                .corner_radius(8.0)
                                .show(ui, |ui| {
                                    ui.vertical(|ui| {
                                        ui.set_width(self.card_width);
                                        let file_name = file
                                            .path
                                            .file_name()
                                            .and_then(|n| n.to_str())
                                            .unwrap_or("unknwon");
                                        let size_mb: f64 = file.size as f64 / 1_048_576.0;

                                        let url = if cfg!(target_os = "windows") {
                                            format!("file:///{}", file.path.display())
                                        } else {
                                            format!("file://{}", file.path.display())
                                        };

                                        ui.add_sized(
                                            egui::vec2(self.card_width - 20.0, 120.0),
                                            egui::Image::new(url)
                                                .corner_radius(8.0)
                                                .maintain_aspect_ratio(true),
                                        );

                                        ui.strong(format!("{}", file_name));
                                        ui.label(format!("{:.2}MB", size_mb));
                                    });
                                });
                        }
                    });
                    ui.add_space(6.0);
                }
            });
        ui.label("we're gonna compress this list of file");

        ui.horizontal_centered(|ui| {
            ui.vertical(|ui| {
                ui.label("Output mode :");
                ui.horizontal(|ui| {
                    ui.selectable_value(&mut self.out_mode, OutPath::Beside, "Beside");
                    ui.selectable_value(&mut self.out_mode, OutPath::Folder, "Folder");
                    ui.selectable_value(&mut self.out_mode, OutPath::Replace, "Replace");
                });
            });
            ui.vertical(|ui| {
                ui.label("Compression rate :");
                ui.add(
                    egui::Slider::new(&mut self.comprs, 0..=6)
                        .text("compress scale (6 is maximum)"),
                );
            });
            ui.vertical(|ui| {
                if ui.button("Next").clicked() {
                    self.total_before = 0;
                    self.total_after = 0;
                    for file in &self.preview_file {
                        let selected: SelectedFile = selected_file(
                            &file,
                            self.out_mode,
                            self.comprs,
                            self.comp_mode.clone(),
                            ResizeOption::None,
                        );
                        self.selected_file.push(selected);
                    }

                    self.total_file = self.selected_file.len();

                    let (tx, rx) = mpsc::channel();
                    let files_to_comp = std::mem::take(&mut self.selected_file);
                    self.compressed_file.clear();

                    self.cancel.store(false, Ordering::Relaxed);
                    let cancel = Arc::clone(&self.cancel);

                    thread::spawn(move || {
                        files_to_comp.par_iter().for_each_with(tx, |tx, file| {
                            if cancel.load(Ordering::Relaxed) {
                                return;
                            }
                            let _ = tx.send((file.size, comp(file)));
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
