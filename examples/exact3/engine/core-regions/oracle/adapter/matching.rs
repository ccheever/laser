    fn new_keys(
        &self,
        values: &[Value],
        key: &[Step],
        p: &Plan,
        scope: &mut dyn Scope,
        region: u32,
        kept: &dyn template::Kept,
        base: usize,
        budget: &mut Budget,
        charge: &mut dyn FnMut(usize) -> Result<(), Trap>,
    ) -> Result<Option<Vec<(usize, template::Keyed)>>, Trap> {
        let start = crate::count32(base)?;
        crate::extent(values.len(), 1, start)?;
        let slots = crate::extent(values.len(), 4, 0)?;
        let mut keyed = Vec::with_capacity(values.len());
        let mut keys = Vec::new();
        let mut seen = vec![0; slots as usize];
        loop {
            let next = regions_k::ffi::cr_program(
                start,
                crate::count32(values.len())?,
                crate::count32(keyed.len())?,
                true,
            )
            .unwrap();
            if next == 0 {
                return Ok(Some(keyed));
            }
            let index = (next - 1) as usize;
            let value = &values[keyed.len()];
            let mut frame = Own {
                frame: Item::row(scope, Some(region), value, index),
                beyond: Default::default(),
            };
            let (raw, bytes) = self.raw(key, p, &mut frame, budget)?;
            charge(bytes)?;
            let identity = typed(key, raw.clone())?;
            let at = crate::count32(keys.len())?;
            crate::extent(identity.len(), 1, at)?;
            keys.extend_from_slice(identity.as_bytes());
            if !regions_k::ffi::cr_unique(
                kept.identity_index(&identity).is_some(),
                &keys,
                at,
                &mut seen,
            )
            .unwrap()
            {
                return Ok(None);
            }
            keyed.push((
                index,
                template::Keyed {
                    identity,
                    key: raw,
                    item: value.clone(),
                    bytes,
                    own: !frame.beyond.get(),
                },
            ));
        }
    }

    fn append_keys(
        &self,
        suffix: &[Value],
        key: &[Step],
        p: &Plan,
        scope: &mut dyn Scope,
        region: u32,
        kept: &dyn template::Kept,
        old_len: usize,
        mut budget: Budget,
        charge: &mut dyn FnMut(usize) -> Result<(), Trap>,
    ) -> Result<Option<template::Occurrences>, Trap> {
        Ok(self
            .new_keys(
                suffix,
                key,
                p,
                scope,
                region,
                kept,
                old_len,
                &mut budget,
                charge,
            )?
            .map(|keyed| template::Occurrences {
                len: old_len + suffix.len(),
                keyed,
                runs: (!suffix.is_empty()).then(|| vec![(0, 0, old_len)]),
            }))
    }

    fn try_end_runs(
        &self,
        items: &[Value],
        key: &[Step],
        p: &Plan,
        scope: &mut dyn Scope,
        region: u32,
        kept: &dyn template::Kept,
        old_len: usize,
        charge: &mut dyn FnMut(usize) -> Result<(), Trap>,
    ) -> Result<Option<template::Occurrences>, Trap> {
        let mut state = [0; 5];
        let mut budget = [0];
        let mut reply = 0;
        let mut bytes = 0;
        loop {
            let op = regions_k::ffi::cr_end_probe(
                crate::count32(old_len)?,
                crate::count32(items.len())?,
                &mut state,
                &mut budget,
                reply,
                bytes,
            )
            .unwrap();
            let [_, i, old, new, len] = state.map(|x| x as usize);
            let runs = || Some(vec![(old, new, len)]);
            match op {
                0 => return Ok(None),
                1 => match kept.stands(old + i, &items[new + i]) {
                    Some(b) => {
                        reply = 1;
                        bytes = b as u64
                    }
                    None => reply = 2,
                },
                2 => {
                    return self.append_keys(
                        &items[len..],
                        key,
                        p,
                        scope,
                        region,
                        kept,
                        old_len,
                        Budget(budget[0] as usize),
                        charge,
                    )
                }
                3 => {
                    let mut spent = Budget(0);
                    let Some(keyed) = self.new_keys(
                        &items[..new],
                        key,
                        p,
                        scope,
                        region,
                        kept,
                        0,
                        &mut spent,
                        charge,
                    )?
                    else {
                        return Ok(None);
                    };
                    spent.charge(budget[0] as usize, key)?;
                    return Ok(Some(template::Occurrences {
                        len: items.len(),
                        keyed,
                        runs: runs(),
                    }));
                }
                4 => {
                    return Ok(Some(template::Occurrences {
                        len: items.len(),
                        keyed: Vec::new(),
                        runs: runs(),
                    }))
                }
                5 => {
                    return Err(Trap::ValueTooLarge {
                        pc: key.last().map_or(0, |s| s.pc),
                    })
                }
                _ => unreachable!(),
            }
        }
    }

    fn keys_from_items(
        &self,
        items: &[Value],
        key: &[Step],
        p: &Plan,
        scope: &mut dyn Scope,
        region: Option<u32>,
        kept: &dyn template::Kept,
        charge: &mut dyn FnMut(usize) -> Result<(), Trap>,
        mut each: impl FnMut(usize, String, Value, &Value, usize, bool) -> Result<(), Trap>,
    ) -> Result<(), Trap> {
        let mut budget = Budget(0);
        crate::extent(items.len(), 4, 0)?;
        let mut repeats: Option<Counts> = None;
        let mut raw: Option<Value> = None;
        let mut identity = None;
        let mut bytes = 0;
        let mut own = false;
        let mut state = [0; 4];
        let mut ok = true;
        loop {
            let op = regions_k::ffi::cr_match(&mut state, crate::count32(items.len())?, ok).unwrap();
            if op == 7 {
                return Ok(());
            }
            let index = state[0] as usize;
            let value = &items[index];
            ok = true;
            match op {
                1 => match kept.stands(index, value) {
                    Some(b) => budget.charge(b, key)?,
                    None => ok = false,
                },
                2 => {
                    let mut frame = Own {
                        frame: Item::row(scope, region, value, index),
                        beyond: Default::default(),
                    };
                    let result = self.raw(key, p, &mut frame, &mut budget)?;
                    raw = Some(result.0);
                    bytes = result.1;
                    charge(bytes)?;
                    own = !frame.beyond.get();
                }
                3 => {
                    identity = kept.identity(index, raw.as_ref().unwrap());
                    ok = identity.is_some();
                }
                4 => {
                    repeats.get_or_insert_with(|| Counts::new(items.len())).add(
                        kept.at(state[3] as usize),
                        true,
                        &mut [],
                    );
                }
                5 => {
                    identity = Some(numbered(
                        typed(key, raw.as_ref().unwrap().clone())?,
                        repeats.get_or_insert_with(|| Counts::new(items.len())),
                    ));
                }
                6 => each(
                    index,
                    identity.take().unwrap(),
                    raw.take().unwrap(),
                    value,
                    bytes,
                    own,
                )?,
                _ => unreachable!(),
            }
        }
    }
}
