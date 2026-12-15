fn observe(input:&[u32],answer:&[u32]){
    let mut r=[0;24];r[..input.len()].copy_from_slice(input);
    let mut d=[0;16];d[..answer.len()].copy_from_slice(answer);
    lb_native::record_packet(&r,&d);
}
