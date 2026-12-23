use std::io;
use std::net::{SocketAddr, UdpSocket};

use crate::dns::header::DnsHeader;
use crate::hex::to_hex;

const MAX_PACKET_SIZE: usize = 512;

pub fn receive_packet(socket: &UdpSocket) -> io::Result<(Vec<u8>, SocketAddr)> {
    let mut buffer = [0u8; MAX_PACKET_SIZE];
    let (received_length, sender) = socket.recv_from(&mut buffer)?;
    Ok((buffer[..received_length].to_vec(), sender))
}

pub fn log_incoming_packets(socket: &UdpSocket) -> ! {
    loop {
        match receive_packet(socket) {
            Ok((packet, sender)) => log_packet(&packet, sender),
            Err(error) => eprintln!("failed to receive packet: {error}"),
        }
    }
}

fn log_packet(packet: &[u8], sender: SocketAddr) {
    println!("{}", describe_packet(packet, sender));
    match DnsHeader::parse(packet) {
        Ok(header) => println!("{}", describe_header(&header)),
        Err(error) => eprintln!("failed to parse header: {error}"),
    }
}

fn describe_header(header: &DnsHeader) -> String {
    format!(
        "id={:#06x} flags={:#06x} questions={}",
        header.id, header.flags, header.question_count
    )
}

fn describe_packet(packet: &[u8], sender: SocketAddr) -> String {
    format!(
        "received {} bytes from {sender}: {}",
        packet.len(),
        to_hex(packet)
    )
}
