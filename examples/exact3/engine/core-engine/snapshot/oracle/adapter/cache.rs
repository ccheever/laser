        let capacity = plan.derives.len() + plan.slots.len() + 2 * plan.regions.len()
            + plan.bindings.len() + plan.args.len();
        let mut directory = vec![0u32; capacity * 4];
        let mut cursor = [0;2];
        let mut heap = vec![0u64; plan.code.len()*2+2];
        let mut handles: Vec<Rc<[Step]>> = vec![];
        let mut steps_by_code = HashMap::new();
        let mut cache_code = |code: Code| -> Option<Rc<[Step]>> {
            let id = loop {
                let id = snapshot_abi::code::ce_snapshot_steps(&plan.code, code.offset,
                    code.len, &mut directory, &mut heap, &mut cursor).unwrap();
                if id != -1 { break id; }
                heap.resize(heap.len()*2,0);
            };
            if id == 0 { return None; }
            assert!(id>0);
            let id = id as usize-1;
            if id == handles.len() {
                let pos = 2*directory[id*4+2] as usize;
                let end = pos+2*directory[id*4+3] as usize;
                let steps = unpack_steps(&heap[pos..end]);
                steps_by_code.insert((code.offset,code.len),steps.clone());
                handles.push(steps);
            }
            Some(handles[id].clone())
        };

