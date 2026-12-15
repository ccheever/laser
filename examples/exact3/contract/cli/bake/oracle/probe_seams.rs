fn seam_bytes(xs: impl IntoIterator<Item = u32>) -> Vec<u8> {
    xs.into_iter().flat_map(u32::to_le_bytes).collect()
}
fn header(r: &BakedSession, status: u32, next: u32, n: u32) -> Vec<u8> {
    let mut b = seam_bytes([status, next]);
    for x in [
        r.viewport.width,
        r.viewport.height,
        r.epoch_at_zero,
        r.utc_offset,
    ] {
        b.extend(x.to_le_bytes());
    }
    b.extend(seam_bytes([r.root_font_size.to_bits(), n]));
    b
}
// Run the actual setters and observe the Rust state even on refusal.
pub fn settings(r: &mut BakedSession, op: u32, a: f64, b: f64) {
    r.root_font_size = 16.;
    r.epoch_at_zero = 1.;
    r.utc_offset = -1.;
    r.viewport = BootOptions::default().viewport;
    let mut input = op.to_le_bytes().to_vec();
    input.extend(a.to_le_bytes());
    input.extend(b.to_le_bytes());
    input.extend(header(r, 0, 0, 0));
    let refused = match op {
        0 => r.set_viewport(a, b),
        1 => r.set_time(a, b),
        _ => r.set_root_font_size(a),
    };
    let code = match refused {
        Err(BakeRunError::Eval(_)) => 2,
        _ => 0,
    };
    crate::vector("turn", &input, &header(r, code, 0, 0));
}

pub fn turn_case(r: &mut BakedSession, x: u32, y: u32, op: u32) {
    let eval = &mut r.eval;
    let index = (x & 1) as usize;
    let key = if op == 6 || op == 11 || op == 12 {
        x % 3
    } else {
        index as u32
    };
    let flags = y & 3;
    let id = y >> 2;
    let failure = if x & 4 == 0 { !0 } else { y >> 4 };
    let depth = if x & 8 != 0 { 64 } else { (x >> 12) % 64 };
    let mut req = [op, key, id, failure, flags];
    let mut state = seam_bytes([0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 16f32.to_bits(), 2]);
    let mut rows = [[12, !0, 0, 0], [!0, 3, 1, 1]];
    let mut cache = [7u32, !0];
    eval.cached_derives.borrow_mut()[0] = Some(Value::Number(7.));
    eval.cached_derives.borrow_mut()[1] = None;
    let mut before = state.clone();
    if op == 3 {
        before[..8].copy_from_slice(&seam_bytes([4, key]));
        req = [3, key, id, x >> 31, 0];
    }
    for row in rows {
        before.extend(seam_bytes(row));
    }
    for i in 0..2 {
        before.extend(seam_bytes([!0, i, cache[i as usize]]));
    }
    let mut output = vec![];
    match op {
        3 => {
            let ok = req[3] != 0;
            if ok {
                rows[index][0] = id;
            }
            let next = key + u32::from(ok);
            let status = if !ok {
                1
            } else if next == 2 {
                0
            } else {
                4
            };
            if status == 0 {
                eval.cached_derives.borrow_mut().fill(None);
            }
            state[..8].copy_from_slice(&seam_bytes([status, next]));
        }
        4 => rows = [[!0, !0, 0, 0]; 2],
        5 => rows[index] = [id, failure, flags & 1, flags >> 1],
        6 | 7 | 8 => {
            eval.resources = rows
                .iter()
                .map(|r| (r[0] != !0).then(|| Value::Number(r[0] as f64)))
                .collect();
            eval.pending_resources = rows.iter().map(|r| r[2] != 0).collect();
            eval.current_resources = rows.iter().map(|r| r[3] != 0).collect();
            eval.failed_resources = vec![None, Some(("3".into(), "m".into(), "why".into()))];
            if op == 6 {
                let k = key as usize;
                let input = read_loan(eval, k, 0);
                let value = eval
                    .resources
                    .get(k)
                    .and_then(|v| v.as_ref())
                    .map_or(!0, |x| x.as_number().unwrap() as u32);
                output = seam_bytes([
                    value,
                    if input[4] == 0 { !0 } else { 3 },
                    input[2] as u32,
                    input[3] as u32,
                ]);
            } else if op == 7 {
                output = eval.pending_resources.iter().map(|v| *v as u8).collect();
            } else {
                output = seam_bytes(
                    eval.resources
                        .iter()
                        .map(|x| x.as_ref().map_or(!0, |v| v.as_number().unwrap() as u32)),
                );
            }
        }
        9 => eval.cached_derives.borrow_mut().fill(None),
        10 => {
            eval.cached_derives.borrow_mut()[index] = None;
            before[88 + 12 * index..92 + 12 * index].copy_from_slice(&u32::MAX.to_le_bytes());
            eval.slots[0] = Value::Number(id as f64);
            eval.eval_derive(&r.plan, index).unwrap();
        }
        11 | 12 => {
            req[2] = depth;
            let mut scope = BakeScope {
                state: eval,
                frames: &[],
                plan: &r.plan,
                depth: depth as usize,
            };
            let has = scope.executable(key).is_some();
            let reply = if op == 12 {
                if has { [0, key] } else { [1, !0] }
            } else {
                match scope.derive(key, 11) {
                    Err(Trap::CallDepth { .. }) => [7, !0],
                    Err(Trap::Malformed { .. }) => [1, !0],
                    Ok(v) if key == 0 => [0, v.as_number().unwrap() as u32],
                    Ok(_) => [4, key],
                    _ => unreachable!(),
                }
            };
            output = seam_bytes(reply);
        }
        _ => unreachable!(),
    }
    if output.is_empty() {
        for row in rows {
            state.extend(seam_bytes(row));
        }
        for (i, cached) in eval.cached_derives.borrow().iter().enumerate() {
            cache[i] = cached
                .as_ref()
                .map_or(!0, |x| x.as_number().unwrap() as u32);
            state.extend(seam_bytes([!0, i as u32, cache[i]]));
        }
        output = state;
    }
    let mut input = seam_bytes(req);
    input.extend(before);
    crate::vector("turn", &input, &output);
}

