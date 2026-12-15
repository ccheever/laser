mod k {
    include!(env!("LA_SLOT_BINDING"));
}

fn main() {
    let source = std::fs::read(std::env::args().nth(1).unwrap()).unwrap();
    let cells: Vec<u32> = source
        .chunks_exact(4)
        .map(|w| u32::from_le_bytes(w.try_into().unwrap()))
        .collect();
    let mut inputs = vec![];
    let mut expected = vec![];
    for row in cells.chunks_exact(10).filter(|r| r[0] < 100) {
        inputs.extend_from_slice(&row[..6]);
        expected.extend_from_slice(&row[6..]);
    }
    let mut actual = vec![0xdeadbeef; expected.len()];
    let count = k::la_slot_trace(&inputs, &mut actual, &mut [0; 721], &mut vec![0; 40960]).unwrap();
    assert_eq!(count as usize * 4, expected.len());
    for (i, (a, b)) in actual
        .chunks_exact(4)
        .zip(expected.chunks_exact(4))
        .enumerate()
    {
        assert_eq!(a, b, "typed slot at step {i}");
    }
    println!("{count}");
}
