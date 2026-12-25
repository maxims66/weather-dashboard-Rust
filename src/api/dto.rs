use crate::error;
use crate::models;
use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct LocationResponseDto {
    #[serde(default, rename = "results")]
    pub locations: Vec<LocationDto>,
}

impl From<LocationResponseDto> for Vec<models::Location> {
    fn from(response: LocationResponseDto) -> Self {
        response
            .locations
            .into_iter()
            .map(models::Location::from)
            .collect()
    }
}

#[derive(Debug, Deserialize)]
pub struct ForecastResponseDto {
    #[serde(rename = "current")]
    pub current_weather: CurrentForecastDto,
    pub current_units: CurrentForecastUnitsDto,

    #[serde(rename = "daily")]
    pub daily_forecast: DailyForecastDto,
    pub daily_units: DailyUnitsDto,
}

impl TryFrom<ForecastResponseDto> for models::Forecast {
    type Error = error::WeatherError;

    fn try_from(dto: ForecastResponseDto) -> Result<Self, Self::Error> {
        let daily = dto.daily_forecast;

        let days_count = daily.time.len();
        if days_count != daily.weather_code.len()
            || days_count != daily.precipitation_sum.len()
            || days_count != daily.temperature_2m_max.len()
            || days_count != daily.temperature_2m_min.len()
        {
            return Err(error::WeatherError::ModelConversion {
                field: "daily_forecast",
                object: "Forecast",
                reason: "partial days received",
            });
        }

        let current_weather = models::CurrentWeather::from(dto.current_weather);

        let current_units = models::CurrentWeatherUnits::from(dto.current_units);

        let daily_forecast = daily
            .time
            .into_iter()
            .zip(daily.temperature_2m_max)
            .zip(daily.temperature_2m_min)
            .zip(daily.precipitation_sum)
            .zip(daily.weather_code)
            .map(
                |(
                    (((date, temperature_max), temperature_min), precipitation_sum),
                    weather_code,
                )| models::DailyForecast {
                    date,
                    temperature_max,
                    temperature_min,
                    precipitation_sum,
                    weather_code,
                },
            )
            .collect();

        let daily_units = models::DailyForecastUnits {
            temperature_max_unit: dto.daily_units.temperature_2m_max,
            temperature_min_unit: dto.daily_units.temperature_2m_min,
            precipitation_unit: dto.daily_units.precipitation_sum,
        };

        Ok(Self {
            current_weather,
            current_units,
            daily_forecast,
            daily_units,
        })
    }
}

#[derive(Debug, Deserialize)]
pub struct AirQualityResponseDto {
    pub current_units: CurrentAirQualityUnitsDto,
    pub current: CurrentAirQualityDto,
}

impl From<AirQualityResponseDto> for models::AirQuality {
    fn from(dto: AirQualityResponseDto) -> Self {
        Self {
            update_time: dto.current.time,
            european_aqi: dto.current.european_aqi,
            european_aqi_unit: dto.current_units.european_aqi,
            pm10: dto.current.pm10,
            pm10_unit: dto.current_units.pm10,
            pm2_5: dto.current.pm2_5,
            pm2_5_unit: dto.current_units.pm2_5,
        }
    }
}

#[derive(Debug, Deserialize)]
pub struct LocationDto {
    pub id: u32,
    pub name: String,
    pub country: Option<String>,
    pub latitude: f64,
    pub longitude: f64,
    pub timezone: Option<String>,
    pub population: Option<u32>,
}

impl From<LocationDto> for models::Location {
    fn from(dto: LocationDto) -> Self {
        Self {
            id: dto.id,
            name: dto.name,
            country: dto.country.unwrap_or_else(|| String::from("Unknown")),
            latitude: dto.latitude,
            longitude: dto.longitude,
            timezone: dto.timezone.unwrap_or_else(|| String::from("Unknown")),
            population: dto.population,
        }
    }
}

#[derive(Debug, Deserialize)]
pub struct CurrentForecastDto {
    pub time: String,
    pub temperature_2m: f32,
    pub apparent_temperature: f32,
    pub relative_humidity_2m: Option<f32>,
    pub wind_speed_10m: Option<f32>,
    pub weather_code: Option<u16>,
}

