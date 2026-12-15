use crate::world as r;
use exact_core_engine::{Compiled, CoreEngine};
use exact_engine_api::{Call, Engine, Reply};
use serde_json::json;
use std::{fs, process::Command};
#[allow(dead_code)]
mod k {
    include!("adapter/world.rs");
    pub fn page_control() {
        for width in 1..=9 {
            let fields: [&[u8]; 4] = [b"GET", "x🌎".as_bytes(), b"xyz", b"\x00\xff"];
            assert_eq!(
                pending_pages(true, fields, width),
                Some(("GET".into(), "x🌎".into(), "xyz".into(), vec![0, 255]))
            );
            assert!(pending_pages(false, fields, width).is_none());
            assert_eq!(
                pending_pages(true, [b""; 4], width),
                Some(Default::default())
            );
            let mut table = History::default();
            let mut expected = BTreeMap::new();
            for (i, key) in [
                "x",
                "x",
                "",
                "x",
                "yz",
                "abc",
                "abcdefghijkl",
                "abcdefghijkm",
                "yz",
                "abc",
                "x",
                "",
                "zz",
                "z",
                "abcdefghijkl",
                "abcdefghijkm",
            ]
            .into_iter()
            .cycle()
            .take(150)
            .enumerate()
            {
                let ticket = i as u64;
                assert_eq!(
                    table.insert_pages(key, ticket, width),
                    expected.insert(key, ticket)
                );
            }
        }
    }
}

struct Answers(u8);
macro_rules! provider {
    ($m:ident) => {
        impl $m::Answers for Answers {
            fn answer(&mut self, source: &str, args: &[u8]) -> Reply {
                self.0 = self.0.wrapping_add(1);
                if source == "load" {
                    return Reply::Called(Ok(exact_plan::Value::record(vec![
                        exact_plan::Value::from("Loaded"),
                    ])
                    .to_bytes()));
                }
                Reply::Called(Ok([args, &[self.0]].concat()))
            }
            fn stateful(&self, source: &str) -> bool {
                source == "check"
            }
            fn state_key(&self) -> Option<Vec<u8>> {
                Some(vec![self.0])
            }
            fn reset(&mut self) {
                self.0 = 0;
            }
        }
    };
}
provider!(r);
provider!(k);
fn call(src: &str, t: &str, x: u8) -> Call<()> {
    Call {
        source: src.into(),
        target: t.into(),
        args: vec![x],
        capability: (),
    }
}
fn cache() {
    let mut a = r::World::new(None);
    let mut b = k::World::new(None);
    a.reset();
    b.reset();
    assert_eq!(a.state_key(), b.state_key());
    assert_eq!(a.fixed(), b.fixed());
    let missing = call("missing", "t", 1);
    let why = a.answer(&missing).unwrap_err();
    assert_eq!(b.answer(&missing).unwrap_err(), why);
    println!("{}", json!(["line", 6, 0, "missing", "", why]));
    let mut a = r::World::new(Some(Box::new(Answers(0))));
    let mut b = k::World::new(Some(Box::new(Answers(0))));
    for i in 0..128 {
        let src = ["check", "α", "beta", "alpha", "x", "", "α"][i % 7];
        let input = call(src, if i % 2 == 1 { "t" } else { "u" }, (i % 3) as u8);
        assert_eq!(a.answer(&input), b.answer(&input));
        assert_eq!(a.state_key(), b.state_key());
        if i == 64 {
            a.reset();
            b.reset();
        }
        if i % 8 == 0 {
            assert_eq!(a.fixed(), b.fixed());
        }
    }
    let n = 15;
    for (i, l) in a.fixed().iter().enumerate() {
        println!("{}", json!(["line", i + 1, n, "", "", l]));
    }
    for (s, t, x) in [("α", "t", 1), ("α", "", 1), ("β", "t", 1), ("α", "t", 2)] {
        let a = call("α", "t", 1);
        let b = call(s, t, x);
        let expected = r::same_call(&a, &b);
        assert_eq!(k::same_call(&a, &b), expected);
        println!("{}", json!(["same", s, t, x, expected]));
    }
}

