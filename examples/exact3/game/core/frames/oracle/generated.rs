use exact_game_core::{Owner,data::Writer};
#[allow(dead_code)]
mod k { include!(env!("FRAME_ABI")); }
fn next(seed:&mut u32)->u32 {
    *seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
    *seed
}
fn main() {
    let mut seed=0x9dc71e2a;
    let mut valid=0;
    let mut refused=0;
    let mut iterations=0;
    for i in 0..1_000_000 {
        let n=match i%10 {0=>0,1=>64,_=>(next(&mut seed)%65) as usize};
        let mut bytes=[0u8;64];
        for b in &mut bytes[..n] {
            *b=(next(&mut seed)>>24) as u8;
            if i%2==0 { *b &= 127; }
        }
        let name=&bytes[..n];
        let ordinal=match i%8 {0=>u32::MAX,1=>0,_=>next(&mut seed)};
        let at=(next(&mut seed)%4) as usize;
        let mut dst=[0x55;80];
        let mut expected=dst;
        let mut encoded=Writer::new();
        let text=std::str::from_utf8(name);
        let mut end=u32::MAX;
        if let Ok(s)=text {
            valid+=1;
            encoded.str(s);
            let stop=at+encoded.as_bytes().len();
            expected[at..stop].copy_from_slice(encoded.as_bytes());
            end=u32::try_from(stop).unwrap();
        } else { refused+=1; }
        let actual=k::gc_frames_name(&mut dst,u32::try_from(at).unwrap(),name).unwrap();
        assert_eq!((actual,dst),(end,expected),"name {i} {name:?}");
        dst.fill(0x55);
        let size=match i%5 {0=>at+n+7,1=>at+n+8,_=>80};
        if text.is_ok() && size>=at+n+8 {
            encoded.u32(ordinal);
            end+=4;
            expected[at..end as usize].copy_from_slice(encoded.as_bytes());
        } else {expected.fill(0x55); end=u32::MAX;}
        let actual=k::gc_frames_ordered(&mut dst[..size],u32::try_from(at).unwrap(),name,ordinal).unwrap();
        assert_eq!((actual,dst),(end,expected),"ordered {i} {name:?}");
        let mut key=if end==u32::MAX {name.to_vec()} else {dst[at..end as usize].to_vec()};
        match i%7 {
            0 if !key.is_empty()=>{key.pop();},
            1 if !key.is_empty()=>key[0]^=255,
            2=>key.push(255),
            _=>{}
        }
        let owner=Owner::Instance{scope:(0,0),key:key.as_slice().into()};
        let want=text.ok().and_then(|s|owner.ordered_ordinal(s)).map_or(0,|x|1u64<<32|u64::from(x));
        assert_eq!(k::gc_owner_ordered_ordinal(true,&key,name).unwrap(),want,"decode {i} {name:?} {key:?}");
        iterations+=1;
    }
    println!("{iterations} {valid} {refused}");
}
