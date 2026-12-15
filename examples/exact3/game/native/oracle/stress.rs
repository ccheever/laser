fn main() {
    for (w,h) in [(64,255),(64,254),(64,256),(16384,1),(16384,3)] {
        let pix:Vec<_>=(0..4*w*h).map(|i|(i*67)as u8).collect();
        for flip in [false,true]{
            let expected=png(&pix,[w,h],flip);
            let mut dst=vec![0xa5;expected.len()];
            assert_eq!(native::gn_held_png(&pix,w,h,flip,&mut dst).unwrap(),dst.len() as u64);
            assert_eq!(dst,expected,"{w}x{h} flipped={flip}");
        }
    }
    let mut state=81663u32;
    let mut buf=[0u8;128];
    for i in 0..1_000_000 {
        let mut next=||{
            state=state.wrapping_mul(1664525).wrapping_add(1013904223);
            state
        };
        let n=(next()%129) as usize;
        buf[..9].copy_from_slice(KEPT);
        for at in [9,17] {
            let len=(next()%64) as u64;
            buf[at..at+8].copy_from_slice(&len.to_le_bytes());
        }
        let at=(next()%128)as usize;
        buf[at]=next() as u8;
        let bytes=&buf[..n];
        let mut ends=[0;3];
        let k=native::gn_parts(bytes,&mut ends).unwrap();
        match kept_parts(bytes) {
            Ok((s,p))=>{
                assert_eq!(k,0,"{i} {bytes:?}");
                let [a,b,c]=ends.map(|e|e as usize);
                assert_eq!((&bytes[a..b],&bytes[b..c]),(s,p),"{i} {bytes:?}");
            }
            Err(e)=>assert_eq!(k,if e.contains("another format"){1}else{2},"{i} {bytes:?}"),
        }
    }
    println!("1000000 envelopes, 10 PNGs");
}
