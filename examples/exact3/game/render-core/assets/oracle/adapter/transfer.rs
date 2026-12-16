// K returns ranges against the original producer loan. Split at the ABI
// limit without allocating or copying a whole mip chain into scratch.
fn transfer(w: &LayerWrite, fmt: Format, cols: u32, base: usize, n: u32,
            upload: bool, first: bool, src: &[u8], dst: &mut [u8]) {
    let (retained,packed) = if upload { (src.len(),dst.len()) } else { (dst.len(),src.len()) };
    let mut prior=0;
    while prior < n {
        let a=k::rc_assets_window(w,fmt as u32,cols,base as u64,n,prior,first,
                                  retained as u64,packed as u64).unwrap();
        assert!(a.next>prior && a.next<=n);
        let pixels=a.base as usize..a.base as usize+a.span as usize;
        let bytes=a.offset as usize..a.offset as usize+a.bytes as usize;
        let (from,to)=if upload { (pixels,bytes) } else { (bytes,pixels) };
        let local=LayerWrite{x:0,y:0,row:0,..*w};
        assert!(k::rc_layers_write(&local,fmt as u32,a.cols,0,a.rows,upload,first,
                                   &src[from],&mut dst[to]).unwrap());
        prior=a.next;
    }
}

// K returns the wrapped word. On rollover only, use this target's
// arithmetic setting to deliver the same panic as the Rust renderer.
fn publish_epoch(epoch: &mut u64, next:u64) {
    if next < *epoch {
        let _ = *epoch + 1;
    }
    *epoch=next;
}

// str is already validated by the caller. Compare bytes in ABI-sized loans.
fn same_name(a:&str,b:&str)->bool {
    let mut left=a.as_bytes().chunks(u32::MAX as usize);
    let mut right=b.as_bytes().chunks(u32::MAX as usize);
    loop {
        let (x,y)=(left.next(),right.next());
        if !k::rc_assets_name(x.unwrap_or_default(),y.unwrap_or_default()).unwrap(){return false;}
        if x.unwrap_or_default().len() < u32::MAX as usize {return true;}
    }
}
