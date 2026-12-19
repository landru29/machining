use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Deserialize, Serialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Rectangle {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

impl TryFrom<String> for Rectangle {
    type Error = String;

    fn try_from(s: String) -> Result<Self, Self::Error> {
        s.parse()
    }
}

impl std::str::FromStr for Rectangle {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        //  doit parser une string de type: "[(10, 5), (5, 12)]" et en extraire les coordonnées pour créer un rectangle
        let values: Vec<f64> = s
            .chars()
            .map(|c| {
                if c.is_ascii_digit() || c == '-' || c == '.' {
                    c
                } else {
                    ' '
                }
            })
            .collect::<String>()
            .split_whitespace()
            .filter_map(|n| n.parse::<f64>().ok())
            .collect();

        if values.len() < 4 {
            return Err(format!("invalid rectangle format: {s}"));
        }

        Ok(Rectangle {
            x: values[0],
            y: values[1],
            width: values[2],
            height: values[3],
        })
    }
}