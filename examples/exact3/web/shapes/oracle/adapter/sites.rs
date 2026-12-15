        for row in &candidates {
            args.extend(row.nodes.map(|id|u32::try_from(id).unwrap()));
        }
        let data=crate::shapes_bridge::emit(62,&args,&fields);
        let (order,sites)=data.split_once('|').unwrap();
        for run in order.split_terminator(';') {
            out.groups.push(run.split(',').map(|i| candidates[i.parse::<usize>().unwrap()].record.clone()).collect());
        }
        for item in sites.split_terminator(';') {
            let mut nums=item.split(',').map(|s| s.parse::<usize>().unwrap());
            let [id,level,group,flags]=std::array::from_fn(|_|nums.next().unwrap());
            out.sites.push((id,Site{level,group,first:flags&1!=0,fast:flags&2!=0,stringify:flags&4!=0}));
        }
        out
