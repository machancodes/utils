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

#[cfg(test)]
mod tests {
    use super::{describe_header, describe_packet, receive_packet};
    use crate::dns::header::DnsHeader;
    use std::net::{SocketAddr, UdpSocket};

    #[test]
    fn describes_header_with_id_flags_and_question_count() {
        let header = DnsHeader {
            id: 0x1a2b,
            flags: 0x0120,
            question_count: 1,
            answer_count: 0,
            authority_count: 0,
            additional_count: 1,
        };

        assert_eq!(
            describe_header(&header),
            "id=0x1a2b flags=0x0120 questions=1"
        );
    }

    #[test]
    fn describes_packet_with_length_sender_and_hex() {
        let sender: SocketAddr = "127.0.0.1:54321".parse().expect("address literal is valid");

        let description = describe_packet(&[0x1a, 0x2b, 0x01], sender);

        assert_eq!(
            description,
            "received 3 bytes from 127.0.0.1:54321: 1a 2b 01"
        );
    }

    fn bind_local_socket() -> UdpSocket {
        UdpSocket::bind("127.0.0.1:0").expect("binding a local UDP socket should succeed")
    }

    #[test]
    fn receives_exact_bytes_from_sender_address() {
        let server = bind_local_socket();
        let client = bind_local_socket();
        let server_address = server
            .local_addr()
            .expect("server should have a local address");
        let client_address = client
            .local_addr()
            .expect("client should have a local address");

        client
            .send_to(&[1, 2, 3], server_address)
            .expect("sending to the server should succeed");

        let (packet, sender) = receive_packet(&server).expect("server should receive the packet");

        assert_eq!(packet, vec![1, 2, 3]);
        assert_eq!(sender, client_address);
    }
}
