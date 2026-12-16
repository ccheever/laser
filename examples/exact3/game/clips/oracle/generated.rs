// The Data reader consumes one record, leaving trailing bytes for its caller.
// Raw NaN payloads in the wire format are data and must survive a round trip.
use exact_game_core::data::{self, Data, Reader};
use exact_game_clips::Spring;
#[allow(unused,non_snake_case)]
mod k { include!(env!("LANE_ABI")); }

mod edges;
mod resident;
fn main(){
    let comparisons=edges::exercise();
    let (drafts,ok,dirs)=resident::compare();
    let spaces=resident::spaces();
    let mut seed=0x6d2b79f5u32;
    let mut count=0;
    let mut success=0;
    let mut raw=[0u8;40];
    for i in 0..1_000_000u32 {
        for word in raw.chunks_exact_mut(4) {
            seed^=seed<<13;
            seed^=seed>>17;
            seed^=seed<<5;
            word.copy_from_slice(&seed.to_le_bytes());
        }
        let n=match i%4 {0=>i as usize/4%36,1=>40,_=>36};
        let src=&raw[..n];
        let mut s=k::GcxSpring::default();
        let ok=k::gcx_spring_read(&mut s,src).unwrap();
        let expected=Spring::decode(&mut Reader::new(src));
        assert_eq!(expected.is_ok(),ok,"spring input {i} {src:02x?}");
        if let Ok(r)=expected {
            let mut out=[0u8;36];
            assert_eq!(k::gcx_spring_write(&s,&mut out).unwrap(),36);
            assert_eq!(out.as_slice(),data::encode(&r),"spring output {i} {src:02x?}");
            success+=1;
        }
        count+=1;
    }
    assert!(success>0 && success<count);
    let packed=packed_large();
    println!("{count} {success} {comparisons} {drafts} {ok} {dirs} {spaces} {packed}");
}

// Exercise the public packed ABI with real storage as well as the
// specialized long-run reader used in the three-arm suite.
fn packed_large() -> usize {
    use exact_game_clips::{curves,Key,Kind};
    let n=300_000usize;
    let mut words=vec![0u32;n*14];
    for (i,key) in words.chunks_exact_mut(14).enumerate() {
        key[0]=i as u32*7;
        key[1]=1;
        key[2]=(i as f32).to_bits();
    }
    let end=(n as u64-1)*7<<16;
    let mut count=0;
    for pos in [0,1,7<<16,(7<<16)+1,end/2,end-1,end,u64::MAX] {
        let (v,steps)=curves::sample(Kind::Number,n,|i|Key::linear(i as u32*7,i as f32),pos).unwrap();
        let r=k::gcx_curve_sample(Kind::Number as u32,&words,pos).unwrap();
        assert!(r.ok,"packed sampler refused at {pos}");
        assert_eq!(r.steps,steps);
        assert_eq!([r.x,r.y,r.z,r.w].map(f32::to_bits),v.map(f32::to_bits),"position {pos}");
        count+=1;
    }
    count
}