impl From<CurrentForecastDto> for models::CurrentWeather {
    fn from(dto: CurrentForecastDto) -> Self {
        Self {
            update_time: dto.time,
            temperature: dto.temperature_2m,
            apparent_temperature: dto.apparent_temperature,
            relative_humidity: dto.relative_humidity_2m,
            wind_speed: dto.wind_speed_10m,
            weather_code: dto.weather_code,
        }
    }
}

#[derive(Debug, Deserialize)]
pub struct CurrentForecastUnitsDto {
    pub temperature_2m: String,
    pub apparent_temperature: String,
    pub relative_humidity_2m: Option<String>,
    pub wind_speed_10m: Option<String>,
}

impl From<CurrentForecastUnitsDto> for models::CurrentWeatherUnits {
    fn from(dto: CurrentForecastUnitsDto) -> Self {
        Self {
            temperature_unit: dto.temperature_2m,
            apparent_temperature_unit: dto.apparent_temperature,
            relative_humidity_unit: dto
                .relative_humidity_2m
                .unwrap_or_else(|| String::from("%")),
            wind_speed_unit: dto.wind_speed_10m.unwrap_or_else(|| String::from("km/h")),
        }
    }
}

#[derive(Debug, Deserialize)]
pub struct CurrentAirQualityDto {
    pub time: String,
    pub european_aqi: Option<u16>,
    pub pm10: Option<f32>,
    pub pm2_5: Option<f32>,
}

#[derive(Debug, Deserialize)]
pub struct CurrentAirQualityUnitsDto {
    pub european_aqi: String,
    pub pm10: String,
    pub pm2_5: String,
}

#[derive(Debug, Deserialize)]
pub struct DailyUnitsDto {
    pub temperature_2m_max: String,
    pub temperature_2m_min: String,
    pub precipitation_sum: String,
}

#[derive(Debug, Deserialize)]
pub struct DailyForecastDto {
    pub time: Vec<String>,
    pub weather_code: Vec<Option<u16>>,
    pub temperature_2m_max: Vec<Option<f32>>,
    pub temperature_2m_min: Vec<Option<f32>>,
    pub precipitation_sum: Vec<Option<f32>>,
}

#[cfg(test)]
mod tests {

    use super::*;

