use exact_location::*;
use std::collections::BTreeMap;

mod k {
    include!(env!("LOC_BINDINGS"));
}

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.0 = x;
        x.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }
    fn below(&mut self, n: usize) -> usize {
        (self.next() % (n as u64)) as usize
    }
    fn pick<'a, T: Copy>(&mut self, items: &'a [T]) -> T {
        items[self.below(items.len())]
    }
}

fn k_bytes(mem: &[u32], p: usize) -> Vec<u8> {
    if p == 0 {
        return Vec::new();
    }
    let len = mem[p] as usize;
    mem[p + 1..p + 1 + len].iter().map(|&n| n as u8).collect()
}

fn k_text(mem: &[u32], p: usize) -> String {
    String::from_utf8(k_bytes(mem, p)).unwrap()
}

fn k_reason(code: u32) -> Reason {
    use Reason::*;
    [
        Table,
        Syntax,
        Escape,
        Utf8,
        UnknownRoute,
        UnknownParameter,
        Duplicate,
        Missing,
        Type,
        Placement,
        Limit,
    ][code as usize - 1]
}

fn call_raw(mem: &mut Vec<u32>, op: u32, raw: &[u8], key: &[u8], cfg: &[u8]) -> usize {
    loop {
        let h = k::loc_run(mem, op, raw, key, cfg).unwrap() as usize;
        if mem[1] != 0 {
            let next = mem.len().saturating_mul(2);
            mem.resize(next, 0);
            continue;
        }
        return h;
    }
}

fn call_iface(mem: &mut Vec<u32>, op: u32, raw: &[u8], cfg: &[u8]) -> usize {
    loop {
        let h = k::loc_call(mem, op, raw, &[], cfg).unwrap() as usize;
        if mem[1] != 0 {
            let next = mem.len().saturating_mul(2);
            mem.resize(next, 0);
            continue;
        }
        return h;
    }
}

fn k_list(mem: &[u32], p: usize) -> Vec<(String, String)> {
    let mut out = Vec::new();
    let mut e = if p == 0 { 0 } else { mem[p] as usize };
    while e != 0 {
        out.push((k_text(mem, mem[e + 1] as usize), k_text(mem, mem[e + 2] as usize)));
        e = mem[e] as usize;
    }
    out
}

fn k_wire(mem: &[u32], p: usize) -> Wire {
    let path = k_text(mem, mem[p] as usize);
    let query: BTreeMap<String, String> = k_list(mem, mem[p + 1] as usize).into_iter().collect();
    let c = mem[p + 2] as usize;
    let context = (c != 0).then(|| k_text(mem, c));
    let outlets: BTreeMap<String, String> = k_list(mem, mem[p + 3] as usize).into_iter().collect();
    Wire {
        path,
        query,
        context,
        outlets,
    }
}

const TOKENS: &[&str] = &[
    "", "/", "//", "///", "\\", ".", "..", "a", "b", "home", "index.html",
    "?", "??", "&", "&&", "=", "==", "+", " ", "#", "##", "#/", ":",
    "http://", "https://", "HTTP://", "web+app:", "web+app://", "mailto:", "javascript:", "ftp://",
    "example.com", "example.com:8080", "user:pass@host", "[::1]", "localhost",
    "%", "%0", "%2", "%20", "%2F", "%2f", "%2B", "%2b", "%25", "%3F", "%3D", "%26", "%23",
    "%00", "%0A", "%0a", "%0D", "%1F", "%7F", "%7E", "%7e", "%GG", "%2g", "%C3%A9", "%c3%a9",
    "%C0%AF", "%E0%80%AF", "%ED%A0%80", "%F0%9F%98%80", "%F4%90%80%80", "%80", "%FF",
    "!", "'", "(", ")", "*", "-", "_", "~", ";", "@", "$", ",",
    "\0", "\t", "\n", "\r", "\x0b", "\x1f", "\x7f",
    "café", "日本語", "😀", "\u{2028}", "\u{fffd}", "Å", "ß",
    "_context", "_outlet.side", "_outlet.", "q", "id", "k", "v", "a=1", "q=a+b",
];

