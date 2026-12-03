mod mail_server;
mod smtp;
mod interface;

use tokio::net::TcpListener;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let listener25 = TcpListener::bind("0.0.0.0:25").await?;
    println!("Listening on port 25");
    
    let listener443 = TcpListener::bind("0.0.0.0:443").await?;
    println!("Listening on port 443");

    let res1 = tokio::join!(
        mail_server::smtp_server(listener25),
        interface::interface_server(listener443)
    );

    Ok(())
}
