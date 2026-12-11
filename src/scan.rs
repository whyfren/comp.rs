use std::path::PathBuf;
use walkdir::{DirEntry, WalkDir};

/// struct for storing scanned file
pub struct ScannedFile {
    pub path: PathBuf,
    pub size: u64,
    pub file_type: TypeFile,
}

/// TypeFile storred supported file type,
/// Currently we have png, jpeg/jpg, webp
#[derive(PartialEq, Clone, Copy)]
pub enum TypeFile {
    Png,
    Jpeg,
    Webp,
}

/// Scan only single file path
pub fn scan_single(path: PathBuf) -> ScannedFile {
    let mut file: ScannedFile = ScannedFile {
        path: path.clone(),
        size: (0),
        file_type: (TypeFile::Png),
    };
    if let Some(file_type) = detect_file_type(&path) {
        file.size = match path.metadata() {
            Ok(meta) => meta.len(),
            Err(_e) => 0,
        };
        file.file_type = file_type;
        file.path = path;
    }
    file
}

/// Recursively scans `path` for supported images (`PNG`, `JPEG`, `WebP`),
/// skipping hidden files and directories.
pub fn scan(path: PathBuf) -> Vec<ScannedFile> {
    let mut files: Vec<ScannedFile> = Vec::new();
    let walker = WalkDir::new(path.clone()).into_iter();

    for entry in walker.filter_entry(|e| (!is_hidden(e)) && !is_compressed(e)) {
        let entry = entry.unwrap();
        if let Some(file_type) = detect_file_type(entry.path()) {
            let size: u64 = match entry.metadata() {
                Ok(meta) => meta.len(),
                Err(_e) => 0,
            };
            let path: PathBuf = entry.into_path();

            let file: ScannedFile = ScannedFile {
                path,
                size,
                file_type,
            };
            files.push(file);
        }
    }
    files
}

/// Return wether the file path is hidden or not
pub fn is_hidden(entry: &DirEntry) -> bool {
    let is_hidden = entry.depth() > 0
        && entry
            .file_name()
            .to_str()
            .map(|s| s.starts_with("."))
            .unwrap_or(false);

    is_hidden
}

pub fn is_compressed(entry: &DirEntry) -> bool {
    let is_compressed_file = entry.depth() > 0
        && entry
            .path()
            .file_stem()
            .and_then(|s| s.to_str())
            .is_some_and(|s| s.ends_with("_comp"));

    let is_compressed_folder = entry.depth() > 0
    && entry
        .path()
        .parent()
        .and_then(|s|s.to_str())
        .is_some_and(|s| s.starts_with("Compressed"));

    let is_compressed = is_compressed_file && is_compressed_folder;
    is_compressed
}

/// detect filetype, return none if the file not have supported format
pub fn detect_file_type(path: &std::path::Path) -> Option<TypeFile> {
    let ext = path.extension()?.to_str()?.to_ascii_lowercase();
    match ext.as_str() {
        "png" => Some(TypeFile::Png),
        "jpg" => Some(TypeFile::Jpeg),
        "jpeg" => Some(TypeFile::Jpeg),
        "webp" => Some(TypeFile::Webp),
        _ => None,
    }
}
