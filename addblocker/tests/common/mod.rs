use std::io::{self, BufRead, BufReader};
use std::net::{SocketAddr, UdpSocket};
use std::process::{Child, ChildStdout, Command, Stdio};
use std::thread;
use std::time::Duration;

const SERVER_BINARY: &str = env!("CARGO_BIN_EXE_addblocker");
const ANY_FREE_LOCAL_PORT: &str = "127.0.0.1:0";
const LISTENING_PREFIX: &str = "listening on ";
const RESPONSE_TIMEOUT: Duration = Duration::from_secs(2);
const MAX_PACKET_SIZE: usize = 512;

pub struct TestServer {
    process: Child,
    address: SocketAddr,
}

impl TestServer {
    pub fn start() -> TestServer {
        let mut process = spawn_server_process();
        let stdout = process
            .stdout
            .take()
            .expect("server stdout should be piped");
        let mut output = BufReader::new(stdout);

        match read_listening_address(&mut output) {
            Ok(address) => {
                discard_remaining_output(output);
                TestServer { process, address }
            }
            Err(reason) => {
                stop_process(&mut process);
                panic!("server did not start: {reason}");
            }
        }
    }

    pub fn send(&self, packet: &[u8]) -> io::Result<Vec<u8>> {
        let client = UdpSocket::bind(ANY_FREE_LOCAL_PORT)?;
        client.set_read_timeout(Some(RESPONSE_TIMEOUT))?;
        client.send_to(packet, self.address)?;

        let mut buffer = [0u8; MAX_PACKET_SIZE];
        let received_length = client.recv(&mut buffer)?;
        Ok(buffer[..received_length].to_vec())
    }
}

impl Drop for TestServer {
    fn drop(&mut self) {
        stop_process(&mut self.process);
    }
}

fn spawn_server_process() -> Child {
    Command::new(SERVER_BINARY)
        .arg(ANY_FREE_LOCAL_PORT)
        .stdout(Stdio::piped())
        .spawn()
        .expect("failed to spawn server binary")
}

fn read_listening_address(output: &mut BufReader<ChildStdout>) -> Result<SocketAddr, String> {
    let mut first_line = String::new();
    let bytes_read = output
        .read_line(&mut first_line)
        .map_err(|error| format!("failed to read server output: {error}"))?;
    if bytes_read == 0 {
        return Err("server exited before reporting its address".to_string());
    }

    first_line
        .trim_end()
        .strip_prefix(LISTENING_PREFIX)
        .ok_or_else(|| format!("unexpected first line: {first_line:?}"))?
        .parse()
        .map_err(|error| format!("invalid listening address in {first_line:?}: {error}"))
}

fn discard_remaining_output(mut output: BufReader<ChildStdout>) {
    thread::spawn(move || io::copy(&mut output, &mut io::sink()));
}

fn stop_process(process: &mut Child) {
    let _ = process.kill();
    let _ = process.wait();
}
