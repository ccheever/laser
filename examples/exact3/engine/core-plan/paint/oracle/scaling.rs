// Exercise growth, collisions and last-writer ordering with known integer
// keys. Validate every lookup. Record elapsed time separately from verdicts.
mod k {
    include!(concat!(env!("PAINT_ABI"), "/paint.rs"));
}
use std::time::Instant;

fn grow(index: &mut Vec<u32>, i: u32) {
    if i == 0 || i.is_power_of_two() {
        index.resize(2 + 4 * (i as usize + 1).next_power_of_two(), 0);
    }
}

fn measure(n: u32) -> [u128; 7] {
    let count = n as usize;
    let words: Vec<_> = (0..n).map(|i| format!("name{i:08}")).collect();
    let mut pool = vec![0; 4 + 16 * count];
    let mut index = vec![];
    let time = Instant::now();
    for (i, s) in (0..n).zip(&words) {
        grow(&mut index, i);
        assert_eq!(
            k::cp_paint_text(&mut pool, &mut index, s.as_bytes(), true).unwrap(),
            4 + 16 * i
        );
    }
    let text = time.elapsed().as_nanos();
    for (i, s) in (0..n).zip(&words).rev() {
        assert_eq!(
            k::cp_paint_text_find(&pool, &index, s.as_bytes()).unwrap(),
            4 + 16 * i
        );
        assert_eq!(
            k::cp_paint_text(&mut pool, &mut index, s.as_bytes(), true).unwrap(),
            4 + 16 * i
        );
    }
    assert_eq!(
        u32::from_le_bytes(pool[..4].try_into().unwrap()),
        4 + 16 * n
    );

    let mut facts = Vec::new();
    for i in 0..n {
        facts.extend([52, 1, 4097, 0, 1, i, 0, 0, 0, 0, i + 5, 0, 0, 0]);
    }
    let mut table = vec![0; 2 + 12 * count];
    let time = Instant::now();
    assert_eq!(k::cp_baked_prepare_with(&facts, 0, &mut table).unwrap(), 0);
    let baked = time.elapsed().as_nanos();
    assert_eq!(&table[..2], &[n, n]);
    for i in 0..n {
        assert_eq!(
            k::cp_baked_get(&table, 52, 1, 1, i, 0, false).unwrap(),
            u64::from(i + 5)
        );
    }
    let mut bindings = Vec::new();
    for i in (0..n).rev() {
        bindings.extend([i, 7, 65, i + 1, 0, i % 2, 0, 0]);
    }
    let mut rows = vec![0; 4 + 6 * count];
    let time = Instant::now();
    assert_eq!(
        k::cp_paint_prepare(2, &bindings, &[], &[], &mut rows).unwrap(),
        0
    );
    let ordered = time.elapsed().as_nanos();
    assert_eq!(rows[0], n);
    for (i, row) in (0..n).zip(rows[4..].chunks_exact(6)) {
        assert_eq!(row, &[i, 7, 3, i + 1, 0, i % 2]);
        assert_eq!(
            k::cp_paint_rows(&rows, i).unwrap(),
            (1 << 32) + u64::from(i + 1)
        );
    }

    let mut registry = vec![0; 1 + 5 * count];
    let mut directory = vec![];
    let time = Instant::now();
    for i in 0..n {
        grow(&mut directory, i);
        assert_eq!(
            k::cp_paint_register(&mut registry, &mut directory, i, 60, u32::MAX, i + 8, 1).unwrap(),
            0
        );
    }
    let register = time.elapsed().as_nanos();
    for i in (0..n).rev() {
        assert_eq!(
            k::cp_paint_inline_binding(&registry, &directory, i, 60).unwrap(),
            i + 8
        );
        assert_eq!(
            k::cp_paint_register(&mut registry, &mut directory, i, 60, u32::MAX, i + 9, 0).unwrap(),
            0
        );
        assert_eq!(
            k::cp_paint_inline_binding(&registry, &directory, i, 60).unwrap(),
            i + 9
        );
    }
    assert_eq!(registry[0], n);
    let mut handles = vec![0; 5 + 3 * count];
    let mut bytes = vec![0; 12 * count];
    let mut ids = vec![];
    let mut id = [u32::MAX];
    for action in 0..=1 {
        assert_eq!(k::cp_paint_lifetime(&mut handles, 1, action).unwrap(), 0);
    }
    let time = Instant::now();
    for (i, s) in (0..n).zip(&words) {
        grow(&mut ids, i);
        assert_eq!(
            k::cp_paint_retain(
                &mut handles,
                &mut ids,
                &mut bytes,
                1,
                3,
                s.as_bytes(),
                &mut id
            )
            .unwrap(),
            0
        );
        assert_eq!(id[0], i);
    }
    let retain = time.elapsed().as_nanos();
    for (i, s) in (0..n).zip(&words).rev() {
        assert_eq!(
            k::cp_paint_retain(
                &mut handles,
                &mut ids,
                &mut bytes,
                1,
                3,
                s.as_bytes(),
                &mut id
            )
            .unwrap(),
            0
        );
        assert_eq!(id[0], i);
        let mut span = [0; 2];
        assert_eq!(
            k::cp_paint_resolve(&handles, &bytes, 1, 3, i, &mut span).unwrap(),
            0
        );
        assert_eq!(span, [i * 12, 12]);
        assert_eq!(&bytes[i as usize * 12..][..12], s.as_bytes());
    }
    assert_eq!(&handles[1..3], &[12 * n, n]);
    for action in [3, 2] {
        assert_eq!(k::cp_paint_lifetime(&mut handles, 1, action).unwrap(), 0);
    }
    let mut map = vec![];
    let mut store = vec![0; 1 + 12 * count];
    let op = [1, 0, 0, 0, 0, 0, 0];
    assert_eq!(
        k::cp_paint_intern_binding(&mut [], &mut map, 7, 1, 1, 0, 0, &op, &mut id).unwrap(),
        2
    );
    let time = Instant::now();
    for i in 0..n {
        grow(&mut map, i);
        assert_eq!(
            k::cp_paint_intern_binding(&mut store, &mut map, 7, 1, 1, i, 0, &op, &mut id).unwrap(),
            0
        );
        assert_eq!(id[0], i);
    }
    let dynamic = time.elapsed().as_nanos();
    for i in (0..n).rev() {
        assert_eq!(
            k::cp_paint_intern_binding(&mut store, &mut map, 7, 1, 1, i, 0, &[], &mut id).unwrap(),
            0
        );
        assert_eq!(id[0], i);
    }

    let mut nodes = Vec::new();
    let mut selected = Vec::new();
    for i in 0..n {
        nodes.extend([i * 2, i * 2 + 1, 1]);
        selected.push(i * 2 + 1);
    }
    let time = Instant::now();
    assert!(!k::cp_baked_mounts_any(&nodes, &selected).unwrap());
    let mount = time.elapsed().as_nanos();
    selected[count - 1] -= 1;
    assert!(k::cp_baked_mounts_any(&nodes, &selected).unwrap());
    [text, baked, ordered, register, retain, dynamic, mount]
}

fn main() {
    for n in [1000, 2000, 4000, 8000] {
        let samples: Vec<_> = (0..7).map(|_| measure(n)).collect();
        print!("{n}");
        for i in 0..samples[0].len() {
            let mut times: Vec<_> = samples.iter().map(|row| row[i]).collect();
            times.sort_unstable();
            print!(" {}", times[times.len() / 2]);
        }
        println!();
    }
}
