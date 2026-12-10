# img2asc

a tiny CLI tool that turns an image into text right in your terminal.

it also ships a flexible (and barely documented) library that handles all the machinery for you, with a few sensible defaults.

> also, this is yet another spare project to exercise my programming skills so they don't atrophy while pushing through school...

---

## Installation

as always, you need the [Rust toolchain](https://rustup.rs/) installed on your machine.

then just clone the repo and install it. make sure cargo's binary folder (usually `~/.cargo/bin`) is in your `$PATH`.

```sh
git clone https://github.com/sunless2day/img2asc.git
cd img2asc
cargo install --path .
```

or you can just install it straight from this repo:

```sh
cargo install --git https://github.com/sunless2day/img2asc.git
```

---

## Usage

```sh
img2asc <path_to_image> <image_width>
```

1. the first argument is the path to an image in one of these formats: `png`, `jpg`/`jpeg`, `gif` or `webp`.

2. the second is the width of the output, in characters. don't worry, the height is worked out for you so the image keeps roughly its original proportions.

> beware that a smaller width means a lower resolution.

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
cargo add --git https://github.com/sunless2day/img2asc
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

---

## Unnecessary yapping

I know the library is inefficient and could be improved with a different algorithm. I might change it in the future, or maybe never. no clue, but I hope it is of use to someone.
