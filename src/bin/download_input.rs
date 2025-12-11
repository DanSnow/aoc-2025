use reqwest::Client;
use rootcause::prelude::*;
use std::env;
use tokio::{fs, io::AsyncWriteExt};

#[tokio::main]
async fn main() -> Result<(), Report> {
    let client = Client::new();
    let day = env::args().nth(1).ok_or_else(|| report!("missing day"))?;
    let day = day.trim();
    println!("getting day {day} input");
    let res = client
        .get(format!("https://adventofcode.com/2025/day/{day}/input"))
        .header("Cookie", env::var("AOC_COOKIE")?)
        .send()
        .await?;
    let content = res.text().await?;
    let mut file = fs::File::create_new(format!("inputs/d{day}-q1"))
        .await
        .attach("Fail to create file")?;
    file.write_all(content.as_bytes()).await?;
    Ok(())
}
