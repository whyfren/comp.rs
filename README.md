# comp.rs
![Rust](https://img.shields.io/badge/Rust-000000?style=for-the-badge&logo=rust&logoColor=white)
![Crates.io](https://img.shields.io/crates/v/comp-rs?style=for-the-badge&logo=rust)

A lightweight image compressor fully written in rust

## SneakPeek
Coming Soon!

## Features
### Recursive folder scan
analyze ur folder and found potential file media to compress

### CLI and GUI in one library
complete docs in how to use

### Drag and drop
You can drag and drop your files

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

## How To Use
### GUI
```bash
comp-rs
```
or click our desktop icon

### CLI
```bash
comp-rs scan
```
## Roadmap
You can check new feature or upcoming feaure in [PROGRESS.md](docs/PROGRESS.md)


## How to contribute
- install rust in [rustup.rs](https://rustup.rs/)
- fork our repo 
```bash
gh repo fork whyfren/comp.rs --clone
```
- commit your changes
- create pull request

## License
[MIT](LICENSE.md)

## AI Declaration
AI is being used for debugging.


