// Compare the player scratch-size path, realtime admission and both sound
// bank readers with the unmodified audio and player libraries.
use exact_game_audio::{self as audio, Audio, AudioCommand, AudioKind, Batch, VoiceKey, Samples, Source, Filter};
use exact_game_audio_player::{AudioRenderNode, HandoffError};
use exact_game_core::{Tick, data::DecodeError};
#[allow(dead_code)]
mod k { include!(concat!(env!("S"),"/audioabi/joined_audio.rs")); }

fn wire(src:&[u8])->bool {
    let mut h=[0;5];
    let mut rows=vec![0;k::ply_decode_words(src).unwrap() as usize];
    let r=k::ga_wire(src,&mut [],&mut rows,&mut h,0,0,0).unwrap();
    match audio::decode(src) {
        Ok(b)=>{
            assert_eq!(r.code,0,"{src:?}");
            assert_eq!(h,[b.history,b.rate.into(),b.hz.into(),b.first,b.commands.len() as u64],"{src:?}");
            let mut out=vec![0;32+112*b.commands.len()];
            let end=k::ga_wire(&[],&mut out,&mut rows[..b.commands.len()*32],&mut h,1,0,0).unwrap();
            assert_eq!(end.code,0,"{src:?}");
            assert_eq!(&out[..end.pos as usize],audio::encode(&b),"{src:?}");
            return true;
        }
        Err(DecodeError::End{at})=>assert_eq!((r.code,r.at as usize),(1,at),"{src:?}"),
        Err(DecodeError::Invalid{at,what})=>{
            let mut msg=[0;160];
            let n=k::ga_wire_reason(r.why,&mut msg).unwrap();
            assert_eq!((r.code,r.at as usize,&msg[..n as usize]),(2,at,what.as_bytes()),"{src:?}");
        }
        Err(DecodeError::UnknownVariant{ty,tag})=>assert_eq!((r.code,r.ty,r.tag),(5,ty,tag),"{src:?}"),
        Err(e)=>panic!("{src:?} {e:?}"),
    }
    assert_eq!(h[4],0,"{src:?}");
    false
}

fn bank(src:&[u8],plain:bool)->bool {
    let mut buses=[0;384];
    let mut sounds=[0;384];
    let mut info=[0;4];
    let code=k::ga_bank_decode(src,&mut buses,&mut sounds,0,plain,&mut info).unwrap();
    let expected=if plain {Audio::decode_plain(src)}else{Audio::decode(src)};
    match expected {
        Ok(b)=>{
            assert_eq!(code,0,"{src:?}");
            let mut dst=[0;512];
            let used=k::ga_bank_encode(&buses[..info[2] as usize],&sounds[..info[3] as usize],src,&mut dst).unwrap();
            assert_eq!(&dst[..used as usize],b.encode(),"{src:?}");
            true
        }
        Err(e)=>{
            let mut words=[0;10];
            let reason=k::ga_refused(code,&info,&mut words).unwrap();
            assert_ne!(reason,u32::MAX,"{src:?} {code} {e}");
            let mut text=[0;160];
            let n=k::ga_sound_reason(reason,&mut text).unwrap();
            let mut dst=[0;512];
            let used=k::ga_display(words[0] as _,&words[1..5],words[5] as _,&words[6..],&text[..n as usize],&mut dst).unwrap();
            assert_eq!(&dst[..used as usize],e.to_string().as_bytes(),"{src:?} plain={plain}");
            false
        }
    }
}
fn main(){
    let mut s=0x9b6dc34bu32;
    let mut counts=[0u32;5];
    let base=Audio::default().encode();
    let new_ring=||AudioRenderNode::new(base.clone(),60,2,false).unwrap().sender();
    let mut ring=new_ring();
    let mut q=k::ply_queue(32).unwrap();
    let mut meta=[0;96];
    let banks=[base.clone(),Audio::new().bus("µ\0\n").bus("drums").encode(),
        Audio::new().sound("a",Source::Samples(Samples::mono(48000,vec![-1,0,1]))).encode(),
        Audio::new().sound("b",Source::Samples(Samples::stereo(32000,vec![2,9]))).filter("b",Filter::low_pass(1400.)).encode()];
    for i in 0..1_000_000u32 {
        s=s.wrapping_mul(1664525).wrapping_add(1013904223);
        let j=s as usize;
        let mut b=Batch{rate:48000,hz:60,history:s.into(),first:i.into(),commands:vec![]};
        for c in 0..i%5 {
            let kind=match (s>>8).wrapping_add(c)%4 {
                0=>AudioKind::Silence,1=>AudioKind::History,2=>AudioKind::Stop{key:VoiceKey::Instance(s.into())},_=>AudioKind::Rebuild,
            };
            b.commands.push(AudioCommand::at(Tick((s as u64)+u64::from(c)),kind));
        }
        let mut v=audio::encode(&b);
        match i%16 {
            0=>v.truncate(j%v.len()),1=>v[0]=0,2=>v[12..16].fill(0),3=>v[16..20].fill(255),
            4=>v[28..32].copy_from_slice(&s.to_le_bytes()),5=>v.push(255),
            6|7=>{v.resize(128,0);v[28..32].copy_from_slice(&1u32.to_le_bytes());v[44]=(i>>4) as u8;},
            8 if v.len()>44=>v[40..44].copy_from_slice(&800u32.to_le_bytes()),
            9=>{let pos=(j>>6)%v.len();v[pos]^=(s>>24) as u8;},
            10 if i%4096==10=>{v.resize([65535,65536,65537][j%3],1);v[28..32].copy_from_slice(&(1024+(i/4096)%2).to_le_bytes());},
            _=>{}
        }
        counts[0]+=1;
        counts[1]+=wire(&v) as u32;
        if q.count==32 {ring=new_ring();q=k::ply_queue(32).unwrap();}
        let expected=match ring.try_push(i.into(),&v) {
            Ok(())=>0,Err(HandoffError::Empty)=>1,Err(HandoffError::Oversized{bytes,max})=>{
                assert_eq!((bytes,max),(v.len(),65536));2
            },Err(HandoffError::Full)=>3,
        };
        q=k::ply_post(&q,&mut meta,i.into(),&v).unwrap().queue;
        assert_eq!((q.status,q.count as usize,q.dropped),(expected,ring.len(),ring.dropped()),"{i} {v:?}");
        counts[2]+=(expected==0) as u32;
        let mut a=banks[(j>>12)%banks.len()].clone();
        match i%9 {
            0=>a.truncate(j%a.len()),1=>a.push(s as u8),2=>a[0..4].copy_from_slice(&s.to_le_bytes()),
            3|4=>{let pos=(j>>10)%a.len();a[pos]=(s>>24) as u8;},
            5=>{a=banks[2].clone();a[13]=(i/9) as u8;},
            6=>{a=banks[1].clone();a[8]=(i/9) as u8;},
            _=>{}
        }
        counts[3]+=bank(&a,false) as u32;
        counts[4]+=bank(&a,true) as u32;
    }
    println!("generated {} {} {} {} {}",counts[0],counts[1],counts[2],counts[3],counts[4]);
}
