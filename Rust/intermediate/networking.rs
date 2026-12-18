// networking.rs
// Networking: TcpListener, TcpStream, UdpSocket (std::net).

use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream, UdpSocket};
use std::thread;
use std::time::Duration;

fn main() {
    // TCP server in a thread.
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap();
    thread::spawn(move || {
        for stream in listener.incoming().take(1) {
            let mut s = stream.unwrap();
            let mut buf = [0u8; 64];
            let n = s.read(&mut buf).unwrap();
            s.write_all(&buf[..n]).unwrap();
        }
    });

    thread::sleep(Duration::from_millis(50));
    // TCP client.
    let mut client = TcpStream::connect(addr).unwrap();
    client.write_all(b"ping").unwrap();
    let mut buf = [0u8; 64];
    let n = client.read(&mut buf).unwrap();
    println!("tcp reply: {}", String::from_utf8_lossy(&buf[..n]));

    // UDP.
    let sock = UdpSocket::bind("127.0.0.1:0").unwrap();
    let sock_addr = sock.local_addr().unwrap();
    sock.send_to(b"hello", sock_addr).unwrap();
    let mut buf = [0u8; 64];
    let (n, _from) = sock.recv_from(&mut buf).unwrap();
    println!("udp: {}", String::from_utf8_lossy(&buf[..n]));
}
