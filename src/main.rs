mod mail_server;
mod smtp;

use mail_server::smtp_session;
use tokio::net::TcpListener;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let listener = TcpListener::bind("0.0.0.0:25").await?;
    println!("Listening on port 25");

    loop {
        // wait for new client
        let (socket, addr) = listener.accept().await?;

        tokio::spawn(smtp_session(socket, addr));
    }
}
