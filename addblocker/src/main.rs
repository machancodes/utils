mod dns;
mod hex;
mod server;

use std::io;
use std::net::UdpSocket;

const LISTEN_ADDRESS: &str = "127.0.0.1:5300";

fn main() -> io::Result<()> {
    let socket = UdpSocket::bind(LISTEN_ADDRESS)?;
    println!("listening on {LISTEN_ADDRESS}");
    server::log_incoming_packets(&socket)
}
