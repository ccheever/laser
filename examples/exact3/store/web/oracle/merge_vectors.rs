pub(super) fn cases() {
    // The stop decision at each relation of appended bytes to the stop.
    {
        use super::super::parts::Cutter;
        let mut i = 0;
        for total in [0, 1, 99, 100, 101, u64::MAX] {
            for stop in [0, 1, 100, u64::MAX] {
                for outputs in [0, 1, 2] {
                    let mut store = super::example();
                    let p = store.parts.as_mut().unwrap();
                    let mut out = p.appends(0, 0);
                    out.written = [total, 0, 0];
                    let mut writer = Writer::new(0);
                    for _ in 0..outputs {
                        writer.output.push(Part::default());
                    }
                    let families = p.families.clone();
                    let cutter = Cutter::new(p.limits(), &families, &[]);
                    let got = stopped(stop, &out, &mut writer, &cutter, &mut vec![]).is_some();
                    super::case("walkstopgrid", i);
                    i += 1;
                    println!("\treturn sw_walking_stopped(total: {total}, stop: {stop}, outputs: {outputs})=={got}");
                }
            }
        }
    }
    use super::{case, example, values::Pointer, write::Encoder, Fixture, RunFile};
    use crate::space::literal;
    for (i, (a, b)) in [(0, 1), (1, 2), (2, 5), (5, 5), (6, 7), (7, 8), (9, 14)]
        .into_iter()
        .enumerate()
    {
        let mut old = Part {
            first: vec![2],
            last: vec![5],
            ..Default::default()
        };
        let part = Part {
            first: vec![a],
            last: vec![b],
            ..Default::default()
        };
        let got = overlaps(&[std::slice::from_ref(&old)], &part);
        case("nativeworkoverlap", i);
        println!("\treturn (sw_merge_overlap(first: {}, last: {}) and sw_merge_overlap(first: {}, last: {}))=={got}",literal(&part.first),literal(&old.last),literal(&old.first),literal(&part.last));
        old.first.clear();
    }
    for (i, (log, key, pointed)) in [
        (0, 1, true),
        (1, 1, true),
        (1, 1, false),
        (2, 1, true),
        (2, 1, false),
        (1, 2, true),
        (1, 2, false),
    ]
    .into_iter()
    .enumerate()
    {
        let mut store = example();
        let p = store.parts.as_mut().unwrap();
        let mut host = Fixture::new();
        let mut file = super::super::run_header(0, 123, false);
        file.resize(4096, 0);
        let mut writer = Encoder::new(p.wide.clone());
        let value = if pointed {
            Pointer {
                file: 7,
                offset: 4096,
                length: 100,
                checksum: 123,
            }
            .encode()
        } else {
            vec![1]
        };
        writer.push(&[key], Some(&value), None, pointed).unwrap();
        let (bytes, mut part, _) = writer.finish(1).unwrap();
        part.file = 9;
        part.offset = 4096;
        file.extend(bytes);
        p.files
            .insert(9, RunFile::stated(9, 123, file.len() as u64, 0));
        host.bytes.borrow_mut().insert(9, file);
        let mut merge = Merge::new(0..usize::from(log != 0), &[&[part]], &[(0, 0)], 0);
        let mut changes = vec![];
        let Poll::Ready(Some((chosen, _, _, form))) = merge
            .next(p, &mut host, &[(&[log], None)], &mut changes)
            .unwrap()
        else {
            panic!()
        };
        let winner = form != Form::Log;
        let release = if !changes.is_empty() {
            2
        } else if merge.chains[0].entry().is_none() {
            1
        } else {
            0
        };
        case("nativeworkmerge", i);
        println!(
            "\tif sw_merge_first(key: {}, best: {}, have: {})!={winner}: return false",
            literal(&[key]),
            literal(&[log]),
            log != 0
        );
        println!("\treturn sw_merge_release(key: {}, chosen: {}, winner: {winner}, pointer: {pointed})=={release}",literal(&[key]),literal(&chosen));
    }
}
