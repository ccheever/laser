#[allow(dead_code)]
mod value;
use value::V;
use vm_extract::machine::equal;
fn main() {
    let values = [
        (1, 0, V::B(false)),
        (1, 1, V::B(true)),
        (3, 0, V::Unit),
        (4, 0, V::None),
        (5, 1, V::Some(Box::new(V::Unit))),
    ];
    for (a, x, v) in &values {
        for (b, y, w) in &values {
            if *a == 5 && *b == 5 {
                continue;
            }
            println!(
                "{a} {b} {x} {y} {}",
                equal(v, w).map(u32::from).unwrap_or(2)
            );
        }
    }
}
