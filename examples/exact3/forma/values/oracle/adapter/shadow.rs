pub(crate) fn split(text:&str)->Vec<&str>{
    let mut rows=vec![0;64];
    loop {
        let n=laser_forma::forma_shadow_split(text.as_bytes(),&mut rows).unwrap();
        if n==u32::MAX {rows.resize(rows.len()*2,0);continue}
        return rows[..n as usize].chunks_exact(8).map(|pair|{
            let a=u32::from_le_bytes(pair[..4].try_into().unwrap()) as usize;
            let b=u32::from_le_bytes(pair[4..].try_into().unwrap()) as usize;
            &text[a..b]
        }).collect();
    }
}
