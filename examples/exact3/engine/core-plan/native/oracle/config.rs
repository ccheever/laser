// Build-time instantiation only for the const-generic dispatch table.
#[allow(dead_code)]
mod k {
    include!("native/native.rs");
}
fn main() {
    let mut masks = [0u8; 256];
    println!("#[cfg(exact_native)]");
    println!("const SLOTS: [[u32;9];256]=[");
    for mask in 0..=u8::MAX {
        let mut row = [0; 11];
        assert_eq!(
            k::cp_native_tables_mask(mask, 0, true, true, &mut row).unwrap(),
            0
        );
        masks[mask as usize] = row[0].try_into().unwrap();
        println!("{:?},", &row[2..]);
    }
    println!("];");
    println!("const MASKS:[u8;256]={masks:?};");
}
