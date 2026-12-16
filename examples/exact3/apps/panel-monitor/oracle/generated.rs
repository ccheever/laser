mod original;
mod port;
mod k {
    include!(env!("K_ABI"));
}
use exact_plan::Value;
use fixture::Calls;
use std::path::Path;

mod fixture {
    use super::Value;
    use std::{
        cell::RefCell,
        io::{self, Cursor, Read, Write},
        path::{Path, PathBuf},
    };
    pub struct Answer<'a>(pub &'a mut Option<Result<Value, String>>);
    impl Answer<'_> {
        pub fn give(self, v: Result<Value, String>) {
            assert!(self.0.replace(v).is_none());
        }
    }
    pub trait Calls {
        fn call(&mut self, s: &str, args: &[Value], answer: Answer);
    }
    thread_local! {
        pub static FILES:RefCell<[String;6]>=RefCell::new(Default::default());
        pub static RESPONSE:RefCell<Vec<u8>>=RefCell::new(Vec::new());
        pub static REQUEST:RefCell<Vec<u8>>=RefCell::new(Vec::new());
    }
    pub fn read(path: PathBuf) -> io::Result<String> {
        let index = match path.to_str().unwrap() {
            "proc/cpuinfo" => 0,
            "proc/loadavg" => 1,
            "proc/meminfo" => 2,
            "proc/uptime" => 3,
            "sys/class/thermal/thermal_zone0/temp" => 4,
            "proc/sys/kernel/hostname" => 5,
            other => panic!("unrequested file {other}"),
        };
        FILES.with(|f| match &f.borrow()[index] {
            s if s == "missing" => Err(io::ErrorKind::NotFound.into()),
            s => Ok(s.clone()),
        })
    }
    pub struct UnixStream(Cursor<Vec<u8>>);
    impl UnixStream {
        pub fn connect(path: &Path) -> io::Result<Self> {
            if path == Path::new("refuse") {
                return Err(io::ErrorKind::ConnectionRefused.into());
            }
            Ok(Self(Cursor::new(RESPONSE.with(|r| r.borrow().clone()))))
        }
    }
    impl Read for UnixStream {
        fn read(&mut self, b: &mut [u8]) -> io::Result<usize> {
            self.0.read(b)
        }
    }
    impl Write for UnixStream {
        fn write(&mut self, b: &[u8]) -> io::Result<usize> {
            REQUEST.with(|r| r.borrow_mut().extend_from_slice(b));
            Ok(b.len())
        }
        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }
}

