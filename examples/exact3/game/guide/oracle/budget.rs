#[test]
fn compare_chapter_walk() {
    let src=Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let chapters=["lib.rs","lending_tests.rs","physics.rs"];
    let counts=chapters.map(|name|k::chapter_lines(&fs::read(src.join(name)).unwrap()).unwrap());
    let named=counts.iter().sum();
    for i in 0..=3 {
        let expected=source_lines(&src,chapters.get(i).copied());
        let count=k::chapter_walk(&counts,i as u32).unwrap();
        assert_eq!(count,expected as u64);
        assert_eq!(k::chapter_cap(count,named).unwrap(),counts_every_chapter(expected) && expected<=1300);
    }
    let mut seed=1u32;
    for _ in 0..10_000 {
        seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let mut row=String::new();
        for _ in 0..(seed%64) {
            seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
            row.push(['x','\r','\n','文'][(seed>>30) as usize]);
        }
        assert_eq!(k::chapter_lines(row.as_bytes()).unwrap(),row.lines().count() as u64);
    }
}
