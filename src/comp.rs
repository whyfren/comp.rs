use oxipng::{optimize, 
    InFile, 
    Options, 
    OutFile
};
use std::{fs::FileType, io::Cursor};

use std::path::PathBuf;
use walkdir::{WalkDir, DirEntry};

use image::codecs::jpeg::JpegEncoder;



use crate::{scan::{
    ScannedFile, TypeFile, scan
}, select::SelectedFile};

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



pub fn comp_bulk(files: &Vec<SelectedFile>) -> Result<(Vec<CompressedFile>), CompError>{
    let mut compressed_files:  Vec<CompressedFile> = Vec::new();
    for file in files {
        let mut compressed: CompressedFile;
        if file.file_type == TypeFile::Png {
            if file.comprs < 100 {
                compressed = png_lossless(file)?;
            } else {
                compressed = png_lossy(file)?;
            }
            compressed_files.push(compressed)
        }
        
    }
    Ok((compressed_files))
}

pub fn comp(file: &SelectedFile) -> Result<(CompressedFile), CompError>{
    
    let compressed: CompressedFile;
    if file.file_type == TypeFile::Png {
        if file.comprs < 100 {
            compressed = png_lossless(file)?;
        } else {
            compressed = png_lossy(file)?;
        }
            
    } else {
        return Err(CompError::UnsupportedFormat);
    }
        
    
    Ok((compressed))
}

fn png_lossless(file: &SelectedFile) -> Result<CompressedFile, CompError>{

    

    let input = InFile::Path(file.path.clone());
    let output = OutFile::from_path(PathBuf::from(file.out_path.clone()));
    // Level 4 is a good balance of spe ed and compression
    let options = Options::from_preset(2);

    let (before, after) = optimize(&input, &output, &options)?;
    if let Some(parent) = file.out_path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let compressed: CompressedFile = CompressedFile { path: (file.out_path.clone()), size: (after as u64), file_type: (TypeFile::Png) };
    Ok(compressed)
}

fn png_lossy(file: &SelectedFile) -> Result<CompressedFile, CompError>{
    
    let input = InFile::Path(file.path.clone());
    let output = OutFile::from_path(PathBuf::from(&file.out_path.clone()));
    // Level 4 is a good balance of spe ed and compression
    let options = Options::from_preset(2);

    let (before, after) = optimize(&input, &output, &options)?;
    
    let compressed: CompressedFile = CompressedFile { path: (file.out_path.clone()), size: (after as u64), file_type: (TypeFile::Png) };
    Ok(compressed)
}