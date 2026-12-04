use eframe::{egui};
use crate::gui::{CompApp, State};

use comp_rs::{self, ScannedFile, scan};

impl CompApp {
    pub fn render_drop_file(&mut self, ui: &mut egui::Ui) {
        let button_size = egui::vec2(180.0, 100.0);

                    ui.horizontal(|ui|{
                        
                        if ui.add_sized(button_size, egui::Button::new("Scan Folder")).clicked() {
                            if let Some(path) = rfd::FileDialog::new().pick_folder() {
                                self.folder_path = path.display().to_string();
                                self.scanned_file = scan(self.folder_path.clone().into())
                                    .into_iter()
                                    .map(|file|(file, true))
                                    .collect();
                                self.state = State::Select;
                            }
                        };

                        ui.add_space(80.0);
                        
                        if ui.add_sized(button_size, egui::Button::new("Add Files")).clicked() {
                            if let Some(paths) = rfd::FileDialog::new() 
                                .add_filter("images", &["png","jpg", "jpeg", "webp"])
                                .pick_files()
                            {
                                self.scanned_file.clear();
                                for path in paths {
                                    let scanned_file = scan::scan_single(path);
                                    self.scanned_file.push((scanned_file, true));
                                }
                                self.folder_path = ".".into();
                                self.state = State::Select;
                            }

                        };


                    });
    }
}




