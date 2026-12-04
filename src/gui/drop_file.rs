use eframe::egui::{self, DroppedFile};
use crate::gui::{CompApp, State};

use comp_rs::{self, comp::comp, scan}; 

impl CompApp {
    pub fn render_drop_file(&mut self, ui: &mut egui::Ui) {
        let button_size = egui::vec2(120.0, 30.0);
        let available_size = egui::vec2(ui.available_width(), ui.available_height());
        let dropped_files =  ui.ctx().input(|i| i.raw.dropped_files.clone());


        if !dropped_files.is_empty() {
            for dropped in dropped_files {
                if let path = dropped.path() {
                    if path.is_dir() {
                        for file in scan(path.to_path_buf()) {
                            self.scanned_file.push((file, true));
                        } 
                    } else if comp_rs::scan::detect_file_type(path).is_some() {
                        let file = comp_rs::scan::scan_single(path.to_path_buf());
                        self.scanned_file.push((file, true));
                    }
                }
            }
            if !self.scanned_file.is_empty() {
                self.state = State::Select;
            }
        }




        ui.with_layout(egui::Layout::top_down(egui::Align::Center), |ui|{
            ui.label("Drag And Drop or select folder");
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

        });

                    // ui.horizocargntal(|ui|{
                        
                    //     if ui.add_sized(button_size, egui::Button::new("Add Files")).clicked() {
                    //         if let Some(paths) = rfd::FileDialog::new() 
                    //             .add_filter("images", &["png","jpg", "jpeg", "webp"])
                    //             .pick_files()
                    //         {
                    //             self.scanned_file.clear();
                    //             for path in paths {
                    //                 let scanned_file = scan::scan_single(path);
                    //                 self.scanned_file.push((scanned_file, true));
                    //             }
                    //             self.folder_path = ".".into();
                    //             self.state = State::Select;
                    //         }
                    //         if let Some(path) = rfd::FileDialog::new().pick_folder() {
                    //             self.folder_path = path.display().to_string();
                    //             self.scanned_file = scan(self.folder_path.clone().into())
                    //                 .into_iter()
                    //                 .map(|file|(file, true))
                    //                 .collect();
                    //             self.state = State::Select;
                    //         }
                    //     };


                    // });
    }
}




