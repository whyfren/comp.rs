use eframe::egui::{self};
use crate::gui::{CompApp, State};
use comp_rs::{ScannedFile};

impl CompApp {
    pub fn render_select(&mut self, ui: &mut egui::Ui) {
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
                    ui.horizontal(|ui|{
                        ui.vertical(|ui|{
                            if ui.button("Select ALL").clicked() {
                                self.scanned_file.iter_mut().for_each(|(_, is_checked)| *is_checked = true);
                            }
                            if ui.button("Un-Select ALL").clicked() {
                                self.scanned_file.iter_mut().for_each(|(_, is_checked)| *is_checked = false);
                            }

                        });
                        ui.vertical(|ui|{
                            if ui.button("Next").clicked() {
                                for (file, is_checked) in &self.scanned_file {
                                    if *is_checked {
                                        let preview: ScannedFile = ScannedFile { path: (file.path).clone(), size: (file.size), file_type: (file.file_type) };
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
                            }
                        });
                    });
                    ui.vertical(|ui|{

                    });

                    
                    
    }
}