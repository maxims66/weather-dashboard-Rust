use thiserror::Error;

pub type WeatherResult<T> = std::result::Result<T, WeatherError>;

#[derive(Error, Debug)]
pub enum WeatherError {
    #[error("An error occurred while running the application\nError info: {0}")]
    GUI(#[from] eframe::Error),
}
