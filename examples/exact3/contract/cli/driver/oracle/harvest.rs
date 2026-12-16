use contract::CompileError;
use std::fmt::Write;

fn hex(text: &str) -> String {
    let mut output = String::new();
    for b in text.bytes() {
        write!(output, "{b:02x}").unwrap();
    }
    output
}

fn warning(e: &CompileError, said: &str, n: usize) {
    println!("W\t{}\t{}\t{}\t{n}\t{}\t{}\t{}\t{}\t{}", hex(&e.id), hex(&e.message),
        hex(said), contract::warning_rank(e), contract::web_only(e), contract::information(e),
        contract::web_only_said(said), hex(&contract::web_only_line(said, n)));
}

fn main() {
    let path = std::env::current_dir().unwrap().join("icons/app.contract");
    let (plan, warnings) = contract::compile_path_all_warned(&path, false);
    plan.unwrap();
    let count = warnings.iter().filter(|e| contract::web_only(e)).count();
    assert!(count > 0);
    for mut e in warnings {
        e.file = Some(std::path::Path::new("app.contract").into());
        warning(&e, &e.to_string(), count);
    }
    let mut seed = 31u32;
    for (i, id) in ["lower-symbol-platform","style-undrawn","forma-unreachable","","lower-symbol-alias",
        "lower-header-unplaced","lower-symbol-platform","lower-symbol-platform"].iter().enumerate() {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let msg = if i==6 {"x ships web (v), where it is blank"} else {"x blank on web too"};
        let e = CompileError {pass:"warning", id:id.to_string(), message:msg.into(), file:None,
            span:Default::default(),related:Box::new([])};
        let said = match i {
            1 => String::new(),
            2 => "prefix warning [unclosed".into(),
            3 => "警告 warning [] z".into(),
            4 => " warning [lower-symbol-platform] ".into(),
            0 => " warning [lower-symbol-platform] x blank on web too".into(),
            7 => format!("x warning [a] {e}"),
            _ => format!("Ω:{seed} {e}"),
        };
        warning(&e, &said, [0,1,usize::MAX,10,1,seed as usize,1,999][i]);
    }
}
