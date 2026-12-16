#![allow(dead_code, unused_imports, unused_macros)]
include!(env!("STORE_TOOLS"));
mod advice;
mod observe;
mod observations;

fn emit(label: &str, values: &[u64]) {
    print!("{label}");
    for value in values {
        print!(",{},{}", *value as u32, value >> 32);
    }
    println!();
}

fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    observe::observe();
    advice::trace();
    observations::trace();
}