pub fn carrier() {
    use exact_engine_carrier::{Answered, Asked, MARK};
    for line in std::io::stdin().lines() {
        let a: Asked = serde_json::from_str(&line.unwrap()).unwrap();
        if a.source == "stop" {
            break;
        }
        for key in [0, a.key] {
            let reply = Reply::Called(Ok(vec![key as u8]));
            println!(
                "{MARK}{}",
                serde_json::to_string(&Answered { key, reply }).unwrap()
            );
        }
    }
}
fn process() {
    let command = || {
        let mut c = Command::new(std::env::current_exe().unwrap());
        c.arg("carrier");
        c
    };
    let mut a = r::Process::start(command()).unwrap();
    let mut b = k::Process::start(command()).unwrap();
    for name in ["x", "x", "stop"] {
        let expected = r::Answers::answer(&mut a, name, b"abc");
        let actual = k::Answers::answer(&mut b, name, b"abc");
        assert_eq!(expected, actual);
        if let Reply::Called(Err(e)) = expected {
            println!(
                "{}",
                json!([
                    "line",
                    7,
                    0,
                    name,
                    e.message.strip_prefix("stop: ").unwrap(),
                    e.message
                ])
            );
        }
    }
}
fn release() {
    let dir = crate::replay::fresh().unwrap();
    let at = dir.join("app.contract");
    for http in [false, true] {
        let mut src = "type Item = {\n  title: string,\n}\n\n".to_owned();
        if http {
            src += "source load(id: string) -> Item:\n  url \"https://fixture.example/{id}\"\n\n";
        }
        src += "component Calls:\n";
        for i in 0..3 {
            src += &format!("  resource item{i} = load(\"{i}\") as shape Item else empty()\n");
        }
        src += "  view:\n    column:\n";
        for i in 0..3 {
            src += &format!("      text `${{failed(item{i})}}`\n");
        }
        fs::write(&at, src).unwrap();
        let compiled = Compiled::new(&at).unwrap();
        let mut ticket = None;
        for mode in 0..4 {
            let engine = || {
                let mut e = CoreEngine::compiled(&compiled, 1).unwrap();
                e.open("/").unwrap();
                e
            };
            let mut a = engine();
            let mut b = engine();
            let mut x = r::World::new(Some(Box::new(Answers(0))));
            let mut y = k::World::new(Some(Box::new(Answers(0))));
            let mut ra = r::Released::default();
            let mut rb = k::Released::default();
            if let Some(t) = ticket {
                match mode {
                    1 => {
                        ra.calls = r::CallReleases::stop_at(t);
                        rb.calls = k::CallReleases::stop_at(t);
                    }
                    2 => {
                        ra.calls = r::CallReleases::holding(u64::MAX, Some(t));
                        rb.calls = k::CallReleases::holding(u64::MAX, Some(t));
                    }
                    3 => {
                        ra.calls.cancelled.insert(t);
                        rb.calls.cancelled.insert(t);
                    }
                    _ => unreachable!(),
                }
            }
            assert_eq!(x.settle(&mut a, &mut ra), y.settle(&mut b, &mut rb));
            assert_eq!(ra.key(), rb.key());
            assert_eq!(ra.earlier, rb.earlier);
            assert_eq!(ra.latest, rb.latest);
            for t in &ra.latest {
                assert_eq!(ra.get(*t).unwrap().target, rb.get(*t).unwrap().target);
            }
            assert_eq!(ra.calls.latest, rb.calls.latest);
            assert_eq!(ra.calls.earlier, rb.calls.earlier);
            assert_eq!(ra.calls.cancelled, rb.calls.cancelled);
            assert_eq!(ra.calls.cancelled_at_release, rb.calls.cancelled_at_release);
            assert_eq!(ra.calls.held, rb.calls.held);
            assert_eq!(x.state_key(), y.state_key());
            if !http {
                assert_eq!(ra.calls.latest.len(), 3);
                ticket = ra.calls.latest.last().copied();
            } else {
                assert_eq!(ra.latest.len(), 3);
            }
        }
    }
    fs::remove_dir_all(dir).unwrap();
}
pub fn run() {
    k::page_control();
    cache();
    process();
    release();
    eprintln!("world 128 calls 3 process replies 8 batches");
}

pub fn bench() {
    use std::{hint::black_box, time::Instant};
    let calls = (0..256)
        .map(|i| call("fixed", "t", (i % 32) as u8))
        .collect::<Vec<_>>();
    eprintln!(
        "world inline_k={} inline_rust={} distinct=32 key_payload=192",
        std::mem::size_of::<k::World>(),
        std::mem::size_of::<r::World>()
    );
    let measure = |laser: bool| {
        let start = Instant::now();
        for _ in 0..64 {
            if laser {
                let mut w = k::World::new(Some(Box::new(Answers(0))));
                for c in &calls {
                    black_box(w.answer(black_box(c)).unwrap());
                }
                assert_eq!(w.state_key(), Some(vec![32]));
            } else {
                let mut w = r::World::new(Some(Box::new(Answers(0))));
                for c in &calls {
                    black_box(w.answer(black_box(c)).unwrap());
                }
                assert_eq!(w.state_key(), Some(vec![32]));
            }
        }
        start.elapsed().as_nanos()
    };
    black_box((measure(true), measure(false)));
    for i in 0..21 {
        let a = measure(i % 2 == 1);
        let b = measure(i % 2 == 0);
        let (r, k) = if i % 2 == 0 { (a, b) } else { (b, a) };
        println!("world {r} {k} {}", measure(false));
    }
}
