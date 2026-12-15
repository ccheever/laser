fn partition_parts(account:bool, parts:&[&str])->u128 {
    let (mut lo,mut hi)=(0u64,0u64);
    for (part,s) in parts.iter().enumerate() {
        let mut at=0;
        loop {
            let limit=(at+65536).min(s.len());
            let loan=&s.as_bytes()[at..limit];
            let limb=|upper| CALL;
            (lo,hi)=(limb(false),limb(true));
            at=limit;
            if at==s.len(){break;}
        }
    }
    (u128::from(hi)<<64)|u128::from(lo)
}

// Publication hashes an unframed Unix leaf with the same prime.
// Borrow bounded blocks from the iterator without assuming UTF-8.
fn name_hash(bytes:impl IntoIterator<Item=u8>)->u128 {
    const OFFSET:u128=0x6c62_272e_07bb_0142_62b8_2175_6295_c58d;
    let (mut lo,mut hi)=(OFFSET as u64,(OFFSET>>64) as u64);
    let mut iter=bytes.into_iter().peekable();
    let mut block=[0u8;256];
    loop {
        let mut n=0;
        for byte in iter.by_ref().take(block.len()) {
            block[n]=byte;
            n+=1;
        }
        let limb=|upper| crate::fh_calls::fh_partition_segment(
            false,false,false,n as u64,&block[..n],lo,hi,upper);
        (lo,hi)=(limb(false),limb(true));
        if iter.peek().is_none(){break;}
    }
    (u128::from(hi)<<64)|u128::from(lo)
}
