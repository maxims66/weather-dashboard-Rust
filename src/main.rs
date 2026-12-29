mod api;
mod app;
mod aqi;
mod error;
mod models;
mod state;
mod storage;
mod weather_code;
mod worker;

use std::process::ExitCode;

fn main() -> ExitCode {
    let result = app::run();

    if let Err(error) = result {
        eprintln!("{error}");
        return ExitCode::FAILURE;
    }

    ExitCode::SUCCESS
}