pub fn live_case(r: &mut BakedSession, x: u32, y: u32, op: u32) {
    let pc = ((x as u64) << 32) | y as u64;
    let depth = if x & 8 == 0 { (x % 64) as usize } else { 64 };
    let prop_depth = if y & 16 == 0 { 0 } else { 64 };
    let key = if op == 5 && x & 1 != 0 { !0 } else { y % 6 };
    let live = if op == 4 { 4 } else { x % 5 };
    let value = |id: u32| Value::Number(id as f64);
    let mut stack = vec![];
    let mut events = vec![];
    let mut lengths = vec![0];
    let property = x % 3;
    let ready = y & 8 != 0;
    for i in 0..4 {
        let region = (x.rotate_right(i) % 5) as u32;
        let slot = (i + 1) % 3;
        let slots = HashMap::from([(slot, value(10 + i))]);
        let arm = (y & 4 != 0).then_some(ArmsId(y >> 5));
        let index = ((y as u64) << 16) | i as u64;
        let mut row = [i, region, 20 + i, index as u32, (index >> 32) as u32, 0, 0];
        let f = match i {
            0 => BakeFrame::When { region, slots },
            1 => BakeFrame::Row {
                region,
                item: value(21),
                index: index as usize,
                slots,
            },
            2 => BakeFrame::Bound {
                region,
                value: value(22),
                slots,
            },
            _ => {
                row = [3, property, region, arm.map_or(!0, |a| a.0), 0, 0, 0];
                BakeFrame::ComponentUse {
                    def_id: property,
                    carrier_region: region,
                    slot_arm: arm,
                    args: HashMap::from([(property, r.plan.derives[0].body)]),
                    values: if ready {
                        HashMap::from([(property, value(25))])
                    } else {
                        HashMap::new()
                    },
                    slots,
                }
            }
        };
        stack.push(f);
        events.extend(seam_bytes(row));
        events.extend(seam_bytes([4, slot, 10 + i, 0, 0, 0, 0]));
        if i == 3 {
            events.extend(seam_bytes([5, property, 33, 0, 0, 0, 0]));
            if ready {
                events.extend(seam_bytes([6, property, 25, 0, 0, 0, 0]));
            }
        }
        lengths.push(events.len());
    }
    r.eval.slots[0] = value(0);
    r.eval.cached_derives.borrow_mut()[0] = Some(value(8));
    r.eval.cached_derives.borrow_mut()[1] = None;
    let mut scope = BakeScope {
        state: &r.eval,
        frames: &stack[..live as usize],
        plan: &r.plan,
        depth,
    };
    let mut input = seam_bytes([
        op,
        key,
        depth as u32,
        prop_depth,
        pc as u32,
        (pc >> 32) as u32,
        1,
        2,
        live,
        !0,
        0,
        8,
        !0,
        1,
        !0,
        0,
    ]);
    input.extend(&events);
    let mut output = vec![];
    if op < 3 {
        let reply = match op {
            0 => scope.slot(SlotsId(key), pc as usize).map(Some),
            1 => scope.derive(key, pc as usize).map(Some),
            _ => scope.component_prop(&r.plan, key, pc as usize, prop_depth as usize),
        };
        let res = match reply {
            Err(Trap::CallDepth { pc: p }) => {
                assert_eq!(p, pc as usize);
                [7, !0, live]
            }
            Err(Trap::Malformed { pc: p }) => {
                assert_eq!(p, pc as usize);
                [1, !0, live]
            }
            Ok(None) => [2, !0, live],
            Ok(Some(v)) => {
                if op != 0 && scope.component_arg(key).is_some_and(|x| x.2.is_none()) {
                    [4, 33, 3]
                } else if op == 1 && key == 1 && scope.component_arg(key).is_none() {
                    [5, 1, live]
                } else {
                    [0, v.as_number().unwrap() as u32, live]
                }
            }
            x => panic!("{x:?}"),
        };
        output = seam_bytes(res);
        output.extend(pc.to_le_bytes());
    } else if op <= 4 {
        let n = live - u32::from(op == 4);
        output.extend(n.to_le_bytes());
        output.extend(&events[..lengths[n as usize]]);
    } else {
        let get = |v: Result<Value, Trap>| v.ok().and_then(|x| x.as_number()).map(|x| x as u64);
        let got = match op {
            5 => scope.cut((key != !0).then_some(key)).map(u64::from),
            6 => get(scope.item(key as u16, 0)),
            7 => get(scope.index(key as u16, 0)),
            8 => get(scope.bound(key as u16, 0)),
            9 => scope
                .frames
                .iter()
                .rposition(|f| matches!(f,BakeFrame::ComponentUse{def_id,..} if *def_id==key))
                .map(|i| i as u64),
            _ => match scope.frames.get(key as usize) {
                Some(BakeFrame::ComponentUse {
                    slot_arm: Some(a), ..
                }) => Some(a.0 as u64),
                _ => None,
            },
        };
        if let Some(v) = got {
            if op == 7 {
                output.extend(v.to_le_bytes())
            } else {
                output.extend((v as u32).to_le_bytes())
            }
        }
    }
    crate::vector("live", &input, &output);
}

