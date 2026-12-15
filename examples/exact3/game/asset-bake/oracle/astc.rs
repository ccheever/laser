use crate::hex;
use exact_game_asset_bake::astc::*;

fn decode(block: [u8; 16]) {
    let value = decode_block_4x4_reference(&block);
    let answer = value.as_ref().map(|p|hex(p.as_flattened())).unwrap_or_default();
    println!("unblock {} {answer}",hex(&block));
}

fn block(px: [[u8; 4]; 16]) {
    let data = encode_block_4x4(&px);
    println!("block {} {}", hex(px.as_flattened()), hex(&data));
    decode(data);
}

pub fn harvest() {
    for rgba in [[255;4], [0;4], [200,120,40,255], [1,2,3,4]] {
        println!("solid {} {}",hex(&rgba), hex(&encode_void_extent(rgba)));
        block([rgba;16]);
    }
    block(std::array::from_fn(|i|{let t=(i*17)as u8;[t,255-t,128,255]}));
    block(std::array::from_fn(|i|{let t=(i*16)as u8;[40,t,200,t]}));
    let mut state=97u32;
    for j in 0..12 {
        let mut px=[[0;4];16];
        for p in &mut px {
            state=state.wrapping_mul(1664525).wrapping_add(1013904223);
            *p=state.to_le_bytes();
            if j%2==0 {p[3]=255;}
        }
        block(px);
    }
    for h in [0, 0x1053, 0x10853, 0x10042, 0x18053, 0x18842, 0x1dfc, 0xffc] {
        let mut b=[173;16];
        b[..4].copy_from_slice(&u32::to_le_bytes(h));
        decode(b);
    }
    let rgba=canonical_z1_image();
    for (w,h) in [(8,8),(1,1),(2,2),(3,4),(5,7),(8,1),(1,8),(0,0)] {
        let data=&rgba[..(w*h*4) as usize];
        println!("image {w} {h} {} {}",hex(data),hex(&encode_image_4x4(data,w,h)));
    }
}
