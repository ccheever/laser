// @ref LLP 0046.039#revision — native sets and compact row indices.
// Use the original traversal for graphs the compact form cannot hold.
fn compute_liveness(
    insts: &[Inst],
    handlers: &[ExceptionHandler],
    regs: u16,
) -> (Vec<RegSet>, Vec<RegSet>, BTreeMap<usize, usize>) {
    compact(insts, handlers, regs).unwrap_or_else(|| original_liveness(insts, handlers, regs))
}

fn compact(
    insts: &[Inst],
    handlers: &[ExceptionHandler],
    regs: u16,
) -> Option<(Vec<RegSet>, Vec<RegSet>, BTreeMap<usize, usize>)> {
    let n = insts.len();
    flow::words(n, 4)?;
    let index = |t: Option<usize>| match t {
        None => Some(u32::MAX),
        Some(v) if v < n => u32::try_from(v).ok(),
        _ => None,
    };
    let mut map = BTreeMap::new();
    for (i, row) in insts.iter().enumerate() {
        map.insert(row.pc, i);
    }
    let mut rows = Vec::with_capacity(n);
    let mut edges = Vec::new();
    let mut uses = Vec::with_capacity(n);
    let mut defs = Vec::with_capacity(n);
    let mut first = RegSet::EMPTY;
    for (i, row) in insts.iter().enumerate() {
        let (u, d) = op_use_def(row.op, regs);
        uses.push(u);
        defs.push(d);
        first.union_with(u);
        let [a, b] = op_normal_succs(row.op, i, n, &map).map(index);
        let (a, b) = (a?, b?);
        let start = edges.len() as u32;
        for h in handlers {
            if h.try_start as usize <= row.pc
                && row.pc < (h.try_end as usize)
                && let Some(&t) = map.get(&(h.handler_pc as usize))
            {
                flow::words(edges.len().checked_add(1)?, 2)?;
                edges.push((index(Some(t))?, h.exc_reg));
            }
        }
        rows.push((a, b, start, edges.len() as u32));
    }
    let mut incoming = vec![RegSet::EMPTY; n];
    let mut after = vec![RegSet::EMPTY; n];
    assert_eq!(rows.len(), n);
    assert_eq!(defs.len(), n);
    assert_eq!(uses.len(), n);
    loop {
        let mut changes = first.words();
        first = RegSet::EMPTY;
        let mut previous = RegSet::EMPTY;
        for i in (0..n).rev() {
            let (a, b, start, end) = rows[i];
            let (a, b, start, end) = (a as usize, b as usize, start as usize, end as usize);
            let mut result = if a == i + 1 {
                previous
            } else if a == u32::MAX as usize {
                RegSet::EMPTY
            } else {
                incoming[a]
            };
            if b == u32::MAX as usize && start == end {
                result = result.difference(defs[i]);
            } else {
                if b != u32::MAX as usize {
                    result.union_with(incoming[b]);
                }
                result = result.difference(defs[i]);
                for &(t, r) in &edges[start..end] {
                    let mut handler = incoming[t as usize];
                    if let Ok(reg) = u8::try_from(r) {
                        handler.remove(reg);
                    }
                    result.union_with(handler);
                }
            }
            previous = uses[i].union(result);
            for j in 0..4 {
                changes[j] |= result.words()[j] ^ after[i].words()[j];
            }
            incoming[i] = previous;
            after[i] = result;
        }
        if changes == [0; 4] {
            break;
        }
    }
    Some((incoming, after, map))
}
