use std::process::ExitCode;

mod cli_stuff;
use cli_stuff::{parse_args, report, run};

fn main() -> ExitCode {
    match parse_args().and_then(run) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            report(&e);
            ExitCode::FAILURE
        }
    }
}
