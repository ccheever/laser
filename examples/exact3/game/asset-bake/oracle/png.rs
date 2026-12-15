pub use exact_game_asset_bake::png::size;
use crate as common;
use crate::{hex, encode::{chunk, png, png_of_stream, zlib, Deflate, Png}};
use exact_game_asset_bake::{png, Seed, Seeds};

fn record(data: &[u8], seed: u32) {
    let seeds = match seed {
        7 => Seeds::seeded(Seed::ChecksumsUnchecked),
        8 => Seeds::seeded(Seed::ZeroDimension),
        9 => Seeds::seeded(Seed::SixteenTruncated),
        _ => Seeds::default()
    };
    let input=hex(data);
    match png::size(data, seeds) {
        Ok([w,h]) => println!("header {seed} {w} {h} {input} "),
        Err(e)=>println!("header {seed} 0 0 {input} {}",hex(e.as_bytes())),
    }
    match png::decode(data, seeds) {
        Ok(img) => println!("png {seed} {} {} {input} {}",img.width,img.height,hex(&img.rgba)),
        Err(e)=>println!("png {seed} 0 0 {input} {}",hex(e.as_bytes())),
    }
}

pub fn harvest() {
    for (colour, depths) in ACCEPTED {
        for &depth in depths {
            for mode in [Deflate::Stored, Deflate::Fixed, Deflate::Dynamic] {
                for key in [true,false] {
                    record(&made(colour,depth,mode,key).0,0);
                }
            }
        }
    }
    for (name,file,_) in hostile() {
        record(&file,0);
        if name.contains("checksum") {record(&file,7);}
        if name=="a zero width" {record(&file,8);}
    }
    record(&made(6,16,Deflate::Dynamic,false).0,9);
    for name in ["rgba8","grey16","palette4","greyalpha8"] {
        let path=format!("{}/game/asset-bake/tests/files/{name}.png",env!("RUST_TREE"));
        record(&std::fs::read(path).unwrap(),0);
    }
    record(&png_of_stream(16384,16384,&zlib(&[0;64],Deflate::Fixed)),0);
    record(&crate::encode::rgba_png(1,64,&(0..=255).collect::<Vec<_>>()),0);
    let file=crate::encode::rgba_png(2,1,&[0,0,0,0,255,255,255,255]);
    record(&file,0);
    for (i,v) in [(8,3),(9,7),(10,1),(11,1),(12,255),(9,3)] {
        let mut hdr=file[16..29].to_vec();
        hdr[i]=v;
        record(&rechunk(&file,8,&hdr),0);
    }
    for id in [*b"PLTE",*b"tRNS",*b"IHDR",*b"BAD!",*b"bAD!"] {
        let mut b=file.clone();
        b.splice(33..33,chunk(&id,&[2;4]));
        record(&b,0);
    }
    for i in [8, 12, 29, 33, 49] {
        let mut b=file.clone();
        b[i]^=1;
        record(&b,0);
    }
}
