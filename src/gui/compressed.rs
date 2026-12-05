use eframe::egui::{self};
use crate::gui::{CompApp, State};

impl CompApp {
    pub fn render_compressed(&mut self, ui: &mut egui::Ui) {
        // self.total_after = 0;
                    let size_after = self.total_after as f64 / 1_048_576.0;
                    let size_before = self.total_before as f64 / 1_048_576.0;
                    let save = size_before - size_after;
                    

                    ui.label(format!("before: {:.2}MB", size_before));
                    ui.label(format!("after: {:.2}MB", size_after));
                    ui.label(format!("save {:.2}MB memory", save));

                    egui::scroll_area::ScrollArea::vertical()
                        .max_height(ui.available_height() - 50.0)
                        .show(ui, |ui| {


                            egui::ScrollArea::vertical()
                                .max_height(ui.available_height() - 120.0)
                                .show(ui, |ui|{
                    
                                    for row in self.compressed_file.chunks_mut(self.columns) {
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

                            
                        });

                    if ui.button("Back to menu").clicked() {
                        self.state = State::DropFile;
                        self.compressed_file.clear();
                        self.scanned_file.clear();
                        self.selected_file.clear();
                    }
    }
}