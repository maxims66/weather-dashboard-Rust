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
}
