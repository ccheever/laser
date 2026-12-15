// Run against the unmodified crate and again against the native adapter.
use exact_builtins_parity::WakeLockBackend;
fn main() {
    for name in [
        "apple-idle-timer",
        "android-keep-screen-on",
        "web-screen-wake-lock",
        "windows-execution-state",
        "linux-xdg-inhibit-portal",
    ] {
        probe(&format!("\"{name}\""));
        probe(&format!("{{\"{name}\":null}}"));
        probe(&format!("\"{}\"", name.to_ascii_uppercase()));
    }
    for input in [
        r#""Apple-Idle-Timer""#,
        r#""unknown""#,
        "1",
        "null",
        "0",
        "{}",
        "[]",
        "[1]",
        "true",
        "false",
        "-1",
        "1.5",
        r#"{"apple-idle-timer":false}"#,
        r#"{"bad":null}"#,
        r#"{"apple-idle-timer":null,"web-screen-wake-lock":null}"#,
    ] {
        probe(input);
    }
}
fn probe(input: &str) {
    let result = serde_json::from_str::<WakeLockBackend>(input)
        .map(|v| serde_json::to_string(&v).unwrap())
        .map_err(|e| e.to_string());
    println!("{input}\t{result:?}");
}
