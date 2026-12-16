// Appended to an unmodified copy of the pinned binary for access to private functions.
use super::http;

fn bytes(s: &[u8]) -> String {
    let text: String = s.iter().map(|b| format!("\\x{b:02x}")).collect();
    format!("b\"{text}\"")
}

fn emit_answer(line: bool, answer: Result<usize, Answer>) {
    let (size, status, message) = match answer {
        Ok(n) => (n, 0, vec![]),
        Err((code, mime, msg)) => {
            assert_eq!(mime, "text/plain");
            (0, code, msg)
        }
    };
    println!("\tif not studio_http_answer(s:, line: {line}, size: {size}, status: {status}, msg: {}): return false", bytes(&message));
}

fn compare_one(server: &Server, s: &str, b: u8, code: u16, emit: Option<usize>) {
    let port = server.port;
    let length = parse_content_length(s);
    let line = strip_http_crlf(s);
    let trim = trim_http_ows(s);
    let segment = is_safe_segment(s);
    let host = server.allowed_host(s);
    let origin = server.allowed_origin(s);
    let why = reason(code);
    let decoded = decode(s);
    assert_eq!(length, http::parse_content_length(s), "length {s:?}");
    assert_eq!(line, http::strip_http_crlf(s), "line {s:?}");
    assert_eq!(trim, http::trim_http_ows(s), "trim {s:?}");
    assert_eq!(is_header_token(b), http::is_header_token(b), "token {b}");
    assert_eq!(segment, http::is_safe_segment(s), "segment {s:?}");
    assert_eq!(host, http::allowed_host(port, s), "host {port} {s:?}");
    assert_eq!(origin, http::allowed_origin(port, s), "origin {port} {s:?}");
    assert_eq!(why, http::reason(code), "reason {code}");
    assert_eq!(decoded, http::decode(s), "decode {s:?}");
    if let Some(i) = emit {
        println!(
            "\npub fn test_http_{i}() -> bool:\n\tlet s={}",
            bytes(s.as_bytes())
        );
        emit_answer(false, length);
        emit_answer(true, line.map(str::len));
        println!("\tif studio_segment(s)!= {segment}: return false");
        println!("\tif studio_endpoint(s:, port: {port}, origin: false)!= {host}: return false");
        println!("\tif studio_endpoint(s:, port: {port}, origin: true)!= {origin}: return false");
        println!(
            "\treturn studio_http_bytes(s:, trimmed: {}, decoded: {}, code: {code}, why: {})",
            bytes(trim.as_bytes()),
            bytes(decoded.as_bytes()),
            bytes(why.as_bytes())
        );
    }
}

