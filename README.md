
Sænd craþ, with my mail server!

now that I have a self hosted mail server, you can send me whatever crap you'd like!



## Issues

Known problems with the SMTP implementation, roughly in the order they should be fixed.

### Bugs

1. **`DATA` accepts anything.** It replies `354` even with no `MAIL FROM` and no accepted recipient. It should reply `503 5.5.1 Bad sequence of commands` unless the transaction has a sender and at least one recipient.
2. **Accepted mail is lost** (`data()`). `Some(MailTransaction { data, ..transaction });` builds the transaction and immediately discards it. Save the message (e.g. to `mail/<timestamp>.eml`) before returning.
3. **"Accepted" is sent after a disconnect** (`data()`). If the client drops mid-message, the loop breaks and still falls through to `250 OK: Message accepted`. Return without replying, and without saving a partial message.
4. **Non-UTF-8 mail kills the session.** `read_line` into a `String` returns an error on invalid UTF-8, which is treated as a disconnect. Any 8-bit email (Latin-1, raw binary) drops the connection. Read raw bytes with `read_until(b'\n', &mut Vec<u8>)` and store the message as `Vec<u8>`.
5. **A new `MAIL FROM` doesn't reset the transaction.** It should clear any previous recipients (and data) before starting a new one.
6. **Only one recipient is kept.** A second `RCPT TO` overwrites the first. `recipient` should be a `Vec<String>`.
7. **Domain matching is case-sensitive.** `Test@SHICHENG.LU` gets `Relay not permitted`, but domains are case-insensitive. Lowercase the address before checking. `ends_with("shicheng.lu")` also matches `x@notshicheng.lu`; compare the domain exactly.

### Robustness (the server is on public port 25)

8. **Unlimited memory per connection.** Neither line length nor message size is capped, so one client can stream data until the server runs out of RAM. Cap lines (RFC limit is 1000 bytes) and messages (e.g. 25 MB, advertised as `250-SIZE 26214400` in the EHLO reply); reply `552` when a message is too big.
9. **No timeouts.** Idle connections are held forever. Wrap reads in `tokio::time::timeout` (RFC 5321 suggests ~5 minutes) and close the connection on expiry.
10. **`try_write` is still used for the `354` reply** in `data()`. It can fail with `WouldBlock` or write only part of the reply. Use `write_all(...).await`.

### Protocol gaps

11. **`VRFY` with no argument.** The regex `^VRFY\s*([^\s]*)\s*$` matches a bare `VRFY` with an empty capture, which replies `550 User unknown` instead of `501` (it also accepts `VRFYtest`). Use `\s+` and `+` to require a space and an argument. Many servers just reply `252 2.5.2 Cannot VRFY user` to avoid revealing which addresses exist.
12. **Commands are matched case-sensitively and by prefix.** `ehlo` is rejected, and `DATAX` is treated as `DATA`. Uppercase the command word and compare it exactly.
13. **EHLO and HELO don't reset the transaction**, as RFC 5321 requires. Both should return a fresh `MailTransaction`, like `RSET` does.
14. **STARTTLS isn't implemented.** Advertise `250-STARTTLS` in the EHLO reply, and after `220 Ready to start TLS` upgrade the socket with `tokio-rustls`. The split `OwnedReadHalf`/`OwnedWriteHalf` design makes this awkward because the whole `TcpStream` is needed to wrap it; keeping the socket unsplit (or using a generic stream type) makes the upgrade easier.

### Cleanup

- Add a `Received:` header to each stored message (required by RFC 5321, useful for debugging).
- Compile the `RCPT` regex once (`std::sync::LazyLock`) instead of on every command.
- Several error logs say "Error responding to DATA" in functions that aren't `DATA`.
- `println!("Received line: {}", ...)` prints a blank line after each command because the line already ends with `\r\n`; use `print!` or `.trim_end()`.
- The dead first `response` in `ehlo()` (the STARTTLS version) is shadowed by the second one.
