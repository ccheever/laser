use contract::functions::{self, Function};
fn encode(f: &Function) -> String {
    let mut s = format!(
        "{}\0{}\0",
        f.name,
        f.signature.as_deref().unwrap_or_default()
    );
    for r in &f.rows {
        s += &format!("{}\0{}\0{}\0", r.call, r.rule, r.example);
    }
    s.push('\0');
    s
}
fn vector(kind: &str, key: &str, data: &str) {
    print!("{kind}\t{key}\t");
    for b in data.bytes() {
        print!("{b:02x}");
    }
    println!("\t{}", data.len());
}
fn main() {
    let mut all = String::new();
    for f in functions::functions() {
        all += &encode(&f);
        let item = functions::function(&f.name).unwrap();
        vector("function", &f.name, &encode(&item));
        if let Some(k) = exact_plan::Stdlib::from_name(&f.name) {
            vector("signature", &f.name, &functions::signature(k));
        }
    }
    vector("functions", "", &all);
    for name in ["", "Missing", "formatNumbr", "ø"] {
        assert!(functions::function(name).is_none());
        vector("function", name, "");
        vector("signature", name, "");
    }
    let output = std::process::Command::new(std::env::args().nth(1).unwrap())
        .arg("vocab")
        .output()
        .unwrap();
    assert!(output.status.success(), "{output:?}");
    vector("card", "", std::str::from_utf8(&output.stdout).unwrap());
}
