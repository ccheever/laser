        let (reply, places, raw_runs) = match &landing[..] {
            [Value::List(r), Value::List(p), _, _, Value::List(raw)] => (r, p, Some(raw)),
            [Value::List(r), Value::List(p), ..] => (r, p, None),
            _ => return None,
        };
        let mut runs = Vec::new();
        let size = u32::try_from(items.len()).ok()?;
        let place_count = u32::try_from(places.len()).ok()?;
        let index = |v: &Value| v.as_number().map(|x| x as u32).unwrap_or(u32::MAX);
        if let Some(raw) = raw_runs {
            let old = u32::try_from(kept.unique_len(false)?).ok()?;
            if !Items::ptr_eq(&items, reply)
                || !own_item_only(p.code(p.regions[region as usize].key))
            {
                return None;
            }
            runs.extend(raw.iter().map(index));
            if !regions_k::ffi::cr_runs(old, size, place_count, &runs).unwrap() {
                return None;
            }
        } else if !Items::ptr_eq(&items, reply) {
            return None;
        }
        let places: Vec<_> = places.iter().map(index).collect();
        let mut seen = vec![
            0u64;
            if raw_runs.is_some() {
                places.len() * 4
            } else {
                0
            }
        ];
        let mut keys = Vec::new();
        let mut keyed = Vec::new();
        let mut raw = None;
        let mut identity = None;
        let mut state = [0; 2];
        let mut reply = 0;
        loop {
            let action =
                regions_k::ffi::cr_delivered(&mut state, &places, size, raw_runs.is_some(), reply)
                    .unwrap();
            if action == 0 {
                return None;
            }
            if action == 6 {
                let spans = raw_runs.map(|_| {
                    runs.chunks_exact(3)
                        .map(|s| (s[0] as usize, s[1] as usize, s[2] as usize))
                        .collect()
                });
                return Some(Occurrences {
                    len: items.len(),
                    keyed,
                    runs: spans,
                });
            }
            let index = places[state[0] as usize] as usize;
            let item = &items[index];
            reply = match action {
                1 => u32::from(kept.stands(index, item).is_some()),
                2 => {
                    let mut frame = Own {
                        frame: Item::row(scope, Some(region), item, index),
                        beyond: Default::default(),
                    };
                    raw = run(key, p, &mut frame).ok();
                    debug_assert!(
                        raw.is_none() || !frame.beyond.get(),
                        "a key read beyond its item"
                    );
                    u32::from(raw.is_some())
                }
                3 => {
                    identity = kept.identity(index, raw.as_ref().unwrap());
                    u32::from(identity.is_some())
                }
                4 => {
                    let name = crate::typed(key, raw.as_ref().unwrap().clone()).ok()?;
                    let old = kept.identity_index(&name).map_or(u32::MAX, |i| i as u32);
                    let start = u32::try_from(keys.len()).ok()?;
                    keys.extend_from_slice(name.as_bytes());
                    identity = Some(name);
                    u32::from(
                        regions_k::ffi::cr_fresh(&runs, old, &keys, start, &mut seen).unwrap(),
                    )
                }
                5 => {
                    let value = raw.take().unwrap();
                    keyed.push((
                        index,
                        Keyed {
                            identity: identity.take().unwrap(),
                            bytes: regions_k::ffi::cr_charge(value.text_len() as u64, 24).unwrap()
                                as usize,
                            key: value,
                            item: item.clone(),
                            own: true,
                        },
                    ));
                    0
                }
                _ => unreachable!(),
            }
        }
    }
}
