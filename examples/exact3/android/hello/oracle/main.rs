// Inject controlled plan and link completions at the build script's service boundary.
extern crate self as exact_core_link;
extern crate self as exact_core_plan;
extern crate self as exact_plan;
pub mod vocab {
    pub enum NodeType {
        List = 4,
    }
}
pub struct Node {
    node_type: u8,
}
pub struct Plan {
    resources: Vec<u8>,
    fetches: Vec<u8>,
    mutations: Vec<u8>,
    nodes: Vec<Node>,
}
impl Plan {
    fn decode(b: &[u8]) -> Result<Self, String> {
        if b.len() < 3 {
            return Err("short".into());
        }
        Ok(Self {
            resources: vec![0; b[0] as usize],
            fetches: vec![0; b[1] as usize],
            mutations: vec![0; b[2] as usize],
            nodes: b[3..].iter().map(|&node_type| Node { node_type }).collect(),
        })
    }
}
pub fn emit(p: &Plan) -> Result<String, String> {
    if p.nodes.first().is_some_and(|n| n.node_type == 255) {
        return Err("link refused".into());
    }
    Ok(format!("links {}", p.nodes.len()))
}
mod original {
    include!(concat!(env!("RUST_TREE"), "/android/hello/build.rs"));
    pub fn run() -> Result<(), Box<dyn std::error::Error>> {
        main()
    }
}
#[path = "adapter/build.rs"]
mod k;
include!(env!("BENCH"));
use sha2::{Digest, Sha256};
include!(env!("ORIGINAL_BLOCKS"));
fn main() {
    let arg = std::env::args().nth(1);
    match arg.as_deref() {
        Some("original") | Some("adapter") => {
            let result = if arg.as_deref() == Some("original") {
                original::run()
            } else {
                k::run()
            };
            let result = r9_answer(result, original::run);
            if let Err(e) = result {
                println!("error {e}")
            }
        }
        Some("compare") => {
            let skip = std::env::var_os("SKIP_K").is_some();
            let mut count = 0;
            for i in 0..generated(1_000_000) {
                let data = vec![
                    (i.wrapping_mul(2654435761) >> 24) as u8;
                    if i < 1000 {
                        i as usize
                    } else {
                        i as usize % 129
                    }
                ];
                let mut dst = [0; 64];
                if !skip {
                    assert!(k::ffi::ah_digest(&data, &mut dst).unwrap())
                }
                let oracle = format!("{:x}", Sha256::digest(&data));
                assert_eq!(
                    oracle.as_bytes(),
                    r9_answer(dst, || oracle.as_bytes().try_into().unwrap())
                );
                count += 1;
            }
            let mut paths = 0;
            let mut admission = 0;
            for i in 0..generated(1_000_000) {
                let x = i.wrapping_mul(2654435761);
                let mut path = format!("folder/{x:x}🚆").into_bytes();
                if i & 1 == 0 {
                    path.push((i >> 1) as u8);
                }
                let file = std::ffi::OsString::from_vec(path.clone());
                let watched = original_watch(&file);
                let expected = format!("cargo::rerun-if-changed={watched}");
                let text = k::line(2, &path);
                assert_eq!(r9_answer(text, || expected.clone()), expected, "{path:?}");
                paths += 1;
                let nodes = [x as u8, (x >> 8) as u8, (x >> 16) as u8];
                let counts = [x >> 31, (x >> 30) & 1, (x >> 29) & 1];
                let [r, f, m] = counts;
                let plan = Plan {
                    resources: vec![0; r as usize],
                    fetches: vec![0; f as usize],
                    mutations: vec![0; m as usize],
                    nodes: nodes.iter().map(|&node_type| Node { node_type }).collect(),
                };
                let missing = k::ffi::ah_missing(r, f, m, &nodes).unwrap();
                let expected = original_policy(&plan)
                    .err()
                    .map(|e| e.to_string())
                    .unwrap_or_default();
                assert_eq!(
                    r9_answer(k::line(20 + missing, &[]), || expected.clone()),
                    expected,
                    "{nodes:?} {counts:?}"
                );
                admission += 1;
                let target = if i % 2 == 0 { "android" } else { "linux" };
                let stage = k::ffi::ah_request(0, target.as_bytes(), true, true, 0).unwrap();
                let first = (target == "android") as u32;
                assert_eq!(r9_answer(stage, || first), first);
            }
            println!("matched {paths} watched paths");
            println!("matched {admission} admission decisions");
            println!("matched {count} digests");
        }
        None => {
            for i in [0, 1, 55, 56, 64, 129] {
                let data = "x".repeat(i);
                let digest = format!("{:x}", Sha256::digest(data.as_bytes()));
                println!("pub fn test_ah_sha_{i}() -> bool:\n  return ah_hash(data:{},expected:b\"{digest}\")",bytes(&data));
            }
            // Test admission with all eight combinations of request families.
            std::env::set_var("CARGO_CFG_TARGET_OS", "android");
            std::env::set_var("EXACT_ANDROID_PLAN", "plan.bin");
            std::env::set_var("OUT_DIR", ".");
            for i in 0..16 {
                let (r, f, m) = (i & 1, (i >> 1) & 1, (i >> 2) & 1);
                let nodes = if i < 8 {
                    "\x01\x03\x05"
                } else {
                    "\x01\x04\x05"
                };
                std::fs::write("plan.bin", [&[r, f, m][..], nodes.as_bytes()].concat()).unwrap();
                let text = original::run()
                    .err()
                    .map(|e| e.to_string())
                    .unwrap_or_default();
                println!("pub fn test_ah_{i}() -> bool:\n  return ah_case(r:{r},f:{f},m:{m},nodes:{},expected:{})",bytes(nodes),bytes(&text));
            }
        }
        _ => {
            let data = [7u8; 1024];
            bench(2000, |k, _| {
                let d = std::hint::black_box(&data);
                let mut dst = [0; 64];
                if k {
                    assert!(k::ffi::ah_digest(d, &mut dst).unwrap())
                } else {
                    dst.copy_from_slice(format!("{:x}", Sha256::digest(d)).as_bytes())
                }
                std::hint::black_box(dst);
            });
        }
    }
}
