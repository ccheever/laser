use serde_json::json;
use std::{
    cell::Cell,
    io::{self, BufRead, BufReader, ErrorKind, Read},
    time::{Duration, Instant},
};
mod bridge {
    pub mod library {
        include!("abi/manual.rs");
    }
}
use bridge::library as k;
struct TcpStream {
    bytes: Vec<u8>,
    index: Cell<usize>,
    width: usize,
    reads: Cell<usize>,
    timeouts: Cell<usize>,
    fault: usize,
}
impl TcpStream {
    fn set_read_timeout(&self, remaining: Option<Duration>) -> io::Result<()> {
        assert!(!remaining.unwrap().is_zero());
        self.timeouts.set(self.timeouts.get() + 1);
        Ok(())
    }
}
impl Read for &TcpStream {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        self.reads.set(self.reads.get() + 1);
        if self.reads.get() == 1 {
            let err = match self.fault {
                1 => Some(ErrorKind::Interrupted),
                2 => Some(ErrorKind::TimedOut),
                3 => Some(ErrorKind::WouldBlock),
                4 => Some(ErrorKind::Other),
                _ => None,
            };
            if let Some(e) = err {
                return Err(e.into());
            }
        }
        let i = self.index.get();
        let n = buf.len().min(self.bytes.len() - i).min(self.width);
        buf[..n].copy_from_slice(&self.bytes[i..i + n]);
        self.index.set(i + n);
        Ok(n)
    }
}
mod old {
    use super::*;
    include!("orig_http.rs");
    pub fn parse(s: &TcpStream, p: u16, d: Instant) -> Result<(String, String), (u16, String)> {
        parse_request(s, p, d).map_err(|(code, m)| (code, m.to_owned()))
    }
}
include!("ad_http.rs");
fn run(
    k: bool,
    bytes: &[u8],
    port: u16,
    width: usize,
    fault: usize,
) -> (Result<(String, String), (u16, String)>, usize, usize, usize) {
    let s = TcpStream {
        bytes: bytes.to_vec(),
        width,
        index: Cell::new(0),
        reads: Cell::new(0),
        timeouts: Cell::new(0),
        fault,
    };
    let mut d = Instant::now();
    if fault != 5 {
        d += Duration::from_secs(600)
    }
    let result = if k {
        parse_request(&s, port, d)
    } else {
        old::parse(&s, port, d)
    };
    (result, s.index.get(), s.reads.get(), s.timeouts.get())
}
fn main() {
    let good=b"GET /a?b=1 HTTP/1.1\r\nHost: localhost:3123\r\nOrigin: http://127.0.0.1:3123\r\nSec-Fetch-Site: same-origin\r\n\r\n";
    if let Some(arm) = std::env::args().nth(1) {
        let start = Instant::now();
        let mut sum = 0;
        for _ in 0..20000 {
            let r = run(arm == "k", good, 3123, 32, 0);
            sum += std::hint::black_box(r).0.unwrap().1.len();
        }
        println!("{} {sum}", start.elapsed().as_nanos());
        return;
    }
    let mut count = 0;
    let mut check = |bytes: &[u8], port: u16, fault: usize| {
        for width in [1, 7, 32, 8192] {
            let want = run(false, bytes, port, width, fault);
            let got = run(true, bytes, port, width, fault);
            assert_eq!(
                got,
                want,
                "len={} port={port} width={width} fault={fault}",
                bytes.len()
            );
            if width == 7 && bytes.len() <= 512 {
                println!("{}", json!([bytes, port, width, fault, want]));
            }
            count += 1;
        }
    };
    for fault in 0..=5 {
        check(good, 3123, fault)
    }
    for row in [
        b"".as_slice(),
        b"GET ",
        b"\xff\n",
        b"GET /\r HTTP/1.1\r\n",
        b"GET\t/ HTTP/1.1\n",
        b" / HTTP/1.1\n",
        b"GET\n",
        b"GET  HTTP/1.1\n",
        b"GET /\n",
        b"GET / XYZ\n",
        b"GET / HTTP/1.1 x\n",
        b"GET / HTTP/1.1\n\n",
    ] {
        check(row, 80, 0);
    }
    for s in [
        "Host:localhost",
        "hOsT: LOCALHOST:80\t",
        "Host:\t[::1]",
        "Host:127.0.0.1",
        "Host:localhost:080",
        "Host:localhost:81",
        "Host:bad",
        "Host:",
        "Host:bad\nHost:x",
        "Host:bad\nOrigin:q\nOrigin:y",
        "Host:localhost\nSec-Fetch-Site:none\nSec-Fetch-Site:none",
        "Host:localhost\nSec-Fetch-Site:c",
        "Host:localhost\nSec-Fetch-Site: NONE",
        "Host:localhost\nOrigin:Http://LOCALhost:80",
        "Host:localhost\nOrigin: HTTP://[::1]",
        "Host:localhost\nOrigin:xxx",
        "Host:localhost\nOrigin: https://localhost",
        "Host:localhost\nOrigin: http://localhost:81",
        "x",
        "odd name:x",
        ":a",
        "x:\x01",
        "x:a\x7f",
        "Host:localhost\nX-!#$%&'*+-.^_\x60|~:α",
        "Host:localhost\nHello: a \t b\t",
        "Host:localhost\nhost :x",
    ] {
        for port in [80, 8001] {
            check(format!("HEAD /β HTTP/1.0\n{s}\n\n").as_bytes(), port, 0);
        }
    }
    for len in [8191, 8192, 8193, 16384] {
        let mut bytes = b"GET /".to_vec();
        bytes.resize(len - 10, b'x');
        bytes.extend_from_slice(b" HTTP/1.1\nHost: localhost\n\n");
        check(&bytes, 80, 0);
    }
    for n in [63, 64] {
        check(
            format!("GET / HTTP/1.1\nHost:localhost\n{}\n", "z:b\n".repeat(n)).as_bytes(),
            80,
            0,
        );
    }
    for n in [32767, 32768, 32769] {
        let mut data = b"GET / HTTP/1.1\nHost:localhost\n".to_vec();
        for _ in 0..3 {
            data.extend_from_slice(b"X:");
            data.extend_from_slice(&vec![b'a'; 8189]);
            data.push(10);
        }
        data.extend_from_slice(b"Y:");
        data.resize(n - 2, b'b');
        data.extend_from_slice(b"\n\n");
        check(&data, 80, 0);
    }
    eprintln!("{count} stream comparisons");
}