const PROTOCOLS: &[&str] = &[
    "", "web+app", "web+app:", "WEB+APP", "http", "https", "x-custom", "a+b-c.d", "1bad",
];

const TEMPLATES: &[&str] = &[
    "", "%s", "/%s", "/open?u=%s", "/open/%s/view", "/open?u=%s&x=%s", "/static", "noslash/%s",
];

const KEYS: &[&str] = &["", "q", "id", "a", "k", "a b", "café", "a=b", "a&b", "%20", "+"];

fn gen_text(rng: &mut Rng, out: &mut String) {
    out.clear();
    let parts = rng.below(9);
    for _ in 0..parts {
        out.push_str(rng.pick(TOKENS));
    }
}

fn main() {
    let url_total: u64 = std::env::args()
        .nth(1)
        .and_then(|s| s.parse().ok())
        .unwrap_or(1_000_000);
    let extra_total: u64 = std::env::args()
        .nth(2)
        .and_then(|s| s.parse().ok())
        .unwrap_or(200_000);

    let mut mem = vec![0u32; 65536];
    let mut rng = Rng(0x5552_4c5f_4655_5a5a);
    let mut matched: u64 = 0;
    let mut failed: u64 = 0;
    let mut text = String::with_capacity(256);

    for case in 0..url_total {
        gen_text(&mut rng, &mut text);
        let op = (case % 11) as u32;
        let ok = match op {
            0 => {
                let r = url::canonical(&text);
                let h = call_raw(&mut mem, 0, text.as_bytes(), &[], &[]);
                mem[2] == 0 && k_text(&mem, h) == r
            }
            1 => {
                let r = fragment_of(&text);
                let h = call_raw(&mut mem, 1, text.as_bytes(), &[], &[]);
                mem[2] == 0 && k_text(&mem, h) == r
            }
            2 => {
                let r = encode_fragment(&text);
                let h = call_raw(&mut mem, 2, text.as_bytes(), &[], &[]);
                mem[2] == 0 && k_text(&mem, h) == r
            }
            3 => {
                let r = location_of(&text);
                let h = call_raw(&mut mem, 3, text.as_bytes(), &[], &[]);
                mem[2] == 0 && k_text(&mem, h) == r
            }
            4 => {
                let proto = rng.pick(PROTOCOLS);
                let tmpl = rng.pick(TEMPLATES);
                let r = protocol_location_of(&text, proto, tmpl);
                let h = call_raw(&mut mem, 4, text.as_bytes(), proto.as_bytes(), tmpl.as_bytes());
                let k_val = if mem[2] == 0 {
                    (h != 0).then(|| k_text(&mem, h))
                } else {
                    None
                };
                mem[2] == 0 && k_val == r
            }
            5 => {
                let r = encode_uri_component(&text);
                let h = call_raw(&mut mem, 5, text.as_bytes(), &[], &[]);
                mem[2] == 0 && k_text(&mem, h) == r
            }
            6 => {
                let r = encode_route_segment(&text);
                let h = call_raw(&mut mem, 6, text.as_bytes(), &[], &[]);
                match r {
                    Ok(s) => mem[2] == 0 && k_text(&mem, h) == s,
                    Err(e) => {
                        mem[2] != 0
                            && k_reason(mem[2]) == e.reason
                            && k_text(&mem, mem[3] as usize) == e.detail
                            && k_text(&mem, mem[4] as usize) == e.fix
                    }
                }
            }
            7 => {
                let r = fragment_id(&text);
                let h = call_raw(&mut mem, 7, text.as_bytes(), &[], &[]);
                let k_val = (h != 0).then(|| k_text(&mem, h));
                mem[2] == 0 && k_val == r
            }
            8 => {
                let r = decode_url(&text, false);
                let h = call_raw(&mut mem, 8, text.as_bytes(), &[], &[]);
                mem[2] == 0 && k_text(&mem, h) == r
            }
            9 => {
                let r = decode_url(&text, true);
                let h = call_raw(&mut mem, 9, text.as_bytes(), &[], &[]);
                mem[2] == 0 && k_text(&mem, h) == r
            }
            _ => {
                let key = rng.pick(KEYS);
                let r = search_param_url(&text, key);
                let h = call_raw(&mut mem, 10, text.as_bytes(), key.as_bytes(), &[]);
                mem[2] == 0 && k_text(&mem, h) == r
            }
        };
        if ok {
            matched += 1;
        } else {
            failed += 1;
            if failed <= 10 {
                eprintln!("URL MISMATCH #{failed} case={case} op={op} input={text:?} err_code={}", mem[2]);
            }
        }
    }

    // Wire reader (Query::read, op 67) and ELV binary restore decoder (op 55).
    const ROOT_ROW: &[Route<'static>] = &[
        Route {
            name: "root",
            pattern: "/",
            params: &[Param {
                name: "q",
                kind: Kind::Text,
                required: false,
            }],
            places: &[Place::Main, Place::Context, Place::Outlet("side")],
            contexts: &["root"],
            default_context: None,
            outlets: &["side"],
            parent: None,
            presentation: Presentation::Column,
        },
    ];
    let table = Routes::new(ROOT_ROW).unwrap();
    let cfg = "root|/|q:0:0|M,C,side|root||side||0|";
    let mut raw_bytes = Vec::with_capacity(128);

    for case in 0..extra_total {
        if case % 2 == 0 {
            gen_text(&mut rng, &mut text);
            let r = Query.read(&table, &text);
            let h = call_iface(&mut mem, 67, text.as_bytes(), &[]);
            let ok = match r {
                Ok(w) => { if mem[2] != 0 { false } else { let kw = k_wire(&mem, h); kw.path == w.path && kw.query == w.query && kw.context == w.context && kw.outlets == w.outlets } }
                Err(e) => {
                    mem[2] != 0
                        && k_reason(mem[2]) == e.reason
                        && k_text(&mem, mem[3] as usize) == e.detail
                        && k_text(&mem, mem[4] as usize) == e.fix
                }
            };
            if ok {
                matched += 1;
            } else {
                failed += 1;
                if failed <= 10 {
                    eprintln!("WIRE MISMATCH #{failed} case={case} input={text:?} err_code={}", mem[2]);
                }
            }
        } else {
            raw_bytes.clear();
            let header = rng.below(5);
            match header {
                0 => raw_bytes.extend_from_slice(b"ELV\x01"),
                1 => raw_bytes.extend_from_slice(b"ELV\x02"),
                2 => raw_bytes.extend_from_slice(b"ELV\x01\x04\x00\x00\x00\x00\x00\x00\x00root"),
                3 => raw_bytes.extend_from_slice(b"ELV\x02\x04\x00\x00\x00\x00\x00\x00\x00root"),
                _ => {}
            }
            let extra = rng.below(48);
            for _ in 0..extra {
                let b = match rng.below(6) {
                    0 => 0u8,
                    1 => 1u8,
                    2 => rng.below(8) as u8,
                    3 => 0xffu8,
                    _ => (rng.next() & 0xff) as u8,
                };
                raw_bytes.push(b);
            }
            let r = table.restore(&raw_bytes);
            let h = call_iface(&mut mem, 55, &raw_bytes, cfg.as_bytes());
            let ok = match r {
                Ok(_) => mem[2] == 0 && h != 0,
                Err(e) => {
                    mem[2] != 0
                        && k_reason(mem[2]) == e.reason
                        && k_text(&mem, mem[3] as usize) == e.detail
                        && k_text(&mem, mem[4] as usize) == e.fix
                }
            };
            if ok {
                matched += 1;
            } else {
                failed += 1;
                if failed <= 10 {
                    eprintln!("RESTORE MISMATCH #{failed} case={case} bytes={raw_bytes:?} err_code={}", mem[2]);
                }
            }
        }
    }

    let total = url_total + extra_total;
    println!("fuzz_url {matched} matched {failed} failed (total {total}, url {url_total}, wire_elv {extra_total})");
    if failed != 0 {
        std::process::exit(1);
    }
}
