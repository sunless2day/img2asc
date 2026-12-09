pub use image::ImageError;
use image::{GrayImage, ImageReader, ImageResult, imageops::FilterType};

pub const CHAR_ASPECT: f64 = 0.43;

pub const RAMP: &[char] = &[' ', '░', '▒', '▓', '█'];

pub fn load(path: &str, width: u32, char_aspect: f64) -> ImageResult<GrayImage> {
    let img = ImageReader::open(path)?.with_guessed_format()?.decode()?;

    // new_height = new_width * (old_height / old_width) * character_aspect (formula to preserve the ratio)
    let height = (width as f64 * (img.height() as f64 / img.width() as f64) * char_aspect)
        .round()
        .max(1.0);

    let img = img.resize_exact(width, height as u32, FilterType::Triangle);

    Ok(img.to_luma8())
}

fn pixel_to_char(lum: u8, ramp: &[char]) -> char {
    let idx = usize::from(lum) * ramp.len() / 256;

    ramp[idx]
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
    path: &str,
    width: u32,
    char_aspect: f64,
    ramp: &[char],
) -> ImageResult<String> {
    let img = load(path, width, char_aspect)?;

    Ok(pixels_to_string(&img, ramp))
}
