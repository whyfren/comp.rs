use eframe::{egui};
use crate::gui::CompApp;

impl CompApp {
    pub fn render_header(&mut self, ui: &mut egui::Ui) {
        egui::Panel::top("Header")
            .resizable(false)
            .default_size(40.0)
            .show(ui, |ui|{
                ui.with_layout(egui::Layout::top_down_justified(egui::Align::Center), |ui|{
                    ui.heading("comp-rs Image Compressor");
                });
                
            });
    }
}