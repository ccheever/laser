include!("reference_sdk.rs");
fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    for vendor in ["apple", "appl", "apple_", "other", ""] {
        for os in [
            "macos",
            "ios",
            "tvos",
            "visionos",
            "macosx",
            "iosx",
            "tvosx",
            "visionosx",
            "other",
            "",
        ] {
            for abi in ["", "sim", "macabi", "simx", "macabix"] {
                for env in ["", "sim", "macabi", "simx", "macabix"] {
                    let answer = std::panic::catch_unwind(|| original_plan(vendor, os, abi, env));
                    let bytes = match answer {
                        Ok(text) => text.into_bytes(),
                        Err(_) => vec![1],
                    };
                    let token = |s: &'static str| if s.is_empty() { "-" } else { s };
                    println!(
                        "sdk {} {} {} {} {}",
                        token(vendor),
                        token(os),
                        token(abi),
                        token(env),
                        if bytes.is_empty() {
                            "-".into()
                        } else {
                            bytes.iter().map(|x| format!("{x:02x}")).collect::<String>()
                        }
                    );
                }
            }
        }
    }
}
