fn expert(g: &Slices<'_>, s: &mut State, limit: u64) -> u64 {
    #[inline(always)]
    fn fallthrough(a: u32, b: u32, start: u32, end: u32, i: usize) -> bool {
        // The producer guarantees that 4*n fits in u32. Pack the two
        // successors for a single comparison on the common linear path.
        let successors = a as u64 | ((b as u64) << 32);
        let expected = ((i + 1) * 4) as u64 | 0xffff_ffff_0000_0000;
        successors == expected && start == end
    }
    #[inline(always)]
    fn union(a: Row, b: Row) -> Row {
        std::array::from_fn(|j| a[j] | b[j])
    }
    #[inline(always)]
    fn minus(a: Row, b: Row) -> Row {
        std::array::from_fn(|j| a[j] & !b[j])
    }
    #[inline(always)]
    fn other(inc: &[Row], g: &Slices<'_>, [a, b, start, end]: [u32; 4], i: usize) -> Row {
        let mut v = if a != u32::MAX {
            inc[(a / 4) as usize]
        } else {
            [0; 4]
        };
        if b != u32::MAX {
            v = union(v, inc[(b / 4) as usize]);
        }
        v = minus(v, g.defs[i]);
        if start != end {
            for &[h, reg] in &g.edges[(start / 2) as usize..(end / 2) as usize] {
                let mut row = inc[(h / 4) as usize];
                if reg < 256 {
                    row[(reg / 64) as usize] &= !(1u64 << (reg % 64));
                }
                v = union(v, row);
            }
        }
        v
    }
    let [inc, aft] = s;
    let n = g.rows.len();
    if limit == u64::MAX
        || g.defs.len() != n
        || g.uses.len() != n
        || inc.len() != n
        || aft.len() != n
        || inc.as_flattened().iter().fold(0, |a, &b| a | b)
            | aft.as_flattened().iter().fold(0, |a, &b| a | b)
            != 0
    {
        return u64::MAX;
    }
    if limit == 0 {
        return 0;
    }
    // The first pass starts from zero, and incoming includes every after
    // bit. A nonzero incoming word witnesses change in at least one row.
    let mut next = [0; 4];
    let mut changed = [0; 4];
    for i in (0..n).rev() {
        let row @ [a, b, start, end] = g.rows[i];
        let value = if fallthrough(a, b, start, end, i) {
            minus(next, g.defs[i])
        } else {
            other(inc, g, row, i)
        };
        next = union(value, g.uses[i]);
        aft[i] = value;
        inc[i] = next;
        changed = union(changed, next);
    }
    if changed.into_iter().fold(0, |a, b| a | b) == 0 {
        return 1;
    }
    // From now on incoming == after | uses at each pass boundary.
    // An unchanged after therefore implies an unchanged incoming.
    for pass in 2..=limit {
        let mut changed = false;
        let mut dirty = false;
        for i in (0..n).rev() {
            let row @ [a, b, start, end] = g.rows[i];
            let value = if fallthrough(a, b, start, end, i) {
                // The only successor was unchanged on this pass, so this
                // row would repeat the previous pass's exact computation.
                if !dirty {
                    continue;
                }
                minus(next, g.defs[i])
            } else {
                other(inc, g, row, i)
            };
            let prev = aft[i];
            dirty = (value[0] ^ prev[0])
                | (value[1] ^ prev[1])
                | (value[2] ^ prev[2])
                | (value[3] ^ prev[3])
                != 0;
            if dirty {
                changed = true;
                next = union(value, g.uses[i]);
                aft[i] = value;
                inc[i] = next;
            }
        }
        if !changed {
            return pass;
        }
    }
    0
}
