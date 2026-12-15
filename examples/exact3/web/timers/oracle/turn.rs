mod active {
    pub mod events {
        include!("replace.rs");
    }
}
mod turn_work;

fn hex(s: &str) -> String {
    s.bytes().map(|x| format!("{x:02x}")).collect()
}

fn main() {
    let hooks = ["function turn(body){", "$num=s=>{", "rows.flatMap(v=>{"];
    let mut seed = 1172u32;
    for (i, hook) in hooks.iter().enumerate() {
        let mut inputs = vec!["".into(), "absent".into(), "missing".into(), hook.to_string(),
                              hook.repeat(2), format!("const {hook}return s}};")];
        for _ in 0..6 {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            inputs.push(format!("\0🌐{seed}{hook}{}", &hook[..seed as usize % hook.len()]));
        }
        for src in inputs {
            let result = [turn_work::instrument, turn_work::number, turn_work::rows][i](&src);
            let status = if result.is_ok() { 0 } else { 5 };
            println!("turn\t{i}\t\t{}\t{status}\t{}", hex(&src), hex(&result.unwrap_or_else(|e| e)));
        }
    }
}
