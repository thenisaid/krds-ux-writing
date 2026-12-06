//! Local-only rejection sink, never forwards requests or handles production data.
use std::{
    fs::{File, OpenOptions},
    io::{Read, Write},
    net::{TcpListener, TcpStream},
    sync::{Arc, Mutex},
    thread,
    time::Duration,
};

fn reject(mut stream: TcpStream, log: &Mutex<File>) -> Result<(), Box<dyn std::error::Error>> {
    stream.set_read_timeout(Some(Duration::from_secs(2)))?;
    let mut bytes = [0; 4096];
    let n = stream.read(&mut bytes)?;
    let line = std::str::from_utf8(&bytes[..n])?
        .lines()
        .next()
        .unwrap_or_default();
    // Only the request line is logged; cookies/headers/body are never inspected.
    writeln!(
        log.lock().map_err(|_| "Proxy log poisoned")?,
        "REJECT {line}"
    )?;
    stream
        .write_all(b"HTTP/1.1 403 Forbidden\r\nContent-Length: 0\r\nConnection: close\r\n\r\n")?;
    Ok(())
}
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let path = std::env::args().nth(1).ok_or("Reject log path missing")?;
    let log = Arc::new(Mutex::new(
        OpenOptions::new().create(true).append(true).open(path)?,
    ));
    let listener = TcpListener::bind("127.0.0.1:0")?;
    println!("{}", listener.local_addr()?);
    std::io::stdout().flush()?;
    for stream in listener.incoming() {
        let stream = stream?;
        let log = log.clone();
        thread::spawn(move || {
            if let Err(e) = reject(stream, &log) {
                eprintln!("Reject sink: {e}");
            }
        });
    }
    Ok(())
}
