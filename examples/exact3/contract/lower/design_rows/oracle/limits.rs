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
