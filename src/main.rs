use reqwest::Client;
use std::fs::File;
use std::io::Write;
use futures_util::StreamExt;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = Client::new();

    let response = client
        .get("https://httpbin.org/stream/5")
        .send()
        .await?;

    let mut file = File::create("streamed.json")?;

    let mut stream = response.bytes_stream();

    while let Some(chunk) = stream.next().await {
        let bytes = chunk?;
        file.write_all(&bytes)?;
    }

    println!("Saved streamed.json");
    Ok(())
}
