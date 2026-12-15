// Compile the same driver against both implementations. A pipe keeps the
// two runs in lockstep without staging gigabytes of formatted responses.
use exact_grants::{policy::AppGrantPolicy, process::*, *};
use std::io::{self, BufRead, Write};
use std::process::{Command, Stdio};

const SEED: u64 = 0x3a801db6;
const COUNT: usize = 1_000_000;

struct Stream(u64);
impl Stream {
    fn next(&mut self) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 16) as usize
    }
    fn pick<'a>(&mut self, pieces: &[&'a str]) -> &'a str {
        pieces[self.next() % pieces.len()]
    }
    fn word(&mut self, len: usize) -> String {
        let letters = b"azbXQ0._-123";
        (0..len)
            .map(|_| letters[self.next() % letters.len()] as char)
            .collect()
    }
}

fn main() {
    let mut rng = Stream(SEED);
    let mut child = std::env::args_os()
        .nth(1)
        .map(|exe| Command::new(exe).stdout(Stdio::piped()).spawn().unwrap());
    let mut source = child
        .as_mut()
        .map(|c| io::BufReader::new(c.stdout.take().unwrap()));
    let mut sink = io::BufWriter::new(io::stdout().lock());
    let mut expected = String::new();
    let mut actual = String::new();
    let mut completed = 0;
    macro_rules! check {
        ($name:literal, $i:expr, $input:expr, $out:expr) => {{
            let value = $out;
            if let Some(ref mut reader) = source {
                use std::fmt::Write;
                actual.clear();
                expected.clear();
                writeln!(actual, "{value:?}").unwrap();
                reader.read_line(&mut expected).unwrap();
                if actual != expected {
                    panic!(
                        "seed={SEED} {} case {} input={:?} Rust={expected} K={actual}",
                        $name, $i, $input
                    );
                }
            } else {
                writeln!(sink, "{value:?}").unwrap();
            }
        }};
    }
    for i in 0..COUNT {
        let n = rng.next();
        let len = match i % 37 {
            0 => 0,
            1 => 63,
            2 => 64,
            3 => 65,
            _ => 1 + n % 15,
        };
        let name = rng.word(len);
        let scheme = rng.pick(&[
            "https", "https", "http", "wss", "ws", "ftp", "a+b", "0x", "h\ttps",
        ]);
        let suffix = rng.pick(&[
            "",
            ".",
            ".local.",
            ".test",
            ".bücher",
            ".xn--9a",
            ".\u{ad}xn--a",
            ".\u{200c}",
            ".א",
            "..x",
        ]);
        let host = match i % 12 {
            0 => format!(
                "{}.{}.{}.{}",
                (n >> 16) % 257,
                (n >> 8) % 257,
                n % 257,
                i % 257
            ),
            1 => format!("[2001:db8::{:x}]", n % 65536),
            2 => format!("0x{:x}", n % 0x1_0000_0001),
            3 => format!("xn--{name}{suffix}"),
            4 => format!(
                "{}{}{}",
                rng.pick(&["\u{ad}", "%41", "%00", "%2F", "\u{3002}", "a\u{301}"]),
                name,
                suffix
            ),
            _ => format!("{name}{suffix}"),
        };
        let port = rng.pick(&[
            "", "", "", ":80", ":443", ":", ":0", ":65535", ":65536", ":\t42", ":-1",
        ]);
        let tail = rng.pick(&["", "", "", "/", "/a", "?b", "#", "\\a", "\u{1}"]);
        let url = format!("{scheme}://{host}{port}{tail}");
        let service = format!("_{name}.{}", rng.pick(&["_udp", "_tcp", "_TCP", "tcp", ""]));
        let method = if i % 3 == 0 {
            rng.pick(&[
                "GET", "POST", "OPTIONS", "get", "HEAD", "PATCH", "DELETE", "PUT",
            ])
        } else {
            &name
        };
        check!(
            "origin",
            i,
            (&url, &service, method),
            (
                origin_of(&url),
                is_service_type(&service),
                valid_name(&name),
                is_local_network(&host, false),
                is_local_network(&host, true),
                is_cloud_metadata(&host),
                HttpMethod::parse(method),
                Origin::new(scheme, &host, n as u16)
            )
        );

        let leaf = match i % 29 {
            0..=2 => "a".repeat(254 + i % 29),
            3 => rng
                .pick(&["LPT¹", "COM².x", "NUL", "aux", "con."])
                .to_owned(),
            _ => format!(
                "{}{}",
                name,
                rng.pick(&["", "", "💡", "\0", "\u{1f}", ".", " ", "/x", "\\", ":"])
            ),
        };
        let base = rng.pick(&[
            "C:/", "z:\\", "app:/", "doc:/", "bundle:/", "home:/", "/", "", "//",
        ]);
        let path = format!(
            "{base}{}{leaf}",
            rng.pick(&["", "dir/", "./", "../", "a//", "a/../", "a\\"])
        );
        let win = format!("X:/d/{}{leaf}", rng.pick(&["", "../", "./", "/"]));
        let prefix = PathPrefix::new(&path);
        let native = WindowsPath::parse(&win, i % 2 == 0)
            .map(|w| (w.spelling(), w.parts))
            .map_err(|e| e.to_string());
        check!(
            "path",
            i,
            (&path, &win, &leaf),
            (
                prefix.as_ref().map(|p| (
                    p.components(),
                    p.to_string(),
                    p.covers(&path),
                    namespace_refusal("fs.write", p)
                )),
                native,
                WindowsPath::validate_component(&leaf).map_err(|e| e.to_string())
            )
        );

        let word = rng.pick(&[
            "user-presence",
            "biometry-any",
            "biometry-current-set",
            "device-credential",
            "",
            "optional",
            "unknown",
        ]);
        let extra = rng.pick(&[
            "",
            " optional",
            " optional optional",
            " apple.orWatch",
            " android.strongBox optional",
            " apple.orCompanion apple.orWatch",
            " \t",
            " bogus",
        ]);
        let words = format!("{word}{extra}");
        let line = format!("secret.keep {name} {words}");
        let tokens: Vec<_> = words.split_whitespace().collect();
        check!(
            "presence",
            i,
            &line,
            (
                Policy::from_word(word),
                presence_words(&tokens),
                line_presence(&line)
            )
        );

        let target = if i % 2 == 0 {
            format!("path:{leaf}")
        } else {
            path.clone()
        };
        let proc = format!(
            "{}{}{}",
            rng.pick(&["process.spawn", "secret.hold", "env.read", "unknown"]),
            rng.pick(&[" ", "\t", "  ", "\n"]),
            rng.pick(&[&target, &name, "login:X", ""])
        );
        let spec = format!(
            "{proc}\nprocess.spawn {target}\r\nenv.read login:{name}\nsecret.hold {name}\n{line}"
        );
        check!(
            "process",
            i,
            (&spec, &target),
            (
                SpawnTarget::parse(&target),
                is_process_line(&proc),
                validate(&proc),
                admitting(&spec, &target),
                spawns(&spec),
                login_variables(&spec),
                held_secrets(&spec),
                named_twice(&spec)
            )
        );

        let grant = match i % 11 {
            0 => format!("net.fetch {url}"),
            1 => format!("net.websocket {url}"),
            2 => format!("net.fetch {scheme}://*.{host}{port}"),
            3 => format!("fs.read {}", serde_json::to_string(&path).unwrap()),
            4 => format!(
                "fs.write \"{path}{}\"",
                rng.pick(&["\\u0000", "\\uD800", "\\t", "\n", "\\q", ""])
            ),
            5 => format!("native.module {name}"),
            6 => line.clone(),
            7 => format!("storage.kv {name}"),
            8 => format!("sqlite.open {path}"),
            9 => format!(
                "net.fetch local-network {}\nenv.read {name}",
                rng.pick(&["", "development", "other"])
            ),
            _ => format!(
                "{} {name}",
                rng.pick(&["unknown", "secret.keep", "env.read", "fs.read"])
            ),
        };
        let written = format!(
            "{}{grant}{}",
            rng.pick(&["", "", "# header\r\n", "\nenv.read X\n", "\u{1f}"]),
            rng.pick(&["", "", "\n", " extra", "\nfs.read /b"])
        );
        check!("grant", i, &written, GrantSet::parse(&written));

        let quoted = serde_json::to_string(&name).unwrap();
        let number = rng.pick(&[
            "0",
            "1",
            "-1",
            "4294967295",
            "4294967296",
            "18446744073709551615",
            "18446744073709551616",
            "1e309",
            "1.0",
            "01",
        ]);
        let mut doc = match i % 9 {
            0 => format!(r#"{{"version":1,"app":[{{"cap":"env.read","name":{quoted}}}]}}"#),
            1 => format!(
                r#"{{"version":1,"app":[{{"cap":"net.fetch","origin":{}}}]}}"#,
                serde_json::to_string(&url).unwrap()
            ),
            2 => format!(
                r#"{{"version":1,"packages":{{{quoted}:{{"grants":[],"allowImporters":["app"]}}}}}}"#
            ),
            3 => format!(
                r#"{{"version":1,"limits":{{"net.fetch":{{"maxConcurrent":{number},"maxCalls":{i}}}}}}}"#
            ),
            4 => format!(
                r#"{{"version":1,"app":[{{"cap":"fs.read","path":{}}}]}}"#,
                serde_json::to_string(&path).unwrap()
            ),
            5 => format!(
                r#"{{"version":1,"app":[{{"cap":"native.module","module":{quoted},"ops":["a","b"]}}]}}"#
            ),
            6 => format!(r#"{{"version":{number},"version":1,"app":[],"unknown":{quoted}}}"#),
            7 => format!(
                r#"{{"version":1,"app":[{{"cap":"secret.keep","name":{quoted},"presence":"{word}"}}]}}"#
            ),
            _ => {
                let depth = if i % 211 == 0 { 124 + n % 7 } else { n % 6 };
                format!("{}{}{}", "[".repeat(depth), quoted, "]".repeat(depth))
            }
        };
        if i % 4 == 1 {
            let pos = rng.next() % doc.len();
            if doc.is_char_boundary(pos) {
                if i % 20 == 1 {
                    doc.truncate(pos)
                } else {
                    doc.insert_str(
                        pos,
                        rng.pick(&[
                            "\n", "\0", "\u{1f}", "[", "}", ",", "\"", "\\uD800", "\\", "true",
                            ":", "0",
                        ]),
                    );
                }
            }
        }
        check!("policy", i, &doc, AppGrantPolicy::parse_json(&doc));
        completed += 1;
    }
    if let Some(mut child) = child {
        let mut tail = String::new();
        assert_eq!(source.unwrap().read_line(&mut tail).unwrap(), 0);
        assert!(child.wait().unwrap().success());
        for name in ["origin", "path", "presence", "process", "grant", "policy"] {
            writeln!(
                sink,
                "{completed} generated {name} cases matched at seed {SEED}"
            )
            .unwrap();
        }
    }
    sink.flush().unwrap();
}
