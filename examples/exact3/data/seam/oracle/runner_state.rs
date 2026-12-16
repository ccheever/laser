// A trusted runner owns the STATE namespace. Exercise the crate's actual
// snapshot, read isolation, undo and ordered writes, including empty bytes.
use exact_data_seam::{Answer, DataError, DataSource, Store, Value};
use std::fmt::Write;

fn bytes(value: &[u8]) -> String {
    let mut out = String::from("b\"");
    for c in value {
        write!(out, "\\x{c:02x}").unwrap();
    }
    out + "\""
}

struct Queries<'a>(&'a str);
impl DataSource for Queries<'_> {
    fn grants(&self) -> &str {
        self.0
    }

    fn query(&mut self, source: &str, args: &[Value]) -> Result<Value, DataError> {
        match source {
            "get" => Ok(args[0].clone()),
            "get.more" => Ok(Value::str("second")),
            _ => Err(DataError::UnknownSource(source.into())),
        }
    }
}

fn main() {
    for (slot, grants, before, after) in [
        ("", "", &b""[..], &b""[..]),
        ("a", "secret.keep x", b"abc", b"abd"),
        ("a.b", "secret.keep x\n", b"", b"a"),
        ("é\0", "broken grant", b"\0\xff", b""),
        (
            "exact.state.a",
            "secret.keep x\nsecret.keep y",
            b"old",
            b"longer",
        ),
        ("x", "", b"same", b"same"),
    ] {
        let key = format!("{}{slot}", Store::STATE);
        let mut source = Queries(grants);
        for stage in 0..=7 {
            let mut s = Store::new(
                source.grants(),
                [
                    (key.clone(), b"overridden".to_vec()),
                    (key.clone(), before.to_vec()),
                ],
            );
            if stage >= 1 {
                s.keep(&key, after.to_vec());
            }
            let c = s.checkpoint();
            if stage >= 2 {
                s.forget_kept(&key);
            }
            if stage >= 3 {
                s.forget_kept(&key);
            }
            if stage >= 4 {
                s.keep(&key, vec![]);
            }
            if stage >= 5 {
                s.restore(c);
            }
            if stage >= 6 {
                s.take_writes();
            }
            if stage >= 7 {
                s.keep(&key, vec![7]);
            }

            assert_eq!(s.read(&key).unwrap(), None);
            assert_eq!((s.revision(), s.reads()), (0, 0));
            let kept = s.kept(&key);
            let mut log = vec![];
            for w in s.writes() {
                assert_eq!(w.name, key);
                assert!(!w.durable);
                match &w.value {
                    None => log.push(255),
                    Some(v) => {
                        log.push(u8::try_from(v.len()).unwrap());
                        log.extend(v);
                    }
                }
            }
            println!("state_case(slot: {},key: {},grants: {},before: {},after: {},stage: {stage},present: {},value: {},log: {})",
                bytes(slot.as_bytes()), bytes(key.as_bytes()), bytes(source.grants().as_bytes()), bytes(before),
                bytes(after), kept.is_some(), bytes(kept.unwrap_or_default()), bytes(&log));
        }

        let mut store = Store::new(source.grants(), []);
        for name in ["get", "get.more", "ge", "got"] {
            let result = source.answer(&mut store, name, &[Value::str(slot)]);
            let (known, value) = match result {
                Ok(Answer::Now(v)) => (true, v.text().to_owned()),
                Err(DataError::UnknownSource(s)) => (false, s),
                _ => unreachable!(),
            };
            println!(
                "query_case(name: {},arg: {},known: {known},value: {})",
                bytes(name.as_bytes()),
                bytes(slot.as_bytes()),
                bytes(value.as_bytes())
            );
        }
    }

    for name in [
        "",
        "exact.state",
        "exact.state.",
        "exact.state.a",
        "exact.State.b",
        "exact.state!",
        "exact.kept.a",
        "xexact.state.a",
        "exact.presence.",
    ] {
        let suffix = name.strip_prefix(Store::STATE);
        println!(
            "key_case(key: {},accepted: {},slot: {})",
            bytes(name.as_bytes()),
            suffix.is_some(),
            bytes(suffix.unwrap_or_default().as_bytes())
        );
    }
}
