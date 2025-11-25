use crate::connection;
use std::io::{self};
use std::net::TcpListener;

pub struct Server {
    port: u16,
}

impl Server {
    pub fn new(port: u16) -> Self {
        assert!(port > 0, "port number must be greater than 0!");
        return Self { port };
    }
    pub fn run(&self) -> io::Result<()> {
        let addr = format!("0.0.0.0:{}", self.port);
        println!("here is the Address and port: {}", addr);
        let listener = TcpListener::bind(&addr)?;

        println!("Server listening on {}", self.port);
        for stream in listener.incoming() {
            if let Ok(stream) = stream {
                if let Err(e) = connection::handle_stream(stream) {
                    eprintln!("Error handling stream {}", e);
                }
            } else {
                eprintln!("failed to accept connection");
            }
        }

        return Ok(());
    }
}
