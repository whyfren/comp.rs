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


fn main() -> Result<(), oxipng::PngError> {
    println!("code is running, ig..."); 
    let img_path = "src/ex.png";
    // let mut bytes: Vec<u8> = Vec::new();

    // let img = ImageReader::open("src/ex.png")?.decode()?;
    // let img3 = ImageReader::open("src/ex.png")?.decode()?;
    // // let img2 = ImageReader::new(Cursor::new(bytes)).with_guessed_format()?.decode()?;

    // img.save("example_result.png")?;
    // img3.write_to(&mut Cursor::new(&mut bytes), image::ImageFormat::Png)?;



    let input = InFile::Path(PathBuf::from("src/ex.png"));
    let output = OutFile::from_path(PathBuf::from("output.png"));
    // Level 4 is a good balance of spe ed and compression
    let options = Options::from_preset(2);

    let (before, after) = optimize(&input, &output, &options)?;
    println!("Compressed {before} -> {after} bytes");
    png_lossless(img_path);
    Ok(())
}

// fn read() -> Result<(), Box<dyn std::error::Error>> {
    

//     Ok(())
// }

fn png_lossless(img: &str) -> Result<(), oxipng::PngError>{

    

    Ok(())
}