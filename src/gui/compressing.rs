use eframe::egui::{self};
use crate::gui::{CompApp, State};

use std::sync::mpsc::self;

impl CompApp {
    pub fn render_compressing(&mut self, ui: &mut egui::Ui) {
        ui.label("comprs is compressing...");
                    ui.label(format!("{}/{} files done", self.compressed_file.len(), self.total_file)); 
                    ui.spinner();

                    let progress = if self.total_file > 0 {
                        self.compressed_file.len() as f32 / self.total_file as f32
                    } else {
                        0.0
                    };

                    ui.add(egui::ProgressBar::new(progress).show_percentage());

                    egui::ScrollArea::vertical().show(ui, |ui|{
                        for file in &self.compressed_file {
                            // let size_after = self.total_after as f64 / 1_048_576.0;
                            // let size_before = self.total_before as f64 / 1_048_576.0;
                            // let save = size_before - size_after;

                            // ui.label(format!("before: {:.2}MB", size_before));
                            // ui.label(format!("after: {:.2}MB", size_after));
                            // ui.label(format!("save {:.2}MB memory", save));
                            let size_mb = file.size as f64 / 1_048_576.0;
                            ui.label(format!("✓ {} ({:.2} MB)", file.path.display(), size_mb));
                        }
                    });

                    
                    
                    if let Some(rx) = &self.rx {
                        match rx.try_recv() {
                            Ok(Ok(compressed)) => { 
                                self.total_after += compressed.size.clone();
                                self.compressed_file.push(compressed);
                            }
                            Ok(Err(err)) => {
                                println!("Error Compressing: {:?}", err);
                            }
                            Err(mpsc::TryRecvError::Empty) => {

                            }
                            Err(mpsc::TryRecvError::Disconnected) => {
                                self.rx = None;
                                self.state = State::Compressed;
                            }
                        }
                    }
                    
                    ui.ctx().request_repaint();
    }
}