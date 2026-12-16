// Bit-at-a-time snapshot oracle for small graphs. A self edge sees the
// old input until every contribution for that row has been evaluated.
fn snapshots(g: &Graph) -> Vec<State> {
    let mut s = g.empty();
    let mut log = vec![];
    for _ in 0..g.budget() {
        let old = s.clone();
        for (i, &[a, b, start, end]) in g.rows.iter().enumerate().rev() {
            for bit in 0..256u32 {
                let j = (bit / 64) as usize;
                let mask = 1u64 << (bit % 64);
                let has = |t: u32| t != u32::MAX && s[0][t as usize / 4][j] & mask != 0;
                let normal = (has(a) || has(b)) && g.defs[i][j] & mask == 0;
                let exception = g.edges[start as usize / 2..end as usize / 2]
                    .iter()
                    .any(|&[h, r]| r != bit && has(h));
                if normal || exception {
                    s[1][i][j] |= mask;
                }
                if normal || exception || g.uses[i][j] & mask != 0 {
                    s[0][i][j] |= mask;
                }
            }
        }
        log.push(s.clone());
        if s == old {
            return log;
        }
    }
    panic!("snapshot oracle did not converge");
}

fn graph(n: usize) -> Graph {
    Graph {
        rows: vec![[u32::MAX, u32::MAX, 0, 0]; n],
        edges: vec![],
        uses: vec![[0; 4]; n],
        defs: vec![[0; 4]; n],
    }
}

// @ref LLP 0046.044.000#revision — identical inputs for graph replay and
// native controls. Single masks are observable before any second merge.
fn unusual(mut visit: impl FnMut(&Graph, &[State])) {
    let empty = graph(0);
    visit(&empty, &snapshots(&empty));
    for r in [0, 63, 64, 127, 128, 191, 192, 255, 256, u32::MAX] {
        let mut g = graph(1);
        g.rows[0][3] = 2;
        g.edges.push([0, r]);
        g.uses[0] = [u64::MAX; 4];
        visit(&g, &snapshots(&g));
    }
    let mut g = graph(3);
    g.rows = vec![[4, 4, 0, 4], [0, 8, 4, 6], [8, u32::MAX, 6, 6]];
    g.edges = vec![[8, 255], [4, 256], [0, 65535]];
    g.defs[0] = [u64::MAX; 4];
    g.uses[2] = [1, 2, 3, 1 << 63];
    g.uses[1] = [0, 4, 5, 1 << 63];
    visit(&g, &snapshots(&g));
}
