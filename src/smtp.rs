use std::net::SocketAddr;

use regex::Regex;
use tokio::io::AsyncBufReadExt;
use tokio::io::AsyncWriteExt;
use tokio::io::BufReader;
use tokio::net::tcp::OwnedReadHalf;
use tokio::net::tcp::OwnedWriteHalf;

pub struct SessionContext {
    pub line: String,
    reader: BufReader<OwnedReadHalf>,
    writer: OwnedWriteHalf,
    address: SocketAddr,
}

impl SessionContext {
    // Add `pub` to expose the constructor outside the current module
    pub fn new(addr: SocketAddr, reader: OwnedReadHalf, writer: OwnedWriteHalf) -> Self {
        Self {
            line: String::new(),
            reader: BufReader::new(reader),
            writer: writer,
            address: addr,
        }
    }
}

pub async fn read_line(context: &mut SessionContext) -> bool {
    context.line.clear();
    match context.reader.read_line(&mut context.line).await {
        Ok(0) => {
            println!("Connection ended");
            return false
        }
        Ok(_) => {
            return true
        },
        Err(e) => {
            eprintln!("Read error from {}, {}", context.address, e);
            return false
        }
    };
}

pub async fn handle_command(context: &mut SessionContext, transaction: MailTransaction) -> MailTransaction {
    if context.line.starts_with("EHLO") {
        ehlo(context);
    } else if context.line.starts_with("HELO") {
        helo(context);
    } else if context.line.starts_with("MAIL") {
        return mail(context, transaction);
    } else if context.line.starts_with("RCPT") {
        return rcpt(context, transaction);
    } else if context.line.starts_with("DATA") {
        return data(context, transaction).await;
    } else if context.line.starts_with("QUIT") {
        quit(context);
    } else if context.line.starts_with("RSET") {
        return rset(context).await;
    } else {
        // unknown command
        let response = b"502 5.5.2 Command not recognized.\r\n";
        match context.writer.write_all(response).await {
            Ok(_) => (),
            Err(e) => {
                eprintln!("Error responding to DATA, {}", e);
            }
        };
    }
    // default just return the existing transaction
    return transaction;
}

pub struct MailTransaction {
    sender: String,
    recipient: String,
    data: String,
}

impl MailTransaction {
    // Add `pub` to expose the constructor outside the current module
    pub fn new() -> Self {
        Self {
            sender: String::new(),
            recipient: String::new(),
            data: String::new(),
        }
    }
}

pub fn greeting(context: &mut SessionContext) {
    match context
        .writer
        .try_write(b"220 mail.shicheng.lu ESMTP ready\r\n")
    {
        Ok(_) => (),
        Err(e) => {
            eprintln!("Write error for {}, {}", context.address, e);
        }
    };
}

pub fn ehlo(context: &mut SessionContext) {
    // extended helo
    // "EHLO" SP ( Domain / address-literal ) CRLF
    // reply 250 OK
    let response = b"\
        250-mail.shicheng.lu\r\n\
        250 STARTTLS\r\n\
    ";
    let response = b"250 shicheng.lu\r\n";

    match context.writer.try_write(response) {
        Ok(_) => (),
        Err(e) => {
            eprintln!("Error responding to EHLO, {}", e);
        }
    };
}

pub fn helo(context: &mut SessionContext) {
    // helo
    // "HELO" SP Domain CLRF
    // reply 250 OK
    let response = b"250 shicheng.lu\r\n";

    match context.writer.try_write(response) {
        Ok(_) => (),
        Err(e) => {
            eprintln!("Error responding to HELO, {}", e);
        }
    };
}

pub fn mail(context: &mut SessionContext, transaction: MailTransaction) -> MailTransaction {
    // mail
    // "MAIL FROM:" Reverse-path [SP mail-parameters] CRLF

    let response = b"250 OK\r\n";
    match context.writer.try_write(response) {
        Ok(_) => (),
        Err(e) => {
            eprintln!("Error responding to MAIL, {}", e);
        }
    };

    return MailTransaction {
        sender: String::new(),
        ..transaction
    };
}

