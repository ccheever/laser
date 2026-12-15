impl Forest {
    pub fn delivered(
        &self,
        region: u32,
        p: &Plan,
        scope: &mut dyn Scope,
        kept: &dyn Kept,
        from: fn(&Plan, u32) -> Option<u32>,
    ) -> Result<Occurrences, Trap> {
        match self.at_places(region, p, scope, kept, from) {
            Some(result) => Ok(result),
            None => self.occurrences(region, p, scope, kept),
        }
    }

    fn at_places(
        &self,
        region: u32,
        p: &Plan,
        scope: &mut dyn Scope,
        kept: &dyn Kept,
        from: fn(&Plan, u32) -> Option<u32>,
    ) -> Option<Occurrences> {
        use regions_k::ffi;
        let index = |v: &Value| {
            let number = v.as_number();
            ffi::cr_place(number.is_some(), number.unwrap_or_default().to_bits()).unwrap()
        };
        let mut landing = None;
        let mut resource = None;
        let mut items = None;
        let mut key = None;
        let mut old = None;
        let mut fields = 0;
        let mut bits = 0;
        let mut runs = Vec::new();
        let mut phase = 0;
        let mut ok = true;
        let list = |v: &Value| match v {
            Value::List(l) => Some(l.clone()),
            _ => None,
        };
        let mut reply = None;
        let mut places = None;
        let mut raw_runs = None;
        let with_runs = loop {
            phase = ffi::cr_landing(phase, ok, fields, bits).unwrap();
            ok = match phase {
                0 => return None,
                1 => {
                    landing = match scope.mutation(p.mutations.len(), false, 0) {
                        Ok(Value::Record(r)) => Some(r),
                        _ => None,
                    };
                    landing.is_some()
                }
                2 => {
                    resource = from(p, region);
                    resource.is_some()
                }
                3 => {
                    items = scope
                        .resource(resource.unwrap(), ResourcePart::Value, 0)
                        .ok()
                        .as_ref()
                        .and_then(list);
                    items.is_some()
                }
                4 => {
                    key = self.regions[region as usize].key.as_ref();
                    key.is_some()
                }
                5 => {
                    let r = landing.as_ref().unwrap();
                    fields = r.len() as u32;
                    reply = r.first().and_then(list);
                    places = r.get(1).and_then(list);
                    raw_runs = r.get(4).and_then(list);
                    bits = u32::from(reply.is_some())
                        + 2 * u32::from(places.is_some())
                        + 16 * u32::from(raw_runs.is_some());
                    true
                }
                6 => {
                    old = kept.unique_len(false);
                    old.is_some()
                }
                7 | 10 => Items::ptr_eq(items.as_ref().unwrap(), reply.as_ref().unwrap()),
                8 => own_item_only(p.code(p.regions[region as usize].key)),
                9 => {
                    runs.extend(raw_runs.as_ref().unwrap().iter().map(index));
                    ffi::cr_runs(
                        old.unwrap() as u32,
                        items.as_ref().unwrap().len() as u32,
                        places.as_ref().unwrap().len() as u32,
                        &runs,
                    )
                    .unwrap()
                }
                11 => break true,
                12 => break false,
                _ => unreachable!(),
            };
        };
        let items = items.unwrap();
        let size = items.len() as u32;
        let key = key.unwrap();
        let places = places.unwrap();
        let places: Vec<_> = places.iter().map(index).collect();
        let mut seen = vec![0u64; if with_runs { places.len() * 4 } else { 0 }];
        let mut keys = Vec::new();
        let mut keyed = Vec::new();
        let mut raw = None;
        let mut identity = None;
        let mut state = [0; 2];
        let mut reply = 0;
        loop {
            let action =
                regions_k::ffi::cr_delivered(&mut state, &places, size, with_runs, reply).unwrap();
            if action == 0 {
                return None;
            }
            if action == 6 {
                let spans = with_runs.then(|| {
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
                            bytes: regions_k::ffi::cr_key_bytes(value.text_len() as u64).unwrap()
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
