use tokio::net::TcpListener;
use tokio::io::{AsyncReadExt, AsyncWriteExt};

pub struct Listener;

impl Listener {
    pub async fn start_listener() -> Result<(), Box<dyn std::error::Error>> {
        let listener = TcpListener::bind("127.0.0.1:6999").await?;

        loop {
            let (mut socket, _) = listener.accept().await?;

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
}

// #[tokio::main]
// async fn main() -> Result<(), Box<dyn std::error::Error>> {
//     Listener::start_listener().await?;
//     Ok(())
// }
