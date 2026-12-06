use crate::gui::CompApp;
use eframe::egui;
use egui::text::LayoutJob;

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

        let mut header = LayoutJob::default();
        header.append(
            "comp",
            0.0,
            egui::TextFormat {
                font_id: egui::FontId::proportional(22.0),
                color: self.color.rust,
                ..Default::default()
            },
        );
        header.append(
            ".",
            0.0,
            egui::TextFormat {
                font_id: egui::FontId::proportional(22.0),
                color: egui::Color32::WHITE,
                ..Default::default()
            },
        );
        header.append(
            "rs",
            0.0,
            egui::TextFormat {
                font_id: egui::FontId::proportional(22.0),
                color: self.color.neon,
                ..Default::default()
            },
        );
        header.append(
            " Image Compressor",
            0.0,
            egui::TextFormat {
                font_id: egui::FontId::proportional(22.0),
                color: egui::Color32::WHITE,
                ..Default::default()
            },
        );

        egui::Panel::top("Header")
            .resizable(false)
            .default_size(40.0)
            .show(ui, |ui| {
                ui.with_layout(
                    egui::Layout::top_down_justified(egui::Align::Center),
                    |ui| {
                        ui.label(header);

                        if let Some(info) = &self.update_info {
                            ui.hyperlink_to(
                                format!("Update {} available", info.latest_version),
                                &info.download_url,
                            );
                        }
                    },
                );
            });
    }
}
