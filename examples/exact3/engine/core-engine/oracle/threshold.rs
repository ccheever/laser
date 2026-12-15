fn main() {
    let path = std::env::args_os().nth(1).unwrap();
    let data = std::fs::read(path).unwrap();
    assert_eq!(data.len(), 256 * 4);
    let mut t = [0f32; 256];
    let mut platform = t;
    for (i, chunk) in data.chunks_exact(4).enumerate() {
        t[i] = f32::from_le_bytes(chunk.try_into().unwrap());
        let v = i as f32 / 255.;
        platform[i] = if v <= 0.04045 {
            v / 12.92
        } else {
            ((v + 0.055) / 1.055).powf(2.4)
        };
    }
    let mut equals = 0;
    let mut changes = 0;
    for r in 0..256 {
        for g in 0..256 {
            for b in 0..256 {
                let lum = |a: &[f32]| 0.2126 * a[r] + 0.7152 * a[g] + 0.0722 * a[b];
                let region = |v: f32| (v <= 0.014443844, v > 0.83077);
                equals += usize::from(lum(&t) == 0.83077);
                changes += usize::from(region(lum(&t)) != region(lum(&platform)));
            }
        }
    }
    assert_eq!(equals, 0);
    println!("{changes}");
}
