// The harness appends sides_visit from the Rust pin, replacing only I/O.
mod laser {
    include!(env!("CE_SIDES_RS"));
}
use std::fmt::Write;

struct Draw(u64);

impl Draw {
    fn next(&mut self, n: usize) -> usize {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1);
        (self.0 >> 32) as usize % n
    }

    fn pick<'a>(&mut self, a: &[&'a str]) -> &'a str {
        a[self.next(a.len())]
    }

    fn document(&mut self, i: usize) -> Vec<u8> {
        let mut s = String::from("{\n");
        if i % 9 == 0 {
            s += r#""tables":[{"rows":"","name":"","feature":"old"}],"#;
        }
        let depth = match i % 256 {
            0..=4 => [63, 64, 125, 126, 127][i % 256],
            _ => self.next(6),
        };
        s += r#""extra":"#;
        for _ in 0..depth {
            s.push('[');
        }
        s += self.pick(&["null", "false", "true", "-0", "0e+4", "1.7976931348623157e308",
                         "-9223372036854775808", "1e-999", "18446744073709551616", r#"{"x":[]}"#]);
        for _ in 0..depth {
            s.push(']');
        }
        s += self.pick(&[",\t\"tables\" : [", r#","ta\u0062les":["#, ",\r\n\"tables\":["]);
        let rows = self.next(5);
        for j in 0..rows {
            if j != 0 {
                s += ",\n";
            }
            if self.next(7) == 0 {
                s += self.pick(&["null", "1", "[]", "true", r#""ignored""#]);
                continue;
            }
            s.push('{');
            if self.next(4) == 0 {
                s += r#""rows":"overridden","name":"old","feature":"bad","#;
            }
            let key = self.pick(&["rows", "row", "r\\u006fws", "ROWS"]);
            let value = self.pick(&[r#""nodes""#, r#""x""#, r#""""#, r#""\u0000""#,
                                    r#""炭""#, r#""\ud83c\udf31""#, "false", "{}", "[]"]);
            let name = self.pick(&[r#""X""#, r#""\n""#, r#""a\\\"b""#, "1", "null", r#""""#]);
            let flag = self.pick(&["true", "false", "null", "0", r#""true""#, "[]"]);
            let feature = self.pick(&["null", "false", "{}", r#""images""#, r#""native""#,
                                      r#""vectors""#, r#""sdui""#, r#""admission""#, r#""tier2_text""#, r#""other""#]);
            write!(s, r#""{key}":{value},"name":{name},"sparse_extension":{flag},"feature":{feature}}}"#).unwrap();
        }
        write!(s, "],\"serial\":{i}}}").unwrap();
        let mut bytes = s.into_bytes();
        let at = self.next(bytes.len());
        match i % 16 {
            0 => bytes.truncate(at),
            1 => bytes[at] = (i >> 4) as u8,
            2 => bytes.push((i >> 4) as u8),
            3 => bytes.insert(at, self.next(32) as u8),
            4 => bytes.extend_from_slice(b"\n\xff"),
            5 => bytes.insert(at, b'"'),
            _ => {}
        }
        bytes
    }
}

fn main() {
    let saved = std::panic::take_hook();
    std::panic::set_hook(Box::new(|_| {}));
    let mut draw = Draw(0x55cf090b);
    let mut db = Vec::new();
    let mut output = Vec::new();
    let mut refs = Vec::new();
    let mut counts = [0usize; 2];
    let mut first = None;
    for i in 0..1_000_000 {
        let s = draw.document(i);
        let reference = std::panic::catch_unwind(|| sides_visit(&s)).map_err(|payload| {
            if let Some(text) = payload.downcast_ref::<String>() {
                text.clone()
            } else {
                payload.downcast_ref::<&str>().unwrap().to_string()
            }
        });
        db.clear();
        output.clear();
        refs.clear();
        let mut retries = 0;
        let result = loop {
            let step = laser::ce_build_render(&s, &mut db, &mut refs, &mut output).unwrap();
            let size = step as u32 as usize;
            retries += 1;
            assert!(retries <= 80, "stalled loan at {i}");
            match step >> 32 {
                0 => break Ok(output[..size].to_vec()),
                1 => db.resize(size, 0),
                2 => refs.resize(size, 0),
                3 => output.resize(size, 0),
                4 => {
                    let room = laser::ce_build_message_room(b"", &output).unwrap();
                    let mut msg = vec![0; room as usize];
                    let cursor = laser::ce_build_next(8, false).unwrap();
                    let used = laser::ce_build_failure(cursor, b"", &output, &mut msg).unwrap();
                    msg.truncate(used as usize);
                    break Err(String::from_utf8(msg).unwrap());
                }
                action => panic!("bad action {action}"),
            }
        };
        if reference.as_deref().map(str::as_bytes) != result.as_deref() {
            first = Some(format!("retry case {i} bytes {s:?}\nRust {reference:?}\nK {result:?}"));
            break;
        }
        let capacity = laser::ce_build_capacity(s.len() as u64).unwrap() as usize;
        output.resize(capacity, 0);
        db.resize(capacity, 0);
        refs.resize(s.len() + 1, 0);
        let n = laser::ce_sides(&s, &mut db, &mut refs, &mut output);
        let actual = match n {
            Ok(len) if len >= 0 => Ok(&output[..len as usize]),
            Ok(_) => {
                let mut message = vec![0; s.len() + 256];
                let cursor = laser::ce_build_next(8, false).unwrap();
                let n = laser::ce_build_failure(cursor, b"", &output, &mut message).unwrap();
                Err(String::from_utf8(message[..n as usize].to_vec()).unwrap())
            }
            Err(e) => {
                eprintln!("K trap at {i} on {s:?}: {e:?}");
                std::process::exit(1)
            }
        };
        if reference.as_deref().map(str::as_bytes) != actual.as_ref().map(|bytes| *bytes) {
            first = Some(format!("case {i} bytes {s:?}\nRust {reference:?}\nK {actual:?}"));
            break;
        }
        counts[usize::from(actual.is_ok())] += 1;
    }
    std::panic::set_hook(saved);
    assert!(first.is_none(), "{}", first.unwrap_or_default());
    println!("{} {}", counts[1], counts[0]);
}
