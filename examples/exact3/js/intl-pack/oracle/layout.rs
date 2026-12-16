// The one-time provider transcription. K reads both exports and lays out each
// directory, byte bank and shared key table. The host lends zeroed buffers.
#[allow(dead_code)]
mod k {
    include!(env!("K_ABI"));
}
use std::fs;
// Build a small one-marker export with no checksum.
fn sample(locale: &[u8], attr: &[u8]) -> Vec<u8> {
    let mut b = vec![1, 0, 0, 0, 0, 0, 0, 1, locale.len() as u8];
    b.extend_from_slice(locale);
    b.push(attr.len() as u8);
    b.extend_from_slice(attr);
    b.push(0);
    b
}
fn boundaries() {
    let mut dims = [0; 6];
    let mut locales = [0; 12];
    let mut attrs = [0; 8];
    let mut index = [0; 56];
    let mut bank = [0; 16];
    for invalid in [sample(&[255], b"a"), sample(b"en", &[255])] {
        assert!(!k::jp_layout(
            &invalid,
            true,
            false,
            &mut [0; 12],
            &mut [0; 8],
            &mut [],
            &mut [],
            &mut [],
            &mut [0; 6]
        )
        .unwrap());
    }
    let mut layout = |src: &[u8], collect: bool, rows| {
        dims[2] = rows;
        k::jp_layout(
            src,
            collect,
            false,
            &mut locales,
            &mut attrs,
            if collect { &mut [] } else { &mut index[..] },
            if collect { &mut [] } else { &mut bank[..] },
            &mut [],
            &mut dims,
        )
        .unwrap()
    };
    assert!(!layout(&sample(b"123456789012", b"a"), true, 0));
    let full = sample(b"12345678901", b"1234567");
    assert!(layout(&full, true, 0));
    assert!(!layout(&sample(b"en", b"1234567"), true, 0));
    assert!(!layout(&sample(b"12345678901", b"12345678"), true, 0));
    assert!(!layout(&sample(b"12345678901", b"en"), true, 0));
    assert!(!layout(&full, false, 0));
    assert!(layout(&full, false, 1));
    let mut trailing = full.clone();
    trailing.push(0);
    assert!(!layout(&trailing, true, 0));
    assert!(!layout(&full[..full.len() - 1], true, 0));
    assert!(!layout(&[], true, 0));
    // The fallback header fits, but its first payload needs another byte.
    dims[2] = 1;
    assert!(!k::jp_layout(
        &full,
        false,
        true,
        &mut locales,
        &mut attrs,
        &mut index,
        &mut bank,
        &mut [0; 9],
        &mut dims
    )
    .unwrap());
}
fn main() {
    boundaries();
    let inputs = ["base", "collation"].map(|s| fs::read(format!("{s}.records")).unwrap());
    let mut locales = vec![0; 65536];
    let mut attrs = vec![0; 65536];
    let mut dims = [0; 6];
    let mut counts = [[0; 2]; 2];
    for collect in [true, false] {
        for (i, src) in inputs.iter().enumerate() {
            dims[2..4].copy_from_slice(&counts[i]);
            let mut index = vec![0; dims[3] as usize];
            let mut bank = vec![0; if collect { 0 } else { src.len() * 4 }];
            let mut fallback = vec![0; src.len()];
            assert!(k::jp_layout(
                src,
                collect,
                i == 0,
                &mut locales,
                &mut attrs,
                &mut index,
                &mut bank,
                &mut fallback,
                &mut dims
            )
            .unwrap());
            counts[i].copy_from_slice(&dims[2..4]);
            if !collect {
                let name = ["BASE", "COLL"][i];
                fs::write(format!("{name}_INDEX.raw"), &index[..dims[3] as usize]).unwrap();
                fs::write(format!("{name}_BANK.raw"), &bank[..dims[4] as usize]).unwrap();
                if i == 0 {
                    fs::write("FALLBACK.raw", &fallback[..dims[5] as usize]).unwrap();
                }
            }
        }
    }
    fs::write("LOCALES.raw", &locales[..12 * dims[0] as usize]).unwrap();
    fs::write("ATTR.raw", &attrs[..8 * dims[1] as usize]).unwrap();
}
