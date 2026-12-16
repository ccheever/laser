use exact_core_eval::routes::Routes;
use exact_plan::Value;

mod wire {
    use exact_core_eval::routes as exact_route;
    include!("wire.rs");
}

include!("pack.rs");
include!("forged.rs");

fn bytes(label: &str, data: &[u8]) {
    print!("{label}\t");
    for byte in data {
        print!("{byte:02x}");
    }
    println!();
}

fn observe(routes: &Routes, value: &Value) {
    let mut data = vec![];
    pack(value, &mut data);
    bytes("value", &data);
    println!("valid\t{}", routes.router(value).is_some() as u32);
}

fn main() {
    a_forged_route_keeps_neither_a_duplicate_identity_nor_an_unmatched_url();
}
