// Public Rust reference and the same K bindings used in integrated tests.
use exact_game_core::{Identity, Tick};
use exact_game_foresight::*;
mod port_ffi { include!(concat!(env!("S"), "/abi/port.rs")); }
mod k {
    use super::{Identity, Tick, PlayableMoment, MomentRefusal, MAX_MOMENT_BYTES, port_ffi};
    include!("adapter/moment.rs");
    pub fn streamed_decode(p:&[u8],id:Option<Identity>)->Result<PlayableMoment,MomentRefusal> {
        Ok(scan_windows(p,None,id,&mut Vec::new())?.unwrap())
    }
    pub fn streamed_inject(p:&[u8],m:&PlayableMoment)->Result<Vec<u8>,MomentRefusal> {
        let mut output=Vec::new();
        scan_windows(p,Some(m),None,&mut output)?;
        Ok(output)
    }
}
include!(concat!(env!("S"),"/crc.rs"));

const SEED: u64 = 0xe3a5_1c00_773b_42d1;
const SIG: &[u8] = b"\x89PNG\r\n\x1a\n";
fn next(s: &mut u64) -> u64 {
    *s ^= *s << 13;
    *s ^= *s >> 7;
    *s ^= *s << 17;
    *s
}
fn chunk(p: &mut Vec<u8>, tag: &[u8;4], data: &[u8]) {
    p.extend(u32::try_from(data.len()).unwrap().to_be_bytes());
    p.extend(tag);
    p.extend(data);
    p.extend(crc32(&[tag,data]).to_be_bytes());
}
fn compose(i: usize, s: &mut u64, m: &PlayableMoment) -> Vec<u8> {
    let mut p = SIG.to_vec();
    let mut payload = b"EX3M\0\x01".to_vec();
    payload.extend(m.identity.logic.to_be_bytes());
    payload.extend(m.identity.content.to_be_bytes());
    payload.extend(m.tick.0.to_be_bytes());
    payload.extend(u32::try_from(m.save_bytes.len()).unwrap().to_be_bytes());
    payload.extend(&m.save_bytes);
    let mode=i%32;
    match mode {
        0 => payload[0] ^= 1,
        1 => payload[4] = 255,
        2 => payload[33] ^= 1,
        3 => payload.truncate((next(s)%34) as usize),
        4 => payload[30..34].fill(255),
        5 => payload.push(0),
        _ => {}
    }
    if i==6 || i==7 { payload.resize(MAX_MOMENT_BYTES+(i-6),0); }
    if mode!=8 { chunk(&mut p,b"IHDR",&[0;13]); }
    for _ in 0..next(s)%4 {
        let tag=next(s).to_be_bytes();
        chunk(&mut p,tag[..4].try_into().unwrap(),&m.save_bytes);
    }
    if mode==9 { chunk(&mut p,b"IEND",b""); }
    if mode!=10 { chunk(&mut p,b"exAc",&payload); }
    if mode==11 { chunk(&mut p,b"exAc",b""); }
    if mode==12 { chunk(&mut p,b"exAc",&payload); }
    if mode==13 { chunk(&mut p,b"IDAT",&m.save_bytes); }
    if mode!=14 { chunk(&mut p,b"IEND",b""); }
    let pos=(next(s) as usize)%p.len();
    match mode {
        15 => p[0]^=1,
        16 => p[8..12].fill(255),
        17 => p.truncate(pos),
        18 => p.push(0xff),
        19 => p.truncate(i%9),
        20 => p[29]^=1,
        21 => p.clear(),
        22 => p.truncate(p.len()-1),
        23..=26 => p[pos]^=1u8<<(next(s)%8),
        27 => p.extend(next(s).to_be_bytes()),
        28 => p=m.save_bytes.clone(),
        _ => {}
    }
    p
}

