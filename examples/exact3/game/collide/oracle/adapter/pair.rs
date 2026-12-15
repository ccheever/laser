pub(crate) fn pack(s:&Placed)->[u64;17] {
    let mut buf=[0;17];
    buf[1]=s.radius.to_bits();
    let mut set=|i:usize,v:W|buf[i..i+3].copy_from_slice(&[v.x.to_bits(),v.y.to_bits(),v.z.to_bits()]);
    buf[0]=match s.core {
        Core::Point(p)=>{set(2,p);0},
        Core::Segment(p,q)=>{set(2,p);set(5,q);1},
        Core::Box{c,axes,half}=>{set(2,c);set(5,axes[0]);set(8,axes[1]);set(11,axes[2]);set(14,half);2},
        Core::Triangle(t,_)=>{set(2,t[0]);set(5,t[1]);set(8,t[2]);3}
    };
    buf
}
fn pair_k(a:&Placed,b:&Placed,m:W,steps:u32,op:u32,dst:&mut [u64;8])->u32 {
    let rc=port_ffi::co_pair(&pack(a),&pack(b),&[m.x,m.y,m.z].map(f64::to_bits),seeds(a,b),steps,op,dst).unwrap();
    if rc==318 {crate::refusal::triangles()}
    assert!(rc<=3);
    rc
}
