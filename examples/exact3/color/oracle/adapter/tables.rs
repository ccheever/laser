// Generate only constants present as constants in the original crate.
#[path = "color.rs"]
mod k;
fn main() {
    println!("pub const PROFILES: [(&str,&str,usize);12] = [");
    for i in 0..12 {
        let (mut a, mut b) = ([0; 64], [0; 64]);
        let c = k::color_profile(i, &mut a, &mut b).unwrap() as usize;
        println!(
            "{:?},",
            (
                std::str::from_utf8(&a[..(c >> 8) & 255]).unwrap(),
                std::str::from_utf8(&b[..c >> 16]).unwrap(),
                c & 255
            )
        );
    }
    println!("];");
    let how = k::color_oklab().unwrap();
    let index = k::color_mix_index(how.space).unwrap();
    println!("impl Interpolation {{ pub const OKLAB: Self = Self {{space: MIXSPACE[{index}], hue: HUEMETHOD[{}]}}; }}",how.hue);
    println!("#[cfg(test)] type M3 = [[f64;3];3];");
    for (name, space) in [
        ("P3_TO_XYZ", 2),
        ("A98_TO_XYZ", 4),
        ("REC2020_TO_XYZ", 6),
        ("PROPHOTO_TO_XYZ_D50", 5),
    ] {
        let cols = [0, 1, 2].map(|i| k::color_matrix_probe(space, i).unwrap());
        let rows = [0, 1, 2].map(|i| cols.map(|c| [c.x, c.y, c.z][i]));
        println!("#[cfg(test)] const {name}: M3 = {rows:?};");
    }
}
