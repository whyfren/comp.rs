use eframe::egui::{self};
use crate::gui::{CompApp, State};

use std::sync::mpsc::self;
use std::thread;
use comp_rs::comp::comp;

impl CompApp {
    pub fn render_preview(&mut self, ui: &mut egui::Ui) {
        ui.label("we're gonna compress this list of file:");
                    egui::scroll_area::ScrollArea::vertical()
                        .max_height(ui.available_height() - 80.0)
                        .show(ui, |ui| {


                            egui::ScrollArea::vertical()
                                .max_height(ui.available_height() - 120.0)
                                .show(ui, |ui|{
                    
                                    for row in self.selected_file.chunks_mut(self.columns) {
                                        ui.horizontal(|ui|{
                                            for file in row {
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
                                                        
                                                        ui.add(
                                                            egui::Image::new(url)
                                                                .max_width(self.card_width - 20.0)
                                                                .max_height(120.0)
                                                                .corner_radius(8.0)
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

                            
                        });

                    

                    if ui.button("Next").clicked() {
                        self.total_before = 0;
                        self.total_after = 0;
                        for file in &self.selected_file {
                            self.total_before += file.size
                        }

                        self.total_file = self.selected_file.len().clone();

                        let (tx, rx) = mpsc::channel();
                        let files_to_comp = std::mem::take(&mut self.selected_file);
                        self.compressed_file.clear();

                        thread::spawn(move || {
                            for file in files_to_comp {
                                let result = comp(&file);

                                if tx.send(result).is_err() {
                                    break;
                                }
                            }
                        });

                        self.rx = Some(rx);
                        self.state = State::Compressing;
                    }
                    
                    if ui.button("Back to Select").clicked() {
                        self.selected_file.clear();
                        self.state = State::Select;
                    }
    }
}