pub fn compare() {
    let dir = std::env::temp_dir();
    let app = dir.join("http-app");
    std::fs::create_dir_all(&app).unwrap();
    std::fs::write(app.join("app.contract"), "view Main {}\n").unwrap();
    let board = Board::new(
        &app,
        &dir.join("http-scratch"),
        Arc::new(Hosts::default()),
        Bounds::DECLARED,
    )
    .unwrap();
    let mut server = Server {
        state: Mutex::new(State {
            board,
            busy: false,
            ticks: 0,
        }),
        wake: Condvar::new(),
        hosts: Arc::new(AtomicUsize::new(0)),
        connections: Arc::new(AtomicUsize::new(0)),
        site_dir: File::open(&app).unwrap(),
        port: 80,
        token: String::new(),
        io_timeout: IO_TIMEOUT,
    };
    const COUNT: usize = 1_000_000;
    let cases = [
        "",
        ".",
        "..",
        "...",
        "/",
        "a/b",
        "a\\",
        "\0",
        "ab\0c",
        "\r\n",
        "\n",
        "a\r\n",
        "a\n",
        "a\r",
        "a\r\r\n",
        "\rb\n",
        "é\n\n",
        " ",
        "\t",
        " \tx \t",
        " x",
        "z ",
        "\ty",
        "a\t",
        "\t x  y\t \n \t",
        "\u{a0}",
        "0",
        "00",
        "01",
        "1",
        "9",
        "10",
        "123",
        "+0",
        "-1",
        "9:",
        "9/",
        "1 ",
        "4194303",
        "4194304",
        "4194305",
        "18446744073709551614",
        "18446744073709551615",
        "18446744073709551616",
        "18446744073709551620",
        "999999999999999999999999",
        "999999999999999999999999x",
        "%",
        "%%",
        "%0",
        "%00",
        "%ff",
        "%2F",
        "%+A",
        "%-0",
        "%0+",
        "%g1",
        "%1G",
        "%é",
        "x%41%42%43",
        "%E2%82%AC",
        "%e2%82",
        "%c0%80",
        "%ED%A0%80",
        "%F0%9F%99%82",
        "%E2%82!",
        "猫%7F%80!+",
        "localhost",
        "localhost:",
        "LOCALHOST:80",
        "localhOst:080",
        "localhostx80",
        "127.0.0.1",
        "127.0.0.1:80",
        "[::1]",
        "[::1]:80",
        "[::1]:81",
        "http://",
        "http:/",
        "http://[::1]",
        "HTTP://LOCALHOST:80",
        "http://127.0.0.1",
        "https://localhost",
        "http://localhost/",
        "http:/é",
        "localhost:0",
        "127.0.0.1:65535",
        "[::1]:8080",
        "http://[::1]:8080",
        "http://localhost",
        "localhost",
    ];
    let statuses = [200, 400, 403, 404, 405, 408, 413, 503, 409, 0, 65535];
    println!(
        "// Generated from exact-studio-server. Random {COUNT} fixed {}",
        cases.len()
    );
    let table: Vec<u8> = (0..=255).map(|b| u8::from(is_header_token(b))).collect();
    println!("pub fn test_http_tokens() -> bool:\n\tlet table={}\n\tfor i in 0..<table.len:\n\t\tif studio_token(as_u8(i))!=(table[i]==1): return false\n\treturn true",bytes(&table));
    for (i, s) in cases.iter().enumerate() {
        server.port = match cases.len() - i {
            6 => 0,
            5 => 65535,
            1..=4 => 8080,
            _ => 80,
        };
        compare_one(&server, s, i as u8, statuses[i % statuses.len()], Some(i));
    }
    let mut seed = 0xb24ca06839a4fdd7u64;
    let mut rand = || {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        seed
    };
    let parts = [
        "",
        "\0",
        " ",
        "\r",
        "\n",
        "\t",
        ".",
        "%",
        "%+",
        "F",
        "%ff",
        "%c2",
        "%80",
        "%e2%82",
        "🦋",
        "é",
        "http://",
        "LOCALHOST",
        ":",
        "[::1]",
        "80",
        "/",
        "\\",
        "9",
    ];
    let mut s = String::new();
    for i in 0..COUNT {
        s.clear();
        server.port = if i % 5 == 0 { 80 } else { rand() as u16 };
        if i % 65536 == 0 {
            s = "9".repeat(8192);
        } else {
            match rand() % 8 {
                0 => s = rand().to_string(),
                1 => s = (rand() % 8388608).to_string(),
                2 => s = format!("{}{}", rand(), rand()),
                3 => {
                    if rand() % 2 == 0 {
                        s.push_str("HtTp://");
                    }
                    s.push_str(["127.0.0.1", "LocalHost", "[::1]"][(rand() % 3) as usize]);
                    if rand() % 3 != 0 {
                        s.push_str(&format!(":{}", server.port));
                    }
                    if rand() % 2 == 0 {
                        s.push('x');
                    }
                }
                4 => {
                    for _ in 0..rand() % 16 {
                        s.push_str(&format!("%{:02X}", rand() as u8));
                    }
                }
                _ => {
                    for _ in 0..rand() % 20 {
                        if rand() % 4 == 0 {
                            s.push((rand() % 128) as u8 as char);
                        } else {
                            s.push_str(parts[(rand() as usize) % parts.len()]);
                        }
                    }
                }
            }
        }
        compare_one(&server, &s, i as u8, i as u16, None);
    }
}
