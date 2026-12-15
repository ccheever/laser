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
