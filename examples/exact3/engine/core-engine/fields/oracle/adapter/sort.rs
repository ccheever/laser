// Every loan is bounded by page, even if the full list needs a usize.
// K sorts each page and reports how much of each input loan it consumed.
fn fields_sort(order: &[u32], tables: &mut [u32], keys: &mut [u64], page: usize) {
    let n = keys.len();
    assert_eq!(tables.len(), n);
    if n <= page {
        assert_eq!(fields_bindings::ce_sort_removals(order, tables, keys).unwrap(), 0);
        return;
    }
    for (t, k) in tables.chunks_mut(page).zip(keys.chunks_mut(page)) {
        assert_eq!(fields_bindings::ce_sort_removals(order, t, k).unwrap(), 0);
    }
    let mut ts = vec![0; page];
    let mut ks = vec![0; page];
    let mut width = page;
    while width < n {
        for base in (0..n).step_by(2 * width) {
            let mid = (base + width).min(n);
            let end = (mid + width).min(n);
            if mid == end { break }
            // Only the left run must be saved. The unread right run never
            // starts before the next output position.
            let lt = tables[base..mid].to_vec();
            let lk = keys[base..mid].to_vec();
            let (mut a, mut b, mut out) = (0, mid, base);
            while a < lt.len() && b < end {
                let x = (a + page).min(lt.len());
                let y = (b + page).min(end);
                let used = fields_bindings::ce_fields_merge_page(
                    order, &lt[a..x], &tables[b..y], &lk[a..x], &keys[b..y], &mut ts, &mut ks,
                ).unwrap();
                let (l, r) = ((used >> 32) as usize, used as u32 as usize);
                let count = l + r;
                assert!(count > 0 && l <= x - a && r <= y - b);
                tables[out..out+count].copy_from_slice(&ts[..count]);
                keys[out..out+count].copy_from_slice(&ks[..count]);
                a += l;
                b += r;
                out += count;
            }
            tables[out..b].copy_from_slice(&lt[a..]);
            keys[out..b].copy_from_slice(&lk[a..]);
        }
        width *= 2;
    }
}
