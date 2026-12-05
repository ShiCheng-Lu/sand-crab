mod mail_server;
mod smtp;
mod interface;
mod maildir;

use std::sync::Arc;
use tokio::net::TcpListener;
use tokio_rustls::{rustls::{pki_types::{pem::PemObject, CertificateDer, PrivateKeyDer}, ServerConfig}, TlsAcceptor};

// bruh, the intellisense doesn't want to resolve macros properly, so using a separate implementation function.
async fn main_impl() -> Result<(), Box<dyn std::error::Error>> {
    let listener25 = TcpListener::bind("0.0.0.0:25").await?;
    println!("Listening on port 25");
    
    // let listener443 = TcpListener::bind("0.0.0.0:443").await?;
    // println!("Listening on port 443");

    // TLS upgrade accepter
    let cert_chain: Vec<CertificateDer> = CertificateDer::pem_file_iter("cert/fullchain.pem")?.collect::<Result<_, _>>()?;
    let key_der: PrivateKeyDer = PrivateKeyDer::from_pem_file("cert/privkey.pem")?;
    let config: ServerConfig = ServerConfig::builder().with_no_client_auth().with_single_cert(cert_chain, key_der)?;
    
    let acceptor = TlsAcceptor::from(Arc::from(config));

    tokio::join!(
        mail_server::smtp_server(listener25, acceptor)
        // interface::interface_server(listener443)
    );

    Ok(())
}


#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    return main_impl().await;
}
