        let mut args = vec![1u32];
        let mut candidates = vec![];
        let tables = crate::shape_plan::view(plan);
        let baked = crate::shape_plan::baked(
            plan.regions.len(), plan.baked_arms().iter().map(|(id, &ordinal)| (id.0 as usize, ordinal))
        );
        let mut data = vec![0; 9];
        for (i, table) in [&tables.nodes, &tables.regions, &tables.arms, &tables.bindings,
                           &tables.handlers, &tables.actions, &baked].into_iter().enumerate() {
            data.extend_from_slice(table);
            data[i] = (data.len() - 9).try_into().unwrap();
        }
        data[7] = NodeType::View as u32;
        data[8] = EventKind::Press as u32;
        data.extend(plan.facts.dialog_row_handlers.borrow().iter().copied());
        let flags = (0..plan.regions.len()).map(|i| {
            char::from(plan.is_component_region(exact_plan::RegionsId(i as u32)) as u8)
        }).collect::<String>();
        let requests = crate::shapes_bridge::emit(66, &data, &[&flags]);
        let (mut ancestry, names) = list_facts(plan, &tables.nodes, &tables.regions, &tables.arms);
        for request in requests.split_terminator(';') {
            let mut words = request.split(',').map(|n| n.parse::<u32>().unwrap());
            let [id, button, text, action, first, count] = std::array::from_fn(|_| words.next().unwrap());
            let n = plan.node(NodesId(id));
            if !crate::regions::included(plan, n.parent, n.arm) { continue; }
            let nodes = [id as usize, button as usize, text as usize];
            if let Some(row) = column(plan, census, nodes, exact_plan::ActionsId(action), first, count) {
                ancestry[0]=n.parent.map_or(u32::MAX,|p|p.0);
                ancestry[1]=n.arm.map_or(u32::MAX,|a|a.0);
                let listed=match crate::shapes_bridge::observed_emit(74,&ancestry,&names).as_bytes() {
                    b"0"=>0, b"1"=>1, b"E"=>panic!("invalid Each bytecode"), _=>unreachable!()
                };
                args.extend([n.parent.map_or(0,|p|p.0+1),n.arm.map_or(0,|a|a.0+1),n.order as u32,
                    listed,row.key.stringify as u32,row.key.action.0,row.key.fast as u32]);
                candidates.push(row);
            }
        }
        let fields = candidates.iter().map(|row| row.key.properties.as_str()).collect::<Vec<_>>();
