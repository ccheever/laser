use exact_layout::Glyph;
use exact_text_android::monotone_clusters;

fn clusters(input: &[u32], rtl: bool) {
    let mut glyphs: Vec<_> = input
        .iter()
        .map(|&cluster| Glyph {
            id: 0,
            advance: 0.,
            x_offset: 0.,
            y_offset: 0.,
            cluster,
        })
        .collect();
    monotone_clusters(&mut glyphs, rtl);
    let result: Vec<_> = glyphs.iter().map(|g| g.cluster).collect();
    println!("[{}, {:?}, {:?}]", rtl, input, result);
}

fn main() {
    let mut seed = 1987u32;
    for rtl in [false, true] {
        clusters(&[4, 6, 0], rtl);
        clusters(&[u32::MAX, 1, 1, 2, 0, 9], rtl);
        for n in 0..10 {
            let v: Vec<_> = (0..n)
                .map(|_| {
                    seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
                    seed
                })
                .collect();
            clusters(&v, rtl);
        }
    }
}
