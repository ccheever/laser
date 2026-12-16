fn reduce_codes(mode:u32,data:&[u8],roots:&[u64],derives:&[u64],rows:&[u32],args:&[u64],pages:&[u64],slots:&[u8],first:&str)->(usize,Vec<u8>){
    let mut ends=vec![0;rows.len()/7];
    let mut capacity=64;
    loop {
        let mut ranges=vec![0;capacity];
        let mut stack=vec![0;capacity];
        let mut ops=vec![0;capacity];
        let mut dst=vec![0;capacity];
        let n=lower_abi::web_lower_walk(mode,data,roots,derives,rows,args,pages,slots,first.as_bytes(),
            &mut ranges,&mut ends,&mut stack,&mut ops,&mut dst).unwrap();
        if n == -1 {capacity=crate::lowering::grow_slice(capacity); continue}
        let count=usize::try_from(n).unwrap();
        dst.truncate(count);
        return (count,dst)
    }
}
