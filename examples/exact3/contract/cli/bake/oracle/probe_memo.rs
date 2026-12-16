pub fn memo_case(r: &mut BakedSession, seed: u32, turns: u32) {
    let eval = &mut r.eval;
    let n = eval.cached_derives.borrow().len();
    assert!(n >= 2);
    let mut loan = (n as u32).to_le_bytes().to_vec();
    let mut command = |op: u8, id: usize| {
        loan.push(op);
        loan.extend((id as u32).to_le_bytes());
    };
    command(0, 0);
    eval.cached_derives.borrow_mut().fill(None);
    let mut answer = u32::MAX;
    for i in 0..turns {
        let v = seed.rotate_right(3 * i);
        let id = (v as usize >> 1) % n;
        if v & 7 == 7 {
            eval.cached_derives.borrow_mut().fill(None);
            command(0, 0);
            answer = u32::MAX;
            continue;
        }
        let count = eval.cached_derives.borrow().iter().flatten().count();
        eval.slots[0] = Value::Number(count as f64);
        command(1, id);
        if v & 7 == 6 {
            answer = eval.cached_derives.borrow()[id]
                .as_ref()
                .map_or(!0, |x| x.as_number().unwrap() as u32);
            continue;
        }
        let got = eval.eval_derive(&r.plan, id).unwrap();
        answer = got.as_number().unwrap() as u32;
        // A new value is published exactly once on a miss.
        if answer == count as u32 {
            command(2, id);
        }
    }
    let slots = eval.cached_derives.borrow();
    let mut expected = answer.to_le_bytes().to_vec();
    expected.extend((slots.iter().flatten().count() as u32).to_le_bytes());
    for x in slots.iter() {
        expected.extend(
            x.as_ref()
                .map_or(!0, |v| v.as_number().unwrap() as u32)
                .to_le_bytes(),
        );
    }
    crate::vector("memo", &loan, &expected);
}

// Observe publication of an actual VM result. The enclosing bytes are
// the two shared rows and the pool of canonical Plan Value loans.
pub fn lease_case(r: &mut BakedSession, seed: u32, op: u32, value: Value) {
    let eval = &mut r.eval;
    let n = eval.cached_derives.borrow().len() as u32;
    let key = seed % n;
    eval.cached_derives.borrow_mut().fill(None);
    let mut empty = seam_bytes([!0, 0]);
    empty.extend(seam_bytes(std::iter::repeat_n(!0, n as usize)));
    empty.resize(8 + 8 * n as usize, 0);
    if op == 0 {
        crate::vector("leases", &seam_bytes([0, 0, n, 0]), &empty);
        return;
    }
    eval.slots[0] = value;
    let answer = eval.eval_derive(&r.plan, key as usize).unwrap();
    let bytes = answer.to_bytes();
    let mut saved = empty.clone();
    saved[..8].copy_from_slice(&seam_bytes([0, 1]));
    let at = 8 + 4 * key as usize;
    saved[at..at + 4].copy_from_slice(&0u32.to_le_bytes());
    saved.extend((bytes.len() as u32).to_le_bytes());
    saved.extend(&bytes);
    if op == 2 {
        let mut b = seam_bytes([2, key, n, empty.len() as u32]);
        b.extend(empty);
        b.extend(bytes);
        crate::vector("leases", &b, &saved);
    } else {
        eval.slots[0] = Value::Unit;
        let mut b = seam_bytes([1, key, n, saved.len() as u32]);
        b.extend(saved);
        let got = eval.eval_derive(&r.plan, key as usize).unwrap();
        assert_eq!(got.to_bytes(), bytes);
        crate::vector("leases", &b, &got.to_bytes());
    }
}
