fn walk_slots(turn: &Turn<'_>, parent: SlotId, roots: &[SlotId], search: Option<&str>, out: &mut Vec<SlotId>) -> Option<SlotId> {
    fn bits(id:SlotId)->u64 { (u64::from(id.generation)<<32)|u64::from(id.slot) }
    fn slot(bits:u64)->SlotId { SlotId{slot:u32::try_from(bits & 0xffff_ffff).unwrap(),generation:u32::try_from(bits>>32).unwrap()} }
    let mut work=vec![0;4+2*roots.len()];
    let mut slots:Vec<_>=roots.iter().copied().map(bits).collect();
    let mut key:&[u8]=&[];
    let mut reply=0;
    loop {
        let request=abi::cp_rows_walk(search.is_some(),reply,bits(parent),search.unwrap_or("").as_bytes(),key,&slots,&mut work).unwrap();
        if request==5 {
            let required=4+2*(usize::try_from(work[1]).unwrap()+slots.len());
            assert!(required>work.len() && required<=u32::MAX as usize);
            work.resize(required,0);
            continue;
        }
        let id=slot(work[3]);
        key=&[];
        slots.clear();
        match request {
            0=>return None,
            1=>{
                let field=turn.collection(slot(work[2])).and_then(|c|c.row(id)).and_then(|r|r.fields().first());
                if let Some(exact_core::keyed::Scalar::Utf8(s))=field {
                    key=s.as_bytes();
                    reply=1;
                }else{ reply=3; }
            }
            2=>{
                if search.is_none(){out.push(id);}
                if let Some(c)=turn.collection(id){slots.extend(c.iter().map(bits));}
                reply=2;
            }
            3=>return Some(id),
            _=>unreachable!(),
        }
    }
}