fn stats(machine: &mut impl Calls, source: &str) -> Result<Value, String> {
    let mut result = None;
    machine.call(source, &[], fixture::Answer(&mut result));
    result.unwrap()
}
fn response(
    f: impl FnOnce() -> Result<Option<String>, String>,
) -> (Result<Option<String>, String>, Vec<u8>) {
    let v = f();
    (v, fixture::REQUEST.with(|r| r.take()))
}
fn equal(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::Record(x), Value::Record(y)) => {
            x.len() == y.len() && x.iter().zip(y.iter()).all(|(l, r)| equal(l, r))
        }
        (Value::Number(x), Value::Number(y)) => {
            x.to_bits() == y.to_bits() || x.is_nan() && y.is_nan()
        }
        _ => a == b,
    }
}
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};
static K_CALLS: AtomicUsize = AtomicUsize::new(0);
fn main() {
    let substitute = std::env::args().nth(1).as_deref() == Some("--substitute-rust");
    let mut seed = 0x50414e45u32;
    let mut next = || {
        seed ^= seed << 13;
        seed ^= seed >> 17;
        seed ^= seed << 5;
        seed as usize
    };
    let mut a = original::Machine {
        root: Default::default(),
        history: Default::default(),
    };
    let mut b = port::Machine {
        root: Default::default(),
        history: Default::default(),
    };
    let mut count = 0;
    let mut rejects = 0;
    let mut scalars = 0;
    assert_eq!(original::flipper::socket(), port::flipper::socket());
    for i in 0..1_000_000 {
        let mut raw = Vec::new();
        for _ in 0..next() % 6 {
            raw.extend_from_slice(
                [
                    b"".as_slice(),
                    b"\\",
                    b"\"",
                    b"null",
                    b"\0",
                    b"\n",
                    b" ",
                    b"%",
                    "✨".as_bytes(),
                    "\u{2003}".as_bytes(),
                    &[next() as u8],
                ][next() % 11],
            );
        }
        if i % 7 == 0 {
            raw.push(i as u8)
        }
        if i == 1 {
            raw.resize(65537, b'%')
        }
        let valid = std::str::from_utf8(&raw);
        if valid.is_err() {
            rejects += 1;
            let mut out = [0; 32];
            assert_eq!(k::panel_encode(&raw, &mut out).unwrap(), -2, "{i} {raw:?}");
            assert_eq!(
                k::panel_request(true, &raw, b"", &mut out).unwrap(),
                -2,
                "{i} {raw:?}"
            );
            assert_eq!(
                k::panel_field(&raw, b"x", &mut out).unwrap(),
                -4,
                "{i} {raw:?}"
            );
            assert_eq!(
                k::panel_reply(true, b"200", &raw, &mut out).unwrap(),
                -4,
                "{i} {raw:?}"
            );
            assert_eq!(k::panel_call(&raw, &mut out).unwrap(), -2, "{i} {raw:?}");
        }
        let name = valid.unwrap_or("é");
        assert_eq!(
            original::flipper::encoded(name),
            port::flipper::encoded(name),
            "{i} {name:?}"
        );
        let key = if i % 5 == 0 { name } else { "text" };
        let value = match next() % 5 {
            0 => "null".into(),
            1 => format!("\"{name}"),
            2 => name.to_owned(),
            _ => format!("\"{name}\""),
        };
        let body = format!(
            "{{\"{key}\":{}{value}}}",
            ["", " ", "\u{3000}", "\t"][next() % 4]
        );
        assert_eq!(
            original::flipper::string_field(&body, key),
            port::flipper::string_field(&body, key),
            "{i} {body:?}"
        );
        let status = ["200 OK", "200", "200x", " 200 OK", "404 Refused", "200 OK"][next() % 6];
        let header = ["", "Name: value\r\n", " \t\r\n", "A\nB\n"][next() % 4];
        let mut wire = format!("HTTP/1.1 {status}\r\n{header}\r\n{body}\n").into_bytes();
        if i % 17 == 0 {
            wire.truncate(next() % wire.len())
        }
        if i % 29 == 0 {
            wire.insert(next() % wire.len().max(1), 255)
        }
        fixture::RESPONSE.with(|r| r.replace(wire));
        let path = Path::new(if i % 101 == 0 { "refuse" } else { "ok" });
        let x = response(|| original::flipper::type_text(path, name, &value));
        let y = response(|| port::flipper::type_text(path, name, &value));
        assert_eq!(x, y, "{i} {name:?} {status:?} {header:?} {body:?}");
        assert_eq!(
            k::panel_callback(true, x.0.is_ok()).unwrap(),
            if x.0.is_ok() { 1 } else { 2 }
        );
        let x = response(|| original::flipper::leave(path).map(|_| None));
        let y = response(|| port::flipper::leave(path).map(|_| None));
        assert_eq!(x, y, "{i} {status:?} {header:?} {body:?}");
        let generated = format!("{}.{:04}e{}", next() % 100, next() % 10000, next() % 23);
        let numbers = [
            "", "-0", "1e-300", "-1", "NaN", "inf", "86400", "1024", "1536", "2500", "-inf",
            "1e999", "0.3x", name, &generated,
        ];
        let mut number = || numbers[next() % numbers.len()];
        let load = number();
        let (total, available) = (number(), number());
        let bare = match i % 5 {
            0 => "MemAvailable:\n",
            1 => "MemAvailable\n",
            2 => "MemTotal:\r\n",
            3 => " MemAvailable: 0\n",
            _ => "",
        };
        let mem = format!("{bare}MemTotal:\t{total} kB\nMemAvailable: {available}\r\n");
        let up = number();
        let heat = number();
        fixture::FILES.with(|f| {
            f.replace([
                "processor\n".repeat(next() % 5)
                    + [
                        "",
                        "model name\t: processor\n",
                        " processor",
                        "processorX",
                        "xprocessor",
                        "processor",
                    ][i % 6],
                format!(" {load}\t"),
                mem,
                up.to_string(),
                heat.to_string(),
                name.to_string(),
            ])
        });
        let left = stats(&mut a, "stats").unwrap();
        let before = K_CALLS.load(Relaxed);
        let right = stats(&mut b, "stats").unwrap();
        assert!(
            equal(&left, &right),
            "case {i} {:?} {left:?} {right:?}",
            fixture::FILES.with(|f| f.borrow().clone())
        );
        assert_eq!(
            K_CALLS.load(Relaxed),
            before + 1,
            "missing K call: panel_call stats case {i}"
        );
        let expected = stats(&mut a, name);
        let before = K_CALLS.load(Relaxed);
        let actual = if substitute && name != "stats" {
            stats(&mut a, name)
        } else {
            stats(&mut b, name)
        };
        assert_eq!(expected, actual, "case {i}: {name:?}");
        assert_eq!(
            K_CALLS.load(Relaxed),
            before + 1,
            "missing K call: panel_call case {i} {name:?}"
        );
        let source = if i % 503 == 0 {
            "memory-history"
        } else if i % 607 == 0 {
            "load-history"
        } else {
            name
        };
        let left = a.history.borrow_mut().picture(source);
        let right = b.history.borrow_mut().picture(source);
        assert_eq!(
            left.map(|p| (p.width, p.height, p.pixels)),
            right.map(|p| (p.width, p.height, p.pixels)),
            "case {i}: {source:?}"
        );
        assert_eq!(
            k::panel_main(4, true, name.as_bytes(), true, false).unwrap(),
            if name == "--frame" { 5 } else { 10 }
        );
        count += 1;
    }
    for c in char::MIN..=char::MAX {
        assert_eq!(
            k::base_whitespace(c as u32).unwrap(),
            c.is_whitespace(),
            "{c:?}"
        );
        scalars += 1;
    }
    probe_floats(&mut a, &mut b);
    println!("whitespace {scalars}");
    println!("invalid_and_valid {rejects} {}", count - rejects);
    for case in [
        "encoded",
        "field",
        "keyboard",
        "leave",
        "stats",
        "unknown_call",
        "picture",
        "argument",
    ] {
        println!("{case} {count}");
    }
}

