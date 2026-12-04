use oxipng::{optimize, 
    InFile, 
    Options, 
    OutFile
};
// use std::{fs::FileType, io::Cursor};

use std::path::PathBuf;
// use walkdir::{WalkDir, DirEntry};

// use image::codecs::jpeg::JpegEncoder;



use crate::{
    scan::{
        // ScannedFile, 
        TypeFile, 
        // scan
    }, 
    select::SelectedFile
};

pub struct CompressedFile {
    pub path: PathBuf,
    pub size: u64,
    pub file_type: TypeFile,
}


#[derive(Debug)]
pub enum CompError {
    Png(oxipng::PngError),
    Image(image::ImageError),
    Io(std::io::Error),
    UnsupportedFormat,
}

impl From<oxipng::PngError> for CompError {
    fn from(err: oxipng::PngError) -> Self {
        CompError::Png(err)
    }
}

impl From<image::ImageError> for CompError {
    fn from(err: image::ImageError) -> Self {
        CompError::Image(err)
    }
}

impl From<std::io::Error> for CompError {
    fn from(err: std::io::Error) -> Self {
        CompError::Io(err)
    }
}



pub fn comp_bulk(files: &Vec<SelectedFile>) -> Result<Vec<CompressedFile>, CompError>{
    let mut compressed_files:  Vec<CompressedFile> = Vec::new();
    for file in files {
        let compressed: CompressedFile;
        match file.file_type {
            TypeFile::Png => {
                if file.comprs < 100 {
                compressed = png_lossless(file)?;
                } else {
                    compressed = png_lossy(file)?;
                }
            },
            TypeFile::Jpeg => {
                compressed = jpeg_lossy(file)?;
            },
            TypeFile::Webp => {
                compressed = webp_losless(file)?;
            },
        }   
        compressed_files.push(compressed)
    }
    Ok(compressed_files)
}

pub fn comp(file: &SelectedFile) -> Result<CompressedFile, CompError>{
    
    let compressed: CompressedFile;
    match file.file_type {
        TypeFile::Png => {
            if file.comprs < 100 {
            compressed = png_lossless(file)?;
            } else {
                compressed = png_lossy(file)?;
            }
        },
        TypeFile::Jpeg => {
            compressed = jpeg_lossy(file)?;
        },
        TypeFile::Webp => {
            compressed = webp_losless(file)?;
        },
    }

    Ok(compressed)
}

fn png_lossless(file: &SelectedFile) -> Result<CompressedFile, CompError>{

    

    let input = InFile::Path(file.path.clone());
    let output = OutFile::from_path(PathBuf::from(file.out_path.clone()));
    if let Some(parent) = file.out_path.parent() {
        std::fs::create_dir_all(parent)?;
    };
    let options = Options::from_preset(file.comprs);

    let (_before, after) = optimize(&input, &output, &options)?;
    
    let compressed: CompressedFile = CompressedFile { path: (file.out_path.clone()), size: (after as u64), file_type: (TypeFile::Png) };
    Ok(compressed)
}

fn png_lossy(file: &SelectedFile) -> Result<CompressedFile, CompError>{
    
    let input = InFile::Path(file.path.clone());
    let output = OutFile::from_path(PathBuf::from(&file.out_path.clone()));
    if let Some(parent) = file.out_path.parent() {
        std::fs::create_dir_all(parent)?;
    };
    let options = Options::from_preset(2);

    let (_before, after) = optimize(&input, &output, &options)?;
    
    let compressed: CompressedFile = CompressedFile { path: (file.out_path.clone()), size: (after as u64), file_type: (TypeFile::Png) };
    Ok(compressed)
}

fn jpeg_lossy(file: &SelectedFile) -> Result<CompressedFile, CompError>{
    let img = image::ImageReader::open(&file.path)?.decode()?;
    if let Some(parent) = file.out_path.parent() {
        std::fs::create_dir_all(parent)?;
    };

    let mut out_file = std::fs::File::create(&file.out_path)?;
    
    let quality = 100 - (file.comprs * 10);

    let encoder = image::codecs::jpeg::JpegEncoder::new_with_quality(&mut out_file, quality);

    img.write_with_encoder(encoder)?;

    let after = std::fs::metadata(&file.out_path)?.len();
    let compressed: CompressedFile = CompressedFile { path: (file.out_path.clone()), size: (after), file_type: (TypeFile::Jpeg) };
    Ok(compressed)
}

fn webp_losless(file: &SelectedFile) -> Result<CompressedFile, CompError> {
    let img = image::ImageReader::open(&file.path)?.decode()?;
    if let Some(parent) = file.out_path.parent() {
        std::fs::create_dir_all(parent)?;
    };

    let mut out_file = std::fs::File::create(&file.out_path)?;

    let encoder = image::codecs::webp::WebPEncoder::new_lossless(&mut out_file);

    img.write_with_encoder(encoder)?;

    let after = std::fs::metadata(&file.out_path)?.len();
    let compressed: CompressedFile = CompressedFile { path: (file.out_path.clone()), size: (after), file_type: (TypeFile::Webp) };

    Ok(compressed)
}