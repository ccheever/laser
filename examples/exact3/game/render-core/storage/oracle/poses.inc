
pub fn harvest_pages() {
    let mut set=SparseSlots::default();
    let base=INSTANCE+3*4096;
    for (lo,request,add) in [
        (133,1,false),(133,1,true),(130,6,true),(130,6,true),(134,2,false),
        (63,68,true),(0,1,true),(1,62,true),(4095,50,true),(84,1,false),
        (0,85,false),(85,4000,true),(130,25,false),(0,4096,false),
        (0,4096,true),(32,1,false),(32,1,true),(63,4033,false),
        (0,63,false),(4031,70,true),(4094,8,false),(4031,63,false)
    ] {
        let start=base+lo;
        let len=request.min(4096-lo);
        let was=set.len;
        let delta=set.update_run(start,len,add);
        let mut row=vec![start,request,add as u32,delta as u32,set.len as u32,
                         set.contains(start) as u32, set.contains(start+len-1) as u32];
        for one in [false,true] {
            let (first,count)=set.pop(one).unwrap_or_default();
            row.extend([first,count]);
            if count>0 {set.update_run(first,count,true);}
        }
        row.push(if was==0 && !add {0} else {lo+len});
        super::words("pages",&row);
    }
    let mut digest=0u64;
    let mut seed=29u32;
    for i in 0..2048 {
        seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let slot=(seed%100000)|(seed&INSTANCE);
        let len=(seed>>18)%8501;
        let delta=set.update_run(slot,len,i%3!=1);
        if i%11==0 {set.drop_entities();}
        let (first,count)=set.pop(i%4==0).unwrap_or_default();
        for value in [delta as u64,set.len as u64,first as u64,count as u64,set.contains(slot) as u64,set.lookups.get()] {
            digest=digest.wrapping_mul(1099511628211)^value;
        }
    }
    super::words("stream",&[digest as u32,(digest>>32) as u32]);
}
