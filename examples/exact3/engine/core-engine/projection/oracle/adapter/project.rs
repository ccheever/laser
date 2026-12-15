        let mut visits=tables.sides.entries.iter().flat_map(|(&k,(e,_))|[k,e.node as u64,e.outlet as u64]).collect::<Vec<_>>();
        let wants=!visits.is_empty();
        for (row,node,outlet) in projection_order(&reader,&self.roots,wants)? {
            let id=row.id;
            let registered=numbers.number(&reader,id).map_err(fault)?;
            debug_assert_eq!(registered,node);
            let order=reader.child_order(id);
            let ids=(0..order.len()).map(|j|order.get(j).unwrap());
            let children=numbers.numbers(&reader,ids).map_err(fault)?;
            let key=if wants {
                row.properties.owned(StringProperty::NavigationKey).map_err(fault)?.and_then(|s|s.parse().ok())
            } else {None};
            let host=HostRow{node,generation:row.mount_generation,children,row,outlet,key};
            let row_key=host.key.or_else(||is_split_placeholder(&host.row).then_some(exact_route::PLACEHOLDER_VISIT_BIT));
            if KEYED {keyed.walked_with_key(&host,row_key);}
            rows.insert(host.row.id,tables.items.len());
            if let Some((outlet,key))=host.outlet.zip(row_key) {
                assert!(ce_bindings::ce_projection_entries(key,node,outlet,&mut visits).unwrap());
            }
