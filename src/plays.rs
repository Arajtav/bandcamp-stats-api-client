use serde::{Deserialize, Deserializer};

#[derive(Debug, Clone, Copy, Default)]
pub struct PlayData {
    pub complete: i64,
    pub partial: i64,
    pub skip: i64,
    pub bandcamp: i64,
    pub embed: i64,
    pub total: i64,
}

impl<'de> Deserialize<'de> for PlayData {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        <[i64; 6]>::deserialize(deserializer).map(|a| PlayData {
            complete: a[0],
            partial: a[1],
            skip: a[2],
            bandcamp: a[3],
            embed: a[4],
            total: a[5],
        })
    }
}

#[derive(Debug, Deserialize)]
pub struct PlaysBreakout {
    pub title: String,
    pub band_id: i64,
    pub data: Vec<PlayData>,
    pub link: String,
}
