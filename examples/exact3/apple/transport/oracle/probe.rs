// Build effects are captured at the parent module boundary. The unmodified
// transport module and the K driver see the same paths and completions.
use std::{
    fs,
    hint::black_box,
    path::{Path, PathBuf},
};
type Result<T> = std::result::Result<T, String>;
#[derive(Copy, Clone)]
struct Options;
type Product = (String, bool, bool);
mod exact_plan {
    pub struct Plan {
        pub fetches: Vec<()>,
    }
}
fn root() -> PathBuf {
    PathBuf::from("root")
}
fn app_product(_: Options, name: &str, carrier: bool, force: bool) -> Result<Product> {
    Ok((name.into(), carrier, force))
}
fn strings(s: &[&str]) -> Vec<String> {
    s.iter().map(|x| x.to_string()).collect()
}
fn source_paths(args: &mut Vec<String>, _: &Path, _: &str) {
    args.push("search".into());
}
fn run_swift(args: &[String], out: &Path) -> Result<()> {
    fs::write(out.join("args"), args.join("\n")).map_err(|e| e.to_string())
}
include!(env!("BINDINGS"));
mod stock {
    include!(concat!(env!("RUST_TREE"), "/apple/transport/build.rs"));
}
mod mixed {
    include!(concat!(env!("PORT"), "/oracle/adapter/build.rs"));
}
fn bytes(s: &str) -> String {
    format!(
        "b\"{}\"",
        s.as_bytes()
            .iter()
            .map(|b| format!("\\x{b:02x}"))
            .collect::<String>()
    )
}
fn trial(
    k: bool,
    dev: bool,
    prefix: Option<&str>,
    force: bool,
    fetches: bool,
    archive: bool,
) -> (Result<()>, Vec<PathBuf>, Vec<Option<Vec<u8>>>) {
    let out = Path::new("output");
    if out.exists() {
        fs::remove_dir_all(out).unwrap()
    }
    fs::create_dir(out).unwrap();
    let mut files = vec![];
    let plan = exact_plan::Plan {
        fetches: vec![(); fetches as usize],
    };
    let r = if archive {
        let call = if k { mixed::archive } else { stock::archive };
        call(out, "sdk", "target", dev).map(|p| files.push(p))
    } else {
        let call = if k { mixed::select } else { stock::select };
        call(&plan, out, "sdk", "target", dev, prefix, force, &mut files)
    };
    (
        r,
        files,
        ["Carrier.h", "CarrierSelection.swift", "args"]
            .iter()
            .map(|f| fs::read(out.join(f)).ok())
            .collect(),
    )
}
include!(concat!(env!("PORT"),"/oracle/carrier_probe.rs"));
fn main() {
    let mode = std::env::args().nth(1).unwrap();
    if mode=="wide" {
        let mut cases=0;
        for n in [0,1,8191,8192,8193,16383,16384,65535,65536,65537,1<<20] {
            let p="x".repeat(n);
            for prefix in [p.clone(),p+"@\0é"] {
                assert_eq!(stock::carrier_bindings(&prefix),mixed::carrier_bindings(&prefix),"length {n}");
                cases+=1;
            }
        }
        println!("{cases}");
        return
    }
    if mode == "vectors" || mode=="control" {
        for prefix in [
            "",
            "exact_",
            "exact_worker_",
            "exact_worker",
            "exact_worker_x",
            "exact_worker!",
            "@\nλ",
        ] {
            let (a, b) = stock::carrier_bindings(prefix);
            assert_eq!((a.clone(), b.clone()), mixed::carrier_bindings(prefix));
            println!(
                "at_case(prefix: {},decl: {},body: {})",
                bytes(prefix),
                bytes(&a),
                bytes(&b)
            );
        }
        if mode=="vectors" {return}
    }
    if mode == "bench" {
        for i in 0..15 {
            let mut pair = [0; 3];
            for k in 0..3 {
                let t = (i + k) % 3;
                let call = if t == 1 {
                    mixed::carrier_bindings
                } else {
                    stock::carrier_bindings
                };
                let start = std::time::Instant::now();
                for _ in 0..2000 {
                    black_box(call(black_box("exact_worker_")));
                }
                pair[t] = start.elapsed().as_nanos();
            }
            println!("{} {} {}", pair[0], pair[1], pair[2])
        }
        return;
    }
    let dir = root().join("apple/transport");
    fs::create_dir_all(&dir).unwrap();
    let mut count = 0;
    for header in [None, Some(&b"abc"[..]), Some(&b"\xff"[..])] {
        let file = dir.join("Carrier.h");
        if file.exists() {
            fs::remove_file(&file).unwrap()
        }
        if let Some(data) = header {
            fs::write(file, data).unwrap()
        }
        for i in 0..16 {
            for p in [None, Some("exact_worker_"), Some("other")] {
                let one = |k| trial(k, i & 1 != 0, p, i & 2 != 0, i & 4 != 0, i & 8 != 0);
                assert_eq!(one(false), one(true), "case {i} {p:?}");
                count += 1;
            }
        }
    }
    assert_eq!(
        stock::byte_specimens(Options),
        mixed::byte_specimens(Options)
    );
    if mode=="control" {carrier_control();return}
    let mut seed = 9u64;
    let mut generated = 0;
    for i in 0..1_000_000 {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        let mut p = "exact_worker_".to_string();
        if i % 5 != 0 {
            p.truncate((seed % 14) as usize);
            p.push(char::from((seed >> 32) as u8));
            p.push_str(&"\n@\0é".repeat((seed % 17) as usize));
        }
        assert_eq!(
            stock::carrier_bindings(&p),
            mixed::carrier_bindings(&p),
            "{p:?}"
        );
        let mut data=[0;80];
        for (j,b) in data.iter_mut().enumerate() {
            *b=(seed.rotate_left(j as u32) as u8).wrapping_add(j as u8)
        }
        let payload=match i%17 {
            0=>b"GET".as_slice(), 1=>b"POST", 2=>p.as_bytes(),
            _=>&data[..(seed%81)as usize]
        };
        check_bytes(payload);
        generated += 1;
    }
    println!("bindings and carrier inputs each {generated}, archive traces {count}");
}
