// Exercise the production f64 helpers before conversion to the public f32 pair.
include!(env!("MOTION_HELPERS"));
pub fn record() {
    let mut data=Vec::new();
    for y in [0.0f64,0.125,0.25,0.49,f64::from_bits(0.5f64.to_bits()-1)] {
        for n in [y,series(y,false),series(y,true)] {data.extend(n.to_le_bytes());}
    }
    super::emit("series",&data,data.len()/24);
    data.clear();
    for e in [946u64,947,948,949] {
        for bits in [0x123456789abcdu64,0x78123456789ab,0xfffffffffffff] {
            let q=f64::from_bits(e<<52|bits);
            for whole in [(1u64<<53)-1,(1u64<<63)+1023,u64::MAX-1024] {
                for part in [0.0f64,0.5,-1.] {
                    for n in [q.to_bits(),whole,part.to_bits(),turned(q,whole,part).to_bits()] {
                        data.extend(n.to_le_bytes());
                    }
                }
            }
        }
    }
    super::emit("turned",&data,data.len()/32);
}
