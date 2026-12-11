use comp_rs::comp::{CompError, comp};
use comp_rs::scan::scan;
use comp_rs::select::{CompMode, OutPath, selected_file_bulk};

use clap::{Parser, Subcommand, ValueEnum};
use indicatif::{ProgressBar, ProgressStyle};
use rayon::prelude::*;
use std::path::PathBuf;

use std::time::Instant;

#[derive(Parser)]
#[command(
    name = "comp-rs",
    version,
    about = "Fast image directory scanner and compressor"
)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Option<Commands>,
}

#[derive(Subcommand)]
pub enum Commands {
    /// Scan a folder and compress all supported images
    Scan {
        /// Target folder path to scan
        #[arg(default_value = ".")]
        path: PathBuf,

        /// Output mode: beside, folder, or replace
        #[arg(short, long, value_enum, default_value_t = CliOutMode::Beside)]
        mode: CliOutMode,

        /// Compression level (0-6)
        #[arg(short, long, default_value_t = 2, value_parser = clap::value_parser!(u8).range(0..=6))]
        level: u8,
    },
}

#[derive(Clone, Copy, ValueEnum)]
pub enum CliOutMode {
    Beside,
    Folder,
    Replace,
}

pub fn cli_run(path: PathBuf, mode: CliOutMode, level: u8) -> Result<(), CompError> {
    println!("scanning...");
    let out_mode = match mode {
        CliOutMode::Beside => OutPath::Beside,
        CliOutMode::Folder => OutPath::Folder,
        CliOutMode::Replace => OutPath::Replace,
    };

    let files = scan(path);
    let selected = selected_file_bulk(
        files,
        out_mode,
        level,
        CompMode::Default,
        comp_rs::comp::ResizeOption::None,
    );
    let progress = ProgressBar::new(selected.len() as u64);
    let mut total_before = 0;

    progress.set_style(
        ProgressStyle::default_bar()
            .template("[{elapsed_precise}] [{bar:40.cyan/blue}] {pos}/{len} ({msg})")
            .unwrap()
            .progress_chars("#>-"),
    );

    println!("done scanning!");
    println!("===================================================");

    for file in &selected {
        print!("{}  ", file.path.display());
        print!("{} bytes    ", file.size);
        let size_mb: f64 = file.size as f64 / 1_048_576.0;
        println!("{:.2} MB", size_mb);

        total_before += file.size
    }

    println!("");

    println!("compressing...");
    let timer = Instant::now();

    let total_after: u64 = selected
        .par_iter()
        .map(|file| {
            progress.set_message(
                file.path
                    .file_name()
                    .unwrap_or_default()
                    .to_string_lossy()
                    .to_string(),
            );
            let after_size = match comp(file) {
                Ok(compressed) => {
                    let size_mb = compressed.size as f64 / 1_048_576.0;
                    progress.println(format!(
                        "{}  {} bytes  {:.2} MB",
                        compressed.path.display(),
                        compressed.size,
                        size_mb
                    ));
                    compressed.size
                }
                Err(e) => {
                    progress.println(format!("Error {}: {:?}", file.path.display(), e));
                    file.size
                }
            };
            progress.inc(1);
            after_size
        })
        .sum();

    progress.finish_with_message("done compressing!");
    println!("===================================================");
    let size_after = total_after as f64 / 1_048_576.0;
    let size_before = total_before as f64 / 1_048_576.0;
    let save = size_before - size_after;
    println!("Done in {:.2}s", timer.elapsed().as_secs_f64());

    println!("Before: {:.2}MB", size_before);
    println!("After: {:.2}MB", size_after);
    println!("Save {:.2}MB Memory", save);

    println!("===================================================");
    Ok(())
}
