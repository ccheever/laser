include!(env!("PLAN_PAGE_BINDINGS"));

fn main() {
    let mut background = Vec::new();
    for high in [0u32, 0xffff0000] {
        for low in 0..=u16::MAX {
            let bits = high | u32::from(low);
            let want = exact_plan::page::Page::from_bits(bits).in_background();
            assert_eq!(ffi::plan_values_background(bits).unwrap(), want, "{bits}");
            background.push(u8::from(want));
        }
    }
    std::fs::write("page.bin", &background).unwrap();
    println!("Native page matched {}", background.len());
}
