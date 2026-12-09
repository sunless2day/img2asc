use std::{env::args, process::ExitCode};

const RED: &str = "\x1b[1;31m";
const GREEN: &str = "\x1b[1;32m";
const BLUE: &str = "\x1b[1;34m";
const DEFAULT: &str = "\x1b[39m";
const RESET: &str = "\x1b[0m";

fn main() -> ExitCode {
    let args: Vec<String> = args().skip(1).collect();

    if args.len() != 2 {
        eprintln!("{GREEN}usage: {DEFAULT}img2asc {BLUE}<path_to_image> <image_width>{RESET}");
        return ExitCode::FAILURE;
    }

    let img_width: u32 = match args[1].parse() {
        Ok(num) => num,
        Err(e) => {
            eprintln!("{RED}ERROR:{RESET} {e}.");

            return ExitCode::FAILURE;
        }
    };

    if img_width == 0 {
        eprintln!("{RED}ERROR:{RESET} width must be at least 1.");

        return ExitCode::FAILURE;
    }

    match img2asc::image_to_ascii(&args[0], img_width, img2asc::CHAR_ASPECT, img2asc::RAMP) {
        Ok(out) => {
            print!("{out}");
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("{RED}ERROR:{RESET} {e}");
            if matches!(e, img2asc::ImageError::Unsupported(_)) {
                eprintln!(
                    "{GREEN}supported file formats: {BLUE}png{DEFAULT}, {BLUE}jpg{DEFAULT}/{BLUE}jpeg{DEFAULT}, {BLUE}gif {DEFAULT}and {BLUE}webp{DEFAULT}.{RESET}"
                );
            }
            ExitCode::FAILURE
        }
    }
}
