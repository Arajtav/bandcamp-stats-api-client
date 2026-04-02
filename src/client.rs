use chrono::{DateTime, Utc};

use crate::{
    plays::PlaysBreakout,
    shared::{ApiResponse, StatsEnvelope, api_url},
};

#[derive(Debug, Clone)]
pub struct Client {
    client: reqwest::Client,
}

impl Client {
    pub fn new(identity: &str) -> Result<Self, anyhow::Error> {
        let mut headers = reqwest::header::HeaderMap::new();
        headers.insert(
            reqwest::header::COOKIE,
            reqwest::header::HeaderValue::from_str(&format!("identity={identity}"))?,
        );

        Ok(Self {
            client: reqwest::Client::builder()
                .default_headers(headers)
                .build()?,
        })
    }

    pub async fn plays(
        &self,
        user_id: &str,
        band_id: &str,
        alltime: bool,
        end_date: Option<DateTime<Utc>>,
    ) -> Result<StatsEnvelope<PlaysBreakout>, anyhow::Error> {
        let mut params = vec![("user_id", user_id), ("band_id", band_id)];
        if alltime {
            params.push(("alltime", "1"));
        }

        let end_date = end_date.map(|ed| ed.timestamp().to_string());
        if let Some(end_date) = &end_date {
            params.push(("end_date", end_date));
        }

        let url = api_url("plays", &params);
        let response = self.client.get(url).send().await?;
        let text = response.text().await?;

        Ok(serde_json::from_str::<ApiResponse<_>>(&text)?.inner)
    }
}
