use std::net::SocketAddr;

use regex::Regex;
use tokio::io::AsyncBufReadExt;
use tokio::io::AsyncWriteExt;
use tokio::io::BufReader;
use tokio::net::TcpStream;
use tokio_rustls::server::TlsStream;
use tokio_rustls::TlsAcceptor;
use uuid::Uuid;

use crate::maildir;

enum Connection {
    Plain(BufReader<TcpStream>),
    Tls(BufReader<TlsStream<TcpStream>>),
    Closed,
}

pub struct SessionContext {
    pub line: String,
    // set by QUIT; the session loop closes the connection when this is true
    pub quit: bool,
    address: SocketAddr,
    connection: Connection,
    tls_acceptor: TlsAcceptor,
}

impl SessionContext {
    // Add `pub` to expose the constructor outside the current module
    pub fn new(addr: SocketAddr, socket: TcpStream, tls_acceptor: TlsAcceptor) -> Self {
        Self {
            line: String::new(),
            quit: false,
            connection: Connection::Plain(BufReader::new(socket)),
            address: addr,
            tls_acceptor,
        }
    }

    fn is_tls(&self) -> bool {
        matches!(self.connection, Connection::Tls(_))
    }
}

pub async fn read_line(context: &mut SessionContext) -> bool {
    context.line.clear();

    let result = match &mut context.connection {
        Connection::Plain(reader) => reader.read_line(&mut context.line).await,
        Connection::Tls(reader) => reader.read_line(&mut context.line).await,
        Connection::Closed => Ok(0),
    };
    match result {
        Ok(0) => {
            println!("Connection ended");
            return false;
        }
        Ok(_) => return true,
        Err(e) => {
            eprintln!("Read error from {}, {}", context.address, e);
            return false;
        }
    };
}

pub async fn write_line(context: &mut SessionContext, str: &str) -> bool {
    let data = [str, "\r\n"].concat();
    let result = match &mut context.connection {
        Connection::Plain(stream) => stream.write_all(data.as_bytes()).await,
        Connection::Tls(stream) => match stream.write_all(data.as_bytes()).await {
            Ok(()) => stream.flush().await,
            Err(e) => Err(e),
        },
        Connection::Closed => Err(std::io::ErrorKind::NotConnected.into()),
    };
    match result {
        Ok(_) => {
            println!("Sent: {}", str);
            return true;
        }
        Err(e) => {
            eprintln!("Error writing to {}, {}", context.address, e);
            return false;
        }
    };
}

pub async fn handle_command(
    context: &mut SessionContext,
    transaction: MailTransaction,
) -> MailTransaction {
    if context.line.starts_with("EHLO") {
        return ehlo(context).await;
    } else if context.line.starts_with("HELO") {
        return helo(context).await;
    } else if context.line.starts_with("MAIL") {
        return mail(context, transaction).await;
    } else if context.line.starts_with("RCPT") {
        return rcpt(context, transaction).await;
    } else if context.line.starts_with("DATA") {
        return data(context, transaction).await;
    } else if context.line.starts_with("QUIT") {
        quit(context).await;
    } else if context.line.starts_with("RSET") {
        return rset(context).await;
    } else if context.line.starts_with("NOOP") {
        noop(context).await;
    } else if context.line.starts_with("VRFY") {
        vrfy(context).await;
    } else if context.line.starts_with("STARTTLS") {
        return starttls(context).await;
    } else {
        // unknown command
        write_line(context, "502 5.5.2 Command not recognized.").await;
    }
    // default just return the existing transaction
    return transaction;
}

pub struct MailTransaction {
    pub id: Uuid,
    pub sender: String,
    pub recipient: String,
    pub data: String,
}

impl MailTransaction {
    // Add `pub` to expose the constructor outside the current module
    pub fn new() -> Self {
        Self {
            id: Uuid::now_v7(),
            sender: String::new(),
            recipient: String::new(),
            data: String::new(),
        }
    }
}

pub async fn greeting(context: &mut SessionContext) {
    write_line(context, "220 mail.shicheng.lu ESMTP ready").await;
}

pub async fn ehlo(context: &mut SessionContext) -> MailTransaction {
    // extended helo
    // "EHLO" SP ( Domain / address-literal ) CRLF
    // reply 250 OK
    // RFC 3207: only offer STARTTLS while the connection is still plain
    if context.is_tls() {
        write_line(context, "250 mail.shicheng.lu").await;
    } else {
        write_line(context, "250-mail.shicheng.lu").await;
        write_line(context, "250 STARTTLS").await;
    }

    return MailTransaction::new();
}

pub async fn helo(context: &mut SessionContext) -> MailTransaction {
    // helo
    // "HELO" SP Domain CLRF
    // reply 250 OK
    write_line(context, "250 mail.shicheng.lu").await;

    return MailTransaction::new();
}

pub async fn mail(
    context: &mut SessionContext,
    mut transaction: MailTransaction,
) -> MailTransaction {
    // mail
    // "MAIL FROM:" Reverse-path [SP mail-parameters] CRLF

    let re = Regex::new(r"(?i)^MAIL FROM:\s*<([^>]*)>\s*$").unwrap();
    let response: &str;
    if let Some(captures) = re.captures(&context.line) {
        let sender = captures[1].to_string();
        response = "250 OK";
        transaction = MailTransaction {
            sender,
            ..transaction
        }
    } else {
        response = "501 5.1.7 Bad sender address syntax";
    }
    write_line(context, response).await;

    return transaction;
}

