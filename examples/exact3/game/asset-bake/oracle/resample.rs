use exact_game_core::math;
use crate::hex;
pub fn harvest(){
    let mut state=0x42baddadu32;
    for srgb in [false,true] {
        let linear=lookup(srgb);
        for (w,h,size) in [(3,7,4),(1,1,4),(4,3,8),(8,8,4),(7,1,1)] {
            let pixels=(0..w*h*4).map(|_|{
                state=state.wrapping_mul(1664525).wrapping_add(1013904223);
                (state>>24) as u8
            }).collect::<Vec<_>>();
            let answer=resample(&pixels,[w,h],size,&linear);
            println!("resample {w} {h} {size} {srgb} {} {}",hex(&pixels),hex(&answer));
        }
    }
}
