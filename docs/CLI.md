# CLI
So you wanna look like a hacker huh?

## Help
```bash
comp-rs --help
```
Give you list command

```bash
comp-rs scan --help
```
Give you scan usage help

## Scan
```bash
comp-rs scan
```
Scan and compress file in current folder and do default settings `mode: beside`, `comprs: 2`
```bash
comp-rs scan . -m replace -l 4
```
This CLI, will scan root directory and compresses and replace the actual file.

### File Path
```bash
.
```
This line from CLI example before indicates file path you choose, example you can choose `./cat_images` or `./very_very_top_secret`, or scan an single image `./gallery/photo/cat.png` . or just do basic `.` to scan current directory 

### Mode
```bash
-m replace
```
This line from CLI example before decide where your compressed file goes, we have three mode: `folder`, `replace`, `beside`.

- `folder` = make a new folder called `Compressed/` for your files
- `replace` = replace your file with a new one
- `beside` = make a new file besides your actual file with a extended `_comp` filename

### Compression level
```bash
-l 4
```
This line from CLI example before decide how much compress the image take. we have `1` to `6` compression, with `6` is the maximum.