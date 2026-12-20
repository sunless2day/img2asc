use std::path::Path;

use image::{GrayImage, ImageReader, ImageResult, RgbImage, imageops::FilterType};
pub use image::{ImageError, Rgb};

pub const CHAR_ASPECT: f64 = 0.43;

pub const RAMP: &[char] = &[' ', '░', '▒', '▓', '█'];

// private helpers

fn ramp_index(lum: u8, shades: usize) -> usize {
    usize::from(lum) * shades / 256
}

fn pixel_to_char(lum: u8, ramp: &[char]) -> char {
    ramp[ramp_index(lum, ramp.len())]
}

// any type implementing the `AsRef` trait is now valid for the API.
// I figured it out when switching OsString for String *insert sobbing emoji*
pub fn load(path: impl AsRef<Path>, width: u32, char_aspect: f64) -> ImageResult<GrayImage> {
    let img = ImageReader::open(path)?.with_guessed_format()?.decode()?;

    // new_height = new_width * (old_height / old_width) * character_aspect (formula to preserve the ratio)
    let height =
        (f64::from(width) * (f64::from(img.height()) / f64::from(img.width())) * char_aspect)
            .round()
            .max(1.0);

    let img = img.resize_exact(width, height as u32, FilterType::Triangle);

    Ok(img.to_luma8())
}

pub fn pixels_to_string(img: &GrayImage, ramp: &[char]) -> String {
    assert!(!ramp.is_empty(), "ramp can't be empty");

    let max_size = ramp.iter().map(|c| c.len_utf8()).max().unwrap_or(1) as u32;

    // x * y * m + y = y (x * m + 1)
    let mut out = String::with_capacity((img.height() * (img.width() * max_size + 1)) as usize);

    for row in img.rows() {
        for &pixel in row {
            out.push(pixel_to_char(pixel[0], ramp));
        }
        out.push('\n');
    }

    out
}

pub fn image_to_ascii(
    path: impl AsRef<Path>,
    width: u32,
    char_aspect: f64,
    ramp: &[char],
) -> ImageResult<String> {
    let img = load(path, width, char_aspect)?;

    Ok(pixels_to_string(&img, ramp))
}

pub fn pixels_to_image(
    img: &GrayImage,
    shades: usize,
    cell: (u32, u32),
    fg: Rgb<u8>,
    bg: Rgb<u8>,
) -> RgbImage {
    assert!(shades != 0, "shades can't be zero");

    let palette: Vec<Rgb<u8>> = (0..shades)
        .map(|i| {
            let t = if shades == 1 {
                0.0
            } else {
                i as f64 / (shades - 1) as f64
            };
            Rgb(std::array::from_fn(|c| {
                // uses linear interpolation to find the color each ramp character looks like
                (f64::from(bg[c]) + t * (f64::from(fg[c]) - f64::from(bg[c]))).round() as u8
            }))
        })
        .collect();

    let (cw, ch) = cell;

    RgbImage::from_fn(img.width() * cw, img.height() * ch, |x, y| {
        let lum = img.get_pixel(x / cw, y / ch)[0];
        palette[ramp_index(lum, shades)]
    })
}
