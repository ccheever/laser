fn classify(name: &str) -> u32 {
    match accessory(name) {
        Some("disclosure") => 1, Some("checkmark") => 2, None => 0, _ => unreachable!(),
    }
}
fn main() {
    let mut names: Vec<_> = ["", "chevron.forward", "chevron.right", "checkmark", "Checkmark",
        "checkmark.circle", "chevron", "info.circle", "chevron.forward ", "✓"].map(String::from).into();
    let mut seed = 17u32;
    for i in 0..24 {
        let mut name = names[1 + i%3].clone();
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        name.remove(seed as usize % name.len());
        names.push(name);
    }
    for name in names {
        println!("accessory cl_grouped_accessory(b\"{}\")=={}", name.as_bytes().escape_ascii(), classify(&name));
    }
}
