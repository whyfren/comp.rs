use std::{path::PathBuf};
use walkdir::{
    WalkDir,
    DirEntry,
};

use crate::scan::TypeFile::Png;

pub struct ScannedFile {
    pub path: PathBuf,
    pub size: u64,
    pub file_type: TypeFile,
}
#[derive(PartialEq, Clone, Copy)]
pub enum TypeFile {
    Png,
    Jpeg,
    Webp,
}

pub fn scan_single(path: PathBuf) -> ScannedFile {
    
    let mut file: ScannedFile = ScannedFile { path: path.clone(), size: (0), file_type: (TypeFile::Png) };
        if let Some(file_type) = detect_file_type(&path) {
            file.size = match path.metadata() {
                Ok(meta) => {
                    meta.len()
                }
                Err(_e) => 0,
            }; 
            if let Some(file_type) = detect_file_type(&path) {
                file.file_type = file_type;
            }
            file.path = path;
        }
    file
}

pub fn scan(path: PathBuf) -> Vec<ScannedFile> {
    
    let mut files: Vec<ScannedFile> = Vec::new();


    let walker = WalkDir::new(path.clone()).into_iter();
    
    for entry in walker.filter_entry(|e| !is_hidden(e)) {
        let entry = entry.unwrap();
        if let Some(file_type) = detect_file_type(&path) {
            let size: u64 = match entry.metadata() {
                Ok(meta) => {
                    meta.len()
                }
                Err(_e) => 0,
            };  
            let path: PathBuf = entry.into_path();

            if let Some(file_type) = detect_file_type(&path) {
                let file: ScannedFile = ScannedFile { path, size, file_type};
                files.push(file);
            }   
        } 
    }



    files
}

pub fn is_hidden(entry: &DirEntry) -> bool {
    let is_hidden = entry.depth() > 0 && entry.file_name() 
         .to_str()
         .map(|s| s.starts_with("."))
         .unwrap_or(false);


    is_hidden
}

pub fn detect_file_type(path: &std::path::Path) -> Option<TypeFile> {
    let ext = path.extension()?.to_str()?.to_ascii_lowercase();
    match ext.as_str() {
        "png" => Some(TypeFile::Png),
        "jpg" => Some(TypeFile::Jpeg),
        "jpeg" => Some (TypeFile::Jpeg),
        "webp" => Some(TypeFile::Webp),
        _ => None,
    }
}