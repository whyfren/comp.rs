use std::{iter::Scan, path::{self, PathBuf}};

use crate::{scan::{
    ScannedFile,
    TypeFile
}, select::OutPath::{Beside, Replace}};

pub struct SelectedFile {
    pub path: PathBuf,
    pub size: u64,
    pub file_type: TypeFile,
    pub comprs: u8,
    pub out_path: PathBuf,
}

#[derive(PartialEq, Clone, Copy)]
pub enum OutPath {
    Folder,
    Replace,
    Beside,
}

pub fn selected_file_bulk(files: Vec<ScannedFile>, OutPath: OutPath, comprs: u8) -> Vec<SelectedFile> {
    let mut selected_files: Vec<SelectedFile> = Vec::new();

    for file in files {
        let mut out: PathBuf;
        match OutPath {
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

pub fn selected_file(file: &ScannedFile, OutPath: OutPath, comprs: u8) -> SelectedFile {
        let mut out: PathBuf;
        match OutPath {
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