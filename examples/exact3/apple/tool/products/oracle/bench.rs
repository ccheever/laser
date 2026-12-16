use std::ffi::{OsStr, OsString};
use std::hint::black_box;
use std::os::unix::ffi::{OsStrExt, OsStringExt};
use std::path::PathBuf;
use std::time::Instant;

#[path = "abi/products.rs"]
mod k;
fn root() -> PathBuf { PathBuf::from("/work/tree") }
include!("shipping.rs");

fn port(name: &str) -> PathBuf {
    let root = root();
    let names = std::env::var_os("EXACT_HOURLY_SHARED_PRODUCTS").unwrap_or_default();
    let private = std::env::var_os("EXACT_HOURLY_PRODUCTS");
    let p = private.as_deref().unwrap_or(OsStr::new("")).as_bytes();
    let mut bytes = vec![0; root.as_os_str().len().max(p.len()) + name.len() + 16];
    let n = k::at_product_directory(root.as_os_str().as_bytes(), name.as_bytes(),
        names.as_bytes(), p, private.is_some(), &mut bytes).unwrap();
    bytes.truncate(n.try_into().unwrap());
    OsString::from_vec(bytes).into()
}

fn main() {
    let args: Vec<_> = std::env::args().collect();
    let names = "a\u{2003}target/skelios/origin-edit-input-193\ttarget/skelios/shared\nb";
    std::env::set_var("EXACT_HOURLY_SHARED_PRODUCTS", names);
    std::env::set_var("EXACT_HOURLY_PRODUCTS", "/tmp/job");
    let workload = ["origin-pending-frame-test-193", "origin-edit-input-193", "private", "shared"];
    let selection = args[1] == "selection";
    let laser = args[2] == "K";
    let start = Instant::now();
    let mut total = 0usize;
    for _ in 0..20000 {
        for name in black_box(workload) {
            if selection {
                let found = if laser {
                    k::at_products_bench(black_box(names.as_bytes()), name.as_bytes()).unwrap()
                } else {
                    let shared = format!("target/skelios/{name}");
                    black_box(names).split_whitespace().any(|s| s == shared)
                };
                total += usize::from(black_box(found));
            } else {
                let path = if laser { port(name) } else { product_directory(name) };
                total += black_box(path).as_os_str().len();
            }
        }
    }
    println!("{} {}", start.elapsed().as_nanos(), total);
}
