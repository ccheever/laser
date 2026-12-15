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
