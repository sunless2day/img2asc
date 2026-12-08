use std::{env::args, process::ExitCode};

const RED: &'static str = "\x1b[1;31m";
const GREEN: &'static str = "\x1b[1;32m";
const RESET: &'static str = "\x1b[0m";

fn main() -> ExitCode {
    let args: Vec<String> = args().skip(1).collect();

    if args.len() != 2 {
        eprintln!("{GREEN}usage:{RESET} img2asc <src_path> <image_width>");
        return ExitCode::FAILURE;
    }

    let img_width = match args[1].parse() {
        Ok(num) => num,
        Err(e) => {
            eprintln!("{RED}ERROR:{RESET} {e}");
            return ExitCode::FAILURE;
        }
    };

    match img2asc::image_to_ascii(&args[0], img_width, img2asc::CHAR_ASPECT, img2asc::RAMP) {
        Ok(out) => {
            println!("{out}");
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("{RED}ERROR:{RESET} {e}.");
            eprintln!("{GREEN}supported file formats: png, jpeg, gif and webp.{RESET}");
            ExitCode::FAILURE
        }
    }
}
