use image::{
    // open,
    ImageReader,
    // ImageResult,
    // DynamicImage,
    // ImageDecoder,

};
// use std::io::Cursor;


fn main() -> Result<(), Box<dyn std::error::Error>> {
    // let mut bytes: Vec<u8> = Vec::new();

    let img = ImageReader::open("src/ex.png")?.decode()?;
    // let img2 = ImageReader::new(Cursor::new(bytes)).with_guessed_format()?.decode()?;

    img.save("example_result.png")?;
    // img2.write_to(&mut Cursor::new(&mut bytes), image::ImageFormat::Png)?;

    Ok(())
}

// fn read() -> Result<(), Box<dyn std::error::Error>> {
    

//     Ok(())
// }