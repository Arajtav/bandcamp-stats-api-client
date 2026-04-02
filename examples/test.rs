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
    println!("{tracks:?}\n");

    let purchases = client.purchases(&user_id, &band_id, true, None).await?;

    let mut downloads: Vec<_> = purchases
        .breakout_data
        .into_iter()
        .map(|f| {
            (
                f.data.into_iter().map(|g| g.downloads).sum::<i64>(),
                f.title,
            )
        })
        .collect();
    downloads.sort_unstable_by_key(|t| -t.0);
    println!("{downloads:?}\n");

    let visits = client
        .visits(&user_id, &band_id, true, Some(Utc::now()))
        .await?;

    let mut sites: Vec<_> = visits
        .breakout_data
        .into_iter()
        .map(|f| {
            (
                f.data
                    .into_values()
                    .map(|g| g.into_iter().sum::<u64>())
                    .sum::<u64>(),
                f.host,
            )
        })
        .collect();
    sites.sort_unstable_by_key(|t| -t.0.cast_signed());
    println!("{sites:?}\n");

    Ok(())
}
