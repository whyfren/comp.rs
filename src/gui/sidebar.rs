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
                    ui.selectable_value(&mut self.comp_mode, CompMode::Default, "Default")
                    .on_hover_ui(|ui|{
                        ui.strong("Original");
                        ui.label("Doesn't change image extension");
                    });
                    ui.selectable_value(&mut self.comp_mode, CompMode::AllToJpeg, "All-To-Jpeg")
                    .on_hover_ui(|ui|{
                        ui.strong("All To Jpeg");
                        ui.label("Change your file to .jpg");
                    });
                    ui.selectable_value(&mut self.comp_mode, CompMode::AllToWebp, "All-To-WebP")
                    .on_hover_ui(|ui|{
                        ui.strong("All To WebP");
                        ui.label("Change your file to .webp");
                    });
                });
            });
    }
}
