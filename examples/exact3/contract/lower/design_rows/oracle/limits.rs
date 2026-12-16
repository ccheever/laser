// Native storage stress cases. The original APIs do not expose scratch
// buffers, malformed request IDs or these intermediate instruction tapes.
include!("abi/rows.rs");

#[test]
fn nested_let_slots() {
    let depth = 65_536;
    let mut kinds = [6, 3].repeat(depth);
    kinds.push(8);
    let mut code = vec![0; 4 * kinds.len()];
    let mut calls = vec![0; 10 * kinds.len()];
    let result = cl_rows_calls(&kinds, &mut code, &mut calls).unwrap();
    let count = u64::try_from(4 * depth + 2).unwrap();
    let last = u64::try_from(3 * depth + 2).unwrap();
    assert_eq!(result, (last << 32) | count);
    for level in 0..depth {
        let enter = level * 3;
        let leave = 4 * depth + 1 - level;
        assert_eq!(calls[enter * 5], 10);
        assert_eq!(calls[enter * 5 + 2], u32::try_from(enter).unwrap());
        assert_eq!(calls[leave * 5], 11);
        assert_eq!(calls[leave * 5 + 2], u32::try_from(enter + 3).unwrap());
    }
    calls.pop();
    assert_eq!(
        cl_rows_calls(&kinds, &mut code, &mut calls).unwrap(),
        u64::MAX
    );
}

#[test]
fn class_product_and_output_precedence() {
    let depth = 13u32;
    let attrs = [0, 5, 0, 3, 0].repeat(depth as usize);
    let leaves = [5, 0, 0, 1, 5, 6, 1, 5, 6];
    let expected = depth + depth * (1 << depth);
    let mut ids = vec![u32::MAX; expected as usize];
    let read = |end, dst: &mut [u32]| {
        cl_control_roles_all(b"classA", &attrs, &leaves, &[5, 6, 0, 1], 0, end, dst).unwrap()
    };
    assert_eq!(read(depth, &mut ids), expected);
    assert!(ids[..depth as usize].iter().copied().eq(0..depth));
    assert!(ids[depth as usize..].iter().all(|&id| id == 0));
    ids.pop();
    assert_eq!(read(depth, &mut ids), u32::MAX);
    assert_eq!(read(u32::MAX, &mut []), u32::MAX - 1);
}

#[test]
fn long_reverse_chain() {
    let n = 100_000u32;
    let mut edges = Vec::new();
    for i in 1..n {
        edges.extend([i - 1, i]);
    }
    edges.extend([n - 1, 0]);
    let mut hit = vec![0; n as usize];
    assert_eq!(cl_rows_reach(&[0, 0], &edges, &mut hit).unwrap(), n);
    assert!(hit.iter().all(|&b| b == 1));
    edges.push(u32::MAX);
    assert_eq!(cl_rows_reach(&[0], &edges, &mut hit).unwrap(), u32::MAX);
    edges.push(0);
    assert_eq!(cl_rows_reach(&[0], &edges, &mut hit).unwrap(), u32::MAX);
}

#[test]
fn order_and_prior_selection() {
    let n = 2048u32;
    let mut sites = vec![];
    let mut spans = vec![];
    let mut after = vec![];
    for i in 0..n {
        sites.extend([i, i, i, i, 0, u32::MAX - i, i]);
        spans.extend([0, i, 0, 1]);
        after.push(i)
    }
    let mut prior = vec![0; n as usize];
    assert_eq!(cl_rows_before(&after, &sites, &mut prior).unwrap(), n);
    assert!(prior.iter().copied().eq(0..n));
    let before = vec![1; n as usize];
    let mut dst = vec![0; 2 * n as usize];
    assert_eq!(
        cl_rows_check(&after, &sites, &spans, &before, &mut dst).unwrap(),
        n
    );
    for (pair, i) in dst.chunks_exact(2).zip((0..n).rev()) {
        assert_eq!(pair, [i, i]);
    }
    dst.pop();
    assert_eq!(
        cl_rows_check(&after, &sites, &spans, &before, &mut dst).unwrap(),
        u32::MAX
    );
    sites[0] = u32::MAX;
    assert_eq!(
        cl_rows_first_failing(&after, &sites, &spans, true, &mut []).unwrap(),
        0
    );
    assert_eq!(
        cl_rows_first_failing(&after, &sites, &spans, false, &mut []).unwrap(),
        u32::MAX
    );
}

