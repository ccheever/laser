include!("graph_reference.rs");

fn mount_cases() {
    for data in 0..2 {
        for mask in 0..4 {
            for select in [0,2,1<<19,u32::MAX] {
                for each in [0,1,2,u32::MAX] {
                    for size in [0,1,345,u32::MAX] {
                        let n=u64::from(size);
                        let facts = [n,n/3,n/2,n/4,n/5,n*data,u64::from(each),data,select.into(),mask];
                        record(&format!("graph_{data}_{mask}"),89,"",&[],&facts,0,&original_graph(facts));
                    }
                }
            }
        }
    }
    for second in [false,true] {
        for owned in [false,true] {
            for late in [false,true] {
                for index in [0,7,u32::MAX] {
                    for router in [None,Some(0),Some(7),Some(u32::MAX)] {
                        let wanted = if second {
                            if !late { 0 } else { 4 }
                        } else if owned { 1 } else if late { 2 }
                        else if Some(index)==router { 3 } else { 4 };
                        record("initializers",90,"",&[],&[second as u64,owned as u64,late as u64,index.into(),
                            router.map_or(u64::MAX,u64::from)],0,&[wanted]);
                    }
                }
            }
        }
    }
}
