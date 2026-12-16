        use exact_core_eval::ResourcePart;
        let mut visit_map = BTreeMap::new();
        let mut ticket_map = BTreeMap::new();
        let state = self.state.as_ref();
        let data = state.and_then(|s| s.data.as_ref());
        let omit = options.omit_cached_resources_seed;
        let plan = &*self.plan;
        let resources = plan.resources.len() as u64;
        let mutations = plan.mutations.len() as u64;
        let start = state.map_or(0, |s| s.mutation_start as u64);
        let mut bytes = Vec::new();
        let mut facts = Vec::new();
        let mut cursor = [0; 3];
        let mut reply = 0;
        loop {
            let code = port::native::ffi::cp_session_encode_step(
                state.is_some(), DATA, data.is_some(), omit, resources, mutations,
                start, reply, &mut cursor,
            ).unwrap();
            let index = cursor[1] as usize;
            reply = 1;
            match code {
                0 => return (visit_map, ticket_map),
                1 => self.port.canonical(plan, state, options, out, opaque, work_items),
                2 => {
                    let router = self.route().and_then(|(routes, value)| routes.router(value));
                    visit_map = self.port.canonical_routes(router, options.include_raw_epoch_seed, out);
                }
                3 => facts.extend([resources, mutations]),
                4 => {
                    let page = plan.pagination(exact_plan::ResourcesId(index as u32)).is_some();
                    facts.extend([u64::from(page), bytes.len() as u64]);
                    if page { reply = 2; }
                }
                5..=10 => {
                    let address = match code {
                        5 => data.unwrap().cell(index, ResourcePart::Value),
                        6 => data.unwrap().cell(index, ResourcePart::Pending),
                        7 => data.unwrap().cell(index, ResourcePart::Failed),
                        8 => data.unwrap().cell(index, ResourcePart::Current),
                        _ => cursor[2] as usize,
                    };
                    bytes.extend_from_slice(&port::live_bytes(&state.unwrap().graph.slots[address].value));
                    if code == 5 { *facts.last_mut().unwrap() = bytes.len() as u64; }
                    else { facts.push(bytes.len() as u64); }
                }
                11 => self.port.canonical_cells(plan, &bytes, &facts, omit, out, work_items),
                12 => ticket_map = data.unwrap().canonical_encode(omit, out),
                13 => self.port.canonical_tail(&state.unwrap().timers, out),
                14 => self.port.canonical_scene(roots, &self.core.reader(), |id| self.node_site(id), out, work_items),
                _ => panic!("canonical request {code}"),
            }
        }