#[test]
fn shared_storage_limits() {
    let count = 65_536u32;
    let n = count as usize;
    let ids = (0..count).collect::<Vec<_>>();
    let mut dst = vec![0; n];
    let mut flags = [0];
    let mut answer = [u32::MAX];
    let mut row = [1, 0, u32::MAX, 1, 8, 0, count];
    for (mode, expected) in [(0, 0), (count - 1, count - 1), (count, 1), (u32::MAX, 1)] {
        assert_eq!(
            cl_rows_theme(u64::MAX, &row, &ids, mode, &mut flags, &mut answer).unwrap(),
            1
        );
        assert_eq!(flags, [1]);
        assert_eq!(answer, [expected]);
    }
    row[6] = u32::MAX;
    assert_eq!(
        cl_rows_theme(u64::MAX, &row, &ids, 0, &mut flags, &mut answer).unwrap(),
        u32::MAX
    );
    let mut decl = Vec::new();
    for i in 0..count {
        decl.extend([i + 1, i, i + 1]);
    }
    let names = vec![b'a'; n];
    let read = |source, dst: &mut [u32]| {
        cl_rows_class(
            &names,
            &decl,
            &ids,
            b"a",
            source,
            &[],
            &[],
            &mut [0; 6],
            &mut [0; 5],
            dst,
        )
        .unwrap()
    };
    assert_eq!(read(u32::MAX, &mut dst), 2);
    assert_eq!(dst[0], count - 1);
    assert_eq!(read(0, &mut dst), 2);
    assert_eq!(dst[0], 0);
    assert_eq!(read(count, &mut []), 0);
    assert_eq!(read(1, &mut []), u32::MAX);
    let mut offers = vec![];
    for i in 0..count {
        offers.extend([i, u32::MAX, u32::MAX, u32::MAX, i, i, i, i]);
    }
    let mut places = vec![0; n * 6];
    let mut rows = [0; 6];
    let keys = [1, 0, 0, 2, 0, 0].repeat(n);
    assert_eq!(
        cl_rows_materialize(&keys, &offers, &mut dst, &mut rows, &mut places).unwrap(),
        1
    );
    assert_eq!(rows, [0, 0, u32::MAX, u32::MAX, u32::MAX, count]);
    for (place, i) in places.chunks_exact(6).zip(0..count) {
        assert_eq!(place, [i, i, 0, i, i, i]);
    }
    places.pop();
    assert_eq!(
        cl_rows_materialize(&keys, &offers, &mut dst, &mut rows, &mut places).unwrap(),
        u32::MAX
    );
}

#[test]
fn lexical_slot_boundary() {
    for depth in [0u32, 1, 65_534, 65_535, 65_536] {
        let mut calls = Vec::new();
        let mut ends = Vec::new();
        calls.extend([3, 0, 0, 0, 0]);
        ends.push(0);
        for i in 0..depth {
            calls.extend([6, i, i, 1, 0]);
            ends.push(i + 1);
        }
        calls.extend([8, depth, depth, 0, 0]);
        ends.push(depth + 1);
        for i in (0..depth).rev() {
            calls.extend([11, i, i + 1, 0, 0]);
            ends.push(depth + 1);
        }
        let size = depth as usize;
        let mut dst = vec![42; size + 1];
        let n = cl_rows_lexical(
            &calls,
            &vec![0; size + 1],
            &ends,
            &mut vec![0; 7 + 4 * size],
            &mut vec![0; 4 * size],
            &mut dst,
        )
        .unwrap();
        assert_eq!(n, 2 * depth + 3);
        assert_eq!(dst[size], if depth == 0 { u32::MAX } else { 1 });
    }
}

