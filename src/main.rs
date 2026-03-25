use reqwest::{
    Client,
    header::{COOKIE, HeaderMap, HeaderValue},
};
use serde::Deserialize;

fn get_client(identity: &str) -> anyhow::Result<Client> {
    let mut headers = HeaderMap::new();
    headers.insert(
        COOKIE,
        HeaderValue::from_str(&format!("identity={identity}"))?,
    );

    Ok(Client::builder().default_headers(headers).build()?)
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "snake_case")]
enum Resolution {
    Semimonth,
    Day,
}

#[derive(Debug, Deserialize)]
struct PlaysG {
    alltime: bool,
    is_label: bool,
    beg_date: u32,
    end_date: u32,
    resolution: Resolution,
    dates: Vec<u32>,
    band_idx: Option<u32>, // idk
    breakout_data: Vec<PlaysBreakout>,
}

#[derive(Debug, Deserialize)]
struct PlaysBreakout {
    title: String,
    band_id: u32,
    data: Vec<[u32; 6]>,
    link: String,
}

#[derive(Debug, Deserialize)]
struct Plays {
    g: PlaysG,
}

async fn plays(
    client: Client,
    user: &str,
    user_id: &str,
    band_id: &str,
    alltime: bool,
) -> anyhow::Result<Plays> {
    let alltime = i32::from(alltime);

    let response = client.get(format!("https://{user}.bandcamp.com/api/bandstats/2/plays?user_id={user_id}&band_id={band_id}&alltime={alltime}")).send().await?;
    let text = response.text().await?;
    Ok(serde_json::from_str(&text)?)
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // have to be safely url encoded by the user
    let identity = std::env::var("IDENTITY")?;
    let user = std::env::var("USER")?;
    let user_id = std::env::var("USER_ID")?;
    let band_id = std::env::var("BAND_ID")?;

    let client = get_client(&identity)?;

    let plays = plays(client, &user, &user_id, &band_id, false).await?;

    println!("{plays:?}");

    Ok(())
}
