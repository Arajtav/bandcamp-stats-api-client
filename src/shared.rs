use chrono::{DateTime, TimeZone, Utc};
use serde::{Deserialize, Deserializer};
use serde_with::{DefaultOnNull, serde_as};

#[derive(Debug, Deserialize)]
pub(crate) struct ApiResponse<T> {
    #[serde(rename = "g")]
    pub inner: StatsEnvelope<T>,
}

#[derive(Debug, Deserialize, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct TimeSpan {
    #[serde(rename = "beg_date", with = "chrono::serde::ts_seconds")]
    pub start: DateTime<Utc>,
    #[serde(rename = "end_date", with = "chrono::serde::ts_seconds")]
    pub end: DateTime<Utc>,
}

fn ts_seconds_vec<'de, D>(deserializer: D) -> Result<Vec<DateTime<Utc>>, D::Error>
where
    D: Deserializer<'de>,
{
    let timestamps = Vec::<i64>::deserialize(deserializer)?;

    timestamps
        .into_iter()
        .map(|ts| {
            Utc.timestamp_opt(ts, 0)
                .single()
                .ok_or_else(|| serde::de::Error::custom("invalid timestamp"))
        })
        .collect()
}

#[serde_as]
#[derive(Debug, Deserialize)]
pub struct StatsEnvelope<T> {
    #[serde_as(deserialize_as = "DefaultOnNull")]
    #[serde(default)]
    pub alltime: bool,

    pub is_label: bool,

    #[serde(flatten)]
    pub timespan: TimeSpan,

    pub resolution: String,

    #[serde(deserialize_with = "ts_seconds_vec")]
    pub dates: Vec<DateTime<Utc>>,

    #[serde(default)]
    pub band_idx: Option<i64>,

    pub breakout_data: Vec<T>,
}

pub(crate) fn api_url(endpoint: &str, params: &[(&str, &str)]) -> String {
    if params.is_empty() {
        return format!("https://bandcamp.com/api/bandstats/2/{endpoint}");
    }

    let query = params
        .iter()
        .map(|(k, v)| format!("{k}={v}"))
        .collect::<Vec<_>>()
        .join("&");

    format!("https://bandcamp.com/api/bandstats/2/{endpoint}?{query}")
}
