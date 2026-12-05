use eframe::{egui};
use crate::gui::CompApp;

impl CompApp {
    pub fn render_header(&mut self, ui: &mut egui::Ui) {

        if let Some(rx) = &self.update_rx {
            if let Ok(info) = rx.try_recv() {
                self.update_info = info;
                self.update_rx = None;
            } else {
                ui.ctx().request_repaint();
            }
        }



        egui::Panel::top("Header")
            .resizable(false)
            .default_size(40.0)
            .show(ui, |ui|{
                ui.with_layout(egui::Layout::top_down_justified(egui::Align::Center), |ui|{
                    ui.heading("comp-rs Image Compressor");
                    if let Some(info) = &self.update_info {
                        ui.hyperlink_to(format!("Update {} available", info.latest_version), &info.download_url);
                    }
                });
                
            });
    }
}