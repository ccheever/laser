fn token<'a>(p: &'a Plan, name: &str,
    run: fn(&[u8], &[u32], &[u8]) -> Result<u64, crate::styles::ffi::LaserError>
) -> Option<&'a str> {
    let (pool,rows) = tokens(p);
    let span = run(&pool, &rows, name.as_bytes()).unwrap();
    loan(p,&rows,span)
}

fn tokens(p: &Plan) -> (Vec<u8>, Vec<u32>) {
    let mut pool = Vec::new();
    let mut rows = Vec::new();
    for row in p.theme.iter() {
        for id in [row.name, row.value, row.role] {
            rows.push(pool.len().try_into().unwrap());
            pool.extend_from_slice(p.str(id).as_bytes());
            rows.push(pool.len().try_into().unwrap());
        }
        rows.extend([u32::from(row.kind),row.slices.len]);
    }
    (pool,rows)
}

fn loan<'a>(p: &'a Plan, rows: &[u32], span: u64) -> Option<&'a str> {
    if span == u64::from(u32::MAX) { return None }
    let (lo,hi) = (span as u32,(span>>32) as u32);
    // Use the original allocation so the returned loan belongs to Plan.
    for (row,r) in p.theme.iter().zip(rows.chunks_exact(8)) {
        if r[2] <= lo && hi <= r[3] {
            return Some(&p.str(row.value)[(lo-r[2]) as usize..(hi-r[2]) as usize]);
        }
    }
    panic!("unmapped span")
}

fn stacks(plan: &Plan, pool: &mut Vec<u8>) -> (Vec<u32>,Vec<u32>,Vec<u32>) {
    let mut families = Vec::new();
    for f in plan.families.iter() {
        families.push(pool.len().try_into().unwrap());
        pool.extend_from_slice(plan.str(f.name).as_bytes());
        families.push(pool.len().try_into().unwrap());
    }
    let mut ends = Vec::new();
    let mut members = Vec::new();
    for stack in plan.stacks.iter() {
        for id in stack.members.iter() {
            let m = plan.stack_member(id);
            members.push(match m.family {
                Some(f) => 8 + f.0,
                None => (m.kind as u32).wrapping_sub(1),
            });
        }
        ends.push(members.len().try_into().unwrap());
    }
    (families,ends,members)
}

fn themed_input(p: &Plan, field: Field, v: Value, full: bool) -> Value {
    let Some(name) = v.as_str() else { return v };
    let kind = match field {
        Field::Style(StylePropId::COLOR,_) => 1,
        Field::Style(StylePropId::FONT_FAMILY,_) => 2,
        Field::Style(..) => 3,
        Field::HostStyle(..) => 4,
        _ => 0,
    };
    let (mut pool, rows) = tokens(p);
    let mut result = [0; 2];
    let ok = if full {
        crate::styles::ffi::cp_themed_full(&pool,&rows,kind,name.as_bytes(),&mut result)
    } else {
        let (families,ends,members) = stacks(p,&mut pool);
        crate::styles::ffi::cp_themed(&pool,&rows,&families,&ends,&members,kind,name.as_bytes(),&mut result)
    };
    assert!(ok.unwrap());
    match result {
        [0,_] => v,
        [1,span] => Value::str(core::str::from_utf8(&pool[span as u32 as usize..(span>>32) as usize]).unwrap()),
        [2,index] => Value::Number(index as f64),
        _ => unreachable!(),
    }
}
