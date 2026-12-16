use exact_game_core::{first_difference, Section};

fn image(tag: u8, cap: bool, resource: Option<u8>) -> Vec<u8> {
    let mut a = b"EXACT3GS".to_vec();
    a.extend(5u32.to_le_bytes());
    a.extend([0; 16]);
    a.extend(60u32.to_le_bytes());
    a.extend(0x14819e0325ef024du64.to_le_bytes());
    a.push(tag);
    a.extend(0u32.to_le_bytes());
    a.extend(u32::from(resource.is_some()).to_le_bytes());
    if resource.is_some() {
        a.extend(7u64.to_le_bytes());
        a.extend([0, 1]);
    }
    a.extend([0; 24]);
    if let Some(value) = resource {
        a.extend(2u32.to_le_bytes());
        a.extend([1, value]);
    }
    a.extend([0; 20]);
    a.extend(u32::from(cap).to_le_bytes());
    if cap {
        a.extend([1, 0, 0, 0, b'k', 1, 0, 0, 0, 1]);
    }
    a
}

fn main() {
    let plain = image(3, false, None);
    for (a, b) in [
        (plain.clone(), image(4, false, None)),
        (image(3, true, None), plain),
        (image(3, false, Some(3)), image(3, false, Some(4))),
    ] {
        let d = first_difference(&a, &b).unwrap().unwrap();
        let kind = match d.section {
            Section::Schema => 2,
            Section::Capability(_) => 13,
            Section::Resource(7) => 8,
            _ => panic!("{d:?}"),
        };
        let hex = |v: &[u8]| v.iter().map(|b| format!("{b:02x}")).collect::<String>();
        println!("{}\t{}\t{kind}", hex(&a), hex(&b));
    }
}
