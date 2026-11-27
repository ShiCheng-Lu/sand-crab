use regex::Regex;
use tokio::io::AsyncBufReadExt;
use tokio::io::AsyncWriteExt;
use tokio::io::BufReader;
use tokio::net::tcp::OwnedReadHalf;
use tokio::net::tcp::OwnedWriteHalf;

struct MailTransaction {
    line: String,
    reader: BufReader<OwnedReadHalf>,
    writer: OwnedWriteHalf,
}

pub fn ehlo(line: &mut String, reader: &mut BufReader<OwnedReadHalf>, writer: &mut OwnedWriteHalf) {
    // extended helo
    // "EHLO" SP ( Domain / address-literal ) CRLF
    // reply 250 OK
    let response = b"\
        250-mail.shicheng.lu\r\n\
        250 STARTTLS\r\n\
    ";
    let response = b"\
        250 shicheng.lu\r\n\
    ";

    match writer.try_write(response) {
        Ok(_) => (),
        Err(e) => {
            eprintln!("Error responding to EHLO, {}", e);
        }
    };
}

pub fn helo() { // helo
                // "HELO" SP Domain CLRF
                // reply 250 OK
}

pub fn mail(line: &mut String, reader: &mut BufReader<OwnedReadHalf>, writer: &mut OwnedWriteHalf) {
    // mail
    // "MAIL FROM:" Reverse-path [SP mail-parameters] CRLF

    let response = b"\
        250 OK\r\n\
    ";
    match writer.try_write(response) {
        Ok(_) => (),
        Err(e) => {
            eprintln!("Error responding to MAIL, {}", e);
        }
    };
}

pub fn rcpt(line: &mut String, reader: &mut BufReader<OwnedReadHalf>, writer: &mut OwnedWriteHalf) {
    // recipient
    // "RCPT TO:" ( "<Postmaster@" Domain ">" / "<Postmaster>" / Forward-path ) [SP Rcpt-parameters] CRLF
    let re = Regex::new(r"(?i)^RCPT TO:\s*<([^>]*)>(?:\s+(.+))?\s*$").unwrap();
    let response: &[u8];
    if let Some(captures) = re.captures(line) {
        println!("Hostname: {}", &captures[1]);
        if captures[1].ends_with("shicheng.lu") {
            response = b"250 Accepted\r\n";
        } else {
            response = b"550 5.7.1 Relay not permitted\r\n";
        }
    } else {
        response = b"550 Policy\r\n";
    }

    match writer.try_write(response) {
        Ok(_) => (),
        Err(e) => {
            eprintln!("Error responding to RCPT, {}", e);
        }
    };
}

pub async fn data(
    line: &mut String,
    reader: &mut BufReader<OwnedReadHalf>,
    writer: &mut OwnedWriteHalf,
) {
    // data
    // "DATA" CRLF
    // send 354
    let response = b"\
        354 End data with <CRLF>.<CRLF>\r\n\
    ";
    match writer.try_write(response) {
        Ok(_) => (),
        Err(e) => {
            eprintln!("Error responding to DATA, {}", e);
        }
    };
    loop {
        let mut data: String = String::new();
        let bytes_read = match reader.read_line(&mut data).await {
            Ok(0) => 0,
            Ok(n) => n,
            Err(e) => {
                eprintln!("Read error from {}", e);
                break;
            }
        };
        print!("Received data: {}", data);

        if data == ".\r\n" {
            println!("Ending");
            break;
        }
        data.clear();
    }

    let response = b"\
        250 OK: Message accepted for delivery\r\n\
    ";
    match writer.write_all(response).await {
        Ok(_) => (),
        Err(e) => {
            eprintln!("Error responding to DATA, {}", e);
        }
    };
}

pub fn rset() { // reset
                // "RSET" CRLF
}

pub fn vrfy() { // verify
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

pub fn quit(line: &mut String, reader: &mut BufReader<OwnedReadHalf>, writer: &mut OwnedWriteHalf) {
    // "QUIT" CRLF
    // send a "221 OK"
    let response = b"\
        221 OK\r\n\
    ";
    match writer.try_write(response) {
        Ok(_) => (),
        Err(e) => {
            eprintln!("Error responding to DATA, {}", e);
        }
    };
}

pub fn starttls(
    line: &mut String,
    reader: &mut BufReader<OwnedReadHalf>,
    writer: &mut OwnedWriteHalf,
) {
    // "STARTTLS" CRLF
    // send a "221 OK"
    let response = b"\
        220 Ready to start TLS\r\n\
    ";
    match writer.try_write(response) {
        Ok(_) => (),
        Err(e) => {
            eprintln!("Error responding to DATA, {}", e);
        }
    };
}
