use comp_rs::select::{CompMode, OutPath, SelectedFile};
// use eframe::egui::util::undoer;
use eframe::egui;

use comp_rs::comp::{CompError, CompressedFile};
use comp_rs::{self, ScannedFile};

use std::sync::mpsc::{self, Receiver};
use std::thread;

use std::collections::HashMap;

use egui::TextureHandle;

use std::path::PathBuf;

use std::time::Instant;

use updater::UpdateInfo;

// use crate::gui::State::Compressed;
mod header;
mod sidebar;

mod card;
mod compressed;
mod compressing;
mod drop_file;
mod preview;
mod select;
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

#[derive(PartialEq)]
pub struct Color {
    pub rust: egui::Color32,
    pub titanium: egui::Color32,
    pub primary: egui::Color32,
    pub secondary: egui::Color32,
}

#[derive(PartialEq)]
pub enum ResizeOptionGUI {
    None,
    Percentage(u8),
    MaxDimension(u32, u32),
}

pub struct CompApp {
    state: State,
    // variable
    folder_path: String,
    scanned_file: Vec<(ScannedFile, bool)>,
    preview_file: Vec<ScannedFile>,
    selected_file: Vec<SelectedFile>,
    compressed_file: Vec<CompressedFile>,
    total_file: usize,
    total_before: u64,
    total_after: u64,
    out_mode: OutPath,
    comp_mode: CompMode,
    comprs: u8,
    resize: ResizeOptionGUI,
    timer: Instant,
    compress_time: f32,

    // reciver
    rx: Option<Receiver<Result<CompressedFile, CompError>>>,
    update_rx: Option<Receiver<Option<UpdateInfo>>>,
    thumbnail_rx: Option<Receiver<(PathBuf, egui::ColorImage)>>,
    update_info: Option<UpdateInfo>,

    // style
    columns: usize,
    card_width: f32,
    color: Color,
    thumbnails: HashMap<PathBuf, TextureHandle>,
}

impl eframe::App for CompApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        if let Some(rx) = &self.thumbnail_rx {
            for _ in 0..=4 {
                match rx.try_recv() {
                    Ok((path, color_img)) => {
                        let texture = ui.ctx().load_texture(
                            path.to_string_lossy(),
                            color_img,
                            egui::TextureOptions::LINEAR,
                        );
                        self.thumbnails.insert(path, texture);
                    }
                    Err(mpsc::TryRecvError::Empty) => {
                        break;
                    }
                    Err(mpsc::TryRecvError::Disconnected) => {
                        self.thumbnail_rx = None;
                        break;
                    }
                }
            }
            ui.ctx().request_repaint();
        }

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
            self.card_width = (available - total_spacing) / self.columns as f32;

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
        thread::spawn(move || {
            let info = updater::check_updates();
            let _ = tx.send(info);
        });

        Self {
            state: State::DropFile,
            // variable
            folder_path: ".".to_string(),
            scanned_file: Vec::new(),
            preview_file: Vec::new(),
            selected_file: Vec::new(),
            compressed_file: Vec::new(),
            total_file: 0,
            total_after: 0,
            total_before: 0,
            out_mode: OutPath::Folder,
            comp_mode: CompMode::Default,
            comprs: 4,
            resize: ResizeOptionGUI::None,
            timer: Instant::now(),
            compress_time: 0.0,

            // reciver
            rx: None,
            update_rx: Some(rx),
            thumbnail_rx: None,
            update_info: None,

            // styling
            card_width: 0.0,
            columns: 0,
            color: Color::default(),
            thumbnails: HashMap::new(),
        }
    }
}

impl Default for Color {
    fn default() -> Self {
        Self {
            rust: egui::Color32::from_rgb(245, 103, 34),
            titanium: egui::Color32::from_rgb(203, 213, 225),
            primary: egui::Color32::from_rgb(21, 22, 28),
            secondary: egui::Color32::from_rgb(33, 36, 42),
        }
    }
}

pub fn gui_run() {
    let icon = eframe::icon_data::from_png_bytes(include_bytes!("../../comp.rs.png"))
        .expect("Failed to load icon");

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_icon(icon),
        ..Default::default()
    };

    let mut visuals = egui::Visuals::dark();
    visuals.panel_fill = Color::default().primary;

    let _ = eframe::run_native(
        "comp.rs",
        options,
        Box::new(|cc| {
            cc.egui_ctx.set_visuals(visuals);
            Ok(Box::new(CompApp::default()))
        }),
    );
}
