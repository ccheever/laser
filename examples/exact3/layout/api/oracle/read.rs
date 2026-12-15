use std::io::Read;

mod k {
    include!(env!("LA_BINDING"));
}

fn main() {
    if let Some(path) = std::env::args().nth(4) {
        replay_maps(path);
    }
    if let Some(path) = std::env::args().nth(3) {
        replay_pages(path);
    }
    if let Some(path) = std::env::args().nth(2) {
        replay_marks(path);
    }
    let mut f = std::fs::File::open(std::env::args().nth(1).unwrap()).unwrap();
    let n = f.metadata().unwrap().len();
    assert!(n > 0 && n % 516 == 0);
    for i in 0..n / 516 {
        let mut bytes = [0; 516];
        f.read_exact(&mut bytes).unwrap();
        let data: [u32; 129] = std::array::from_fn(|j| {
            u32::from_le_bytes(bytes[j * 4..j * 4 + 4].try_into().unwrap())
        });
        let mut actual = [0xdeadbeef; 64];
        let count = k::la_probe(&data[..64], &mut actual).unwrap();
        assert_eq!(count, data[64], "case {i} input {:?}", &data[..64]);
        assert_eq!(actual, &data[65..], "case {i} input {:?}", &data[..64]);
    }
    println!("native matches Rust on {} cases", n / 516);
}

fn replay_marks(path: String) {
    let blob = std::fs::read(path).unwrap();
    let mut rest = blob.as_slice();
    let mut operations = 0;
    while !rest.is_empty() {
        let n = u32::from_le_bytes(rest[..4].try_into().unwrap()) as usize;
        let mut buf = vec![0; 2 + 6 * n];
        let offset = k::la_mark_replay(&mut buf, &rest[4..4 + n * 20]).unwrap();
        assert_eq!(offset, 0, "case {operations} input marks");
        rest = &rest[4 + n * 20..];
        operations += n;
    }
    println!("native matches Rust on {operations} mark operations");
}

fn replay_pages(path: String) {
    let source = std::fs::read(path).unwrap();
    let mut meta = vec![0; 81 + 8 * 131072];
    let mut pool = vec![0; 4194304];
    let mut pos = 0;
    let mut total = 0;
    let mut owner = 0;
    while pos < source.len() {
        let n = u32::from_le_bytes(source[pos..pos + 4].try_into().unwrap()) as usize;
        pos += 4;
        let data = &source[pos..pos + 40 * n];
        let failure = k::la_pages_replay(&mut meta, &mut pool, data).unwrap();
        if failure != 0 {
            let at = (failure as usize - 1) * 40;
            let info = data[at..at + 40]
                .chunks_exact(4)
                .map(|w| u32::from_le_bytes(w.try_into().unwrap()))
                .collect::<Vec<_>>();
            panic!(
                "failed: case {total} input pages owner {owner} of length {n}, row {failure} {info:?} header {:?}",
                &meta[..17]
            );
        }
        total += n;
        pos += 40 * n;
        owner += 1;
    }
    println!("native pages {total} operations on {owner} tables");
}

fn replay_maps(path: String) {
    let source = std::fs::read(path).unwrap();
    let mut total = 0;
    const CAP: usize = 8192;
    let mut meta = vec![0; 3 * (CAP + 1)];
    let mut buckets = vec![0; 4 * CAP];
    let mut keys = vec![0; CAP + 1];
    let mut values = vec![0; CAP + 1];
    let mut rest = source.as_slice();
    while !rest.is_empty() {
        let n = u32::from_le_bytes(rest[..4].try_into().unwrap()) as usize;
        let table = &rest[4..4 + n * 32];
        for set in 0..2 {
            let code = k::la_map_stream(
                &mut meta, &mut buckets, &mut keys, &mut values, table, set,
            ).unwrap();
            assert_eq!(code, 0, "case {total} input maps mode {set}");
        }
        total += n;
        rest = &rest[4 + n * 32..];
    }
    println!("native matches Rust on {total} map and set operations");
}
