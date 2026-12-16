use std::io::{BufRead, BufReader};
use std::net::UdpSocket;
use std::process::{Child, ChildStdout, Command, Stdio};
use std::sync::mpsc::{self, Receiver};
use std::thread;
use std::time::Duration;

const SERVER_ADDRESS: &str = "127.0.0.1:5300";
const OUTPUT_TIMEOUT: Duration = Duration::from_secs(5);

struct RunningServer {
    process: Child,
    output_lines: Receiver<String>,
}

impl RunningServer {
    fn start() -> Self {
        let mut process = Command::new(env!("CARGO_BIN_EXE_addblocker"))
            .stdout(Stdio::piped())
            .spawn()
            .expect("server binary should start");
        let stdout = process
            .stdout
            .take()
            .expect("server stdout should be piped");
        Self {
            process,
            output_lines: forward_lines(stdout),
        }
    }

    fn next_line(&self) -> String {
        self.output_lines.recv_timeout(OUTPUT_TIMEOUT).expect(
            "server should print a line in time; is another instance already using port 5300?",
        )
    }
}

impl Drop for RunningServer {
    fn drop(&mut self) {
        let _ = self.process.kill();
        let _ = self.process.wait();
    }
}

fn forward_lines(stdout: ChildStdout) -> Receiver<String> {
    let (sender, receiver) = mpsc::channel();
    thread::spawn(move || {
        for line in BufReader::new(stdout).lines().map_while(Result::ok) {
            if sender.send(line).is_err() {
                break;
            }
        }
    });
    receiver
}

#[test]
fn announces_address_then_logs_each_received_packet_as_hex() {
    let server = RunningServer::start();
    assert_eq!(server.next_line(), format!("listening on {SERVER_ADDRESS}"));

    let client = UdpSocket::bind("127.0.0.1:0").expect("binding a local UDP socket should succeed");
    let client_address = client
        .local_addr()
        .expect("client should have a local address");
    client
        .send_to(&[0x1a, 0x2b, 0x01], SERVER_ADDRESS)
        .expect("sending to the server should succeed");

    assert_eq!(
        server.next_line(),
        format!("received 3 bytes from {client_address}: 1a 2b 01")
    );

    let header_bytes = [
        0x1a, 0x2b, 0x01, 0x20, 0x00, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    ];
    client
        .send_to(&header_bytes, SERVER_ADDRESS)
        .expect("sending to the server should succeed");

    assert_eq!(
        server.next_line(),
        format!(
            "received 12 bytes from {client_address}: 1a 2b 01 20 00 01 00 00 00 00 00 00"
        )
    );
    assert_eq!(server.next_line(), "id=0x1a2b flags=0x0120 questions=1");
}
