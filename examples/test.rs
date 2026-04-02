use bandcamp_stats::Client;
use chrono::Utc;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // have to be safely url encoded by the user
    let identity = std::env::var("IDENTITY")?;
    let user_id = std::env::var("USER_ID")?;
    let band_id = std::env::var("BAND_ID")?;

    let client = Client::new(&identity)?;

    let plays = client
        .plays(&user_id, &band_id, false, Some(Utc::now()))
        .await?;

    let mut tracks: Vec<_> = plays
        .breakout_data
        .into_iter()
        .map(|f| (f.data.into_iter().map(|g| g.total).sum::<i64>(), f.title))
        .collect();
    tracks.sort_unstable_by_key(|t| -t.0);
    println!("{tracks:?}");

    Ok(())
}
