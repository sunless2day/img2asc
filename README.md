# img2asc

a tiny CLI tool that turns an image into text right in your terminal.

it also ships a flexible (and undocumented) library that handles all the machinery for you, with a few sensible defaults.

> also, this is yet another spare project to exercise my programming skills so they don't atrophy while pushing through school...

---

## Installation

as always, you need the [Rust toolchain](https://rust-lang.org/tools/install/) installed on your machine.

then just clone the repo and install the package (make sure cargo's binary folder (usually `~/.cargo/bin`) is in your `$PATH`)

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

1.  the first argument is the path to an image in one of these formats: `png`, `jpeg`, `gif` or `webp`.

2.  the second is the width of the output, in characters. don't worry, the height is worked out for you so the image keeps roughly its original proportions.

> beware that a smaller width means a lower resolution

---

## Unnecessary yapping

I know the library is inefficient and could be improved with a different algorithm. I might change it in the future, or maybe never. no clue, but I hope it is of use to someone
