fn pc_id(k:EntityKey)->u64{(u64::from(k.index)<<32)|u64::from(k.generation)}
fn pc_unpack(v:u64)->EntityKey{EntityKey{index:(v>>32) as u32,generation:v as u32}}
fn pc_contacts(before:&PagedMap<Pair,()>,after:&PagedMap<Pair,()>)->Contacts{
    let pack=|m:&PagedMap<Pair,()>|m.iter().flat_map(|(p,_)|[pc_id(p.low),pc_id(p.high)]).collect::<Vec<_>>();
    let mut events=vec![0;3*(before.len()+after.len())];
    let n=crate::ffi::pc_contacts(&pack(before),&pack(after),&mut events).unwrap();
    Contacts::new(events[..3*n as usize].chunks_exact(3).map(|e|Contact{
        low:pc_unpack(e[0]).to_entity(),high:pc_unpack(e[1]).to_entity(),
        phase:match e[2]{0=>Phase::Began,1=>Phase::Ended,_=>unreachable!()},
    }).collect())
}
fn pc_events(events:&[Impact],decoding:bool)->Result<Vec<Impact>,StepError>{
    let mut src=Vec::with_capacity(events.len()*12);
    for e in events{
        src.extend([e.substep,e.toi_bits,e.low.index,e.low.generation,e.high.index,e.high.generation,
                    e.low_subshape,e.high_subshape]);
        src.extend(e.normal.map(f32::to_bits));
        src.push(e.impulse.to_bits());
    }
    let mut rows=vec![0;src.len()];
    let mut tmp=vec![0;src.len()];
    let n=crate::ffi::pc_impacts(&src,events.len().try_into().unwrap(),decoding,&mut rows,&mut tmp).unwrap();
    match n{
        0xfffffffe=>Err(StepError::Invalid("impact")),
        0xfffffffd=>Err(StepError::Invalid("nonfinite scalar")),
        0xffffffff=>unreachable!(),
        _=>Ok(pc_project_events(&rows[..n as usize*12])),
    }
}
fn pc_project_events(words:&[u32])->Vec<Impact>{
    words.chunks_exact(12).map(|r|Impact{
            substep:r[0],toi_bits:r[1],low:EntityKey{index:r[2],generation:r[3]},high:EntityKey{index:r[4],generation:r[5]},
            low_subshape:r[6],high_subshape:r[7],normal:[r[8],r[9],r[10]].map(f32::from_bits),impulse:f32::from_bits(r[11]),
        }).collect()
}
fn pc_read_impacts(r:&mut Reader)->Result<Vec<Impact>,DecodeError>{
    let base=r.position();
    let (mut words,mut rows,mut tmp)=(vec![],vec![],vec![]);
    let mut answer=crate::ffi::pc_impact_read(&r.rest()[..r.rest().len().min(u32::MAX as usize)],&mut words,&mut rows,&mut tmp).unwrap();
    if answer.code==5{
        for buf in [&mut words,&mut rows,&mut tmp]{buf.resize(answer.written as usize,0);}
        answer=crate::ffi::pc_impact_read(&r.rest()[..r.rest().len().min(u32::MAX as usize)],&mut words,&mut rows,&mut tmp).unwrap();
    }
    r.take(answer.pos as usize)?;
    let at=base+answer.at as usize;
    match answer.code{
        0=>Ok(pc_project_events(&rows)),
        1=>Err(DecodeError::End{at}),
        2=>Err(DecodeError::Invalid{at,what:"a count within the bytes"}),
        3=>Err(DecodeError::Invalid{at,what:"expected canonical impact impulse"}),
        4=>Err(DecodeError::Invalid{at,what:"expected canonical ordered impacts"}),
        _=>unreachable!()
    }
}
