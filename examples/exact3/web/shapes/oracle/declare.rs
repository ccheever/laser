// Include the pinned definition and declare method verbatim.
include!("view.rs");

fn hex(s: &str) -> String {
    s.bytes().map(|b| format!("{b:02x}")).collect()
}

fn main() {
    let mut state = 40731u32;
    for n in [0, 1, 9, 10, 99, 100, 400, 4096] {
        let mut v = ViewFunctions::default();
        v.bodies.resize(n, String::new());
        state = state.wrapping_mul(1664525).wrapping_add(1013904223);
        let body = format!("return 'λ{}'", state);
        let (arg, expr) = match n {
            0 => ("", ""),
            1 => ("_,k,env", "return env[0]"),
            _ => ("k,$p", body.as_str()),
        };
        let name = v.declare(arg, expr);
        let out = format!("{name}\n{}", v.bodies.last().unwrap());
        println!(
            "1\t{n}\t0,{},{}\t{}{}\t{}",
            arg.len(),
            arg.len() + expr.len(),
            hex(arg),
            hex(expr),
            hex(&out)
        );
    }
}
