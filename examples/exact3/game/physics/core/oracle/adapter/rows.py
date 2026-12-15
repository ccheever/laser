from pathlib import Path
from .settings import replace
def overlay(src):
    p=src/"state.rs"
    s=p.read_text()
    s=replace(s,"pub fn contacts(","pc_contacts(before,after)")
    s=s[:s.index("impl Impact {")]+s[s.index("/// The strikes of the last accepted step"):]
    s=replace(s,"pub fn new(mut events:",'Ok(Self(ImpactList(pc_events(&events,false)?)))')
    s=replace(s,"pub fn keep_first(","""let n=self.len();
        let dropped=crate::ffi::pc_keep_first(n.try_into().unwrap(),limit).unwrap();
        self.0.0.truncate(n-dropped as usize); dropped""")
    s=replace(s,"fn decode(",'''let at=r.position();
        let events=Vec::<Impact>::decode(r)?;
        pc_events(&events,true).map(Self).map_err(|_| DecodeError::Invalid{at,what:"expected canonical ordered impacts"})''')
    p.write_text(s+(Path(__file__).parent/"state.rs").read_text())
    p=src/"boundary.rs"
    s=p.read_text()
    s=replace(s,'pub fn sort_by<T>(','''
        let mut h=crate::ffi::pc_heap_begin(v.len() as u64).unwrap();
        let mut answer=false;
        loop{
            match crate::ffi::pc_heap_advance(&mut h,answer).unwrap(){
                0=>return,
                1|2=>answer=less(&v[h.a as usize],&v[h.b as usize]),
                3|4=>v.swap(h.a as usize,h.b as usize),
                _=>unreachable!()
            }
        }''')
    s=replace(s,'pub fn sort_unique<T:', '''
        if !items.is_sorted(){sort(items);}
        let mut kept=0;
        for i in 0..items.len(){
            let next=crate::ffi::pc_unique_next(kept as u64,kept>0&&items[kept-1]==items[i]).unwrap() as usize;
            if next!=kept{items.swap(kept,i);}
            kept=next;
        }
        items.truncate(kept);''')
    s=replace(s,"pub fn check_saved_pair(",'''let id=|k:EntityKey| (u64::from(k.index)<<32)|u64::from(k.generation);
        match crate::ffi::pc_check_saved_pair(id(k.low),id(k.high),limits.max_entity_slots).unwrap(){
            u64::MAX=>Err(StepError::Invalid("saved pair endpoints")),
            0=>Ok(()),
            required=>Err(StepError::Capacity{field:"max_entity_slots",required,limit:limits.max_entity_slots.into()}),
        }''')
    s=replace(s,"pub fn counting_bytes(","crate::ffi::pc_counting_bytes(span,bodies,rows,islands).unwrap()")
    s=replace(s,"pub fn pair_bins(","match crate::ffi::pc_pair_bins(max_index,n as u64).unwrap(){0=>None,n=>Some(n as usize)}")
    s=replace(s,"pub fn counting_sort_indices(",'''let keys=(0..len).map(|i|u32::try_from(key(i)).unwrap()).collect::<Vec<_>>();
        let source=src.unwrap_or_default().iter().map(|&i|u32::try_from(i).unwrap()).collect::<Vec<_>>();
        counts.resize(bins,0);
        let mut y=vec![0;len];
        assert!(crate::ffi::pc_counting_sort_indices(&keys,&source,counts,&mut y).unwrap());
        dst.clear();
        dst.extend(y.into_iter().map(|v|v as usize));''')
    s=replace(s,"pub fn sort_unique_pairs(",'''let mut x=items.iter().flat_map(|p|[p.low.index,p.low.generation,p.high.index,p.high.generation]).collect::<Vec<_>>();
        let mut scratch=vec![0;x.len()];
        let n=crate::ffi::pc_sort_unique_pairs(&mut x,&mut scratch,items.len().try_into().unwrap()).unwrap();
        items.clear();
        items.extend(x[..4*n as usize].chunks_exact(4).map(|r|Pair{low:EntityKey{index:r[0],generation:r[1]},high:EntityKey{index:r[2],generation:r[3]}}));
        let _=(tmp,counts);''')
    p.write_text(s)
    p=src/"types.rs"
    s=replace(p.read_text(),"pub fn new(a: EntityKey",'''let id=|k:EntityKey| (u64::from(k.index)<<32)|u64::from(k.generation);
        let key=|v:u64|EntityKey{index:(v>>32) as u32,generation:v as u32};
        let mut y=[0;2];
        if crate::ffi::pc_pair_new(id(a),id(b),&mut y).unwrap(){
            Ok(Self{low:key(y[0]),high:key(y[1])})
        }else{Err(crate::StepError::Invalid("pair endpoints"))}''')
    assert s.count("row!(ManifoldKey,")==1
    s=s.replace("row!(ManifoldKey,", "row!(PcManifoldMetadata,")
    s+=(Path(__file__).parent/"manifold.rs").read_text()
    p.write_text(s)