static VALID_MAILS: &[&str] = &[
    "postmaster@shicheng.lu",
    "test@shicheng.lu",
];
fn email_valid(recipient: String) -> bool {
    return VALID_MAILS.iter().any(|&address| address == recipient);
}

pub fn rcpt(context: &mut SessionContext, transaction: MailTransaction) -> MailTransaction {
    // recipient
    // "RCPT TO:" ( "<Postmaster@" Domain ">" / "<Postmaster>" / Forward-path ) [SP Rcpt-parameters] CRLF
    let re = Regex::new(r"(?i)^RCPT TO:\s*<([^>]*)>(?:\s+(.+))?\s*$").unwrap();
    let response: &[u8];
    if let Some(captures) = re.captures(&context.line) {
        println!("Hostname: {}", &captures[1]);
        let recipient = captures[1].to_string();
        if !captures[1].ends_with("shicheng.lu") {
            response = b"550 5.7.1 Relay not permitted\r\n";
        } else if !email_valid(recipient.clone()) {
            response = b"550 5.1.1 User unknown\r\n";
        } else {
            response = b"250 Accepted\r\n";
        }
        match context.writer.try_write(response) {
            Ok(_) => (),
            Err(e) => {
                eprintln!("Error responding to RCPT, {}", e);
            }
        };
        return MailTransaction {
            recipient,
            ..transaction
        }
    } else {
        response = b"550 Policy\r\n";
    }

    match context.writer.try_write(response) {
        Ok(_) => (),
        Err(e) => {
            eprintln!("Error responding to RCPT, {}", e);
        }
    };
    return transaction;
}

pub async fn data(context: &mut SessionContext, transaction: MailTransaction) -> MailTransaction {
    // data
    // "DATA" CRLF
    // send 354
    let response = b"354 End data with <CRLF>.<CRLF>\r\n";
    match context.writer.try_write(response) {
        Ok(_) => (),
        Err(e) => {
            eprintln!("Error responding to DATA, {}", e);
        }
    };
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

    let response = b"250 OK: Message accepted for delivery\r\n";
    match context.writer.write_all(response).await {
        Ok(_) => (),
        Err(e) => {
            eprintln!("Error responding to DATA, {}", e);
        }
    };

    Some(MailTransaction {
        data,
        ..transaction
    });

    // clears the transaction after a reset
    return MailTransaction::new();
}

pub async fn rset(context: &mut SessionContext) -> MailTransaction {
    // reset
    // "RSET" CRLF
    
    let response = b"250 OK: Reset transaction\r\n";
    match context.writer.write_all(response).await {
        Ok(_) => (),
        Err(e) => {
            eprintln!("Error responding to DATA, {}", e);
        }
    };
    // resets the transaction, discarding all pending data
    return MailTransaction::new();
}

pub fn vrfy(context: &mut SessionContext) { // verify
                                            // "VRFY" SP String CRLF
}

pub fn expn() { // expand
                // "EXPN" SP String CRLF
}

pub fn help() {
    // "HELP" [ SP String ] CRLF
}

pub fn noop() {
    // "NOOP" [ SP String ] CRLF
    // send a "250 OK"
}

pub fn quit(context: &mut SessionContext) {
    // "QUIT" CRLF
    // send a "221 OK"
    let response = b"221 OK\r\n";
    match context.writer.try_write(response) {
        Ok(_) => (),
        Err(e) => {
            eprintln!("Error responding to DATA, {}", e);
        }
    };
}

pub fn starttls(context: &mut SessionContext) {
    // "STARTTLS" CRLF
    // send a "221 OK"
    let response = b"\
        220 Ready to start TLS\r\n\
    ";
    match context.writer.try_write(response) {
        Ok(_) => (),
        Err(e) => {
            eprintln!("Error responding to DATA, {}", e);
        }
    };
}
