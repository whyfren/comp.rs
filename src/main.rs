use image::{
    // open,
    ImageReader,
    // ImageResult,
    // DynamicImage,
    // ImageDecoder,

};
use oxipng::{optimize, 
    InFile, 
    Options, 
    OutFile
};
use std::io::Cursor;
use std::path::PathBuf;
use walkdir::{WalkDir, DirEntry};

use comp_rs::scan::{
    scan,
    ScannedFile
};

use comp_rs::select::{
    selected_file,
    OutPath,
};

use comp_rs::comp::{
    comp_bulk,
    comp
};


fn main() -> Result<(), oxipng::PngError> {
    println!("scanning...");

    let files = scan(".".into());
    let selected = selected_file(files, OutPath::Beside, 2);

    println!("done scanning!");
    println!("===================================================");

    for file in &selected {
        print!("{}  ", file.path.display());
        print!("{} bytes    ", file.size);
        let size_mb: f64 = file.size as f64 / 1_048_576.0;
        println!("{:.2} MB", size_mb);
    }

    println!("");

    println!("compressing...");

    for file in selected {
        let compressed = comp(file)?;
        print!("{}  ", compressed.path.display());
        print!("{} bytes    ", compressed.size);
        let size_mb: f64 = compressed.size as f64 / 1_048_576.0;
        println!("{:.2} MB", size_mb);
    }


    println!("done compressing!");

    println!("===================================================");

    Ok(())
}

// fn read() -> Result<(), Box<dyn std::error::Error>> {
    

//     Ok(())
// }


