            let mut data=Vec::new();
            let mut rows=Vec::new();
            for d in &errors {
                for field in [d.id.as_str(),d.message.as_str(),d.actual.as_deref().unwrap_or_default()] {
                    data.extend_from_slice(field.as_bytes());
                    rows.push(u32::try_from(data.len()).unwrap());
                }
                rows.push(d.actual.is_some().into());
            }
            let mut order=vec![0;errors.len()];
            let mut scratch=vec![0;errors.len()];
            let n=publication::web_publication_order(&data,&rows,&mut order,&mut scratch).unwrap();
            assert_eq!(n,errors.len() as i64);
            let mut slots:Vec<_>=errors.into_iter().map(Some).collect();
            let errors=order.into_iter().map(|i|slots[i as usize].take().unwrap()).collect();
