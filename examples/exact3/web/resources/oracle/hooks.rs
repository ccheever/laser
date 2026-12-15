// Supply only the scoped_ids fact. Both function bodies come from the pin.
type Checked<T> = Result<T, String>;
struct Plan(bool);
mod projection {
    pub mod nodes { pub fn scoped_ids(p: &crate::Plan) -> bool { p.0 } }
}
mod active { pub mod events { include!("replace.rs"); } }
include!("each.rs");
fn hex(s: &str) -> String {
    s.as_bytes().iter().map(|b| format!("{b:02x}")).collect()
}
fn main() {
    let runtime = include_str!(concat!(env!("RUST_TREE"), "/web/src/resource.js"));
    let row = runtime.lines().find(|s| s.starts_with("function each(")).unwrap();
    let hooks = ["rows,key,emit)", "key(v)", "return emit(v,id+':'+ordinal);",
                 "function each(", "return emit(v,id+':'+ordinal,site);"];
    let mut samples = vec![row.to_owned(), String::new(), runtime.to_owned()];
    for h in hooks {
        samples.push(row.replace(h, ""));
        samples.push(format!("{row}{h}"));
    }
    let mut seed = 101u32;
    for _ in 0..8 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let mut s = row.to_owned();
        s.insert_str(seed as usize % row.len(), "µ");
        samples.push(s);
    }
    for s in samples {
        for flat in [false,true] {
            for scoped in [false,true] {
                let result = each_runtime(&Plan(scoped), &s, flat);
                let (code, bytes) = match &result {
                    Ok(v) => (v.len() as i64, v),
                    Err(e) => {
                        let i = hooks.iter().position(|a| e.contains(&format!("{a:?}"))).unwrap();
                        (-4-i as i64, e)
                    }
                };
                println!("{}\t{}\t{}\t{}\t{}",flat as u8,scoped as u8,hex(&s),code,hex(bytes));
            }
        }
    }
}
