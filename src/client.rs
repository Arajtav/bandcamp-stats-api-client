use crate::plays::Plays;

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
    ) -> Result<Plays, anyhow::Error> {
        let alltime = i32::from(alltime);

        let response = self.client.get(format!("https://bandcamp.com/api/bandstats/2/plays?user_id={user_id}&band_id={band_id}&alltime={alltime}")).send().await?;
        let text = response.text().await?;

        #[derive(serde::Deserialize)]
        struct PlaysResponse {
            g: Plays,
        }

        Ok(serde_json::from_str::<PlaysResponse>(&text)?.g)
    }
}
