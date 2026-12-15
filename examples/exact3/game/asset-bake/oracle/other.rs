use crate::{hex,encode::wav};
use exact_game_asset_bake::{nearest, facts::wav_facts, settings::{manifest,PictureEncodings}, layout::{Item,place}, Seed, Seeds};

fn words(s:&[u32])->String {
    hex(&s.iter().flat_map(|v| v.to_le_bytes()).collect::<Vec<_>>())
}

fn facts(input:&[u8]) {
    let f=wav_facts(input).unwrap();
    let answer=[f.rate,f.channels.into(),f.frames as u32,0,f.duration_seconds.to_bits(),
        f.peak.to_bits(),f.full_scale_samples as u32,f.loop_seam_delta.to_bits()];
    println!("facts {} {}",hex(input),words(&answer));
}

fn near(word:&str,names:&[&str]) {
    let result=nearest(word,names.iter().copied());
    let idx=result.map_or(0,|x|names.iter().position(|&n|x==n).unwrap()+1);
    let mut offsets=vec![0];
    let mut text=String::new();
    for name in names {text.push_str(name);offsets.push(text.len() as u32);}
    println!("near {idx} {} {} {}",hex(word.as_bytes()),hex(text.as_bytes()),words(&offsets));
}

fn resolved(value:PictureEncodings) {
    let tags=match &value {
        PictureEncodings::Rgba8=>vec![0],
        PictureEncodings::Single(v)=>vec![*v as u8],
        PictureEncodings::Variants(list)=>list.iter().map(|v|*v as u8).collect(),
    };
    let result:Vec<_>=value.resolved().iter().map(|v|*v as u8).collect();
    println!("resolved {} {}",hex(&tags),hex(&result));
}

pub fn harvest() {
    near("b", &["z","a","a"]);
    near("tile", &["tiles","file"]);
    near("色🦊", &["🦊色","青色","色🦊"]);
    near("é", &["e","e\u{301}","a"]);
    near("", &["abc",""]);
    near("toolong", &[]);
    near("abcdefghi", &["abc","abcdef","abcde"]);
    near("abcdefgh", &["abcde","abcd"]);
    near("abc", &["cc","ddd","abc"]);
    near("gridz", &exact_game_asset_bake::settings::SETTINGS);
    near("lmit", &exact_game_asset_bake::settings::MANIFEST);
    facts(&make_pcm16_wav(48000,&[i16::MIN,0,16000,i16::MAX]));
    facts(&wav(1,2,44100,8,&[11,128,100,96,0,255]));
    facts(&wav(1,1,1,16,&[0,0]));
    facts(&wav(3,1,1234,32,&0.5f32.to_le_bytes()));
    for s in ["", "pictures rgba8", "pictures bc7", "pictures bc7 astc8x8 astc4x4",
              "pictures astc8x8 astc4x4 bc7 rgba8","pictures astc4x4 rgba8 astc4x4"] {
        resolved(manifest(s).unwrap().model_pictures);
    }
    resolved(PictureEncodings::Variants(vec![]));
    if let PictureEncodings::Variants(mut list)=manifest("pictures bc7 astc4x4").unwrap().model_pictures {
        list.extend_from_within(..);
        resolved(PictureEncodings::Variants(list));
    }
    let mut state=0x734af710u32;
    for n in 0..=18 {
        let mut next=||{state=state.wrapping_mul(1664525).wrapping_add(1013904223); state>>24};
        let items:Vec<_>=(0..n).map(|_|Item{group:next()as usize%3,class:next()as usize%2,
            size:[1+next()%4,1+next()%4],handle:(next()as u64)<<56}).collect();
        let bytes:Vec<_>=items.iter().flat_map(|v|[v.group as u64,v.class as u64,v.size[0] as u64,
            v.size[1] as u64,v.handle]).flat_map(|v|v.to_le_bytes()).collect();
        for share in [false,true] {
            let seeds=if share{Seeds::seeded(Seed::GroupsShareLayers)}else{Seeds::default()};
            let (coords,used)=place(&items,5,3,seeds);
            let output:Vec<u32>=coords.iter().flat_map(|(l,[x,y])|[*l,*x,*y]).collect();
            println!("place {share} {} {} {}",hex(&bytes),words(&output),words(used.as_flattened()));
        }
    }
}

pub fn refusals(){
    use exact_game_asset_bake::{Refusal,Fault};
    for (file,line,id,message,nearest,fix) in [
        ("",0,"A-memory","out of memory",None,"reduce the size"),
        ("src/日.png",u32::MAX,"A-setting","bad filter",Some("smooth"),"write `smooth`"),
        ("assets",13,"A-missing","",Some(""),"write ``"),
        ("a:b",7,"A-kind","not a picture\nline two",None,""),
    ]{
        let f=Fault{id,message:message.into(),nearest:nearest.map(String::from),fix:fix.into()};
        let result=Refusal{file:file.into(),line,fault:f}.to_string();
        println!("refusal {line} {} {} {} {} {} {} {}",nearest.is_some(),hex(file.as_bytes()),hex(id.as_bytes()),
            hex(message.as_bytes()),hex(nearest.unwrap_or("").as_bytes()),hex(fix.as_bytes()),hex(result.as_bytes()));
    }
}
