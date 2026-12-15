
pub fn harvest() {
    use super::words;
    for size in [0,512,1024,8192] {
        for forced in [false,true] {
            let list=tests::fixture(size,forced);
            for (lo,hi) in [(0,u64::MAX),(0,1),(1,1),(255,257),(257,size as u64),(size as u64,u64::MAX),(1,255),(200,4),(0,0),(0,256)] {
                list.planning_steps.set(0);
                list.span_searches.set(0);
                let spans=list.spans(&(lo..hi));
                let mut row=vec![size,forced as u32,0,lo as u32,(lo>>32) as u32,hi as u32,(hi>>32) as u32,
                    list.planning_steps.get() as u32,list.span_searches.get() as u32,spans.len() as u32];
                for (start,end) in spans {row.extend([start,end]);}
                row.resize(42,0);
                words("query",&row);
            }
        }
    }
    for size in [0,1024,8192] {
        let mut list=tests::fixture(size,false);
        let keys = [0,7,1<<27,u32::MAX];
        for e in list.chunks.iter_mut().flat_map(|c|&mut c.entries) {
            let i=e.1;
            let group=match i {0=>0,1..CHUNK=>1,_ if i==size-1=>3,_=>2};
            e.0.0=u64::from(keys[group])<<32|u64::from(i);
        }
        let prefixes:Vec<_>=List::prefixes(Some(&list)).collect();
        let mut row=vec![size,0,1,0,0,0,0,list.planning_steps.get() as u32,list.span_searches.get() as u32,prefixes.len() as u32];
        for prefix in prefixes {row.extend([prefix,0]);}
        row.resize(42,0);
        words("query",&row);
    }
}