#[test]
fn messages_and_atomic_refusals() {
    let count = 65_536;
    let selected = vec![0; 2 * count];
    let mut origins = vec![u32::MAX; count];
    let mut words = vec![42; 9 * count];
    let mut bytes = vec![0; 3 * count];
    for len in [0, 3 * count - 1, 3 * count] {
        let n = cl_rows_messages(
            &selected,
            &[0; 7],
            &[7, 3, 4, 5],
            &[0, 1, 3],
            b"xok",
            &mut origins,
            &mut words,
            &mut bytes[..len],
        )
        .unwrap();
        if len < bytes.len() {
            assert_eq!(n, u32::MAX);
            assert!(origins.iter().all(|&id| id == u32::MAX));
            assert!(words.iter().all(|&w| w == 42));
            assert!(bytes.iter().all(|&b| b == 0));
        } else {
            assert_eq!(n as usize, count);
            assert!(origins.iter().all(|&id| id == 0));
            assert!(bytes.chunks_exact(3).all(|s| s == b"xok"));
            for (i, d) in words.chunks_exact(9).enumerate() {
                let p = 3 * i as u32;
                assert_eq!(d, [p, p + 1, p + 1, p + 3, 7, 3, 4, 5, 0]);
            }
        }
    }
}

#[test]
fn declared_catalog_reuse() {
    let n: usize = 65_536;
    let mut ends = Vec::new();
    let mut text = Vec::new();
    for i in 0..n {
        text.extend(format!("Face{i:05}").bytes());
        ends.extend([u32::try_from(text.len()).unwrap(), 0]);
    }
    text.resize(2 * text.len(), 0);
    let mut names = vec![0; 8 * n + 4];
    let mut slots = vec![0; 12 * n + 4];
    let mut exact = vec![0; n];
    let mut book = [0; 3];
    assert_eq!(
        cl_rows_catalog(
            u64::MAX,
            &ends,
            &[],
            &mut text,
            &mut names,
            &mut slots,
            &mut book,
            &mut exact
        )
        .unwrap(),
        n as u32 + 1
    );
    for i in (0..n).rev() {
        text.truncate(book[2] as usize);
        text.extend(format!("faCE{i:05}").bytes());
        assert_eq!(
            cl_rows_declared(u64::MAX, &book, &exact, &mut text, &mut names, &mut slots).unwrap(),
            i as u32 + 2
        );
    }
}

#[test]
fn row_check_long_ancestor_chain() {
    let within = (0..65_536u32).collect::<Vec<_>>();
    let mut verdict = [u32::MAX];
    let mut passed = [0];
    let mut cursor = [0; 12];
    let mut reply = Vec::new();
    for i in 0..=within.len() + 2 {
        let op = cl_rows_ask(
            u64::MAX,
            0,
            0,
            0,
            false,
            true,
            true,
            b"color",
            &within,
            &[1],
            &reply,
            &mut cursor,
            &mut verdict,
            &mut passed,
        )
        .unwrap();
        if i < within.len() {
            assert_eq!(op, 8);
            assert_eq!(cursor[9], i as u64);
        } else if i == within.len() {
            assert_eq!(op, 9);
        } else if i == within.len() + 1 {
            assert_eq!(op, 5);
            assert_eq!(cursor[5], 65536);
        } else {
            assert_eq!(op, 11);
            assert_eq!(verdict, [u32::MAX - 1]);
            assert_eq!(passed, [1]);
        }
        reply.clear();
        reply.extend([op as u64, i as u64, i as u64, u32::MAX as u64, 0]);
    }
}
