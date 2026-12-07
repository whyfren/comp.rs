use crate::gui::{CompApp, State};
use eframe::egui::{self};

use std::sync::atomic::Ordering;
use std::sync::mpsc;

impl CompApp {
    pub fn render_compressing(&mut self, ui: &mut egui::Ui) {
        ui.label("comprs is compressing...");
        ui.label(format!(
            "{}/{} files done",
            self.compressed_file.len(),
            self.total_file
        ));
        ui.spinner();

        let progress = if self.total_file > 0 {
            self.compressed_file.len() as f32 / self.total_file as f32
        } else {
            0.0
        };

        ui.add(egui::ProgressBar::new(progress).show_percentage());

        if self.cancel.load(Ordering::Relaxed) {
            ui.label("Cancelling, waiting for files in progress...");
        } else if ui.button("Cancel").clicked() {
            self.cancel.store(true, Ordering::Relaxed);
        }

        egui::ScrollArea::vertical().show(ui, |ui| {
            for file in &self.compressed_file {
                let size_mb = file.size as f64 / 1_048_576.0;
                ui.label(format!("✓ {} ({:.2} MB)", file.path.display(), size_mb));
            }
        });

        if let Some(rx) = &self.rx {
            match rx.try_recv() {
                Ok((before, Ok(compressed))) => {
                    self.total_before += before;
                    self.total_after += compressed.size;
                    self.compressed_file.push(compressed);
                }
                Ok((before, Err(err))) => {
                    self.total_before += before;
                    self.total_after += before;
                    println!("Error Compressing: {:?}", err);
                }
                Err(mpsc::TryRecvError::Empty) => {}
                Err(mpsc::TryRecvError::Disconnected) => {
                    self.rx = None;
                    self.state = State::Compressed;
                }
            }
        }

        ui.ctx().request_repaint();
    }
}
