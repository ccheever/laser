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

fn saved_queue(sim:&Sim, calls:Calls, shape:&Shape, wire:&Wire, pending:&mut Pending, now:u64, keep:bool, rows:&[crate::ks::GcPendingRow])
    ->Result<Vec<crate::sim::QueuedArgs>,LoadError> {
    let n=rows.len();
    if n==0 {return Ok(Vec::new())}
    if let Some(width)=saved_width(shape).filter(|&w|w<=8 && wire.is_empty()) {
        if pending.arguments().all(|raw| raw.len()==width) {
            let pause=match (sim.world.schema.registration.pause,shape) {
                (Some(name),Shape::Record(r))=>r.fields.iter().take_while(|f| f.name!=name)
                    .map(|f|saved_width(&f.shape).unwrap()).sum(),
                _=>width,
            };
            let ticks:Vec<_>=rows.iter().map(|row| row.tick).collect();
            // The game can normalize a field during decode. Pause belongs
            // to that value, while the Pending event keeps its saved bytes.
            // Retain the typed counterpart of each canonical word so it
            // never needs to pass through a normalizing decoder twice.
            let mut decoded=Vec::with_capacity(n);
            let mut raw=Vec::with_capacity(n*width);
            for bytes in pending.arguments() {
                let args=(calls.args)(bytes,wire)?;
                let mut canonical=Writer::new();
                encode_saved(calls,&*args,&mut canonical);
                assert_eq!(canonical.as_bytes().len(),width);
                raw.extend_from_slice(canonical.as_bytes());
                decoded.push(args);
            }
            let mut due=Scratch::<u64,8>::new(n);
            let mut values=Scratch::<u8,64>::new(raw.len());
            let mut flags=Scratch::<u8,8>::new(n);
            if !crate::ks::gc_saves_queue(now,width as u32,pause as u32,&ticks,&raw,&mut due,&mut values,&mut flags).unwrap() {
                return Err(input_error(11,0,0))
            }
            return decoded.into_iter().enumerate().map(|(i,args)|{
                let range=i*width..(i+1)*width;
                let word=&values[range.clone()];
                let value=if word==&raw[range] {args} else {(calls.args)(word,wire)?};
                Ok((crate::Tick(due[i]),value,flags[i]!=0))
            }).collect()
        }
    }
    let mut queued=Vec::with_capacity(n);
    for bytes in pending.arguments() {
        let args=settle_queued(calls,bytes,wire,!keep && !wire.is_empty())?;
        let paused=sim.pause_value(&*args);
        queued.push((crate::Tick(0),args,paused));
    }
    for (row,tick) in queued.iter_mut().zip(rows) {row.0=crate::Tick(tick.tick);}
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
    if present && !sequence && saved_width(shape).is_none() && resource_body(world.schema.resources[slot],shape)==0 {
        return world.resources.encode(slot,w)
    }
    let mut raw=Writer::new();
    if present {world.resources.encode(slot,&mut raw);}
    if present && save_resource_bytes(world.schema.resources[slot],shape,raw.as_bytes(),w) {return}
    let start=if sequence {5} else {1};
    let value=if present {&raw.as_bytes()[start..]} else {&[]};
    let mut dst=Scratch::<u8,64>::new(if present {raw.as_bytes().len()} else {1});
    let mut buffer=[0;64];
    let value=if present && !sequence {typed_bytes(shape,value,&mut buffer)} else {value};
    assert!(crate::ks::gc_saves_value(id,present,sequence,value,&mut dst).unwrap());
    w.raw(&dst);
}
