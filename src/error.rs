pub type WeatherResult<T> = Result<T, WeatherError>;

#[derive(thiserror::Error, Debug)]
pub enum WeatherError {
    #[error("An error occurred while running the application\nError info: {0}")]
    Gui(#[from] eframe::Error),

    #[error(
        "Error during data conversion for the field {field} in '{object}' object type\nReason: {reason}"
    )]
    ModelConversion {
        field: &'static str,
        object: &'static str,
        reason: &'static str,
    },

    #[error("The request failed: {0}")]
    RequestError(#[from] ureq::Error),

    #[error("Empty request\nReason: {reason}")]
    EmptyRequest { reason: &'static str },

    #[error("Could not access the application file: {0}")]
    Io(#[from] std::io::Error),

    #[error("The favorites file is invalid: {0}")]
    Json(#[from] serde_json::Error),

    #[error("No data directory is available on this system")]
    NoDataDirectory,

    #[error("Could not start the worker thread: {reason}")]
    Thread { reason: String },
}
