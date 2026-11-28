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



pub fn comp_bulk(files: Vec<SelectedFile>) -> Result<(Vec<CompressedFile>), oxipng::PngError>{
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

pub fn comp(file: SelectedFile) -> Result<(CompressedFile), oxipng::PngError>{
    
    let compressed: CompressedFile;
    if file.file_type == TypeFile::Png {
        if file.comprs < 100 {
            compressed = png_lossless(file)?;
        } else {
            compressed = png_lossy(file)?;
        }
            
    } else {
        return Err(oxipng::PngError::C2PAMetadataPreventsChanges);
    }
        
    
    Ok((compressed))
}

fn png_lossless(file: SelectedFile) -> Result<CompressedFile, oxipng::PngError>{

    

    let input = InFile::Path(file.path);
    let output = OutFile::from_path(PathBuf::from(&file.out_path));
    // Level 4 is a good balance of spe ed and compression
    let options = Options::from_preset(2);

    let (before, after) = optimize(&input, &output, &options)?;

    let compressed: CompressedFile = CompressedFile { path: (file.out_path), size: (after as u64), file_type: (TypeFile::Png) };
    Ok(compressed)
}

fn png_lossy(file: SelectedFile) -> Result<CompressedFile, oxipng::PngError>{
    
    let input = InFile::Path(file.path);
    let output = OutFile::from_path(PathBuf::from(&file.out_path));
    // Level 4 is a good balance of spe ed and compression
    let options = Options::from_preset(2);

    let (before, after) = optimize(&input, &output, &options)?;
    
    let compressed: CompressedFile = CompressedFile { path: (file.out_path), size: (after as u64), file_type: (TypeFile::Png) };
    Ok(compressed)
}