use crate::gui::{CompApp, CompMode};
use eframe::egui;

impl CompApp {
    pub fn render_side_bar(&mut self, ui: &mut egui::Ui) {
        egui::Panel::left("ya itu lah")
            .resizable(true)
            .default_size(300.0)
            .show(ui, |ui| {
                ui.label("Image Compressor");
                ui.vertical(|ui| {
                    ui.selectable_value(&mut self.comp_mode, CompMode::Default, "Default");
                    ui.selectable_value(&mut self.comp_mode, CompMode::AllToJpeg, "All-To-Jpeg");
                    ui.selectable_value(&mut self.comp_mode, CompMode::AllToWebp, "All-To-Webp");
                });
            });
    }
}
