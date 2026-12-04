use comp_rs::select::{OutPath, SelectedFile, selected_file};
// use eframe::egui::util::undoer;
use eframe::{egui};

use comp_rs::comp::{CompError, CompressedFile, comp};
use comp_rs::{self, ScannedFile};

use std::sync::mpsc::{self, Receiver};
use std::thread;


// use crate::gui::State::Compressed;
mod header;
mod sidebar;
mod drop_file;

#[derive(Default)]
pub enum State {
    #[default]
    DropFile, 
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
    compressed_file: Vec<CompressedFile>,
    total_file: usize,
    total_before: u64,
    total_after: u64,
    out_mode: OutPath,
    comprs: u8,
    rx: Option<Receiver<Result<CompressedFile, CompError>>>,
}

impl eframe::App for CompApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ui, |ui| {
            self.render_header(ui);
            self.render_side_bar(ui);
            let card_width = 200.0;
            let columns = (ui.available_width() / (card_width + 12.0)).floor().max(1.0) as usize;

            match self.state {
                State::DropFile => {
                    self.render_drop_file(ui);
                }
                State::Select => {
                    



                    egui::ScrollArea::vertical()
                        .max_height(ui.available_height() - 120.0)
                        .show(ui, |ui|{
            
                            for row in self.scanned_file.chunks_mut(columns) {
                                ui.horizontal(|ui|{
                                    for (file, is_checked) in row {
                                        egui::Frame::group(ui.style())
                                            .corner_radius(8.0)
                                            .show(ui, |ui|{
                                                ui.vertical(|ui|{
                                                    ui.set_width(card_width);
                                                let file_name = file.path
                                                    .file_name()
                                                    .and_then(|n| n.to_str())
                                                    .unwrap_or("unknwon");
                                                let size_mb: f64 = file.size as f64 / 1_048_576.0;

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
                State::Preview => {
                    ui.label("we're gonna compress this list of file:");
                    egui::scroll_area::ScrollArea::vertical()
                        .max_height(ui.available_height() - 80.0)
                        .show(ui, |ui| {


                            egui::ScrollArea::vertical()
                                .max_height(ui.available_height() - 120.0)
                                .show(ui, |ui|{
                    
                                    for row in self.selected_file.chunks_mut(columns) {
                                        ui.horizontal(|ui|{
                                            for file in row {
                                                egui::Frame::group(ui.style())
                                                    .corner_radius(8.0)
                                                    .show(ui, |ui|{
                                                        ui.vertical(|ui|{
                                                            ui.set_width(card_width);
                                                        let file_name = file.path
                                                            .file_name()
                                                            .and_then(|n| n.to_str())
                                                            .unwrap_or("unknwon");
                                                        let size_mb: f64 = file.size as f64 / 1_048_576.0;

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
                State::Compressing => {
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
                State::Compressed => {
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
                    
                                    for row in self.compressed_file.chunks_mut(columns) {
                                        ui.horizontal(|ui|{
                                            for file in row {
                                                egui::Frame::group(ui.style())
                                                    .corner_radius(8.0)
                                                    .show(ui, |ui|{
                                                        ui.vertical(|ui|{
                                                            ui.set_width(card_width);
                                                        let file_name = file.path
                                                            .file_name()
                                                            .and_then(|n| n.to_str())
                                                            .unwrap_or("unknwon");
                                                        let size_mb: f64 = file.size as f64 / 1_048_576.0;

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

                    if ui.button("Back to start").clicked() {
                        self.state = State::DropFile;
                    }
                }
            }
            
        });
    }
}

impl Default for CompApp {
    fn default() -> Self {
        Self {
            state: State::DropFile,
            folder_path: ".".to_string(),
            scanned_file: Vec::new(),
            selected_file: Vec::new(),
            compressed_file: Vec::new(),
            total_file: 0,
            total_after: 0,
            total_before: 0,
            out_mode: OutPath::Folder,
            comprs: 4,
            rx: None,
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