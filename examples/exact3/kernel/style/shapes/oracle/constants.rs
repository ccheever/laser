// The public Rust constants are compiled from the K table in the overlay only.
use laser_style as k;
fn main() {
    println!("pub const KEYWORDS: [(&str, Corner, &str); 7] = [");
    for i in 0..7 {
        let mut bytes = [0u8; 32];
        let value = k::ks_corner_keywords(i, &mut bytes).unwrap();
        let mut fields = std::str::from_utf8(&bytes).unwrap().split('\0');
        let name = fields.next().unwrap();
        let origin = fields.next().unwrap();
        let item = match value >> 32 {
            0 => format!("Corner::Superellipse(f32::from_bits({value}))"),
            1 => "Corner::AppleContinuous".to_string(),
            _ => unreachable!(),
        };
        println!("({name:?}, {item}, {origin:?}),");
    }
    println!("];");
    let extent = k::ks_corner_apple_extent().unwrap();
    let pair = k::ks_corner_apple_on_the_web().unwrap();
    println!("pub const APPLE_EXTENT: f32 = f32::from_bits({extent});");
    println!("pub const APPLE_ON_THE_WEB: (f32,f32) = (f32::from_bits({}),f32::from_bits({}));",pair as u32,pair>>32);
}
