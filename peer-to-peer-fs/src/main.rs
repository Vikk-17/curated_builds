// mod bencode;
// mod metainfo;
// mod models;
// mod network;

// use clap::Parser;
// use metainfo::torrent_file::FileGenerator as FG;
// use models::models::Args;
// use tokio;
// use network::listener::Listener;

use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // let args = Args::parse();
    // let fg = FG::new(&args.filepath)?;
    // let info = fg.construct_info()?;
    // FG::generate_torrent_file(info)?;
    // println!("Torrent file generated successfully: test.torrent");
    // Ok(())

    // Listener::start_listener().await?;
    // Ok(())

    let listener = TcpListener::bind("127.0.0.1:6999").await?;

    println!("Server connected on localhost:6999");
    loop {
        let (mut socket, _) = listener.accept().await?;
        println!("Inside the loop.\nSocket: {:?}", socket);

        tokio::spawn(async move {
            // set the buffer 1024 bytes
            let mut buf = [0; 1024];
            // read each bytes
            let n = match socket.read(&mut buf).await {
                Ok(0) => return,
                Ok(n) => n,
                Err(e) => {
                    eprintln!("Failed to read from the socket: err: {:?}", e);
                    return;
                }
            };
            // and write the same for testing
            if let Err(e) = socket.write_all(&mut buf[0..n]).await {
                eprintln!("Failed to read from the socket: err: {:?}", e);
                return;
            }
        });
    }
}
