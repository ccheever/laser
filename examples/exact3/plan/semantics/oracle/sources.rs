use exact_plan::*;
fn main() {
    let mut words = vec![
        "",
        "a",
        "-",
        "--",
        "--1",
        "-4",
        "1a",
        "-a",
        "_2",
        "ñ",
        "中文 a",
        "hello world",
        "\tINITIAL ",
        "InHeRiT",
        "unset",
        "Revert",
        "revert-layer",
        "default",
        "default x",
        "serif",
        "SERIF x",
        "sans-serif y",
        "cursive z",
        "fantasy f",
        "monospace x",
        "system-ui z",
        "math z",
        "a,b",
        "\\",
        "a\\",
        "-\\",
        "\\01 abc",
        "\\1234567",
        "\\💡",
        "\\\n",
        "abc\\\r",
        "a\\\x0c",
        "a\x0bb",
        "a\\20 b",
        "a\\00a0  z",
        "exactAccount",
        "exactSignIn",
        "exactSignOut",
        "ExactPage",
        "state",
        "subject",
        "error",
        "ios",
        "tvos",
        "macos",
        "web",
        "linux",
        "windows",
        "android",
    ];
    words.extend(RUNNER_OWNED_SOURCES);
    for word in words {
        let bytes = word
            .bytes()
            .map(|b| format!("\\x{b:02x}"))
            .collect::<String>();
        println!("let w=b\"{bytes}\"\n\treturn plan_is_css_family_name(w)=={} and plan_is_account_source(w)=={} and plan_runner_owned_source(w)=={} and plan_host_owned_source(w)=={} and plan_account_field(w)=={} and plan_hatch_platform_bit(w)=={}",
            is_css_family_name(word),is_account_source(word),runner_owned_source(word),host_owned_source(word),account_field(word).map_or(u32::MAX,|t|t as u32),Plan::hatch_platform_bit(word));
    }
}
