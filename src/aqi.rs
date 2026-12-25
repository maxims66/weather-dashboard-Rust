#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AqiCategory {
    Good,
    Fair,
    Moderate,
    Poor,
    VeryPoor,
    ExtremelyPoor,
}

impl AqiCategory {
    pub fn from_index(code: u16) -> Self {
        match code {
            0..=20 => Self::Good,
            21..=40 => Self::Fair,
            41..=60 => Self::Moderate,
            61..=80 => Self::Poor,
            81..=100 => Self::VeryPoor,
            101.. => Self::ExtremelyPoor,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Good => "Good",
            Self::Fair => "Fair",
            Self::Moderate => "Moderate",
            Self::Poor => "Poor",
            Self::VeryPoor => "Very poor",
            Self::ExtremelyPoor => "Extremely poor",
        }
    }

    pub fn advice(self) -> &'static str {
        match self {
            Self::Good => "Ideal for outdoor activities",
            Self::Fair => "Acceptable air quality for most people",
            Self::Moderate => "Mild risk for sensitive groups",
            Self::Poor => "May cause mild symptoms; limit intense outdoor activity",
            Self::VeryPoor => "Reduce physical exertion outdoors",
            Self::ExtremelyPoor => "Avoid outdoor physical activities",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn aqi_boundaries() {
        let cases = [
            (0, AqiCategory::Good),
            (20, AqiCategory::Good),
            (21, AqiCategory::Fair),
            (40, AqiCategory::Fair),
            (41, AqiCategory::Moderate),
            (60, AqiCategory::Moderate),
            (61, AqiCategory::Poor),
            (80, AqiCategory::Poor),
            (81, AqiCategory::VeryPoor),
            (100, AqiCategory::VeryPoor),
            (101, AqiCategory::ExtremelyPoor),
            (u16::MAX, AqiCategory::ExtremelyPoor),
        ];

        for (input, expected) in cases {
            assert_eq!(AqiCategory::from_index(input), expected, "input: {input}");
        }
    }
}
