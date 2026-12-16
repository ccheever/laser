// Native owner boundary, using the same generated bindings as the engine.
mod owner {
    include!(concat!(env!("SNAPSHOT_ABI"), "/snapshot_mount.rs"));
}
mod walk {
    include!(concat!(env!("SNAPSHOT_ABI"), "/snapshot_builder.rs"));
}
use owner::host::Session;

fn projection() -> Session {
    let mut s = Session::new(1).unwrap();
    s.create(0).unwrap();
    assert!(s.begin(0).unwrap());
    s
}

fn frames(s: &mut Session, words: &[u32], payloads: &[u32]) {
    for (i, f) in words.chunks_exact(7).enumerate() {
        let value = payloads.get(i).copied().unwrap_or(0);
        assert_eq!(
            s.push_frame(0, f[1], f[0], f[2], f[3], value, 0, 0, f[4], f[6])
                .unwrap(),
            1 + i as u32
        );
    }
}

fn scope(fault: &str, f: &[u32], p: &[u32], b: &[u32], leaf: u32, expected: &[u32], root: u32) {
    let mut s = projection();
    frames(&mut s, f, p);
    for entry in b.chunks_exact(4) {
        if fault != "omit-binding" {
            assert!(s.bind(0, entry[0], entry[1], entry[2], entry[3]).unwrap());
        }
    }
    let mut links = vec![0; f.len()];
    let mut values = vec![0; p.len()];
    let mut entries = vec![0; b.len()];
    for (i, &want) in expected.iter().enumerate() {
        let query = i as u32 % 7;
        let key = i as u32 / 7;
        let answer = if query < 4 {
            1 + s
                .read_scope(
                    0,
                    leaf,
                    query,
                    key,
                    false,
                    &mut links,
                    &mut values,
                    &mut entries,
                )
                .unwrap()
        } else {
            let handle = s.lookup(0, leaf, query, key).unwrap();
            if handle == 0 {
                0
            } else if fault == "replace-binding" {
                100
            } else {
                i64::from(handle) + 1
            }
        };
        assert_eq!(
            answer,
            i64::from(want),
            "stock scope mismatch at {leaf} {query} {key}"
        );
    }
    assert_eq!(
        s.read_scope(0, leaf, 0, 0, true, &mut links, &mut values, &mut entries)
            .unwrap(),
        i64::from(root)
    );
}

fn builder(
    fault: &str,
    d: &[u32],
    r: &[u32],
    sub: &[u32],
    expected: &[u32],
    paths: &[u32],
    list: u32,
    region: u32,
    pairs: &[u32],
) {
    let mut s = projection();
    let mut sites = vec![0; expected.len()];
    let mut chain = vec![0; 1024];
    let mut progress = [0; 4];
    assert_eq!(
        walk::ce_snapshot_build_roots(
            d,
            r,
            sub,
            &mut [0; 512],
            &mut sites,
            &mut chain,
            &mut progress
        )
        .unwrap(),
        0
    );
    chain.truncate(7 * progress[1] as usize);
    frames(&mut s, &chain, &[]);
    for v in sites.chunks_exact(5) {
        let id = s.mount(0, v[0], v[2], 0).unwrap();
        assert_ne!(id, 0);
        if v[3] != 0 {
            assert!(s.list_begin(0, id, v[4]).unwrap());
        }
        if fault != "omit-operation" {
            assert!(s.append_op(0, u32::MAX - id).unwrap());
        }
    }
    if list != 0 {
        let mut got = [0; 64];
        let n = walk::ce_snapshot_collection_rows(&sites, &chain, list, region, &mut got).unwrap();
        assert!(n >= 0);
        for pair in got[..2 * n as usize].chunks_exact(2) {
            assert!(s.list_add(0, list, pair[0], pair[1]).unwrap());
        }
    }
    let mut batch = vec![0; s.pending(0).unwrap() as usize];
    assert!(s.batch(0, &mut batch).unwrap());
    if fault == "replace-operation" {
        batch.fill(0);
    }
    assert_eq!(batch.len(), expected.len() / 5, "stock operation mismatch");
    assert!(s.publish(0, true, !batch.is_empty()).unwrap());
    let mut cursor = 0;
    let mut collection = Vec::new();
    for (i, v) in expected.chunks_exact(5).enumerate() {
        let id = 1 + i as u32;
        assert_eq!(batch[i], u32::MAX - id, "stock operation mismatch");
        assert_eq!(s.resolve(0, id).unwrap(), id);
        assert_eq!(s.reverse(0, id, true).unwrap(), i64::from(id));
        let mut view = [0; 7];
        assert!(s.view(0, id, &mut view).unwrap());
        assert_eq!([view[0], view[4], view[5]], [v[0], v[3], v[4]]);
        let depth = s.branch_depth(0, view[1]).unwrap() as usize;
        let mut steps = vec![0; 3 * depth];
        let n = s
            .path(
                0,
                view[1],
                false,
                &mut vec![0; 7 * depth],
                &mut vec![0; depth],
                &mut steps,
            )
            .unwrap();
        assert_eq!(n, i64::from(v[2]));
        for row in steps[..3 * n as usize].chunks_exact(3).rev() {
            assert_eq!(row, &paths[cursor..cursor + 3]);
            cursor += 3;
        }
        let mut link = view[6];
        while link != 0 {
            let mut row = [0; 3];
            assert!(s.list_next(0, link, &mut row).unwrap());
            collection.extend([row[0], row[1]]);
            link = row[2];
        }
    }
    assert_eq!(cursor, paths.len());
    assert_eq!(collection, pairs);
}

include!(env!("SNAPSHOT_CASES"));

// Replay the ResourcePart values and read opcodes recorded by stock DevScope.
fn resource_scope(fault: &str, input: &[u32], values: &[u32], opcodes: &[u32]) {
    let mut s = projection();
    assert!(s.hold(0, 0, 0, 0.0).unwrap());
    let value = input[0] * 5;
    let failure = input[2] * 12;
    assert!(s
        .add_resource(0, value, failure, false, input[1] != 0, input[3] != 0)
        .unwrap());
    if input[4] != 0 && fault != "omit-tail" {
        assert!(s.put_tail(0, 0, 6, 7, 8, 9, 10).unwrap());
    }
    let mutation = if input[6] != 0 && input[7] == 0 {
        11
    } else {
        0
    };
    assert!(s.add_mutation(0, input[5] != 0, mutation).unwrap());
    for (part, &op) in opcodes.iter().enumerate() {
        let mut reply = if fault == "omit-resource" {
            0
        } else {
            s.resource(0, 0, part as u32).unwrap()
        };
        if fault == "replace-resource" || (part >= 4 && fault == "replace-tail") {
            reply = (reply & !0xffff_ffff) | 4;
        }
        let expected = (u64::from(op) << 32) | u64::from(values[part] + 1);
        assert_eq!(reply, expected, "stock resource mismatch at {part}");
    }
    for query in 0..3 {
        let h = if fault == "omit-mutation" {
            0
        } else {
            s.mutation(0, 0, query).unwrap()
        };
        let reply = if fault == "replace-mutation" { 2 } else { h };
        let expected = match (query, values[9 + query as usize]) {
            (2, 3) => 11,
            (_, v) => v + 2,
        };
        assert_eq!(reply, expected, "stock mutation mismatch at {query}");
    }
}
