// Seeded paired comparisons. Compile this once against both real libraries.
// The CLI shims use identical argv and I/O capture around the shipping bodies.
mod stock {
    use reference as exact_agent_mcp;
    include!(concat!(env!("ORACLE"), "/model.rs"));
    pub mod cli {
        include!(concat!(env!("S"), "/reference_cli.rs"));
    }
}
mod k {
    use ported as exact_agent_mcp;
    include!(concat!(env!("ORACLE"), "/model.rs"));
    pub mod cli {
        include!(concat!(env!("S"), "/ported_cli.rs"));
    }
}
use serde_json::json;
const APP: &str = "component App\n  view\n    text \"x\"\n";
const ROUTES: &str = r#"routes nav:
  notes "/":
    note "/notes/:id"
  notfound

component App:
  view:
    main:
      for e in stack(nav) key=e.id:
        if e.name == "notes":
          text "Notes"
        if e.name == "note":
          text e.params.id
        if e.name == "notfound":
          text e.url
"#;
const SEED: u64 = 0xd69e_249a_3af5_70b1;
struct Random(u64);
impl Random {
    fn n(&mut self, n: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 % n as u64) as usize
    }
    fn pick<'a>(&mut self, list: &[&'a str]) -> &'a str {
        list[self.n(list.len())]
    }
    fn text(&mut self) -> String {
        let mut s = String::new();
        for _ in 0..self.n(8) {
            s.push_str(self.pick(&[
                "a", "0", " ", "é", "π", "😀", "/", ":", "-", "\\", "\"", "\r", "\t", "\n",
                "\u{7f}", "\u{80}", "\u{1}", "\u{2003}", "..", "#", "?", "%", "~",
            ]));
        }
        s
    }
    fn value(&mut self, depth: usize) -> String {
        match self.n(if depth == 0 { 4 } else { 7 }) {
            0 => self
                .pick(&[
                    "null",
                    "true",
                    "false",
                    "0",
                    "-0",
                    "-9223372036854775808",
                    "18446744073709551615",
                    "1.25",
                    "1e15",
                    "1e309",
                    "1e-325",
                ])
                .into(),
            1 => self
                .pick(&[
                    r#""\u0070ing""#,
                    r#""\uD800""#,
                    r#""\uDC00""#,
                    r#""\uD83D\uDE00""#,
                    r#""\x""#,
                    "00",
                    "[1,]",
                    "[}",
                    "{\"a\":}",
                    "-",
                    "0e+",
                    "01",
                    "",
                ])
                .into(),
            2 => json!(self.text()).to_string(),
            3 => self.n(100000000).to_string(),
            4 => format!("[{},\n{}]", self.value(depth - 1), self.value(depth - 1)),
            5 => format!("{{{}:{}}}", json!(self.text()), self.value(depth - 1)),
            _ => format!(
                "{{\"k\":{},\"k\":{}}}",
                self.value(depth - 1),
                self.value(depth - 1)
            ),
        }
    }
    fn frame(&mut self, i: usize) -> String {
        let id = self.value(2);
        let data = self.value(3);
        if i % 8192 < 3 {
            return "x".repeat(65535 + i % 8192);
        }
        if i % 1024 < 6 {
            let n = 126 + i % 3;
            let (a, b) = if i % 2 == 0 {
                ("[", "]")
            } else {
                ("{\"a\":", "}")
            };
            return format!("{}0{}", a.repeat(n), b.repeat(n));
        }
        match self.n(10) {
            0 => data,
            1 => format!("{{\"id\":{id},\"jsonrpc\":\"2.0\",\"method\":\"ping\"}}"),
            2 => format!(
                "{{\"jsonrpc\":\"2.0\",\"method\":{},\"params\":{data}}}",
                json!(self.text())
            ),
            3 => format!("\r\n{{\"id\":{i},\"jsonrpc\":\"2.0\",\"method\":\"ping\",\"x\":{data}}}"),
            4 => {
                format!("{{\"id\":{i},\"id\":{id},\"method\":\"initialize\",\"jsonrpc\":\"2.0\"}}")
            }
            5 => format!(
                "{{\"id\":{i},\"jsonrpc\":\"2.0\",\"method\":\"tools/call\",\"params\":{data}}}"
            ),
            6 => format!("\"{}{}\"", self.text(), char::from(self.n(32) as u8)),
            7 => format!(
                "{{\"id\":{i},\"jsonrpc\":\"2.0\",\"method\":{}}}",
                self.pick(&[r#""\u0070ing""#, "\"tools/list\"", "null", "0", "\"ping\""])
            ),
            8 => format!("{data}{}{}", self.pick(&[" ", "\n", ",", "\t", "\r\n"]), id),
            _ => json!({"id":i,"method":self.text(),"jsonrpc":"2.0"}).to_string(),
        }
    }
    fn argv(&mut self, i: usize) -> Vec<String> {
        let mut args = vec![self
            .pick(&["manifest", "dev-preflight", "manifest", "manifest", "x", ""])
            .to_owned()];
        if i % 4096 == 0 {
            return vec![
                "manifest".into(),
                "fixture.contract".into(),
                "--projection".into(),
                self.pick(&[
                    "manifest", "public", "mcp", "webmcp", "apple", "android", "other",
                ])
                .into(),
            ];
        }
        if i % 4096 == 1 {
            return vec!["manifest".into(), "q".repeat(256)];
        }
        for j in 0..self.n(7) {
            let arg = match (j, self.n(5)) {
                (0, 0 | 1 | 3 | 4) => format!("absent-{i}/{}", self.text()),
                (0, 2) => self.pick(&["", ".", "--", "-x"]).into(),
                (2 | 4, _) => "--projection".into(),
                (3 | 5, 0) => self
                    .pick(&["apple", "public", "mcp", "android", "webmcp", "-"])
                    .into(),
                _ => self.text(),
            };
            args.push(arg);
        }
        if i % 31 == 0 {
            args.clear();
        }
        args
    }
}
macro_rules! paired {
    ($kind:expr,$i:expr,$input:expr,$left:expr,$right:expr) => {{
        let pair = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| ($left, $right)));
        match pair {
            Ok((left, right)) if left == right => {}
            other => panic!(
                "seed={SEED:#x} family={} index={} input={:?} comparison={:?}",
                $kind, $i, $input, other
            ),
        }
    }};
}
fn main() {
    let count: usize = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "1000000".into())
        .parse()
        .unwrap();
    std::fs::write("fixture.contract", APP).unwrap();
    let mut r = Random(SEED);
    let mut a = stock::Sessions::new();
    let mut b = k::Sessions::new();
    let mut counts = [0usize; 5];
    for i in 0..count {
        let frame = r.frame(i);
        paired!("jsonrpc", i, frame, a.rpc(&frame), b.rpc(&frame));
        counts[0] += 1;
        let mut raw = if i % 8192 < 3 {
            frame.into_bytes()
        } else {
            format!("{i} ").into_bytes()
        };
        raw.push((i % 256) as u8);
        if i % 3 != 0 {
            raw.extend_from_slice(if i % 2 == 0 { b"\r\n" } else { b"\n" });
        }
        paired!("stdio", i, raw, a.stream(&raw), b.stream(&raw));
        counts[1] += 1;
        let args = r.argv(i);
        paired!(
            "argv",
            i,
            args,
            stock::cli::capture_args(args.clone()),
            k::cli::capture_args(args.clone())
        );
        counts[2] += 1;
        let mut route = r
            .pick(&[
                "/",
                "//",
                "/notes/",
                "/notes/:id/",
                "/a/../",
                "",
                "/a/./",
                "/p/",
            ])
            .to_owned();
        route += &r.text();
        let mut key = r.text();
        let mut val = r.text();
        let n = if i % 97 < 3 { 63 + i % 97 } else { r.n(3) };
        if i % 256 < 3 {
            val = "z".repeat(255 + i % 256);
            route = "/x".into();
        }
        if i % 4096 < 3 {
            route = format!("/{}", "y".repeat(3999 + i % 4096));
        }
        if i % 256 >= 3 && i % 256 < 6 {
            key = "k".repeat(252 + i % 256);
            route = "/".into();
        }
        if i % 256 >= 6 && i % 256 < 9 {
            route = format!("/notes/{}", "a".repeat(242 + i % 256));
        }
        paired!(
            "context",
            i,
            (&route, &key, &val, n),
            a.context(&route, &key, &val, n),
            b.context(&route, &key, &val, n)
        );
        counts[3] += 1;
        let cursor = match i % 128 {
            0..=2 => json!("z".repeat(1023 + i % 128)),
            3 => json!("é".repeat(512)),
            4 => json!("é".repeat(512) + "x"),
            5 => json!([i]),
            6 => json!(null),
            7 => json!(false),
            8 => json!({"bad":i}),
            _ => json!(r.text()),
        };
        let q = json!({"jsonrpc":"2.0","id":i,"method":"tools/call","params":{"name":"query",
            "arguments":{"query":if i%8==0 {"q"} else {"unknown"},"args":{},"cursor":cursor}}})
        .to_string();
        paired!("cursor", i, q, a.cursor(&q), b.cursor(&q));
        counts[4] += 1;
    }
    std::fs::remove_file("fixture.contract").unwrap();
    for (kind, n) in ["jsonrpc", "stdio", "argv", "context", "cursor"]
        .iter()
        .zip(counts)
    {
        println!("matched {n} generated {kind} inputs seed={SEED:#x}");
    }
}
