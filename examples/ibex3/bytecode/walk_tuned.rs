// @ref LLP 0046.037#revision — an independent Rust candidate with
// native RegSet values and row indices, without a foreign call.
fn compute_liveness(
    insts: &[Inst],
    handlers: &[ExceptionHandler],
    regs: u16,
) -> (Vec<RegSet>, Vec<RegSet>, BTreeMap<usize, usize>) {
    let n = insts.len();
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
        let [a, b] = op_normal_succs(row.op, i, n, &map).map(|t| t.unwrap_or(usize::MAX));
        let start = edges.len();
        for h in handlers {
            if h.try_start as usize <= row.pc
                && row.pc < (h.try_end as usize)
                && let Some(&t) = map.get(&(h.handler_pc as usize))
            {
                edges.push((t, h.exc_reg));
            }
        }
        rows.push((a, b, start, edges.len()));
    }
    let mut incoming = vec![RegSet::EMPTY; n];
    let mut after = vec![RegSet::EMPTY; n];
    assert_eq!(rows.len(), n);
    assert_eq!(defs.len(), n);
    assert_eq!(uses.len(), n);
    loop {
        let mut changes = first;
        first = RegSet::EMPTY;
        let mut previous = RegSet::EMPTY;
        for i in (0..n).rev() {
            let (a, b, start, end) = rows[i];
            let mut result = if a == i + 1 {
                previous
            } else if a == usize::MAX {
                RegSet::EMPTY
            } else {
                incoming[a]
            };
            if b == usize::MAX && start == end {
                result = result.difference(defs[i]);
            } else {
                if b != usize::MAX {
                    result.union_with(incoming[b]);
                }
                result = result.difference(defs[i]);
                for &(t, r) in &edges[start..end] {
                    let mut handler = incoming[t];
                    if let Ok(reg) = u8::try_from(r) {
                        handler.remove(reg);
                    }
                    result.union_with(handler);
                }
            }
            previous = uses[i].union(result);
            for j in 0..4 {
                changes.0[j] |= result.0[j] ^ after[i].0[j];
            }
            incoming[i] = previous;
            after[i] = result;
        }
        if changes.is_empty() {
            break;
        }
    }
    (incoming, after, map)
}
