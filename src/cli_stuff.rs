use std::{
    env,
    // first time I'm using OsString for arguments, gotta get used to it ig
    ffi::{OsStr, OsString},
    num::ParseIntError,
    path::PathBuf,
};

use img2asc::{ImageError, Rgb};

const RED: &str = "\x1b[1;31m";
const GREEN: &str = "\x1b[1;32m";
const BLUE: &str = "\x1b[1;34m";
const DEFAULT: &str = "\x1b[39m";
const RESET: &str = "\x1b[0m";

// I might change these defaults in the future, but I think they're good as they are
const CELL: (u32, u32) = (1, 1);
const FG: Rgb<u8> = Rgb([255, 255, 255]);
const BG: Rgb<u8> = Rgb([0, 0, 0]);

// without a limit, I fear someone would be silly enough to try something like `981279812`
// which could potentially use up too much memory anyway, so the process is likely to be killed
// (I tested it. it happened.)
const MAX_WIDTH: u32 = 2000;

// same as above, but this is for the output pixels before calling `pixels_to_image`
const MAX_PIXELS: u64 = 10u64.pow(8);

enum Output {
    Stdout,
    Image { path: PathBuf, scale: u32 },
}

pub struct Args {
    path: PathBuf,
    width: u32,
    output: Output,
}

pub enum CliError {
    Usage,
    BadNumber(&'static str, ParseIntError),
    NotANumber(&'static str),
    Zero(&'static str),
    WidthTooBig(u32),
    ScaleTooBig(u32),
    OutputTooBig(u64, u64),
    Image(ImageError),
}

impl From<ImageError> for CliError {
    fn from(e: ImageError) -> Self {
        CliError::Image(e)
    }
}

pub fn parse_args() -> Result<Args, CliError> {
    let args: Vec<OsString> = env::args_os().skip(1).collect();
    let args: Vec<&OsStr> = args.iter().map(OsString::as_os_str).collect();

    // every valid set of arguments is one arm, anything else is an error
    let (path, width, output) = match args.as_slice() {
        [path, width] => (path, width, Output::Stdout),
        [path, width, o, out] if *o == "-o" => (
            path,
            width,
            Output::Image {
                path: PathBuf::from(*out),
                scale: 1,
            },
        ),
        [path, width, a, x, b, y] => {
            // now instead of crashing on invalid UTF-8, it simply returns an error
            let (out, s) = match (a.to_str(), b.to_str()) {
                (Some("-o"), Some("-s")) => (x, y),
                (Some("-s"), Some("-o")) => (y, x),
                _ => return Err(CliError::Usage),
            };
            (
                path,
                width,
                Output::Image {
                    path: PathBuf::from(*out),
                    scale: parse_positive(s, "scale")?,
                },
            )
        }
        _ => return Err(CliError::Usage),
    };

    let width = parse_positive(width, "width")?;

    if width > MAX_WIDTH {
        return Err(CliError::WidthTooBig(width));
    }

    Ok(Args {
        path: PathBuf::from(*path),
        width,
        output,
    })
}

fn parse_positive(s: &OsStr, name: &'static str) -> Result<u32, CliError> {
    // a non-UTF-8 argument can't be a number anyway
    let s = s.to_str().ok_or(CliError::NotANumber(name))?;
    match s.parse() {
        Ok(0) => Err(CliError::Zero(name)),
        Ok(n) => Ok(n),
        Err(e) => Err(CliError::BadNumber(name, e)),
    }
}

pub fn run(arg: Args) -> Result<(), CliError> {
    match arg.output {
        Output::Stdout => {
            let img = img2asc::load(&arg.path, arg.width, img2asc::CHAR_ASPECT)?;
            print!("{}", img2asc::pixels_to_string(&img, img2asc::RAMP));
        }
        Output::Image { path: out, scale } => {
            // making sure the user doesn't enter an absurd size like -s `198109823`
            let cell = CELL
                .0
                .checked_mul(scale)
                .zip(CELL.1.checked_mul(scale))
                .ok_or(CliError::ScaleTooBig(scale))?;

            // each cell is `cell` pixels, so the aspect must match its shape (scale cancels out)
            let aspect = f64::from(cell.0) / f64::from(cell.1);
            let img = img2asc::load(&arg.path, arg.width, aspect)?;

            // u32 * u32 always fits in a u64, so these two can't overflow
            let w = u64::from(img.width()) * u64::from(cell.0);
            let h = u64::from(img.height()) * u64::from(cell.1);

            // but w * h can (e.g. `-s 4000000000`), so an overflow counts as too big too
            if w.checked_mul(h).is_none_or(|px| px > MAX_PIXELS) {
                return Err(CliError::OutputTooBig(w, h));
            }

            img2asc::pixels_to_image(&img, img2asc::RAMP.len(), cell, FG, BG).save(out)?;
        }
    }

    Ok(())
}

pub fn report(e: &CliError) {
    match e {
        CliError::Usage => eprintln!(
            "{GREEN}usage: {DEFAULT}img2asc {BLUE}<path_to_image> <image_width> {DEFAULT}[{BLUE}-o <out_path> {DEFAULT}[{BLUE}-s <scale>{DEFAULT}]]{RESET}"
        ),
        CliError::BadNumber(name, e) => eprintln!("{RED}ERROR:{RESET} {name}: {e}."),
        CliError::NotANumber(name) => eprintln!("{RED}ERROR:{RESET} {name}: not a valid number."),
        CliError::Zero(name) => eprintln!("{RED}ERROR:{RESET} {name} must be at least 1."),
        CliError::WidthTooBig(width) => {
            eprintln!("{RED}ERROR:{RESET} width {width} is too big, the maximum is {MAX_WIDTH}.")
        }
        CliError::ScaleTooBig(n) => eprintln!("{RED}ERROR:{RESET} scale {n} is too big."),
        CliError::OutputTooBig(w, h) => eprintln!(
            "{RED}ERROR:{RESET} output would be {w}x{h} px, try a smaller width or scale."
        ),
        CliError::Image(e) => {
            eprintln!("{RED}ERROR:{RESET} {e}");
            if matches!(e, ImageError::Unsupported(_)) {
                eprintln!(
                    "{GREEN}supported file formats: {BLUE}png{DEFAULT}, {BLUE}jpg{DEFAULT}/{BLUE}jpeg{DEFAULT}, {BLUE}gif {DEFAULT}and {BLUE}webp{DEFAULT}.{RESET}"
                );
            }
        }
    }
}
