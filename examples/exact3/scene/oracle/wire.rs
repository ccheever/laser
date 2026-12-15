use super::{word,bytes,random};
use std::io::Write;
use std::fs::OpenOptions;

fn record(tag:u8,input:&[u8],result:Result<Vec<u8>,&str>) {
    let mut f=OpenOptions::new().append(true).create(true).open("wire.bin").unwrap();
    f.write_all(&[tag]).unwrap();
    bytes(&mut f,input);
    match result {
        Ok(v)=>{word(&mut f,0);bytes(&mut f,&v);}
        Err(e)=>{word(&mut f,1);bytes(&mut f,e.as_bytes());}
    }
}
mod shadows {
    use super::*;
    use exact_scene::shadow::{self,ShadowLayer};
    include!(concat!(env!("TMPDIR"),"/shadow_cases.rs"));
    fn layers(xs:&[ShadowLayer])->Vec<u8> {
        let mut v=vec![];
        for x in xs {
            for n in [x.inset as u32,x.offset_x.to_bits(),x.offset_y.to_bits(),x.blur.to_bits(),x.spread.to_bits(),x.light_rgba,x.dark_rgba] {word(&mut v,n)}
        }
        v
    }
    fn encode_bytes(xs:&[ShadowLayer])->Result<Vec<u8>,&'static str>{
        let r=shadow::encode_bytes(xs);record(0,&layers(xs),r.clone());r
    }
    fn encode_base64_wire(xs:&[ShadowLayer])->Result<String,&'static str>{
        let r=shadow::encode_base64_wire(xs);record(1,&layers(xs),r.clone().map(String::into_bytes));r
    }
    fn decode_bytes(v:&[u8])->Result<Vec<ShadowLayer>,&'static str>{
        let r=shadow::decode_bytes(v);record(2,v,r.as_ref().map(|xs|layers(xs)).map_err(|s|*s));r
    }
    fn decode_base64_wire(v:&str)->Result<Vec<ShadowLayer>,&'static str>{
        let r=shadow::decode_base64_wire(v);record(3,v.as_bytes(),r.as_ref().map(|xs|layers(xs)).map_err(|s|*s));r
    }
    pub fn harvest() {
        run();
        let mut seed=12;
        for i in 1..=8 {
            let layer=ShadowLayer{offset_x:f32::NAN,offset_y:-0.,blur:if i==1 {-0.} else {-2.},spread:f32::INFINITY,light_rgba:random(&mut seed),..Default::default()};
            let mut raw=encode_bytes(&vec![layer;i]).unwrap();
            let _=decode_bytes(&raw);
            raw[15..19].copy_from_slice(&(-2f32).to_le_bytes());
            let _=decode_bytes(&raw);
            let _=decode_bytes(&raw[..raw.len()-1]);
        }
        for s in ["AA=A","AAAAAA==","Aa!!","AB==","AAA="] {let _=decode_base64_wire(s);}
    }
}
mod motions {
    use super::*;
    use exact_scene::motion::{self,WireAnim,WireEasing,WireStop};
    include!(concat!(env!("TMPDIR"),"/motion_cases.rs"));
    fn easing(v:&mut Vec<u8>,e:WireEasing) {
        use WireEasing::*;
        match e {
            Linear=>word(v,0), Ease=>word(v,1), EaseIn=>word(v,2), EaseOut=>word(v,3), EaseInOut=>word(v,4),
            CubicBezier{x1,y1,x2,y2}=>{word(v,5);for f in [x1,y1,x2,y2]{word(v,f.to_bits())}}
        }
    }
    fn anims(enter:&[WireAnim],exit:&[WireAnim])->Vec<u8> {
        let mut v=vec![];
        word(&mut v,enter.len() as u32);word(&mut v,exit.len() as u32);
        for a in enter.iter().chain(exit) {
            bytes(&mut v,a.name.as_bytes());
            for n in [a.duration_ms.to_bits(),a.delay_ms.to_bits(),a.iterations.to_bits(),a.direction.into(),a.fill_mode.into(),a.infinite as u32|((a.paused as u32)<<1)] {word(&mut v,n)}
            easing(&mut v,a.easing);
            word(&mut v,a.stops.len() as u32);
            for s in &a.stops {
                word(&mut v,s.offset.to_bits());
                word(&mut v,s.easing.is_some() as u32);
                if let Some(e)=s.easing {easing(&mut v,e)}
                let mut mask=0;
                for (i,present) in [s.opacity.is_some(),s.translate.is_some(),s.scale.is_some(),s.rotate.is_some(),s.background.is_some()].into_iter().enumerate() {
                    if present {mask|=1<<i}
                }
                word(&mut v,mask);
                for f in s.opacity.into_iter().chain(s.translate.into_iter().flatten()).chain(s.scale).chain(s.rotate) {word(&mut v,f.to_bits())}
                for n in s.background.into_iter().flatten() {word(&mut v,n)}
            }
        }
        v
    }
    type Pair=Result<(Vec<WireAnim>,Vec<WireAnim>),&'static str>;
    fn encode_wire(a:&[WireAnim],b:&[WireAnim])->Result<Vec<u8>,&'static str>{
        let r=motion::encode_wire(a,b);record(4,&anims(a,b),r.clone());r
    }
    fn encode_base64_wire(a:&[WireAnim],b:&[WireAnim])->Result<String,&'static str>{
        let r=motion::encode_base64_wire(a,b);record(5,&anims(a,b),r.clone().map(String::into_bytes));r
    }
    fn decode_wire(v:&[u8])->Pair {
        let r=motion::decode_wire(v);record(6,v,r.as_ref().map(|(a,b)|anims(a,b)).map_err(|e|*e));r
    }
    fn decode_base64_wire(v:&str)->Pair {
        let r=motion::decode_base64_wire(v);record(7,v.as_bytes(),r.as_ref().map(|(a,b)|anims(a,b)).map_err(|e|*e));r
    }
    pub fn harvest() {
        run();
        let mut seed=765;
        let x=WireAnim{name:"a🌸".into(),duration_ms:1.,delay_ms:0.,iterations:6.,infinite:true,paused:true,direction:1,fill_mode:0,easing:WireEasing::EaseOut,stops:vec![]};
        let stop=|offset,easing|WireStop{offset,easing,opacity:None,translate:None,scale:None,rotate:None,background:None};
        let curve=|x1|Some(WireEasing::CubicBezier{x1,y1:0.,x2:0.5,y2:1.});
        for stops in [vec![stop(2.,curve(2.))],vec![stop(0.8,None),stop(0.2,curve(f32::NAN))]] {
            let bad=WireAnim{stops,..x.clone()};
            encode_wire(std::slice::from_ref(&bad),&[]).unwrap_err();
            encode_base64_wire(&[bad],&[]).unwrap_err();
        }
        let good=WireAnim{iterations:-0.,infinite:false,stops:vec![stop(-0.,None),stop(0.,None)],..x.clone()};
        let signed=encode_wire(&[good],&[]).unwrap();
        decode_wire(&signed).unwrap();
        for (index,value) in [(signed.len()-2,2),(signed.len()-1,32),(signed.len()-1,31),(9,255)] {
            let mut buf=signed.clone();
            buf[index]=value;
            let _=decode_wire(&buf);
        }
        for count in [8,9] {
            let _=encode_wire(&[],&vec![x.clone();count]);
            let _=decode_wire(&[69,88,75,65,1,0,count as u8]);
        }
        let raw=encode_wire(&[],&[x]).unwrap();
        let _=decode_wire(&raw);
        for i in 0..raw.len() {
            if i%4==0 {let _=decode_wire(&raw[..i]);}
            let mut sample=raw.clone();
            sample[i]^=random(&mut seed) as u8;
            let _=decode_wire(&sample);
        }
    }
}
pub fn harvest() {
    std::fs::write("wire.bin",[]).unwrap();
    shadows::harvest();
    motions::harvest();
}
