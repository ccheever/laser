        let mut cache = self.pk_indices.borrow_mut();
        let index = cache.entry((derive_id,field_idx)).or_insert_with(|| {
            let mut names = HashMap::new();
            let mut keys = vec![];
            let mut rows = vec![];
            if let Value::List(items) = list_val {
                for item in items.iter() {
                    let field = match item {
                        Value::Record(fields) => fields.get(field_idx as usize).and_then(Value::as_str),
                        _ => None,
                    };
                    let next = names.len() as u32+1;
                    keys.push(field.map_or(0,|s| *names.entry(s.to_owned()).or_insert(next)));
                    rows.push(item.clone());
                }
            }
            let mut table = vec![0; 2*keys.len()+1];
            let status = snapshot_abi::code::ce_snapshot_pk_index(
                matches!(list_val,Value::List(_)), &keys, &mut table).unwrap();
            match status {
                5 => None,
                0 => Some(SnapshotKeys{names,rows,keys,table}),
                _ => unreachable!(),
            }
        });
        Some(index.as_ref()?.lookup(key).map_or(Value::NONE,|v|Value::some(v.clone())))
    }
}

