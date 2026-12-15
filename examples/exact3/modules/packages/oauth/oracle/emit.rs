use std::cell::Cell;
thread_local! {static COUNT:Cell<usize>=const {Cell::new(0)};}
pub fn lit(bytes: impl AsRef<[u8]>) -> String {
    format!(
        "b\"{}\"",
        bytes
            .as_ref()
            .iter()
            .map(|b| format!("\\x{b:02x}"))
            .collect::<String>()
    )
}
pub fn field(v: &mut Vec<u8>, s: impl AsRef<[u8]>) {
    let s = s.as_ref();
    v.extend(u32::try_from(s.len()).unwrap().to_le_bytes());
    v.extend(s);
}
pub fn check(name: &str, expr: String) {
    let i = COUNT.with(|c| {
        c.set(c.get() + 1);
        c.get()
    });
    println!("pub fn test_{name}_{i}() -> bool:\n  return {expr}");
}
pub fn emit(name: &str, call: String, output: impl AsRef<[u8]>) {
    let i = COUNT.with(|c| {
        c.set(c.get() + 1);
        c.get()
    });
    let bytes = output.as_ref();
    let n = bytes.len();
    println!("pub fn test_{name}_{i}() -> bool:\n  var dst: FixedArray[u8, {}]=fixed_new()\n  let n={call}\n  return n=={n} and base_compare(a: dst.as_slice().take({n}), b: {})==0",n.max(1),lit(bytes));
}
