#[allow(dead_code)]
#[path = "../../../../../../rust/game/asset/tests/common/hostile.rs"]
mod hostile;
use exact_game_asset::{record, Catalogue, Refused};
fn code<T>(r:Result<T,Refused>)->u8 {
    r.err().map_or(0,|e|e.code()[1..].parse::<u32>().unwrap().checked_sub(819).unwrap() as u8)
}
fn check_bytes(tag:u8,b:&[u8]) {
    let answer=match tag {
        1=>code(record::picture(b)),
        2=>code(record::sound(b)),
        3=>code(Catalogue::read(b)),
        _=>unreachable!()
    };
    send("wire",&[&[tag,answer][..],b].concat());
}
fn fixtures(){
    use hostile::What;
    for c in hostile::cases() {
        check_bytes(match c.what {What::Picture=>1,What::Sound=>2,What::Catalogue=>3},&c.bytes);
    }
    let mut seed=0x8215u32;
    for (tag,b) in [(1,hostile::grid()),(1,hostile::paletted()),(1,hostile::named()),(2,hostile::stereo()),(3,hostile::catalogue())] {
        check_bytes(tag,&b);
        for _ in 0..10 {
            seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
            let mut changed=b.clone();
            changed[(seed as usize)%b.len()]^=1<<(seed>>29);
            check_bytes(tag,&changed);
        }
        if tag==1 {
            let p=record::picture(&b).unwrap();
            let mut rgba=vec![0;p.pixel_bytes()];
            p.pixels_into(&mut rgba).unwrap();
            send("pixel",&[&(b.len() as u32).to_le_bytes()[..],&b,&rgba].concat());
        }
    }
    let c=hostile::catalogue();
    let table=Catalogue::read(&c).unwrap();
    for h in [0,10,15,20,30,u64::MAX] {
        let mut cost=0;
        let found=table.find_counted(h,&mut cost).map_or(u64::MAX,|e|e.handle);
        send("lookup",&[&h.to_le_bytes()[..],&found.to_le_bytes(),&cost.to_le_bytes(),&c].concat());
    }
    for packed in [false,true] {
        for channels in [1,2] {
            let pcm=[1i16,-1,300,-300,i16::MIN,i16::MAX,-1,1,4,-3];
            let bytes=if packed{record::write_packed_sound(48000,channels,&pcm)}else{record::write_sound(48000,channels,&pcm)};
            let plain=pcm.into_iter().flat_map(i16::to_le_bytes).collect::<Vec<_>>();
            send("pcm",&[bytes.clone(),plain].concat());
            for i in 0..16 {
                let mut changed=bytes.clone();
                changed[i]^=128;
                check_bytes(2,&changed);
            }
        }
    }
}
