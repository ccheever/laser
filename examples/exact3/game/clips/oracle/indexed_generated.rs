// Mutate a valid one-node animated model, including headers, sizes, geometry,
// transform words, identifiers, the curve directory and arbitrary name bytes.
// Running zero frames isolates model admission from the 64-pose sample request.
use exact_game_asset::animation::AnimatedModel;
#[allow(unused,non_snake_case)]
mod k { include!(env!("MODEL_ABI")); }

fn main() {
    let original=std::fs::read("small-model.bin").unwrap();
    let mut b=original.clone();
    let mut seed=0xd133f00du32;
    let mut count=0;
    let mut valid=0;
    for i in 0..1_000_000u32 {
        seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
        b.copy_from_slice(&original);
        let at=seed as usize%b.len();
        let mut len=b.len();
        match (seed>>24)%6 {
            0=>len=at,
            1=>b[at]=i.to_le_bytes()[0],
            2=>b[at]^=1<<((seed>>16)&7),
            3 if at+4<=len=>b[at..at+4].copy_from_slice(&seed.to_le_bytes()),
            4=>b[at%40]=i.to_le_bytes()[0],
            _=>b[len-1-at%300]=i.to_le_bytes()[0],
        }
        let bytes=&b[..len];
        let expected=AnimatedModel::read(bytes).is_ok_and(|m|m.clip(0).is_some());
        let answer=k::gcx_record_frames(bytes,0,1,1).unwrap();
        assert_eq!(answer,if expected {0} else {u64::MAX},"indexed input {i} {bytes:02x?}");
        count+=1;
        valid+=usize::from(expected);
    }
    assert!(valid>0 && valid<count);
    println!("{count} {valid}");
}