    const SEARCH_LOCATIONS_JSON: &str = r#"{"results":[{"id":618426,"name":"Chișinău","latitude":47.00902,"longitude":28.85938,"elevation":24.0,"feature_code":"PPLC","country_code":"MD","admin1_id":618069,"timezone":"Europe/Chisinau","population":635994,"country_id":617790,"country":"Moldova","admin1":"Chișinău Municipality"},{"id":682009,"name":"Chişineu-Criş","latitude":46.52509,"longitude":21.51844,"elevation":94.0,"feature_code":"PPL","country_code":"RO","admin1_id":686253,"admin2_id":682008,"timezone":"Europe/Bucharest","population":8171,"country_id":798549,"country":"Romania","admin1":"Arad County","admin2":"Oraş Chişineu-Criş"},{"id":6299776,"name":"Chișinău International Airport","latitude":46.92778,"longitude":28.93083,"elevation":122.0,"feature_code":"AIRP","country_code":"MD","admin1_id":618069,"timezone":"Europe/Chisinau","country_id":617790,"country":"Moldova","admin1":"Chișinău Municipality"}],"generationtime_ms":0.083128}"#;
    const NO_RESULTS_JSON: &str = r#"{ "generation_ms": 0.31 }"#;
    const FORECAST_JSON: &str = r#"{"latitude":47.00476,"longitude":28.783428,"generationtime_ms":0.2824068069458008,"utc_offset_seconds":7200,"timezone":"Europe/Chisinau","timezone_abbreviation":"GMT+2","elevation":206.0,"current_units":{"time":"iso8601","interval":"seconds","temperature_2m":"°C","apparent_temperature":"°C","relative_humidity_2m":"%","wind_speed_10m":"km/h","weather_code":"wmo code"},"current":{"time":"2026-12-23T13:15","interval":900,"temperature_2m":8.1,"apparent_temperature":6.4,"relative_humidity_2m":95,"wind_speed_10m":6.8,"weather_code":3},"daily_units":{"time":"iso8601","weather_code":"wmo code","temperature_2m_max":"°C","temperature_2m_min":"°C","precipitation_sum":"mm"},"daily":{"time":["2026-12-23","2026-12-24","2026-12-25","2026-12-26","2026-12-27","2026-12-28","2026-12-29"],"weather_code":[61,61,61,3,3,45,2],"temperature_2m_max":[9.3,7.0,5.4,4.0,2.5,4.1,5.8],"temperature_2m_min":[7.0,5.4,3.6,2.5,1.5,0.3,-1.4],"precipitation_sum":[0.30,11.10,1.80,0.00,0.00,0.00,0.00]}}"#;
    const DIFFERENT_LENGTH_DAILY_JSON: &str = r#"{"latitude":47.00476,"longitude":28.783428,"timezone":"Europe/Chisinau","current_units":{"time":"iso8601","interval":"seconds","temperature_2m":"°C","apparent_temperature":"°C","relative_humidity_2m":"%","wind_speed_10m":"km/h","weather_code":"wmo code"},"current":{"time":"2026-12-23T13:15","interval":900,"temperature_2m":8.1,"apparent_temperature":6.4,"relative_humidity_2m":95,"wind_speed_10m":6.8,"weather_code":3},"daily_units":{"time":"iso8601","weather_code":"wmo code","temperature_2m_max":"°C","temperature_2m_min":"°C","precipitation_sum":"mm"},"daily":{"time":["2026-12-23","2026-12-24","2026-12-25","2026-12-26","2026-12-27","2026-12-28","2026-12-29"],"weather_code":[61,61,61,3,3,45],"temperature_2m_max":[9.3,7.0,5.4,4.0,2.5],"temperature_2m_min":[7.0,5.4,3.6,2.5,1.5,-1.4],"precipitation_sum":[0.30,11.10,1.80,0.00,0.00,0.00,0.00]}}"#;
    const FORECAST_WITH_NULLS_JSON: &str = r#"{"latitude":47.00476,"longitude":28.783428,"generationtime_ms":0.2824068069458008,"utc_offset_seconds":7200,"timezone":"Europe/Chisinau","timezone_abbreviation":"GMT+2","elevation":206.0,"current_units":{"time":"iso8601","interval":"seconds","temperature_2m":"°C","apparent_temperature":"°C","relative_humidity_2m":"%","wind_speed_10m":"km/h","weather_code":"wmo code"},"current":{"time":"2026-12-23T13:15","interval":900,"temperature_2m":8.1,"apparent_temperature":6.4,"relative_humidity_2m":95,"wind_speed_10m":6.8,"weather_code":3},"daily_units":{"time":"iso8601","weather_code":"wmo code","temperature_2m_max":"°C","temperature_2m_min":"°C","precipitation_sum":"mm"},"daily":{"time":["2026-12-23","2026-12-24","2026-12-25","2026-12-26"],"weather_code":[61,3,45,2],"temperature_2m_max":[null,7.0,null,4.0],"temperature_2m_min":[7.0,null,null,2.5],"precipitation_sum":[0.30,null,null,0.00]}}"#;
    const MISSING_FIELDS_JSON: &str = r#"{"latitude":47.00476,"generationtime_ms":0.2824068069458008,"utc_offset_seconds":7200,"timezone":"Europe/Chisinau","timezone_abbreviation":"GMT+2","elevation":206.0,"current_units":{"time":"iso8601","interval":"seconds","temperature_2m":"°C","apparent_temperature":"°C","relative_humidity_2m":"%","wind_speed_10m":"km/h","weather_code":"wmo code"},"current":{"time":"2026-12-23T13:15","interval":900,"apparent_temperature":6.4,"relative_humidity_2m":95,"wind_speed_10m":6.8,"weather_code":3},"daily_units":{"time":"iso8601","weather_code":"wmo code","temperature_2m_max":"°C","temperature_2m_min":"°C","precipitation_sum":"mm"},"daily":{"time":["2026-12-23","2026-12-24","2026-12-25","2026-12-26","2026-12-27","2026-12-28","2026-12-29"],"weather_code":[61,61,61,3,3,45,2],"temperature_2m_max":[9.3,7.0,5.4,4.0,2.5,4.1,5.8],"temperature_2m_min":[7.0,5.4,3.6,2.5,1.5,0.3,-1.4],"precipitation_sum":[0.30,11.10,1.80,0.00,0.00,0.00,0.00]}}"#;
    const AIR_QUALITY_JSON: &str = r#"{"latitude":47.0,"longitude":28.8,"generationtime_ms":0.36072731018066406,"utc_offset_seconds":0,"timezone":"GMT","timezone_abbreviation":"GMT","elevation":206.0,"current_units":{"time":"iso8601","interval":"seconds","european_aqi":"EAQI","pm10":"μg/m³","pm2_5":"μg/m³"},"current":{"time":"2026-12-22T14:00","interval":3600,"european_aqi":26,"pm10":9.8,"pm2_5":8.0}}"#;