// Force each reading independently. A random decimal generator is unlikely
// to hit the least subnormal, and an earlier bare memory key can hide a value.
fn probe_floats(a: &mut original::Machine, b: &mut port::Machine) {
    let values = ["-0", "0", "inf", "-inf", "NaN", "5e-324", "-5e-324", "0.5"];
    let mut files = 0;
    for input in values {
        for index in 0..5 {
            let mut args = ["0.25", "2048", "1024", "3600", "21500"];
            args[index] = input;
            let [load, total, available, uptime, heat] = args;
            fixture::FILES.with(|f| {
                f.replace([
                    "processor\n".into(),
                    load.into(),
                    format!("MemTotal: {total} kB\nMemAvailable: {available} kB\n"),
                    uptime.into(),
                    heat.into(),
                    "host".into(),
                ])
            });
            let left = stats(a, "stats").unwrap();
            let before = K_CALLS.load(Relaxed);
            let right = stats(b, "stats").unwrap();
            assert!(equal(&left, &right), "{args:?} {left:?} {right:?}");
            assert_eq!(
                K_CALLS.load(Relaxed),
                before + 1,
                "missing K call: panel_call {args:?}"
            );
            files += 1;
        }
    }

    // The public stats path clamps load before it reaches the history.
    // Exercise both raw history inputs as well, including infinities.
    let mut history = original::History::default();
    let mut ring = [0; 243];
    let mut pairs = 0;
    let numbers = values.map(|x| x.parse::<f64>().unwrap());
    for busy in numbers {
        for full in numbers {
            let expected = original::sample(&mut history, busy, full);
            let at = 3 + 2 * ring[0] as usize;
            assert!(k::panel_add(&mut ring, busy.to_bits(), full.to_bits()).unwrap());
            for (bits, want) in ring[at..at + 2].iter().zip(expected) {
                assert!(
                    *bits == want.to_bits() || f64::from_bits(*bits).is_nan() && want.is_nan(),
                    "{busy} {full} {bits:x} != {:x}",
                    want.to_bits()
                );
            }
            for source in ["load-history", "memory-history"] {
                let image = history.picture(source).unwrap();
                let mut pixels = vec![0; image.pixels.len()];
                let n = k::panel_picture(&mut ring, source.as_bytes(), &mut pixels).unwrap();
                assert_eq!(n as usize, pixels.len());
                assert_eq!(pixels, image.pixels, "{source} {busy} {full}");
            }
            pairs += 1;
        }
    }
    println!("float_files {files}");
    println!("float_history {pairs}");
}
