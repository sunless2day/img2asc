# img2asc

a tiny CLI tool that turns an image into text right in your terminal.

it also ships a flexible (and barely documented) library that handles all the machinery for you, with a few sensible defaults.

> also, this is yet another spare project to exercise my programming skills so they don't atrophy while pushing through school...

---

## Installation

as always, you need the [Rust toolchain](https://rustup.rs/) installed on your machine.

then just install it from [crates.io](https://crates.io/crates/img2asc). make sure cargo's binary folder (usually `~/.cargo/bin`) is in your `$PATH`.

```sh
cargo install img2asc
```

or, if you want the latest unreleased changes, clone the repo and install it from source:

```sh
git clone https://github.com/sunless2day/img2asc.git
cd img2asc
cargo install --path .
```

---

## Usage

```sh
img2asc <path_to_image> <image_width> [-o <out_path> [-s <scale>]]
```

1. the first argument is the path to an image in one of these formats: `png`, `jpg`/`jpeg`, `gif` or `webp`.

2. the second is the width of the output, in characters (up to 2000). don't worry, the height is worked out for you so the image keeps roughly its original proportions.

> beware that a smaller width means a lower resolution.

### saving it as an image

by default the art is printed to your terminal, but with `-o` it's saved as an image instead:

```sh
img2asc cat.png 200 -o cat2asc.png
```

- `-o <out_path>` is where the image goes. the format is picked from the extension, and it can be any of the ones listed above.
- every character becomes a single pixel, in a shade of gray matching the character it would've been. so the output is `<image_width>` pixels wide.
- `-s <scale>` acts as a multiplier: `-s 2` turns every pixel into a 2x2 block, `-s 3` into a 3x3 one, and so on. it only works together with `-o`, and the order doesn't matter (`-s 2 -o out.png` works too).

> the output image is capped at 100 megapixels. a big width combined with a big scale is very large (they multiply), and the program would just run out of memory.

---

## Example

### running `img2asc example/mikucatgirl.jpg 210`:

| original                                                                                            | output                                                                                                               |
| --------------------------------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------- |
| <img src="./example/mikucatgirl.jpg" alt="if you're not seeing this, it's miku as a cat" width=300> | <img src="./example/mikucatgirl2asc.png" alt="same as the original but in ascii art. trust me, it worked" width=300> |

---

## Library

in case anyone was interested in the library more than the CLI tool itself...

add it to your project:

```sh
cargo add img2asc
```

then:

```rust
fn main() -> Result<(), img2asc::ImageError> {
    // this is exactly what the CLI does. `CHAR_ASPECT` and `RAMP` are the library's defaults
    let art = img2asc::image_to_ascii("cat.png", 80, img2asc::CHAR_ASPECT, img2asc::RAMP)?;
    print!("{art}");

    // don't like the defaults? use your own ramp, ordered from darkest to brightest
    let ramp = [' ', '.', '-', '=', '+', '*', '%', '$'];
    let art = img2asc::image_to_ascii("cat.png", 80, img2asc::CHAR_ASPECT, &ramp)?;
    print!("{art}");

    Ok(())
}
```

if you want even more control, `load` gives you the resized grayscale image and `pixels_to_string` turns it into text, so you're free to do whatever you want in between.

```rust
fn main() -> Result<(), img2asc::ImageError> {
    // the library's default is 0.43 because that's what looks right with my terminal and font,
    // tweak it if yours looks squished or stretched
    let img = img2asc::load("cat.png", 150, 0.43)?;

    // do whatever you want here

    // similar to the example above, you can provide your own ramp
    let ramp = [' ', '.', ':', '-', '+', 'x', '#', '@'];
    let art = img2asc::pixels_to_string(&img, &ramp);

    // you can print it like usual
    print!("{art}");

    // or write it to a file
    std::fs::write("cat2asc.txt", art)?;

    Ok(())
}
```

and if you'd rather have an image than text, `pixels_to_image` draws every character as a block of color, which is what the CLI does with `-o`:

```rust
use img2asc::Rgb;

fn main() -> Result<(), img2asc::ImageError> {
    // the blocks are 1x1 pixels (square), so the aspect has to be 1 / 1 = 1 to keep the proportions right
    // (you could also ignore the properties and pass an arbitrary aspect ratio, up to you)
    let img = img2asc::load("cat.png", 150, 1.0)?;

    // 5 shades (one per character in `RAMP`), 1x1 blocks, white on black
    let art = img2asc::pixels_to_image(&img, img2asc::RAMP.len(), (1, 1), Rgb([255, 255, 255]), Rgb([0, 0, 0]));
    art.save("cat2asc.png")?;

    Ok(())
}
```

> paths can be anything path-like: `&str`, `String`, `&Path`, `PathBuf`, `OsString`... so non-UTF-8 file names work too.

---

## Unnecessary yapping

I know the library is inefficient and could be improved with a different algorithm. I might change it in the future, or maybe never. no clue, but I hope it is of use to someone. and this version's feature (v0.6.0) lowk sucks. but if it's of use to someone, I hope they can appreciate it.
