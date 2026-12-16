// Access within the reference crate keeps private state observable at
// the exact poll where the Rust owner reports a result.
pub fn end_trace(count: u32, rollback: bool, spent: u32) -> Vec<u32> {
    let mut driver = inspectable_driver();
    driver.begin();
    for i in 0..count {
        driver.undo.push(DriverUndo::AbsAdded(SlotId::initial(i)));
    }
    // Isolate the driver's work after the solver released the transaction.
    if rollback {
        driver.job.rollback_txn(&mut Budget::new(u32::MAX)).unwrap();
    } else {
        assert!(driver.job.commit_txn(&mut Budget::new(u32::MAX)));
    }
    let mut result = Vec::new();
    for credit in [0, 1, 2, 1, 100] {
        let mut budget = Budget::new(credit);
        budget.spent = spent;
        let done = if rollback {
            let n = driver.rollback_step(&mut budget);
            if let Some(n) = n {
                assert_eq!(n, count as u64);
            }
            n.is_some()
        } else {
            driver.commit_step(&mut budget)
        };
        result.extend([
            driver.undo.len() as u32,
            budget.remaining,
            budget.spent,
            done as u32,
        ]);
        if done {
            return result;
        }
    }
    panic!("unfinished")
}

pub fn root_words(mask: u32) -> Vec<u32> {
    let space = (mask & 1 != 0).then_some(Constraints::new(125, -2));
    let viewport = (mask & 2 != 0).then_some(NodeKey {
        index: 17,
        generation: 0,
    });
    let r = NodeMeta::root(space, viewport);
    let mut words = vec![0, 99, 99, 99, 99];
    if let Some(r) = r {
        if let Some(s) = r.space {
            words[0] |= 1;
            words[1] = s.width as u32;
            words[2] = s.height as u32;
        }
        if let Some(k) = r.viewport {
            words[0] |= 2;
            words[3] = k.index;
            words[4] = k.generation;
        }
    }
    words
}

pub fn unmount_trace(count: u32) -> Vec<u32> {
    let mut d = inspectable_driver();
    d.begin();
    let root = SlotId::initial(1);
    let style = ComputedStyle::default();
    assert!(d
        .mount(root, None, LayoutKind::Container, &style, "", None)
        .unwrap());
    for i in 0..count {
        assert!(d
            .mount(
                SlotId::initial(i + 2),
                Some(root),
                LayoutKind::Container,
                &style,
                "",
                None
            )
            .unwrap());
    }
    while !d.commit() {}
    d.begin();
    let mut result = Vec::new();
    loop {
        let ready = d.unmount(root).unwrap();
        result.extend([ready as u32, d.roots.len() as u32]);
        for (i, id) in d.roots.iter().enumerate() {
            assert_eq!(id.slot, i as u32 + 2);
        }
        if ready {
            break;
        }
    }
    while d.rollback().is_none() {}
    assert_eq!(d.roots, vec![root]);
    result
}

pub fn box_policy(id: u32, pos: u8, x: u16, y: u16) -> Vec<u32> {
    let mut d = inspectable_driver();
    // Isolate the conversion before optional button content configuration.
    d.buttons = None;
    let k = LayoutKind::ALL[id as usize];
    let mut s = ComputedStyle::default();
    s.position = pos;
    s.overflow = [x, y];
    let mut result = vec![0, 255];
    match d.box_style(k, &s) {
        Ok(b) => {
            result[0] = match b.leaf_sizing {
                LeafSizing::Intrinsic => 0,
                LeafSizing::BlockText => 1,
                LeafSizing::Replaced { ratio_from_host } => 2 + ratio_from_host as u32,
                _ => unreachable!(),
            };
            let code = |v| match v {
                Overflow::Visible => 0,
                Overflow::Hidden => 1,
                Overflow::Scroll => 2,
                Overflow::Auto => 3,
                Overflow::Clip => 4,
            };
            result[1] = code(b.overflow[0]) | (code(b.overflow[1]) << 4);
        }
        Err(CoreFault::MalformedStyle) => (),
        Err(e) => panic!("{e:?}"),
    }
    result
}

