//! Build-script I/O only. K validates and generates all three outputs.
use std::{env, fs, path::PathBuf};

pub(super) fn generate(_: &crate::Schema) {
    for input in [
        "tables/collection.json",
        "../kernel/tables/schema.json",
        "build/collection.rs",
    ] {
        println!("cargo:rerun-if-changed={input}");
    }
    let data = fs::read("tables/collection.json").unwrap();
    let format = fs::read("tables/format.json").unwrap();
    let kernel = fs::read("../kernel/tables/schema.json").unwrap();
    let mut ends = [0; 3];
    let mut output = Vec::new();
    let generate = |output: &mut [u8], ends: &mut [u32]| {
        plan_k_bindings::plan_env_build(&data, &format, &kernel, output, ends).unwrap()
    };
    let n = generate(&mut output, &mut ends);
    assert_ne!(n, 0, "K refused envelope schemas");
    assert_eq!(ends, [0; 3]);
    output.resize(n as usize, 0);
    assert_eq!(generate(&mut output, &mut ends), n);
    let dir = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    let mut start = 0;
    for (name, end) in [
        "account_collection.rs",
        "paged_collection.rs",
        "collection.rs",
    ]
    .into_iter()
    .zip(ends)
    {
        fs::write(dir.join(name), &output[start..end as usize]).unwrap();
        start = end as usize;
    }
    assert_eq!(start, output.len());
}
