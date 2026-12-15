        let header=snapshot.header;
        let mut bytes=arena.to_vec();
        let mut loan=Vec::new();
        for size in sizes {
            let source=snapshot.row::<exact_scene::ImageSource>(size.node).map_or("",|(_,s)|s.as_str());
            let span=bytes.len() as u64 | ((source.len() as u64)<<32);
            bytes.extend_from_slice(source.as_bytes());
            let start=size.source_offset as u64;
            let count=size.source_count as u64;
            let end=start+count;
            loan.extend([size.session,size.revision,if end>arena.len() as u64 {u64::MAX} else {start|(count<<32)},
                size.generation as u64,snapshot.item(size.node).map_or(u64::MAX,|item|item.node.generation.into()),span]);
        }
        let mut indices=vec![0;sizes.len()+1];
        let status=ce_bindings::ce_image_sizes_raw(self.view.scene.session(),header.session,header.revision,&loan,&bytes,&mut indices).unwrap();
        if status!=0 {return Verdict::ALL[status as usize];}
        let decoded=indices[1..1+indices[0] as usize].iter().map(|&i|{
            let size=&sizes[i as usize];
            let start=size.source_offset as usize;
            let source=std::str::from_utf8(&arena[start..start+size.source_count as usize]).unwrap().to_owned();
            ImageSize{session:size.session,revision:size.revision,node:size.node,generation:size.generation,
                source,width:size.width,height:size.height}
        }).collect::<Vec<_>>();
        self.apply_image_sizes(header.session,header.revision,header.generation,&decoded,false)
