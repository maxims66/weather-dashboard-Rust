#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Intensity {
    Light,
    Moderate,
    Heavy,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WeatherCondition {
    Clear,
    MainlyClear,
    PartlyCloudy,
    Overcast,
    Fog,
    RimeFog,
    Drizzle(Intensity),
    FreezingDrizzle(Intensity),
    Rain(Intensity),
    FreezingRain(Intensity),
    SnowGrains,
    Snow(Intensity),
    RainShowers(Intensity),
    SnowShowers(Intensity),
    Thunderstorm,
    ThunderstormWithHail(Intensity),
    Unknown(u16),
}

impl WeatherCondition {
    #[must_use]
    pub const fn from_code(code: u16) -> Self {
        match code {
            0 => Self::Clear,
            1 => Self::MainlyClear,
            2 => Self::PartlyCloudy,
            3 => Self::Overcast,

            45 => Self::Fog,
            48 => Self::RimeFog,

            51 => Self::Drizzle(Intensity::Light),
            53 => Self::Drizzle(Intensity::Moderate),
            55 => Self::Drizzle(Intensity::Heavy),
            56 => Self::FreezingDrizzle(Intensity::Light),
            57 => Self::FreezingDrizzle(Intensity::Heavy),

            61 => Self::Rain(Intensity::Light),
            63 => Self::Rain(Intensity::Moderate),
            65 => Self::Rain(Intensity::Heavy),
            66 => Self::FreezingRain(Intensity::Light),
            67 => Self::FreezingRain(Intensity::Heavy),

            71 => Self::Snow(Intensity::Light),
            73 => Self::Snow(Intensity::Moderate),
            75 => Self::Snow(Intensity::Heavy),
            77 => Self::SnowGrains,

            80 => Self::RainShowers(Intensity::Light),
            81 => Self::RainShowers(Intensity::Moderate),
            82 => Self::RainShowers(Intensity::Heavy),
            85 => Self::SnowShowers(Intensity::Light),
            86 => Self::SnowShowers(Intensity::Heavy),

            95 => Self::Thunderstorm,
            96 => Self::ThunderstormWithHail(Intensity::Moderate),
            99 => Self::ThunderstormWithHail(Intensity::Heavy),

            _ => Self::Unknown(code),
        }
    }

    pub const fn description(self) -> &'static str {
        match self {
            Self::Clear => "Clear sky",
            Self::MainlyClear => "Mainly clear",
            Self::PartlyCloudy => "Partly cloudy",
            Self::Overcast => "Overcast",

            Self::Fog => "Fog",
            Self::RimeFog => "Rime fog",

            Self::Drizzle(Intensity::Light) => "Light drizzle",
            Self::Drizzle(Intensity::Moderate) => "Moderate drizzle",
            Self::Drizzle(Intensity::Heavy) => "Dense drizzle",

            Self::FreezingDrizzle(Intensity::Light) => "Light freezing drizzle",
            Self::FreezingDrizzle(Intensity::Moderate) => "Moderate freezing drizzle",
            Self::FreezingDrizzle(Intensity::Heavy) => "Dense freezing drizzle",

            Self::Rain(Intensity::Light) => "Slight rain",
            Self::Rain(Intensity::Moderate) => "Moderate rain",
            Self::Rain(Intensity::Heavy) => "Heavy rain",

            Self::FreezingRain(Intensity::Light) => "Light freezing rain",
            Self::FreezingRain(Intensity::Moderate) => "Moderate freezing rain",
            Self::FreezingRain(Intensity::Heavy) => "Heavy freezing rain",

            Self::SnowGrains => "Snow grains",

            Self::Snow(Intensity::Light) => "Slight snow",
            Self::Snow(Intensity::Moderate) => "Moderate snow",
            Self::Snow(Intensity::Heavy) => "Heavy snow",

            Self::RainShowers(Intensity::Light) => "Slight rain showers",
            Self::RainShowers(Intensity::Moderate) => "Moderate rain showers",
            Self::RainShowers(Intensity::Heavy) => "Violent rain showers",

            Self::SnowShowers(Intensity::Light) => "Slight snow showers",
            Self::SnowShowers(Intensity::Moderate) => "Moderate snow showers",
            Self::SnowShowers(Intensity::Heavy) => "Heavy snow showers",

            Self::Thunderstorm => "Thunderstorm",
            Self::ThunderstormWithHail(Intensity::Light) => "Thunderstorm with slight hail",
            Self::ThunderstormWithHail(Intensity::Moderate) => "Thunderstorm with moderate hail",
            Self::ThunderstormWithHail(Intensity::Heavy) => "Thunderstorm with heavy hail",

            Self::Unknown(_) => "Unknown weather",
        }
    }

    pub const fn icon(self) -> &'static str {
        match self {
            Self::Clear => "☀️",
            Self::MainlyClear => "🌤",
            Self::PartlyCloudy => "⛅",
            Self::Overcast => "☁️",

            Self::Fog | Self::RimeFog => "🌫",

            Self::Drizzle(..) => "🌦",
            Self::FreezingDrizzle(..) => "🌧",
            Self::Rain(..) => "🌧",
            Self::FreezingRain(..) => "🌨",

            Self::SnowGrains | Self::Snow(..) => "❄",

            Self::RainShowers(..) => "🌦",
            Self::SnowShowers(..) => "🌨",

            Self::Thunderstorm => "🌩",
            Self::ThunderstormWithHail(..) => "⛈",

            Self::Unknown(..) => "❓",
        }
    }
}

#[cfg(test)]
mod tests {

    use super::*;

    #[test]
    fn weather_codes() {
        let cases = [
            (0, WeatherCondition::Clear),
            (2, WeatherCondition::PartlyCloudy),
            (3, WeatherCondition::Overcast),
            (45, WeatherCondition::Fog),
            (55, WeatherCondition::Drizzle(Intensity::Heavy)),
            (57, WeatherCondition::FreezingDrizzle(Intensity::Heavy)),
            (63, WeatherCondition::Rain(Intensity::Moderate)),
            (67, WeatherCondition::FreezingRain(Intensity::Heavy)),
            (75, WeatherCondition::Snow(Intensity::Heavy)),
            (81, WeatherCondition::RainShowers(Intensity::Moderate)),
            (86, WeatherCondition::SnowShowers(Intensity::Heavy)),
            (99, WeatherCondition::ThunderstormWithHail(Intensity::Heavy)),
            (4, WeatherCondition::Unknown(4)),
            (52, WeatherCondition::Unknown(52)),
            (u16::MAX, WeatherCondition::Unknown(u16::MAX)),
        ];

        for (input, expected) in cases {
            assert_eq!(
                WeatherCondition::from_code(input),
                expected,
                "input: {input}"
            );
        }
    }
}
