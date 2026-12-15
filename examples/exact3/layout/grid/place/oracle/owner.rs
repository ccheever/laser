mod bindings {
    include!(env!("GRID_CELL_BINDINGS"));
}
use bindings::host::Session;

fn main() {
    let mut s = Session::new(1).unwrap();
    let mut checked = 0;
    for row in include_str!("vectors.txt").lines() {
        let Some(row) = row.strip_prefix("cells ") else { continue };
        let words: Vec<_> = row.split_whitespace().map(|w| w.parse::<i64>().unwrap() as u64).collect();
        let src = &words[..14];
        let mark = words[14] == 1;
        let mut dst = [u64::MAX; 4];
        s.create(0).unwrap();
        assert!(s.create(0).is_err());
        for cell in words[21..].chunks_exact(2) {
            assert!(s.set(0, cell[0] as u32, cell[1] as u32).unwrap());
        }
        assert_eq!(s.scan(0, mark, &src[..13], &mut dst).unwrap(), 3);
        assert_eq!(s.scan(0, mark, src, &mut dst[..3]).unwrap(), 3);
        assert_eq!(dst, [u64::MAX; 4]);
        let code = s.scan(0, mark, src, &mut dst).unwrap();
        assert_eq!(u64::from(code), words[15]);
        if code == 2 {
            assert_eq!(dst, [u64::MAX; 4]);
        } else {
            assert_eq!(dst, &words[17..21]);
        }
        for _ in 0..words[16] {
            assert!(!s.clear_step(0).unwrap());
        }
        assert!(s.clear_step(0).unwrap());
        assert!(!s.set(0, 0, 0).unwrap());
        assert_eq!(s.scan(0, mark, src, &mut dst).unwrap(), 3);
        s.destroy(0).unwrap();
        assert!(s.clear_step(0).is_err());
        checked += 1;
    }
    println!("{checked}");
}
