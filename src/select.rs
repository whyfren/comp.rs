use std::path::PathBuf;

use crate::{scan::{
    ScannedFile,
    TypeFile
}, select::OutPath::{Beside, Replace}};

/// Struct for storing selected file data
pub struct SelectedFile {
    pub path: PathBuf,
    pub size: u64,
    pub file_type: TypeFile,
    pub comprs: u8,
    pub out_path: PathBuf,
}

/// Detercargo doc --no-deps --openmines where the output files will be saved
#[derive(PartialEq, Clone, Copy)]
pub enum OutPath {
    /// Save file into `Compressed/` folder
    Folder,
    /// Replace current file
    Replace,
    /// Save file beside the actual file with `_comp` before the file extension
    Beside,
}

/// Turn scanned file vector into selected file vector.
/// Need outpath and comprs parameter
pub fn selected_file_bulk(files: Vec<ScannedFile>, out_path: OutPath, comprs: u8) -> Vec<SelectedFile> {
    let mut selected_files: Vec<SelectedFile> = Vec::new();
    for file in files {
        let mut out: PathBuf;
        match out_path {
            OutPath::Folder => {
                out = PathBuf::from("Compressed");
                out.push(&file.path);
            }
            Replace => {
                out = PathBuf::from(&file.path);
            }
            Beside => {
                let stem = file.path.file_stem().unwrap().to_str().unwrap();
                let ext = file.path.extension().unwrap().to_str().unwrap();
                out = file.path.with_file_name(format!("{}_comp.{}", stem, ext));
            }
        }
        let selected_file  = SelectedFile{
            path: (file.path),
            size: (file.size), 
            file_type: (file.file_type),
            comprs,
            out_path: out,
        };
        selected_files.push(selected_file);
    }
    selected_files
}

/// Turn scanned file into selected file.
/// Need outpath and comprs parameter
pub fn selected_file(file: &ScannedFile, out_path: OutPath, comprs: u8) -> SelectedFile {
        let mut out: PathBuf;
        match out_path {
            OutPath::Folder => {
                out = PathBuf::from("Compressed");
                out.push(&file.path);
            }
            Replace => {
                out = PathBuf::from(&file.path);
            }
            Beside => {
                let stem = file.path.file_stem().unwrap().to_str().unwrap();
                let ext = file.path.extension().unwrap().to_str().unwrap();
                out = file.path.with_file_name(format!("{}_comp.{}", stem, ext));
            }
        }
        let selected_file  = SelectedFile{
            path: (file.path.clone()),
            size: (file.size.clone()), 
            file_type: (file.file_type.clone()),
            comprs,
            out_path: out,
        };
    selected_file
}