    #[test]
    fn parses_search_results() -> Result<(), Box<dyn std::error::Error>> {
        let response: LocationResponseDto = serde_json::from_str(SEARCH_LOCATIONS_JSON)?;
        let locations: Vec<models::Location> = response.into();

        let expected = vec![
            models::Location {
                id: 618426,
                name: String::from("Chișinău"),
                country: String::from("Moldova"),
                latitude: 47.00902,
                longitude: 28.85938,
                timezone: String::from("Europe/Chisinau"),
                population: Some(635994),
            },
            models::Location {
                id: 682009,
                name: String::from("Chişineu-Criş"),
                country: String::from("Romania"),
                latitude: 46.52509,
                longitude: 21.51844,
                timezone: String::from("Europe/Bucharest"),
                population: Some(8171),
            },
            models::Location {
                id: 6299776,
                name: String::from("Chișinău International Airport"),
                country: String::from("Moldova"),
                latitude: 46.92778,
                longitude: 28.93083,
                timezone: String::from("Europe/Chisinau"),
                population: None,
            },
        ];

        assert_eq!(locations, expected);
        Ok(())
    }

    #[test]
    fn parses_zero_search_results() -> Result<(), Box<dyn std::error::Error>> {
        let response: LocationResponseDto = serde_json::from_str(NO_RESULTS_JSON)?;
        let locations: Vec<models::Location> = response.into();

        assert!(locations.is_empty());
        Ok(())
    }

    #[test]
    fn parses_forecast_results() -> Result<(), Box<dyn std::error::Error>> {
        let response: ForecastResponseDto = serde_json::from_str(FORECAST_JSON)?;
        let forecast = models::Forecast::try_from(response)?;

        let expected = models::Forecast {
            current_weather: models::CurrentWeather {
                update_time: String::from("2026-12-23T13:15"),
                temperature: 8.1,
                apparent_temperature: 6.4,
                relative_humidity: Some(95.0),
                wind_speed: Some(6.8),
                weather_code: Some(3),
            },
            current_units: models::CurrentWeatherUnits {
                temperature_unit: String::from("°C"),
                apparent_temperature_unit: String::from("°C"),
                relative_humidity_unit: String::from("%"),
                wind_speed_unit: String::from("km/h"),
            },
            daily_forecast: vec![
                models::DailyForecast {
                    date: String::from("2026-12-23"),
                    temperature_max: Some(9.3),
                    temperature_min: Some(7.0),
                    precipitation_sum: Some(0.30),
                    weather_code: Some(61),
                },
                models::DailyForecast {
                    date: String::from("2026-12-24"),
                    temperature_max: Some(7.0),
                    temperature_min: Some(5.4),
                    precipitation_sum: Some(11.10),
                    weather_code: Some(61),
                },
                models::DailyForecast {
                    date: String::from("2026-12-25"),
                    temperature_max: Some(5.4),
                    temperature_min: Some(3.6),
                    precipitation_sum: Some(1.80),
                    weather_code: Some(61),
                },
                models::DailyForecast {
                    date: String::from("2026-12-26"),
                    temperature_max: Some(4.0),
                    temperature_min: Some(2.5),
                    precipitation_sum: Some(0.00),
                    weather_code: Some(3),
                },
                models::DailyForecast {
                    date: String::from("2026-12-27"),
                    temperature_max: Some(2.5),
                    temperature_min: Some(1.5),
                    precipitation_sum: Some(0.00),
                    weather_code: Some(3),
                },
                models::DailyForecast {
                    date: String::from("2026-12-28"),
                    temperature_max: Some(4.1),
                    temperature_min: Some(0.3),
                    precipitation_sum: Some(0.00),
                    weather_code: Some(45),
                },
                models::DailyForecast {
                    date: String::from("2026-12-29"),
                    temperature_max: Some(5.8),
                    temperature_min: Some(-1.4),
                    precipitation_sum: Some(0.00),
                    weather_code: Some(2),
                },
            ],
            daily_units: models::DailyForecastUnits {
                temperature_max_unit: String::from("°C"),
                temperature_min_unit: String::from("°C"),
                precipitation_unit: String::from("mm"),
            },
        };
        assert_eq!(forecast, expected);
        Ok(())
    }

