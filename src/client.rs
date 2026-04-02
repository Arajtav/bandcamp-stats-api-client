use chrono::{DateTime, Utc};

use crate::{
    plays::PlaysBreakout,
    purchases::PurchaseBreakout,
    shared::{ApiResponse, StatsEnvelope, api_url},
    visits::VisitBreakout,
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

    fn common_params_url(
        endpoint: &str,
        user_id: &str,
        band_id: &str,
        alltime: bool,
        end_date: Option<DateTime<Utc>>,
    ) -> String {
        let mut params = vec![("user_id", user_id), ("band_id", band_id)];
        if alltime {
            params.push(("alltime", "1"));
        }

        let end_date = end_date.map(|ed| ed.timestamp().to_string());
        if let Some(end_date) = &end_date {
            params.push(("end_date", end_date));
        }

        api_url(endpoint, &params)
    }

    pub async fn plays(
        &self,
        user_id: &str,
        band_id: &str,
        alltime: bool,
        end_date: Option<DateTime<Utc>>,
    ) -> Result<StatsEnvelope<PlaysBreakout>, anyhow::Error> {
        let url = Self::common_params_url("plays", user_id, band_id, alltime, end_date);
        let response = self.client.get(url).send().await?;
        let text = response.text().await?;

        Ok(serde_json::from_str::<ApiResponse<_>>(&text)?.inner)
    }

    pub async fn purchases(
        &self,
        user_id: &str,
        band_id: &str,
        alltime: bool,
        end_date: Option<DateTime<Utc>>,
    ) -> Result<StatsEnvelope<PurchaseBreakout>, anyhow::Error> {
        let url = Self::common_params_url("downloads", user_id, band_id, alltime, end_date);
        let response = self.client.get(url).send().await?;
        let text = response.text().await?;

        Ok(serde_json::from_str::<ApiResponse<_>>(&text)?.inner)
    }

    pub async fn visits(
        &self,
        user_id: &str,
        band_id: &str,
        alltime: bool,
        end_date: Option<DateTime<Utc>>,
    ) -> Result<StatsEnvelope<VisitBreakout>, anyhow::Error> {
        let url = Self::common_params_url("visits", user_id, band_id, alltime, end_date);
        let response = self.client.get(url).send().await?;
        let text = response.text().await?;

        Ok(serde_json::from_str::<ApiResponse<_>>(&text)?.inner)
    }
}
