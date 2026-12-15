extern crate hook_ffi;
use hook_ffi::ffi as k;
fn main() {
    let mut dst = [0; 512];
    let mut pool = vec!["".to_owned()];
    for (i, name) in [
        "ROW_PLACEMENT",
        "PAYLOAD",
        "CHECKED",
        "NUMBER",
        "CONTROL",
        "",
        "",
        "",
        "",
        "COLD_MODELS",
        "",
    ]
    .iter()
    .enumerate()
    {
        for audit in [false, true] {
            let n = k::web_hooks_literal(i as u32, audit, &mut dst).unwrap();
            let s = std::str::from_utf8(&dst[..n as usize]).unwrap();
            if !name.is_empty() {
                if !audit {
                    print!("pub(crate) const {name}:&str=if !AUDIT{{{s:?}}}");
                } else {
                    println!("else{{{s:?}}};");
                }
            }
            pool.push(s.to_owned());
        }
    }
    for (op, f) in [(5, 0x14000601), (5, 0x04000c01), (6, 0x601), (6, 1)] {
        let n = k::web_hooks_rows(f, 5, op, &[], &mut dst).unwrap();
        pool.push(std::str::from_utf8(&dst[..n as usize]).unwrap().to_owned());
    }
    let n = k::web_control_emit(7, 4, 0, &[], &[], &[], &mut dst).unwrap();
    pool.push(std::str::from_utf8(&dst[..n as usize]).unwrap().to_owned());
    println!("const INTERN:&[&str]=&{pool:?};");
}
