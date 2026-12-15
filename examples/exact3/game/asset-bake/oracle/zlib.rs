use crate::{hex, encode::{zlib, Deflate}};
use exact_game_asset_bake::{inflate, Seeds};

fn record(data: &[u8], n: usize) {
    match inflate::zlib(data, n, Seeds::default()) {
        Ok(value) => println!("zlib {n} 1 {} {}",hex(data),hex(&value)),
        Err(e) => println!("zlib {n} 0 {} {}",hex(data),hex(e.as_bytes())),
    }
}
pub fn harvest() {
    for mode in [Deflate::Fixed,Deflate::Stored,Deflate::Dynamic] {
        for size in [1, 64, 256, 583] {
            let data=zlib(&vec![0;size],mode);
            record(&data,size);
            if size==64 {
                record(&data,size+1);
                record(&data,size-1);
                record(&data, (16384*4+1)*16384);
                for n in [0,1,2,3,4,5,6,data.len()/2,data.len()-1] {
                    record(&data[..n],size);
                }
                for i in [2,3,4,5,data.len()-1] {
                    let mut b=data.clone();
                    b[i]^=128;
                    record(&b,size);
                }
            }
        }
        let samples:Vec<u8>=(0..=255).collect();
        record(&zlib(&samples,mode),samples.len());
    }
    for data in [&b"\x78\x20"[..], b"\x78\x01\x07", b"\x78\x01\xfd\xff\xff", b"\x78\x01\x01\0\0\0\0", b"\x78\x01\x03\0\0\0\0\x01"] {
        record(data,0);
    }
}
