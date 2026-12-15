pub(crate) fn trace(input:&[u32],answer:&[u32]){
    let mut v=[0;40];v[..input.len()].copy_from_slice(input);
    let mut d=[0;16];d[..answer.len()].copy_from_slice(answer);
    lb_native::record_packet(&v,&d);
}
pub(crate) fn pass(input:&[u32],ok:bool)->bool{trace(input,&[ok as u32]);ok}
pub(crate) fn advanced(input:&[u32],c:LayoutSum,p:MarginStrut,i:usize){
    trace(input,&[c.raw() as u32,(c.raw()>>32) as u32,w(p.positive),w(p.negative),i as u32]);
}
