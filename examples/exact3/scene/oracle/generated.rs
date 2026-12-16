use super::{ffi,random};
use exact_scene::{motion::{self,WireStop,WireAnim,WireEasing},shadow::{self,ShadowLayer},exgl::{self,*}};

fn word(b:&mut Vec<u8>,n:u32){b.extend(n.to_le_bytes())}
fn bytes(b:&mut Vec<u8>,v:&[u8]){word(b,v.len() as u32);b.extend(v)}
include!(concat!(env!("TMPDIR"),"/pack.rs"));

fn check(input:&[u8],expected:Result<Vec<u8>,&str>,n:i64,dst:&[u8]){
    let result=if n>=0{Ok(&dst[..n as usize])}else{
        assert_ne!(n,-1,"insufficient destination for {input:?}");
        Err(std::str::from_utf8(&dst[..(-n-2) as usize]).unwrap())
    };
    assert_eq!(expected.as_deref().map_err(|s|*s),result,"input {input:?}");
}
fn damage(raw:&mut Vec<u8>,seed:&mut u32,i:usize){
    let pos=random(seed) as usize%raw.len();
    let byte=(i>>4) as u8;
    match i%16{
        0=>raw.truncate(pos),
        1=>raw.push(byte),
        2=>raw.insert(pos,byte),
        3..=6=>raw[pos]=byte,
        7=>raw[pos..].fill(byte),
        8=>raw.clear(),
        9=>raw.reverse(),
        _=>{}
    }
}
fn base(raw:&[u8],seed:&mut u32,i:usize)->String{
    let mut s=exgl::encode_base64(raw).into_bytes();
    if !s.is_empty(){
        let pos=random(seed) as usize%s.len();
        match i%13{
            0=>s[pos]=b'=',
            1=>s[pos]=b'!',
            2=>s[pos]=b'\n',
            3=>s.truncate(pos),
            4=>s.push(b'='),
            5=>s[pos]=(random(seed)%128) as u8,
            _=>{}
        }
    }
    String::from_utf8(s).unwrap()
}

