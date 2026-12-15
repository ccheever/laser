#![allow(dead_code, unused_imports)]
use exact_apple_tool::{Failure, Result};
use std::path::{Path, PathBuf};
use serde_json::json;

#[path = "../src/build/catalogue_remote.rs"]
mod remote;

fn observe(entry: u32, simulator: bool, mut args: Vec<String>) {
    let prior = args.clone();
    let error = match entry {
        0 => remote::requires_mac(),
        1 => remote::prepare(simulator).unwrap_err(),
        2 => remote::read(simulator).unwrap_err(),
        3 => remote::prepare_host().unwrap_err(),
        4 => remote::device_cargo(Path::new("work"), Path::new("output"), &mut args).unwrap_err(),
        _ => unreachable!(),
    };
    let Failure::Environment(message) = error else { panic!("wrong failure {error:?}") };
    assert_eq!(args, prior);
    println!("{}", json!({"entry":entry, "simulator":simulator, "args":args,
                            "tag":1,"message":message}));
}

fn main() {
    for entry in 0..=4 {
        observe(entry, false, Vec::new());
        if matches!(entry, 1 | 2 | 4) {
            observe(entry, true, vec!["-p".into(), "exact-example".into(), "--".into()]);
        }
    }
    recipe_cases();
    store_cases();
    prune_cases();
    machine_cases();
    file_cases::replay();
}
