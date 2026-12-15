#[path = "paths.rs"]
mod k;
use std::path::{Path, PathBuf};
fn main() {
    let mut index = k::SesSourceIndex::default();
    let mut rows = [k::SesSourcePath::default(); 32];
    let mut bytes = [0; 2048];
    let mut paths = Vec::<PathBuf>::new();
    let mut seed = 0x9c223113usize;
    for step in 0..10000 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let replace = step >= 32;
        let rank = seed % (paths.len() + usize::from(!replace));
        let path = PathBuf::from(format!("a/./{}/{}//", seed % 223, step % 37));
        let raw = path.as_os_str().as_encoded_bytes();
        assert!(k::ses_sources_path_add(
            &mut index,
            &mut rows,
            &mut bytes,
            rank as u32,
            replace,
            raw
        )
        .unwrap());
        if replace {
            paths[rank] = path;
        } else {
            paths.insert(rank, path);
        }
        assert_eq!(index.count as usize, paths.len());
        let mut size = 0;
        for (r, expected) in rows.iter().zip(&paths) {
            assert_eq!(r.start, size);
            size += r.size;
            assert_eq!(
                &bytes[r.start as usize..size as usize],
                expected.as_os_str().as_encoded_bytes()
            );
        }
        assert_eq!(index.used, size);
        let key = format!("a/{}/{}", seed % 223, step % 37);
        let want = paths.iter().position(|p| p == Path::new(&key)).unwrap() + 1;
        assert_eq!(
            k::ses_sources_path_rank(index, &rows, &bytes, key.as_bytes()).unwrap() as usize,
            want
        );
        assert_eq!(
            k::ses_sources_path_rank(index, &rows, &bytes, b"absent").unwrap(),
            0
        );
    }
    let mut full = k::SesSourceIndex::default();
    let mut exact = [0; 1];
    let mut one = [k::SesSourcePath::default()];
    assert!(k::ses_sources_path_add(&mut full, &mut one, &mut exact, 0, false, b"a").unwrap());
    assert_eq!(
        k::ses_sources_path_rank(full, &one, &exact, b"a").unwrap(),
        1
    );
    assert!(k::ses_sources_path_add(&mut full, &mut one, &mut exact, 0, true, b"z").unwrap());
    assert_eq!(
        k::ses_sources_path_rank(full, &one, &exact, b"z").unwrap(),
        1
    );
    for (count, used) in [(33, 0), (0, 2049)] {
        let mut invalid = k::SesSourceIndex { count, used };
        assert!(
            !k::ses_sources_path_add(&mut invalid, &mut rows, &mut bytes, 0, false, b"a").unwrap()
        );
        assert_eq!(
            k::ses_sources_path_rank(invalid, &rows, &bytes, b"absent").unwrap(),
            0
        );
    }
    println!("10000");
}
