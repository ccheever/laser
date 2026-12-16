        let mut cache = self.pk_indices.borrow_mut();
        let pair = (derive_id,field_idx);
        if cache.get(&pair).is_none() {
            let mut names = vec![];
            let mut fields = vec![];
            let mut rows = vec![];
            if let Value::List(items) = list_val {
                for item in items.iter() {
                    let field = match item {
                        Value::Record(values) => values.get(field_idx as usize).and_then(Value::as_str),
                        _ => None,
                    };
                    fields.push(names.len() as u32);
                    fields.push(field.map_or(u32::MAX, |s| {
                        names.extend_from_slice(s.as_bytes());
                        names.len() as u32
                    }));
                    rows.push(item.clone());
                }
            }
            let mut keys = vec![0; rows.len()];
            let mut symbols = vec![0; super::loan_capacity(keys.len(), 1)];
            assert_eq!(snapshot_abi::code::ce_snapshot_intern(&fields, &names, &mut symbols, &mut keys).unwrap(),0);
            let mut table = vec![0; symbols.len()];
            let status = snapshot_abi::code::ce_snapshot_pk_index(
                matches!(list_val,Value::List(_)), &keys, &mut table).unwrap();
            cache.insert(pair, match status {
                5 => None,
                0 => Some(SnapshotKeys{names,fields,symbols,rows,keys,table}),
                _ => unreachable!(),
            });
        }
        let index=cache.get(&pair)?.as_ref()?;
        Some(index.lookup(key).map_or(Value::NONE,|v|Value::some(v.clone())))
    }
}
