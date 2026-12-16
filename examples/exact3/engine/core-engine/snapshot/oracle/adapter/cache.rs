        let programs=plan.derives.iter().map(|d|(0,d.body))
            .chain(plan.slots.iter().map(|s|(1,s.init)))
            .chain(plan.regions.iter().flat_map(|r|[(2,r.subject),(3,r.key)]))
            .chain(plan.bindings.iter().map(|b|(4,b.expr)))
            .chain(plan.args.iter().map(|a|(5,a.expr)));
        let capacity = plan.derives.len() + plan.slots.len() + 2 * plan.regions.len()
            + plan.bindings.len() + plan.args.len();
        let mut directory = vec![0u32; capacity * 6];
        let mut cursor = [0;2];
        let mut heap = vec![0u64; super::loan_capacity(plan.code.len(), 2)];
        let mut steps_by_code = Directory::new();
        let mut pk_finds = Directory::new();
        let mut derives=vec![];
        let mut key=vec![];
        for (tag,code) in programs {
            let mut row=[0;7];
            key.resize(super::loan_capacity(code.len as usize, 2),0);
            loop {
                match snapshot_abi::code::ce_snapshot_index_program(&plan.code,&flags,tag,
                    code.offset,code.len,&mut directory,&mut heap,&mut cursor,&mut row,&mut key).unwrap() {
                    0=>break,
                    1=>heap.resize(super::grow_loan(heap.len(), 0),0),
                    _=>panic!("invalid plan program")
                }
            }
            let pair=(code.offset,code.len);
            if row[0] as usize>steps_by_code.pool.len() {
                let id=row[0] as usize-1;
                let pos = 2*directory[id*4+2] as usize;
                let end = pos+2*directory[id*4+3] as usize;
                steps_by_code.insert(pair,unpack_steps(&heap[pos..end]));
            }
            if row[1]!=0 {
                derives.push(steps_by_code.get(&pair).cloned());
            }
            if row[6]!=0 {
                pk_finds.insert(pair,PkFind{list_derive_id:row[2],field_idx:row[3],
                    key_steps:unpack_steps(&key[..row[6] as usize*2])});
            }
        }