pub fn projection_case(r: &mut BakedSession, x: u32, y: u32, op: u32) {
    let mut key = y % 5;
    let mut table = vec![2, 1, 0, 9, 11, 1];
    let frame = Frame {
        x: f32::from_bits(x),
        y: f32::from_bits(y),
        width: -0.,
        height: f32::INFINITY,
    };
    let bits = |f: Frame| {
        [
            f.x.to_bits(),
            f.y.to_bits(),
            f.width.to_bits(),
            f.height.to_bits(),
        ]
    };
    let mut old = vec![1, 1, 1, 33, 1, 1];
    old.extend(bits(frame));
    let mut state = table.clone();
    let mut result = 3;
    r.sites = HashMap::from([(1, NodesId(9)), (2, NodesId(11))]);
    r.roots = vec![1];
    r.frames = HashMap::from([(1, frame)]);
    let direct = match op {
        0 => {
            table = vec![0; 3];
            state = table.clone();
            result = tree::probe_issue(&r.plan, &r.eval, 0);
            None
        }
        1 => {
            key = y >> 1;
            result = tree::probe_issue(&r.plan, &r.eval, 2);
            state[0] += 1;
            state.insert(5, key);
            None
        }
        2 => {
            key = 1 + y % 2;
            r.roots.push(key);
            state[1] += 1;
            state.push(key);
            None
        }
        3 => {
            table.extend(&old);
            key = x & 1;
            if key == 0 {
                state = old;
                result = 0;
            } else {
                result = 23;
            }
            None
        }
        4 => Some(vec![r.site_of(key).map_or(!0, |x| x.0)]),
        5 => Some(r.roots()),
        6 => {
            table = old;
            Some(bits(r.frame(key)).to_vec())
        }
        _ => {
            table = old.clone();
            key = 1 + y % 2;
            let f = Frame {
                x: frame.y,
                y: -1.,
                width: frame.x,
                height: 0.,
            };
            r.frames.insert(key, f);
            table.push(key);
            table.extend(bits(f));
            result = 2;
            state = old;
            if key == 1 {
                state.truncate(5);
            } else {
                state[2] += 1;
            }
            state.push(key);
            state.extend(bits(r.frame(key)));
            None
        }
    };
    let data = direct.unwrap_or_else(|| {
        state.insert(0, result);
        state
    });
    crate::vector(
        "projection",
        &seam_bytes([op, key].into_iter().chain(table)),
        &seam_bytes(data),
    );
}

