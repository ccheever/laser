use exact_game_asset_bake::wav::{decode, Sound};
#[path = "encode.rs"]
mod encode;

mod ab_bridge {
    include!(concat!(env!("S"), "/abi/bake.rs"));
}
mod adapter {
    use super::{ab_bridge, Sound};
    include!("adapter/wav.rs");
}

fn main() {
    let mut seed = 0x5fdd_7012_u32;
    let mut random = || {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        seed >> 8
    };
    let mut accepted = 0;
    let mut refused = 0;
    for i in 0..1_000_000 {
        let (tag, bits) = [(1, 8), (1, 16), (1, 24), (1, 32), (3, 32)][i%5];
        let ch = 1 + (random()%2) as u16;
        let n = (random()%8) as usize * usize::from(ch*bits/8);
        let data: Vec<u8> = (0..n).map(|_| random() as u8).collect();
        let mut b = encode::wav(tag, ch, random(), bits, &data);
        let at = random() as usize % b.len();
        match random()%10 {
            0 => b.truncate(at),
            1 => b[at] ^= random() as u8,
            2 => b[36..40].copy_from_slice(&(random()<<8 | random()%256).to_le_bytes()),
            3 => b[16..20].copy_from_slice(&(random()%40).to_le_bytes()),
            4 => b[56..60].copy_from_slice(&(random()%32).to_le_bytes()),
            5 => b[20..22].copy_from_slice(&65534u16.to_le_bytes()),
            6 => b[22..24].copy_from_slice(&(random() as u16).to_le_bytes()),
            7 => b[at..].fill(random() as u8),
            8 => b.extend_from_slice(&b.clone()[12..]),
            _ => (),
        }
        let answer = decode(&b);
        assert_eq!(answer, adapter::decode(&b), "{i}: {b:?}");
        if answer.is_ok() {accepted+=1} else {refused+=1}
    }
    println!("{accepted} {refused}");
    formats();
}

// In a separate Rust crate the private seed accessor is inaccessible.
// This driver exercises the default, unseeded API on both sides.
#[derive(Clone,Copy)]
struct Seeds;
enum Seed {ChecksumsUnchecked, ZeroDimension, SixteenTruncated}
impl Seeds {
    fn has(self, _:Seed) -> bool { false }
}
#[allow(dead_code)]
mod image {
    use crate::ab_bridge;
    include!("adapter/png.rs");
}
#[allow(dead_code)]
mod compressed {
    use crate::ab_bridge;
    include!("adapter/inflate.rs");
}
fn formats() {
    use exact_game_asset_bake::{inflate, png, Seeds as Original};
    use encode::{zlib, png_of_stream, Deflate, chunk};
    let mut state=12345u32;
    let mut rand=||{state=state.wrapping_mul(1664525).wrapping_add(1013904223);state>>8};
    let mut counts=[0usize;3];
    let entries:Vec<_>=(0..96).map(|n|{
        let mut row=vec![0];
        for _ in 0..(n%8+1)*4 {row.push(rand() as u8);}
        let stream=zlib(&row,[Deflate::Stored,Deflate::Dynamic,Deflate::Fixed][n%3]);
        (row.len(),stream)
    }).collect();
    for i in 0..1_000_000 {
        let (n,template)=&entries[i%entries.len()];
        let mut src=template.clone();
        let at=rand() as usize%src.len();
        match rand()%7 {
            0 => src.truncate(at),
            1 => src[at]^=1<<(rand()%8),
            2 => src[at..].fill(rand() as u8),
            3 => src[2]=rand() as u8,
            4 => src[at]=rand() as u8,
            _ => (),
        }
        let size=if rand()%9==0 { rand() as usize%50 } else {*n};
        let result=inflate::zlib(&src,size,Original::default());
        assert_eq!(result,compressed::zlib(&src,size,Seeds),"{i}: {src:?} {size}");
        counts[0]+=usize::from(result.is_ok());
        let mut file=png_of_stream(((n-1)/4) as u32,1,&src);
        let at=rand() as usize%file.len();
        match rand()%10 {
            0=> file.truncate(at),
            1=> file[at]^=rand() as u8,
            2|3=> {
                let mut hdr=file[16..29].to_vec();
                hdr[8+rand() as usize%5]=rand() as u8;
                file.splice(8..33,chunk(b"IHDR",&hdr));
            }
            4=> {
                let id=((rand()<<8)|(rand()&255)).to_le_bytes();
                file.splice(33..33,chunk(&id,&template[..at%9]));
            }
            5=> {
                let id=[b"PLTE",b"tRNS",b"IHDR",b"IDAT",b"IEND"][i%5];
                file.splice(33..33,chunk(id,&template[..at%9]));
            }
            _=> (),
        }
        let size=png::size(&file,Original::default());
        assert_eq!(size,image::size(&file,Seeds),"{i}: {file:?}");
        counts[1]+=usize::from(size.is_ok());
        let rust=png::decode(&file,Original::default()).map(|p|(p.width,p.height,p.rgba));
        let k=image::decode(&file,Seeds).map(|p|(p.width,p.height,p.rgba));
        assert_eq!(rust,k,"{i}: {file:?}");
        counts[2]+=usize::from(rust.is_ok());
    }
    for accepted in counts {println!("{accepted} {}",1_000_000-accepted);}
}
