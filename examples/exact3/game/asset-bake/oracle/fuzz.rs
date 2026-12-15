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
}
