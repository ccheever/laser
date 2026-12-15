mod data;
mod platform;
mod track;
use exact_game_math as m;
include!(concat!(env!("O"), "/native/math.rs"));

fn main() {
    platform::check();
    data::check();
    let bytes = std::fs::read("scalars.bin").unwrap();
    assert_eq!(bytes.len(), 76 * 1_000_000);
    for (i, row) in bytes.chunks_exact(76).enumerate() {
        let words: [u32; 19] =
            std::array::from_fn(|j| u32::from_le_bytes(row[4 * j..4 * j + 4].try_into().unwrap()));
        let mut got = [0; 16];
        assert_eq!(ffi::gm_scalars(&words[..3], &mut got).unwrap(), 16);
        assert_eq!(got, words[3..], "scalar row {i}");
    }
    println!("native {} scalar rows", bytes.len() / 76);
    track::check();
    let file = std::fs::read("cases.bin").unwrap();
    let mut count = 0;
    for row in file.chunks_exact(173 * 4) {
        let words: [u32; 173] =
            std::array::from_fn(|i| u32::from_le_bytes(row[i * 4..][..4].try_into().unwrap()));
        assert_eq!(words[..2], [3, 168]);
        let src = &words[2..5];
        let want = &words[5..];
        let mut dst = [0xdeadbeef; 256];
        let n = ffi::gm_probe(src, &mut dst).unwrap() as usize;
        assert_eq!(n, want.len());
        for (i, &v) in want.iter().enumerate() {
            assert_eq!(dst[i], v, "case {count} word {i} src {src:x?}");
        }
        assert!(dst[n..].iter().all(|&x| x == 0xdeadbeef));
        count += 1;
    }
    assert_eq!(file.len(), count * 173 * 4);
    println!("native {count} cases");
}
