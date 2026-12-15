// The ABI can supply the values for Rust const declarations at build time.
// The runtime entry points still use the native K library on each call.
#[allow(dead_code)]
mod k {
    include!(env!("K_ABI"));
}
fn main() {
    let labels = [
        "Allowed",
        "MarkedTaintsBuild",
        "OptInManifest",
        "GrantChecked",
        "Forbidden",
    ];
    let mut name = vec![0; 256];
    for scrub in [false, true] {
        if scrub {
            println!("pub const SCRUBBED_WEB_WORKER_GLOBALS: &[&str] = &[");
        } else {
            println!("pub const EXECUTION_MODE_GLOBALS: &[GlobalRule] = &[");
        }
        for row in 0.. {
            let n = k::ja_name(row, scrub, &mut name).unwrap() as usize;
            if n == 0 {
                break;
            }
            let text = std::str::from_utf8(&name[..n]).unwrap();
            if scrub {
                println!("{text:?},");
                continue;
            }
            let policy = k::ja_policy(row).unwrap();
            println!("GlobalRule {{ name: {text:?},");
            for (i, key) in [
                "stateless",
                "actor",
                "build_bake",
                "driven_verify_stateless",
                "driven_verify_actor",
            ]
            .iter()
            .enumerate()
            {
                println!("{key}: {},", labels[((policy >> (8 * i)) & 255) as usize]);
            }
            println!("}},");
        }
        println!("];");
    }
}
