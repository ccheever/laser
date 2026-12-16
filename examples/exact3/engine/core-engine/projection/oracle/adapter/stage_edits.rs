        let mut output=vec![0;pending.len()/21*11];
        let count=ce_bindings::ce_projection_stage_edits(&pending,&mut output).unwrap();
        if count==u32::MAX {return Err("projection edit capacity".into());}
        for p in output[..count as usize*11].chunks_exact(11) {
            let at=p[0] as usize;
            let children=last.tables.items[at].children.clone();
            core.table_work().count(|c|c.bytes_copied+=4*children.len() as u64);
            let node=Node{node:p[1],generation:p[2],kind:p[3],flags:p[4],
                x:f32::from_bits(p[5]),y:f32::from_bits(p[6]),
                width:f32::from_bits(p[7]),height:f32::from_bits(p[8]),
                children_offset:p[9],children_count:p[10]};
            staged.items.push((at,Item{node,children}));
        }
