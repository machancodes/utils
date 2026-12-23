use std::env;
use std::io;
use std::net::UdpSocket;

use addblocker::server;

const DEFAULT_LISTEN_ADDRESS: &str = "127.0.0.1:5300";

fn main() -> io::Result<()> {
    let socket = UdpSocket::bind(listen_address(env::args()))?;
    println!("listening on {}", socket.local_addr()?);
    server::log_incoming_packets(&socket)
}

fn listen_address(mut arguments: impl Iterator<Item = String>) -> String {
    arguments
        .nth(1)
        .unwrap_or_else(|| DEFAULT_LISTEN_ADDRESS.to_string())
}

