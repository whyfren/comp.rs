use oxipng::{optimize, 
    InFile, 
    Options, 
    OutFile
};
use std::path::PathBuf;
use crate::{
    scan::TypeFile,
    select::SelectedFile
};

/// Struct for storing compressed file
pub struct CompressedFile {
    pub path: PathBuf,
    pub size: u64,
    pub file_type: TypeFile,
}

/// Error handler
#[derive(Debug)]
pub enum CompError {
    Png(oxipng::PngError),
    Image(image::ImageError),
    Io(std::io::Error),
    UnsupportedFormat,
}


impl From<oxipng::PngError> for CompError {
    /// Oxipng error
    fn from(err: oxipng::PngError) -> Self {
        CompError::Png(err)
    }
}


impl From<image::ImageError> for CompError {
    /// Image error
    fn from(err: image::ImageError) -> Self {
        CompError::Image(err)
    }
}


impl From<std::io::Error> for CompError {
    /// IO error
    fn from(err: std::io::Error) -> Self {
        CompError::Io(err)
    }
}


/// Compresses a vector of selected file, and return a `Vec<CompressedFile>`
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
                compressed = webp_lossless(file)?;
            },
        }   
        compressed_files.push(compressed)
    }
    Ok(compressed_files)
}

/// compressed a selected file, and return a CompressedFile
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
            compressed = webp_lossless(file)?;
        },
    }

    Ok(compressed)
}

/// png lossless compression form Oxipng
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

/// png lossy compression form Oxipng
fn png_lossy(file: &SelectedFile) -> Result<CompressedFile, CompError>{
    let input = InFile::Path(file.path.clone());
    let output = OutFile::from_path(PathBuf::from(&file.out_path.clone()));
    if let Some(parent) = file.out_path.parent() {
        std::fs::create_dir_all(parent)?;
    };
    let options = Options::from_preset(file.comprs);
    let (_before, after) = optimize(&input, &output, &options)?;
    let compressed: CompressedFile = CompressedFile { path: (file.out_path.clone()), size: (after as u64), file_type: (TypeFile::Png) };
    Ok(compressed)
}

/// jpeg lossy compression form Image crates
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

/// jpeg lossy compression form Image crates
fn webp_lossless(file: &SelectedFile) -> Result<CompressedFile, CompError> {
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