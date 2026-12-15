        let wire = rows(&plan);
        let n = plan.nodes.len();
        let a = plan.arms.len();
        let mut offsets = vec![0; n + a*2 + 2];
        let mut each = vec![0; n];
        let mut ids = vec![0; wire.len()/6];
        assert_eq!(snapshot_abi::index::ce_plan_index_new(
            &wire,n as u32,a as u32,&mut offsets,&mut each,&mut ids).unwrap(),0);
        let bucket = |b: usize| &ids[offsets[b] as usize..offsets[b+1] as usize];
        let children = |b| bucket(b).iter().map(|&i| {
            let row=&wire[i as usize*6..];
            match row[0] {
                0 => ChildItem::Node(NodesId(row[1])),
                1 => ChildItem::Region(RegionsId(row[1])),
                2 => ChildItem::Use(ComponentUsesId(row[1])),
                3 => ChildItem::Slot(ComponentSlotsId(row[1])),
                _ => unreachable!(),
            }
        }).collect::<Vec<_>>();
        let groups=(0..=n+a).map(children).collect();
        let each_by_parent=each.into_iter().map(|id|id.checked_sub(1).map(RegionsId)).collect();
        let slots_by_owner=(0..a).map(|i| bucket(1+n+a+i).iter().map(|&at|
            SlotsId(wire[at as usize*6+1])).collect()).collect();
