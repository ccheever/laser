mod k {
    include!(env!("K_ABI"));
}
fn main() {
    let mut dst = [0; 64];
    let mut step = 0;
    let mut dir = None;
    let mut bytes = None;
    let mut failure = None;
    loop {
        let v = k::panel_build(step, failure.is_none(), &mut dst).unwrap();
        let arg = std::str::from_utf8(&dst[..(v >> 8) as usize]).unwrap();
        step = v & 255;
        failure = match step {
            0 => break,
            1 => {
                println!("{arg}");
                None
            }
            2 => contract::compile_path(std::path::Path::new(arg))
                .map(|plan| bytes = Some(plan.encode()))
                .err()
                .map(|e| format!("{e:?}")),
            3 => std::env::var_os(arg)
                .ok_or_else(String::new)
                .map(|d| dir = Some(std::path::PathBuf::from(d)))
                .err(),
            4 => std::fs::write(dir.as_ref().unwrap().join(arg), bytes.take().unwrap())
                .err()
                .map(|e| format!("{e:?}")),
            5 => panic!("{arg}{}", failure.unwrap()),
            _ => unreachable!(),
        };
    }
    // Only Rust const declarations use build-time K answers.
    let config = |i| k::panel_config(i).unwrap();
    let mut keys = format!(
        "pub const PANEL:(u32,u32)=({},{});\npub const KEYS:&[(u32,Key)]=&[",
        config(0),
        config(1)
    );
    for i in 2.. {
        let v = config(i);
        if v == 0 {
            break;
        }
        let desc = [
            "",
            "Arrow(Direction::Up)",
            "Arrow(Direction::Down)",
            "Arrow(Direction::Left)",
            "Arrow(Direction::Right)",
            "Ok",
            "Back",
            "Named(\"Escape\")",
            "Named(\"x\")",
            "Named(\"c\")",
            "Named(\"v\")",
            "Named(\"b\")",
        ][(v >> 8) as usize];
        keys += &format!("({},Key::{desc}),", v & 255);
    }
    std::fs::write(dir.unwrap().join("keys.rs"), keys + "];").unwrap()
}
