// Freeze K outputs for Rust signatures requiring constants or static lifetimes.
#[path = "color.rs"]
mod k;
fn main() {
    for (name, count, get) in [
        (
            "NAMES",
            18,
            k::color_name as fn(u32, &mut [u8]) -> Result<u32, k::LaserError>,
        ),
        ("REASONS", 8, k::color_reason),
    ] {
        println!("const {name}: [&str;{count}] = [");
        for i in 0..count {
            let mut b = [0; 256];
            let n = get(i, &mut b).unwrap() as usize;
            println!("{:?},", std::str::from_utf8(&b[..n]).unwrap());
        }
        println!("];");
    }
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
    println!("impl Interpolation {{ pub const OKLAB: Self = Self {{space: decode({}), hue: HUEMETHOD[{}]}}; }}",how.space,how.hue);
    let new = k::color_new(
        0,
        &k::ColorTriple {
            x: 0.,
            y: 0.,
            z: 0.,
        },
        1.,
    )
    .unwrap();
    println!(
        "const MASK: [bool;4] = {:?};",
        [1, 2, 4, 8].map(|b| new.missing & b != 0)
    );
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
