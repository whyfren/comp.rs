use std::{iter::Scan, path::{self, PathBuf}};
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
    Jpg,
    Webp,
}

pub fn scan(path: PathBuf) -> Vec<ScannedFile> {
    
    let mut files: Vec<ScannedFile> = Vec::new();


    let walker = WalkDir::new(path).into_iter();
    
    for entry in walker.filter_entry(|e| !is_hidden(e)) {
        let entry = entry.unwrap();
        if entry.path().extension().is_some_and(|ext| ext.eq_ignore_ascii_case("png")) {
            let size: u64 = match entry.metadata() {
                Ok(meta) => {
                    meta.len()
                }
                Err(e) => 0,
            };  
            let path: PathBuf = entry.into_path();
            
            let file: ScannedFile = ScannedFile { path, size, file_type: (Png)};

            files.push(file);
        }
        
    }



    files
}

pub fn is_hidden(entry: &DirEntry) -> bool {
    let mut is_hidden = entry.depth() > 0 && entry.file_name() 
         .to_str()
         .map(|s| s.starts_with("."))
         .unwrap_or(false);


    is_hidden
}