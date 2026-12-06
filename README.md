# comp.rs
![Rust](https://img.shields.io/badge/Rust-000000?style=for-the-badge&logo=rust&logoColor=white)
![Crates.io](https://img.shields.io/crates/v/comp-rs?include_prereleases&style=for-the-badge&logo=rust)

A lightweight image compressor fully written in rust

## SneakPeek

| Main Menu | Preview |
| :---: | :---: |
|![Main Menu](docs/ScreenShoot/MainMenu.png)|![Preview](docs/ScreenShoot/Preview.png)|

You can check the full image in our [Gallery](docs/GALLERY.md)

## Features
### Recursive folder scan
- Analyze ur folder and found potential file media to compress

### CLI and GUI in one library
- Complete docs in how to use

### Drag and drop
- You can drag and drop your files

### Supported Format:
- Png
- Jpeg
- Jpg
- Webp

## Installation
### Installation file
Available on Windows, Linux, And MacOS:
[Here](https://github.com/whyfren/comp.rs/releases)

### Via Cargo
Running the following command to globally install the comp-rs binary:
```bash
cargo install comp-rs
```

## Install as library
Run the following Cargo command in your project directory:
```bash
cargo add comp-rs
```

### Quick Example
```rust
use comp_rs::scan::scan;
use comp_rs::select::{selected_file_bulk, OutPath};
use comp_rs::comp::comp_bulk;

fn main() {
    let files = scan("./photos".into());
    let selected = selected_file_bulk(files, OutPath::Beside, 4);
    let compressed = comp_bulk(&selected).unwrap();
    println!("Compressed {} files!", compressed.len());
}
```
### Library documentation
You can find our full documentation in [docs.rs/comp-rs/latest](https://docs.rs/comp-rs/latest/comp_rs/)

## How To Use
### GUI
```bash
comp-rs
```
Or click our desktop icon

### CLI
```bash
comp-rs scan
```

```bash
cargo run -- --help
```
```bash
cargo run -- scan --help

```bash
cargo run -- scan ./folder_tes -m replace -l 4
```

This CLI, will scan root directory and compresses and save the compressed file beside the actual file.

More CLI argument are upcomming

## Roadmap
You can check new feature or upcoming feaure in [PROGRESS.md](docs/PROGRESS.md)


## How to contribute
- Install rust in [rustup.rs](https://rustup.rs/)
- Fork our repo 
```bash
gh repo fork whyfren/comp.rs --clone
```
- Create new branch `feat/<YOUR_FEATURE>` or `docs/<YOUR_CHANGES>`
- Commit your changes
- Create pull request to `develop` branch

**Feel Free To Contribute!**

## License
[MIT](LICENSE.md)

## AI Declaration
AI is being used for debugging.


