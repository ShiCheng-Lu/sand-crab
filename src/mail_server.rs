use crate::smtp;

use std::net::SocketAddr;
use tokio::net::TcpStream;

pub async fn smtp_session(socket: TcpStream, addr: SocketAddr) {
    let (reader, writer) = socket.into_split();

    let mut context = smtp::SessionContext::new(addr, reader, writer);

    smtp::greeting(&mut context).await;

    let mut transaction: smtp::MailTransaction = smtp::MailTransaction::new();
    // stop when the client sends QUIT or the connection ends
    while !context.quit && smtp::read_line(&mut context).await {
        println!("Received line: {}", context.line);
        transaction = smtp::handle_command(&mut context, transaction).await;
    }
}
