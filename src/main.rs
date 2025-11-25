use crate::server::Server;

mod connection;
mod server;

fn main() {
    let server = Server::new(8080);
    server.run();
}
