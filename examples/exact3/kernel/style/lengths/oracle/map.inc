// The same handle map backs node properties and retained rows.
// A moved slot can carry a Comparison whose Rust owner cannot be copied.
pub fn lookup(rows: &[(StyleId, Unit, f32)], id: StyleId) -> Option<(Unit, f32)> {
    let mut keys = [0; 256];
    for (dst, row) in keys.iter_mut().zip(rows) {
        *dst = row.0.bit()
    }
    let found = k::ks_pt_position(&keys[..rows.len()], id.bit()).unwrap();
    (found >> 32 != 0).then(|| {
        let row = &rows[found as u32 as usize];
        (row.1.clone(), row.2)
    })
}
pub fn update(rows: &mut Vec<(StyleId, Unit, f32)>, id: StyleId, v: Option<(Unit, f32)>) {
    let n = rows.len();
    let mut keys = [0; 256];
    let mut handles = [0; 256];
    for (i, row) in rows.iter().enumerate() {
        keys[i] = row.0.bit();
        handles[i] = i as u32;
    }
    let new = v.as_ref().map_or(u32::MAX, |_| n as u32);
    let result = k::ks_pt_update(&mut keys, &mut handles, n as u32, id.bit(), new).unwrap();
    assert_ne!(result, u64::MAX);
    let mut payloads: [Option<(StyleId, Unit, f32)>; 257] = [const { None }; 257];
    for (slot, value) in payloads.iter_mut().zip(rows.drain(..)) {
        *slot = Some(value)
    }
    payloads[n] = v.map(|(u, f)| (id, u, f));
    for i in 0..(result >> 32) as usize {
        let row = payloads[handles[i] as usize].take().unwrap();
        assert_eq!(keys[i], row.0.bit());
        rows.push(row);
    }
    if result as u32 != u32::MAX {
        drop(payloads[result as u32 as usize].take().unwrap())
    }
}

pub fn register(expr: &crate::style::Comparison) -> u32 {
    let words = crate::style::calc::bridge::flattened(expr.node().unwrap());
    let mut pool = vec![0; words.len() + 2];
    let mut state = [0; 2];
    let tag = k::ks_len_register(expr.identity() as u64, &words, &mut state, &mut pool).unwrap();
    assert_eq!(tag >> 32, 1);
    tag as u32
}
