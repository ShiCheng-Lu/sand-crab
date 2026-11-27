use crate::smtp;

use std::net::SocketAddr;
use tokio::io::AsyncBufReadExt;
use tokio::io::AsyncWriteExt;
use tokio::io::BufReader;
use tokio::net::TcpStream;

pub async fn smtp_session(socket: TcpStream, addr: SocketAddr) {
    let (reader, mut writer) = socket.into_split();
    let mut reader = BufReader::new(reader);
    let mut line = String::new();

    match writer.try_write(b"220 mail.shicheng.lu ESMTP ready\r\n") {
        Ok(_) => (),
        Err(e) => {
            eprintln!("Write error for {}, {}", addr, e);
        }
    };

    loop {
        let bytes_read = match reader.read_line(&mut line).await {
            Ok(0) => {
                println!("Connection ended");
                break;
            }
            Ok(n) => n,
            Err(e) => {
                eprintln!("Read error from {}, {}", addr, e);
                break;
            }
        };
        print!("Received line: {}", line);
        if line.starts_with("EHLO") {
            smtp::ehlo(&mut line, &mut reader, &mut writer);
        } else if line.starts_with("MAIL") {
            smtp::mail(&mut line, &mut reader, &mut writer);
        } else if line.starts_with("RCPT") {
            smtp::rcpt(&mut line, &mut reader, &mut writer);
        } else if line.starts_with("DATA") {
            smtp::data(&mut line, &mut reader, &mut writer).await;
        } else if line.starts_with("QUIT") {
            smtp::quit(&mut line, &mut reader, &mut writer);
        } else {
            let response = b"\
                250 OK\r\n\
            ";
            match writer.write_all(response).await {
                Ok(_) => (),
                Err(e) => {
                    eprintln!("Error responding to DATA, {}", e);
                }
            };
        }

        line.clear();
    }
}
