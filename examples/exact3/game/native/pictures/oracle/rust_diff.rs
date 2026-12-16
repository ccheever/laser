mod original {include!(env!("TINY_PICTURE_SRC"));}
fn rust_diff(a:&[u8],b:&[u8],w:u32,h:u32)->ffi::GnpDiff{
    let mut r=ffi::GnpDiff::default();
    if let Ok(value)=original::differs(a,b,[w,h]){
        r.valid=true;
        if let Some(d)=value{
            r.count=d.pixels as u32;
            r.largest=d.largest.into();
            [r.left,r.top,r.right,r.bottom]=d.within;
            let ([x,y],a,z)=d.first;
            r.first=y*w+x;
            r.ours=u32::from_le_bytes(a);
            r.theirs=u32::from_le_bytes(z);
        }
    }
    r
}
