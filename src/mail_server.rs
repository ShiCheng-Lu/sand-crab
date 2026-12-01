use crate::smtp;

use std::net::SocketAddr;
use tokio::io::AsyncBufReadExt;
use tokio::io::AsyncWriteExt;
use tokio::io::BufReader;
use tokio::net::TcpStream;

pub async fn smtp_session(socket: TcpStream, addr: SocketAddr) {
    let (reader, writer) = socket.into_split();

    let mut context = smtp::SessionContext::new(addr, reader, writer);

    smtp::greeting(&mut context);

    let mut transaction: Option<smtp::MailTransaction> = None;
    loop {
        if !smtp::read_line(&mut context).await {
            break;
        };
        print!("Received line: {}", context.line);
        transaction = smtp::handle_command(&mut context, transaction).await;
    }
}
