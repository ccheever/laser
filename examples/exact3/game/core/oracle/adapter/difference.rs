        fn token(value: &Value) -> u64 {
            value.as_ref().map_or(0, |row| Rc::as_ptr(row).addr() as u64)
        }
        let mut labels = [0; 13];
        match crate::gc::gc_resource_difference(token(&a), token(&b), &mut labels).unwrap() {
            0 => None,
            1 => diff(a.as_deref().unwrap(), b.as_deref().unwrap()),
            n @ (6 | 7) => {
                let (left, right) = labels.split_at(n as usize);
                Some(crate::PagedDifference {
                    field: vec![],
                    a: std::str::from_utf8(left).unwrap().to_owned(),
                    b: std::str::from_utf8(right).unwrap().to_owned(),
                })
            }
            _ => unreachable!(),
        }