static VALID_MAILS: &[&str] = &["postmaster", "test", "contact", "mail", "email"];
fn email_valid(recipient: String) -> bool {
    if let Some(recipient) = recipient.strip_suffix("@shicheng.lu") {
        return VALID_MAILS.iter().any(|&address| address == recipient);
    } else {
        return VALID_MAILS.iter().any(|&address| address == recipient);
    }
}

pub async fn rcpt(
    context: &mut SessionContext,
    mut transaction: MailTransaction,
) -> MailTransaction {
    // recipient
    // "RCPT TO:" ( "<Postmaster@" Domain ">" / "<Postmaster>" / Forward-path ) [SP Rcpt-parameters] CRLF
    let re = Regex::new(r"(?i)^RCPT TO:\s*<([^>]*)>(?:\s+(.+))?\s*$").unwrap();
    let response: &str;
    if let Some(captures) = re.captures(&context.line) {
        let recipient = captures[1].to_string();
        if !captures[1].ends_with("@shicheng.lu") {
            response = "550 5.7.1 Relay not permitted";
        } else if !email_valid(recipient.clone()) {
            response = "550 5.1.1 User unknown";
        } else {
            response = "250 Accepted";
            transaction = MailTransaction {
                recipient: recipient.trim_end_matches("@shicheng.lu").to_string(),
                ..transaction
            }
        }
    } else {
        response = "550 Policy";
    }
    write_line(context, response).await;

    return transaction;
}

pub async fn data(context: &mut SessionContext, transaction: MailTransaction) -> MailTransaction {
    // data
    // "DATA" CRLF
    // send 354
    write_line(context, "354 End data with <CRLF>.<CRLF>").await;

    let mut data: String = String::new();
    loop {
        if !read_line(context).await {
            break;
        }
        print!("Received data: {}", context.line);

        if context.line == ".\r\n" {
            println!("Ending");
            break;
        }
        if let Some(line) = context.line.strip_prefix(".") {
            data.push_str(line);
        } else {
            data.push_str(&context.line);
        }
    }

    // this is the mail data, we need to save it somewhere
    let result = match maildir::write_mail(MailTransaction {
        data,
        ..transaction
    })
    .await
    {
        Ok(_) => "250 2.0.0 OK: Message accepted for delivery",
        Err(e) => {
            eprintln!("Error mail to file, {}", e);
            "451 4.3.0 Local error in processing"
        }
    };
    write_line(context, result).await;

    // clears the transaction after a reset
    return MailTransaction::new();
}

pub async fn rset(context: &mut SessionContext) -> MailTransaction {
    // reset
    // "RSET" CRLF
    write_line(context, "250 OK: Reset transaction").await;
    // resets the transaction, discarding all pending data
    return MailTransaction::new();
}

pub async fn vrfy(context: &mut SessionContext) {
    // verify
    // "VRFY" SP String CRLF
    let re = Regex::new(r"(?i)^VRFY\s+(\S+)\s*$").unwrap();
    let response: String;
    if let Some(captures) = re.captures(&context.line) {
        let recipient = captures[1].to_string();
        // accept "test", "test@shicheng.lu" and "<test@shicheng.lu>"
        let recipient = recipient.trim_start_matches('<').trim_end_matches('>');
        let recipient = recipient.trim_end_matches("@shicheng.lu");

        if !email_valid(recipient.to_string()) {
            response = "550 5.1.1 User unknown".to_string();
        } else {
            response = format!("250 <{}@shicheng.lu>\r\n", recipient);
        }
    } else {
        response = "501 5.1.7 Bad verify syntax".to_string();
    }
    write_line(context, &response).await;
}

pub fn expn() { // expand
                // "EXPN" SP String CRLF
}

pub fn help() {
    // "HELP" [ SP String ] CRLF
}

pub async fn noop(context: &mut SessionContext) {
    // "NOOP" [ SP String ] CRLF
    // send a "250 OK"
    write_line(context, "250 OK").await;
}

pub async fn quit(context: &mut SessionContext) {
    // "QUIT" CRLF
    // send a "221 OK"
    write_line(context, "221 OK").await;
    // RFC 5321 4.1.1.10: after replying 221 the server closes the channel
    context.quit = true;
}

pub async fn starttls(context: &mut SessionContext) -> MailTransaction {
    // "STARTTLS" CRLF
    if context.is_tls() {
        write_line(context, "503 5.5.1 TLS already active").await;
        return MailTransaction::new();
    }
    // the client must wait for our 220 before starting the handshake. Anything it sent
    // after STARTTLS is already in the read buffer as plain text, and could be a command
    // injected by an attacker, so refuse instead of carrying it into the TLS session.
    if let Connection::Plain(reader) = &context.connection {
        if !reader.buffer().is_empty() {
            write_line(context, "501 5.5.4 No data allowed after STARTTLS").await;
            context.quit = true;
            return MailTransaction::new();
        }
    }

    write_line(context, "220 Ready to start TLS").await;

    // take the plain stream out of the context (leaving Closed behind) so it can be
    // moved into the handshake; the TLS stream that comes back takes its place
    let Connection::Plain(reader) = std::mem::replace(&mut context.connection, Connection::Closed)
    else {
        context.quit = true;
        return MailTransaction::new();
    };
    // the buffer is empty (checked above), so nothing is lost by dropping the BufReader
    match context.tls_acceptor.accept(reader.into_inner()).await {
        Ok(tls) => context.connection = Connection::Tls(BufReader::new(tls)),
        Err(e) => {
            // the connection is unusable after a failed handshake: leave it Closed
            eprintln!("TLS handshake with {} failed: {}", context.address, e);
            context.quit = true;
        }
    }

    // RFC 3207: forget everything from before TLS; the client starts again with EHLO
    return MailTransaction::new();
}
