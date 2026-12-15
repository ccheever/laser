    let (script,viewport)=drawing_runtime.unwrap_or_default();
    let mode=drawing_runtime.is_some() as u8+viewport as u8;
    let flags=transport.startup as u32 | (transport.development as u32)<<1
        | (transport.keyed as u32)<<2 | (transport.mutations as u32)<<3
        | (transport.app_mutations as u32)<<4 | (transport.modules as u32)<<5
        | (launch as u32)<<6 | (normalized as u32)<<7 | (keep_headers as u32)<<8;
    let mut drawn=Vec::new();
    let mut wired=Vec::new();
    k::write(source.len()+script.len()+8192,|dst|{
        drawn.resize(dst.len(),0);
        wired.resize(dst.len(),0);
        k::web_mutation_wire(source.as_bytes(),script.as_bytes(),mode,local as u8,flags,
            &mut drawn,&mut wired,dst)
    })
