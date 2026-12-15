// A minimal plan fact for testing the verbatim private functions in isolation.
struct Plan {
    facts: Facts,
}
struct Facts {
    worlds: Worlds,
}
struct Worlds(bool);
impl Worlds {
    fn enabled(&self) -> bool {
        self.0
    }
}
mod active {
    pub mod events {
        include!(concat!(env!("TMPDIR"), "/replace.rs"));
    }
}
include!(concat!(env!("TMPDIR"), "/wire.rs"));

fn hex(s: &str) -> String {
    s.bytes().map(|b| format!("{b:02x}")).collect()
}

fn main() {
    let source = include_str!(env!("WORLD"));
    let anchor = source
        .split("let anchor = \"")
        .nth(1)
        .unwrap()
        .split('"')
        .next()
        .unwrap();
    let mut seed = 1241_u32;
    for n in 0..20 {
        let enabled = n != 0 && n != 4;
        let plan = Plan {
            facts: Facts {
                worlds: Worlds(enabled),
            },
        };
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let text = match n {
            0 | 1 => String::new(),
            2 => anchor.repeat(2),
            3 | 4 => anchor.to_owned(),
            5 => anchor[1..].to_string(),
            _ => format!("π{seed}{}尾", anchor.repeat((seed % 3) as usize)),
        };
        let answer = wire(&plan, text.clone());
        let ok = answer.is_ok();
        println!(
            "{}\t{}\t{}\t{}",
            enabled as u8,
            hex(&text),
            ok as u8,
            hex(&answer.unwrap_or_else(|e| e))
        );
    }
}
