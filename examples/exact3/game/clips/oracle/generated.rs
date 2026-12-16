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
    println!("{count} {success} {comparisons} {drafts} {ok} {dirs} {spaces}");
}
