use comp_rs::select::SelectedFile;
use eframe::{Frame, egui};
use comp_rs::{self, ScannedFile, scan};
use comp_rs::comp::{CompError, CompressedFile, comp};

#[derive(Default)]
pub enum State {
    #[default]
    MainMenu, 
    Select,
    Preview,
    Compressing,
    Compressed,
}


pub struct CompApp {
    state: State,
    // ui: ui,?
    folder_path: String,
    scanned_file: Vec<(ScannedFile, bool)>,
    selected_file: Vec<SelectedFile>,
    compressed_file: Vec<CompressedFile>
}

impl eframe::App for CompApp {
    


    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show_inside(ui, |ui| {
            match self.state {
                State::MainMenu => {
                    ui.heading("comp-rs Image Compressor");
                    ui.text_edit_singleline(&mut self.folder_path);
                    if ui.button("Scan Folder").clicked() {
                        self.scanned_file = scan(self.folder_path.clone().into())
                            .into_iter()
                            .map(|file|(file, true))
                            .collect();
                        self.state = State::Select;
                    }
                }
                State::Select => {
                    ui.heading("comp-rs Image Compressor");

                    for (file, is_checked) in &mut self.scanned_file {
                        let size_mb: f64 = file.size as f64 / 1_048_576.0;
                        let label: String = format!("Path = {} size = {:.2}MB", file.path.display(), size_mb);

                        ui.checkbox(is_checked, label);
                    }


                    if ui.button("Preview").clicked() {
                        for (file, is_checked) in &self.scanned_file {
                            if *is_checked {
                                let selected: SelectedFile = SelectedFile{
                                    path: file.path.clone(),
                                    file_type: file.file_type,
                                    size: file.size,
                                    comprs: 100,
                                    out_path: file.path.clone(),
                                };

                                self.selected_file.push(selected);
                            }
                            
                        }
                        self.state = State::Preview;
                    }
                    
                    if ui.button("Back to Menu").clicked() {
                        self.state = State::MainMenu;
                    }
                    
                }
                State::Preview => {
                    ui.heading("comp-rs Image Compressor");
                    ui.label("we're gonna compress this list of file:");
                    for file in &self.selected_file {
                        let label = format!("{}", file.path.display()) ;
                        ui.label(format!("{}", label));
                    }

                    if ui.button("Compress").clicked() {
                        for file in &self.selected_file {
                            // if *is_checked {
                            //     let selected: SelectedFile = SelectedFile{
                            //         path: file.path.clone(),
                            //         file_type: file.file_type,
                            //         size: file.size,
                            //         comprs: 100,
                            //         out_path: file.path.clone(),
                            //     };

                            //     self.selected_file.push(selected);
                            // }



                            
                        }
                        self.state = State::Compressing;
                    }
                    
                    if ui.button("Back to Preview").clicked() {
                        self.state = State::Preview;
                    }

                }
                State::Compressing => {
                    ui.heading("comp-rs Image Compressor");
                    ui.label("comp-rs is compressing..."); 
                    for file in &self.selected_file {
                        let compressed = comp(file);
                        ui.label(format!("Done Compressing {},  out file {}", file.path.display(), file.out_path.display())); 
                    }

                }
                State::Compressed => {
                    ui.heading("comp-rs Image Compressor");
                    // gua gatau syntax text biasa jir, males nyari di library
                    // Halaman 4: Laporan hasil kompresi (sebelum vs sesudah, total hemat berapa MB)
                }
            }
            
        });
    }
}

impl Default for CompApp {
    fn default() -> Self {
        Self {
            state: State::MainMenu,
            folder_path: ".".to_string(),
            scanned_file: Vec::new(),
            selected_file: Vec::new(),
            compressed_file: Vec::new(),
        }
    }
}

pub fn gui_run() {
    let options = eframe::NativeOptions::default();
        let _ = eframe::run_native(
            "comp-rs",
            options,
            Box::new(|_cc| Ok(Box::new(CompApp::default()))),
        );
}