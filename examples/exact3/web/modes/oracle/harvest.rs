// Compiled with the original private functions, verbatim, in a scratch crate.
include!("reference.rs");
fn hex(s: &[u8]) -> String {
    s.iter().map(|b| format!("{b:02x}")).collect()
}
mod axis_edges;
fn main() {
    axis_edges::edges();
    extra();
    let mut words = vec!["".to_owned(), "x&<>\"'雪".into(), "a=b\0".into()];
    for line in include_str!("mode_pins.rs").lines() {
        if let Some((_, tail)) = line.split_once("-exact-mode=\"") {
            words.push(tail.split('"').next().unwrap().into());
        }
    }
    let mut seed = 0x5347u32;
    for _ in 0..12 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        words.push(format!("density={seed} &\""));
    }
    for word in words {
        println!(
            "web_modes_attribute\tx{}\tx{}",
            hex(word.as_bytes()),
            hex(attribute(&word).as_bytes())
        );
    }
    println!("web_modes_attribute\txff\tn-2");
}

struct Plan {
    enabled: bool,
    simple: bool,
    platforms: bool,
}
fn enabled(p: &Plan) -> bool {
    p.enabled
}
fn final_write(p: &Plan) -> bool {
    p.simple
}
mod resource {
    pub mod sources {
        pub fn platforms(p: &crate::Plan) -> bool {
            p.platforms
        }
    }
}
fn extra() {
    let keys = ["begin", "body", "publish", "accept", "restore", "refuse"]
        .map(|a| format!("/*mode.{a}*/"));
    let source = keys.join("\n");
    for mask in 0..16 {
        let p = Plan {
            enabled: mask & 1 != 0,
            simple: mask & 2 != 0,
            platforms: mask & 8 != 0,
        };
        let pins = mask & 4 != 0;
        let mut sources = vec![
            source.clone(),
            String::new(),
            "x/*mode.bo/*mode.begin*/dy*/".into(),
        ];
        for key in &keys {
            sources.push(source.replace(key, ""));
            sources.push(format!("{source}{key}"));
        }
        for s in sources {
            let expected = match turn(&p, s.clone(), pins) {
                Ok(r) => format!("x{}", hex(r.as_bytes())),
                Err(e) => {
                    let i = keys.iter().position(|k| e.contains(k)).unwrap();
                    println!("web_modes_turn_error\tn{i}\tx{}", hex(e.as_bytes()));
                    format!("n-{}", 4 + i)
                }
            };
            println!(
                "web_modes_turn\tn{}\tn{}\tn{}\tn{}\tx{}\t{expected}",
                p.enabled as u8,
                p.simple as u8,
                pins as u8,
                p.platforms as u8,
                hex(s.as_bytes())
            );
        }
    }
    for (node, tuple, guard) in [
        ("", "", ""),
        ("child", "tuple", "child&&"),
        ("π", "\"β\"", "ok&&"),
    ] {
        println!(
            "web_modes_paint\tx{}\tx{}\tx{}\tx{}",
            hex(node.as_bytes()),
            hex(tuple.as_bytes()),
            hex(guard.as_bytes()),
            hex(paint(node, tuple, guard).as_bytes())
        );
    }
}
