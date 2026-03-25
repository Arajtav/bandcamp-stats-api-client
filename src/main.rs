use chrono::{DateTime, TimeZone, Utc};
use reqwest::{
    Client,
    header::{COOKIE, HeaderMap, HeaderValue},
};
use serde::{Deserialize, Deserializer};

fn get_client(identity: &str) -> anyhow::Result<Client> {
    let mut headers = HeaderMap::new();
    headers.insert(
        COOKIE,
        HeaderValue::from_str(&format!("identity={identity}"))?,
    );

    Ok(Client::builder().default_headers(headers).build()?)
}

// todo: add all possible values
#[derive(Debug, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Resolution {
    Semimonth,
    Day,
}

#[derive(Debug, Deserialize)]
pub struct PlaysTimeRange {
    #[serde(deserialize_with = "deserialize_unix_epoch", rename = "beg_date")]
    pub start: DateTime<Utc>,
    #[serde(deserialize_with = "deserialize_unix_epoch", rename = "end_date")]
    pub end: DateTime<Utc>,
}

#[derive(Debug, Deserialize)]
pub struct Plays {
    pub alltime: bool,
    pub is_label: bool,
    #[serde(flatten)]
    pub when: PlaysTimeRange,
    pub resolution: Resolution,
    #[serde(deserialize_with = "deserialize_unix_epoch_vec")]
    pub dates: Vec<DateTime<Utc>>,
    pub band_idx: Option<u32>, // idk
    pub breakout_data: Vec<PlaysBreakout>,
}

pub fn deserialize_unix_epoch<'de, D>(deserializer: D) -> Result<DateTime<Utc>, D::Error>
where
    D: Deserializer<'de>,
{
    let ts = u32::deserialize(deserializer)?;
    Utc.timestamp_opt(i64::from(ts), 0)
        .single()
        .ok_or_else(|| serde::de::Error::custom(format!("invalid unix timestamp: {ts}")))
}

pub fn deserialize_unix_epoch_vec<'de, D>(deserializer: D) -> Result<Vec<DateTime<Utc>>, D::Error>
where
    D: Deserializer<'de>,
{
    let ts_vec = Vec::<u32>::deserialize(deserializer)?;
    ts_vec
        .into_iter()
        .map(|ts| {
            Utc.timestamp_opt(i64::from(ts), 0)
                .single()
                .ok_or_else(|| serde::de::Error::custom(format!("invalid unix timestamp: {ts}")))
        })
        .collect()
}

#[derive(Debug, Deserialize)]
pub struct PlaysBreakout {
    pub title: String,
    pub band_id: u32,
    #[serde(deserialize_with = "deserialize_play_data_vec")]
    pub data: Vec<PlayData>,
    pub link: String,
}

// TODO: I cannot check if `total` and `bandcamp` are not swapped as I do not have any embed plays.
#[derive(Debug, Clone, Copy, Default, derive_more::Add, derive_more::Sum)]
pub struct PlayData {
    pub complete: u32,
    pub partial: u32,
    pub skip: u32,
    pub bandcamp: u32,
    pub embed: u32,
    pub total: u32,
}

fn deserialize_play_data_vec<'de, D>(deserializer: D) -> Result<Vec<PlayData>, D::Error>
where
    D: Deserializer<'de>,
{
    let vec_of_arrays: Vec<[u32; 6]> = Deserialize::deserialize(deserializer)?;
    Ok(vec_of_arrays
        .into_iter()
        .map(|arr| PlayData {
            complete: arr[0],
            partial: arr[1],
            skip: arr[2],
            bandcamp: arr[3],
            embed: arr[4],
            total: arr[5],
        })
        .collect())
}

#[derive(Debug, Deserialize)]
struct PlaysResponse {
    #[serde(rename = "g")]
    inner: Plays,
}

impl Plays {
    #[must_use]
    pub fn get_tracks(&self) -> Vec<(String, String, PlayData)> {
        self.breakout_data
            .iter()
            .map(|t| {
                (
                    t.link.clone(),
                    t.title.clone(),
                    t.data.iter().copied().sum(),
                )
            })
            .collect()
    }
}

pub async fn plays(
    client: Client,
    user: &str,
    user_id: &str,
    band_id: &str,
    alltime: bool,
) -> anyhow::Result<Plays> {
    let alltime = i32::from(alltime);

    let response = client.get(format!("https://{user}.bandcamp.com/api/bandstats/2/plays?user_id={user_id}&band_id={band_id}&alltime={alltime}")).send().await?;
    let text = response.text().await?;
    Ok(serde_json::from_str::<PlaysResponse>(&text)?.inner)
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // have to be safely url encoded by the user
    let identity = std::env::var("IDENTITY")?;
    let user = std::env::var("USER")?;
    let user_id = std::env::var("USER_ID")?;
    let band_id = std::env::var("BAND_ID")?;

    let client = get_client(&identity)?;

    let plays = plays(client, &user, &user_id, &band_id, true).await?;

    let mut tracks = plays.get_tracks();
    tracks.sort_unstable_by_key(|t| -t.2.total.cast_signed());
    println!("{tracks:?}");

    Ok(())
}
