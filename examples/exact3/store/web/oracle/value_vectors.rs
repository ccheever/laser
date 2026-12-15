include!("detached_vectors.rs");
pub(super) fn cases() {
    detached();
    use super::{case, example, Fixture};
    use crate::space::literal;
    let mut native = example();
    let part = native.parts.as_mut().unwrap();
    let mut host = Fixture::new();
    for (i, (multiple, left)) in [
        (false, 64),
        (true, 0),
        (true, 1),
        (true, 63),
        (true, 64),
        (true, 65),
        (true, 129),
    ]
    .into_iter()
    .enumerate()
    {
        host.advice.borrow_mut().clear();
        part.advise(&mut host, &vec![(2, UNIT, 1024); left], multiple);
        case("detachedadvice", i);
        println!(
            "\treturn sw_detached_advice(multiple: {multiple}, left: {left})=={}",
            host.advice.borrow().first().copied().unwrap_or(0)
        );
    }
    let mut files = BTreeMap::new();
    for (number, values, end) in [
        (2, true, UNIT + 1024),
        (3, false, UNIT + 1024),
        (65, true, UNIT + u32::MAX as u64),
        (63, true, u64::MAX),
    ] {
        files.insert(
            number,
            RunFile {
                number,
                values,
                end,
                ..RunFile::default()
            },
        );
    }
    for (i, (file, offset, length)) in [
        (2, UNIT, 1024),
        (2, UNIT, 0),
        (99, UNIT, 1024),
        (2, u64::MAX - 7, 1024),
        (2, UNIT - 1, 1024),
        (3, UNIT, 1024),
        (2, UNIT + 1, 1024),
        (65, UNIT, MAX_BATCH_BYTES as u32),
        (65, UNIT, MAX_BATCH_BYTES as u32 + 1),
        (65, UNIT, u32::MAX),
        (63, u64::MAX - 7, 8),
        (63, u64::MAX - 7, 7),
        (2, UNIT + 1025, 1),
    ]
    .into_iter()
    .enumerate()
    {
        let p = Pointer {
            file,
            offset,
            length,
            checksum: 0x9a010203,
        };
        let b = p.encode();
        assert_eq!(Pointer::decode(&b).unwrap(), p);
        let status = match check_value_range(&files, p) {
            Ok(()) => 0,
            Err(Refusal::CannotRecover(s)) => match s.as_str() {
                "a pointer names no listed value file" => 1,
                "a pointer names an empty value" => 2,
                "a pointer names a value past the batch limit" => 3,
                "a pointer names bytes past its value file's published end" => 4,
                _ => unreachable!(),
            },
            _ => unreachable!(),
        };
        case("detachedpointer", i);
        println!("\treturn sw_test_detached(b: {}, file: {file}, offset: {offset}, length: {length}, sum: {}, mask: {}, listed: {}, end: {}, status: {status})",literal(&b),p.checksum,p.bit(),files.get(&file).is_some_and(|f| f.values),files.get(&file).map_or(0,|f|f.end));
    }
    for (i, n) in [0, 19, 21].into_iter().enumerate() {
        let b = vec![0; n];
        case("detachedpointer", i + 13);
        println!("\tvar p: FixedArray[u64,4]=fixed_new()\n\treturn sw_detached_decode(b: {}, edit p: p.as_mut_slice())=={}",literal(&b),Pointer::decode(&b).is_ok());
    }
    let mut random = 9876u64;
    let mut next = || {
        random = random.wrapping_mul(6364136223846793005).wrapping_add(1);
        random >> 32
    };
    for i in 0..51 {
        let n = if i == 50 {
            3
        } else if i < 2 {
            i
        } else if i < 12 {
            7
        } else {
            8 + next() as usize % 24
        };
        let gap = if i % 4 == 0 { 0 } else { GAP_BYTES };
        let total = [0, 5 * 1024, 8 * 1024, 9 * 1024, 100_000, u64::MAX][i % 6];
        let joined = i % 9 != 0;
        let mut data = vec![];
        let mut images = vec![];
        for j in 0..n {
            let (file, offset, length) = if i == 50 {
                (65, UNIT + j as u64 * 4096, 1024)
            } else if i < 12 {
                [
                    (65, UNIT + 5120, 1024),
                    (65, UNIT, 1024),
                    (2, UNIT, 1024),
                    (65, UNIT + 6144, 1024),
                    (65, UNIT + 11265, 1024),
                    (65, UNIT + 13000, 512),
                    (3, UNIT, 1024),
                ][j]
            } else {
                (
                    [65, 65, 65, 2, 63, 3][next() as usize % 6],
                    UNIT + 1024 * (next() % 16),
                    [0, 1, 512, 1024, 2048][next() as usize % 5],
                )
            };
            let p = Pointer {
                file,
                offset,
                length,
                checksum: 0,
            };
            images.push(p.encode());
            data.extend([
                file as u64,
                offset,
                length as u64,
                files.get(&file).filter(|f| f.values).map_or(0, |f| f.end),
            ]);
        }
        let pointers = images.iter().map(Vec::as_slice).collect::<Vec<_>>();
        let g = Gather::planned(&files, &pointers, Joins { joined, gap, total });
        let spans = g
            .extents
            .iter()
            .zip(&g.left)
            .flat_map(|(&(f, o, l), &n)| [f as u64, o, l, n as u64])
            .collect::<Vec<_>>();
        let loans = g
            .places
            .iter()
            .flat_map(|p| p.map_or([0, 0], |(n, w)| [n as u64 + 1, w]))
            .collect::<Vec<_>>();
        let bytes =
            |d: Vec<u64>| literal(&d.into_iter().flat_map(u64::to_le_bytes).collect::<Vec<_>>());
        case("detachedplan", i);
        println!("\treturn sw_test_value_extents(data: {}, spans: {}, loans: {}, joined: {joined}, gap: {gap}, total: {total})",bytes(data),bytes(spans),bytes(loans));
    }
}
