<div align="center">
<img src="comp.rs.png" alt="comp.rs" width="150">

# comp.rs

**Image compressor, without nonsense, completely free.**

[![Rust](https://img.shields.io/badge/Rust-000000?style=for-the-badge&logo=rust&logoColor=white)](https://rust-lang.org/)

[![MIT license](https://img.shields.io/github/license/whyfren/comp.rs?style=for-the-badge)](LICENSE.md)
[![GitHub release](https://img.shields.io/github/v/release/whyfren/comp.rs?style=for-the-badge)](https://github.com/whyfren/comp.rs/releases)

[![docs.rs](https://img.shields.io/docsrs/comp-rs?style=for-the-badge&logo=docs.rs)](https://docs.rs/comp-rs/latest/comp_rs/) 
[![Crates.io](https://img.shields.io/crates/v/comp-rs?include_prereleases&style=for-the-badge&logo=rust)](https://crates.io/crates/comp-rs)
</div>

## Preview

| Main Menu | Preview |
| :---: | :---: |
|![Main Menu](https://raw.githubusercontent.com/whyfren/comp.rs/main/docs/ScreenShoot/MainMenu.png)|![Preview](https://raw.githubusercontent.com/whyfren/comp.rs/main/docs/ScreenShoot/Preview.png)|

You can check the full image in our [Gallery](docs/GALLERY.md)

## Features
- **100% Pure Rust & Offline** - Without external binary, file never leaves your desktop.
- **Multi-Core Parallel Processing** - Using `rayon` for fast batch compressing session.
- **Safety Net** - Never makes your files larger.
- **Format Conversion** - Batch convert to `WebP` / `Jpg`
- **Output Control** - 3 Mode Output `replace` `beside` `folder` complete in [CLI Docs](docs/CLI.md)
- **Recursive folder scan** - Analyze your folder and find potential file media to compress.
- **Drag and Drop** - Specify the file you want to compress, one by one.
- **All-In-One: CLI, GUI & library** - Complete docs on [usage](#usage)


### Supported Format:
- Png
- Jpeg
- Jpg
- Webp

## Bench Mark
| Before    | After | Total | Done in |
| -------- | ------- | ------- | ------- |
| ~863MB  |  ~150MB   | 214 Images |  ~109s |

See in [Compressed Images](docs/ScreenShoot/CompressedFile.png)


## Installation
### Installation file
Available on Windows, Linux, And MacOS:
[Here](https://github.com/whyfren/comp.rs/releases)

### Via Cargo
Run the following command to globally install the comp-rs binary:
```bash
cargo install comp-rs
```

## Usage
### GUI
```bash
comp-rs
```
Or click our desktop icon

### CLI
```bash
comp-rs scan
```
Scan and compress file in current folder and do default `mode: beside`, `comprs: 2`

You can check more in [CLI Docs](docs/CLI.md)

### Library
Run the following Cargo command to add our library in your project directory:
```bash
cargo add comp-rs
```

#### Quick Example
```rust
use comp_rs::scan::scan;
use comp_rs::select::{selected_file_bulk, OutPath, CompMode};
use comp_rs::comp::{comp_bulk, ResizeOption};

fn main() {
    let files = scan("./photos".into());
    let selected = selected_file_bulk(files, OutPath::Beside, 4, CompMode::Default, ResizeOption::None);
    let compressed = comp_bulk(&selected).unwrap();
    println!("Compressed {} files!", compressed.len());
}
```
#### Library documentation
You can find our full documentation in [docs.rs/comp-rs/latest](https://docs.rs/comp-rs/latest/comp_rs/)


## Roadmap
You can check new feature or upcoming feature in [PROGRESS.md](docs/PROGRESS.md)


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
What AI is being used for :
- Knowing logic errors that occurs even when the rust compiler didn't show erorr messages.
- Knowing why GUI visuals not turning out as I expected.
- Knowing why this line of code is still red, even when I see the right code? (syntax or typo error).
- Searching syntax for new library in docs.rs
- Example code for new crates/ libs
- Review code

AI Tool used:
- Antigravity Desktop (I've told antigravity to do not touch my code, and only mentor me when i ask)
- Gemini AI on Google Search

Note:

The code is written by me, although AI is used.


