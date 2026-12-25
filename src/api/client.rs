use super::dto;
use crate::error;
use crate::models;
use std::time::Duration;
use ureq::Agent;

const SEARCH_URL: &str = "https://geocoding-api.open-meteo.com/v1/search";

const FORECAST_URL: &str = "https://api.open-meteo.com/v1/forecast";
const FORECAST_CURRENT_PARAMETERS_LIST: &str =
    "temperature_2m,apparent_temperature,relative_humidity_2m,wind_speed_10m,weather_code";
const FORECAST_DAILY_PARAMETERS_LIST: &str =
    "weather_code,temperature_2m_max,temperature_2m_min,precipitation_sum";

const AIR_QUALITY_URL: &str = "https://air-quality-api.open-meteo.com/v1/air-quality";
const AIR_QUALITY_PARAMETERS_LIST: &str = "european_aqi,pm10,pm2_5";

fn normalize_search_query(name: &str) -> error::WeatherResult<&str> {
    let normalized_name = name.trim();
    if normalized_name.is_empty() {
        Err(error::WeatherError::EmptyRequest {
            reason: "location search field is empty",
        })
    } else {
        Ok(normalized_name)
    }
}

pub struct WeatherClient {
    agent: Agent,
}

impl WeatherClient {
    pub fn new() -> Self {
        let config = Agent::config_builder()
            .timeout_global(Some(Duration::from_secs(10)))
            .build();

        Self {
            agent: config.into(),
        }
    }

    pub fn search_locations(&self, name: &str) -> error::WeatherResult<Vec<models::Location>> {
        let name = normalize_search_query(name)?;

        let response: dto::LocationResponseDto = self
            .agent
            .get(SEARCH_URL)
            .query("name", name)
            .query("count", "5")
            .query("language", "en")
            .call()?
            .body_mut()
            .read_json()?;

        Ok(Vec::<models::Location>::from(response))
    }

    pub fn fetch_forecast(
        &self,
        location: &models::Location,
    ) -> error::WeatherResult<models::Forecast> {
        let response: dto::ForecastResponseDto = self
            .agent
            .get(FORECAST_URL)
            .query("latitude", location.latitude.to_string())
            .query("longitude", location.longitude.to_string())
            .query("current", FORECAST_CURRENT_PARAMETERS_LIST)
            .query("daily", FORECAST_DAILY_PARAMETERS_LIST)
            .query("forecast_days", "7")
            .query("timezone", "auto")
            .call()?
            .body_mut()
            .read_json()?;

        models::Forecast::try_from(response)
    }

    pub fn fetch_air_quality(
        &self,
        location: &models::Location,
    ) -> error::WeatherResult<models::AirQuality> {
        let response: dto::AirQualityResponseDto = self
            .agent
            .get(AIR_QUALITY_URL)
            .query("latitude", location.latitude.to_string())
            .query("longitude", location.longitude.to_string())
            .query("current", AIR_QUALITY_PARAMETERS_LIST)
            .query("timezone", "auto")
            .call()?
            .body_mut()
            .read_json()?;

        Ok(models::AirQuality::from(response))
    }

    pub fn fetch_report(
        &self,
        location: &models::Location,
    ) -> error::WeatherResult<models::WeatherReport> {
        let forecast = self.fetch_forecast(location)?;
        let air_quality = match self.fetch_air_quality(location) {
            Ok(value) => Some(value),
            Err(error) => {
                eprintln!("Air quality unavailable: {error}");
                None
            }
        };

        Ok(models::WeatherReport {
            location: location.clone(),
            forecast,
            air_quality,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EMPTY_SEARCH_TEXT: &str = "   ";
    const LOCATION_TEXT: &str = "Chisinau";
    const LOCATION_TEXT_WITH_SPACES: &str = "   Chisinau   ";
    const INEXISTENT_LOCATION_TEXT: &str = "asdadasdadsasdfgfgfdhgdsfsqfdsf";

    #[test]
    fn check_trim() -> Result<(), Box<dyn std::error::Error>> {
        let response = normalize_search_query(LOCATION_TEXT_WITH_SPACES)?;

        assert_eq!(response, LOCATION_TEXT);
        Ok(())
    }

    #[test]
    fn check_trim_on_normal_text() -> Result<(), Box<dyn std::error::Error>> {
        let response = normalize_search_query(LOCATION_TEXT)?;

        assert_eq!(response, LOCATION_TEXT);
        Ok(())
    }

    #[test]
    fn err_empty_search() -> Result<(), Box<dyn std::error::Error>> {
        let response_1 = normalize_search_query(EMPTY_SEARCH_TEXT);
        let response_2 = normalize_search_query("");

        assert!(matches!(
            response_1,
            Err(error::WeatherError::EmptyRequest { .. })
        ));
        assert!(matches!(
            response_2,
            Err(error::WeatherError::EmptyRequest { .. })
        ));
        Ok(())
    }

    #[test]
    #[ignore = "requires network access"]
    fn check_location_search() -> Result<(), Box<dyn std::error::Error>> {
        let response = WeatherClient::new().search_locations(LOCATION_TEXT)?;

        assert!(!response.is_empty());
        Ok(())
    }

    #[test]
    #[ignore = "requires network access"]
    fn check_location_report() -> Result<(), Box<dyn std::error::Error>> {
        let client = WeatherClient::new();
        let location_response = client.search_locations(LOCATION_TEXT)?;

        let Some(location) = location_response.first() else {
            return Err("Expected to find a location".into());
        };
        println!("Found location: {}", location.name);

        let report_response = client.fetch_report(location)?;

        assert!(report_response.air_quality.is_some());
        assert!(report_response.forecast.daily_forecast.len() == 7);
        Ok(())
    }

    #[test]
    #[ignore = "requires network access"]
    fn check_inexistent_location_search() -> Result<(), Box<dyn std::error::Error>> {
        let response = WeatherClient::new().search_locations(INEXISTENT_LOCATION_TEXT)?;

        assert!(response.is_empty());
        Ok(())
    }
}
