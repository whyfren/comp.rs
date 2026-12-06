use comp_rs::select::{OutPath, SelectedFile};
// use eframe::egui::util::undoer;
use eframe::{egui};

use comp_rs::comp::{CompError, CompressedFile};
use comp_rs::{self, ScannedFile};

use std::sync::atomic::AtomicBool;
use std::sync::mpsc::{self, Receiver};
use std::sync::Arc;
use std::thread;

use updater::UpdateInfo;


// use crate::gui::State::Compressed;
mod header;
mod sidebar;

mod drop_file;
mod preview;
mod select;
mod compressing;
mod compressed;
mod updater;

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
    cancel_flag: Option<Arc<AtomicBool>>,
    cancel_seen: Option<Arc<AtomicBool>>,
    cancelled: bool,
    update_rx: Option<Receiver<Option<UpdateInfo>>>,
    update_info: Option<UpdateInfo>,

    columns: usize,
    card_width: f32,
}

impl eframe::App for CompApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ui, |ui| {
            self.render_header(ui);
            self.render_side_bar(ui);


            let min_card_width = 200.0;
            let spacing = 20.0;
            let available = ui.available_width() - 24.0;

            self.columns = ((available + spacing) / (min_card_width + spacing))
                .floor()
                .max(1.0) as usize;

            let total_spacing = spacing * (self.columns.saturating_sub(1) as f32);
            self.card_width = (available - total_spacing ) / self.columns as f32;

            match self.state {
                State::DropFile => {
                    self.render_drop_file(ui);
                }
                State::Select => {
                    self.render_select(ui);
                }
                State::Preview => {
                    self.render_preview(ui);
                }
                State::Compressing => {
                    self.render_compressing(ui);
                }
                State::Compressed => {
                    self.render_compressed(ui);
                }
            }
            
        });
    }
}

impl Default for CompApp {
    fn default() -> Self {
        let (tx, rx) = mpsc::channel();
        thread::spawn(move|| {
            let info = updater::check_updates();
            let _ = tx.send(info);
        });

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
            cancel_flag: None,
            cancel_seen: None,
            cancelled: false,
            update_rx: Some(rx),
            update_info: None,

            card_width: 0.0,
            columns: 0,
        }
    }
}

pub fn gui_run() {
    let options = eframe::NativeOptions::default();
        let _ = eframe::run_native(
            "comp-rs",
            options,
            Box::new(|cc| {
                egui_extras::install_image_loaders(&cc.egui_ctx);
                Ok(Box::new(CompApp::default()))
            }),
        );
}