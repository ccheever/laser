// Materialize Rust's const arrays from K before compiling the adapter.
fn main() {
    for (name, count, writer) in [
        (
            "MONTHS",
            12,
            num_k::num_month as fn(&mut [u8], u32) -> Result<num_k::NumWrite, num_k::LaserError>,
        ),
        ("WEEKDAYS", 7, num_k::num_weekday),
    ] {
        println!("pub const {name}: [&str; {count}] = [");
        for i in 0..count {
            let mut dst = [0u8; 16];
            let w = writer(&mut dst, i).unwrap();
            assert_eq!(w.status, 0);
            println!(
                "{:?},",
                std::str::from_utf8(&dst[..w.end as usize]).unwrap()
            );
        }
        println!("];");
    }
}
