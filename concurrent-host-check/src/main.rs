#![allow(dead_code)]
mod models;
use models::UrlResult;
use reqwest::{self, Client};
use std::time::Instant;
use std::time::Duration;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let urls = vec![
        "https://google.com",
        "https://github.com",
        "http://localhost.com",
        "https://rust-lang.org",
        "https://stackoverflow.com",
    ];

    let mut handles = Vec::new();
    // RequestBuilder is not a future
    let client = Client::builder()
        .timeout(Duration::from_secs(60 * 30))
        .build()?;

    let start_time_tokio = Instant::now();
    for url in urls {
        let client = client.clone();
        // delegates task through tokio::spawn
        let handle = tokio::spawn(async move {
            let start = Instant::now(); // fetch the latest time

            let response = client.get(url).send().await?;
            // let status = client.get(url).await?.status();
            let elapsed_ms = start.elapsed().as_millis();

            // build the struct
            let result = UrlResult {
                url: url.to_string(),
                status: Some(response.status().as_u16()),
                elapsed_ms,
            };

            Ok::<UrlResult, reqwest::Error>(result)
        });

        handles.push(handle);
    }

    for handle in handles {
        match handle.await? {
            Ok(result) => println!("{:?}", result),
            Err(error) => println!("Request failed: {:?}", error),
        }
    }

    let end_time_tokio = start_time_tokio.elapsed().as_millis();
    println!("Total time: {:?}", end_time_tokio);

    Ok(())
}
