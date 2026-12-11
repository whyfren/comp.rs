//! # comp-rs
//!
//! A lightweight, fast image directory scanner and compressor written in Rust.
//! Supports `PNG` (via `oxipng`), `JPEG`, and `WebP`.
//!
//! ## Quick Start
//!
//! ```rust,no_run
//! use comp_rs::scan::scan;
//! use comp_rs::select::{selected_file_bulk, OutPath, CompMode};
//! use comp_rs::comp::{comp_bulk, ResizeOption};
//!
//! let files = scan("./photos".into());
//! let selected = selected_file_bulk(files, OutPath::Beside, 4, CompMode::Default, ResizeOption::None);
//! let compressed = comp_bulk(&selected).expect("compression failed");
//! println!("Compressed {} files!", compressed.len());
//! ```
//!

pub mod comp;
pub mod scan;
pub mod select;

pub use scan::{ScannedFile, scan};
