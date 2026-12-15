// One fixture is linked independently to the unmodified Rust crate and
// the overlay. Cover cold carry errors as well as streamed image sizes.
use exact_game_core::{Identity,Tick};
use exact_game_foresight::*;
fn main() {
    let window = ScrubWindow::new(0);
    println!("{} {}", window.len(), window.is_empty());
    let carry=CarryEnvelope::pack(17,&42u32);
    println!("{:?}",carry.unpack::<u32>(18));
    println!("{:?}",window.land_with_carry(Tick(17),"carry",carry).err());
    let m=PlayableMoment{identity:Identity::default(),tick:Tick(5),save_bytes:vec![]};
    for (w,h) in [(16385,1),(1,16385),(127,129)] {
        let rgba=vec![73; (4*w*h) as usize];
        let png=encode_playable_png(w,h,&rgba,&m).unwrap();
        let copy=inject_moment_into_png(&png,&m).unwrap();
        let moment=decode_playable_png(&copy,Some(m.identity)).unwrap();
        let sum=|bytes:&[u8]| bytes.iter().fold(0u64,|a,&b|a.wrapping_mul(257).wrapping_add(b.into()));
        println!("{w} {h} {} {} {} {}",png.len(),sum(&png),sum(&copy),moment.tick.0);
    }
}
