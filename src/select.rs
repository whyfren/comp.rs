use std::{collections::HashSet, path::PathBuf};

use crate::{
    comp::ResizeOption,
    scan::{ScannedFile, TypeFile},
    select::OutPath::{Beside, Replace},
};

/// Struct for storing selected file data
pub struct SelectedFile {
    pub path: PathBuf,
    pub size: u64,
    pub file_type: TypeFile,
    pub comprs: u8,
    pub out_path: PathBuf,
    pub mode: CompMode,
    pub resize: ResizeOption,
}

/// Determines out file extension
#[derive(PartialEq, Clone)]
pub enum CompMode {
    /// Presrve actual file Extension
    Default,
    /// All format to Webp
    AllToWebp,
    /// All format to Jpg/Jpeg
    AllToJpeg,
}

/// Determines where the output files will be saved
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
pub fn selected_file_bulk(
    files: Vec<ScannedFile>,
    out_path: OutPath,
    comprs: u8,
    mode: CompMode,
    resize: ResizeOption,
) -> Vec<SelectedFile> {
    let mut selected_files: Vec<SelectedFile> = Vec::new();
    for file in files {
        selected_files.push(selected_file(&file, out_path, comprs, mode.clone(), resize));
    }
    resolve_path_conflict(&mut selected_files);
    selected_files
}

/// Turn scanned file into selected file.
/// Need outpath and comprs parameter
pub fn selected_file(
    file: &ScannedFile,
    out_path: OutPath,
    comprs: u8,
    mode: CompMode,
    resize: ResizeOption,
) -> SelectedFile {
    let mut out: PathBuf;
    match out_path {
        OutPath::Folder => {
            let parent = file.path.parent().unwrap_or(std::path::Path::new("."));
            let file_name = file.path.file_name().unwrap();
            out = parent.join("Compressed").join(file_name);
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
    match mode {
        CompMode::AllToJpeg => {
            out.set_extension("jpg");
        }
        CompMode::AllToWebp => {
            out.set_extension("webp");
        }
        CompMode::Default => {}
    }

    let selected_file = SelectedFile {
        path: (file.path.clone()),
        size: (file.size.clone()),
        file_type: (file.file_type.clone()),
        comprs,
        out_path: out,
        mode,
        resize,
    };

    selected_file
}


pub fn resolve_path_conflict(files: &mut [SelectedFile]) {
    let mut used: HashSet<String>  = HashSet::new();

    for file in files.iter_mut() {
        let mut key = file.out_path.clone().to_string_lossy().to_lowercase();
        let stem = file.out_path.file_stem().unwrap().to_str().unwrap().to_string();
        let ext = file.out_path.extension().unwrap().to_str().unwrap().to_string();
        let mut counter = 1;
        while used.contains(&key) {
            let new_name = format!("{}_{}.{}", stem, counter, ext);
            file.out_path = file.out_path.with_file_name(&new_name);
            counter += 1;

            key = file.out_path.to_string_lossy().to_lowercase();
        }
        used.insert(key);
    }
}