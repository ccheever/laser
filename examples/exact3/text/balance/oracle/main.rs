mod k { include!(concat!(env!("K_ABI"), "/balance.rs")); }
fn main() {
    for raw in [i32::MIN, -65, -1, 0, 1, 63, 64, 65, 192, i32::MAX] {
        let width = exact_layout_unit::LayoutUnit::from_raw(raw).to_f64();
        let edge = width + exact_layout_unit::FIT_ALLOWANCE;
        for used in [edge.next_down(), edge, edge.next_up(), f64::NAN, f64::INFINITY] {
            assert_eq!(k::balance_fits(used, width).unwrap(), exact_layout_unit::fits(used, width));
        }
    }
    println!("50 fit checks passed");
}
