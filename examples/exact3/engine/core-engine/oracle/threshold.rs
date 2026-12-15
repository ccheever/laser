fn main() {
    let mut t = [0f32; 256];
    for (i, s) in t.iter_mut().enumerate() {
        let v = i as f32 / 255.;
        *s = if v <= 0.04045 {
            v / 12.92
        } else {
            ((v + 0.055) / 1.055).powf(2.4)
        };
    }
    let mut n = 0;
    for r in 0..256 {
        for g in 0..256 {
            for b in 0..256 {
                let lum = 0.2126 * t[r] + 0.7152 * t[g] + 0.0722 * t[b];
                if lum == 0.83077 {
                    println!("{r:02x}{g:02x}{b:02x}ff");
                    n += 1;
                }
            }
        }
    }
    assert_eq!(n, 0);
}