    #[test]
    fn err_different_lengths_daily_results() -> Result<(), Box<dyn std::error::Error>> {
        let response: ForecastResponseDto = serde_json::from_str(DIFFERENT_LENGTH_DAILY_JSON)?;
        assert!(matches!(
            models::Forecast::try_from(response),
            Err(error::WeatherError::ModelConversion { .. })
        ));
        Ok(())
    }

    #[test]
    fn parses_forecast_with_null_daily_fields() -> Result<(), Box<dyn std::error::Error>> {
        let response: ForecastResponseDto = serde_json::from_str(FORECAST_WITH_NULLS_JSON)?;
        let forecast = models::Forecast::try_from(response)?;

        let expected = models::Forecast {
            current_weather: models::CurrentWeather {
                update_time: String::from("2026-12-23T13:15"),
                temperature: 8.1,
                apparent_temperature: 6.4,
                relative_humidity: Some(95.0),
                wind_speed: Some(6.8),
                weather_code: Some(3),
            },
            current_units: models::CurrentWeatherUnits {
                temperature_unit: String::from("°C"),
                apparent_temperature_unit: String::from("°C"),
                relative_humidity_unit: String::from("%"),
                wind_speed_unit: String::from("km/h"),
            },
            daily_forecast: vec![
                models::DailyForecast {
                    date: String::from("2026-12-23"),
                    temperature_max: None,
                    temperature_min: Some(7.0),
                    precipitation_sum: Some(0.30),
                    weather_code: Some(61),
                },
                models::DailyForecast {
                    date: String::from("2026-12-24"),
                    temperature_max: Some(7.0),
                    temperature_min: None,
                    precipitation_sum: None,
                    weather_code: Some(3),
                },
                models::DailyForecast {
                    date: String::from("2026-12-25"),
                    temperature_max: None,
                    temperature_min: None,
                    precipitation_sum: None,
                    weather_code: Some(45),
                },
                models::DailyForecast {
                    date: String::from("2026-12-26"),
                    temperature_max: Some(4.0),
                    temperature_min: Some(2.5),
                    precipitation_sum: Some(0.00),
                    weather_code: Some(2),
                },
            ],
            daily_units: models::DailyForecastUnits {
                temperature_max_unit: String::from("°C"),
                temperature_min_unit: String::from("°C"),
                precipitation_unit: String::from("mm"),
            },
        };

        assert_eq!(forecast, expected);
        Ok(())
    }

    #[test]
    fn err_missing_field_results() -> Result<(), Box<dyn std::error::Error>> {
        let response = serde_json::from_str::<ForecastResponseDto>(MISSING_FIELDS_JSON);
        assert!(response.is_err());
        Ok(())
    }

    #[test]
    fn parses_air_quality_results() -> Result<(), Box<dyn std::error::Error>> {
        let response: AirQualityResponseDto = serde_json::from_str(AIR_QUALITY_JSON)?;
        let air_quality = models::AirQuality::from(response);

        let expected = models::AirQuality {
            update_time: String::from("2026-12-22T14:00"),
            european_aqi: Some(26),
            european_aqi_unit: String::from("EAQI"),
            pm10: Some(9.8),
            pm10_unit: String::from("μg/m³"),
            pm2_5: Some(8.0),
            pm2_5_unit: String::from("μg/m³"),
        };
        assert_eq!(air_quality, expected);
        Ok(())
    }
}
