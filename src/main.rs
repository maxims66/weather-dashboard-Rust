mod api;
mod app;
mod error;
mod models;

use std::process::ExitCode;

fn main() -> ExitCode {
    let result = app::run();

    if let Err(error) = result {
        eprintln!("{error}");
        return ExitCode::FAILURE;
    }

    ExitCode::SUCCESS
}
