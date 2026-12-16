// Keep the original BufReader, grammar, deadlines and diagnostics.
// Replace only socket calls with a deterministic byte stream.
use std::io::{BufRead, BufReader, Cursor, ErrorKind, Read};
use std::num::IntErrorKind;
use std::time::{Duration, Instant};
struct Server {
    port: u16,
    token: String,
}
struct TcpStream<'a>(Cursor<&'a [u8]>);
impl TcpStream<'_> {
    fn try_clone(&self) -> std::io::Result<TcpStream<'_>> {
        Ok(TcpStream(self.0.clone()))
    }
    fn set_read_timeout(&self, _: Option<Duration>) -> std::io::Result<()> {
        Ok(())
    }
}
impl Read for TcpStream<'_> {
    fn read(&mut self, dst: &mut [u8]) -> std::io::Result<usize> {
        self.0.read(dst)
    }
}
fn read(server: &Server, raw: &[u8]) -> (u32, Vec<u8>, Vec<u8>, Vec<u8>) {
    let deadline = Instant::now() + Duration::from_secs(60);
    match server.read(&mut TcpStream(Cursor::new(raw)), deadline) {
        Ok((m, p, b)) => (0, m.into_bytes(), p.into_bytes(), b),
        Err((code, kind, b)) => {
            assert_eq!(kind, "text/plain");
            (code.into(), vec![], vec![], b)
        }
    }
}
fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}
fn main() {
    let mut server = Server {
        port: 80,
        token: "fixture".into(),
    };
    if std::env::args().nth(1).is_some() {
        #[cfg(compare)]
        compare(&server);
        return;
    }
    for line in std::io::stdin().lock().lines() {
        let line = line.unwrap();
        let (port, h) = line.split_once(' ').unwrap();
        server.port = port.parse().unwrap();
        let raw: Vec<_> = (0..h.len())
            .step_by(2)
            .map(|i| u8::from_str_radix(&h[i..i + 2], 16).unwrap())
            .collect();
        let (status, m, p, b) = read(&server, &raw);
        println!(
            "{port}\t{h}\t{status}\t{}\t{}\t{}",
            hex(&m),
            hex(&p),
            hex(&b)
        );
    }
}
#[cfg(compare)]
mod k {
    include!("server.rs");
}
#[cfg(compare)]
fn compare(server: &Server) {
    let mut seed = 1844579u32;
    let mut next = || {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        (seed >> 16) as usize
    };
    let mut counts = [0; 3];
    let mut dst = [0; 256];
    let mut meta = [0; 6];
    let headers = [
        "Host: localhost",
        "HOST:\t[::1]:80",
        "Origin: http://localhost",
        "X: ",
        "Sec-Fetch-Site: none",
        "Content-Length: 1",
        "Sec-Fetch-Site: same-origin",
        "Transfer-Encoding:",
        "Authorization: Bearer fixture",
        "Content-Length: 0",
        "Host: 127.0.0.1",
        "Authorization: ",
        "Bad name: value",
        "Content-Length: 004",
        "Origin: null",
        "Host: localhost:8",
    ];
    for i in 0..1_000_000 {
        let mut raw = Vec::new();
        raw.extend_from_slice([b"GET ".as_slice(), b"POST ", b"P ", b""][next() % 4]);
        let path = ["/", "/board", "/select/x", "/a?b", "/read", "/é", "//", ""][next() % 8];
        raw.extend_from_slice(path.as_bytes());
        raw.extend_from_slice(
            [
                b" HTTP/1.0\n".as_slice(),
                b" HTTP/1.1\r\n",
                b" HTTP/1.1\nHost: localhost\n",
                b" HTTP/1.1\n",
            ][next() % 4],
        );
        for _ in 0..next() % 7 {
            raw.extend_from_slice(headers[next() % headers.len()].as_bytes());
            raw.extend_from_slice(b"\r\n");
        }
        raw.extend_from_slice(b"\r\nS");
        if i % 3 == 0 {
            let j = next() % raw.len();
            raw[j] = next() as u8;
        }
        if i % 11 == 0 {
            raw.truncate(next() % raw.len());
        }
        let (status, m, p, b) = read(server, &raw);
        let mut code = k::ss_request(
            &raw,
            server.token.as_bytes(),
            server.port.into(),
            true,
            &mut meta,
            &mut dst,
        )
        .unwrap();
        if code == 0 && raw.len() < (meta[3] + meta[4]) as usize {
            code = k::ss_io(
                1,
                raw.len() as u32 - meta[3],
                meta[4],
                1,
                1,
                &mut meta,
                &mut dst,
            )
            .unwrap();
        }
        assert_eq!(status, code, "{}", hex(&raw));
        if code == 0 {
            assert_eq!(m, &raw[..meta[0] as usize]);
            assert_eq!(p, &raw[meta[1] as usize..(meta[1] + meta[2]) as usize]);
            assert_eq!(b, &raw[meta[3] as usize..(meta[3] + meta[4]) as usize]);
        } else {
            assert_eq!(b, &dst[..meta[5] as usize], "{}", hex(&raw));
        }
        counts[0] += 1;
        let s = String::from_utf8_lossy(&raw[next() % raw.len().max(1)..]);
        assert_eq!(k::ss_segment(s.as_bytes()).unwrap(), is_safe_segment(&s));
        counts[1] += 1;
        let text = format!(
            "%{:02x}{}%{:02x}%+a%{}",
            next() % 256,
            path,
            next() % 256,
            next() % 100
        );
        let mut scratch = [0; 256];
        let n = k::ss_decode(text.as_bytes(), &mut scratch, &mut dst).unwrap();
        assert_eq!(decode(&text).as_bytes(), &dst[..n as usize], "{text}");
        counts[2] += 1;
    }
    println!("{counts:?}");
}
