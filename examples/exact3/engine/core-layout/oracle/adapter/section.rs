        let record = |id: SlotId| cl_abi::ClSection {
            kind: if self.is_shown(id) { self.nodes.find(&slot_key(id)).unwrap().kind as u32 } else { 0 },
            children: 0,
            slot: id.slot,
            generation: id.generation,
        };
        let mut items = Vec::with_capacity(children.len());
        for &id in children {
            let mut item=record(id);
            if self.part_of(id)==Some(Part::Group) {
                let nested=self.dom_children_of(id);
                item.children=nested.len().try_into().unwrap();
                items.push(item);
                items.extend(nested.into_iter().map(record));
            } else {
                items.push(item);
            }
        }
        let owner=self.nodes.find(&slot_key(table)).map_or(0,|m|m.kind as u32);
        let mut plan=vec![0;4+3*items.len()];
        let n=cl_abi::cl_order(owner,items.len().try_into().unwrap(),&items,&mut plan).unwrap();
        assert_ne!(n,0);
        let decode=|index:u32| {
            if index==u32::MAX {return table;}
            let item=items[index as usize];
            SlotId {slot:item.slot,generation:item.generation}
        };
        let mut words=plan[..n as usize].iter().copied();
        let captions=words.next().unwrap();
        for c in words.by_ref().take(captions as usize).map(decode) {
            out.push(Item {slot:c,area:whole(y,1),spans:(1,1),grid:0});
            y+=1;
        }
        let mut columns = 0u32;
        while let Some(group)=words.next() {
            let count=words.next().unwrap();
            let rows:Vec<_>=words.by_ref().take(count as usize).map(decode).collect();
            if group!=u32::MAX {
                out.push(Item {slot:decode(group),area:whole(y,count),spans:(1,1),grid:0});
            }
