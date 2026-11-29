// use image::{
//     open,
//     ImageReader,
//     ImageResult,
//     DynamicImage,
//     ImageDecoder,

// };
// use oxipng::{optimize, 
//     InFile, 
//     Options, 
//     OutFile
// };
// use std::io::Cursor;
use std::env::args;
// use std::path::PathBuf;
// use walkdir::{WalkDir, DirEntry};

// use comp_rs::scan::{
//     scan,
//     ScannedFile
// };

// use comp_rs::select::{
//     selected_file,
//     OutPath,
// };

// use comp_rs::comp::{
//     comp_bulk,
//     comp
// };

use gui::gui_run;
use cli::cli_run;

pub mod cli;
pub mod gui;


fn main() -> Result<(), oxipng::PngError> {
    let args: Vec<String> = args().collect();

    if args.len() == 1 {
        gui_run();
    } else {
        if args[1] == "scan" {
            let _ = cli_run();
        }
    }

    Ok(())
}

// fn read() -> Result<(), Box<dyn std::error::Error>> {
    

//     Ok(())
// }


