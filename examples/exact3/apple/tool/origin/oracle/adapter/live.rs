pub fn live_symbols(map:&[u8])->Result<Vec<&[u8]>>{
    use crate::build::origin_k as k;
    let mut result=vec![0;256];
    let mut n=k::at_ledger_live_symbols(map,&mut result).unwrap();
    if n<0{
        result.resize(u32::try_from(-n).unwrap() as usize,0);
        n=k::at_ledger_live_symbols(map,&mut result).unwrap();
    }
    result.truncate(usize::try_from(n).unwrap());
    match result[0] {
        0=>{
            let mut spans=result[1..].chunks_exact(8);
            let names=spans.by_ref().map(|row|{
                let a=u32::from_le_bytes(row[..4].try_into().unwrap()) as usize;
                let n=u32::from_le_bytes(row[4..].try_into().unwrap()) as usize;
                &map[a..a+n]
            }).collect();
            assert!(spans.remainder().is_empty());
            Ok(names)
        }
        1=>Err(String::from_utf8(result[1..].to_vec()).unwrap().into()),
        _=>unreachable!(),
    }
}
