// Construct the immutable Rust wiring from the K library. Never read
// the original crate. Check closure under all seven source operations.
include!("abi/production.rs");

fn source(preset: u32, operations: &[u8]) -> [u32; 11] {
    let mut row = [0; 11];
    assert_eq!(ffi::cp_links_sources(preset, operations, &mut row).unwrap(), 0);
    row
}

fn main() {
    let mut rows = Vec::new();
    let mut inputs = Vec::new();
    for preset in 0..5 {
        for bits in 0u32..128 {
            let ops: Vec<u8> = (0..7).filter(|i| bits & (1 << i) != 0).collect();
            rows.push(source(preset, &ops));
            inputs.push((preset, ops));
        }
    }
    let mut transitions = Vec::new();
    for (preset, mut ops) in inputs {
        let mut next = [0u16; 7];
        for (i, slot) in next.iter_mut().enumerate() {
            ops.push(i as u8);
            let v = source(preset, &ops);
            *slot = rows.iter().position(|r| r == &v).unwrap() as u16;
            ops.pop();
        }
        transitions.push(next);
    }
    println!("const SOURCE_ROWS: [[u32; 11]; 640] = {rows:?};");
    println!("const SOURCE_NEXT: [[u16; 7]; 640] = {transitions:?};");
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
