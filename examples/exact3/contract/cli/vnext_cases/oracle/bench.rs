include!("abi/fixture.rs");
use std::hint::black_box;
use std::time::Instant;

fn rust(data: &[u8], ranges: &[u32], dst: &mut [u8]) -> i64 {
    let mut pos = 0;
    for (i, pair) in ranges.chunks_exact(2).enumerate() {
        if pair[0] == u32::MAX { continue; }
        let Some(field) = data.get(pair[0] as usize..pair[1] as usize) else {return -2};
        if std::str::from_utf8(field).is_err() {return -2}
        let Some(target) = dst.get_mut(pos..pos+field.len()) else {return -1};
        target.copy_from_slice(field);
        pos += field.len();
        if i==0 {break}
    }
    pos as i64
}

fn main() {
    let data = "Mug 🦀 Catalog Header".as_bytes();
    let ranges = [u32::MAX,0,9,23,u32::MAX,0,3,9,0,3];
    let mut dst = [0u8; 32];
    if let Some(mode) = std::env::args().nth(1) {
        for _ in 0..100_000 {
            let n = if mode=="k" {
                ffi::cli_vnext_text(black_box(data),black_box(&ranges),black_box(&mut dst)).unwrap()
            } else {
                rust(black_box(data),black_box(&ranges),black_box(&mut dst))
            };
            assert_eq!(n,23);
            black_box(&dst);
        }
        return;
    }
    let mut expected = [0u8; 32];
    let length = rust(data,&ranges,&mut expected);
    assert_eq!(std::str::from_utf8(&expected[..length as usize]).unwrap(), "Catalog Header 🦀 Mug");
    assert_eq!(ffi::cli_vnext_text(data,&ranges,&mut dst).unwrap(),length);
    assert_eq!(dst,expected);
    println!("round,rust_ns,k_ns,rust_repeat_ns");
    for round in 0..10 {
        let mut times = [0u128;3];
        for slot in 0..3 {
            let index=(slot+round)%3;
            let start = Instant::now();
            let mut sum = 0;
            for _ in 0..100_000 {
                sum += if index == 1 {
                    ffi::cli_vnext_text(black_box(data),black_box(&ranges),black_box(&mut dst)).unwrap()
                } else { rust(black_box(data),black_box(&ranges),black_box(&mut dst)) };
                black_box(&dst);
            }
            times[index]=start.elapsed().as_nanos();
            assert_eq!(sum,length*100_000);
            assert_eq!(dst,expected);
        }
        if round>0 {println!("{round},{},{},{}",times[0],times[1],times[2])}
    }
}
