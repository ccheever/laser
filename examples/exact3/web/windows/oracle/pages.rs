// Exercise the K page-key reader with the pinned core-regions library.
include!(env!("BINDINGS"));
use exact_core_regions::template::delivered::own;

fn main() {
    let mut state=0xd06e83d3u32;
    let mut random=||{state=state.wrapping_mul(1664525).wrapping_add(1013904223);state>>16};
    let mut accepted=0;
    let mut cases=0;
    for i in 0..1_000_000 {
        let mut body=Vec::new();
        for _ in 0..random()%8 {
            match random()%7 {
                0=>body.extend([10,(random()%3) as u8,0]),
                1=>body.extend([47,0,0]),
                2=>body.extend([33,random() as u8]),
                3=>body.extend([2,0,0,0,0]),
                4=>body.extend([1,random() as u8]),
                5=>body.extend([0,0,0,0,0,0,0,0,0]),
                _=>body.push((13+random()%29) as u8),
            }
        }
        if i%3==0{body.push((i%256) as u8);}
        if i%5!=0{body.push(40);}
        if i%9==0 && !body.is_empty(){body.truncate(random() as usize%body.len());}
        let expected=own(&body);
        let mask=ffi::web_window_lazy_policy(1,0,0,&[],&[0],&[],&[0],true,&body,&[0;4],32768).unwrap();
        assert_eq!(mask,if expected{7}else{0},"trial {i}, bytes {body:?}");
        accepted+=usize::from(expected);
        cases+=1;
    }
    println!("{cases} {accepted}");
}
