use crate::gui::Color;
use eframe::egui;
use egui::TextureHandle;
use std::collections::HashMap;
use std::path::PathBuf;

pub fn render_single_card(
    ui: &mut egui::Ui,
    path: &std::path::Path,
    size: u64,
    card_width: f32,
    color: &Color,
    thumbnails: &HashMap<PathBuf, TextureHandle>,
    is_selected: Option<bool>,
) -> egui::Response {
    let (bg, stroke) = match is_selected {
        Some(true) => (color.secondary, egui::Stroke::new(1.0, color.rust)),
        Some(false) => (color.primary, egui::Stroke::new(1.0, color.secondary)),
        None => (color.secondary, egui::Stroke::new(1.0, color.titanium)),
    };

    let card_response = egui::Frame::group(ui.style())
        .fill(bg)
        .stroke(stroke)
        .corner_radius(8.0)
        .show(ui, |ui| {
            ui.vertical(|ui| {
                ui.set_width(card_width);
                let file_name = path
                    .file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or("unknwon");
                let size_mb: f64 = size as f64 / 1_048_576.0;

                // let url = if cfg!(target_os = "windows") {
                //     format!("file:///{}", path.display())
                // } else {
                //     format!("file://{}", path.display())
                // };

                // ui.add_sized(
                //     egui::vec2(card_width - 20.0, 120.0),
                //     egui::Image::new(url)
                //         .corner_radius(8.0)
                //         .maintain_aspect_ratio(true),
                // );

                if let Some(texture) = thumbnails.get(path) {
                    ui.add_sized(
                        egui::vec2(card_width - 20.0, 120.0),
                        egui::Image::new(texture)
                            .corner_radius(8.0)
                            .maintain_aspect_ratio(true),
                    );
                } else {
                    ui.add_sized(egui::vec2(card_width - 20.0, 120.0), egui::Spinner::new());
                }

                ui.add(
                    egui::Label::new(
                        egui::RichText::new(file_name)
                            .strong()
                            .color(egui::Color32::WHITE),
                    )
                    .truncate(),
                );
                ui.label(format!("{:.2}MB", size_mb));
            });
        })
        .response;

    card_response
}
