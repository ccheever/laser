// Build-time instantiation only for the const-generic dispatch table.
#[allow(dead_code)]
mod k {
    include!("native/native.rs");
}
fn main() {
    let mut masks = [0u8; 256];
    for (scene, guard) in [
        (true, "exact_scene_admission"),
        (false, "not(exact_scene_admission)"),
    ] {
        println!("#[cfg(all(exact_native,{guard}))]");
        println!("const SLOTS: [[u32;9];256]=[");
        for mask in 0..=u8::MAX {
            let mut row = [0; 11];
            assert_eq!(
                k::cp_native_tables_mask(mask, 0, true, scene, &mut row).unwrap(),
                0
            );
            if !scene {
                assert_eq!(row[5], u32::MAX);
                assert_eq!(row[0], u32::from(masks[mask as usize]));
            }
            masks[mask as usize] = row[0].try_into().unwrap();
            println!("{:?},", &row[2..]);
        }
        println!("];");
    }
    println!("const MASKS:[u8;256]={masks:?};");
}
