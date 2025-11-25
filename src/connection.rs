use std::io::{self, BufRead, BufReader, Write};
use std::net::TcpStream;

pub fn handle_stream(mut stream: TcpStream) -> io::Result<()> {
    let mut reader = BufReader::new(&mut stream);
    let mut line = String::new();

    let bytes_read = reader.read_line(&mut line)?;
    if bytes_read == 0 {
        println!("Error: No data received or connection was closed");
        return Ok(());
    }

    let trimmed_line = line.trim_end();
    println!("Message Received {}", trimmed_line);
    drop(reader);

    let response = build_response(trimmed_line);
    stream.write_all(response.as_bytes())?;
    stream.flush()?;
    Ok(())
}

fn build_response(message: &str) -> String {
    let body = format!(
        "Hello from my personal rust server!\nYou sent: {}\n",
        message
    );
    let mut response = String::new();
    response.push_str("HTTP/1.1 200 OK\r\n");
    response.push_str("Content-Type: text/plain; charset=utf-8\r\n");
    response.push_str(&format!("Content-Length: {}\r\n", body.len()));
    response.push_str("Connection: close\r\n");
    response.push_str("\r\n");
    response.push_str(&body);
    response
}
