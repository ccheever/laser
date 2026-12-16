// The ordinary formatter emits the complete envelope around a placeholder.
// K inserts each part of the borrowed field, including embedded NULs.
fn expand_field(pattern:&[u8],field:&[u8])->Vec<u8>{
    let mut dst=vec![0;pattern.len()-1+field.len()];
    let mut at=0;
    let parts=field.chunks(4096);
    let count=parts.len();
    for (i,part) in parts.enumerate(){
        let end=dst.len().min(at+4096+pattern.len());
        let n=k::gb_chunk(pattern,part,i==0,i+1==count,&mut dst[at..end]).unwrap();
        at+=n as usize;
    }
    assert_eq!(at,dst.len());
    dst
}
