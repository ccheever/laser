fn publish(digest:&str,recipe:&str,text:&[u8],strings:&[u32],candidates:&[u32],derives:u32,slots:&[u8],routed:bool)->(Vec<u8>,Vec<u32>){
    let count=candidates.len()/5;
    let mut size=1024usize;
    let mut index=vec![0;6+6*count];
    let mut scratch=vec![0;strings.len()/2+8*count];
    let mut kept=vec![0;slots.len()/2];
    loop {
        let mut dst=vec![0;(size+count*64).min(u32::MAX as usize)];
        let n=lower_abi::web_lower_publish(digest.as_bytes(),recipe.as_bytes(),text,strings,candidates,derives,slots,routed,
            &mut vec![0;(size*4).min(u32::MAX as usize)],&mut vec![0;size],&mut scratch,&mut vec![0;(text.len()+size).min(u32::MAX as usize)],
            &mut vec![0;(strings.len()+size).min(u32::MAX as usize)],&mut vec![0;(text.len()+size).min(u32::MAX as usize)],&mut vec![0;size],&mut kept,&mut dst,&mut index).unwrap();
        if n == -1 {size=crate::lowering::grow_slice(size);continue}
        dst.truncate(usize::try_from(n).unwrap());
        return (dst,index)
    }
}
