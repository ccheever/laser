include!(env!("ANDROID_BINDINGS"));

fn main() {
    let mut seed = 0x967f_32c1_u32;
    let mut next = || loop {
        seed ^= seed << 13;
        seed ^= seed >> 17;
        seed ^= seed << 5;
        let v = f32::from_bits(seed);
        if v.is_finite() { break v }
    };
    let mut diff = [0;2];
    let mut max = [0;2];
    for _ in 0..1_000_000 {
        let (x,y)=(next(),next());
        let k=[ffi::base_ceilf(x.to_bits()).unwrap(),ffi::base_hypotf(x.to_bits(),y.to_bits()).unwrap()];
        let oracle=[libm::ceilf(x).to_bits(),libm::hypotf(x,y).to_bits()];
        assert_eq!(k,oracle,"x={x:?} y={y:?}");
        let platform=[x.ceil().to_bits(),x.hypot(y).to_bits()];
        for i in 0..2 {
            if k[i]!=platform[i] {
                diff[i]+=1;
                max[i]=max[i].max(k[i].abs_diff(platform[i]));
            }
        }
    }
    println!("[[1000000,{},{}],[1000000,{},{}]]",diff[0],max[0],diff[1],max[1]);
}
