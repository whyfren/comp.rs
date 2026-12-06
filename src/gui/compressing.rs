use eframe::egui::{self};
use crate::gui::{CompApp, State};

use std::sync::mpsc::self;
use std::sync::atomic::Ordering;

impl CompApp {
    pub fn render_compressing(&mut self, ui: &mut egui::Ui) {
        ui.label("comprs is compressing...");
                    ui.label(format!("{}/{} files done", self.compressed_file.len(), self.total_file)); 
                    ui.spinner();

                    let progress = if self.total_file > 0 {
                        self.compressed_file.len() as f32 / self.total_file as f32
                    } else {
                        0.0
                    };

                    ui.add(egui::ProgressBar::new(progress).show_percentage());

                    egui::ScrollArea::vertical().show(ui, |ui|{
                        for file in &self.compressed_file {
                            let size_mb = file.size as f64 / 1_048_576.0;
                            ui.label(format!("✓ {} ({:.2} MB)", file.path.display(), size_mb));
                        }
                    });

                    let canceling = self.cancel_flag
                        .as_ref()
                        .map(|cancel| cancel.load(Ordering::Relaxed))
                        .unwrap_or(false);
                    if canceling {
                        ui.label("Cancellation requested; the current file will finish first...");
                    } else if ui.button("Cancel").clicked() {
                        if let Some(flag) = &self.cancel_flag {
                            flag.store(true, Ordering::Relaxed);
                        }
                        self.state = State::Compressed;
                    }
                    
                    self.poll_compression();
                    ui.ctx().request_repaint();
    }

    pub fn poll_compression(&mut self) {
        let result = self.rx.as_ref().map(|rx| rx.try_recv());

        match result {
            Some(Ok(Ok(compressed))) => {
                self.total_after += compressed.size;
                self.compressed_file.push(compressed);
            }
            Some(Ok(Err(err))) => {
                println!("Error Compressing: {:?}", err);
            }
            Some(Err(mpsc::TryRecvError::Empty)) | None => {}
            Some(Err(mpsc::TryRecvError::Disconnected)) => {
                self.rx = None;
                self.cancel_flag = None;
                self.cancelled = self
                    .cancel_seen
                    .as_ref()
                    .map(|seen| seen.load(Ordering::Relaxed))
                    .unwrap_or(false);
                self.cancel_seen = None;
                self.state = State::Compressed;
            }
        }
    }
}