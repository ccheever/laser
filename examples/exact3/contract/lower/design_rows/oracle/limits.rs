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
