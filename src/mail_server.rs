use crate::smtp;

use std::net::SocketAddr;
use tokio::net::TcpStream;
use tokio::net::TcpListener;
use tokio_rustls::rustls::pki_types::pem::PemObject;
use tokio_rustls::rustls::pki_types::CertificateDer;
use tokio_rustls::rustls::pki_types::PrivateKeyDer;
use tokio_rustls::TlsAcceptor;

pub async fn smtp_session(socket: TcpStream, addr: SocketAddr) {
    let mut context = smtp::SessionContext::new(addr, socket);

    smtp::greeting(&mut context).await;

    let mut transaction: smtp::MailTransaction = smtp::MailTransaction::new();
    // stop when the client sends QUIT or the connection ends
    while !context.quit && smtp::read_line(&mut context).await {
        print!("Received line: {}", context.line);
        transaction = smtp::handle_command(&mut context, transaction).await;
    }
}

pub async fn smtp_server(listener: TcpListener) {
    loop {
        // wait for new client
        match listener.accept().await {
            Ok((socket, addr)) => {
                tokio::spawn(smtp_session(socket, addr));
            },
            Err(e) => {
                eprintln!("{}", e);
            }
        };
    }
}