pub fn frame(src: &[u32]) -> Vec<u32> {
    let mut d = inspectable_driver();
    let id = SlotId::initial(1);
    d.begin();
    assert!(d
        .mount(
            id,
            None,
            LayoutKind::Container,
            &ComputedStyle::default(),
            "",
            None
        )
        .unwrap());
    d.roots.clear();
    let meta = d.nodes.find_mut(&slot_key(id)).unwrap();
    meta.participates = src[0] != 0;
    meta.placed_offset = LayoutPoint {
        x: LayoutUnit::from_raw(src[1] as i32),
        y: LayoutUnit::from_raw(src[2] as i32),
    };
    meta.size = LayoutSize {
        width: LayoutUnit::from_raw(src[3] as i32),
        height: LayoutUnit::from_raw(src[4] as i32),
    };
    meta.baseline = LayoutUnit::from_raw(src[5] as i32);
    meta.first_baseline = src[6] as i32;
    d.releafed = vec![id, id];
    let mut result = Vec::new();
    d.flush_sync(&TextSource::default(), &mut |delta| {
        let r = delta.rect;
        result.extend(
            [
                r.x,
                r.y,
                r.width,
                r.height,
                delta.baseline,
                delta.first_line,
            ]
            .map(|x| x as u32),
        );
        Ok(())
    })
    .unwrap();
    assert_eq!(result.len(), 6);
    while d.rollback().is_none() {}
    result
}

pub fn reservation(kind: LayoutKind, same: bool, caption: bool, key: bool) -> u32 {
    let mut d = inspectable_driver();
    d.begin();
    let id = SlotId::initial(1);
    assert!(d
        .mount(id, None, kind, &ComputedStyle::default(), "", None)
        .unwrap());
    let m = d.nodes.find_mut(&slot_key(id)).unwrap();
    let before = (m.is_caption, m.key);
    m.is_caption = caption;
    if !key {
        m.key = None;
    }
    let n = d.releafed.len();
    let status = match d.set_leaf_reservation(id, if same { None } else { Some("title") }) {
        Err(CoreFault::StaleSlot) => 4,
        Ok(()) if d.releafed.len() != n => 3,
        Ok(()) if d.reservations.contains_key(&id) => 1,
        Ok(()) => 0,
        _ => unreachable!(),
    };
    let m = d.nodes.find_mut(&slot_key(id)).unwrap();
    (m.is_caption, m.key) = before;
    while d.rollback().is_none() {}
    status
}

// Sample the live map and whether the transaction has saved its first version.
pub fn reservation_trace(ops: &[u32]) -> Vec<u32> {
    let mut driver = inspectable_driver();
    let ids = [SlotId::initial(7), SlotId::initial(320), SlotId::initial(2)];
    driver.begin();
    for &id in &ids {
        assert!(driver.mount(id,None,LayoutKind::Text,&ComputedStyle::default(),"",None).unwrap());
    }
    while !driver.commit() {}
    let mut result = Vec::new();
    driver.begin();
    let mut rest = ops;
    while !rest.is_empty() {
        let id = SlotId::initial(rest[0]);
        let op = rest[1];
        let n = rest[2] as usize;
        let bytes = rest[3..3+n].iter().map(|x| *x as u8).collect::<Vec<_>>();
        let value = core::str::from_utf8(&bytes).unwrap();
        rest = &rest[3+n..];
        let prior = driver.releafed.len();
        match op {
            0 => driver.clear_reservation(id),
            1 => driver.set_leaf_reservation(id,None).unwrap(),
            2 => driver.set_leaf_reservation(id,Some(value)).unwrap(),
            3 => {
                while !driver.commit() {}
                driver.begin();
            }
            4 => {
                while driver.rollback().is_none() {}
                driver.begin();
            }
            _ => unreachable!(),
        }
        result.push((driver.releafed.len()>prior) as u32);
        result.push(driver.reservations_before.is_some() as u32);
        for key in &ids {
            if let Some(res) = driver.reservations.get(key) {
                result.push(1+res.len() as u32);
                result.extend(res.bytes().map(u32::from));
            } else {
                result.push(0);
            }
        }
    }
    while driver.rollback().is_none() {}
    result
}

// These observations run first on the original private Rust methods.
// Use the same inputs at the live adapter boundary as in the wide K loans.
pub fn loan_sample() -> Vec<u32> {
    let mut v=table::context_sample();
    let mut d=inspectable_driver();
    let ids=[SlotId{slot:16383,generation:16383},SlotId{slot:16384,generation:16384},
             SlotId{slot:u32::MAX,generation:u32::MAX}];
    for &id in &ids {
        d.reservations.insert(id,Rc::from("held"));
    }
    for id in ids {
        v.push(d.reservations.get(&id).map_or(0, |s| s.len() as u32));
    }
    let value="x".repeat(4095)+"日";
    for current in [&*value,"unmatched"] {
        v.extend(option_case(LayoutKind::Select,true,true,current,&[
            (true,"caption",&value),(false,"",""),(true,"",&value)]));
    }
    let mut ops=Vec::new();
    for text in [&value,&value,&(value.clone()+"!")] {
        ops.extend([7,2,text.len() as u32]);
        ops.extend(text.bytes().map(u32::from));
    }
    v.extend(reservation_trace(&ops));
    v
}
