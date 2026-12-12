#![allow(dead_code)]
mod models;

use models::UrlResult;
use reqwest;
use std::time::Instant;

// async fn build_respose(urls: Vec<&str>) {
//     for url in urls {
//         let start = Instant::now(); // fetch the latest time
//         let status = reqwest::get(url)
//             .await?
//             .status();
//
//         let elapsed_ms = start.elapsed();
//
//         // build the struct
//         let response = UrlResult {
//             url: url.to_string(),
//             status: Some(status.as_u16()),
//             elapsed_ms: elapsed_ms.as_millis(),
//         };
//     }
// }

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let urls = vec![
        "https://google.com",
        "https://github.com",
        "https://rust-lang.org",
        "https://stackoverflow.com",
    ];

    // send get request to each
    // let start_time = Instant::now();
    // for url in urls {
    //     let start = Instant::now(); // fetch the latest time
    //     let status = reqwest::get(url)
    //         .await?
    //         .status();
    //     let elapsed_ms = start.elapsed();
    //
    //     // build the struct
    //     let response = UrlResult {
    //         url: url.to_string(),
    //         status: Some(status.as_u16()),
    //         elapsed_ms: elapsed_ms.as_millis(),
    //     };
    //
    //     println!("Response: {:?}", response);
    // }
    // let end_time = start_time.elapsed().as_millis();
    // println!("Total time: {:?}", end_time);

    // tokio task using `tokio::spawn -> JoinHandle`
    println!("[+] Tokio");
    let start_time_tokio = Instant::now();
    let _ = tokio::spawn(async {
        for url in urls {
            let start = Instant::now(); // fetch the latest time
            let status = reqwest::get(url).await.unwrap().status();
            let elapsed_ms = start.elapsed();

            // build the struct
            let response = UrlResult {
                url: url.to_string(),
                status: Some(status.as_u16()),
                elapsed_ms: elapsed_ms.as_millis(),
            };

            println!("Response: {:?}", response);
        }
    })
    .await;
    let end_time_tokio = start_time_tokio.elapsed().as_millis();
    println!("Total time: {:?}", end_time_tokio);

    Ok(())
}
