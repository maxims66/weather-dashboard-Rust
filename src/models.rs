use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq)]
pub struct WeatherReport {
    pub location: Location,
    pub forecast: Forecast,
    pub air_quality: Option<AirQuality>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Forecast {
    pub current_weather: CurrentWeather,
    pub current_units: CurrentWeatherUnits,
    pub daily_forecast: Vec<DailyForecast>,
    pub daily_units: DailyForecastUnits,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Location {
    pub id: u32,
    pub name: String,
    pub country: String,
    pub latitude: f64,
    pub longitude: f64,
    pub timezone: String,
    pub population: Option<u32>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct CurrentWeather {
    pub update_time: String,

    pub temperature: f32,
    pub apparent_temperature: f32,
    pub relative_humidity: Option<f32>,
    pub wind_speed: Option<f32>,
    pub weather_code: Option<u16>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct CurrentWeatherUnits {
    pub temperature_unit: String,
    pub apparent_temperature_unit: String,
    pub relative_humidity_unit: String,
    pub wind_speed_unit: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct DailyForecast {
    pub date: String,
    pub temperature_max: Option<f32>,
    pub temperature_min: Option<f32>,
    pub precipitation_sum: Option<f32>,
    pub weather_code: Option<u16>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct DailyForecastUnits {
    pub temperature_max_unit: String,
    pub temperature_min_unit: String,
    pub precipitation_unit: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct AirQuality {
    pub update_time: String,

    pub european_aqi: Option<u16>,
    pub european_aqi_unit: String,
    pub pm10: Option<f32>,
    pub pm10_unit: String,
    pub pm2_5: Option<f32>,
    pub pm2_5_unit: String,
}
