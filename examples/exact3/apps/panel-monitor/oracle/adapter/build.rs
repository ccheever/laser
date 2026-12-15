mod k {
    include!(env!("K_ABI"));
}
fn main() {
    let mut dst = [0; 64];
    let mut step = 0;
    let mut dir = None;
    let mut bytes = None;
    loop {
        let v = k::panel_build(step, true, &mut dst).unwrap();
        let arg = std::str::from_utf8(&dst[..(v >> 8) as usize]).unwrap();
        step = v & 255;
        match step {
            0 => break,
            1 => println!("{arg}"),
            2 => {
                bytes = Some(
                    contract::compile_path(std::path::Path::new(arg))
                        .unwrap()
                        .encode(),
                )
            }
            3 => dir = Some(std::path::PathBuf::from(std::env::var_os(arg).unwrap())),
            4 => std::fs::write(dir.as_ref().unwrap().join(arg), bytes.take().unwrap()).unwrap(),
            _ => panic!("build refused"),
        }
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
