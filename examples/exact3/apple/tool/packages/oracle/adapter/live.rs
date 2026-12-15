pub fn live_symbols(map: &[u8]) -> Result<Vec<&[u8]>> {
    mod ledger_k {
        include!(concat!(env!("AT_WORK"), "/abi/packages.rs"));
    }
    let read = |dst: &mut [u8]| ledger_k::ffi::at_ledger_live_symbols(map, dst).unwrap();
    let required = read(&mut []);
    let mut data = vec![0; usize::try_from(-required).unwrap()];
    assert_eq!(read(&mut data), -required);
    match data[0] {
        0 => {
            let mut names = vec![];
            let mut spans = data[1..].chunks_exact(8);
            for span in &mut spans {
                let start = u32::from_le_bytes(span[..4].try_into().unwrap()) as usize;
                let length = u32::from_le_bytes(span[4..].try_into().unwrap()) as usize;
                names.push(&map[start..][..length]);
            }
            assert!(spans.remainder().is_empty());
            Ok(names)
        }
        1 => Err(std::str::from_utf8(&data[1..]).unwrap().to_owned().into()),
        _ => panic!("invalid ledger result"),
    }
}