pub fn run(){
    let mut seed=0x5cae101;
    let mut dst=[0u8;4096];
    let mut work=[0u8;4096];
    let mut count=0;
    let mut invalid_seed=0xbad501;
    let values=[-0.,0.,0.2,0.8,1.,2.,-1.,f32::NAN,f32::INFINITY,f32::NEG_INFINITY,f32::from_bits(1),f32::from_bits(1f32.to_bits()+1)];
    for i in 0..1_000_000usize{
        let text=["","\r\n","Ω","🌍","A\0B","ك"][i%6];
        let version=(i/6%3+1) as u16;
        let edge=|j:usize|values[(i/60+j)%values.len()];
        let glyph=ExglGlyph{gid:random(&mut seed) as u16,x:edge(0),y:edge(1),advance:edge(2),source_start:0,source_end:text.len() as u32};
        let run=ExglRun{face_index:i as u32,size_bits:edge(3).to_bits(),color_rgba:random(&mut seed),decorations:(i%4) as u8,glyphs:vec![glyph;i%4]};
        let line=ExglLine{origin_x:edge(4),origin_y:edge(5),baseline:edge(6),used:edge(7),height:edge(8),runs:vec![run;i%3]};
        let doc=ExglDocument{version,rtl:version>1 && i%2==1,source_text:if version==1{String::new()}else{text.into()},lines:vec![line;i%5%3]};
        let mut raw=match version{
            1=>{let mut b=vec![];exgl::encode_v1(&doc.lines,&mut b);b}
            2=>exgl::encode_v2(&doc),
            _=>exgl::encode_v3(&doc),
        };
        let input=document(&Ok(doc));
        let n=ffi::scene_encode_exgl(&input,&mut dst).unwrap();
        assert_eq!(raw.as_slice(),&dst[..n as usize],"EXGL document {input:?}");
        damage(&mut raw,&mut seed,i);
        let n=ffi::scene_decode_exgl(&raw,&mut dst).unwrap();
        assert_eq!(document(&exgl::decode_raw(&raw)),&dst[..n as usize],"EXGL raw {raw:?}");
        let s=base(&raw,&mut seed,i);
        let n=ffi::scene_decode_exgl64(s.as_bytes(),&mut work,&mut dst).unwrap();
        assert_eq!(document(&exgl::decode_base64(&s)),&dst[..n as usize],"EXGL base64 {s:?}");

        let layer=ShadowLayer{inset:i%2==0,offset_x:if i%2==0{edge(0)}else{f32::from_bits(random(&mut seed))},offset_y:edge(1),blur:edge(2),spread:edge(3),light_rgba:random(&mut seed),dark_rgba:i as u32};
        let xs=vec![layer;1+i%8];
        let mut raw=shadow::encode_bytes(&xs).unwrap();
        let packed=layers(&xs);
        let n=ffi::scene_encode_shadow(&packed,&mut dst).unwrap();
        assert_eq!(raw.as_slice(),&dst[..n as usize],"shadow {packed:?}");
        damage(&mut raw,&mut seed,i);
        let n=ffi::scene_decode_shadow(&raw,&mut dst).unwrap();
        check(&raw,shadow::decode_bytes(&raw).map(|xs|layers(&xs)),n,&dst);
        let s=base(&raw,&mut seed,i);
        let n=ffi::scene_effect_wire(s.as_bytes(),false,false,&mut work,&mut dst).unwrap();
        check(s.as_bytes(),shadow::decode_base64_wire(&s).map(|xs|layers(&xs)),n,&dst);

        let stop=WireStop{offset:0.,easing:(i&1==0).then_some(WireEasing::EaseInOut),
            opacity:(i&2==0).then_some(0.5),translate:(i&4==0).then_some([0.,1.,2.,3.]),
            scale:(i&8==0).then_some(1.),rotate:(i&16==0).then_some(2.),background:(i&32==0).then_some([0,i as u32])};
        let anim=WireAnim{name:format!("{text}{i}"),duration_ms:3.,delay_ms:-1.,iterations:1.,direction:(i%4) as u8,fill_mode:(i%4) as u8,
            infinite:i%2==0,paused:i%3==0,easing:if i%5==0{WireEasing::CubicBezier{x1:0.,y1:2.,x2:1.,y2:0.}}else{WireEasing::EaseOut},stops:vec![stop;(i/64)%2]};
        let mut raw=motion::encode_wire(std::slice::from_ref(&anim),&[]).unwrap();
        let mut sample=anim;
        let mut draw=||values[(random(&mut invalid_seed)>>8) as usize%values.len()];
        sample.stops=(0..1+i%3).map(|_|WireStop{
            offset:draw(),
            easing:Some(WireEasing::CubicBezier{x1:draw(),y1:draw(),x2:draw(),y2:draw()}),
            opacity:(i%4==0).then(&mut draw),
            translate:Some([draw(),draw(),draw(),draw()]),
            scale:Some(draw()),rotate:Some(draw()),background:stop.background
        }).collect();
        if i%13==0 { sample.easing=WireEasing::CubicBezier{x1:draw(),y1:draw(),x2:draw(),y2:draw()} }
        if i%7==0 { sample.duration_ms=draw() }
        if i%9==0 { sample.iterations=draw() }
        if i%11==0 { sample.delay_ms=draw() }
        let enter=std::slice::from_ref(&sample);
        let packed=anims(enter,&[]);
        let n=ffi::scene_motion(&packed,true,&mut dst).unwrap();
        check(&packed,motion::encode_wire(enter,&[]),n,&dst);
        let n=ffi::scene_effect_wire(&packed,true,true,&mut work,&mut dst).unwrap();
        check(&packed,motion::encode_base64_wire(enter,&[]).map(String::into_bytes),n,&dst);
        if i<2 {
            sample.name="a".repeat(65535+i);
            sample.stops.clear();
            sample.duration_ms=1.; sample.iterations=1.; sample.delay_ms=0.;
            let enter=std::slice::from_ref(&sample);
            let packed=anims(enter,&[]);
            let mut large=vec![0;packed.len()+128];
            let n=ffi::scene_motion(&packed,true,&mut large).unwrap();
            check(&packed,motion::encode_wire(enter,&[]),n,&large);
        }
        damage(&mut raw,&mut seed,i);
        let n=ffi::scene_motion(&raw,false,&mut dst).unwrap();
        check(&raw,motion::decode_wire(&raw).map(|(a,b)|anims(&a,&b)),n,&dst);
        let s=base(&raw,&mut seed,i);
        let n=ffi::scene_effect_wire(s.as_bytes(),true,false,&mut work,&mut dst).unwrap();
        check(s.as_bytes(),motion::decode_base64_wire(&s).map(|(a,b)|anims(&a,&b)),n,&dst);
        count+=1;
    }
    println!("{count} generated raw and base64 cases per EXGL, shadow and motion decoder and motion encoder matched");
}
