use serde_json::json;
use std::{
    io::{self, Write},
    path::Path,
};
mod bridge {
    pub mod library {
        include!("abi/manual.rs");
    }
}
use bridge::library as k;
#[derive(Default, Debug, PartialEq)]
struct TcpStream {
    fail: usize,
    operations: Vec<Vec<u8>>,
    committed: Vec<u8>,
}
impl Write for TcpStream {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.operations.push(bytes.to_vec());
        if self.operations.len() == self.fail {
            return Err(io::ErrorKind::BrokenPipe.into());
        }
        self.committed.extend_from_slice(bytes);
        Ok(bytes.len())
    }
    fn flush(&mut self) -> io::Result<()> {
        self.operations.push(vec![]);
        if self.operations.len() == self.fail {
            return Err(io::ErrorKind::BrokenPipe.into());
        }
        Ok(())
    }
}
mod old {
    use super::*;
    include!("orig_response.rs");
    pub fn check(
        s: &mut TcpStream,
        code: u16,
        path: &Path,
        body: &[u8],
        loc: Option<&str>,
        head: bool,
    ) {
        write_response(
            s,
            code,
            reason_phrase(code),
            content_type_for(path),
            body,
            loc,
            head,
        )
    }
    pub fn reload(body: &[u8], revision: &str) -> Vec<u8> {
        inject_reload(body, revision)
    }
    pub fn error(msg: &str) -> String {
        render_error_page(msg)
    }
}
include!("ad_response.rs");
fn main() {
    if let Some(arm) = std::env::args().nth(1) {
        let mut body = b"<html><body>".to_vec();
        body.resize(4096, b'x');
        body.extend_from_slice(b"</body></html>");
        let start = std::time::Instant::now();
        let mut digest = 0;
        for _ in 0..2000 {
            let mut s = TcpStream::default();
            let path = Path::new("a.html");
            if arm == "k" {
                let data = inject_reload(&body, "rev-421");
                send_response(&mut s, 200, content_type_for(path), &data, None, false)
            } else {
                let data = old::reload(&body, "rev-421");
                old::check(&mut s, 200, path, &data, None, false)
            }
            digest += std::hint::black_box(s.committed).len();
        }
        println!("{} {digest}", start.elapsed().as_nanos());
        return;
    }
    for body in [
        b"".as_slice(),
        b"</body>",
        b"head</body>mid</body>end",
        b"<boDy>X</boDy>",
        b"x\xff\xf0\x9f</body>\xe2",
        b"footer</bod",
        b" \n\t\0</body>",
    ] {
        for rev in ["", "r11", "🐾-4"] {
            let want = old::reload(body, rev);
            assert_eq!(inject_reload(body, rev), want);
            println!(
                "{}",
                json!(["reload", body, rev, String::from_utf8(want).unwrap()])
            );
        }
    }
    for message in ["", "<>&", "a \nβ", "&amp; &quot; \"'<>", "诊断"] {
        let want = old::error(message);
        assert_eq!(render_error_page(message), want);
        println!("{}", json!(["error", message, want]));
    }
    let codes = [
        200, 301, 302, 307, 308, 400, 403, 404, 405, 408, 431, 500, 503, 0, 65535, 201, 422, 409,
    ];
    let ext = [
        "html", "js", "mjs", "css", "json", "svg", "png", "jpg", "jpeg", "wasm", "woff2", "woff",
        "ttf", "otf", "txt", "HTML", "", "bin",
    ];
    let locations = [
        None,
        Some(""),
        Some("/é?a=3"),
        Some("abc\r\n"),
        Some("\u{7f}"),
        Some("\u{20}"),
    ];
    let mut total = 0;
    for i in 0..codes.len() {
        let path = format!("a.{}", ext[i]);
        let path = Path::new(&path);
        for (j, loc) in locations.iter().copied().enumerate() {
            for head in [false, true] {
                for fail in 0..4 {
                    let mut a = TcpStream {
                        fail,
                        ..Default::default()
                    };
                    let mut b = TcpStream {
                        fail,
                        ..Default::default()
                    };
                    let body = vec![23; i * i + j];
                    old::check(&mut a, codes[i], path, &body, loc, head);
                    send_response(&mut b, codes[i], content_type_for(path), &body, loc, head);
                    assert_eq!(a, b);
                    if fail == 0 && !head {
                        println!(
                            "{}",
                            json!([
                                "header",
                                codes[i],
                                ext[i],
                                body.len(),
                                loc,
                                std::str::from_utf8(&a.operations[0]).unwrap()
                            ])
                        );
                    }
                    total += 1;
                }
            }
        }
    }
    assert_eq!(total, 864);
}
