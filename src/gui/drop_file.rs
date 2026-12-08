use crate::gui::{CompApp, State};
use eframe::egui::{self};
use rayon::iter::IntoParallelRefIterator;
use rayon::prelude::*;
use std::path::PathBuf;
use std::sync::mpsc;
use std::thread;

use comp_rs::{self, scan};

impl CompApp {
    pub fn render_drop_file(&mut self, ui: &mut egui::Ui) {
        let button_size = egui::vec2(120.0, 30.0);
        let is_hovering = !ui.ctx().input(|i| i.raw.hovered_files.is_empty());
        let dropped_files = ui.ctx().input(|i| i.raw.dropped_files.clone());

        if !dropped_files.is_empty() {
            for dropped in dropped_files {
                let path = dropped.path();
                if path.is_dir() {
                    for file in scan(path.to_path_buf()) {
                        self.scanned_file.push((file, true));
                    }
                } else if comp_rs::scan::detect_file_type(path).is_some() {
                    let file = comp_rs::scan::scan_single(path.to_path_buf());
                    self.scanned_file.push((file, true));
                }
            }
            if !self.scanned_file.is_empty() {
                self.state = State::Select;
            }
        }

        let frame = if is_hovering {
            egui::Frame::group(ui.style())
                .fill(egui::Color32::from_rgb(80, 80, 80))
                .corner_radius(12.0)
        } else {
            egui::Frame::group(ui.style()).corner_radius(12.0)
        };

        frame.show(ui, |ui| {
            ui.set_min_size(ui.available_size());

            let top_space = ((ui.available_height() - 60.0) / 2.0).max(0.0);
            ui.vertical_centered(|ui| {
                ui.add_space(top_space);
                ui.label("Drag And Drop or select folder");
                if ui
                    .add_sized(button_size, egui::Button::new("Scan Folder"))
                    .clicked()
                {
                    if let Some(path) = rfd::FileDialog::new().pick_folder() {
                        self.folder_path = path.display().to_string();
                        self.scanned_file = scan(self.folder_path.clone().into())
                            .into_iter()
                            .map(|file| (file, true))
                            .collect();
                        self.state = State::Select;
                        let (tx, rx) = mpsc::channel();

                        let paths: Vec<PathBuf> = self
                            .scanned_file
                            .iter()
                            .map(|(f, _)| f.path.clone())
                            .collect();

                        thread::spawn(move || {
                            paths.par_iter().for_each_with(tx, |tx, _| {
                                if let Ok(reader) = image::ImageReader::open(&path) {
                                    if let Ok(img) = reader.decode() {
                                        let thumb = img.thumbnail(200, 120).to_rgba8();
                                        let size =
                                            [thumb.width() as usize, thumb.height() as usize];
                                        let color_img = egui::ColorImage::from_rgba_unmultiplied(
                                            size,
                                            thumb.as_raw(),
                                        );
                                        let _ = tx.send((path.clone(), color_img));
                                    }
                                }
                            });
                        });
                        self.thumbnail_rx = Some(rx);
                    }
                };
            });
        });
    }
}
