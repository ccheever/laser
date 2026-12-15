#![allow(dead_code)]

use exact_store_file_host as host;

mod pool {
    include!(concat!(env!("CARGO_MANIFEST_DIR"), "/src/pool.rs"));
}
mod debt {
    include!(concat!(env!("CARGO_MANIFEST_DIR"), "/src/debt.rs"));
}

fn main() {
    let _host = host::Directory::default();
    println!("unit {}", pool::UNIT);
    for (bytes, entries) in held_inputs().chain([(0,0),(u64::MAX,0),(0,u64::MAX)]) {
        let light = debt::Request { bytes, entries }.light();
        println!("light {bytes} {entries} {}", u8::from(light));
    }
}

include!(concat!(env!("CARGO_MANIFEST_DIR"), "/examples/held_inputs.rs"));
