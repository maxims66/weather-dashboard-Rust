#[derive(Debug)]
pub struct Location {
    pub id: String,
    pub name: String,
    pub country: String,
    pub timezone: String,
    pub population: u32,
}

#[derive(Debug)]
pub struct CurrentWeather {
    pub timezone: String,
    pub update_time: String,

    pub temperature: f32,
    pub temperature_unit: String,
    pub apparent_temperature: f32,
    pub apparent_temperature_unit: String,

    pub relative_humidity: f32,
    pub relative_humidity_unit: String,

    pub wind_speed: f32,
    pub wind_speed_unit: String,

    pub precipitation_sum: f32,//??

    pub weather_code: u16,
}

#[derive(Debug)]
pub struct DailyForecast {
    pub timezone: String,
    pub time: String,

    pub temperature_max: f32,
    pub temperature_max_unit: String,

    pub temperature_min: f32,
    pub temperature_min_unit: String,

    pub precipitation_sum: f32,
    pub precipitation_unit: f32,

    pub weather_code: u16,
}
