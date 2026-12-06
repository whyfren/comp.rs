use eframe::egui::{self};
use crate::gui::{CompApp, State};

use comp_rs::select::{OutPath, SelectedFile, selected_file};

impl CompApp {
    pub fn render_select(&mut self, ui: &mut egui::Ui) {
        let mut all_selected = !self.scanned_file.is_empty()
            && self.scanned_file.iter().all(|(_, selected)| *selected);
        if ui.checkbox(&mut all_selected, "Select all").changed() {
            for (_, selected) in &mut self.scanned_file {
                *selected = all_selected;
            }
        }

        egui::ScrollArea::vertical()
                        .max_height(ui.available_height() - 120.0)
                        .show(ui, |ui|{
            
                            for row in self.scanned_file.chunks_mut(self.columns) {
                                ui.horizontal(|ui|{
                                    for (file, is_checked) in row {
                                        egui::Frame::group(ui.style())
                                            .corner_radius(8.0)
                                            .show(ui, |ui|{
                                                ui.vertical(|ui|{
                                                    ui.set_width(self.card_width);
                                                let file_name = file.path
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
                                                ui.checkbox(is_checked, "Select");
                                                });
                                            });
                                    }
                                });
                                ui.add_space(6.0);
                            }
                        });
                    

                    // heheheheheehehea;    ahsdofhadfhapdf 
                    ui.label("Output mode :");
                    ui.horizontal(|ui|{
                        ui.selectable_value(&mut self.out_mode, OutPath::Beside, "Beside");
                        ui.selectable_value(&mut self.out_mode, OutPath::Folder, "Folder");
                        ui.selectable_value(&mut self.out_mode, OutPath::Replace, "Replace");
                    });
                    ui.add(egui::Slider::new(&mut self.comprs, 0..=6).text("oxipng compress scale"));


                    if ui.button("Next").clicked() {
                        for (file, is_checked) in &self.scanned_file {
                            if *is_checked {
                                let selected: SelectedFile = selected_file(&file, self.out_mode, self.comprs);

                                self.selected_file.push(selected);
                            }
                            
                        }
                        self.state = State::Preview;
                    }
                    
                    if ui.button("Back to Menu").clicked() {
                        self.state = State::DropFile;
                    }
                    
    }
}