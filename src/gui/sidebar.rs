use eframe::{egui};
use crate::gui::CompApp;

impl CompApp {
    pub fn render_side_bar(&mut self, ui: &mut egui::Ui) {
        egui::Panel::left("ya itu lah")
            .resizable(true)
            .default_size(300.0)
            .show(ui, |ui|{
                ui.label("Image Compressor");
            });
    }
}