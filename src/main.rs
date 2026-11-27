use image::{
    // open,
    ImageReader,
    // ImageResult,
    // DynamicImage,
    // ImageDecoder,

};
use oxipng::{optimize, 
    InFile, 
    Options, 
    OutFile
};
use std::io::Cursor;
use std::path::PathBuf;
use walkdir::{WalkDir, DirEntry};


fn main() -> Result<(), oxipng::PngError> {
    println!("code is running, ig..."); 
    let img_path = "src/ex.png";
    // let mut bytes: Vec<u8> = Vec::new();

    // let img = ImageReader::open("src/ex.png")?.decode()?;
    // let img3 = ImageReader::open("src/ex.png")?.decode()?;
    // // let img2 = ImageReader::new(Cursor::new(bytes)).with_guessed_format()?.decode()?;

    // img.save("example_result.png")?;
    // img3.write_to(&mut Cursor::new(&mut bytes), image::ImageFormat::Png)?;



    
    // let _ = png_lossless(img_path);
    let files = scan();

    for file in files {
        println!("{}", file.display());
    }

    Ok(())
}

// fn read() -> Result<(), Box<dyn std::error::Error>> {
    

//     Ok(())
// }

fn png_lossless(img: &str) -> Result<(), oxipng::PngError>{

    let input = InFile::Path(PathBuf::from(img));
    let output = OutFile::from_path(PathBuf::from("output.png"));
    // Level 4 is a good balance of spe ed and compression
    let options = Options::from_preset(2);

    let (before, after) = optimize(&input, &output, &options)?;
    println!("Compressed {before} -> {after} bytes");

    Ok(())
}

fn scan() -> Vec<PathBuf> {
    let mut files:Vec<PathBuf> = Vec::new();

    let walker = WalkDir::new(".").into_iter();
    for entry in walker.filter_entry(|e| !is_hidden(e)) {
        let entry = entry.unwrap();
        if entry.path().extension().is_some_and(|ext| ext.eq_ignore_ascii_case("png")) {
            files.push(entry.into_path());
        }
    }

    files
}

fn is_hidden(entry: &DirEntry) -> bool {
    let mut is_hidden = entry.depth() > 0 && entry.file_name() 
         .to_str()
         .map(|s| s.starts_with("."))
         .unwrap_or(false);


    is_hidden
}