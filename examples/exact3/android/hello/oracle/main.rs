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
fn main() {
    let arg = std::env::args().nth(1);
    match arg.as_deref() {
        Some("original") | Some("adapter") => {
            let result = if arg.as_deref() == Some("original") {
                original::run()
            } else {
                k::run()
            };
            if let Err(e) = result {
                println!("error {e}")
            }
        }
        Some("compare") => {
            let skip = std::env::var_os("SKIP_K").is_some();
            let mut count = 0;
            for i in 0..1000u32 {
                let data = vec![(i.wrapping_mul(2654435761) >> 24) as u8; i as usize];
                let mut dst = [0; 64];
                if !skip {
                    assert!(k::ffi::ah_digest(&data, &mut dst).unwrap())
                }
                assert_eq!(format!("{:x}", Sha256::digest(&data)).as_bytes(), dst);
                count += 1;
            }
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
