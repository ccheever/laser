// Construct the immutable Rust wiring from the K library. Never read
// the original crate. Check closure under all seven source operations.
include!("abi/production.rs");

fn main() {
    let words = ffi::cp_links_source_table(&mut []).unwrap();
    let mut data = vec![0u32; words as usize];
    assert_eq!(ffi::cp_links_source_table(&mut data).unwrap(), words);
    assert_eq!(data.len() % 18, 0);
    println!("{:?}", data.chunks_exact(18).collect::<Vec<_>>());
    for tabbed in [false, true] {
        let mut row = [0; 6];
        assert_eq!(ffi::cp_links_column_link(tabbed, &mut row).unwrap(), 0);
        println!("{row:?}");
    }
    for descriptions in [true, false] {
        let mut row = [1, 2, 3, 4, 5, 6, 7, 8, 9];
        assert_eq!(ffi::cp_links_region_edit(descriptions, !descriptions, 10, &mut row).unwrap(), 0);
        println!("{row:?}");
    }
}
