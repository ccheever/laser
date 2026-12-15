// Link the stock crate and the generated K bindings into the same optimized process.
mod clipboard;
use clipboard::*;
use exact_pkg_clipboard::{
    self as stock, ffi,
    native::{ClipboardEdge, RealClipboardEdge},
};
use stock::SanitizeError::*;
const SEED: u64 = 0x76a92f5a38;
struct Rng(u64);
impl Rng {
    fn next(&mut self) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0 as usize
    }
    fn pick<'a, T>(&mut self, xs: &'a [T]) -> &'a T {
        &xs[self.next() % xs.len()]
    }
}
fn chunk(b: &mut Vec<u8>, kind: &[u8; 4], data: &[u8]) {
    b.extend((data.len() as u32).to_be_bytes());
    let at = b.len();
    b.extend(kind);
    b.extend(data);
    b.extend(stock::crc32_ieee(&b[at..]).to_be_bytes());
}
fn image(r: &mut Rng, i: usize, b: &mut Vec<u8>) {
    b.clear();
    b.extend(b"\x89PNG\r\n\x1a\n");
    if i % 13 != 0 {
        chunk(b, b"IHDR", &[0; 13])
    }
    let mut payload = [0; 64];
    for x in payload.chunks_mut(8) {
        x.copy_from_slice(&r.next().to_le_bytes())
    }
    for j in 0..(1 + r.next() % 5) {
        let mut name = *r.pick(stock::ALLOWED_PNG_CHUNKS);
        match (i + j) % 9 {
            0 => name[(i / 256) % 4] = i as u8,
            1 => name = *b"eXIf",
            2 => name = *b"ZZZZ",
            3 => name = *b"IDAT",
            _ => (),
        }
        chunk(b, &name, &payload[..r.next() % 65]);
    }
    if i % 7 != 0 {
        chunk(b, b"IEND", b"")
    }
    let at = r.next() % b.len();
    match i % 11 {
        0 => b.truncate(at),
        1 => b[at] ^= 1,
        2 => b.extend(&payload),
        3 => b[8..12].copy_from_slice(&u32::MAX.to_be_bytes()),
        4 => b.truncate(i % 9),
        _ => (),
    }
}
fn markup(r: &mut Rng, i: usize, s: &mut String) {
    const PIECES: &[&str] = &[
        "",
        "<",
        ">",
        "</",
        "=",
        " ",
        "\x00",
        "\x0c",
        "\t",
        "\n",
        "\r\n",
        "🧋",
        "中文",
        "\"",
        "'",
        "a",
        "href",
        "onclick",
        "<p>",
        "<b>q</b>",
        "<br>",
        "<hr>",
        "<!--",
        "-->",
        "<!",
        "<?",
        "<a href=",
        "javascript:",
        "hTtp://",
        "MAILTO:",
        "https://",
        "<script>",
        "</scrIPt >",
        "<svg/",
        "<div>",
        "</p>",
        "</a>",
        "&",
        "&#x",
        "&#0;",
        "&#xD800;",
        "&#x10FFFF;",
        "&#1114112",
        "&#999999999999999",
        "&amp;",
        "&lt;",
        "&apos;",
        "&quot;",
        "&gt;",
        "&#x7F",
        "&#9",
        "&#106;",
    ];
    s.clear();
    let name = if i % 3 == 0 {
        *r.pick(stock::DROP_BODY_TAGS)
    } else {
        *r.pick(stock::ALLOWED_TAGS)
    };
    if i % 101 == 0 {
        s.push_str(&"<b>".repeat(255 + i % 3))
    }
    s.push_str(&format!("<{name}"));
    s.push(char::from(i as u8));
    s.push_str(r.pick(&[
        " href='",
        " href=\"",
        " href=",
        " /",
        ">",
        " >",
        " href='http://",
    ]));
    for _ in 0..r.next() % 13 {
        s.push_str(r.pick(PIECES))
    }
    s.push_str(r.pick(&["", ">", "'>", "\">", "/>"]));
    for _ in 0..r.next() % 9 {
        s.push_str(r.pick(PIECES))
    }
    s.push_str(&format!("</{name}>"));
    let at = r.next() % s.len();
    if i % 5 == 1 && s.is_char_boundary(at) {
        s.truncate(at)
    }
    if i % 997 == 1 {
        s.push_str("&#x10FFFF0;|&#11141110;|&#x10fffe0;|&#X10FFFF;");
    }
    if i % 50000 == 0 {
        s.clear()
    }
}
fn main() {
    let mut rng = Rng(SEED);
    let mut edge = RealClipboardEdge::new(std::env::temp_dir());
    let mut bytes = Vec::new();
    let mut text = String::new();
    let mut dst = vec![0; 16384];
    let mut link = vec![0; 16384];
    let mut counts = [0u64; 7];
    for i in 0..1_000_000 {
        markup(&mut rng, i, &mut text);
        let raw = text.as_bytes();
        let expected = stock::sanitize_html(&text).unwrap();
        let size = clip_html(raw, &mut dst, &mut link)
            .unwrap_or_else(|e| panic!("HTML {i} {text:?}: {e:?}"));
        assert_eq!(size, expected.len() as u64, "HTML {i} {text:?}");
        assert_eq!(
            &dst[..size as usize],
            expected.as_bytes(),
            "HTML {i} {text:?}"
        );
        counts[0] += 1;
        edge.write_html(&expected).unwrap();
        let plain = edge.read_text().unwrap();
        let n = clip_plain(expected.as_bytes(), &mut dst)
            .unwrap_or_else(|e| panic!("plain {i} {expected:?}: {e:?}"));
        assert_eq!(n, plain.len() as u64, "plain {i} {expected:?}");
        assert_eq!(
            &dst[..n as usize],
            plain.as_bytes(),
            "plain {i} {expected:?}"
        );
        counts[1] += 1;
        bytes.clear();
        bytes.extend(raw);
        bytes.insert(rng.next() % (bytes.len() + 1), 0xff);
        let status = ffi::sanitize_html_bytes(&bytes).unwrap_err();
        assert_eq!(
            clip_html(&bytes, &mut dst, &mut link),
            Ok((status as u64) << 32),
            "utf8 {i} {bytes:?}"
        );
        counts[2] += 1;
        image(&mut rng, i, &mut bytes);
        assert_eq!(
            clip_crc(&bytes),
            Ok(stock::crc32_ieee(&bytes)),
            "crc {i} {bytes:?}"
        );
        counts[3] += 1;
        let result =
            clip_png(&bytes, &mut dst).unwrap_or_else(|e| panic!("PNG {i} {bytes:?}: {e:?}"));
        match stock::sanitize_png(&bytes) {
            Ok(clean) => {
                assert_eq!(result, clean.len() as u64, "PNG {i} {bytes:?}");
                assert_eq!(&dst[..result as usize], clean, "PNG {i} {bytes:?}");
                counts[4] += 1;
            }
            Err(e) => {
                let detail = match e {
                    InvalidChunkType { chunk_type }
                    | BadChunkCrc { chunk_type }
                    | UnknownCriticalChunk { chunk_type } => u32::from_le_bytes(chunk_type),
                    _ => 0,
                };
                let code = ffi::ExactClipboardStatus::of(&e) as u64;
                assert_eq!(
                    result,
                    code << 32 | detail as u64,
                    "PNG {i} {bytes:?} {e:?}"
                );
                let len = clip_code(code as u32, &mut dst).unwrap() as usize;
                assert_eq!(&dst[..len], e.code().as_bytes(), "PNG code {i} {bytes:?}");
                counts[5] += 1;
            }
        }
        counts[6] += 1;
    }
    // Compare raw Unix path order, including invalid UTF-8 and NUL. The
    // second insertion either retains the first handle or links left/right.
    use std::os::unix::ffi::OsStrExt;
    use std::path::Path;
    let mut rng = Rng(SEED);
    let mut pairs = [0; 3];
    for i in 0..1_000_000 {
        let mut a = [0; 32];
        let mut b = [0; 32];
        let size = rng.next() % 33;
        let len = rng.next() % 33;
        for c in a.iter_mut().chain(b.iter_mut()) {
            *c = *rng.pick(b"/.//...//ab\0\x01\x05\xfe\xff");
        }
        let common = (rng.next() % (size + 1)).min(len);
        b[..common].copy_from_slice(&a[..common]);
        let a = &a[..size];
        let b = &b[..len];
        let left = Path::new(std::ffi::OsStr::from_bytes(a));
        let right = Path::new(std::ffi::OsStr::from_bytes(b));
        let mut rows = [0u32; 18];
        let root = clip_tracker(&mut rows, 0, a, b"", 1, 1).unwrap();
        assert_eq!(root, 0x200000006);
        let result = clip_tracker(&mut rows, 6, b, a, 1, 2).unwrap();
        let order = match (result >> 32, rows[6], rows[7]) {
            (2, 12, 0) => std::cmp::Ordering::Greater,
            (2, 0, 12) => std::cmp::Ordering::Less,
            (3, 0, 0) => std::cmp::Ordering::Equal,
            _ => panic!("bad tracker links {rows:?}"),
        };
        assert_eq!(order, left.cmp(right), "path pair {i} {left:?} {right:?}");
        pairs[(order as i32 + 1) as usize] += 1;
    }
    assert!(pairs.iter().all(|&n| n > 0));
    println!(
        "{}",
        serde_json::json!({"path_pairs":pairs.iter().sum::<usize>(),"path_order":pairs,"seed":SEED,"html":counts[0],"plain":counts[1],"invalid_utf8":counts[2],"crc":counts[3],"png_accepted":counts[4],"png_refused":counts[5],"png":counts[6]})
    );
}
