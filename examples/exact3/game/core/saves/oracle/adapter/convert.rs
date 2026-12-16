
fn convert_flat(old:&Shape,now:&Shape,src:&[u8])->Option<Vec<u8>> {
    if !super::flat(old) || !super::flat(now) {return None}
    let mut saved=super::FlatLoan::new();
    let mut current=super::FlatLoan::new();
    saved.shape(old)?;
    current.shape(now)?;
    let mut retired=Vec::new();
    if let Shape::Record(r)=now {
        retired.extend(r.retired.0.iter().flat_map(|&t|[0,t]));
    }
    let mut dst=[0;64];
    let n=crate::ks::gc_saves_convert(saved.as_bytes(),current.as_bytes(),&retired,src,&mut dst).unwrap();
    (n!=u32::MAX).then(||dst[..n as usize].to_vec())
}
