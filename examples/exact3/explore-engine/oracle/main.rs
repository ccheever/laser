use exact_explore_engine::HostPolicy;

fn literal(s: &str) -> String {
    format!(
        "b\"{}\"",
        s.bytes().map(|c| format!("\\x{c:02x}")).collect::<String>()
    )
}

fn policies() {
    let mut inputs: Vec<String> = [HostPolicy::Discard, HostPolicy::Keep]
        .map(|p| p.as_str().into())
        .into();
    inputs.extend(["", "Keep", "discard ", "keep\0", "🧭", "discArd", "kept"].map(String::from));
    let mut seed = 0x43eeu32;
    for _ in 0..12 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let mut v = inputs[(seed >> 24) as usize % 2].clone().into_bytes();
        let i = seed as usize % v.len();
        v[i] ^= 1 << (seed >> 16) % 7;
        inputs.push(String::from_utf8(v).unwrap());
    }
    for (i, s) in inputs.iter().enumerate() {
        let (tag, result) = match HostPolicy::parse(s) {
            Ok(p) => (p as u32, p.as_str().to_owned()),
            Err(e) => (2, e),
        };
        println!(
            "pub fn test_ee_policy_{i}() -> bool:\n\tvar dst: FixedArray[u8, 32]=fixed_new()\n\tlet tag=ee_policy({})\n\tlet n=ee_policy_text(tag:, edit dst: dst.as_mut_slice())\n\treturn tag=={tag} and base_compare(a: dst.as_slice().take(n), b: {})==0",
            literal(s),
            literal(&result)
        );
    }
}

fn main() {
    policies();
}
