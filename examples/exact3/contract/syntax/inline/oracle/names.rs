use contract_syntax::inline::{hoisted, lifted};

fn hex(s: &str) -> String {
    s.as_bytes().iter().map(|x| format!("{x:02x}")).collect()
}

fn main() {
    let file = contract_syntax::parse(include_str!("device.txt")).unwrap();
    let child = &file.components[1];
    let resource = &child.resources[0];
    let mut seed = 0x91ab45u32;
    for (component, name) in [
        (child.name.as_str(), resource.name.as_str()),
        ("", ""), ("é", "a\0"), ("☀", "宽@#"),
    ] {
        println!("{} {} {}", hex(name), hex(component), hex(&hoisted(component, name)));
        for n in [0, 1, 9, 10, 99, 100, 999_999_999, 1_000_000_000, u32::MAX, seed] {
            println!("{} +{n} {}", hex(name), hex(&lifted(name, n)));
        }
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
    }
}
