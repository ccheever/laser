use exact_apple_tool::interactive::*;
use serde_json::json;

fn main() {
    // These two inputs come from interactive_persists_remembered_and_parses_launch_pid.
    for text in [
        "org.exact.skeleton.demo.development.dev-interactive: 9876\n", "no pid",
        "", "1", "a:", ":0", ":1", ":4294967295", ":4294967296", ":-1",
        ":+123\r\n", ":7\n:0", ":8\n:\n", "a:9:b", "a:b:10", ":12\n:13",
        ":\u{2003}00123\u{85}", ":\t", ":1 2", ":11\n:9999999999999999999999",
    ] {
        println!("{}", json!(["pid",text,parse_launch_pid(text)]));
    }
    let mut seed = 1177u32;
    for _ in 0..16 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let text = format!("noise:1\nx:y: +{seed}\r\nno number");
        println!("{}", json!(["pid",text,parse_launch_pid(&text)]));
    }
}
