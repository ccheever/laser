// The erased game still supplies layout and materializes its Rust values.
// Only fixed, byte-preserving integer/boolean layouts fit the word provider.
fn saved_width(shape:&Shape)->Option<usize> {
    match shape {
        Shape::Bool|Shape::U8|Shape::I8=>Some(1),
        Shape::U16|Shape::I16=>Some(2),
        Shape::U32|Shape::I32=>Some(4),
        Shape::U64|Shape::I64=>Some(8),
        Shape::Array(item,n)=>saved_width(item)?.checked_mul(*n as usize),
        Shape::Record(r)=>r.fields.iter().try_fold(0usize,|n,f|n.checked_add(saved_width(&f.shape)?)),
        _=>None,
    }
}

fn saved_words<'a>(shape:&Shape,current:&'a [u8],setup:&'a [u8],dst:&'a mut [u8;16])->(&'a [u8],&'a [u8]) {
    if current.len()<=8 && saved_width(shape)==Some(current.len()) && (setup.is_empty() || setup.len()==current.len()) {
        let out=&mut dst[..current.len()+setup.len()];
        assert!(crate::ks::gc_saves_words(current,setup,out).unwrap());
        out.split_at(current.len())
    } else {
        (current,setup)
    }
}

fn saved_queue(sim:&Sim, calls:Calls, shape:&Shape, wire:&Wire, pending:&mut Pending, now:u64, keep:bool)
    ->Result<Vec<crate::sim::QueuedArgs>,LoadError> {
    let n=pending.argument_ticks().count();
    if n==0 {return Ok(Vec::new())}
    if let Some(width)=saved_width(shape).filter(|&w|w<=8 && wire.is_empty()) {
        if pending.arguments().all(|raw| raw.len()==width) {
            let pause=match (sim.world.schema.registration.pause,shape) {
                (Some(name),Shape::Record(r))=>r.fields.iter().take_while(|f| f.name!=name)
                    .map(|f|saved_width(&f.shape).unwrap()).sum(),
                _=>width,
            };
            let ticks:Vec<_>=pending.argument_ticks().map(|t|t.0).collect();
            let raw:Vec<_>=pending.arguments().flat_map(|b|b.iter().copied()).collect();
            let mut due=Scratch::<u64,8>::new(n);
            let mut values=Scratch::<u8,64>::new(raw.len());
            let mut flags=Scratch::<u8,8>::new(n);
            if crate::ks::gc_saves_queue(now,width as u32,pause as u32,&ticks,&raw,&mut due,&mut values,&mut flags).unwrap() {
                return (0..n).map(|i|{
                    let args=(calls.args)(&values[i*width..(i+1)*width],wire)?;
                    Ok((crate::Tick(due[i]),args,flags[i]!=0))
                }).collect()
            }
            // Recover the game's exact decoder error for malformed fields.
            for bytes in pending.arguments() { (calls.args)(bytes,wire)?; }
            return Err(input_error(11,0,0))
        }
    }
    let mut queued=Vec::with_capacity(n);
    for bytes in pending.arguments() {
        let args=settle_queued(calls,bytes,wire,!keep && !wire.is_empty())?;
        let paused=sim.pause_value(&*args);
        queued.push((crate::Tick(0),args,paused));
    }
    for (row,tick) in queued.iter_mut().zip(pending.argument_ticks()) {row.0=tick;}
    Ok(queued)
}

fn byte_sequence(shape:&Shape)->bool {
    match shape {
        Shape::Record(r) if r.fields.len()==1=>byte_sequence(&r.fields[0].shape),
        Shape::Seq(item,_)=>matches!(**item,Shape::U8),
        _=>false,
    }
}

fn saved_value(world:&World,slot:usize,id:u64,shape:&Shape,w:&mut Writer) {
    let present=world.resources.is_present(slot);
    let sequence=byte_sequence(shape);
    if present && !sequence && saved_width(shape).is_none() {
        return world.resources.encode(slot,w)
    }
    let mut raw=Writer::new();
    if present {world.resources.encode(slot,&mut raw);}
    let start=if sequence {5} else {1};
    let value=if present {&raw.as_bytes()[start..]} else {&[]};
    let mut dst=Scratch::<u8,64>::new(if present {raw.as_bytes().len()} else {1});
    assert!(crate::ks::gc_saves_value(id,present,sequence,value,&mut dst).unwrap());
    w.raw(&dst);
}