fn main() {
    let mut s=SEED;
    let mut counts=[0usize;5];
    let mut ok=[0usize;5];
    // Compare the complete compressed representation, not only inflated pixels.
    let mut large=0usize;
    let mut edges=SEED;
    for (w,h) in [(0,65534),(0,65535),(0,65536),(16385,1),(1,16385),(127,129),(128,128)]
        .into_iter().chain((0..500).map(|_| ((next(&mut edges)%300+1) as u32,(next(&mut edges)%300+1) as u32))) {
        let rgba:Vec<_>=(0..4*w*h).map(|j| (j.wrapping_mul(73)>>3) as u8).collect();
        let m=PlayableMoment{identity:Identity::default(),tick:Tick(5),save_bytes:Vec::new()};
        let reference=encode_playable_png(w,h,&rgba,&m).unwrap();
        let actual=k::encode_playable_png(w,h,&rgba,&m).unwrap();
        if actual!=reference {
            let offset=actual.iter().zip(&reference).position(|(a,b)|a!=b);
            panic!("PNG case {large} seed={SEED:#x} {w}x{h} first difference {offset:?}, lengths {} {}",actual.len(),reference.len());
        }
        assert_eq!(k::decode_playable_png(&actual,Some(m.identity)),decode_playable_png(&reference,Some(m.identity)));
        assert_eq!(k::inject_moment_into_png(&actual,&m),inject_moment_into_png(&reference,&m));
        large+=1;
    }
    for i in 0..1_000_000 {
        let before=s;
        let id=Identity {logic:next(&mut s),content:next(&mut s)};
        let check=match i%5 {
            0 => None, 1 => Some(Identity{logic:id.logic^1,..id}),
            2 => Some(Identity{content:id.content^1,..id}), _ => Some(id)
        };
        let size=match i {
            0 => 0, 1 => MAX_MOMENT_BYTES-34, 2 => MAX_MOMENT_BYTES-33,
            _ => (next(&mut s)%48) as usize
        };
        let m=PlayableMoment{identity:id,tick:Tick(next(&mut s)),
            save_bytes:(0..size).map(|_|next(&mut s).to_le_bytes()[0]).collect()};
        let png=compose(i,&mut s,&m);
        let w=(next(&mut s)%4) as u32;
        let h=(next(&mut s)%4) as u32;
        let rgba=vec![s.to_le_bytes()[0];(4*w*h) as usize];
        macro_rules! compare {
            ($j:expr,$op:literal,$rust:expr,$k:expr) => {{
                let expected=$rust;
                let actual=std::panic::catch_unwind(||$k);
                if actual.as_ref().ok()!=Some(&expected) {
                    eprintln!("first mismatch {} case {i} seed={SEED:#x} state={before:#x} id={check:?} w={w} h={h}",$op);
                    std::fs::write(concat!(env!("S"),"/first-input.png"),&png).unwrap();
                    std::fs::write(concat!(env!("S"),"/first-save.bin"),&m.save_bytes).unwrap();
                    panic!("{} reference={expected:?}, K={:?}",$op,actual.ok());
                }
                counts[$j]+=1;
                ok[$j]+=usize::from(expected.is_ok());
            }}
        }
        compare!(0,"decode",decode_playable_png(&png,check),k::decode_playable_png(&png,check));
        compare!(1,"inject",inject_moment_into_png(&png,&m),k::inject_moment_into_png(&png,&m));
        compare!(3,"streamed_decode",decode_playable_png(&png,check),k::streamed_decode(&png,check));
        compare!(4,"streamed_inject",inject_moment_into_png(&png,&m),k::streamed_inject(&png,&m));
        compare!(2,"encode",encode_playable_png(w,h,&rgba,&m),k::encode_playable_png(w,h,&rgba,&m));
    }
    println!("{{\"seed\":\"{SEED:#x}\",\"operations\":[\"decode\",\"inject\",\"encode\",\"streamed_decode\",\"streamed_inject\"],\"compared\":{counts:?},\"accepted\":{ok:?},\"image_edges\":{large}}}");
}
