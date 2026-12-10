use crate::{
    comp::ResizeOption::Percentage,
    scan::TypeFile,
    select::{CompMode, SelectedFile},
};
use image::DynamicImage;
use image::imageops::FilterType;
use oxipng::{InFile, Options, OutFile, optimize};
use rayon::prelude::*;
use std::path::PathBuf;

/// Struct for storing compressed file
pub struct CompressedFile {
    pub orig_path: PathBuf,
    pub path: PathBuf,
    pub size: u64,
    pub file_type: TypeFile,
}

/// Enum for resizing image size
#[derive(PartialEq, Clone, Copy, Default)]
pub enum ResizeOption {
    #[default]
    None,
    Percentage(u8),
    MaxDimension(u32, u32),
}

/// Error handler
#[derive(Debug)]
pub enum CompError {
    Png(oxipng::PngError),
    Image(image::ImageError),
    Webp(oxideav_webp::WebpError),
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

impl From<oxideav_webp::WebpError> for CompError {
    /// zenwebp encode err
    fn from(err: oxideav_webp::WebpError) -> Self {
        CompError::Webp(err)
    }
}

impl From<std::io::Error> for CompError {
    /// IO error
    fn from(err: std::io::Error) -> Self {
        CompError::Io(err)
    }
}

/// Compresses a vector of selected file, and return a `Vec<CompressedFile>`
pub fn comp_bulk(files: &Vec<SelectedFile>) -> Result<Vec<CompressedFile>, CompError> {
    files.par_iter().map(|file| comp(file)).collect()
}

/// compressed a selected file, and return a CompressedFile
pub fn comp(file: &SelectedFile) -> Result<CompressedFile, CompError> {
    let compressed: CompressedFile;
    match file.mode {
        CompMode::AllToJpeg => {
            compressed = jpeg_lossy(file)?;
        }
        CompMode::AllToWebp => {
            compressed = webp_lossy(file)?;
        }
        CompMode::Default => match file.file_type {
            TypeFile::Png => {
                if file.comprs < 100 {
                    compressed = png_lossless(file)?;
                } else {
                    compressed = png_lossy(file)?;
                }
            }
            TypeFile::Jpeg => {
                compressed = jpeg_lossy(file)?;
            }
            TypeFile::Webp => {
                compressed = webp_lossless(file)?;
            }
        },
    }
    Ok(compressed)
}

/// png lossless compression form Oxipng
pub fn png_lossless(file: &SelectedFile) -> Result<CompressedFile, CompError> {
    let input = InFile::Path(file.path.clone());
    let output = OutFile::from_path(PathBuf::from(file.out_path.clone()));
    if let Some(parent) = file.out_path.parent() {
        std::fs::create_dir_all(parent)?;
    };
    let options = Options::from_preset(file.comprs);

    let size = if file.resize != ResizeOption::None {
        let img = image::ImageReader::open(&file.path)?.decode()?;
        let resized = apply_resize(img, file.resize);

        let mut buffer: Vec<u8> = Vec::new();
        let encoder = image::codecs::png::PngEncoder::new(&mut buffer);
        resized.write_with_encoder(encoder)?;
        let optimized = oxipng::optimize_from_memory(&buffer, &options)?;

        std::fs::write(&file.out_path, &optimized)?;
        optimized.len() as u64
    } else {
        let (_before, after) = optimize(&input, &output, &options)?;
        after as u64
    };

    let compressed: CompressedFile = CompressedFile {
        orig_path: (file.path.clone()),
        path: (file.out_path.clone()),
        size: (size),
        file_type: (TypeFile::Png),
    };
    Ok(compressed)
}

/// png lossy compression form Oxipng
pub fn png_lossy(file: &SelectedFile) -> Result<CompressedFile, CompError> {
    let input = InFile::Path(file.path.clone());
    let output = OutFile::from_path(PathBuf::from(&file.out_path.clone()));
    if let Some(parent) = file.out_path.parent() {
        std::fs::create_dir_all(parent)?;
    };
    let options = Options::from_preset(file.comprs);

    let size = if file.resize != ResizeOption::None {
        let img = image::ImageReader::open(&file.path)?.decode()?;
        let resized = apply_resize(img, file.resize);

        let mut buffer: Vec<u8> = Vec::new();
        let encoder = image::codecs::png::PngEncoder::new(&mut buffer);
        resized.write_with_encoder(encoder)?;
        let optimized = oxipng::optimize_from_memory(&buffer, &options)?;

        std::fs::write(&file.out_path, &optimized)?;
        optimized.len() as u64
    } else {
        let (_before, after) = optimize(&input, &output, &options)?;
        after as u64
    };

    let compressed: CompressedFile = CompressedFile {
        orig_path: (file.path.clone()),
        path: (file.out_path.clone()),
        size: (size),
        file_type: (TypeFile::Png),
    };
    Ok(compressed)
}

/// jpeg lossy compression form Image crates
pub fn jpeg_lossy(file: &SelectedFile) -> Result<CompressedFile, CompError> {
    let mut buffer: Vec<u8> = Vec::new();
    let img = image::ImageReader::open(&file.path)?.decode()?;
    if let Some(parent) = file.out_path.parent() {
        std::fs::create_dir_all(parent)?;
    };

    let quality = 100 - (file.comprs * 10);
    let encoder = image::codecs::jpeg::JpegEncoder::new_with_quality(&mut buffer, quality);

    let resized = apply_resize(img, file.resize);
    resized.to_rgb8().write_with_encoder(encoder)?;

    let final_size = if file.mode == CompMode::Default
        && (buffer.len() as u64) >= file.size
        && file.resize == ResizeOption::None
    {
        if file.path != file.out_path {
            std::fs::copy(&file.path, &file.out_path)?;
        }
        file.size
    } else {
        std::fs::write(&file.out_path, &buffer)?;
        buffer.len() as u64
    };

    let compressed: CompressedFile = CompressedFile {
        orig_path: (file.path.clone()),
        path: (file.out_path.clone()),
        size: (final_size),
        file_type: (TypeFile::Jpeg),
    };
    Ok(compressed)
}

/// jpeg lossy compression form Image crates
pub fn webp_lossless(file: &SelectedFile) -> Result<CompressedFile, CompError> {
    let mut buffer: Vec<u8> = Vec::new();
    let img = image::ImageReader::open(&file.path)?.decode()?;
    if let Some(parent) = file.out_path.parent() {
        std::fs::create_dir_all(parent)?;
    };

    let encoder = image::codecs::webp::WebPEncoder::new_lossless(&mut buffer);

    let resized = apply_resize(img, file.resize);
    resized.write_with_encoder(encoder)?;

    let final_size = if file.mode == CompMode::Default
        && (buffer.len() as u64) >= file.size
        && file.resize == ResizeOption::None
    {
        if file.path != file.out_path {
            std::fs::copy(&file.path, &file.out_path)?;
        }
        file.size
    } else {
        std::fs::write(&file.out_path, &buffer)?;
        buffer.len() as u64
    };
    let compressed: CompressedFile = CompressedFile {
        orig_path: (file.path.clone()),
        path: (file.out_path.clone()),
        size: (final_size),
        file_type: (TypeFile::Webp),
    };
    Ok(compressed)
}

/// webp lossy from oxideav-webp crates
pub fn webp_lossy(file: &SelectedFile) -> Result<CompressedFile, CompError> {
    let img = image::ImageReader::open(&file.path)?.decode()?;
    let rgba = img.to_rgba8();

    let encoder = image::codecs::webp::WebPEncoder::new_lossless(rgba.as_raw().clone());

    let resized = apply_resize(img, file.resize);
    resized.write_with_encoder(encoder)?;

    if let Some(parent) = file.out_path.parent() {
        std::fs::create_dir_all(parent)?;
    };
    let rgba = resized.to_rgba8();
    let opts = oxideav_webp::EncodeOptions::default().with_quality(100.0 - (file.comprs as f32 * 10.0));

    let webp_bytes: Vec<u8> =
        oxideav_webp::encode_rgba8(rgba.width(), rgba.height(), rgba.as_raw(), &opts)?;

    

    

    let final_size = if file.mode == CompMode::Default
        && (webp_bytes.len() as u64) >= file.size
        && file.resize == ResizeOption::None
    {
        if file.path != file.out_path {
            std::fs::copy(&file.path, &file.out_path)?;
        }
        file.size
    } else {
        std::fs::write(&file.out_path, &webp_bytes)?;
        webp_bytes.len() as u64
    };
    let compressed: CompressedFile = CompressedFile {
        orig_path: (file.path.clone()),
        path: (file.out_path.clone()),
        size: (final_size),
        file_type: (TypeFile::Webp),
    };
    Ok(compressed)
}

/// Helper for resizing image
pub fn apply_resize(img: DynamicImage, resize: ResizeOption) -> DynamicImage {
    match resize {
        ResizeOption::None => img,
        Percentage(percentage) => {
            let new_w = ((img.width() as f32 * (percentage as f32 / 100.0)) as u32).max(1);
            let new_h = ((img.height() as f32 * (percentage as f32 / 100.0)) as u32).max(1);
            img.resize(new_w, new_h, FilterType::Lanczos3)
        }
        ResizeOption::MaxDimension(max_w, max_h) => {
            if img.width() > max_w || img.height() > max_h {
                img.resize(max_w, max_h, FilterType::Lanczos3)
            } else {
                img
            }
        }
    }
}
