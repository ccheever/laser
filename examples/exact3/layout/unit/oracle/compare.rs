use exact_layout_unit::LayoutUnit;
mod k { include!(concat!(env!("OUT_DIR"), "/lib.rs")); }
fn main() {
    let mut x=593_u32;
    for a in [i32::MIN, i32::MAX, -1, 0, 1] {
        for _ in 0..1000 {
            x=x.wrapping_mul(1664525).wrapping_add(1013904223);
            let b=x as i32;
            assert_eq!(k::lu_add(a,b).unwrap(), (LayoutUnit::from_raw(a)+LayoutUnit::from_raw(b)).raw());
        }
    }
    println!("5000 additions matched");
}
