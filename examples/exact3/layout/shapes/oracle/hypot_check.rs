include!("hypot_inputs.rs");
mod k {
    include!(concat!(env!("SHAPE_ABI"), "/library.rs"));
}
use std::io::Write;
use std::path::Path;
fn main() {
    let root = std::env::temp_dir();
    let make =
        |name: &str| std::io::BufWriter::new(std::fs::File::create(root.join(name)).unwrap());
    let mut mac = make("k-mac.bin");
    let mut linux = make("k-linux.bin");
    let codes = std::fs::read(root.join("platforms.raw")).unwrap();
    assert_eq!(codes.len(), COUNT);
    let mut agree = 0;
    for (i, code) in codes.into_iter().enumerate() {
        let x = slope(i);
        let correct = k::sh_hypot(x, 1.).unwrap().to_bits();
        let m = correct + (code / 3) as u64 - 1;
        let l = correct + (code % 3) as u64 - 1;
        mac.write_all(&m.to_le_bytes()).unwrap();
        linux.write_all(&l.to_le_bytes()).unwrap();
        if m == l {
            assert_eq!(m, correct);
            agree += 1;
        }
        assert_eq!(l, correct);
        let expected = if cfg!(all(target_os = "macos", target_arch = "aarch64")) {
            assert_eq!(
                x.hypot(std::hint::black_box(1.0)).to_bits(),
                m,
                "host slope {i}"
            );
            m
        } else {
            l
        };
        assert_eq!(
            k::sh_norm(x).unwrap().to_bits(),
            expected,
            "polygon slope {i} {x}"
        );
    }
    mac.flush().unwrap();
    linux.flush().unwrap();
    let pairs = std::fs::read(Path::new(&root).join("general.bin")).unwrap();
    for v in pairs.chunks_exact(24) {
        let word = |i: usize| u64::from_le_bytes(v[i..i + 8].try_into().unwrap());
        let a = f64::from_bits(word(0));
        let b = f64::from_bits(word(8));
        assert_eq!(k::sh_hypot(a, b).unwrap().to_bits(), word(16), "{a} {b}");
    }
    println!(
        "{} agreed, {} disagreed, {} general pairs",
        agree,
        COUNT - agree,
        pairs.len() / 24
    );
}
