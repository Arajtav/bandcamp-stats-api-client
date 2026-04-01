use chrono::{DateTime, TimeZone, Utc};
use serde::{Deserialize, Deserializer};

// TODO: I cannot check if `total` and `bandcamp` are not swapped as I do not have any embed plays.
#[derive(Debug, Clone, Copy, Default)]
pub struct PlayData {
    pub complete: i32,
    pub partial: i32,
    pub skip: i32,
    pub bandcamp: i32,
    pub embed: i32,
    pub total: i32,
}

impl<'de> Deserialize<'de> for PlayData {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        <[i32; 6]>::deserialize(deserializer).map(|a| PlayData {
            complete: a[0],
            partial: a[1],
            skip: a[2],
            bandcamp: a[3],
            embed: a[4],
            total: a[5],
        })
    }
}

// TODO: add all possible values
#[derive(Debug, Deserialize, PartialEq, Eq, PartialOrd, Ord, Clone, Copy, Hash)]
#[serde(rename_all = "snake_case")]
pub enum Resolution {
    Semimonth,
    Day,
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

#[derive(Debug, Deserialize)]
pub struct Plays {
    pub alltime: bool,
    pub is_label: bool,
    #[serde(flatten)]
    pub timespan: TimeSpan,
    pub resolution: Resolution,
    #[serde(deserialize_with = "ts_seconds_vec")]
    pub dates: Vec<DateTime<Utc>>,
    pub band_idx: Option<u32>, // idk
    pub breakout_data: Vec<PlaysBreakout>,
}

#[derive(Debug, Deserialize)]
pub struct PlaysBreakout {
    pub title: String,
    pub band_id: u32,
    pub data: Vec<PlayData>,
    pub link: String,
}
