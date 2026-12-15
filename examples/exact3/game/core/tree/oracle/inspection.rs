// Expose the three input lists at the comparison boundary in reads.rs.
// Keep Rust parsing and the original diagnostic assertions in the oracle.
fn record_signatures(source: &dyn Fn(&str) -> String) -> Check {
    let functions = public_free_functions(source)?;
    let result = free_functions_are_listed(source);
    let status = match result.as_ref() {
        Ok(()) => 0,
        Err(message) if message.starts_with("the crate's public free functions") => 1,
        Err(message) if message.contains("takes a world and no key") => 2,
        Err(other) => panic!("{other}"),
    };
    let mut bytes = Vec::new();
    let mut push = |s: &str| {
        bytes.extend((u32::try_from(s.len()).expect("tree count exceeds u32")).to_le_bytes());
        bytes.extend(s.as_bytes());
    };
    for (name, world) in FREE_FUNCTIONS {
        push(name);
        push(if *world { "1" } else { "0" });
    }
    for (name, sig) in &functions {
        push(name);
        push(sig);
    }
    print!("s {status} {} {} ", FREE_FUNCTIONS.len(), functions.len());
    for x in bytes {
        print!("{x:02x}");
    }
    println!();
    result
}
