// Compare the packed, unpublished slot store with the public Rust map.
// Each patch is an ordered sequence, including repeat writes to one key.
fn check_slot_storage() {
    use exact_sdui_wire::ScalarValue;
    use std::collections::BTreeMap;
    let mut seed = 0x50175eed;
    let mut held = bridge::Slots::default();
    let mut expected = BTreeMap::new();
    let mut slots = 0;
    let mut changes = 0;
    let mut events = 0;
    let mut sizes = [0u32; 2];
    let mut bytes = [0u8; 128];
    let mut queued = None;
    for i in 0..1_000_000 {
        let start = seed;
        let mut batch = Vec::new();
        if i % 32 == 0 {
            held = bridge::Slots::default();
            expected.clear();
        }
        let old = (held.rows.len() / 3) as u32;
        let mut dirty = false;
        let mut values = Vec::new();
        for j in 0..sample(&mut seed) % 5 {
            let r = sample(&mut seed);
            let key = (r % 8) as u16;
            let v = match (r >> 8) % 7 {
                0 => ScalarValue::Number(f64::from_bits(r as u64)),
                1 => ScalarValue::Number(if j == 0 { -0. } else { 0. }),
                2 => ScalarValue::Number(f64::NAN),
                3 => ScalarValue::Bool(r & 32 != 0),
                4 => ScalarValue::Str("π".into()),
                5 => ScalarValue::Str(String::new()),
                _ => ScalarValue::Str(format!("s{r}")),
            };
            held.push(key.into(), &v).unwrap();
            dirty |= expected.get(&key) != Some(&v);
            batch.push((key, v.clone()));
            values.push(v.clone());
            expected.insert(key, v);
        }
        let mut idx = [0; 8];
        let mut applied = bridge::Slots { rows: vec![0; held.rows.len()], data: vec![0; held.data.len()] };
        let patch = k::sh_apply(&held.rows, old, &[4; 8], &held.data, &mut idx, &mut applied.rows, &mut applied.data).unwrap();
        let status = patch.status;
        assert_eq!(status, (dirty as u32) << 8, "patch {i} seed {start:#x} {batch:?}");
        let mut out = bridge::Slots { rows: vec![0; held.rows.len()], data: vec![0; held.data.len()] };
        let size = k::sh_stage_slots(&held.rows, old, &idx, &held.data, &mut out.rows, &mut out.data).unwrap();
        assert_eq!((patch.words,patch.bytes), (size as u32,(size>>32) as u32));
        assert_eq!((applied.rows,applied.data), (out.rows.clone(),out.data.clone()));
        assert_ne!(size, u64::MAX, "store {i} seed {start:#x} {batch:?}");
        out.rows.truncate(size as u32 as usize);
        out.data.truncate((size >> 32) as usize);
        assert_eq!(out.rows.len(), expected.len() * 3);
        assert_eq!(out.clone().into_map(), expected, "store {i} seed {start:#x} {batch:?}");
        let live: usize = expected.values().map(|v| match v { ScalarValue::Str(s) => s.len(), _ => 0 }).sum();
        assert_eq!(out.data.len(), live);
        held = out;
        slots += 1;

        // Wire images preserve every bit, including signed zero and NaN
        // payloads. Include the IEEE boundary values independently of the
        // random batch so the original seed stream stays unchanged.
        let mut original = bridge::Slots::default();
        for v in &values { original.push(0,v).unwrap(); }
        let scalar = [-0.,0.,f64::INFINITY,f64::NEG_INFINITY,f64::NAN,f64::from_bits(1),f64::from_bits(start)][i%7];
        original.push(0,&ScalarValue::Number(scalar)).unwrap();
        let mut state = vec![start];
        for r in original.rows.chunks_exact(3) { state.extend_from_slice(&r[1..]); }
        state.extend([1,1,0]); // calculated value and an empty series
        let mut words = vec![0;state.len()];
        let mut data = vec![0;original.data.len()];
        let mut rows = vec![u64::MAX;original.rows.len()];
        let snap = k::sh_checkpoint((rows.len()/3) as u32,&state,&original.data,&mut words,&mut data,&mut rows).unwrap();
        assert_eq!((snap.err,snap.words as usize,snap.bytes as usize),(0,state.len(),original.data.len()));
        assert_eq!(words,state);
        assert_eq!(data,original.data);
        assert_eq!(rows,original.rows);

        let mut after = values.clone();
        if i % 3 == 1 { after.reverse(); }
        if i % 3 == 2 { after.pop(); }
        let mut pair = bridge::Slots::default();
        for v in values.iter().chain(&after) { pair.push(0, v).unwrap(); }
        assert_eq!(k::sh_cells_changed(&pair.rows, values.len() as u32, &pair.data).unwrap(),
                   values != after, "cells {i} seed {start:#x} {values:?} {after:?}");
        changes += 1;

        let r = sample(&mut seed);
        let op = [1, 1, 2, 2, 2, 0][r % 6];
        let cap = ((r >> 9) % 45) as u64;
        let null = r & 256 != 0;
        let payload = format!("{r}");
        let status = k::sh_pending(op, b"evt", payload.as_bytes(), cap, null, &mut sizes, &mut bytes).unwrap();
        let mut rc = 0;
        let mut needed = 0;
        match op {
            0 => queued = None,
            1 => queued = Some(exact_sdui_wire::encode_length_prefixed_event("evt", &payload).unwrap()),
            _ => if let Some(v) = queued.as_ref() {
                needed = v.len();
                if null || cap < needed as u64 { rc = -5; } else { queued = None; }
            },
        }
        assert_eq!((status, sizes[0] as usize, sizes[1] as usize),
                   (rc, queued.as_ref().map_or(0, Vec::len), needed), "event {i} seed {start:#x} op {op} {cap} {null}");
        if let Some(v) = queued.as_ref() { assert_eq!(&bytes[..v.len()], v); }
        events += 1;
    }
    println!("graph checkpoint images {changes}");
    println!("staged slot batches {slots}, cell comparisons {changes}, event operations {events} seed 0x50175eed");
}

fn check_loans() {
    use k::LaserError::ContractViolation;
    let mut checks=0;
    for (words,bytes) in [(4,4),(5,4),(4,5)] {
        let mut h=k::ShHistory{words,bytes,capacity:0};
        let mut tape=[0;4];
        let mut data=[0;4];
        let r=k::sh_publish(&mut h,&[],&[],&mut tape,&mut data);
        if words==4 && bytes==4 { assert_eq!(r,Ok(3)); }
        else {
            assert_eq!(r,Err(ContractViolation));
            assert_eq!(k::sh_export(h,&tape,&data,false,0,&mut [0;128]),Err(ContractViolation));
            checks+=1;
        }
        checks+=1;
    }
    assert_eq!(k::sh_receive(2,1,2,0,0,0,&mut k::ShPush::default(),&mut [0;14]),Err(ContractViolation));
    checks+=1;
    assert_eq!(k::sh_apply(&[],0,&[4],&[],&mut [],&mut [],&mut []),Err(ContractViolation));
    checks+=1;
    assert_eq!(k::sh_checkpoint(1,&[0;3],&[],&mut [0;3],&mut [],&mut [0;2]),Err(ContractViolation));
    checks+=1;
    println!("host ABI loan checks {checks}");
}
