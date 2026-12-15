            let entries=last.tables.sides.entries.values().flat_map(|(e,_)|[e.node,e.outlet]).collect::<Vec<_>>();
            if !ce_bindings::ce_stage(node,reader.number(row.id).map_or(u64::MAX,u64::from),
                numbers.held(row.id).map_or(u64::MAX,u64::from),navigation,
                navigation && navigates(&row),navigation && last.keyed.holds(node),&entries).unwrap() {
                return Ok(None);
            }
