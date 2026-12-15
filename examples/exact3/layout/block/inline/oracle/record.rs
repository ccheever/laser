pub(super) fn trace(a:In,d:&[u32]){
    let mut v=[0;16];v[..d.len()].copy_from_slice(d);lb_native::record_packet(&a,&v)
}