// Compare both outcomes of actual kernel publication. The previous
// session has a frame and a journal entry that must survive a refusal.
pub fn publish_case(r: &mut BakedSession, accepted: bool) {
    let mut builder = TreeBuilder::new(&r.plan, &r.eval);
    builder.build_roots();
    let mut staged = vec![builder.sites.len() as u32, builder.roots.len() as u32, 0];
    for id in 1..=builder.sites.len() as u32 {
        staged.push(builder.sites[&id].0);
    }
    staged.extend(builder.roots);
    r.roots = vec![1];
    r.sites = HashMap::from([(1, NodesId(41))]);
    r.frames = HashMap::from([(
        1,
        Frame {
            x: -0.,
            y: 1.,
            width: 2.,
            height: 3.,
        },
    )]);
    r.journal = vec!["prior".into()];
    let snapshot = |s: &BakedSession| {
        let mut b = vec![
            s.sites.len() as u32,
            s.roots.len() as u32,
            s.frames.len() as u32,
        ];
        for id in 1..=s.sites.len() as u32 {
            b.push(s.site_of(id).unwrap().0);
        }
        b.extend(s.roots());
        if !s.frames.is_empty() {
            let f = s.frame(1);
            b.extend([
                1,
                f.x.to_bits(),
                f.y.to_bits(),
                f.width.to_bits(),
                f.height.to_bits(),
            ]);
        }
        b
    };
    staged.extend(snapshot(r));
    r.root_font_size = if accepted { 16. } else { -1. };
    let success = r.project().is_ok();
    assert_eq!(success, accepted);
    if !success {
        assert_eq!(r.journal, ["prior"]);
    }
    let input = seam_bytes([3, success as u32].into_iter().chain(staged));
    let answer = seam_bytes(
        [if success { 23 } else { 0 }]
            .into_iter()
            .chain(snapshot(r)),
    );
    crate::vector("projection", &input, &answer);
}

pub fn refresh_case(mut r: BakedSession) {
    assert_eq!(r.plan.resources.len(), 1);
    let mut data = header(&r, 0, 0, 1);
    data.extend(seam_bytes([0, !0, 0, 1, !0, 0, 1]));
    let mut input = seam_bytes([1, 0, 42f64.to_bits().wrapping_shr(32) as u32, 0, 0]);
    input.extend_from_slice(&data);
    r.epoch_at_zero = 42.;
    r.utc_offset = 0.;
    let mut started = header(&r, 4, 0, 1);
    started.extend_from_slice(&data[48..]);
    crate::vector("turn", &input, &started);
    let old = r.eval.resources[0].as_ref().unwrap().to_bytes();
    r.refresh_host_facts().unwrap();
    let value = r.eval.resources[0].as_ref().unwrap().to_bytes();
    assert_ne!(value, old);
    assert_eq!(r.resources[0].as_ref().unwrap().to_bytes(), value);
    assert!(r.eval.cached_derives.borrow().iter().all(Option::is_none));
    let mut reply = seam_bytes([3, 0, 2, 1, 0]);
    reply.extend(started);
    let mut final_state = header(&r, 0, 1, 1);
    final_state.extend(seam_bytes([2, !0, 0, 1, !0, 0, !0]));
    crate::vector("turn", &reply, &final_state);
}
